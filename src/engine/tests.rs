use super::*;

fn checked(text: &str) -> Result<Engine> {
    let engine: Engine = toml::from_str(text).map_err(|e| e.to_string())?;
    engine.check()?;
    Ok(engine)
}

#[test]
fn every_example_is_an_engine() -> Result<()> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/engines");
    let files: Vec<_> = fs::read_dir(&folder).map_err(at(&folder))?.flatten().collect();
    assert!(!files.is_empty());
    for file in files {
        let path = file.path();
        let text = fs::read_to_string(&path).map_err(at(&path))?;
        checked(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

#[test]
fn a_wrong_file_is_refused() {
    for (text, reason) in [
        ("driver = 'cdp'\nargs = ['{port}']", "needs a program"),
        ("driver = 'cdp'\nprogram = 'x'", "args with {port}"),
        ("driver = 'chrome'\nargs = ['--x']", "only for the driver cdp"),
        ("driver = 'chrome'\nprogramm = 'x'", "unknown field"),
        ("driver = 'netscape'", "unknown variant"),
    ] {
        let error = checked(text).err().unwrap_or_default();
        assert!(error.contains(reason), "{text}: {error}");
    }
}

#[test]
fn a_file_overrides_what_the_driver_can_do() -> Result<()> {
    let usual = checked("driver = 'firefox'")?;
    assert!(usual.can(Ability::Takeover) && !usual.can(Ability::Pdf));
    let own = checked("driver = 'firefox'\ncan = ['pdf']")?;
    assert!(own.can(Ability::Pdf) && !own.can(Ability::Takeover));
    Ok(())
}
