//! An attribute written on an extend of an entry of a list of points or
//! vectors replaces the entry's (REFERENCES-1.5, #5311), and the extend is
//! the entry still: a move of one moves the other.

mod common;
use cells_core::testing::test_utils::load;
use common::*;

const LISTS: &str = r#"<list name="pl" type="point"><point><label>P</label>(5,6)</point> (7,8)</list>
    <list name="vl" type="vector"><vector headDraggable="false">(1,2)</vector> (5,6)</list>"#;

#[test]
fn its_label_name_and_what_can_be_dragged_are_its_own() {
    let mut doc = load(&format!(
        r#"{LISTS}<graph><point name="A" extend="$pl[1]" labelIsName/><point name="B" extend="$pl[1]"/>
        <point name="C" extend="$pl[2]" labelIsName draggable="false"/>
        <vector name="V" extend="$vl[2]" draggable="false"/>
        <vector name="W" extend="$vl[1]" draggable="false" tailDraggable="true"/>
        <vector name="U" extend="$vl[2]" headDraggable="false" styleNumber="3"/></graph>
        <graph><point name="A2" extend="$A"/></graph>
        <p name="l">$A.label $A2.label $B.label $C.label $pl[1].label</p>
        <p name="d">$A.draggable $C.draggable</p>
        <p name="v">$V.draggable $V.headDraggable $V.tailDraggable</p>
        <p name="w">$W.draggable $W.headDraggable $W.tailDraggable</p>
        <p name="u">$U.draggable $U.headDraggable $U.tailDraggable $U.styleNumber</p>
        <p name="q">$pl | $A $C</p>"#
    ))
    .unwrap();
    for (name, shown) in [
        ("l", "A A P C P"),
        ("d", "true false"),
        ("v", "false false false"),
        ("w", "false false true"),
        ("u", "true false true 3"),
        ("q", "(5, 6), (7, 8) | (5, 6) (7, 8)"),
    ] {
        assert_eq!(text(&doc, name), shown, "{name}");
    }
    move_point(&mut doc, "A", 1.0, 1.0);
    assert_eq!(text(&doc, "q"), "(1, 1), (7, 8) | (1, 1) (7, 8)");
}

/// `fixed` holds the extend, and not the entry.
#[test]
fn a_fixed_extend_of_an_entry_is_held() {
    let mut doc = load(&format!(
        r#"{LISTS}<graph><point name="A" extend="$pl[1]" fixed/><point name="C" extend="$pl[2]" fixed/>
        <point name="D" extend="$pl[2]"/></graph><p name="q">$pl $C</p>"#
    ))
    .unwrap();
    move_point(&mut doc, "D", 1.0, 1.0);
    assert_eq!(text(&doc, "q"), "(5, 6), (1, 1) (1, 1)");
    for name in ["A", "C"] {
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "movePoint", &[3.0, 3.0]);
        assert_eq!(text(&doc, "q"), "(5, 6), (1, 1) (1, 1)", "{name}");
    }
}
