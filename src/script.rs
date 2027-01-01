//! `fox run`: Rhai scripts that drive one session.

use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;

use rhai::{
    AST, Array, Dynamic, Engine, EvalAltResult, FnPtr, ImmutableString, Map, NativeCallContext, Position,
    Scope,
};

use crate::engine::Ability;
use crate::session::{STOPPED, Session, at, say};
use crate::{Result, minutes};

type Answer<T> = std::result::Result<T, Box<EvalAltResult>>;

/// What a script gets from `open`.
#[derive(Clone)]
struct Page(Arc<Mutex<Session>>);

impl Page {
    fn new(session: Session) -> Self {
        Self(Arc::new(Mutex::new(session)))
    }

    fn session(&self) -> MutexGuard<'_, Session> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs one step. After a stop signal, or when a human has taken over, it ends the script past any `catch`.
    fn step<T>(&self, step: impl FnOnce(&mut Session) -> Result<T>) -> Answer<T> {
        let mut session = self.session();
        step(&mut session).map_err(|error| {
            let end =
                |reason: String| Box::new(EvalAltResult::ErrorTerminated(reason.into(), Position::NONE));
            match session.refuse_locked() {
                Err(held) => end(held),
                Ok(()) if STOPPED.load(Ordering::Relaxed) => end("stopped".to_owned()),
                Ok(()) => error.into(),
            }
        })
    }

    fn open(&self, url: &str) -> Answer<Page> {
        self.command(&["open", url])?;
        Ok(self.clone())
    }

    fn open_with(&self, url: &str, engine: &str) -> Answer<Page> {
        self.step(|session| session.switch(engine))?;
        self.open(url)
    }

    fn command(&self, words: &[&str]) -> Answer<String> {
        self.step(|session| session.perform(words))
    }
}

/// Runs the script and closes the browser at its end, unless a human has the page.
pub fn run(mut session: Session, engine_name: Option<String>, file: &str, args: &[&str]) -> Result<()> {
    session.refuse_locked()?;
    let reserved = session.reserve()?;
    if let Some(Err(error)) = engine_name.map(|engine| session.switch(&engine)) {
        session.finish(reserved)?;
        return Err(error);
    }

    let page = Page::new(session);
    let mut scope = Scope::new();
    scope.push_constant("args", args.iter().map(|a| Dynamic::from(a.to_string())).collect::<Array>());
    let script = Arc::new(OnceLock::new());
    let engine = engine(&page, &script);
    let result = engine
        .compile_file(file.into())
        .and_then(|ast| engine.run_ast_with_scope(&mut scope, script.get_or_init(|| ast)));
    let closed = page.session().finish(reserved);
    result.map_err(|error| match error.unwrap_inner() {
        // Rhai prints this one without the reason.
        EvalAltResult::ErrorTerminated(reason, _) => format!("{file}: {reason}"),
        _ => format!("{file}: {error}"),
    })?;
    if STOPPED.load(Ordering::Relaxed) {
        // The signal came during the last call.
        return Err(format!("{file}: stopped"));
    }
    closed
}

/// Calls `work` with every item of `list`, on up to `browsers` browsers at once. Gives the answers in
/// the order of the list. An error does not stop the other items. At the end it throws all errors with
/// their items. Only a stop, or a human who took over, ends it before.
fn parallel(
    main: &Page,
    list: &[Dynamic],
    browsers: i64,
    work: impl Fn(Page, Dynamic) -> Answer<Dynamic> + Sync,
) -> Answer<Array> {
    let browsers =
        usize::try_from(browsers).ok().filter(|n| *n > 0).ok_or("parallel needs at least 1 browser")?;
    let next = AtomicUsize::new(0);
    let errors = Mutex::new(Vec::new());
    let answers = Mutex::new(vec![Dynamic::UNIT; list.len()]);
    let drive = |number: usize| -> Answer<()> {
        let session = main.session().sibling(number)?;
        session.refuse_locked()?;
        let reserved = session.reserve()?;
        let page = Page::new(session);
        let result = loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = list.get(index) else { break Ok(()) };
            match work(page.clone(), item.clone()) {
                Ok(answer) => answers.lock().unwrap_or_else(PoisonError::into_inner)[index] = answer,
                Err(error) if matches!(error.unwrap_inner(), EvalAltResult::ErrorTerminated(..)) => {
                    // The other browsers start nothing more.
                    next.store(list.len(), Ordering::Relaxed);
                    break Err(error);
                }
                Err(error) => {
                    errors
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push((index, error.unwrap_inner().to_string()));
                }
            }
        };
        let closed = page.session().finish(reserved);
        result?;
        Ok(closed?)
    };
    let drive = &drive;
    let ends: Vec<Answer<()>> = thread::scope(|scope| {
        let drivers: Vec<_> =
            (1..=browsers.min(list.len())).map(|number| scope.spawn(move || drive(number))).collect();
        drivers
            .into_iter()
            .map(|driver| driver.join().unwrap_or_else(|_| Err("a browser of parallel crashed".into())))
            .collect()
    });
    ends.into_iter().collect::<Answer<()>>()?;
    let mut errors = errors.into_inner().unwrap_or_else(PoisonError::into_inner);
    if !errors.is_empty() {
        errors.sort_unstable();
        let lines: Vec<_> =
            errors.iter().map(|(index, error)| format!("\n{}: {error}", list[*index])).collect();
        return Err(format!("{} of {} failed:{}", errors.len(), list.len(), lines.concat()).into());
    }
    Ok(answers.into_inner().unwrap_or_else(PoisonError::into_inner))
}

fn engine(page: &Page, script: &Arc<OnceLock<AST>>) -> Engine {
    let mut engine = Engine::new();
    engine.on_progress(|_| STOPPED.load(Ordering::Relaxed).then(|| "stopped".into()));
    engine.on_print(say);
    engine.register_type_with_name::<Page>("Page");

    let opened = page.clone();
    engine.register_fn("open", move |url: &str| opened.open(url));
    let opened = page.clone();
    engine.register_fn("open", move |url: &str, engine: &str| -> Answer<Page> {
        opened.open_with(url, engine)
    });
    engine.register_fn("open", |page: &mut Page, url: &str| page.open(url));
    engine.register_fn("open", |page: &mut Page, url: &str, engine: &str| page.open_with(url, engine));
    let (main, script) = (page.clone(), script.clone());
    engine.register_fn(
        "parallel",
        move |context: NativeCallContext, list: Array, browsers: i64, work: FnPtr| -> Answer<Array> {
            let script = script.get().ok_or("parallel needs a running script")?;
            let engine = context.engine();
            parallel(&main, &list, browsers, |page, item| work.call(engine, script, (page, item)))
        },
    );

    for (name, command) in
        [("title", &["get", "title"][..]), ("url", &["get", "url"]), ("snapshot", &["snapshot"])]
    {
        engine.register_fn(name, move |page: &mut Page| page.command(command));
    }
    for (name, command) in [("text", "text"), ("value", "value")] {
        engine.register_fn(name, move |page: &mut Page, selector: &str| {
            page.command(&["get", command, selector])
        });
    }
    for name in ["click", "press", "wait", "screenshot"] {
        engine
            .register_fn(name, move |page: &mut Page, target: &str| page.command(&[name, target]).map(drop));
    }
    engine.register_fn("wait", |page: &mut Page, milliseconds: i64| {
        page.command(&["wait", &milliseconds.to_string()]).map(drop)
    });
    engine.register_fn("fill", |page: &mut Page, selector: &str, text: &str| {
        page.command(&["fill", selector, "--", text]).map(drop)
    });
    engine.register_fn("js", |page: &mut Page, code: &str| {
        page.command(&["eval", code]).map(|json| value(&json))
    });
    engine.register_fn("run", |page: &mut Page, words: Array| -> Answer<String> {
        let words: Vec<String> = words.iter().map(Dynamic::to_string).collect();
        page.command(&words.iter().map(String::as_str).collect::<Vec<_>>())
    });
    engine.register_fn("download", |page: &mut Page, button: &str, file: &str| {
        page.step(|session| download(session, button, Path::new(file)))
    });
    engine.register_fn("download_url", |page: &mut Page, url: &str, file: &str| {
        page.step(|session| download_url(session, url, Path::new(file)))
    });
    engine.register_fn("handoff", |page: &mut Page, message: &str| {
        page.step(|session| session.handoff(message, None))
    });
    engine.register_fn("handoff", |page: &mut Page, message: &str, limit: i64| {
        page.step(|session| session.handoff(message, Some(minutes(limit)?)))
    });

    engine.register_fn("exists", |file: &str| Path::new(file).exists());
    engine.register_fn("append", |file: &str, line: &str| -> Answer<()> {
        append(Path::new(file), line).map_err(Into::into)
    });
    engine.register_fn("read_tsv", |file: &str| -> Answer<Array> {
        read_tsv(Path::new(file)).map_err(Into::into)
    });
    engine
}

/// The value of a JSON text. Text that is no JSON stays a string.
fn value(json: &str) -> Dynamic {
    serde_json::from_str(json).unwrap_or_else(|_| json.to_owned().into())
}

/// Adds a line to a file. The browsers of `parallel` may write to the same one.
fn append(file: &Path, line: &str) -> Result<()> {
    if let Some(folder) = file.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        fs::create_dir_all(folder).map_err(at(folder))?;
    }
    let mut target = fs::OpenOptions::new().append(true).create(true).open(file).map_err(at(file))?;
    target.write_all(format!("{line}\n").as_bytes()).map_err(at(file))
}

/// Saves the file at an address through a link in the open page, so it goes with the login. When the
/// site sends a page instead, such as its login, the browser is there afterwards.
pub fn download_url(session: &Session, url: &str, file: &Path) -> Result<()> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(format!("'{url}' does not start with http:// or https://"));
    }
    if !session.is_open() {
        session.perform(&["open", "about:blank"])?;
    }
    let url = serde_json::Value::from(url);
    session.perform(&[
        "eval",
        &format!(
            "(() => {{ const link = document.createElement('a'); link.id = 'fox-download'; link.href = {url};
            link.onclick = (event) => event.stopPropagation();
            link.style = 'position:fixed;inset:0;z-index:2147483647'; document.documentElement.append(link); }})()"
        ),
    ])?;
    let saved = download(session, "#fox-download", file);
    // The page may have moved on, and then the link is gone too.
    let _ = session.perform(&["eval", "document.querySelector('#fox-download')?.remove()"]);
    saved
}

/// Saves the whole file or nothing. A name that ends with .pdf takes only a PDF.
pub fn download(session: &Session, button: &str, file: &Path) -> Result<()> {
    let file = std::path::absolute(file).map_err(at(file))?;
    let folder = file.parent().ok_or_else(|| format!("{} is not a file name", file.display()))?;
    let partial = folder.join(format!(".fox-{}", session.name));
    if partial.exists() {
        eprintln!("fox: removing {}, left by a crashed run", partial.display());
        fs::remove_dir_all(&partial).map_err(at(&partial))?;
    }
    fs::create_dir_all(folder).map_err(at(folder))?;
    fs::DirBuilder::new().mode(0o700).create(&partial).map_err(at(&partial))?;
    let new = partial.join("file");
    let is_pdf = file.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
    let saved = session.perform(&["download", button, &new.to_string_lossy()]).and_then(|_| {
        let mut start = Vec::new();
        fs::File::open(&new).and_then(|new| new.take(5).read_to_end(&mut start)).map_err(at(&new))?;
        if is_pdf && start != b"%PDF-" {
            return Err(format!("the site did not send a PDF for {}", file.display()));
        }
        fs::rename(&new, &file).map_err(at(&file))
    });
    let removed = fs::remove_dir_all(&partial).map_err(at(&partial));
    saved
        .map_err(|error| match session.perform(&["get", "url"]) {
            Ok(url) if error.contains("timed out") => format!("no file came in time, the page is now {url}"),
            _ => error,
        })
        .map_err(|error| match session.engine.need(Ability::Pdf) {
            Err(reason) if is_pdf && session.engine.can(Ability::Download) => format!("{error}\n{reason}"),
            _ => error,
        })?;
    removed
}

/// One map per line. The first line names the columns.
fn read_tsv(file: &Path) -> Result<Array> {
    let text = fs::read_to_string(file).map_err(at(file))?;
    let mut lines =
        text.trim_start_matches('\u{feff}').lines().enumerate().filter(|(_, line)| !line.trim().is_empty());
    let names: Vec<&str> = lines.next().map_or(Vec::new(), |(_, line)| line.split('\t').collect());
    lines
        .map(|(number, line)| {
            let cells: Vec<&str> = line.split('\t').collect();
            if cells.len() != names.len() {
                let (found, wanted) = (cells.len(), names.len());
                return Err(format!("{}:{}: {found} columns, not {wanted}", file.display(), number + 1));
            }
            let row = names
                .iter()
                .zip(cells)
                .map(|(name, cell)| ((*name).into(), ImmutableString::from(cell).into()));
            Ok(row.collect::<Map>().into())
        })
        .collect()
}

#[cfg(test)]
mod tests;
