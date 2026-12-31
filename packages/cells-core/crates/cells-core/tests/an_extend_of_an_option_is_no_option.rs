//! An option means something only in its select: an `<option extend>` is
//! no option, an error at it (doenet-e0061), so a select left with too few
//! options is an error too (doenet-e0035, REFERENCES-1.9, #5087).

use cells_core::testing::test_utils::load;

#[test]
fn is_an_error_and_leaves_too_few() {
    let doc = load(
        r#"<p>[<select numToSelect="2"><option name="o1">a</option><option extend="$o1"/></select>]</p>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"doenet-e0061"), "{codes:?}");
    assert!(codes.contains(&"doenet-e0035"), "{codes:?}");
}

#[test]
fn a_copy_of_one_is_one() {
    let doc = load(
        r#"<p name="p"><select numToSelect="2"><option name="o1">a</option><option copy="$o1"/></select></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn is_an_error_where_enough_are_left() {
    let doc = load(
        r#"<p name="p"><select><option name="o1">a</option><option extend="$o1"/></select></p>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0061"]);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "a");
}
