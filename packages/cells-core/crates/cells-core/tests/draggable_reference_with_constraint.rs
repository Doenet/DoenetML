//! `draggable` written as a reference on a point is the point's own: a
//! point or a shape in its constraint is only where to go, never drawn,
//! so it doesn't take it (point.constraints, #5222).

use cells_core::testing::test_utils::load;

#[test]
fn draggable_by_reference_beside_a_constraint_loads() {
    for (on, want) in [("true", 1.0), ("false", 0.0)] {
        let doc = load(&format!(
            r#"<boolean name="on">{on}</boolean><graph>
            <point name="P" coords="(1,2)" draggable="$on"><attractTo threshold="0.5"><point>(1,1)</point></attractTo></point>
            <point name="Q" coords="(3,2)" draggable="$on"><constrainTo><circle center="(0,0)" radius="2"/></constrainTo></point>
            </graph>"#
        ))
        .unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code.starts_with("cells-") || d.code.contains("-e"))
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(doc.value("P", "draggable"), Some(want), "{on}");
        assert_eq!(doc.value("Q", "draggable"), Some(want), "{on}");
    }
}
