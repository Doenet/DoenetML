//! A function made into a math is its formula, and an `<m>` made into a
//! text is the text of its math (REFERENCES-2.2, #4511); a function into
//! a text or a number is still an error.

use cells_core::testing::test_utils::load;

#[test]
fn a_math_from_a_function_and_a_text_from_an_m() {
    let doc = load(
        r#"<setup><m name="e">x^2</m><function name="f">x^2</function></setup><p name="p"><math extend="$f"/>|<math extend="$e"/>|<text extend="$e"/></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "x²|x²|x²"
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn a_text_or_a_number_from_a_function_is_an_error() {
    let doc = load(
        r#"<setup><function name="f">x^2</function></setup><p name="p"><text extend="$f"/>|<number extend="$f"/></p>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0065", "doenet-e0065"]);
}
