//! `isLatex` on the texts the current core makes of `<text>` (#2866): a
//! `<latex>`'s `math` reads its text as LaTeX unless it is written false,
//! and a `<pluralize>` and an `<extractMathOperator>` take it as a
//! `<text>` does.

use cells_core::testing::test_utils::load;

fn shown(src: &str, names: &[&str]) -> (Vec<String>, Vec<String>) {
    let doc = load(src).unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    let texts = names
        .iter()
        .map(|n| doc.rendered_text(doc.resolve_path(n).expect("the element")))
        .collect();
    (texts, codes)
}

#[test]
fn a_latex_written_not_latex_reads_its_math_as_text() {
    let (texts, codes) = shown(
        r#"<latex name="l">\frac{x}{2}</latex><latex name="l2" isLatex="false">\frac{x}{2}</latex>
           <p name="a">$l.math</p><p name="b">$l2.math</p><p name="c">$l2.isLatex</p>"#,
        &["a", "b", "c"],
    );
    assert_eq!(texts, ["x/2", "＿", "false"]);
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn a_pluralize_and_an_operator_named_take_is_latex() {
    let (texts, codes) = shown(
        r#"<pluralize name="l" isLatex>x^{2}</pluralize><extractMathOperator name="o" isLatex>x+1</extractMathOperator>
           <p name="a">$l.isLatex</p><p name="b">$o.isLatex</p><p name="c">$o</p>"#,
        &["a", "b", "c"],
    );
    assert_eq!(texts, ["true", "true", "+"]);
    assert!(codes.is_empty(), "{codes:?}");
}
