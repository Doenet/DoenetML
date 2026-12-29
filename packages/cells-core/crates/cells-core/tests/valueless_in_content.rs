//! In a value tag's content, a function in a number and a label in a math
//! are blanks with a warning at the reference, as a line in a number is
//! (VALUES-1.3, #4513).

use cells_core::testing::test_utils::load;

#[test]
fn a_function_in_a_number_and_a_label_in_a_math_are_blanks() {
    let doc = load(
        r#"<setup><function name="f">x^2</function><label name="lb">x</label></setup><p name="n"><number>$f</number></p><p name="m"><math>$lb</math></p><p name="k"><math>$f</math></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("n").unwrap()),
        "\u{ff3f}"
    );
    assert_eq!(
        doc.rendered_text(doc.resolve_path("m").unwrap()),
        "\u{ff3f}"
    );
    // A math reads a function's formula.
    assert_eq!(doc.rendered_text(doc.resolve_path("k").unwrap()), "x²");
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-w0203", "doenet-w0203"]);
}
