//! A container extended shows the `<feedback extend="$aw.feedback"/>` it
//! holds as its source does (REFERENCES-1.9, #3767): the award's feedback,
//! once the answer is submitted, and none again when it earns none.

mod common;
use cells_core::testing::test_utils::load;
use common::{text, type_into};

#[test]
fn an_awards_feedback_shows_in_what_is_extended() {
    let mut doc = load(
        r#"<answer name="ans"><mathInput name="mi"/><award name="aw" feedbackText="good"><math>x</math></award></answer>
        <p name="a">v<feedback extend="$aw.feedback"/></p><p name="b" extend="$a"/>
        <repeat name="r" for="1 2" valueName="k"><p name="c">$k<feedback extend="$aw.feedback"/></p></repeat>
        <p name="d" extend="$r[2].c"/><p name="e" extend="$d"/>
        <shuffle name="sh"><p>A</p><feedback extend="$aw.feedback"/></shuffle><section name="s"><shuffle extend="$sh"/></section>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    for (typed, shown) in [("", ""), ("x", "good"), ("y", ""), ("x", "good")] {
        if !typed.is_empty() {
            type_into(&mut doc, "mi", typed);
            doc.submit(doc.resolve_path("ans").unwrap());
        }
        for (name, before) in [("a", "v"), ("b", "v"), ("d", "2"), ("e", "2")] {
            assert_eq!(text(&doc, name), format!("{before}{shown}"), "{name}");
        }
        let s = text(&doc, "s");
        assert_eq!(s.contains("good"), !shown.is_empty(), "{s}");
    }
}
