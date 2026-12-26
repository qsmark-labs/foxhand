//! One browser session: its profile, engine, lock and commands.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, IsTerminal, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::{fs, thread};

use crate::Result;

const ALLOW: &str = r#"{"default":"allow"}"#;
/// Reading is refused too, because the page may hold a password the human types. fox itself needs `url`
/// to take and `close` to end a handoff.
const LOCK: &str = r#"{"default":"deny","allow":["url","close"]}"#;
/// Chromium downloads a PDF instead of showing it in the tab.
const PREFERENCES: &str = r#"{"plugins":{"always_open_pdf_externally":true}}"#;
/// Flags that would replace what fox sets, the lock included.
pub const OWNED: [&str; 10] = [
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
const DASHBOARD: &str = "http://localhost:4848";
/// The first one is the default.
const ENGINES: [&str; 2] = ["chrome", "lightpanda"];
/// The first one is the default.
const INPUTS: [&str; 3] = ["human", "smooth", "instant"];
/// Longer text goes in at once, the way a person pastes it.
const LONGEST_TYPED: usize = 200;
/// Inputs a person sets with a picker, where typed letters do not work.
const PICKERS: [&str; 7] = ["color", "date", "datetime-local", "month", "range", "time", "week"];
/// Set by Ctrl-C while a script runs, and when nobody reads its output any more. The script then ends and cleans up.
pub static STOPPED: AtomicBool = AtomicBool::new(false);

pub struct Session {
    pub name: String,
    dir: PathBuf,
    engine: String,
    input: String,
}

impl Session {
    /// `engine` replaces the engine the session has used since its last close.
    pub fn open(root: &Path, name: String, engine: Option<String>, input: Option<String>) -> Result<Self> {
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
            return Err(format!("session name '{name}' may hold only letters, digits, '-' and '_'"));
        }
        let input = one_of(&INPUTS, input.unwrap_or(INPUTS[0].to_owned()))?;
        let mut session = Self { dir: root.join(&name), name, engine: String::new(), input };
        let profile = session.dir.join("profile/Default");
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&profile).map_err(at(&profile))?;
        for (file, text) in [(profile.join("Preferences"), PREFERENCES), (session.policy(), ALLOW)] {
            if !file.exists() {
                fs::write(&file, text).map_err(at(&file))?;
            }
        }
        let file = session.dir.join("engine");
        session.engine = match fs::read_to_string(&file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => ENGINES[0].to_owned(),
            text => text.map_err(at(&file))?,
        };
        if let Some(engine) = engine {
            session.switch(&engine)?;
        }
        Ok(session)
    }

    /// Uses another engine from now on, until the next close.
    pub fn switch(&mut self, engine: &str) -> Result<()> {
        let engine = one_of(&ENGINES, engine.to_owned())?;
        self.refuse_locked()?;
        if engine != self.engine {
            // The running browser keeps its engine until it is closed. Closing also saves the login.
            self.run(&["close"])?;
            let file = self.dir.join("engine");
            fs::write(&file, &engine).map_err(at(&file))?;
            self.engine = engine;
        }
        Ok(())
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
        Err(format!("agent-browser {} failed: {} {text}", args[0], error.trim()))
    }

    /// Types letter by letter with uneven pauses. A takeover stops it between two letters.
    pub fn type_by_hand(&self, selector: &str, text: &str, clear: bool) -> Result<()> {
        let mut letters = text.chars().map(|c| json(&c.to_string()));
        let first = letters.next().unwrap_or_default();
        let clear = if clear { r#""--clear","# } else { "" };
        let selector = json(selector);
        let mut batch = format!(r#"[["type",{selector},{clear}"--",{first}]"#);
        for letter in letters {
            batch += &format!(r#",["wait","{}"],["type",{selector},"--",{letter}]"#, pause());
        }
        self.run_with(&["batch", "--bail"], &(batch + "]"))?;
        Ok(())
    }

    /// The selector and text when these words are typed like by a person, and whether to clear first.
    pub fn by_hand<'a>(&self, words: &[&'a str]) -> Result<Option<(&'a str, &'a str, bool)>> {
        let (command, selector, text) = match *words {
            [command @ ("fill" | "type"), selector, "--", text] => (command, selector, text),
            [command @ ("fill" | "type"), selector, text] if !text.starts_with('-') => {
                (command, selector, text)
            }
            _ => return Ok(None),
        };
        let typed = self.input == INPUTS[0] && is_typed(text) && !self.is_picker(selector)?;
        Ok(typed.then_some((selector, text, command == "fill")))
    }

    /// Runs one command of a script and returns what it printed.
    pub fn perform(&self, words: &[&str]) -> Result<String> {
        if STOPPED.load(Ordering::Relaxed) {
            return Err("stopped".to_owned());
        }
        self.refuse_locked()?;
        for word in words.iter().take_while(|word| **word != "--") {
            let flag = word.split('=').next().unwrap_or_default();
            if OWNED.contains(&flag) || ["--session", "--engine", "--input-mode"].contains(&flag) {
                return Err(format!("a script does not set {flag}"));
            }
        }
        self.prepare(words)?;
        match self.by_hand(words)? {
            Some((selector, text, clear)) => self.type_by_hand(selector, text, clear).map(|()| String::new()),
            None => self.run(words),
        }
    }

    pub fn refuse_locked(&self) -> Result<()> {
        if self.is_locked()? {
            return Err(format!("a human has control of session '{}'", self.name));
        }
        Ok(())
    }

    /// Closes the browser and forgets its engine.
    pub fn close(&self) -> Result<()> {
        self.run(&["close"])?;
        forget_engine(&self.dir)
    }

    /// The folder that holds all sessions.
    fn root(&self) -> &Path {
        self.dir.parent().unwrap_or(&self.dir)
    }

    fn unlock(&self) -> Result<()> {
        self.set_policy(ALLOW)?;
        if !any_locked(self.root())? {
            self.run(&["dashboard", "stop"])?;
        }
        Ok(())
    }

    fn is_picker(&self, selector: &str) -> Result<bool> {
        Ok(PICKERS.contains(&self.run(&["get", "attr", selector, "type"])?.as_str()))
    }

    /// Keeps a command from reaching the page of a human in another session, and tracks closing.
    fn prepare(&self, words: &[&str]) -> Result<()> {
        let command = words.iter().find(|a| !a.starts_with('-')).map_or("", |a| *a);
        let closes = matches!(command, "close" | "quit" | "exit");
        let all = closes && words.contains(&"--all");
        if (all || command == "dashboard") && any_locked(self.root())? {
            return Err("a human has control of a session".to_owned());
        }
        if closes {
            for dir in if all { sessions(self.root())? } else { vec![self.dir.clone()] } {
                forget_engine(&dir)?;
            }
        }
        Ok(())
    }

    /// Hands the command over to agent-browser. Returns only when that fails.
    pub fn pass(&self, words: &[&str]) -> Result<()> {
        self.prepare(words)?;
        Err(not_started(self.browser().args(words).exec()))
    }

    pub fn take(&self) -> Result<()> {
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
        say(&format!("You have control of session '{}': {DASHBOARD}", self.name));
        say(&format!("Give it back in a terminal with: fox --session {} return", self.name));
        Ok(())
    }

    /// For scripts: blocks until a human runs `fox return`, however long that takes.
    pub fn handoff(&self, message: &str) -> Result<()> {
        self.refuse_locked()?;
        if let Err(error) = self.take() {
            if self.is_locked()? {
                self.unlock()?;
            }
            return Err(error);
        }
        say(message);
        let note = Command::new("notify-send")
            .args(["--app-name=fox", "--urgency=critical", "--", message])
            .arg(format!("{DASHBOARD}\nThen run in a terminal: fox --session {} return", self.name))
            .status();
        if !note.as_ref().is_ok_and(|status| status.success()) {
            eprintln!("fox: no desktop notification was shown: {note:?}");
        }
        while self.is_locked()? {
            if STOPPED.load(Ordering::Relaxed) {
                // Closed before it is unlocked, so nobody reads what the human typed.
                self.close()?;
                self.unlock()?;
                return Err("stopped".to_owned());
            }
            thread::sleep(Duration::from_millis(500));
        }
        Ok(())
    }

    /// Keeps a second script off this session for as long as the file is open.
    pub fn reserve(&self) -> Result<fs::File> {
        let path = self.dir.join("script.lock");
        let file = fs::File::create(&path).map_err(at(&path))?;
        file.try_lock().map_err(|_| format!("another script uses session '{}'", self.name))?;
        Ok(file)
    }

    pub fn is_locked(&self) -> Result<bool> {
        Ok(fs::read_to_string(self.policy()).map_err(at(&self.policy()))? == LOCK)
    }

    pub fn give_back(&self) -> Result<()> {
        // An agent runs commands without a terminal, so it does not end the takeover by itself.
        if !io::stdin().is_terminal() {
            return Err("only a human gives the page back: run this in a terminal".to_owned());
        }
        self.unlock()?;
        say(&format!("The agent has control of session '{}'.", self.name));
        Ok(())
    }
}

/// Prints a line. A reader that went away must not end a takeover or a cleanup half way.
pub fn say(text: &str) {
    if writeln!(io::stdout(), "{text}").is_err() {
        STOPPED.store(true, Ordering::Relaxed);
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

fn forget_engine(dir: &Path) -> Result<()> {
    match fs::remove_file(dir.join("engine")) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(at(dir)(e)),
        _ => Ok(()),
    }
}

fn is_typed(text: &str) -> bool {
    !text.is_empty() && text.chars().count() <= LONGEST_TYPED && !text.contains(char::is_control)
}

pub fn at(path: &Path) -> impl Fn(io::Error) -> String {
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
