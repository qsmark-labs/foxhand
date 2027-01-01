use proptest::prelude::*;

use super::*;

fn args(words: &[&str]) -> Result<Args> {
    split(words.iter().map(ToString::to_string))
}

#[test]
fn own_flags_are_taken_out_anywhere() -> Result<()> {
    let args = args(&["open", "--session", "a", "url", "--engine=lightpanda", "--input-mode", "instant"])?;
    assert_eq!(args.session.as_deref(), Some("a"));
    assert_eq!(args.engine.as_deref(), Some("lightpanda"));
    assert_eq!(args.input.as_deref(), Some("instant"));
    assert_eq!(args.rest, ["open", "url"]);
    Ok(())
}

#[test]
fn what_follows_a_script_or_two_dashes_is_not_read() -> Result<()> {
    assert_eq!(args(&["run", "a.rhai", "--engine", "x", "--state"])?.rest.len(), 5);
    let before = args(&["run", "--engine", "x", "a.rhai", "--state"])?;
    assert_eq!((before.engine.as_deref(), before.rest.len()), (Some("x"), 3));
    assert_eq!(args(&["fill", "#a", "--", "--state"])?.rest, ["fill", "#a", "--", "--state"]);
    Ok(())
}

#[test]
fn a_flag_without_its_value_is_refused() {
    assert_eq!(args(&["open", "--session"]).err().as_deref(), Some("--session needs a value"));
}

#[test]
fn a_handoff_waits_whole_minutes() {
    assert_eq!(minutes(2), Ok(Duration::from_secs(120)));
    assert!(minutes(0).is_err() && minutes(-1).is_err() && minutes(i64::MAX).is_err());
}

#[test]
fn a_session_is_named_like_its_script() {
    assert_eq!(name_of("/some/my papers_2.rhai"), "my-papers_2");
}

proptest! {
    #[test]
    fn no_owned_flag_passes(
        flag in prop::sample::select(&OWNED[..]),
        before in prop::collection::vec("[a-z]{1,5}", 0..4),
        value in prop::option::of("[a-z]{1,5}"),
    ) {
        prop_assume!(before.first().is_none_or(|word| word != "run"));
        let flag = value.map_or(flag.to_owned(), |value| format!("{flag}={value}"));
        prop_assert!(split(before.into_iter().chain([flag])).is_err());
    }

    #[test]
    fn a_script_of_any_name_gets_a_session(stem in "[^/\0.]{1,20}") {
        let name = name_of(&format!("/some/{stem}.rhai"));
        prop_assert!(session::is_name(&name));
    }
}
