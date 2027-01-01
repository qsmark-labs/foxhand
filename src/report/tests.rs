use super::*;

#[test]
fn a_login_code_in_an_address_is_not_shown() {
    assert_eq!(short("https://a.test/login?code=1"), "https://a.test");
    assert_eq!(short("about:blank"), "about:blank");
}

#[test]
fn this_process_is_below_its_parent() {
    let parent = std::os::unix::process::parent_id();
    assert!(processes().get(&parent).is_some_and(|below| below.contains(&std::process::id())));
}
