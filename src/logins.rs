//! The logins all sessions share: one encrypted file, written only when a human gives a page back
//! or forgets a site.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use chacha20poly1305::aead::{Aead, Generate, KeyInit};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use serde_json::{Value, json};

use crate::session::{at, hold, private_folder};
use crate::{Result, folder_of};

const NONCE: usize = 24;
/// The lists of a state file, and what names one entry of each.
const LISTS: [(&str, &[&str]); 2] = [("cookies", &["name", "domain", "path"]), ("origins", &["origin"])];

/// Not next to the logins, so that a copy of the data folder alone opens nothing.
fn key_file() -> Result<PathBuf> {
    Ok(folder_of("XDG_CONFIG_HOME", ".config")?.join("fox/key"))
}

fn cipher() -> Result<XChaCha20Poly1305> {
    let file = key_file()?;
    let key = fs::read(&file).map_err(at(&file))?;
    XChaCha20Poly1305::new_from_slice(&key).map_err(|_| format!("{} is not a key of fox", file.display()))
}

/// Makes the key, unless it is there. Only the caller that holds the lock of the logins may do it.
fn make_key() -> Result<()> {
    let file = key_file()?;
    if file.exists() {
        return Ok(());
    }
    let folder = file.parent().unwrap_or(&file);
    private_folder(folder)?;
    write(&file, &Key::generate())
}

/// Writes the whole file or nothing, readable for this user only.
pub fn write(file: &Path, bytes: &[u8]) -> Result<()> {
    let new = file.with_extension("new");
    fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&new)
        .and_then(|mut target| target.write_all(bytes).and_then(|()| target.sync_all()))
        .and_then(|()| fs::rename(&new, file))
        .map_err(at(&new))
}

/// The state every new browser starts with. None when no login was kept yet.
pub fn load(root: &Path) -> Result<Option<Vec<u8>>> {
    let file = path(root);
    let sealed = match fs::read(&file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        sealed => sealed.map_err(at(&file))?,
    };
    cipher().and_then(|cipher| unseal(&cipher, &sealed)).map(Some).map_err(|e| {
        format!("the kept logins do not open: {e}. To start without them, delete {}", file.display())
    })
}

fn kept(root: &Path) -> Result<Value> {
    load(root)?.map_or(Ok(json!({})), |text| parse(&text))
}

fn save(root: &Path, logins: &Value) -> Result<()> {
    make_key()?;
    write(&path(root), &seal(&cipher()?, logins.to_string().as_bytes())?)
}

fn seal(cipher: &XChaCha20Poly1305, text: &[u8]) -> Result<Vec<u8>> {
    let nonce = XNonce::generate();
    let text = cipher.encrypt(&nonce, text).map_err(|e| e.to_string())?;
    Ok([&nonce[..], &text].concat())
}

fn unseal(cipher: &XChaCha20Poly1305, sealed: &[u8]) -> Result<Vec<u8>> {
    let (nonce, text) = sealed.split_at_checked(NONCE).ok_or("it is cut off")?;
    let nonce = XNonce::try_from(nonce).map_err(|e| e.to_string())?;
    cipher.decrypt(&nonce, text).map_err(|_| "it is damaged or has another key".to_owned())
}

/// Adds the login a human made between `start`, the state the browser began with, and `now`.
/// Returns the sites that changed.
pub fn add(root: &Path, start: Option<&[u8]>, now: &[u8], url: &str) -> Result<Vec<String>> {
    let _held = hold(root, "logins.lock")?;
    let start = start.map_or(Ok(json!({})), parse)?;
    let now = parse(now)?;
    let mut kept = kept(root)?;
    let changed = merge(&mut kept, &start, &now, host(url));
    save(root, &kept)?;
    Ok(changed.into_iter().collect())
}

/// Adds to `kept` what `now` has new against `start`, and takes away what is gone at `host`, where
/// the human was last. Logins that other sessions kept in the meantime stay, except for that site.
/// Returns the sites that changed.
fn merge(kept: &mut Value, start: &Value, now: &Value, host: &str) -> BTreeSet<String> {
    let mut changed = BTreeSet::new();
    for (list, names) in LISTS {
        let (old, new) = (entries(start, list), entries(now, list));
        let mut all = entries(kept, list).to_vec();
        let is_same = |one: &Value, other: &Value| names.iter().all(|name| one[name] == other[name]);
        for entry in new.iter().filter(|entry| !old.contains(entry)) {
            let newer = all.iter().any(|other| is_same(entry, other) && !old.contains(other));
            if !newer || belongs(entry, host) {
                all.retain(|other| !is_same(entry, other));
                all.push(entry.clone());
                changed.insert(site(entry).to_owned());
            }
        }
        // The human signed out. An entry another session kept since then is not in `old`.
        all.retain(|entry| {
            let is_gone =
                old.contains(entry) && belongs(entry, host) && !new.iter().any(|other| is_same(entry, other));
            if is_gone {
                changed.insert(site(entry).to_owned());
            }
            !is_gone
        });
        kept[list] = all.into();
    }
    changed
}

/// Removes everything that is kept for `name`, for its parent sites and for the sites below it.
pub fn forget(root: &Path, name: &str) -> Result<Vec<String>> {
    if !path(root).exists() {
        return Err("no login is kept".to_owned());
    }
    let _held = hold(root, "logins.lock")?;
    let mut kept = kept(root)?;
    let name = if name.contains("://") { host(name) } else { name.trim_matches('.') };
    let mut gone = BTreeSet::new();
    for (list, _) in LISTS {
        let (removed, stay): (Vec<_>, Vec<_>) = entries(&kept, list)
            .iter()
            .cloned()
            .partition(|entry| belongs(entry, name) || is_below(site(entry), name));
        gone.extend(removed.iter().map(|entry| site(entry).to_owned()));
        kept[list] = stay.into();
    }
    if gone.is_empty() {
        return Err(format!("no login is kept for '{name}'"));
    }
    save(root, &kept)?;
    Ok(gone.into_iter().collect())
}

/// The sites something is kept for.
pub fn sites(root: &Path) -> Result<Vec<String>> {
    let kept = kept(root)?;
    let all: BTreeSet<_> =
        LISTS.iter().flat_map(|(list, _)| entries(&kept, list)).map(|e| site(e).to_owned()).collect();
    Ok(all.into_iter().collect())
}

/// The site of a cookie or of a storage entry.
fn site(entry: &Value) -> &str {
    match entry["domain"].as_str() {
        Some(domain) => domain.trim_start_matches('.'),
        None => host(entry["origin"].as_str().unwrap_or("")),
    }
}

/// The name in a URL, without the user and the port.
fn host(url: &str) -> &str {
    let host = url.split('/').nth(2).unwrap_or("").rsplit('@').next().unwrap_or("");
    match host.split_once(']') {
        Some((address, _)) => address.trim_start_matches('['),
        None => host.split(':').next().unwrap_or(""),
    }
}

/// Whether a browser at `host` uses the entry: a cookie also counts for the names below its domain.
fn belongs(entry: &Value, host: &str) -> bool {
    let site = site(entry);
    site == host || entry["domain"].is_string() && is_below(host, site)
}

fn is_below(name: &str, parent: &str) -> bool {
    !parent.is_empty() && name.strip_suffix(parent).is_some_and(|sub| sub.is_empty() || sub.ends_with('.'))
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

#[cfg(test)]
mod tests;
