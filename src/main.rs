//! `fox` runs agent-browser with a kept login, direct PDF downloads and a lock for human takeover.

use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs};

const ALLOW: &str = r#"{"default":"allow"}"#;
const LOCK: &str = r#"{"default":"deny","allow":["snapshot","get"]}"#;
/// Chromium downloads a PDF instead of showing it in the tab.
const PREFERENCES: &str = r#"{"plugins":{"always_open_pdf_externally":true}}"#;
const DASHBOARD: &str = "http://localhost:4848";
/// Flags that would replace what fox sets, the lock included.
const OWNED: [&str; 6] =
    ["--action-policy", "--config", "--idle-timeout", "--profile", "--restore", "--session-name"];
const USAGE: &str = "\
fox [--session <name>] <agent-browser command>
fox [--session <name>] take      lock the agent out and show the live page to a human
fox [--session <name>] return    give the page back to the agent";

type Result<T> = std::result::Result<T, String>;

struct Session {
    name: String,
    dir: PathBuf,
}

impl Session {
    fn open(root: &Path, name: String) -> Result<Self> {
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
            return Err(format!("session name '{name}' may hold only letters, digits, '-' and '_'"));
        }
        let session = Self { dir: root.join(&name), name };
        let profile = session.dir.join("profile/Default");
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&profile).map_err(at(&profile))?;
        for (file, text) in [(profile.join("Preferences"), PREFERENCES), (session.policy(), ALLOW)] {
            if !file.exists() {
                fs::write(&file, text).map_err(at(&file))?;
            }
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
            .env("AGENT_BROWSER_SESSION", &self.name)
            .env("AGENT_BROWSER_RESTORE", &self.name)
            .env("AGENT_BROWSER_PROFILE", self.dir.join("profile"))
            .env("AGENT_BROWSER_ACTION_POLICY", self.policy())
            .env("AGENT_BROWSER_IDLE_TIMEOUT_MS", "0")
            .env_remove("AGENT_BROWSER_STATE_EXPIRE_DAYS");
        command
    }

    fn run(&self, args: &[&str]) -> Result<()> {
        let output = self.browser().args(args).output().map_err(not_started)?;
        if output.status.success() {
            return Ok(());
        }
        let error = String::from_utf8_lossy(&output.stderr);
        Err(format!("agent-browser {} failed: {}", args.join(" "), error.trim()))
    }

    fn take(&self) -> Result<()> {
        self.set_policy(LOCK)?;
        // Commands of one session run in order, so this returns once the agent's last action is done.
        self.run(&["get", "url"])
            .and_then(|()| self.run(&["dashboard", "start"]))
            .map_err(|e| format!("session '{}' is locked, but {e}", self.name))?;
        println!("You have control of session '{}': {DASHBOARD}", self.name);
        println!("Give it back with: fox --session {} return", self.name);
        Ok(())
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

/// Takes `--session` out of the arguments and refuses the flags fox owns.
fn split(args: Vec<String>) -> Result<(Option<String>, Vec<String>)> {
    let (mut session, mut rest) = (None, Vec::new());
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let flag = arg.split('=').next().unwrap_or_default();
        if OWNED.contains(&flag) {
            return Err(format!("{flag} is set by fox"));
        }
        if arg == "--session" {
            session = Some(args.next().ok_or("--session needs a name")?);
        } else if let Some(name) = arg.strip_prefix("--session=") {
            session = Some(name.to_owned());
        } else {
            rest.push(arg);
        }
    }
    Ok((session, rest))
}

fn run() -> Result<()> {
    let (session, args) = split(env::args().skip(1).collect())?;
    if args.is_empty() {
        return Err(USAGE.to_owned());
    }
    let root = match env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        Some(data) => PathBuf::from(data),
        None => PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?).join(".local/share"),
    }
    .join("fox");
    let name = session.or_else(|| env::var("AGENT_BROWSER_SESSION").ok()).unwrap_or("default".into());
    let session = Session::open(&root, name)?;
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["take"] => session.take(),
        ["return"] => session.give_back(&root),
        ["take" | "return", ..] => Err(USAGE.to_owned()),
        _ => {
            if args.iter().any(|a| a == "--all") {
                let held = locked(&root)?;
                if !held.is_empty() {
                    return Err(format!("a human has control of: {}", held.join(", ")));
                }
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
