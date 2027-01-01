//! One browser session: its folder, engine, lock and commands. The folder lives as long as the browser.

use std::ffi::OsString;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, BufRead, BufReader, IsTerminal, Read, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use std::{env, fs, mem, thread};

use serde_json::{Value, json};

use crate::engine::{self, Ability, Engine};
use crate::{Result, logins, split, view};

/// The variable with the policy file. Everything a session starts inherits it.
const MARK: &str = "AGENT_BROWSER_ACTION_POLICY";
const ALLOW: &str = r#"{"default":"allow"}"#;
/// Reading is refused too, because the page may hold a password the human types. `take` needs `url`.
const LOCK: &str = r#"{"default":"deny","allow":["url"]}"#;
/// While one button of the live page works.
const BUTTON: &str =
    r#"{"default":"deny","allow":["url","navigate","back","forward","reload","tab_switch","tab_list"]}"#;
/// While the live page asks whether the human tapped a text field.
const QUESTION: &str = r#"{"default":"deny","allow":["evaluate"]}"#;
/// Ends a stopped handoff: the page is closed before anybody can read it.
const CLOSING: &str = r#"{"default":"deny","allow":["close"]}"#;
/// `return` keeps the login before the agent may go on.
const SAVING: &str = r#"{"default":"deny","allow":["state_save","url"]}"#;
/// Chromium downloads a PDF instead of showing it in the tab.
const PREFERENCES: &str = r#"{"plugins":{"always_open_pdf_externally":true}}"#;
/// Commands that work on the open page. Without one agent-browser would start an empty browser.
const NEEDS_PAGE: [&str; 43] = [
    "back",
    "check",
    "clipboard",
    "click",
    "console",
    "cookies",
    "dblclick",
    "dialog",
    "diff",
    "download",
    "drag",
    "errors",
    "eval",
    "fill",
    "find",
    "focus",
    "forward",
    "frame",
    "get",
    "highlight",
    "hover",
    "is",
    "keyboard",
    "keydown",
    "keyup",
    "mouse",
    "pdf",
    "press",
    "pushstate",
    "reload",
    "screenshot",
    "scroll",
    "scrollintoview",
    "select",
    "snapshot",
    "storage",
    "tab",
    "tap",
    "trace",
    "type",
    "uncheck",
    "upload",
    "wait",
];
/// What agent-browser says about an address that is a file.
const IS_FILE: &str = "ERR_ABORTED";
const IS_FILE_HINT: &str = "The address may be a file. Save it with: fox download-url <url> <file>";
/// The first one is the default.
const INPUTS: [&str; 3] = ["human", "smooth", "instant"];
/// Longer text goes in at once, the way a person pastes it.
const LONGEST_TYPED: usize = 200;
/// Inputs a person sets with a picker, where typed letters do not work.
const PICKERS: [&str; 7] = ["color", "date", "datetime-local", "month", "range", "time", "week"];
/// The shared logins as they were when the browser started.
const BEFORE: &str = "before.json";
/// Held while a browser starts or its folder is removed.
const START_LOCK: &str = "start.lock";
/// Held by whoever changes the lock of a takeover, so that Done, `return` and a time limit do not mix.
/// It is taken before `START_LOCK`, never after.
const TURN_LOCK: &str = "turn.lock";
/// Held as long as a script uses the session.
const SCRIPT_LOCK: &str = "script.lock";
/// Names the folder with the socket of the daemon.
const SOCKETS: &str = "sockets";
/// What a human was asked to do.
const MESSAGE: &str = "message";
/// A page that is still working on a command does not tell its address in this time.
const PATIENCE: Duration = Duration::from_secs(2);
/// A browser that was told to close is gone within this time.
const CLOSE_TIME: Duration = Duration::from_secs(15);
/// A notification is sent within this time.
const NOTIFY_TIME: Duration = Duration::from_secs(30);
/// Set by Ctrl-C while a script runs, and when nobody reads its output any more. The script then ends and cleans up.
pub static STOPPED: AtomicBool = AtomicBool::new(false);

pub struct Session {
    pub name: String,
    dir: PathBuf,
    pub engine: Engine,
    /// A browser that is only tried out never gets the kept logins.
    is_trial: bool,
    input: String,
}

impl Session {
    /// `engine` replaces the engine the open browser uses.
    pub fn open(root: &Path, name: String, engine: Option<String>, input: Option<String>) -> Result<Self> {
        if !is_name(&name) {
            return Err(format!("session name '{name}' may hold only letters, digits, '-' and '_'"));
        }
        let input = one_of(&INPUTS, input.unwrap_or(INPUTS[0].to_owned()))?;
        let dir = root.join(&name);
        let used = if running(&dir).is_some() { engine_of(&dir)? } else { Engine::load(engine::DEFAULT)? };
        let mut session = Self { dir, name, engine: used, input, is_trial: false };
        if let Some(engine) = engine {
            session.switch(&engine)?;
        }
        Ok(session)
    }

    /// The session of a folder.
    pub fn of(dir: &Path) -> Result<Self> {
        let name = dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
        Self::open(dir.parent().unwrap_or(dir), name, None, None)
    }

    /// A new session that tries an engine out.
    pub fn trial(root: &Path, engine: Engine) -> Result<Self> {
        let name = format!("doctor-{}-{}", engine.name, process::id());
        Ok(Self { engine, is_trial: true, ..Self::open(root, name, None, None)? })
    }

    /// Another session for the same script.
    pub fn sibling(&self, number: usize) -> Result<Self> {
        Self::open(
            self.root(),
            format!("{}-{number}", self.name),
            Some(self.engine.name.clone()),
            Some(self.input.clone()),
        )
    }

    /// Uses another engine from now on. An open browser is replaced, and its login goes along.
    pub fn switch(&mut self, engine: &str) -> Result<()> {
        let engine = Engine::load(engine)?;
        self.refuse_locked()?;
        self.drop_dead()?;
        if engine == self.engine {
            return Ok(());
        }
        if running(&self.dir).is_none() {
            self.engine = engine;
            return Ok(());
        }
        self.replace_locked(engine)
    }

    /// The same engine again, with the login it has now.
    pub fn restart(&mut self) -> Result<()> {
        self.refuse_locked()?;
        self.replace_locked(self.engine.clone())
    }

    fn replace_locked(&mut self, engine: Engine) -> Result<()> {
        let starting = claim(&self.dir, START_LOCK, true)?;
        let replaced = self.replace(engine);
        drop(starting);
        settle(&self.dir)?;
        replaced
    }

    /// Closes the browser and starts the other engine with the login of the first. When that fails,
    /// the first one starts again, because an agent's login is nowhere else.
    fn replace(&mut self, engine: Engine) -> Result<()> {
        // The file stays as it was behind an engine that knows no login.
        if self.is_open() && self.engine.can(Ability::Login) {
            let start = start_file(&self.dir);
            Self::call(self.own_browser(), &["state", "save", &start.to_string_lossy()], "")?;
        }
        self.end()?;
        let old = mem::replace(&mut self.engine, engine);
        let Err(error) = self.begin() else { return Ok(()) };
        self.end()?;
        self.engine = old;
        self.begin()?;
        Err(format!("{error}\nSession '{}' goes on in {} with an empty page", self.name, self.engine.name))
    }

    /// Starts the browser now, because a folder without a browser is removed.
    fn begin(&self) -> Result<()> {
        self.prepare()?;
        Self::call(self.browser(), &["open", "about:blank"], "").map(drop)
    }

    /// Ends the browser and keeps the folder.
    fn end(&self) -> Result<()> {
        if let Some(pid) = running(&self.dir) {
            Self::call(self.own_browser(), &["close"], "")?;
            wait_for_end(pid)?;
        }
        stop_engine(&self.dir, false)
    }

    /// The daemon goes on when an engine that fox started has ended. Then the session ends too.
    fn drop_dead(&self) -> Result<()> {
        if self.is_open() && engine::is_dead(&self.dir) && !self.is_locked()? {
            let starting = claim(&self.dir, START_LOCK, true)?;
            let ended = self.end();
            drop(starting);
            ended.and(settle(&self.dir))?;
        }
        Ok(())
    }

    /// An empty profile for the engine of this session. An engine that agent-browser does not start
    /// itself is started here.
    fn prepare(&self) -> Result<()> {
        let profile = engine::profile(&self.dir);
        if profile.exists() {
            fs::remove_dir_all(&profile).map_err(at(&profile))?;
        }
        let folder = profile.join("Default");
        private_folder(&folder)?;
        // A later change of its file does not count for an open browser.
        let engine = serde_json::to_string(&self.engine).map_err(|e| e.to_string())?;
        for (file, text) in
            [(folder.join("Preferences"), PREFERENCES), (self.dir.join("engine"), engine.as_str())]
        {
            fs::write(&file, text).map_err(at(&file))?;
        }
        if !self.engine.can(Ability::Login) {
            eprintln!("fox: {} starts without the kept logins", self.engine.name);
        }
        self.engine.start(&self.dir, (MARK, &self.policy()))
    }

    /// Fills the folder for a browser that is about to start.
    fn fill_folder(&self) -> Result<()> {
        // A new folder would open the lock.
        self.refuse_locked()?;
        sweep(self.root(), &self.dir)?;
        empty(&self.dir)?;
        let (file, sockets) = (self.dir.join(SOCKETS), socket_dir(&self.dir));
        fs::write(&file, sockets.as_os_str().as_bytes()).map_err(at(&file))?;
        self.set_policy(ALLOW)?;
        let start = start_file(&self.dir);
        let folder = start.parent().unwrap_or(&start);
        private_folder(folder)?;
        // agent-browser may have made it, open to others.
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).map_err(at(folder))?;
        let state = if self.is_trial { None } else { logins::load(self.root())? };
        if let Some(state) = state {
            for file in [self.dir.join(BEFORE), start] {
                fs::write(&file, &state).map_err(at(&file))?;
            }
        }
        self.prepare()
    }

    fn policy(&self) -> PathBuf {
        policy(&self.dir)
    }

    /// Replaces the policy in one step, because agent-browser reads it before every command.
    fn set_policy(&self, text: &str) -> Result<()> {
        let new = self.dir.join("policy.new");
        fs::write(&new, text).map_err(at(&new))?;
        fs::rename(&new, self.policy()).map_err(at(&new))
    }

    fn browser(&self) -> Command {
        self.set_up(Command::new("agent-browser"))
    }

    /// For what fox itself asks an open browser. agent-browser starts the browser again, with an empty
    /// page, when the settings of the caller or of the folder it works in differ from the ones of its start.
    fn own_browser(&self) -> Command {
        let mut command = Command::new("agent-browser");
        command.current_dir(&self.dir);
        for (name, _) in env::vars_os() {
            let text = name.to_string_lossy().to_ascii_uppercase();
            if text.starts_with("AGENT_BROWSER_") || text.ends_with("_PROXY") {
                command.env_remove(&name);
            }
        }
        self.set_up(command)
    }

    fn set_up(&self, mut command: Command) -> Command {
        command
            .args(["--input-mode", &self.input])
            .env("PATH", tool_path())
            .env("AGENT_BROWSER_SESSION", &self.name)
            .env("AGENT_BROWSER_SOCKET_DIR", socket_dir(&self.dir))
            .env(MARK, self.policy())
            .env("AGENT_BROWSER_IDLE_TIMEOUT_MS", "0")
            // Files that `download` did not ask for go away with the browser.
            .env("AGENT_BROWSER_DOWNLOAD_PATH", self.dir.join("downloads"))
            .env_remove("AGENT_BROWSER_NAMESPACE")
            // These would drive a browser that fox did not start.
            .env_remove("AGENT_BROWSER_CDP")
            .env_remove("AGENT_BROWSER_AUTO_CONNECT")
            .env_remove("AGENT_BROWSER_PROVIDER")
            .env_remove("AGENT_BROWSER_RESTORE")
            .env_remove("AGENT_BROWSER_STATE")
            // The daemon would seal the state that fox reads.
            .env_remove("AGENT_BROWSER_ENCRYPTION_KEY")
            .env_remove("AGENT_BROWSER_PROFILE");
        if self.engine.can(Ability::Login) {
            // The browser starts with `start_file` and never writes it.
            command.env("AGENT_BROWSER_RESTORE", &self.name).env("AGENT_BROWSER_RESTORE_SAVE", "never");
        }
        self.engine.choose(&mut command, &self.dir);
        command
    }

    /// Runs `work`, with a filled folder when it is what starts the browser, and removes the folder
    /// of a browser that is gone afterwards.
    fn with_browser<T>(&self, words: &[&str], work: impl FnOnce(Command) -> Result<T>) -> Result<T> {
        self.drop_dead()?;
        let starting = if running(&self.dir).is_none() || closes(words) {
            claim(&self.dir, START_LOCK, true)?
        } else {
            None
        };
        let old = running(&self.dir);
        if old.is_none() && !asks_help(words) && commands(words).iter().any(|word| NEEDS_PAGE.contains(word))
        {
            drop(starting);
            settle(&self.dir)?;
            return Err(format!(
                "session '{}' has no open page: it was never opened, or its browser ended. Start with: open <url>",
                self.name
            ));
        }
        let filled = if old.is_none() && !closes(words) { self.fill_folder() } else { Ok(()) };
        let done = filled.and_then(|()| work(self.browser()));
        let ended = match old {
            Some(pid) if closes(words) && done.is_ok() => {
                wait_for_end(pid).and_then(|()| stop_engine(&self.dir, false))
            }
            _ => Ok(()),
        };
        drop(starting);
        ended.and(settle(&self.dir))?;
        done
    }

    /// Runs a command to its end and returns what it printed.
    fn run(&self, args: &[&str]) -> Result<String> {
        self.run_with(args, "")
    }

    fn run_with(&self, args: &[&str], input: &str) -> Result<String> {
        self.with_browser(args, |browser| Self::call(browser, args, input))
    }

    fn call(mut browser: Command, args: &[&str], input: &str) -> Result<String> {
        plain(&mut browser, args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = browser.spawn().map_err(|e| not_started(&e))?;
        // A command that does not read its input closes it, so a failed write says nothing.
        let _ = child.stdin.take().map(|mut stdin| stdin.write_all(input.as_bytes()));
        let output = child.wait_with_output().map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if output.status.success() {
            return Ok(text);
        }
        let error = String::from_utf8_lossy(&output.stderr);
        let error: Vec<&str> = error.lines().filter(|line| !is_noise(line)).collect();
        let mut error = format!("agent-browser {} failed: {} {text}", args[0], error.join("\n").trim());
        if error.contains(IS_FILE) {
            error = format!("{error}\n{IS_FILE_HINT}");
        }
        Err(error)
    }

    /// Types a short `fill` or `type` letter by letter with uneven pauses, and says whether it did.
    /// A takeover stops it between two letters.
    pub fn type_by_hand(&self, words: &[&str]) -> Result<bool> {
        let (command, selector, text) = match *words {
            [command @ ("fill" | "type"), selector, "--", text] => (command, selector, text),
            [command @ ("fill" | "type"), selector, text] if !text.starts_with('-') => {
                (command, selector, text)
            }
            _ => return Ok(false),
        };
        if self.input != INPUTS[0] || !is_typed(text) || self.is_picker(selector)? {
            return Ok(false);
        }
        let mut batch = Vec::new();
        for letter in text.chars() {
            if !batch.is_empty() {
                batch.push(json!(["wait", pause().to_string()]));
            }
            batch.push(if batch.is_empty() && command == "fill" {
                json!(["type", selector, "--clear", "--", letter])
            } else {
                json!(["type", selector, "--", letter])
            });
        }
        self.run_with(&["batch", "--bail"], &Value::from(batch).to_string())?;
        Ok(true)
    }

    /// Runs one command of a script and returns what it printed.
    pub fn perform(&self, words: &[&str]) -> Result<String> {
        if STOPPED.load(Ordering::Relaxed) {
            return Err("stopped".to_owned());
        }
        self.refuse_locked()?;
        let flags = split(words.iter().map(ToString::to_string))?;
        if flags.session.or(flags.engine).or(flags.input).is_some() {
            return Err("a script does not set --session, --engine or --input-mode".to_owned());
        }
        if self.type_by_hand(words)? {
            return Ok(String::new());
        }
        self.guard(words)?;
        self.run(words)
    }

    pub fn refuse_locked(&self) -> Result<()> {
        if self.is_locked()? {
            return Err(format!("a human has control of session '{}'", self.name));
        }
        Ok(())
    }

    pub fn close(&self) -> Result<()> {
        self.with_browser(&["close"], |_| Self::call(self.own_browser(), &["close"], "")).map(drop)
    }

    pub fn is_open(&self) -> bool {
        running(&self.dir).is_some()
    }

    /// Everything in it goes away with the browser.
    pub fn folder(&self) -> &Path {
        &self.dir
    }

    /// The folder that holds all sessions.
    fn root(&self) -> &Path {
        self.dir.parent().unwrap_or(&self.dir)
    }

    fn unlock(&self) -> Result<()> {
        // Only a locked page answers, so this comes before the lock opens.
        let was_shown = view::is_shown(&self.dir);
        self.set_policy(ALLOW)?;
        remove(&self.dir.join(MESSAGE))?;
        view::hide(&self.dir, was_shown)?;
        settle(&self.dir)
    }

    /// Adds the login a human made to the ones all sessions share. Returns the sites that changed.
    fn keep_login(&self) -> Result<Vec<String>> {
        self.engine.need(Ability::Login)?;
        let (before, now) = (self.dir.join(BEFORE), self.dir.join("now.json"));
        let url = Self::call(self.own_browser(), &["get", "url"], "")?;
        Self::call(self.own_browser(), &["state", "save", &now.to_string_lossy()], "")?;
        let start = match fs::read(&before) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            start => Some(start.map_err(at(&before))?),
        };
        let state = fs::read(&now).map_err(at(&now))?;
        let sites = logins::add(self.root(), start.as_deref(), &state, &url);
        // The next return compares with what is kept now, so a later sign-out in this browser counts.
        if sites.is_ok() {
            fs::rename(&now, &before).map_err(at(&now))?;
        } else {
            remove(&now)?;
        }
        sites
    }

    fn is_picker(&self, selector: &str) -> Result<bool> {
        Ok(PICKERS.contains(&self.run(&["get", "attr", selector, "type"])?.as_str()))
    }

    /// Keeps a command from reaching the page of a human in another session.
    fn guard(&self, words: &[&str]) -> Result<()> {
        let commands = commands(words);
        // The arguments of a batch are whole commands.
        let is_connect = |word: &&str| word.split_whitespace().next() == Some("connect");
        if commands.iter().any(is_connect) || commands.contains(&"batch") && words.iter().any(is_connect) {
            return Err("fox drives only the browsers it starts, so there is no connect".to_owned());
        }
        if commands.contains(&"download") && !asks_help(words) {
            self.engine.need(Ability::Download)?;
        }
        // A batch hides its commands, and the live page of every session is open to any browser.
        let reaches = closes_all(words)
            || commands.iter().any(|word| matches!(*word, "batch" | "dashboard"))
            || words.iter().any(|word| word.contains(view::PORT));
        if reaches && any_locked(self.root())? {
            return Err("a human has control of a session".to_owned());
        }
        Ok(())
    }

    /// Hands the command over to agent-browser and ends with its exit code.
    pub fn pass(&self, words: &[&str]) -> Result<()> {
        self.guard(words)?;
        if closes(words) && closes_all(words) {
            // One by one, because each may have its own socket folder. agent-browser closes what is not of fox.
            let all = sessions(self.root())?;
            let open = all.iter().filter(|dir| running(dir).is_some() && policy(dir).exists());
            let closed: Vec<_> = open.map(|dir| Self::of(dir)?.close()).collect();
            closed.into_iter().collect::<Result<()>>()?;
        }
        // `read` fetches a page without a browser, but it starts the daemon.
        let is_read = commands(words).contains(&"read") && !self.is_open();
        let status = self.with_browser(words, |mut browser| {
            let status = show(browser.args(words))?;
            if closes(words) && !status.success() {
                return Err("the browser was not closed".to_owned());
            }
            Ok(status)
        })?;
        if is_read && self.is_open() {
            self.close()?;
        }
        if !status.success() {
            process::exit(status.code().unwrap_or(1));
        }
        Ok(())
    }

    pub fn take(&self) -> Result<()> {
        self.engine.need(Ability::Takeover)?;
        self.drop_dead()?;
        if running(&self.dir).is_none() {
            self.run(&["open", "about:blank"])?;
        }
        let turn = claim(&self.dir, TURN_LOCK, true)?;
        let starting = claim(&self.dir, START_LOCK, true)?;
        // The agent may have closed the browser or changed its engine until now.
        if !self.is_open() {
            drop((turn, starting));
            settle(&self.dir)?;
            return Err(format!("the browser of session '{}' just closed", self.name));
        }
        let now = Self::of(&self.dir)?;
        now.engine.need(Ability::Takeover)?;
        self.set_policy(LOCK)?;
        // Commands of one session run in order, so this returns once the agent's last action is done.
        Self::call(now.own_browser(), &["get", "url"], "")
            .and_then(|_| view::show(&self.dir))
            .map_err(|e| format!("session '{}' is locked, but {e}", self.name))?;
        say(&format!("You have control of session '{}': {}", self.name, self.live_page()));
        say(&format!("Give it back there with Done, or in a terminal: fox --session {} return", self.name));
        Ok(())
    }

    fn live_page(&self) -> String {
        view::address(&self.dir).unwrap_or_default()
    }

    /// Runs what the human asked for on the live page.
    pub fn act(&self, words: &[&str]) -> Result<String> {
        self.let_through(BUTTON, words)
    }

    /// Runs one fixed question of the live page about the open page.
    pub fn ask(&self, script: &str) -> Result<String> {
        self.let_through(QUESTION, &["eval", script])
    }

    /// One command through the lock.
    fn let_through(&self, policy: &str, words: &[&str]) -> Result<String> {
        let _turn = claim(&self.dir, TURN_LOCK, true)?;
        let _starting = claim(&self.dir, START_LOCK, true)?;
        // Without a browser agent-browser would start an empty one.
        if !self.is_locked()? || !self.is_open() || engine::is_dead(&self.dir) {
            return Err("the browser is gone".to_owned());
        }
        self.set_policy(policy)?;
        let done = Self::call(self.own_browser(), words, "");
        self.set_policy(LOCK)?;
        done
    }

    /// For scripts: blocks until a human runs `fox return`. Without a limit that may take forever.
    pub fn handoff(&self, message: &str, limit: Option<Duration>) -> Result<()> {
        self.refuse_locked()?;
        let file = self.dir.join(MESSAGE);
        if let Err(error) = self.take().and_then(|()| fs::write(&file, message).map_err(at(&file))) {
            if self.is_locked()? {
                self.unlock()?;
            }
            return Err(error);
        }
        say(message);
        let task = format!("{}\nPress Done there when you are ready", self.live_page());
        if let Err(error) = notify(message, &task) {
            eprintln!("fox: nobody was notified: {error}");
        }
        let start = Instant::now();
        while self.is_locked()? {
            let is_late = limit.is_some_and(|limit| start.elapsed() > limit);
            if is_late || STOPPED.load(Ordering::Relaxed) {
                // The human may just give the page back, and that counts.
                let _turn = claim(&self.dir, TURN_LOCK, true)?;
                if !self.is_locked()? {
                    break;
                }
                self.set_policy(CLOSING)?;
                self.close()?;
                self.unlock()?;
                return Err(if is_late { "nobody gave the page back in time" } else { "stopped" }.to_owned());
            }
            thread::sleep(Duration::from_millis(500));
        }
        Ok(())
    }

    /// Keeps a second script off this session for as long as the file is open.
    pub fn reserve(&self) -> Result<fs::File> {
        // `status` and a cleanup hold the lock for a moment.
        for _ in 0..5 {
            if let Some(file) = claim(&self.dir, SCRIPT_LOCK, false)? {
                return Ok(file);
            }
            thread::sleep(Duration::from_millis(50));
        }
        Err(format!("another script uses session '{}'", self.name))
    }

    /// Ends the work of a script: closes the browser, unless a human has the page.
    pub fn finish(&self, reserved: fs::File) -> Result<()> {
        let closed = if self.is_locked()? { Ok(()) } else { self.close() };
        remove(&self.dir.join(SCRIPT_LOCK))?;
        drop(reserved);
        settle(&self.dir)?;
        closed
    }

    pub fn is_locked(&self) -> Result<bool> {
        locked(&self.dir).map_err(at(&self.policy()))
    }

    /// Lets the agent go on and tells what was kept.
    pub fn give_back(&self) -> Result<String> {
        let nobody = || format!("nobody took session '{}'", self.name);
        if !self.is_locked()? {
            return Err(nobody());
        }
        let _turn = claim(&self.dir, TURN_LOCK, true)?;
        if !self.is_locked()? {
            settle(&self.dir)?;
            return Err(nobody());
        }
        self.set_policy(SAVING)?;
        let kept = if running(&self.dir).is_some() {
            self.keep_login()
        } else {
            Err("the browser is gone".to_owned())
        };
        self.unlock()?;
        let done = format!("The agent has control of session '{}'.", self.name);
        match kept {
            Ok(sites) if sites.is_empty() => Ok(done),
            Ok(sites) => Ok(format!("{done}\nKept for all sessions: {}", sites.join(", "))),
            Err(e) => Err(format!("{done}\nBut the login is not kept for later: {e}")),
        }
    }
}

/// Lets Ctrl-C and `kill` end a script or a handoff with its cleanup.
pub fn stop_on_signal() -> Result<()> {
    ctrlc::set_handler(|| STOPPED.store(true, Ordering::Relaxed)).map_err(|e| e.to_string())
}

/// An agent runs commands without a terminal, so it does not do by mistake what only a human decides.
pub fn only_human() -> Result<()> {
    if io::stdin().is_terminal() {
        return Ok(());
    }
    Err("only a human does this: run it in a terminal".to_owned())
}

/// Text of a page without the characters that control a terminal.
pub fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect()
}

/// The daemon reports on every start where its state comes from. That is the work of fox.
fn is_noise(line: &str) -> bool {
    line.starts_with("[agent-browser] ") && (line.contains("restore: ") || line.contains("save: "))
}

/// Runs agent-browser and shows what it prints, without control characters.
fn show(browser: &mut Command) -> Result<process::ExitStatus> {
    let mut child =
        browser.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| not_started(&e))?;
    let (output, errors) = (child.stdout.take(), child.stderr.take());
    let is_file = thread::scope(|scope| {
        let errors = scope.spawn(|| relay(errors, io::stderr()));
        relay(output, io::stdout());
        errors.join().unwrap_or(false)
    });
    let status = child.wait().map_err(|e| e.to_string())?;
    if is_file && !status.success() {
        eprintln!("fox: {IS_FILE_HINT}");
    }
    Ok(status)
}

/// Copies line by line and tells whether agent-browser found a file where it wanted a page.
fn relay(from: Option<impl Read>, mut to: impl Write) -> bool {
    let (mut is_file, mut line) = (false, Vec::new());
    let Some(mut from) = from.map(BufReader::new) else { return false };
    while from.read_until(b'\n', &mut line).is_ok_and(|size| size > 0) {
        let text = String::from_utf8_lossy(&line);
        is_file |= text.contains(IS_FILE);
        if !is_noise(&text) && to.write_all(clean(&text).as_bytes()).and_then(|()| to.flush()).is_err() {
            break;
        }
        line.clear();
    }
    is_file
}

/// Tells a human that a page waits. `FOX_NOTIFY` is a shell command that gets the message and what
/// to do as `$1` and `$2`, for people who are not at this desktop.
fn notify(message: &str, task: &str) -> Result<()> {
    let own = env::var("FOX_NOTIFY").ok().filter(|command| !command.is_empty());
    let (name, mut command) = if let Some(own) = &own {
        let mut shell = Command::new("sh");
        shell.args(["-c", own, "fox"]);
        ("FOX_NOTIFY", shell)
    } else {
        let mut desktop = Command::new("notify-send");
        desktop.args(["--app-name=fox", "--urgency=critical", "--"]);
        ("notify-send", desktop)
    };
    let mut child = command
        .args([message, task])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(|e| format!("{name}: {e}"))?;
    if wait_until(NOTIFY_TIME, || has_ended(&mut child), name).is_err() {
        // The shell and what it started.
        let _ = Command::new("kill").args(["-9", "--", &format!("-{}", child.id())]).status();
    }
    match child.wait() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{name} ended with {status}")),
        Err(e) => Err(format!("{name}: {e}")),
    }
}

/// Where fox looks for its tools: first in the folder that `install.sh` fills, next to `bin`.
pub fn tool_path() -> OsString {
    let exe = env::current_exe().unwrap_or_default();
    // Next to any other folder, such as an unpacked archive, `lib` may belong to somebody else.
    let bin = exe.parent().filter(|folder| folder.ends_with("bin"));
    let own = bin.and_then(Path::parent).map(|folder| folder.join("lib/fox"));
    let known = env::var_os("PATH").unwrap_or_default();
    let all: Vec<PathBuf> = own.into_iter().chain(env::split_paths(&known)).collect();
    env::join_paths(all).unwrap_or(known)
}

/// Prints a line. A reader that went away must not end a takeover or a cleanup half way.
pub fn say(text: &str) {
    if writeln!(io::stdout(), "{}", clean(text)).is_err() {
        STOPPED.store(true, Ordering::Relaxed);
    }
}

/// Milliseconds between two key presses.
fn pause() -> u64 {
    60 + RandomState::new().build_hasher().finish() % 120
}

/// A name that is safe as a file name.
pub fn is_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
}

fn one_of(known: &[&str], value: String) -> Result<String> {
    if known.contains(&value.as_str()) {
        return Ok(value);
    }
    Err(format!("'{value}' is not one of: {}", known.join(", ")))
}

/// The words that can be the command. A word after a flag may also be the value of that flag.
fn commands<'a>(words: &[&'a str]) -> Vec<&'a str> {
    let mut found = Vec::new();
    for (index, word) in words.iter().enumerate().filter(|(_, word)| !word.starts_with('-')) {
        found.push(*word);
        if index == 0 || !words[index - 1].starts_with('-') {
            break;
        }
    }
    found
}

fn closes(words: &[&str]) -> bool {
    commands(words).iter().any(|word| matches!(*word, "close" | "quit" | "exit")) && !asks_help(words)
}

fn asks_help(words: &[&str]) -> bool {
    words.iter().any(|word| matches!(*word, "--help" | "-h"))
}

fn closes_all(words: &[&str]) -> bool {
    words.contains(&"--all") && words.iter().any(|word| matches!(*word, "close" | "quit" | "exit"))
}

pub fn remove(file: &Path) -> Result<()> {
    match fs::remove_file(file) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(at(file)(e)),
        _ => Ok(()),
    }
}

fn is_typed(text: &str) -> bool {
    !text.is_empty() && text.chars().count() <= LONGEST_TYPED && !text.contains(char::is_control)
}

pub fn at(path: &Path) -> impl Fn(io::Error) -> String {
    move |e| format!("{}: {e}", path.display())
}

/// Makes a folder, and the ones above it, that only this user can open.
pub fn private_folder(folder: &Path) -> Result<()> {
    fs::DirBuilder::new().recursive(true).mode(0o700).create(folder).map_err(at(folder))
}

/// Adds a command whose answer fox reads.
fn plain<'a>(browser: &'a mut Command, args: &[&str]) -> &'a mut Command {
    // These change how the answer looks.
    browser.env_remove("AGENT_BROWSER_JSON").env_remove("AGENT_BROWSER_CONTENT_BOUNDARIES");
    // A project's agent-browser.json may ask for JSON too.
    if !args.contains(&"--json") {
        browser.args(["--json", "false"]);
    }
    browser.args(args)
}

fn not_started(e: &io::Error) -> String {
    format!("agent-browser did not start: {e}. Is it on PATH?")
}

/// The folders of all sessions.
pub fn sessions(root: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    match fs::read_dir(root) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        entries => {
            for entry in entries.map_err(at(root))? {
                let path = entry.map_err(at(root))?.path();
                if path.is_dir() {
                    found.push(path);
                }
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Where agent-browser keeps the files of the session's daemon. The folder remembers it, because
/// another caller, such as cron, may have another environment.
fn socket_dir(dir: &Path) -> PathBuf {
    if let Ok(known) = fs::read(dir.join(SOCKETS)) {
        return OsString::from_vec(known).into();
    }
    let set = |name| env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    set("AGENT_BROWSER_SOCKET_DIR")
        .or_else(|| set("XDG_RUNTIME_DIR").map(|dir| dir.join("agent-browser")))
        .unwrap_or_else(|| set("HOME").unwrap_or_default().join(".agent-browser"))
}

/// The process of the session's daemon, which ends together with its browser.
pub fn running(dir: &Path) -> Option<u32> {
    let pid = fs::read_to_string(daemon_file(dir, "pid")).ok()?.trim().parse().ok()?;
    is_daemon(pid).then_some(pid)
}

pub fn daemon_file(dir: &Path, kind: &str) -> PathBuf {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    socket_dir(dir).join(format!("{name}.{kind}"))
}

fn is_daemon(pid: u32) -> bool {
    // The number may belong to another program by now.
    fs::read_link(format!("/proc/{pid}/exe")).is_ok_and(|path| is_agent_browser(&path))
}

fn is_agent_browser(program: &Path) -> bool {
    program.file_name().is_some_and(|name| name.to_string_lossy().starts_with("agent-browser"))
}

fn wait_for_end(pid: u32) -> Result<()> {
    wait_until(CLOSE_TIME, || !is_daemon(pid), &format!("the browser of process {pid}"))
}

pub fn wait_until(limit: Duration, mut is_over: impl FnMut() -> bool, what: &str) -> Result<()> {
    let start = Instant::now();
    while !is_over() {
        if start.elapsed() > limit {
            return Err(format!("{what} did not end"));
        }
        thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

pub fn has_ended(child: &mut Child) -> bool {
    !matches!(child.try_wait(), Ok(None))
}

/// Waits for a lock that all sessions share.
pub fn hold(root: &Path, name: &str) -> Result<fs::File> {
    let path = root.join(name);
    let file = fs::File::create(&path).map_err(at(&path))?;
    file.lock().map_err(at(&path))?;
    Ok(file)
}

/// The address of the open page, None when the session is busy or its browser just closes.
pub fn address(dir: &Path) -> Result<Option<String>> {
    // Without the lock the question could start a new browser.
    let Some(_starting) = claim(dir, START_LOCK, false)? else { return Ok(None) };
    if running(dir).is_none() {
        return Ok(None);
    }
    let mut browser = Session::of(dir)?.own_browser();
    plain(&mut browser, &["get", "url"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = browser.spawn().map_err(|e| not_started(&e))?;
    if wait_until(PATIENCE, || has_ended(&mut child), "the question").is_err() {
        child.kill().and_then(|()| child.wait()).map_err(|e| e.to_string())?;
        return Ok(None);
    }
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    Ok(Some(String::from_utf8_lossy(&output.stdout).trim().to_owned()))
}

/// Locks a file of a session. None when another process has it and `wait` is false.
fn claim(dir: &Path, name: &str, wait: bool) -> Result<Option<fs::File>> {
    let path = dir.join(name);
    loop {
        private_folder(dir)?;
        let file = match fs::File::create(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            file => file.map_err(at(&path))?,
        };
        if wait {
            file.lock().map_err(at(&path))?;
        } else {
            match file.try_lock() {
                Err(fs::TryLockError::WouldBlock) => return Ok(None),
                locked => locked.map_err(|e| format!("{}: {e}", path.display()))?,
            }
        }
        // The folder may have been removed before the lock was ours.
        let mine = file.metadata().map_err(at(&path))?.ino();
        if fs::metadata(&path).is_ok_and(|there| there.ino() == mine) {
            return Ok(Some(file));
        }
    }
}

/// Removes the folder of a session whose browser is gone, its logins included.
fn settle(dir: &Path) -> Result<()> {
    let is_over = || running(dir).is_none() && dir.exists() && !locked(dir).unwrap_or(true);
    if is_over() {
        let _starting = claim(dir, START_LOCK, true)?;
        if is_over() {
            empty(dir)?;
            remove(&dir.join(START_LOCK))?;
            // It stays while a script has the session.
            let _ = fs::remove_dir(dir);
        }
    }
    Ok(())
}

/// The state a browser starts with, where agent-browser looks for it. After a change of engine it
/// holds more than `BEFORE`.
fn start_file(dir: &Path) -> PathBuf {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let home = env::home_dir().unwrap_or_default();
    home.join(format!(".agent-browser/sessions/v2@.{name}.{name}.json"))
}

/// Ends what is left of a browser: after a crash of its daemon, or an engine that fox started itself.
fn stop_engine(dir: &Path, is_crash: bool) -> Result<()> {
    // Everything a browser starts inherits the variable. Only Chromium writes over its environment.
    let (variable, profile) = (format!("{MARK}={}", policy(dir).display()), engine::profile(dir));
    let argument = format!("--user-data-dir={}", profile.display());
    for entry in fs::read_dir("/proc").map_err(|e| e.to_string())?.flatten() {
        let process = entry.path();
        // A command or the live page of all sessions carries the variable too.
        if fs::read_link(process.join("exe")).map_or(true, |program| is_agent_browser(&program)) {
            continue;
        }
        let carries = |file: &str, mark: &str| {
            let text = fs::read(process.join(file)).unwrap_or_default();
            // Chromium also joins its arguments with spaces.
            let is_mark = |part: &[u8]| {
                part.strip_prefix(mark.as_bytes()).is_some_and(|end| matches!(end, [] | [0 | b' ', ..]))
            };
            (0..text.len()).any(|start| is_mark(&text[start..]))
        };
        // Another program may name the profile, such as a search, but only a browser works in it.
        let works_in_profile = || {
            let files = fs::read_dir(process.join("fd")).into_iter().flatten().flatten();
            files.filter_map(|file| fs::read_link(file.path()).ok()).any(|file| file.starts_with(&profile))
        };
        if carries("environ", &variable) || carries("cmdline", &argument) && works_in_profile() {
            let name = format!("process {}", entry.file_name().display());
            if is_crash {
                eprintln!("fox: stopping {name}, left by a crashed browser");
            }
            let _ = Command::new("kill").arg("-9").arg(entry.file_name()).stderr(Stdio::null()).status();
            // A process that ended stays in the list until its parent looks, but it has no program.
            wait_until(CLOSE_TIME, || fs::read_link(process.join("exe")).is_err(), &name)?;
        }
    }
    Ok(())
}

/// Removes everything but the lock files.
fn empty(dir: &Path) -> Result<()> {
    stop_engine(dir, true)?;
    remove(&start_file(dir))?;
    // After a crash agent-browser still remembers an attached engine and refuses any other.
    remove(&daemon_file(dir, "attach"))?;
    for entry in fs::read_dir(dir).map_err(at(dir))? {
        let path = entry.map_err(at(dir))?.path();
        if path.is_dir() {
            fs::remove_dir_all(&path).map_err(at(&path))?;
        } else if !path.ends_with(START_LOCK) && !path.ends_with(SCRIPT_LOCK) {
            remove(&path)?;
        }
    }
    Ok(())
}

/// Removes what sessions left behind when they crashed, except the one about to start.
fn sweep(root: &Path, starting: &Path) -> Result<()> {
    for dir in sessions(root)? {
        if dir == starting || locked(&dir).unwrap_or(true) {
            continue;
        }
        if running(&dir).is_some() {
            close_left(&dir)?;
            continue;
        }
        let Some(_start) = claim(&dir, START_LOCK, false)? else { continue };
        // Without a policy no browser was started here, and a script may just be reserving it.
        if running(&dir).is_none() && policy(&dir).exists() && !has_script(&dir) {
            eprintln!("fox: removing {}, left by a crashed run", dir.display());
            empty(&dir)?;
            if let Some(_script) = claim(&dir, SCRIPT_LOCK, false)? {
                fs::remove_dir_all(&dir).map_err(at(&dir))?;
            }
        }
    }
    Ok(())
}

/// Closes the browser of a script that was killed. A script removes its lock file when it ends.
fn close_left(dir: &Path) -> Result<()> {
    if !dir.join(SCRIPT_LOCK).exists() {
        return Ok(());
    }
    let Some(_script) = claim(dir, SCRIPT_LOCK, false)? else { return Ok(()) };
    let session = Session::of(dir)?;
    eprintln!("fox: closing the browser of session '{}', left by a killed script", session.name);
    remove(&dir.join(SCRIPT_LOCK))?;
    session.close()
}

pub fn locked(dir: &Path) -> io::Result<bool> {
    match fs::read_to_string(policy(dir)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        text => Ok(text? != ALLOW),
    }
}

/// Whether a script uses the session now.
pub fn has_script(dir: &Path) -> bool {
    let file = fs::File::open(dir.join(SCRIPT_LOCK));
    file.is_ok_and(|file| matches!(file.try_lock_shared(), Err(fs::TryLockError::WouldBlock)))
}

/// What the human was asked to do, when a handoff waits.
pub fn message(dir: &Path) -> Option<String> {
    fs::read_to_string(dir.join(MESSAGE)).ok()
}

pub fn engine_of(dir: &Path) -> Result<Engine> {
    let text = fs::read_to_string(dir.join("engine")).unwrap_or_default();
    serde_json::from_str(&text).map_err(|_| {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        format!("fox did not start this browser. Close it: agent-browser --session {name} close")
    })
}

fn policy(dir: &Path) -> PathBuf {
    dir.join("policy.json")
}

pub fn any_locked(root: &Path) -> Result<bool> {
    Ok(sessions(root)?.iter().any(|dir| locked(dir).unwrap_or(false)))
}

#[cfg(test)]
mod tests;
