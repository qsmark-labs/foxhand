//! `fox status` and `fox doctor`.

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::Result;
use crate::logins;
use crate::session::{DASHBOARD, Session, engine_of, has_script, locked, message, running, say, sessions};

/// The versions fox was tested with. `install.sh` reads the same file.
const TOOLS: &str = include_str!("../tools.tsv");
/// A page that is still working on a command does not tell its address in this time.
const PATIENCE: Duration = Duration::from_secs(2);

/// One line per session with a browser, a script or a waiting human.
pub fn status(root: &Path) -> Result<()> {
    let processes = processes();
    let lines: Vec<Option<String>> = thread::scope(|scope| {
        let lines: Vec<_> = sessions(root)?
            .into_iter()
            .map(|dir| {
                let processes = &processes;
                scope.spawn(move || line(&dir, processes))
            })
            .collect();
        Ok::<_, String>(lines.into_iter().filter_map(|line| line.join().ok()).collect())
    })?;
    let lines: Vec<String> = lines.into_iter().flatten().collect();
    if lines.is_empty() {
        say("no browser is open");
        return Ok(());
    }
    say(&format!("{:<24} {:<11} {:>8}  {:<7} PAGE", "SESSION", "ENGINE", "MEMORY", "HELD BY"));
    lines.iter().for_each(|line| say(line));
    Ok(())
}

fn line(dir: &Path, processes: &HashMap<u32, Vec<u32>>) -> Option<String> {
    let name = dir.file_name()?.to_string_lossy();
    let (daemon, human, script) = (running(dir), locked(dir).unwrap_or(true), has_script(dir));
    if daemon.is_none() && !human && !script {
        return None;
    }
    let holder = match (human, script) {
        (true, _) => "human",
        (_, true) => "script",
        _ => "agent",
    };
    let (memory, page) = match daemon {
        Some(pid) => (format!("{} MB", memory(pid, processes) / 1024), address(&name)),
        None => ("-".to_owned(), "no browser".to_owned()),
    };
    let engine = engine_of(dir).unwrap_or("-".to_owned());
    let mut line = format!("{name:<24} {engine:<11} {memory:>8}  {holder:<7} {page}");
    if human {
        let task = message(dir).map(|text| format!("{text}\n    ")).unwrap_or_default();
        line += &format!(
            "\n    waits for you: {task}{DASHBOARD}, then in a terminal: fox --session {name} return"
        );
    }
    Some(line)
}

/// The address of the open page. The lock allows this one question.
fn address(session: &str) -> String {
    let child = Command::new("agent-browser")
        .args(["--session", session, "get", "url"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return "?".to_owned() };
    let start = Instant::now();
    while child.try_wait().is_ok_and(|end| end.is_none()) {
        if start.elapsed() > PATIENCE {
            let _ = child.kill();
            let _ = child.wait();
            return "busy".to_owned();
        }
        thread::sleep(Duration::from_millis(10));
    }
    let mut text = String::new();
    let _ = child.stdout.take().map(|mut out| out.read_to_string(&mut text));
    text.trim().to_owned()
}

/// The children of every process.
fn processes() -> HashMap<u32, Vec<u32>> {
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for entry in fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse() else { continue };
        let stat = fs::read_to_string(entry.path().join("stat")).unwrap_or_default();
        // The name in brackets may hold spaces, the parent is the second word after it.
        let parent = stat.rsplit(") ").next().and_then(|rest| rest.split(' ').nth(1)?.parse().ok());
        children.entry(parent.unwrap_or(0)).or_default().push(pid);
    }
    children
}

/// Kilobytes of a process and everything below it, shared pages counted once.
fn memory(pid: u32, processes: &HashMap<u32, Vec<u32>>) -> u64 {
    let text = fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).unwrap_or_default();
    let own =
        text.lines().find_map(|line| line.strip_prefix("Pss:")?.trim().strip_suffix(" kB")?.parse().ok());
    let below = processes.get(&pid).into_iter().flatten().map(|child| memory(*child, processes));
    own.unwrap_or(0) + below.sum::<u64>()
}

/// Tries everything fox needs, on real browsers, and says how to repair what fails.
pub fn doctor(root: &Path) -> Result<()> {
    let mut failed = 0;
    let mut check = |name: &str, result: Result<String>| match result {
        Ok(found) => say(&format!("ok    {name}: {found}")),
        Err(error) => {
            failed += 1;
            say(&format!("FAIL  {name}: {error}"));
        }
    };
    for tool in TOOLS.lines() {
        let mut cells = tool.split('\t');
        let (name, version) = (cells.next().unwrap_or(""), cells.next().unwrap_or(""));
        let flag = cells.next().unwrap_or("");
        check(name, has_version(name, version, flag));
    }
    for engine in ["chrome", "lightpanda"] {
        check(&format!("{engine} opens a page"), opens(root, engine));
    }
    check("logins are kept, encrypted", logins::cipher().map(|_| "the key is in qsm-secrets".to_owned()));
    let notifier = Command::new("notify-send").arg("--version").output();
    check(
        "notifications for a handoff",
        notifier
            .map(|_| "notify-send".to_owned())
            .map_err(|e| format!("notify-send: {e}. Install libnotify")),
    );
    if failed == 0 { Ok(()) } else { Err(format!("{failed} checks failed")) }
}

fn has_version(name: &str, version: &str, flag: &str) -> Result<String> {
    let output = Command::new(name).arg(flag).output().map_err(|e| format!("{e}. Run install.sh"))?;
    let found = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if found.split_whitespace().any(|word| word == version) {
        return Ok(version.to_owned());
    }
    Err(format!("found '{found}', tested with {version}. Run install.sh"))
}

fn opens(root: &Path, engine: &str) -> Result<String> {
    let session = Session::open(root, format!("doctor-{engine}"), Some(engine.to_owned()), None)?;
    let start = Instant::now();
    let title = session.perform(&["open", "data:text/html,<title>fox</title>"]);
    let title = title.and_then(|_| session.perform(&["get", "title"]));
    session.close()?;
    match title?.as_str() {
        "fox" => Ok(format!("{:.1} s", start.elapsed().as_secs_f32())),
        other => Err(format!("the title was '{other}'")),
    }
}
