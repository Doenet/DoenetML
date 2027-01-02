//! A math made from an `<m>` whose LaTeX is no math is a blank, with a
//! warning at the `<m>`, or an info where a reader enters the LaTeX
//! (VALUES-1.2, DIAGNOSTICS-2.9, #5767).

use cells_core::testing::test_utils::load;

fn codes(source: &str) -> Vec<&'static str> {
    let doc = load(source).unwrap();
    doc.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn latex_that_is_no_math_is_a_warning_where_it_is_read_as_math() {
    assert_eq!(
        codes(r"<p><math><m>\text{hi}</m></math></p>"),
        ["doenet-w0196"]
    );
    // Read twice, it is said once.
    assert_eq!(
        codes(r#"<p><m name="a">\text{hi}</m><math>$a</math><number>$a</number></p>"#),
        ["doenet-w0196"]
    );
    // Only shown, empty, or math.
    assert!(codes(r#"<p><m name="a">\text{hi}</m>$a<math><m/></math></p>"#).is_empty());
    assert!(codes(r"<p><math><m>x^2+\frac{1}{2}</m></math></p>").is_empty());
}

#[test]
fn latex_a_reader_enters_is_an_info() {
    let input = |prefill: &str| {
        codes(&format!(
            r#"<textInput name="t" prefill="{prefill}"><label>t</label></textInput><p><math><m>$t</m></math></p>"#
        ))
    };
    assert_eq!(input(r"\text{a}"), ["cells-latex-from-input"]);
    assert_eq!(input("x^2"), ["cells-latex-from-input"]);
    // A math input's LaTeX is always math.
    assert!(
        codes(r#"<mathInput name="t"><label>t</label></mathInput><p><math><m>$t^2</m></math></p>"#)
            .is_empty()
    );
}
