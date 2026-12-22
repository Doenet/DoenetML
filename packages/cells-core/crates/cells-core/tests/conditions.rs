/// An entry of a list of texts compares as a text in a condition (#2995).
#[test]
fn an_entry_of_a_text_list_compares_as_a_text() {
    let doc = cells_core::testing::test_utils::load(
        r#"<list type="text" name="l">a b</list><boolean name="b">$l[1] = a and $l[2] != a</boolean>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells"))
    );
    assert_eq!(doc.value("b", "value"), Some(1.0));
}
