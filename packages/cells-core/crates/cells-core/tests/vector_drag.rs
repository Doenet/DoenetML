//! A drag of one end of a vector holds the other where it is
//! (`vector.drag`), whatever its number of coordinates (#4851): in the
//! plane the reader's point group holds it; in one or three dimensions its
//! type's drag rule writes the other end with it, unless the end may not
//! be dragged alone.

mod common;

use cells_core::Request;
use cells_core::components::Asked;
use cells_core::testing::test_utils::load;
use common::*;

fn drag(doc: &mut cells_core::Document, name: &str, prop: &str, value: Vec<f64>) {
    let c = doc.resolve_path(name).unwrap();
    let asked = vec![Asked {
        prop: prop.to_string(),
        index: None,
        value,
    }];
    let written = doc.drag_rule(c, &asked).unwrap_or(asked);
    let mut reqs = Vec::new();
    for a in written {
        let cells = doc.prop_cells(c, &a.prop).unwrap();
        for (k, v) in cells.into_iter().zip(a.value) {
            reqs.push(Request { cell: k, value: v });
        }
    }
    doc.request(&reqs);
}

#[test]
fn a_drag_of_one_end_holds_the_other_in_one_and_three_dimensions() {
    for (src, tail, head) in [
        (r#"<vector name="v">7</vector>"#, vec![1.0], vec![4.0]),
        (
            r#"<vector name="v" displacement="3"/>"#,
            vec![1.0],
            vec![4.0],
        ),
        (
            r#"<vector name="v">(7,0,1)</vector>"#,
            vec![1.0, 2.0, 0.0],
            vec![4.0, 6.0, 1.0],
        ),
    ] {
        let mut doc = load(&format!(
            r#"<graph>{src}</graph><p name="p">$v.tail|$v.head</p>"#
        ))
        .unwrap();
        let before = text(&doc, "p");
        let head_before = before.split('|').nth(1).unwrap().to_string();
        drag(&mut doc, "v", "tail", tail.clone());
        let after = text(&doc, "p");
        assert_eq!(
            after.split('|').nth(1).unwrap(),
            head_before,
            "{src}: {before} -> {after}"
        );
        let tail_after = after.split('|').next().unwrap().to_string();
        drag(&mut doc, "v", "head", head.clone());
        let last = text(&doc, "p");
        assert_eq!(
            last.split('|').next().unwrap(),
            tail_after,
            "{src}: {after} -> {last}"
        );
    }
}

#[test]
fn an_end_that_may_not_be_dragged_alone_is_not_carried_by_the_rule() {
    let doc = load(
        r#"<graph><vector name="v" tailDraggable="false">7</vector></graph><p name="p">$v.tail|$v.head</p>"#,
    )
    .unwrap();
    let c = doc.resolve_path("v").unwrap();
    let asked = vec![Asked {
        prop: "tail".to_string(),
        index: None,
        value: vec![1.0],
    }];
    assert_eq!(doc.drag_rule(c, &asked), None);
}
