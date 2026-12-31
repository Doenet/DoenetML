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
