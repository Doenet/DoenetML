//! A constant text that is a number, or constant math, is that number in
//! each of a selection's number parameters, its excludes and its count; so
//! is a text another selection picks, each it may pick. One that may be no
//! number is an error at the selection. A boolean is no count: an error at
//! the reference, and nothing is selected (ATTRIBUTES-1.2, REFERENCES-2.2,
//! VALUES-1.4, CHOICES-2.5, #5426).

use cells_core::testing::test_utils::load;

fn shows(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let shown = doc.rendered_text(doc.resolve_path("p").unwrap());
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    (shown, codes)
}

#[test]
fn a_constant_text_in_an_exclude_and_as_math() {
    let setup = r#"<variantControl uniqueVariants="false"/><setup><text name="k">2</text><text name="w">1+1</text></setup>"#;
    let (shown, codes) = shows(&format!(
        r#"{setup}<p name="p"><selectFromSequence from="1" to="3" numToSelect="$k" exclude="$k" sort/>|<selectFromSequence from="$w" to="2"/></p>"#
    ));
    assert_eq!(shown, "1, 3|2");
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn a_text_another_selection_picks() {
    for v in 1..=3 {
        let doc = cells_core::testing::test_utils::load_with_seed(
            r#"<variantControl uniqueVariants="false"/><setup><select name="a" type="text">2 2+1</select><number name="na">$a</number><selectFromSequence name="s" to="5" numToSelect="$a" exclude="$a"/></setup><p name="p"><boolean>$s.numItems = $na</boolean></p>"#,
            v,
        )
        .unwrap();
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "true");
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    }
}

#[test]
fn a_picked_text_that_may_be_no_number_is_an_error_at_the_selection() {
    let doc = load(
        r#"<variantControl uniqueVariants="false"/><setup><select name="x" type="text">x 1</select></setup><p name="p">[<selectFromSequence from="$x" to="$x+3"/>]</p>"#,
    )
    .unwrap();
    let d = doc.diagnostics();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "doenet-e0073");
    assert_eq!(d[0].attribute, None);
}

#[test]
fn a_boolean_is_no_count() {
    for src in [
        r#"<variantControl uniqueVariants="false"/><setup><boolean name="k">true</boolean></setup><p name="p">[<selectFromSequence to="3" numToSelect="$k"/>]</p>"#,
        r#"<variantControl uniqueVariants="false"/><setup><boolean name="k">true</boolean></setup><p name="p">[<select numToSelect="$k">a b</select>]</p>"#,
    ] {
        let (shown, codes) = shows(src);
        assert_eq!(shown, "[]");
        assert_eq!(codes, ["doenet-w0203"]);
    }
}
