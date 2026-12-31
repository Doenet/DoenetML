//! One that samples or selects one number stands for it (CHOICES-1.8):
//! its `value` and `text` are that number's (#5687).

use cells_core::testing::test_utils::load;

#[test]
fn value_and_text_are_the_numbers() {
    let doc = load(
        r#"<sampleRandomNumbers name="w" type="discreteUniform" from="4" to="4"/>
<sampleRandomNumbers name="v" type="discreteUniform" from="5" to="5" numSamples="1"/>
<selectRandomNumbers name="s" type="discreteUniform" from="6" to="6"/>
<samplePrimeNumbers name="pp" from="3" to="4"/>
<selectPrimeNumbers name="q" from="3" to="4"/>
<p name="p">$w.value $w.text|$v.value $v.text|$s.value $s.text|$pp.value $pp.text|$q.value $q.text</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "4 4|5 5|6 6|3 3|3 3"
    );
}

#[test]
fn of_several_they_name_nothing() {
    let doc = load(
        r#"<sampleRandomNumbers name="w" numSamples="2" type="discreteUniform" from="4" to="4"/><p>$w.value</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0106"));
}
