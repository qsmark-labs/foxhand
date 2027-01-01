use proptest::prelude::*;

use super::*;

#[test]
fn the_command_is_found_behind_flags() {
    assert_eq!(commands(&["open", "close"]), ["open"]);
    // `host` may be the value of the flag or the command.
    assert_eq!(commands(&["--proxy", "host", "close", "x"]), ["host", "close"]);
    assert_eq!(commands(&["--json"]), [] as [&str; 0]);
}

#[test]
fn only_a_close_closes() {
    assert!(closes(&["close"]) && closes(&["--proxy", "x", "quit"]) && closes(&["exit", "--all"]));
    assert!(!closes(&["click", "close"]) && !closes(&["close", "--help"]) && !closes(&["close", "-h"]));
    assert!(closes_all(&["close", "--all"]) && closes_all(&["--all", "quit"]));
    assert!(!closes_all(&["close"]) && !closes_all(&["open", "--all"]));
}

#[test]
fn only_short_plain_text_is_typed() {
    assert!(is_typed("a") && is_typed(&"ž".repeat(LONGEST_TYPED)));
    assert!(!is_typed("") && !is_typed("a\nb") && !is_typed(&"a".repeat(LONGEST_TYPED + 1)));
}

#[test]
fn output_is_copied_without_noise_and_a_file_is_noticed() {
    let mut shown = Vec::new();
    let text = "one\u{1b}[31m\n[agent-browser] save: x\n[agent-browser] restore: x\nERR_ABORTED\ntail";
    assert!(relay(Some(text.as_bytes()), &mut shown));
    assert_eq!(String::from_utf8_lossy(&shown), "one[31m\nERR_ABORTED\ntail");
    shown.clear();
    assert!(!relay(Some(&b"[agent-browser] crashed\nsave: x\n"[..]), &mut shown));
    assert_eq!(String::from_utf8_lossy(&shown), "[agent-browser] crashed\nsave: x\n");
}

#[test]
fn a_lock_has_one_holder() -> Result<()> {
    let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
    let dir = folder.path().join("session");
    let first = claim(&dir, SCRIPT_LOCK, false)?;
    assert!(first.is_some() && has_script(&dir));
    assert!(claim(&dir, SCRIPT_LOCK, false)?.is_none());
    drop(first);
    assert!(!has_script(&dir));
    assert!(claim(&dir, SCRIPT_LOCK, false)?.is_some());
    Ok(())
}

#[test]
fn every_policy_but_the_open_one_locks_the_agent_out() -> Result<()> {
    let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
    let (root, dir) = (folder.path(), folder.path().join("session"));
    private_folder(&dir)?;
    assert!(locked(&dir).is_ok_and(|locked| !locked) && !any_locked(root)?);
    // An empty one was cut off by a crash.
    for (text, is_locked) in [(ALLOW, false), (LOCK, true), (SAVING, true), (CLOSING, true), ("", true)] {
        fs::write(policy(&dir), text).map_err(at(&dir))?;
        assert!(locked(&dir).is_ok_and(|locked| locked == is_locked), "{text}");
        assert_eq!(any_locked(root)?, is_locked, "{text}");
    }
    // Nobody knows what an unreadable one says.
    remove(&policy(&dir))?;
    private_folder(&policy(&dir))?;
    assert!(locked(&dir).is_err());
    Ok(())
}

#[test]
fn the_folder_of_a_session_is_private() -> Result<()> {
    let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
    let dir = folder.path().join("a/b");
    private_folder(&dir)?;
    assert_eq!(fs::metadata(&dir).map_err(at(&dir))?.permissions().mode() & 0o777, 0o700);
    Ok(())
}

#[test]
fn a_pause_is_a_human_one() {
    assert!((0..1000).map(|_| pause()).all(|pause| (60..180).contains(&pause)));
}

#[test]
fn a_name_is_no_way_up() {
    assert!(is_name("a-B_1"));
    assert!(!is_name("") && !is_name(".") && !is_name("..") && !is_name("a/b"));
}

proptest! {
    #[test]
    fn a_cleaned_text_cannot_control_a_terminal(text in any::<String>()) {
        let clean = clean(&text);
        prop_assert!(clean.chars().all(|c| !c.is_control() || c == '\n' || c == '\t'));
        let kept = |text: &str| text.chars().filter(|c| !c.is_control()).count();
        prop_assert_eq!(kept(&clean), kept(&text));
    }

    #[test]
    fn a_name_never_leaves_its_folder(name in "[a-z./\\\\_ -]{0,6}") {
        let path = Path::new("/root").join(&name);
        let stays = path.parent() == Some(Path::new("/root")) && path.file_name() == Some(name.as_ref());
        prop_assert!(!is_name(&name) || stays);
    }
}
