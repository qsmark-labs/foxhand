//! `fox doctor <engine>`: finds out on a small local site what an engine can do.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Instant;
use std::{fs, thread};

use crate::engine::{ABILITIES, Ability, Engine, file};
use crate::session::{Session, at, say};
use crate::{Result, script};

const PDF: &str = "%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n\
3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 99 99]>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n";

pub fn run(root: &Path, name: &str) -> Result<()> {
    let known = Engine::load(name)?;
    let site = serve()?;
    // Everything is allowed here, because the trial finds out what works.
    let engine = Engine { can: Some(ABILITIES.to_vec()), ..known.clone() };
    let mut session = Session::trial(root, engine)?;
    let start = Instant::now();
    let works = works(&session, &site);
    let mut can = Vec::new();
    if works.is_ok() {
        say(&format!("ok    opens a page, types and clicks: {:.1} s", start.elapsed().as_secs_f32()));
        for ability in ABILITIES {
            match has(&mut session, &site, ability) {
                Ok(()) => {
                    say(&format!("ok    {}", ability.name()));
                    can.push(ability);
                }
                Err(error) => say(&format!("no    {}: {error}", ability.name())),
            }
        }
    }
    let closed = if session.is_open() { session.close() } else { Ok(()) };
    works.map_err(|e| format!("{name} does not work: {e}"))?;
    closed?;
    if ABILITIES.iter().all(|ability| known.can(*ability) == can.contains(ability)) {
        return Ok(());
    }
    let list: Vec<_> = can.iter().map(|ability| format!("\"{}\"", ability.name())).collect();
    let file = file(name)?;
    let mut lines = format!("can = [{}]", list.join(", "));
    if !file.exists() {
        // The file replaces the built-in engine, so it needs all of it.
        lines = format!("driver = \"{name}\"\n{lines}");
    }
    Err(format!("fox expects something else of {name}. Put into {}:\n{lines}", file.display()))
}

fn works(session: &Session, site: &str) -> Result<()> {
    session.perform(&["open", site])?;
    session.perform(&["fill", "#text", "typed"])?;
    session.perform(&["click", "#set"])?;
    expect(session, "typed")
}

fn has(session: &mut Session, site: &str, ability: Ability) -> Result<()> {
    match ability {
        Ability::Login => {
            session.perform(&["open", &format!("{site}login")])?;
            session.restart()?;
            session.perform(&["open", site])?;
            expect(session, "signed in")
        }
        Ability::Download | Ability::Pdf => {
            let folder = session.folder().join("trial");
            let (button, name) = if ability == Ability::Pdf { ("#pdf", "a.pdf") } else { ("#file", "a.txt") };
            session.perform(&["open", site])?;
            script::download(session, button, &folder.join(name))
        }
        Ability::Takeover => {
            // An engine that does not draw makes the same picture of two different pages.
            let mut pictures = Vec::new();
            for color in ["red", "blue"] {
                let picture = session.folder().join(format!("{color}.png"));
                session.perform(&["open", &format!("data:text/html,<body style='background:{color}'>x")])?;
                session.perform(&["screenshot", &picture.to_string_lossy()])?;
                pictures.push(fs::read(&picture).map_err(at(&picture))?);
            }
            if pictures[0] == pictures[1] { Err("it does not draw the page".to_owned()) } else { Ok(()) }
        }
    }
}

fn expect(session: &Session, wanted: &str) -> Result<()> {
    let title = session.perform(&["get", "title"])?;
    if title == wanted { Ok(()) } else { Err(format!("the title is '{title}', not '{wanted}'")) }
}

/// Starts the site and returns its address. It ends with fox.
fn serve() -> Result<String> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| e.to_string())?;
    let address = listener.local_addr().map_err(|e| e.to_string())?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            // A browser opens connections ahead and leaves them silent.
            thread::spawn(move || answer(stream));
        }
    });
    Ok(format!("http://{address}/"))
}

fn answer(mut stream: TcpStream) -> std::io::Result<()> {
    let mut lines = BufReader::new(stream.try_clone()?).lines().map_while(std::io::Result::ok);
    let first = lines.next().unwrap_or_default();
    let is_known =
        lines.take_while(|line| !line.is_empty()).filter(|line| line.contains("fox=1")).count() > 0;
    let (kind, extra, body) = match first.split(' ').nth(1).unwrap_or("") {
        "/file" => ("text/plain", "Content-Disposition: attachment; filename=a.txt\r\n", "text".to_owned()),
        "/pdf" => ("application/pdf", "", PDF.to_owned()),
        path => {
            let title = if is_known { "signed in" } else { "signed out" };
            let page = format!(
                "<!doctype html><title>{title}</title><input id=text><button id=set onclick=\"document.title = \
                 document.querySelector('#text').value\">Set</button><p><a id=file href=/file>File</a>\
                 <p><a id=pdf href=/pdf>PDF</a>"
            );
            ("text/html", if path == "/login" { "Set-Cookie: fox=1; Path=/\r\n" } else { "" }, page)
        }
    };
    let size = body.len();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\n{extra}Content-Length: {size}\r\nConnection: close\r\n\r\n{body}"
    )
}
