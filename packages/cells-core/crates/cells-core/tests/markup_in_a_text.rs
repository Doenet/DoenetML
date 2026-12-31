//! A reference to inline markup in a `<text>` is its text, as the markup
//! written there is (text.markup, VALUES-1.1, #5515).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_reference_to_markup_in_a_text_is_its_text() {
    let doc = load(
        r#"<p><em name="e">c <math>x</math></em><q name="q">z</q></p><p name="p"><text>$e</text>|<text>a $e $q</text></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(common::text(&doc, "p"), r#"c x|a c x "z""#);
}

#[test]
fn a_text_in_markup_that_reads_it_is_a_cycle_at_each_reference() {
    let doc = load(
        r#"<p><em name="g"><text>$v</text></em><text name="v">$g</text></p><p name="p">end</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0005", "doenet-e0005"]);
    assert_eq!(common::text(&doc, "p"), "end");
}
