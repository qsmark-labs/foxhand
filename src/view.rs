//! The live page: during a takeover fox shows the open browser on one local port, exactly as the
//! agent sees it, and passes on what the human does. Every session has its own secret address.
//! The picture and the input are agent-browser's stream, forwarded byte by byte.

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

use chacha20poly1305::Key;
use chacha20poly1305::aead::Generate;

use crate::Result;
use crate::session::{Session, any_locked, at, daemon_file, hold, locked, message, sessions, wait_until};

/// The hidden command that serves the live pages of all sessions.
pub const COMMAND: &str = "serve-live-pages";
pub const PORT: &str = ":4848";
const LISTEN: (&str, u16) = ("127.0.0.1", 4848);
const PAGE: &str = include_str!("live.html");
/// What has the focus: a text field, a frame of another site that nobody can look into, or something else.
const FOCUS: &str = r#"(() => {
  let at = document.activeElement, inner;
  while ((inner = at?.shadowRoot?.activeElement ?? at?.contentDocument?.activeElement)) at = inner;
  if (at?.matches("iframe, frame")) return "frame";
  const field = "textarea, input:not([type=button], [type=checkbox], [type=color], [type=file], [type=image], [type=radio], [type=range], [type=reset], [type=submit])";
  return at?.isContentEditable || (at?.matches(field) && !at.readOnly) ? "field" : "other";
})()"#;
/// The secret part of the address, in the folder of the session.
const KEY: &str = "live.key";
/// The server starts and ends within this time.
const START_TIME: Duration = Duration::from_secs(10);
/// How often the server looks whether the human still has the page.
const LOOK: Duration = Duration::from_millis(200);
/// So long a page can still ask what happened, after the last one was given back.
const GRACE: Duration = Duration::from_secs(2);
const LIVE_LOCK: &str = "live.lock";
const MOST_ANSWERS: usize = 64;
const LONGEST_REQUEST: usize = 16 * 1024;
/// Set in the process that serves, which cannot wait for its own end.
static IS_SERVER: AtomicBool = AtomicBool::new(false);
static ANSWERING: AtomicUsize = AtomicUsize::new(0);

/// Where the human finds the page of a taken session.
pub fn address(dir: &Path) -> Option<String> {
    Some(format!("http://localhost{PORT}/{}/", key(dir)?))
}

fn key(dir: &Path) -> Option<String> {
    fs::read_to_string(dir.join(KEY)).ok().filter(|key| !key.is_empty())
}

/// Shows the page of a session that is locked already.
pub fn show(dir: &Path) -> Result<()> {
    let root = dir.parent().unwrap_or(dir);
    let _held = hold(root, LIVE_LOCK)?;
    if key(dir).is_none() {
        let key: String = Key::generate()[..16].iter().map(|byte| format!("{byte:02x}")).collect();
        let file = dir.join(KEY);
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&file)
            .and_then(|mut target| target.write_all(key.as_bytes()))
            .map_err(at(&file))?;
    }
    if is_shown(dir) {
        return Ok(());
    }
    if TcpStream::connect(LISTEN).is_ok() {
        // It must not get what the human types, and it has seen the secret.
        let file = dir.join(KEY);
        fs::remove_file(&file).map_err(at(&file))?;
        return Err(format!("another program uses port {}. Stop it and take the page again", LISTEN.1));
    }
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let mut server = Command::new(exe)
        .arg(COMMAND)
        // The settings of one project must not count for the other sessions.
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(|e| format!("the live page did not start: {e}"))?;
    wait_until(START_TIME, || is_shown(dir) || !matches!(server.try_wait(), Ok(None)), "the live page")?;
    if is_shown(dir) { Ok(()) } else { Err("the live page did not start".to_owned()) }
}

/// Takes the page away from the human, and waits for the end of the server when it was the last one.
pub fn hide(dir: &Path, was_shown: bool) -> Result<()> {
    let file = dir.join(KEY);
    if file.exists() {
        fs::remove_file(&file).map_err(at(&file))?;
    }
    let root = dir.parent().unwrap_or(dir);
    if was_shown && !IS_SERVER.load(Ordering::Relaxed) && !any_locked(root)? {
        // Another takeover may still use the server.
        let is_over = || TcpStream::connect(LISTEN).is_err() || any_locked(root).unwrap_or(false);
        wait_until(START_TIME, is_over, "the live page")?;
    }
    Ok(())
}

/// Whether fox itself serves the page of this session, and not another program on its port.
pub fn is_shown(dir: &Path) -> bool {
    let ask = |key: &str| -> io::Result<String> {
        let mut stream = TcpStream::connect(LISTEN)?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        write!(stream, "GET /{key}/ping HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
        let mut answer = String::new();
        stream.read_to_string(&mut answer)?;
        Ok(answer)
    };
    key(dir).is_some_and(|key| ask(&key).is_ok_and(|answer| answer.ends_with("\r\n\r\nfox")))
}

/// Serves until no session is taken any more.
pub fn serve(root: &Path) -> Result<()> {
    IS_SERVER.store(true, Ordering::Relaxed);
    let listener = TcpListener::bind(LISTEN).map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let mut looked = Instant::now();
    let mut needed = looked;
    loop {
        match listener.accept() {
            Ok(_) if ANSWERING.load(Ordering::Relaxed) >= MOST_ANSWERS => {}
            Ok((stream, _)) => {
                ANSWERING.fetch_add(1, Ordering::Relaxed);
                let root = root.to_owned();
                thread::spawn(move || {
                    let _ = answer(stream, &root);
                    ANSWERING.fetch_sub(1, Ordering::Relaxed);
                });
            }
            Err(_) => thread::sleep(Duration::from_millis(10)),
        }
        if looked.elapsed() > LOOK {
            looked = Instant::now();
            if any_locked(root)? {
                needed = looked;
            } else if needed.elapsed() > GRACE {
                // A takeover holds the lock while it asks this server, so the server never waits for it.
                let held = fs::File::create(root.join(LIVE_LOCK)).map_err(|e| e.to_string())?;
                if held.try_lock().is_ok() && !any_locked(root)? {
                    drop(listener);
                    return Ok(());
                }
            }
        }
    }
}

struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Request {
    fn read(stream: &mut TcpStream) -> io::Result<Self> {
        let mut bytes = Vec::new();
        let mut part = [0; 1024];
        let mut wanted = None;
        while wanted.is_none_or(|(_, size)| bytes.len() < size) {
            let size = stream.read(&mut part)?;
            if size == 0 || bytes.len() > LONGEST_REQUEST {
                return Err(io::ErrorKind::InvalidData.into());
            }
            bytes.extend_from_slice(&part[..size]);
            if wanted.is_none()
                && let Some(end) = bytes.windows(4).position(|part| part == b"\r\n\r\n")
            {
                let head = String::from_utf8_lossy(&bytes[..end]).to_lowercase();
                let length = head.lines().find_map(|line| line.strip_prefix("content-length:"));
                let length: usize = length.and_then(|size| size.trim().parse().ok()).unwrap_or(0);
                wanted = Some((end, (end + 4).saturating_add(length)));
            }
        }
        let end = wanted.map_or(0, |(end, _)| end);
        let head = String::from_utf8_lossy(&bytes[..end]).into_owned();
        let mut lines = head.split("\r\n");
        let mut first = lines.next().unwrap_or("").split(' ').map(str::to_owned);
        let headers = lines.filter_map(|line| line.split_once(':'));
        Ok(Self {
            method: first.next().unwrap_or_default(),
            path: first.next().unwrap_or_default(),
            headers: headers.map(|(name, value)| (name.to_lowercase(), value.trim().to_owned())).collect(),
            body: String::from_utf8_lossy(&bytes[end + 4..]).into_owned(),
        })
    }

    fn header(&self, name: &str) -> &str {
        self.headers.iter().find(|(found, _)| found == name).map_or("", |(_, value)| value)
    }
}

fn answer(mut stream: TcpStream, root: &Path) -> io::Result<()> {
    // An accepted connection may take over that the server does not wait.
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    let request = Request::read(&mut stream)?;
    let mut parts = request.path.trim_start_matches('/').splitn(2, '/');
    let (secret, rest) = (parts.next().unwrap_or(""), parts.next());
    let taken = |dir: &PathBuf| locked(dir).unwrap_or(false) && key(dir).as_deref() == Some(secret);
    let Some(dir) = sessions(root).unwrap_or_default().into_iter().find(taken) else {
        return reply(
            &mut stream,
            "404 Not Found",
            "text/plain",
            "This page was given back, or never taken.",
        );
    };
    match (request.method.as_str(), rest) {
        ("GET", Some("")) => {
            let message = message(&dir).unwrap_or_default();
            let message = message.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
            reply(&mut stream, "200 OK", "text/html; charset=utf-8", &PAGE.replace("{message}", &message))
        }
        ("GET", Some("ping")) => reply(&mut stream, "200 OK", "text/plain", "fox"),
        ("GET", Some("stream")) => forward(stream, &request, &dir, secret),
        ("POST", Some("return")) => {
            report(&mut stream, session(&dir).and_then(|session| session.give_back()))
        }
        ("POST", Some("focus")) => report(&mut stream, session(&dir).and_then(|session| session.ask(FOCUS))),
        ("POST", Some("do")) => {
            report(&mut stream, session(&dir).and_then(|session| act(&session, &request.body)))
        }
        _ => reply(&mut stream, "404 Not Found", "text/plain", "There is no such page."),
    }
}

fn session(dir: &Path) -> Result<Session> {
    let name = dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
    Session::open(dir.parent().unwrap_or(dir), name, None, None)
}

/// What a human does outside of the page itself: one word, and an address or a tab after a space.
fn act(session: &Session, order: &str) -> Result<String> {
    match order.split_once(' ').unwrap_or((order, "")) {
        (word @ ("back" | "forward" | "reload"), "") => session.act(&[word]),
        ("tab", tab) if tab.starts_with('t') && tab[1..].bytes().all(|c| c.is_ascii_digit()) => {
            session.act(&["tab", tab])
        }
        ("open", url) if !url.trim().is_empty() && !url.trim().starts_with('-') => {
            session.act(&["open", url.trim()])
        }
        _ => Err("the live page knows only back, forward, reload, tab and open".to_owned()),
    }
}

fn report(stream: &mut TcpStream, done: Result<String>) -> io::Result<()> {
    match done {
        Ok(text) => reply(stream, "200 OK", "text/plain; charset=utf-8", &text),
        Err(error) => reply(stream, "500 Internal Server Error", "text/plain; charset=utf-8", &error),
    }
}

fn reply(stream: &mut TcpStream, status: &str, kind: &str, body: &str) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\
         Cache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\n\
         Content-Security-Policy: default-src 'none'; img-src data:; connect-src 'self'; \
         style-src 'unsafe-inline'; script-src 'unsafe-inline'; frame-ancestors 'none'\r\n\r\n{body}",
        body.len()
    )
}

/// Connects the page with the stream of the browser, as long as the human has it.
fn forward(mut page: TcpStream, request: &Request, dir: &Path, secret: &str) -> io::Result<()> {
    let port: u16 =
        fs::read_to_string(daemon_file(dir, "stream"))?.trim().parse().map_err(io::Error::other)?;
    let mut browser = TcpStream::connect(("127.0.0.1", port))?;
    // The address is the permission here, so the origin of the page does not reach the browser.
    write!(
        browser,
        "GET /?pacing=ack&maxFps=20 HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\n\
         Connection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: {}\r\n\r\n",
        request.header("sec-websocket-key")
    )?;
    let is_taken = || key(dir).as_deref() == Some(secret);
    thread::scope(|scope| {
        let (page_in, browser_out) = (page.try_clone()?, browser.try_clone()?);
        scope.spawn(move || copy(page_in, browser_out, &is_taken));
        copy(browser, page.try_clone()?, &is_taken);
        page.flush()
    })
}

/// Copies until one side ends or the page is given back, and then ends both.
fn copy(mut from: TcpStream, mut to: TcpStream, is_taken: &dyn Fn() -> bool) {
    let _ = from.set_read_timeout(Some(LOOK));
    let _ = to.set_write_timeout(Some(Duration::from_secs(30)));
    let mut part = [0; 32 * 1024];
    let mut looked = Instant::now();
    loop {
        if looked.elapsed() > LOOK {
            looked = Instant::now();
            if !is_taken() {
                break;
            }
        }
        match from.read(&mut part) {
            Ok(0) => break,
            Ok(size) if to.write_all(&part[..size]).is_err() => break,
            Err(e) if !matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => break,
            _ => {}
        }
    }
    let _ = from.shutdown(Shutdown::Both);
    let _ = to.shutdown(Shutdown::Both);
}
