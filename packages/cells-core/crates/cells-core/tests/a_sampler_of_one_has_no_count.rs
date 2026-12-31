//! A sampler that samples one value stands for that number, as a
//! selection that picks one does: it is no collection and has no
//! `numItems`, an error at the reference (CHOICES-1.8, LISTS-1.3, #5693).

use cells_core::testing::test_utils::load;

#[test]
fn its_count_names_nothing() {
    let doc = load(
        r#"<sampleRandomNumbers name="w" type="discreteUniform" from="4" to="4"/>
<p name="p">$w.numItems</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-e0106"),
        "{:?}",
        doc.diagnostics()
    );
}

#[test]
fn one_of_several_has_one() {
    let doc = load(
        r#"<sampleRandomNumbers name="w" numSamples="3" type="discreteUniform" from="4" to="4"/>
<p name="p">$w.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "3");
}
