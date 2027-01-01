//! A selection may leave out more than 60 values: nothing in the specs
//! limits how many (CHOICES-2.4, #5447).

use cells_core::testing::test_utils::load;

#[test]
fn excludes_more_than_sixty() {
    let doc = load(
        r#"<variantControl uniqueVariants="false"/>
<setup><sequence name="odds" from="1" to="121" step="2"/></setup>
<p name="p"><selectFromSequence to="200" exclude="$odds"/></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let v: f64 = doc
        .rendered_text(doc.resolve_path("p").unwrap())
        .trim()
        .parse()
        .unwrap();
    assert!(
        (1.0..=200.0).contains(&v) && (v > 121.0 || v % 2.0 == 0.0),
        "{v}"
    );
}
