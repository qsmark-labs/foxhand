//! `fox` runs agent-browser with a kept login, direct PDF downloads and a lock for human takeover.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;
use std::{env, fs, thread};

const ALLOW: &str = r#"{"default":"allow"}"#;
const LOCK: &str = r#"{"default":"deny","allow":["snapshot","get"]}"#;
/// Chromium downloads a PDF instead of showing it in the tab.
const PREFERENCES: &str = r#"{"plugins":{"always_open_pdf_externally":true}}"#;
const DASHBOARD: &str = "http://localhost:4848";
/// The first one is the default.
const ENGINES: [&str; 2] = ["chrome", "lightpanda"];
const HUMAN: &str = "human";
/// Longer text goes in at once, the way a person pastes it.
const LONGEST_TYPED: usize = 200;
/// Inputs a person sets with a picker, where typed letters do not work.
const PICKERS: [&str; 7] = ["color", "date", "datetime-local", "month", "range", "time", "week"];
/// Flags that would replace what fox sets, the lock included.
const OWNED: [&str; 6] =
    ["--action-policy", "--config", "--idle-timeout", "--profile", "--restore", "--session-name"];
const USAGE: &str = "\
fox [--session <name>] [--engine chrome|lightpanda] [--input-mode human|smooth|instant] <agent-browser command>
fox [--session <name>] take      lock the agent out and show the live page to a human
fox [--session <name>] return    give the page back to the agent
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
        if let Some(engine) = engine.as_deref().filter(|e| !ENGINES.contains(e)) {
            return Err(format!("engine '{engine}' is not one of: {}", ENGINES.join(", ")));
        }
        let mut session = Self {
            dir: root.join(&name),
            name,
            engine: String::new(),
            input: input.unwrap_or(HUMAN.to_owned()),
        };
        let profile = session.dir.join("profile/Default");
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&profile).map_err(at(&profile))?;
        for (file, text) in [(profile.join("Preferences"), PREFERENCES), (session.policy(), ALLOW)] {
            if !file.exists() {
                fs::write(&file, text).map_err(at(&file))?;
            }
        }
        if engine.is_some() && session.is_locked()? {
            return Err(format!("a human has control of: {}", session.name));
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

    fn forget_engine(&self) -> Result<()> {
        match fs::remove_file(self.dir.join("engine")) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(at(&self.dir)(e)),
            _ => Ok(()),
        }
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
        let mut batch = format!(r#"[["type",{},{clear}"--",{first}]"#, json(selector));
        for letter in letters {
            batch += &format!(r#",["wait","{}"],["keyboard","type",{letter}]"#, pause());
        }
        self.run_with(&["batch", "--bail"], &(batch + "]"))?;
        println!("✓ Done");
        Ok(())
    }

    fn is_picker(&self, selector: &str) -> Result<bool> {
        Ok(PICKERS.contains(&self.run(&["get", "attr", selector, "type"])?.as_str()))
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
        println!("Give it back with: fox --session {} return", self.name);
        Ok(())
    }

    /// For scripts: blocks until a human runs `fox return`, however long that takes.
    fn handoff(&self, message: &str) -> Result<()> {
        self.take()?;
        println!("{message}");
        let note = Command::new("notify-send")
            .args(["--app-name=fox", "--urgency=critical", "--", message])
            .arg(format!("{DASHBOARD}\nThen run: fox --session {} return", self.name))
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
        self.set_policy(ALLOW)?;
        if locked(root)?.is_empty() {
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

fn is_typed(text: &str) -> bool {
    !text.is_empty() && text.chars().count() <= LONGEST_TYPED && !text.contains(char::is_control)
}

fn at(path: &Path) -> impl Fn(io::Error) -> String {
    move |e| format!("{}: {e}", path.display())
}

fn not_started(e: io::Error) -> String {
    format!("agent-browser did not start: {e}. Is it on PATH?")
}

/// Names of the sessions a human holds.
fn locked(root: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(root).map_err(at(root))? {
        let entry = entry.map_err(at(root))?;
        if fs::read_to_string(entry.path().join("policy.json")).is_ok_and(|text| text == LOCK) {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(names)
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
        [command @ ("fill" | "type"), selector, text]
        | [command @ ("fill" | "type"), selector, "--", text]
            if session.input == HUMAN && is_typed(text) && !session.is_picker(selector)? =>
        {
            session.type_by_hand(selector, text, command == "fill")
        }
        _ => {
            if args.iter().any(|a| a == "--all") {
                let held = locked(&root)?;
                if !held.is_empty() {
                    return Err(format!("a human has control of: {}", held.join(", ")));
                }
            }
            if args[0] == "close" && !locked(&root)?.contains(&session.name) {
                session.forget_engine()?;
            }
            Err(not_started(session.browser().args(&args).exec()))
        }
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
