//! `fox run`: Rhai scripts that drive one session.

use std::cell::RefCell;
use std::fs;
use std::io::Read;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::Ordering;

use rhai::{Array, Dynamic, Engine, EvalAltResult, ImmutableString, Map, Position, Scope};

use crate::Result;
use crate::session::{STOPPED, Session, at, say};

type Answer<T> = std::result::Result<T, Box<EvalAltResult>>;

/// What a script gets from `open`.
#[derive(Clone)]
struct Page(Rc<RefCell<Session>>);

impl Page {
    /// Runs one step. After a stop signal, or when a human has taken over, it ends the script past any `catch`.
    fn step<T>(&self, step: impl FnOnce(&mut Session) -> Result<T>) -> Answer<T> {
        let mut session = self.0.borrow_mut();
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

    fn command(&self, words: &[&str]) -> Answer<String> {
        self.step(|session| session.perform(words))
    }
}

/// Runs the script and closes the browser at its end, unless a human has the page.
pub fn run(mut session: Session, engine_name: Option<String>, file: &str, args: &[&str]) -> Result<()> {
    session.refuse_locked()?;
    let _reserved = session.reserve()?;
    if let Some(engine) = engine_name {
        session.switch(&engine)?;
    }

    let page = Page(Rc::new(RefCell::new(session)));
    let mut scope = Scope::new();
    scope.push_constant("args", args.iter().map(|a| Dynamic::from(a.to_string())).collect::<Array>());
    let result = engine(&page).run_file_with_scope(&mut scope, file.into());
    let session = page.0.borrow();
    let closed = if session.is_locked()? { Ok(()) } else { session.close() };
    result.map_err(|error| match error.unwrap_inner() {
        // Rhai prints this one without the reason.
        EvalAltResult::ErrorTerminated(reason, _) => format!("{file}: {reason}"),
        _ => format!("{file}: {error}"),
    })?;
    closed
}

fn engine(page: &Page) -> Engine {
    let mut engine = Engine::new();
    engine.on_progress(|_| STOPPED.load(Ordering::Relaxed).then(|| "stopped".into()));
    engine.on_print(say);
    engine.register_type_with_name::<Page>("Page");

    let opened = page.clone();
    engine.register_fn("open", move |url: &str| opened.open(url));
    let opened = page.clone();
    engine.register_fn("open", move |url: &str, engine: &str| -> Answer<Page> {
        opened.step(|session| session.switch(engine))?;
        opened.open(url)
    });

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
    engine.register_fn("handoff", |page: &mut Page, message: &str| {
        page.step(|session| session.handoff(message))
    });

    engine.register_fn("exists", |file: &str| Path::new(file).exists());
    engine.register_fn("read_tsv", |file: &str| -> Answer<Array> {
        read_tsv(Path::new(file)).map_err(Into::into)
    });
    engine
}

/// The value of a JSON text. Text that is no JSON stays a string.
fn value(json: &str) -> Dynamic {
    serde_json::from_str(json).unwrap_or_else(|_| json.to_owned().into())
}

/// Saves the whole file or nothing. A name that ends with .pdf takes only a PDF.
fn download(session: &Session, button: &str, file: &Path) -> Result<()> {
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
    let saved = session.perform(&["download", button, &new.to_string_lossy()]).and_then(|_| {
        let is_pdf = file.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
        let mut start = Vec::new();
        fs::File::open(&new).and_then(|new| new.take(5).read_to_end(&mut start)).map_err(at(&new))?;
        if is_pdf && start != b"%PDF-" {
            return Err(format!("the site did not send a PDF for {}", file.display()));
        }
        fs::rename(&new, &file).map_err(at(&file))
    });
    let removed = fs::remove_dir_all(&partial).map_err(at(&partial));
    saved.and(removed)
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
