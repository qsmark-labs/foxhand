//! `fox` runs agent-browser with a kept login, direct PDF downloads and a lock for human takeover.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, IsTerminal, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;
use std::{env, fs, thread};

const ALLOW: &str = r#"{"default":"allow"}"#;
/// Reading is refused too, because the page may hold a password the human types. `take` needs `url`.
const LOCK: &str = r#"{"default":"deny","allow":["url"]}"#;
/// Chromium downloads a PDF instead of showing it in the tab.
const PREFERENCES: &str = r#"{"plugins":{"always_open_pdf_externally":true}}"#;
const DASHBOARD: &str = "http://localhost:4848";
/// The first one is the default.
const ENGINES: [&str; 2] = ["chrome", "lightpanda"];
/// The first one is the default.
const INPUTS: [&str; 3] = ["human", "smooth", "instant"];
/// Longer text goes in at once, the way a person pastes it.
const LONGEST_TYPED: usize = 200;
/// Inputs a person sets with a picker, where typed letters do not work.
const PICKERS: [&str; 7] = ["color", "date", "datetime-local", "month", "range", "time", "week"];
/// Flags that would replace what fox sets, the lock included.
const OWNED: [&str; 10] = [
    "--action-policy",
    "--auto-connect",
    "--cdp",
    "--config",
    "--idle-timeout",
    "--namespace",
    "--profile",
    "--restore",
    "--restore-save",
    "--session-name",
];
const USAGE: &str = "\
fox [--session <name>] [--engine chrome|lightpanda] [--input-mode human|smooth|instant] <agent-browser command>
fox [--session <name>] take      lock the agent out and show the live page to a human
fox [--session <name>] return    give the page back to the agent, only from a terminal
fox [--session <name>] handoff <message>    notify a human, take, and wait for the return";

type Result<T> = std::result::Result<T, String>;

struct Session {
    name: String,
    dir: PathBuf,
    engine: String,
    input: String,
}

/// The command line without the flags fox handles.
#[derive(Default)]
struct Args {
    session: Option<String>,
    engine: Option<String>,
    input: Option<String>,
    rest: Vec<String>,
}

impl Session {
    /// `engine` replaces the engine the session has used since its last close.
    fn open(root: &Path, name: String, engine: Option<String>, input: Option<String>) -> Result<Self> {
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
            return Err(format!("session name '{name}' may hold only letters, digits, '-' and '_'"));
        }
        let engine = engine.map(|e| one_of(&ENGINES, e)).transpose()?;
        let input = one_of(&INPUTS, input.unwrap_or(INPUTS[0].to_owned()))?;
        let mut session = Self { dir: root.join(&name), name, engine: String::new(), input };
        let profile = session.dir.join("profile/Default");
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&profile).map_err(at(&profile))?;
        for (file, text) in [(profile.join("Preferences"), PREFERENCES), (session.policy(), ALLOW)] {
            if !file.exists() {
                fs::write(&file, text).map_err(at(&file))?;
            }
        }
        if engine.is_some() && session.is_locked()? {
            return Err(held(&session.name));
        }
        let file = session.dir.join("engine");
        session.engine = match fs::read_to_string(&file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => ENGINES[0].to_owned(),
            text => text.map_err(at(&file))?,
        };
        if let Some(engine) = engine.filter(|e| *e != session.engine) {
            // The running browser keeps its engine until it is closed. Closing also saves the login.
            session.run(&["close"])?;
            fs::write(&file, &engine).map_err(at(&file))?;
            session.engine = engine;
        }
        Ok(session)
    }

    fn policy(&self) -> PathBuf {
        self.dir.join("policy.json")
    }

    /// Replaces the policy in one step, because agent-browser reads it before every command.
    fn set_policy(&self, text: &str) -> Result<()> {
        let new = self.dir.join("policy.new");
        fs::write(&new, text).map_err(at(&new))?;
        fs::rename(&new, self.policy()).map_err(at(&new))
    }

    fn browser(&self) -> Command {
        let mut command = Command::new("agent-browser");
        command
            .args(["--input-mode", &self.input])
            .env("AGENT_BROWSER_SESSION", &self.name)
            .env("AGENT_BROWSER_RESTORE", &self.name)
            .env("AGENT_BROWSER_ENGINE", &self.engine)
            .env("AGENT_BROWSER_ACTION_POLICY", self.policy())
            .env("AGENT_BROWSER_IDLE_TIMEOUT_MS", "0")
            .env_remove("AGENT_BROWSER_STATE_EXPIRE_DAYS")
            .env_remove("AGENT_BROWSER_PROFILE");
        if self.engine == "chrome" {
            command.env("AGENT_BROWSER_PROFILE", self.dir.join("profile"));
        }
        command
    }

    /// Runs a command to its end and returns what it printed.
    fn run(&self, args: &[&str]) -> Result<String> {
        self.run_with(args, "")
    }

    fn run_with(&self, args: &[&str], input: &str) -> Result<String> {
        let mut browser = self.browser();
        // These change how the answer looks, and fox reads it.
        browser.env_remove("AGENT_BROWSER_JSON").env_remove("AGENT_BROWSER_CONTENT_BOUNDARIES");
        browser.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = browser.spawn().map_err(not_started)?;
        // A command that does not read its input closes it, so a failed write says nothing.
        let _ = child.stdin.take().map(|mut stdin| stdin.write_all(input.as_bytes()));
        let output = child.wait_with_output().map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if output.status.success() {
            return Ok(text);
        }
        let error = String::from_utf8_lossy(&output.stderr);
        Err(format!("agent-browser {} failed: {} {text}", args.join(" "), error.trim()))
    }

    /// Types letter by letter with uneven pauses. A takeover stops it between two letters.
    fn type_by_hand(&self, selector: &str, text: &str, clear: bool) -> Result<()> {
        let mut letters = text.chars().map(|c| json(&c.to_string()));
        let first = letters.next().unwrap_or_default();
        let clear = if clear { r#""--clear","# } else { "" };
        let selector = json(selector);
        let mut batch = format!(r#"[["type",{selector},{clear}"--",{first}]"#);
        for letter in letters {
            batch += &format!(r#",["wait","{}"],["type",{selector},"--",{letter}]"#, pause());
        }
        self.run_with(&["batch", "--bail"], &(batch + "]"))?;
        println!("✓ Done");
        Ok(())
    }

    fn is_picker(&self, selector: &str) -> Result<bool> {
        Ok(PICKERS.contains(&self.run(&["get", "attr", selector, "type"])?.as_str()))
    }

    /// Hands the command over to agent-browser. Returns only when that fails.
    fn pass(&self, root: &Path, args: &[String]) -> Result<()> {
        let command = args.iter().find(|a| !a.starts_with('-')).map_or("", String::as_str);
        let closes = matches!(command, "close" | "quit" | "exit");
        let all = closes && args.iter().any(|a| a == "--all");
        if (all || command == "dashboard") && any_locked(root)? {
            return Err("a human has control of a session".to_owned());
        }
        if closes {
            for dir in if all { sessions(root)? } else { vec![self.dir.clone()] } {
                match fs::remove_file(dir.join("engine")) {
                    Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(at(&dir)(e)),
                    _ => {}
                }
            }
        }
        Err(not_started(self.browser().args(args).exec()))
    }

    fn take(&self) -> Result<()> {
        if self.engine != "chrome" {
            return Err(format!(
                "a human cannot work in {}. Open the page with --engine chrome first",
                self.engine
            ));
        }
        self.set_policy(LOCK)?;
        // Commands of one session run in order, so this returns once the agent's last action is done.
        self.run(&["get", "url"])
            .and_then(|_| self.run(&["dashboard", "start"]))
            .map_err(|e| format!("session '{}' is locked, but {e}", self.name))?;
        println!("You have control of session '{}': {DASHBOARD}", self.name);
        println!("Give it back in a terminal with: fox --session {} return", self.name);
        Ok(())
    }

    /// For scripts: blocks until a human runs `fox return`, however long that takes.
    fn handoff(&self, message: &str) -> Result<()> {
        self.take()?;
        println!("{message}");
        let note = Command::new("notify-send")
            .args(["--app-name=fox", "--urgency=critical", "--", message])
            .arg(format!("{DASHBOARD}\nThen run in a terminal: fox --session {} return", self.name))
            .status();
        if !note.as_ref().is_ok_and(|status| status.success()) {
            eprintln!("fox: no desktop notification was shown: {note:?}");
        }
        while self.is_locked()? {
            thread::sleep(Duration::from_millis(500));
        }
        Ok(())
    }

    fn is_locked(&self) -> Result<bool> {
        Ok(fs::read_to_string(self.policy()).map_err(at(&self.policy()))? == LOCK)
    }

    fn give_back(&self, root: &Path) -> Result<()> {
        // An agent runs commands without a terminal, so it does not end the takeover by itself.
        if !io::stdin().is_terminal() {
            return Err("only a human gives the page back: run this in a terminal".to_owned());
        }
        self.set_policy(ALLOW)?;
        if !any_locked(root)? {
            self.run(&["dashboard", "stop"])?;
        }
        println!("The agent has control of session '{}'.", self.name);
        Ok(())
    }
}

/// Milliseconds between two key presses.
fn pause() -> u64 {
    60 + RandomState::new().build_hasher().finish() % 120
}

fn json(text: &str) -> String {
    let mut quoted = String::from('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => quoted.extend(['\\', c]),
            c if c.is_control() => quoted += &format!("\\u{:04x}", c as u32),
            c => quoted.push(c),
        }
    }
    quoted + "\""
}

fn one_of(known: &[&str], value: String) -> Result<String> {
    if known.contains(&value.as_str()) {
        return Ok(value);
    }
    Err(format!("'{value}' is not one of: {}", known.join(", ")))
}

fn held(session: &str) -> String {
    format!("a human has control of session '{session}'")
}

fn is_typed(text: &str) -> bool {
    !text.is_empty() && text.chars().count() <= LONGEST_TYPED && !text.contains(char::is_control)
}

fn at(path: &Path) -> impl Fn(io::Error) -> String {
    move |e| format!("{}: {e}", path.display())
}

fn not_started(e: io::Error) -> String {
    format!("agent-browser did not start: {e}. Is it on PATH?")
}

/// The folders of all sessions.
fn sessions(root: &Path) -> Result<Vec<PathBuf>> {
    let entries = fs::read_dir(root).map_err(at(root))?;
    entries.map(|entry| Ok(entry.map_err(at(root))?.path())).collect()
}

fn any_locked(root: &Path) -> Result<bool> {
    let is_locked = |dir: &PathBuf| fs::read_to_string(dir.join("policy.json")).is_ok_and(|p| p == LOCK);
    Ok(sessions(root)?.iter().any(is_locked))
}

/// Takes out the flags fox handles and refuses the ones it owns.
fn split(mut args: impl Iterator<Item = String>) -> Result<Args> {
    let mut split = Args::default();
    while let Some(arg) = args.next() {
        if arg == "--" {
            split.rest.push(arg);
            split.rest.extend(args);
            break;
        }
        let (flag, value) = match arg.split_once('=') {
            Some((flag, value)) => (flag, Some(value.to_owned())),
            None => (arg.as_str(), None),
        };
        if OWNED.contains(&flag) {
            return Err(format!("{flag} is set by fox"));
        }
        let target = match flag {
            "--session" => &mut split.session,
            "--engine" => &mut split.engine,
            "--input-mode" => &mut split.input,
            _ => {
                split.rest.push(arg);
                continue;
            }
        };
        *target = Some(value.or_else(|| args.next()).ok_or_else(|| format!("{flag} needs a value"))?);
    }
    Ok(split)
}

fn run() -> Result<()> {
    let Args { session, engine, input, rest: args } = split(env::args().skip(1))?;
    if args.is_empty() {
        return Err(USAGE.to_owned());
    }
    let root = match env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        Some(data) => PathBuf::from(data),
        None => PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?).join(".local/share"),
    }
    .join("fox");
    let name = session.or_else(|| env::var("AGENT_BROWSER_SESSION").ok()).unwrap_or("default".into());
    let session = Session::open(&root, name, engine, input)?;
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["take"] => session.take(),
        ["return"] => session.give_back(&root),
        ["handoff", message] => session.handoff(message),
        ["take" | "return" | "handoff", ..] => Err(USAGE.to_owned()),
        _ if session.is_locked()? => Err(held(&session.name)),
        [_, _, text] if text.starts_with('-') => session.pass(&root, &args),
        [command @ ("fill" | "type"), selector, text]
        | [command @ ("fill" | "type"), selector, "--", text]
            if session.input == INPUTS[0] && is_typed(text) && !session.is_picker(selector)? =>
        {
            session.type_by_hand(selector, text, command == "fill")
        }
        _ => session.pass(&root, &args),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fox: {e}");
            ExitCode::FAILURE
        }
    }
}
