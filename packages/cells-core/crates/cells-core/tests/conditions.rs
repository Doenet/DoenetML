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

/// A text a module copy holds, reached by name (`$a.h`, as the hardware
/// assignment's `<text>$hex</text>=$a.hex2`), compares as a text.
#[test]
fn a_text_reached_through_a_module_copy_compares_as_a_text() {
    let doc = cells_core::testing::test_utils::load(
        r#"<setup><module name="m"><moduleAttributes><number name="x">1</number></moduleAttributes><text name="h">A</text></module></setup>
        <module name="a" copy="$m" x="3"/><mathInput name="hex"><label>h</label></mathInput>
        <boolean name="b">$a.h = A</boolean><boolean name="c">$a.h = B</boolean>
        <boolean name="d"><text>$hex</text>=$a.h</boolean>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.value("b", "value"), Some(1.0));
    assert_eq!(doc.value("c", "value"), Some(0.0));
    assert_eq!(doc.value("d", "value"), Some(0.0));
}
