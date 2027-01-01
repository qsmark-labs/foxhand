//! The browsers fox drives. Two are built in, and a file adds any other: how to start it and what it can do.

use std::fs;
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::session::{at, has_ended, is_name, tool_path, wait_until};
use crate::{Result, folder_of};

pub const DEFAULT: &str = "chrome";
const BUILT_IN: [(&str, Driver); 2] = [(DEFAULT, Driver::Chrome), ("lightpanda", Driver::Lightpanda)];
/// An engine of the driver `cdp` listens within this time.
const START_TIME: Duration = Duration::from_secs(20);
/// Where a started engine of the driver `cdp` listens, and its process.
const PORT: &str = "engine.port";
const PID: &str = "engine.pid";

/// Who starts the browser and how agent-browser talks to it.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Driver {
    Chrome,
    Firefox,
    Lightpanda,
    /// fox starts it, and agent-browser attaches over the Chrome `DevTools` Protocol.
    Cdp,
}

/// What not every engine can do.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ability {
    /// Start with the kept logins, and give them back.
    Login,
    Download,
    /// Save a PDF that opens in the tab.
    Pdf,
    /// Draw the page, so that a human can work in it.
    Takeover,
}

pub const ABILITIES: [Ability; 4] = [Ability::Login, Ability::Download, Ability::Pdf, Ability::Takeover];

impl Ability {
    pub fn name(self) -> &'static str {
        match self {
            Self::Login => "login",
            Self::Download => "download",
            Self::Pdf => "pdf",
            Self::Takeover => "takeover",
        }
    }

    fn meaning(self) -> &'static str {
        match self {
            Self::Login => "keep a login",
            Self::Download => "download",
            Self::Pdf => "save a PDF that opens in the tab",
            Self::Takeover => "show the page to a human",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Engine {
    /// The name of its file.
    #[serde(default)]
    pub name: String,
    pub driver: Driver,
    /// A name on `PATH` or a path. Without it agent-browser looks for the usual one.
    pub program: Option<String>,
    /// Only for `cdp`. `{port}` and `{profile}` are filled in.
    #[serde(default)]
    pub args: Vec<String>,
    /// Without it, what the driver is known to do.
    pub can: Option<Vec<Ability>>,
}

impl Engine {
    /// The engine of a file, or the built-in one of this name.
    pub fn load(name: &str) -> Result<Self> {
        let file = file(name)?;
        let engine = if is_name(name) && file.exists() {
            let text = fs::read_to_string(&file).map_err(at(&file))?;
            toml::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?
        } else if let Some((_, driver)) = BUILT_IN.iter().find(|(known, _)| *known == name) {
            Self { name: String::new(), driver: *driver, program: None, args: Vec::new(), can: None }
        } else {
            let file = folder()?.join("<name>.toml");
            let known = names()?.join(", ");
            return Err(format!(
                "'{name}' is not one of the engines: {known}. A file adds one: {}",
                file.display()
            ));
        };
        engine.check().map_err(|e| format!("{}: {e}", file.display()))?;
        Ok(Self { name: name.to_owned(), ..engine })
    }

    fn check(&self) -> Result<()> {
        let is_attached = self.driver == Driver::Cdp;
        let has_port = self.args.iter().any(|arg| arg.contains("{port}"));
        if is_attached && (self.program.is_none() || !has_port) {
            return Err("the driver cdp needs a program, and args with {port}".to_owned());
        }
        if !is_attached && !self.args.is_empty() {
            return Err("args are only for the driver cdp".to_owned());
        }
        Ok(())
    }

    pub fn can(&self, ability: Ability) -> bool {
        let usual: &[Ability] = match self.driver {
            Driver::Chrome => &ABILITIES,
            Driver::Firefox => &[Ability::Login, Ability::Download, Ability::Takeover],
            Driver::Lightpanda => &[Ability::Login, Ability::Download],
            Driver::Cdp => &[Ability::Login, Ability::Takeover],
        };
        self.can.as_deref().unwrap_or(usual).contains(&ability)
    }

    /// Refuses what the engine cannot do and names the ones that can.
    pub fn need(&self, ability: Ability) -> Result<()> {
        if self.can(ability) {
            return Ok(());
        }
        let others: Vec<String> = names()?
            .into_iter()
            .filter(|name| Self::load(name).is_ok_and(|engine| engine.can(ability)))
            .collect();
        Err(format!("{} cannot {}. These can: {}", self.name, ability.meaning(), others.join(", ")))
    }

    /// Tells agent-browser which browser to use in the session of `dir`.
    pub fn choose(&self, browser: &mut Command, dir: &Path) {
        match self.driver {
            Driver::Chrome => {
                browser.env("AGENT_BROWSER_ENGINE", "chrome").env("AGENT_BROWSER_PROFILE", profile(dir))
            }
            Driver::Firefox => browser.env("AGENT_BROWSER_ENGINE", "firefox"),
            Driver::Lightpanda => {
                browser.env("AGENT_BROWSER_ENGINE", "lightpanda").env("LIGHTPANDA_DISABLE_TELEMETRY", "true")
            }
            Driver::Cdp => browser
                .env_remove("AGENT_BROWSER_ENGINE")
                .env("AGENT_BROWSER_CDP", fs::read_to_string(dir.join(PORT)).unwrap_or_default()),
        };
        match (&self.program, self.driver) {
            (Some(program), driver) if driver != Driver::Cdp => {
                browser.env("AGENT_BROWSER_EXECUTABLE_PATH", program);
            }
            // The variable of the user names a Chrome.
            (None, Driver::Chrome) => {}
            _ => {
                browser.env_remove("AGENT_BROWSER_EXECUTABLE_PATH");
            }
        }
    }

    /// Starts an engine that agent-browser only attaches to. `mark` is the variable by which the
    /// cleanup finds it and everything it starts.
    pub fn start(&self, dir: &Path, mark: (&str, &Path)) -> Result<()> {
        let (Driver::Cdp, Some(program)) = (self.driver, &self.program) else { return Ok(()) };
        let port = TcpListener::bind(("127.0.0.1", 0)).and_then(|free| free.local_addr());
        let port = port.map_err(|e| format!("no free port for {}: {e}", self.name))?.port();
        let fill = |arg: &String| {
            arg.replace("{port}", &port.to_string()).replace("{profile}", &profile(dir).to_string_lossy())
        };
        let path = dir.join("engine.log");
        let log = fs::File::create(&path).map_err(at(&path))?;
        let errors = log.try_clone().map_err(at(&path))?;
        let mut child = Command::new(program)
            .args(self.args.iter().map(fill))
            .env("PATH", tool_path())
            .env(mark.0, mark.1)
            .stdin(Stdio::null())
            .stdout(log)
            .stderr(errors)
            // Ctrl-C is for fox, which closes the browser in order.
            .process_group(0)
            .spawn()
            .map_err(|e| format!("{} did not start: {program}: {e}", self.name))?;
        for (name, text) in [(PID, child.id().to_string()), (PORT, port.to_string())] {
            fs::write(dir.join(name), text).map_err(at(&dir.join(name)))?;
        }
        let mut is_gone = false;
        let up = wait_until(
            START_TIME,
            || {
                is_gone = has_ended(&mut child);
                is_gone || TcpStream::connect(("127.0.0.1", port)).is_ok()
            },
            "its start",
        );
        if is_gone || up.is_err() {
            let text = fs::read_to_string(&path).unwrap_or_default();
            let lines: Vec<&str> = text.lines().collect();
            let last = lines[lines.len().saturating_sub(5)..].join("\n");
            return Err(format!("{} does not listen on its port. It said:\n{last}", self.name));
        }
        Ok(())
    }
}

/// The process of an engine that fox started itself.
pub fn own_process(dir: &Path) -> Option<u32> {
    fs::read_to_string(dir.join(PID)).ok()?.parse().ok()
}

/// Whether fox started an engine for this session that has ended by itself.
pub fn is_dead(dir: &Path) -> bool {
    own_process(dir).is_some_and(|pid| fs::read_link(format!("/proc/{pid}/exe")).is_err())
}

pub fn profile(dir: &Path) -> PathBuf {
    dir.join("profile")
}

fn folder() -> Result<PathBuf> {
    Ok(folder_of("XDG_CONFIG_HOME", ".config")?.join("fox/engines"))
}

pub fn file(name: &str) -> Result<PathBuf> {
    Ok(folder()?.join(format!("{name}.toml")))
}

/// The built-in engines and those with a file.
pub fn names() -> Result<Vec<String>> {
    let files = fs::read_dir(folder()?).into_iter().flatten().flatten().map(|entry| entry.path());
    let mut names: Vec<String> = files
        .filter(|path| path.extension().is_some_and(|end| end == "toml"))
        .filter_map(|path| Some(path.file_stem()?.to_str()?.to_owned()))
        .filter(|name| is_name(name) && !BUILT_IN.iter().any(|(known, _)| known == name))
        .collect();
    names.sort();
    Ok(BUILT_IN.iter().map(|(name, _)| (*name).to_owned()).chain(names).collect())
}

#[cfg(test)]
mod tests;
