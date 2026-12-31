//! A function whose variables are read from an input has an info at load
//! at the attribute: a reader could enter other variables, or another
//! number of them (DIAGNOSTICS-2.9, #5180). Variables written, or read
//! from a math no reader enters, have none.

use cells_core::testing::test_utils::load;

#[test]
fn variables_from_an_input_are_an_info_at_load() {
    let doc = load(
        r#"<mathInput name="mi" prefill="0"/><mathInput name="v" prefill="x"/><setup><function name="f" variables="$v" simplify="none">sin(x)</function></setup><p name="p">$$f($mi)</p>"#,
    )
    .unwrap();
    let infos: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0068")
        .map(|d| d.attribute.clone())
        .collect();
    assert_eq!(infos, [Some("variables".to_string())]);
}

#[test]
fn variables_written_or_from_a_math_are_none() {
    let doc = load(
        r#"<math name="v">x</math><setup><function name="f" variables="$v">sin(x)</function><function name="g" variable="y">y</function></setup><p name="p">$$f(0)|$$g(2)</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "0|2");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}
