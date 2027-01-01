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

/// What an action gives an `<m>` with nothing in it is the `<m>`'s own,
/// and a reload restores it (#5859).
#[test]
fn what_an_action_gives_an_empty_m_is_saved() {
    let src = r#"<m name="m"/><m name="e" extend="$m"/><updateValue name="u" target="$m.latex" newValue="\frac{1}{2}"/><p name="p">$m.latex|$e.latex</p>"#;
    let mut doc = cells_core::testing::test_utils::load(src).unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "|");
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(doc.rendered_text(p), r"\frac{1}{2}|\frac{1}{2}");
    let mut again = cells_core::testing::test_utils::load(src).unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    assert_eq!(again.rendered_text(p), r"\frac{1}{2}|\frac{1}{2}");
}

/// One that holds a reference has LaTeX no action can write: an error at
/// load (ACTIONS-1.2, #4120).
#[test]
fn an_action_on_the_latex_of_an_m_holding_a_reference_is_an_error() {
    let doc = cells_core::testing::test_utils::load(
        r#"<math name="k">3</math><m name="w">y $k</m><updateValue target="$w.latex" newValue="q"/>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["cells-action-never-acts"]);
}
