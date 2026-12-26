//! `fox` runs agent-browser with a kept login, direct PDF downloads and a lock for human takeover.

mod script;
mod session;

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use session::Session;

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
fox [--session <name>] handoff <message>    notify a human, take, and wait for the return
fox [--session <name>] run <script.rhai> [argument]...    run a script and close its browser";

type Result<T> = std::result::Result<T, String>;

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
    let root = match env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        Some(data) => PathBuf::from(data),
        None => PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?).join(".local/share"),
    }
    .join("fox");
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let name =
        session.or_else(|| env::var("AGENT_BROWSER_SESSION").ok()).unwrap_or_else(|| match words[..] {
            ["run", file, ..] => name_of(file),
            _ => "default".to_owned(),
        });
    let session = Session::open(&root, name, engine, input)?;
    match words[..] {
        ["take"] => session.take(),
        ["return"] => session.give_back(&root),
        ["handoff", message] => session.handoff(message),
        ["take" | "return" | "handoff", ..] => Err(USAGE.to_owned()),
        ["run", file, ref params @ ..] => script::run(&root, session, file, params),
        ["run"] => Err(USAGE.to_owned()),
        _ => {
            session.refuse_locked()?;
            let Some((selector, text, clear)) = session.by_hand(&words)? else {
                return session.pass(&root, &args);
            };
            session.type_by_hand(selector, text, clear)?;
            println!("✓ Done");
            Ok(())
        }
    }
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
            eprintln!("fox: {e}");
            ExitCode::FAILURE
        }
    }
}
