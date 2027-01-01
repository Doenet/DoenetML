//! What is typed or entered in a math input that reads as it already does is
//! no change (mathInput.changed, INTERACTION-1.8): a space in an empty one.

mod common;
use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn a_blank_entered_over_a_blank_changes_nothing() {
    let mut doc = load(
        r#"<mathInput name="m"/><number name="n">1</number>
        <updateValue target="$n" newValue="$n+1" triggerWith="$m"/>
        <p name="p">$m.valueChanged $m.immediateValueChanged $n</p>"#,
    )
    .unwrap();
    let m = doc.resolve_path("m").unwrap();
    for (typed, immediate, entered) in [
        (" ", "false false 1", "false false 1"),
        ("x", "false true 1", "true true 2"),
        ("", "true true 2", "true true 3"),
    ] {
        let h = doc.parse_math_latex_for(m, typed).unwrap();
        doc.act(m, "updateImmediateValue", &[h]);
        assert_eq!(text(&doc, "p"), immediate, "typing {typed:?}");
        doc.act(m, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), entered, "entering {typed:?}");
    }
}
