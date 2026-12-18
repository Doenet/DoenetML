//! A `<text>` whose content is one reference to a component with no value
//! (a `<group>`, a repeat, a `<conditionalContent>`, a `<line>`, a
//! `<collect>`, a `<section>`, a `<graph>`) loaded with a panic in the
//! seal's type check: the text's value aliased what has no value. It is
//! `cells-no-default-prop` now, as the same reference among text, or in a
//! `<math>`, a `<number>` or a `<boolean>`, already was.

use cells_core::testing::test_utils::load;

/// Each source loads, with `cells-no-default-prop` among its diagnostics.
fn refused(sources: &[&str]) {
    for src in sources {
        let doc = load(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert!(codes.contains(&"cells-no-default-prop"), "{src}: {codes:?}");
    }
}

/// The shapes that panicked: a text of one reference to each.
#[test]
fn a_text_of_a_valueless_component_loads_with_an_error() {
    refused(&[
        r#"<group name="g"><text>x</text></group><p><text>$g</text></p>"#,
        r#"<group name="g">x</group><p><text>$g</text></p>"#,
        r#"<group name="g"><number>2</number></group><p><text>$g</text></p>"#,
        r#"<repeat name="g" for="1 2" valueName="v"><text>$v</text></repeat><p><text>$g</text></p>"#,
        r#"<conditionalContent name="g" condition="true"><text>a</text></conditionalContent><p><text>$g</text></p>"#,
        r#"<line name="g" through="(0,0) (1,1)"/><p><text>$g</text></p>"#,
        r#"<p name="q"><math>1</math></p><collect name="g" from="$q" componentType="math"/><p><text>$g</text></p>"#,
        r#"<section name="g"><text>x</text></section><p><text>$g</text></p>"#,
        r#"<graph name="g"/><p><text>$g</text></p>"#,
    ]);
}

/// The shapes near them, which already loaded with the error.
#[test]
fn a_group_in_other_value_tags_loads_with_an_error() {
    refused(&[
        r#"<group name="g"><text>x</text></group><p><text>a $g b</text></p>"#,
        r#"<group name="g"><number>2</number></group><p><math>$g + 1</math></p>"#,
        r#"<group name="g"><number>2</number></group><p><number>$g + 1</number></p>"#,
        r#"<group name="g"><boolean>true</boolean></group><p><boolean>$g</boolean></p>"#,
    ]);
}

/// What has a value is shown as before: a selection, a sequence.
#[test]
fn a_text_of_a_valued_component_is_its_text() {
    let doc =
        load(r#"<sequence name="g" from="1" to="2"/><p name="p"><text>$g</text></p>"#).unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1, 2");
    assert!(doc.diagnostics().is_empty());
}
