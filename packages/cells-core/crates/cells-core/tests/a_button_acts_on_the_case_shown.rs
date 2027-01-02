//! A `<callAction>` whose `target` names an action every case of a
//! conditional declares (`<updateValue name="u">` in each) acts on the one
//! of the case shown, and on none while no case that declares it is shown
//! (CHOICES-1.3, #3840).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn press(doc: &mut Document, name: &str) {
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "callAction", &[]);
}

fn errors(doc: &Document) -> usize {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .count()
}

#[test]
fn an_update_each_case_declares_is_the_one_shown() {
    const SRC: &str = r#"<booleanInput name="b"/><group name="g"><number name="k">0</number>
        <conditionalContent name="cc"><case condition="$b"><updateValue name="u" target="$k" newValue="$k+1"/></case><else><updateValue name="u" target="$k" newValue="$k+10"/></else></conditionalContent>
        <callAction name="go" target="$cc.u" actionName="updateValue"/></group>
        <group copy="$g" name="h"/><callAction name="e" extend="$g.go"/>"#;
    let mut doc = load(SRC).unwrap();
    assert_eq!(errors(&doc), 0, "{:?}", doc.diagnostics());
    for name in ["g.go", "h.go", "e"] {
        press(&mut doc, name);
    }
    let held = |doc: &Document| ["g.k", "h.k"].map(|k| common::v(doc, k, "value"));
    assert_eq!(held(&doc), [20.0, 10.0]);
    common::set(&mut doc, "b", "value", 1.0);
    for name in ["g.go", "h.go", "e"] {
        press(&mut doc, name);
    }
    assert_eq!(held(&doc), [22.0, 11.0]);
}

#[test]
fn one_in_a_case_not_shown_does_nothing() {
    let mut doc = load(
        r#"<booleanInput name="b"/><number name="k">0</number>
        <conditionalContent name="cc"><case condition="$b"><updateValue name="u" target="$k" newValue="$k+1"/></case></conditionalContent>
        <callAction name="go" target="$cc.u" actionName="updateValue"/>"#,
    )
    .unwrap();
    press(&mut doc, "go");
    assert_eq!(common::v(&doc, "k", "value"), 0.0);
    common::set(&mut doc, "b", "value", 1.0);
    press(&mut doc, "go");
    assert_eq!(common::v(&doc, "k", "value"), 1.0);
}

#[test]
fn an_animation_each_case_declares_is_started() {
    let doc = load(
        r#"<booleanInput name="b"/><number name="n">1</number>
        <conditionalContent><case condition="$b"><animateFromSequence name="toStage" target="$n" from="1" to="5"/></case><else><animateFromSequence name="toStage" target="$n" from="10" to="15"/></else></conditionalContent>
        <callAction name="go" target="$toStage" actionName="startAnimation"/>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), 0, "{:?}", doc.diagnostics());
}
