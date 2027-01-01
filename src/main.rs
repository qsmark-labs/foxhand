//! `fox` runs agent-browser with a kept login, direct PDF downloads and a lock for human takeover.

mod engine;
mod logins;
mod report;
mod script;
mod session;
mod trial;
mod view;

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use session::{Session, clean, only_human, say, stop_on_signal};

/// Flags that would replace what fox sets, the lock included.
const OWNED: [&str; 13] = [
    "--action-policy",
    "--auto-connect",
    "--cdp",
    "--config",
    "--idle-timeout",
    "--namespace",
    "--profile",
    "--provider",
    "--restore",
    "--restore-save",
    "--session-name",
    "--state",
    "-p",
];
/// The commands of fox itself. All others go to agent-browser.
const OWN: [&str; 8] = ["take", "return", "handoff", "run", "status", "doctor", "forget", "download-url"];
const USAGE: &str = "\
fox [--session <name>] [--engine <name>] [--input-mode human|smooth|instant] <agent-browser command>
fox [--session <name>] take      lock the agent out and show the live page to a human
fox [--session <name>] return    give the page back to the agent, from a terminal; Done on the live page does the same
fox [--session <name>] handoff <message> [minutes]    notify a human, take, and wait for the return
fox [--session <name>] download-url <url> <file>    save the file at an address, with the login of the browser
fox [--session <name>] run <script.rhai> [argument]...    run a script and close its browser
fox status    show every open browser and what waits for a human
fox forget <site>    remove the kept login of a site, only from a terminal
fox doctor    check that everything fox needs is here and works
fox doctor <engine>    find out what a browser can do
fox --version
Commands of the browser: ~/.local/lib/fox/agent-browser --help, and for one of them: fox open --help";

type Result<T> = std::result::Result<T, String>;

/// A folder of the user: where the variable points, or `usual` in the home directory.
fn folder_of(variable: &str, usual: &str) -> Result<PathBuf> {
    if let Some(folder) = env::var_os(variable).filter(|value| !value.is_empty()) {
        return Ok(folder.into());
    }
    Ok(PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?).join(usual))
}

/// The command line without the flags fox handles.
#[derive(Default)]
struct Args {
    session: Option<String>,
    engine: Option<String>,
    input: Option<String>,
    rest: Vec<String>,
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
                if split.rest.len() == 2 && split.rest[0] == "run" {
                    // The rest belongs to the script.
                    split.rest.extend(args);
                    break;
                }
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
    let root = folder_of("XDG_DATA_HOME", ".local/share")?.join("fox");
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["--help" | "-h" | "help"] => {
            say(USAGE);
            return Ok(());
        }
        [own, "--help" | "-h", ..] if OWN.contains(&own) => {
            say(USAGE);
            return Ok(());
        }
        ["--version" | "-V"] => {
            say(&format!("fox {}", env!("CARGO_PKG_VERSION")));
            return Ok(());
        }
        _ => {}
    }
    let name = match (session, &words[..]) {
        (Some(name), _) => name,
        (None, ["run", file, ..]) => name_of(file),
        _ => own_name(),
    };
    match words[..] {
        ["status"] => return report::status(&root),
        [view::COMMAND] => return view::serve(&root),
        ["doctor"] => return report::doctor(&root),
        ["doctor", engine] => return trial::run(&root, engine),
        ["forget", site] => {
            only_human()?;
            say(&format!("Forgotten: {}", logins::forget(&root, site)?.join(", ")));
            say("A browser that is open now keeps its login until it closes.");
            return Ok(());
        }
        _ => {}
    }
    if let ["run", file, params @ ..] = &words[..] {
        stop_on_signal()?;
        // The script takes the engine only once the session is its own.
        return script::run(Session::open(&root, name, None, input)?, engine, file, params);
    }
    let session = Session::open(&root, name, engine, input)?;
    match words[..] {
        ["take"] => session.take(),
        ["return"] => {
            only_human()?;
            say(&session.give_back()?);
            Ok(())
        }
        ["handoff", message] => {
            stop_on_signal()?;
            session.handoff(message, None)
        }
        ["handoff", message, limit] => {
            let limit = limit.parse().map_err(|_| format!("'{limit}' is not a number of minutes"))?;
            stop_on_signal()?;
            session.handoff(message, Some(minutes(limit)?))
        }
        ["download", button, file] if !button.starts_with('-') => {
            script::download(&session, button, Path::new(file))
        }
        ["download-url", url, file] => script::download_url(&session, url, Path::new(file)),
        [own, ..] if OWN.contains(&own) => Err(USAGE.to_owned()),
        _ => {
            session.refuse_locked()?;
            if !session.type_by_hand(&words)? {
                return session.pass(&words);
            }
            say("✓ Done");
            Ok(())
        }
    }
}

/// How long a handoff waits.
fn minutes(limit: i64) -> Result<Duration> {
    let limit = u64::try_from(limit).ok().filter(|limit| *limit > 0).and_then(|limit| limit.checked_mul(60));
    limit.map(Duration::from_secs).ok_or("a handoff waits at least 1 minute".to_owned())
}

/// Two agents must not share a page, so an agent gets a session named after itself.
fn own_name() -> String {
    let set = |name| env::var(name).ok().filter(|value: &String| !value.is_empty());
    set("AGENT_BROWSER_SESSION")
        .or_else(|| {
            set("CLAUDE_CODE_SESSION_ID").map(|id| format!("agent-{}", id.split('-').next().unwrap_or(&id)))
        })
        .unwrap_or("default".to_owned())
}

/// A script has its own session, named like its file.
fn name_of(file: &str) -> String {
    let stem = Path::new(file).file_stem().unwrap_or_default().to_string_lossy();
    stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '-' }).collect()
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fox: {}", clean(&e));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
