//! The points of a shape that has a fixed number of them (a segment's
//! `endpoints`, a line's `points`) read whole are a list of points, as a
//! polygon's `vertices` are: in brackets in math (LISTS-2.9), and compared in
//! a `<boolean>` or an answer's `<when>`, which grades where they are when it
//! is submitted.

mod common;

use cells_core::testing::test_utils::load;
use common::{move_point, text};

const GRAPH: &str = r#"<graph name="g"><point name="P">(1,2)</point><point name="Q">(3,4)</point><lineSegment name="s" endpoints="$P $Q"/><line name="l" through="$P $Q"/><polygon name="pg" vertices="$P $Q"/></graph>"#;

#[test]
fn they_are_a_list_in_math() {
    for (content, shown) in [
        ("<math>($s.endpoints)</math>", "((1, 2), (3, 4))"),
        ("<math>{$l.points}</math>", "{(1, 2), (3, 4)}"),
        ("<boolean>$s.endpoints = $pg.vertices</boolean>", "true"),
        ("<boolean>$s.endpoints = $l.points</boolean>", "true"),
        ("<boolean>{$s.endpoints} = {(3,4), (1,2)}</boolean>", "true"),
        ("<boolean>(3,4) elementof {$l.points}</boolean>", "true"),
        ("<boolean>(3,5) elementof {$l.points}</boolean>", "false"),
        ("<boolean>$s.endpoints = 3</boolean>", "false"),
    ] {
        let doc = load(&format!(r#"{GRAPH}<p name="p">{content}</p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{content}");
    }
}

#[test]
fn an_answer_grades_them_where_they_are() {
    for (attributes, condition) in [
        ("", "$s.endpoints = (1,2), (3,4)"),
        ("", "$l.points = (1,2), (3,4)"),
        ("", "($s.endpoints) = ((1,2), (3,4))"),
        ("unorderedCompare", "$s.endpoints = (3,4), (1,2)"),
    ] {
        let mut doc = load(&format!(
            r#"{GRAPH}<answer name="a"><award><when {attributes}>{condition}</when></award></answer><p name="p">$a.creditAchieved $a.numResponses</p>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(text(&doc, "p"), "1 1", "{condition}");
        move_point(&mut doc, "Q", 5.0, 6.0);
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(text(&doc, "p"), "0 1", "{condition}, moved");
        move_point(&mut doc, "Q", 3.0, 4.0);
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(text(&doc, "p"), "1 1", "{condition}, moved back");
    }
}
