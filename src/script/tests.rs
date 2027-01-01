use super::*;

fn table(text: &str) -> Result<Array> {
    let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
    let file = folder.path().join("list.tsv");
    fs::write(&file, text).map_err(at(&file))?;
    read_tsv(&file)
}

#[test]
fn a_table_is_read_with_its_names() -> Result<()> {
    let rows = table("\u{feff}name\turl\r\n\none\thttp://a\r\ntwo\t\n")?;
    let rows: Vec<Map> = rows.into_iter().filter_map(Dynamic::try_cast).collect();
    let cells: Vec<_> = rows.iter().map(|row| (row["name"].to_string(), row["url"].to_string())).collect();
    assert_eq!(cells, [("one".to_owned(), "http://a".to_owned()), ("two".to_owned(), String::new())]);
    assert!(table("")?.is_empty());
    Ok(())
}

#[test]
fn a_short_line_is_named_by_its_number() {
    let error = table("a\tb\n\n1\t2\n3\n").err().unwrap_or_default();
    assert!(error.ends_with("list.tsv:4: 1 columns, not 2"), "{error}");
}

#[test]
fn lines_are_added_in_a_new_folder() -> Result<()> {
    let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
    let file = folder.path().join("new/done.txt");
    append(&file, "one")?;
    append(&file, "two")?;
    assert_eq!(fs::read_to_string(&file).map_err(at(&file))?, "one\ntwo\n");
    Ok(())
}

#[test]
fn an_answer_of_the_page_keeps_its_type() {
    assert_eq!(value("3").as_int(), Ok(3));
    assert_eq!(value("true").as_bool(), Ok(true));
    assert_eq!(value("[1]").into_array().map(|list| list.len()), Ok(1));
    assert_eq!(value("no json").to_string(), "no json");
}
