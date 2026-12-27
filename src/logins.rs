//! The logins all sessions share: one encrypted file, written only after a human gives a page back.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use chacha20poly1305::aead::{Aead, Generate, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::Result;
use crate::session::{at, hold};

/// The name of the key in `qsm-secrets`. Only the person stores it.
const KEY: &str = "fox-logins";
const NONCE: usize = 24;
/// The lists of a state file, and what names one entry of each.
const LISTS: [(&str, &[&str]); 2] = [("cookies", &["name", "domain", "path"]), ("origins", &["origin"])];

/// Opens and seals the logins. The key stays in this process.
pub fn cipher() -> Result<XChaCha20Poly1305> {
    let output = Command::new("qsm-secrets")
        .args(["pipe", KEY, "--", "cat"])
        .output()
        .map_err(|e| format!("qsm-secrets did not start: {e}"))?;
    if !output.status.success() || output.stdout.is_empty() {
        return Err(format!("there is no key for the logins. Run in a terminal: qsm-secrets set {KEY}"));
    }
    Ok(XChaCha20Poly1305::new(&Sha256::digest(&output.stdout)))
}

/// The state every new browser starts with. None when no login was kept yet.
pub fn load(root: &Path) -> Result<Option<Vec<u8>>> {
    let file = path(root);
    let sealed = match fs::read(&file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        sealed => sealed.map_err(at(&file))?,
    };
    let broken = || format!("{} does not open with the key '{KEY}' from qsm-secrets", file.display());
    let (nonce, text) = sealed.split_at_checked(NONCE).ok_or_else(broken)?;
    let nonce = XNonce::try_from(nonce).map_err(|_| broken())?;
    cipher()?.decrypt(&nonce, text).map(Some).map_err(|_| broken())
}

/// Adds what `now` has new against `start`, the state the browser began with. Logins that other
/// sessions kept in the meantime stay, except for the site of `url`, where the human was last.
pub fn add(root: &Path, start: Option<&[u8]>, now: &[u8], url: &str) -> Result<()> {
    let _held = hold(root, "logins.lock")?;
    let start = start.map_or(Ok(json!({})), parse)?;
    let now = parse(now)?;
    let mut kept = load(root)?.map_or(Ok(json!({})), |text| parse(&text))?;
    for (list, names) in LISTS {
        let old = entries(&start, list);
        let mut all = entries(&kept, list).to_vec();
        for entry in entries(&now, list).iter().filter(|entry| !old.contains(entry)) {
            let is_same = |other: &Value| names.iter().all(|name| other[name] == entry[name]);
            let newer = all.iter().any(|other| is_same(other) && !old.contains(other));
            if !newer || belongs(entry, url) {
                all.retain(|other| !is_same(other));
                all.push(entry.clone());
            }
        }
        kept[list] = all.into();
    }
    let nonce = XNonce::generate();
    let text = cipher()?.encrypt(&nonce, kept.to_string().as_bytes()).map_err(|e| e.to_string())?;
    let new = root.join("logins.new");
    fs::write(&new, [&nonce[..], &text].concat()).map_err(at(&new))?;
    fs::rename(&new, path(root)).map_err(at(&new))
}

/// Whether a cookie or a storage entry is one of the site at `url`.
fn belongs(entry: &Value, url: &str) -> bool {
    let host = url.split('/').nth(2).unwrap_or("").rsplit('@').next().unwrap_or("");
    let host = host.split(':').next().unwrap_or("");
    let domain = entry["domain"].as_str().map(|domain| domain.trim_start_matches('.'));
    let site =
        domain.is_some_and(|d| host.strip_suffix(d).is_some_and(|sub| sub.is_empty() || sub.ends_with('.')));
    let origin = entry["origin"].as_str().and_then(|origin| url.strip_prefix(origin));
    site || origin.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

fn path(root: &Path) -> PathBuf {
    root.join("logins.enc")
}

fn parse(text: &[u8]) -> Result<Value> {
    serde_json::from_slice(text).map_err(|e| format!("the saved state is not JSON: {e}"))
}

fn entries<'a>(state: &'a Value, list: &str) -> &'a [Value] {
    state[list].as_array().map_or(&[], Vec::as_slice)
}
