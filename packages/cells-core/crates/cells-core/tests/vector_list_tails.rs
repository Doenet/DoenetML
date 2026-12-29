//! A vector of a list of vectors drawn in a graph (#4856, #4920): an entry
//! written as text is drawn from a tail of its own, the origin until a
//! drag moves it, which the list keeps through a reload; a drag of its
//! head writes the entry. An entry a vector gives is that vector, its tail
//! and its draggables. A vector extending an entry is it.

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};

/// A drag of the ends of `name`: its tail to `tail`, its head to `head`,
/// none dropped.
fn drag(doc: &mut Document, name: &str, tail: Option<[f64; 2]>, head: Option<[f64; 2]>) {
    let end = |doc: &Document, x: &str, y: &str, at: [f64; 2]| PointRequest {
        cells: [doc.cell(name, x).unwrap(), doc.cell(name, y).unwrap()],
        values: at,
    };
    let mut pts = Vec::new();
    if let Some(at) = tail {
        pts.push(end(doc, "tailX", "tailY", at));
    }
    if let Some(at) = head {
        pts.push(end(doc, "headX", "headY", at));
    }
    let t = doc.request_points(&pts);
    assert!(t.dropped.is_empty(), "{name}: dropped {:?}", t.dropped);
}

/// Each text of `names` in `doc` and in it reloaded from its saved state.
fn shown_through_reload(src: &str, doc: &Document, names: &[&str]) -> [Vec<String>; 2] {
    let mut again = load(src).unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    [doc, &again].map(|d| names.iter().map(|n| common::text(d, n)).collect())
}

#[test]
fn a_drag_of_an_entry_moves_its_head_its_tail_or_it_whole() {
    let src = r#"<graph><list name="vl" type="vector">(1,2) (3,4)</list></graph>
    <p name="t">$vl[1].tail $vl[1].head | $vl[2].tail $vl[2].head</p><p name="p">$vl</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "t"), "(0, 0) (1, 2) | (0, 0) (3, 4)");
    // Its head: the entry.
    drag(&mut doc, "vl[1]", None, Some([2.0, 2.0]));
    // Its tail alone, one coordinate of it: the entry kept.
    drag(&mut doc, "vl[2]", Some([0.0, -1.0]), None);
    assert_eq!(common::text(&doc, "t"), "(0, 0) (2, 2) | (0, -1) (3, 3)");
    assert_eq!(common::text(&doc, "p"), "(2, 2), (3, 4)");
    // It whole: the tail moved, the entry kept.
    drag(&mut doc, "vl[1]", Some([1.0, 1.0]), Some([3.0, 3.0]));
    let want = ["(1, 1) (3, 3) | (0, -1) (3, 3)", "(2, 2), (3, 4)"];
    for shown in shown_through_reload(src, &doc, &["t", "p"]) {
        assert_eq!(shown, want);
    }
}

#[test]
fn a_vector_extending_an_entry_moves_it_and_what_it_comes_from() {
    let src = r#"<vector name="v" tail="(2,1)" head="(3,3)"/>
    <graph><list name="vl" type="vector">(1,2) <vector tail="(1,1)" head="(3,3)"/> $v</list></graph>
    <graph><vector name="w1" extend="$vl[1]"/><vector name="w2" extend="$vl[2]"/><vector name="w3" extend="$vl[3]"/></graph>
    <p name="t">$vl[1].tail, $vl[2].tail, $vl[3].tail</p><p name="h">$vl[1].head, $vl[2].head, $vl[3].head</p>
    <p name="q">$v.tail $v.head | $w1.tail $w1.head</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "t"), "(0, 0), (1, 1), (2, 1)");
    assert_eq!(common::text(&doc, "h"), "(1, 2), (3, 3), (3, 3)");
    drag(&mut doc, "w1", Some([0.0, -1.0]), Some([1.0, 1.0]));
    drag(&mut doc, "w2", Some([0.0, 0.0]), Some([3.0, 3.0]));
    drag(&mut doc, "w3", None, Some([5.0, 5.0]));
    let want = [
        "(0, -1), (0, 0), (2, 1)",
        "(1, 1), (3, 3), (5, 5)",
        "(2, 1) (5, 5) | (0, -1) (1, 1)",
    ];
    for shown in shown_through_reload(src, &doc, &["t", "h", "q"]) {
        assert_eq!(shown, want);
    }
}

#[test]
fn an_entry_written_as_text_is_held_as_the_list_is() {
    let src = r#"<graph><list name="d" type="vector" fixLocation>(1,2) (3,4)</list></graph><p name="p">$d</p>"#;
    let mut doc = load(src).unwrap();
    let at = |doc: &Document, p: &str| doc.cell("d[1]", p).unwrap();
    let t = doc.request_points(&[PointRequest {
        cells: [at(&doc, "headX"), at(&doc, "headY")],
        values: [7.0, 8.0],
    }]);
    assert!(!t.dropped.is_empty());
    assert_eq!(common::text(&doc, "p"), "(1, 2), (3, 4)");
}

/// A copy of an entry of a list of points or vectors holds its value as
/// made and moves on its own (COPIES-1.5, #5310): of an element written in
/// the list, that element's copy; of an entry written as text, its value,
/// a vector's tail too.
#[test]
fn a_copy_of_an_entry_moves_on_its_own() {
    let src = r#"<graph><list name="pl" type="point"><point name="P1">(1,2)</point> (3,4)</list></graph>
    <list name="vl" type="vector"><vector tail="(1,1)" headDraggable="false">(2,3)</vector> (3,4)</list>
    <graph><point name="A" copy="$pl[1]"/><point name="C" copy="$pl[2]"/><vector name="U" copy="$vl[1]"/><vector name="W" copy="$vl[2]"/></graph>
    <p name="p">$pl | $vl</p><p name="q">$A $C | $U.tail $U.head | $W.tail $W.head</p>
    <p name="d">$U.headDraggable $U.tailDraggable $W.headDraggable $W.tailDraggable</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "d"), "false true true true");
    for (name, at) in [("A", [-1.0, -2.0]), ("C", [7.0, 7.0])] {
        let t = doc.request_points(&[PointRequest {
            cells: [doc.cell(name, "x").unwrap(), doc.cell(name, "y").unwrap()],
            values: at,
        }]);
        assert!(t.dropped.is_empty(), "{name}: dropped {:?}", t.dropped);
    }
    drag(&mut doc, "W", Some([1.0, 0.0]), Some([4.0, 4.0]));
    let want = [
        "(1, 2), (3, 4) | (2, 3), (3, 4)",
        "(-1, -2) (7, 7) | (1, 1) (3, 4) | (1, 0) (4, 4)",
    ];
    for shown in shown_through_reload(src, &doc, &["p", "q"]) {
        assert_eq!(shown, want);
    }
}
