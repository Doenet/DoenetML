//! A choice's `disabled` written as a reference or an expression is true
//! while it is (ATTRIBUTES-1.2, ATTRIBUTES-1.3, #4874), and
//! `disableWrongChoices` still disables it once submitted wrong.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_choice_is_disabled_while_its_reference_says_so() {
    let mut doc = load(
        r#"<booleanInput name="z"><label>closed</label></booleanInput><mathInput name="n" prefill="0"/>
<choiceInput name="ci"><choice name="c1" disabled="$z">p</choice><choice>q</choice></choiceInput>
<answer name="a"><choice name="c2" disabled="$n = 1">p</choice><choice credit="1">q</choice></answer>
<p name="p">$c1.disabled $c2.disabled</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "false false");
    common::set(&mut doc, "z", "value", 1.0);
    let n = doc.resolve_path("n").unwrap();
    let h = doc.parse_math_latex_for(n, "1").unwrap();
    doc.act(n, "updateImmediateValue", &[h]);
    doc.act(n, "updateValue", &[]);
    assert_eq!(common::text(&doc, "p"), "true true");
    // A disabled choice can't be chosen.
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0]);
    assert!(doc.value("ci", "selectedIndex").is_some_and(f64::is_nan));
}

#[test]
fn a_wrong_choice_disabled_by_reference_is_disabled_once_submitted() {
    let mut doc = load(
        r#"<answer name="a" disableWrongChoices><choiceInput name="ci"><choice name="c1">p</choice><choice name="c2" disabled="$b">q</choice><choice credit="1">r</choice></choiceInput></answer><boolean name="b">false</boolean>
<p name="p">$c1.disabled $c2.disabled</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "false false");
    let (ci, a) = (
        doc.resolve_path("ci").unwrap(),
        doc.resolve_path("a").unwrap(),
    );
    doc.act(ci, "updateSelectedIndices", &[2.0]);
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(common::text(&doc, "p"), "false true");
    doc.act(ci, "updateSelectedIndices", &[1.0]);
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(common::text(&doc, "p"), "true true");
}
