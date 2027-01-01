use std::slice::from_ref;

use proptest::prelude::*;

use super::*;

fn cookie(name: &str, value: &str, domain: &str) -> Value {
    json!({"name": name, "value": value, "domain": domain, "path": "/"})
}

fn cookies(all: &[Value]) -> Value {
    json!({"cookies": all, "origins": []})
}

fn changed(sites: &BTreeSet<String>) -> Vec<&str> {
    sites.iter().map(String::as_str).collect()
}

#[test]
fn a_new_login_joins_the_kept_ones() {
    let (theirs, mine) = (cookie("sid", "1", "a.test"), cookie("sid", "2", ".b.test"));
    let start = cookies(from_ref(&theirs));
    let mut kept = start.clone();
    let sites = merge(&mut kept, &start, &cookies(&[theirs.clone(), mine.clone()]), "b.test");
    assert_eq!(kept, cookies(&[theirs, mine]));
    assert_eq!(changed(&sites), ["b.test"]);
}

#[test]
fn a_sign_out_removes_only_the_site_the_human_was_on() {
    let (here, there) = (cookie("sid", "1", ".a.test"), cookie("sid", "1", "b.test"));
    let start = cookies(&[here, there.clone()]);
    let mut kept = start.clone();
    let sites = merge(&mut kept, &start, &cookies(&[]), "www.a.test");
    assert_eq!(kept, cookies(&[there]));
    assert_eq!(changed(&sites), ["a.test"]);
}

#[test]
fn a_newer_login_of_another_session_gives_way_only_on_its_own_site() {
    let (theirs, mine) = (cookie("sid", "2", "a.test"), cookie("sid", "3", "a.test"));
    let start = cookies(&[cookie("sid", "1", "a.test")]);
    // A cookie of another name is no reason against a new one.
    let (other, new) = (cookie("other", "1", "a.test"), cookie("new", "1", "a.test"));
    let mut kept = cookies(from_ref(&other));
    merge(&mut kept, &start, &cookies(from_ref(&new)), "b.test");
    assert_eq!(kept, cookies(&[other, new]));
    let mut kept = cookies(from_ref(&theirs));
    let sites = merge(&mut kept, &start, &cookies(from_ref(&mine)), "b.test");
    assert_eq!(kept, cookies(&[theirs]));
    assert!(sites.is_empty());
    let sites = merge(&mut kept, &start, &cookies(from_ref(&mine)), "a.test");
    assert_eq!(kept, cookies(&[mine]));
    assert_eq!(changed(&sites), ["a.test"]);
}

#[test]
fn a_sign_out_here_keeps_a_newer_login_of_another_session() {
    let theirs = cookie("sid", "2", "a.test");
    let mut kept = cookies(from_ref(&theirs));
    let sites = merge(&mut kept, &cookies(&[cookie("sid", "1", "a.test")]), &cookies(&[]), "a.test");
    assert_eq!(kept, cookies(&[theirs]));
    assert!(sites.is_empty());
}

#[test]
fn storage_counts_only_for_its_own_name() {
    let entry = json!({"origin": "https://a.test:8443", "localStorage": [{"name": "t", "value": "1"}]});
    let start = json!({"cookies": [], "origins": [entry]});
    let mut kept = start.clone();
    assert!(merge(&mut kept, &start, &cookies(&[]), "www.a.test").is_empty());
    assert_eq!(kept, start);
    assert_eq!(changed(&merge(&mut kept, &start, &cookies(&[]), "a.test")), ["a.test"]);
    assert_eq!(kept, cookies(&[]));
}

#[test]
fn a_host_is_read_from_any_address() {
    for (url, name) in [
        ("https://a.test/x?y", "a.test"),
        ("http://user:word@a.test:81/", "a.test"),
        ("http://[::1]:80/", "::1"),
        ("about:blank", ""),
    ] {
        assert_eq!(host(url), name, "{url}");
    }
}

#[test]
fn a_site_below_ends_at_a_dot() {
    assert!(is_below("www.a.test", "a.test") && is_below("a.test", "a.test"));
    assert!(!is_below("nota.test", "a.test") && !is_below("a.test", ""));
}

proptest! {
    #[test]
    fn a_sealed_text_opens_only_whole_and_with_its_key(
        text in prop::collection::vec(any::<u8>(), 0..300),
        place in any::<prop::sample::Index>(),
    ) {
        let cipher = XChaCha20Poly1305::new(&Key::generate());
        let mut sealed = seal(&cipher, &text).map_err(TestCaseError::fail)?;
        prop_assert_eq!(unseal(&cipher, &sealed), Ok(text));
        prop_assert!(unseal(&XChaCha20Poly1305::new(&Key::generate()), &sealed).is_err());
        let place = place.index(sealed.len());
        prop_assert!(unseal(&cipher, &sealed[..place]).is_err());
        sealed[place] ^= 1;
        prop_assert!(unseal(&cipher, &sealed).is_err());
    }
}
