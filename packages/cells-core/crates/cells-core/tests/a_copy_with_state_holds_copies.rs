//! A copy with state of a repeat holds what it held when it was made, a
//! coordinate that is itself a copy among it (COPIES-1.2,
//! INHERITANCE-2.3).

use cells_core::testing::test_utils::load;
mod common;

#[test]
fn a_coordinate_that_is_a_copy_keeps_where_it_was_dragged() {
    for copy in ["copy", "copyWithState"] {
        let mut doc = load(&format!(
            r#"<graph><group name="gr"><repeatForSequence name="r" length="2" valueName="i"><point name="A">(1, <number {copy}="$i"/>)</point></repeatForSequence><setup><point name="P" extend="$r[1]"/></setup></group></graph>
            <graph><conditionalContent name="cc" condition="$show"><group name="c" copyWithState="$gr"/></conditionalContent></graph><booleanInput name="show"/>"#
        ))
        .unwrap();
        let at =
            |doc: &cells_core::Document| ["x", "y"].map(|prop| common::v(doc, "cc.c.r[1].A", prop));
        common::move_point(&mut doc, "gr.P", -1.0, 7.0);
        common::set(&mut doc, "show", "value", 1.0);
        assert_eq!(at(&doc), [-1.0, 7.0], "{copy}");
        common::move_point(&mut doc, "gr.P", 2.0, -9.0);
        assert_eq!(at(&doc), [-1.0, 7.0], "{copy}");
    }
}

/// Groups whose maths extend each other are in error, each at its own; a
/// copy with state of them loads too (it went round them without end).
#[test]
fn a_copy_of_extends_of_each_other_loads() {
    let body = r#"<module name="z"><group name="k"><math extend="$l"/></group>
        <group name="l"><math extend="$k"/></group></module>"#;
    let src = format!(r#"{body}<module copyWithState="$z"/><text name="t">after</text>"#);
    let doc = cells_core::testing::test_utils::load(&src).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == cells_core::DiagnosticKind::Error)
    );
}
