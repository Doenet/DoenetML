//! A shape's point read through an index a value decides is the blank
//! while the index names no iteration, as the shape itself is, not a
//! point of two blanks (LISTS-1.2, #4592).

use cells_core::testing::test_utils::load;

mod common;

const DOC: &str = r#"<mathInput name="n" prefill="2"/><mathInput name="tn" prefill="TN"/>
<repeatForSequence name="r" from="1" to="$n" valueName="v"><line name="l" through="(1,2) (3,$v)"/></repeatForSequence>
<p name="p">$r[$tn].l.points[2]|<point>$r[$tn].l.points[2]</point>|<point extend="$r[$tn].l.points[2]"/></p>
<circle name="c"/><p name="q">$c.center</p>"#;

#[test]
fn a_shapes_point_of_no_iteration_is_the_blank() {
    let doc = load(&DOC.replace("TN", "3")).unwrap();
    assert_eq!(common::text(&doc, "p"), "＿|＿|＿");
    // A shape's own point of blank coordinates still shows them.
    assert_eq!(common::text(&doc, "q"), "(0, 0)");
    let doc = load(&DOC.replace("TN", "2")).unwrap();
    assert_eq!(common::text(&doc, "p"), "(3, 2)|(3, 2)|(3, 2)");
}
