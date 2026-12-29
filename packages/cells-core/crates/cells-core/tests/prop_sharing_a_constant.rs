//! A copy of a parabola's coefficient (`$q.a`) is a number, though the
//! coefficient's cell is the constant its vertex has too (both NaN on a
//! parabola it can't make): the view tells the copy by the prop it reads,
//! not by the cell, so a pruned load shows what the unpruned does.

use cells_core::testing::test_utils::{load, load_unpruned};

#[test]
fn a_coefficient_sharing_the_vertexs_constant_is_a_number() {
    let src = r#"<graph><parabola name="q" through="(0,0) (1,1) (2,4) (3,0)"/><parabola name="r" vertex="(0,0)" through="(1,2) (5,5)"/></graph><p name="p">$q.a $q.b $q.c; $r.a $r.b $r.c</p>"#;
    let full = load_unpruned(src).unwrap();
    let pruned = load(src).unwrap();
    assert_eq!(cells_core::testing::views_agree(&full, &pruned), Ok(()));
}

/// A coordinate of a line's point read by index (`$l.points[2][2]`) reads
/// the line's own `y2`, a coordinate of its point: a math, as it shows in
/// the current core.
#[test]
fn a_coordinate_of_a_lines_point_is_a_math() {
    use std::collections::HashMap;

    use cells_core::view::{DisplayFlags, View};
    let doc = load(r#"<line name="l" through="(-4, -2) (5,2)"/><p name="q">$l.points[2][2]</p>"#)
        .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.tree(&doc)).unwrap();
    let q = view.id_of(doc.resolve_path("q").unwrap()).unwrap();
    let child = &root["elements"][q.to_string()]["children"][0];
    let shown = &root["elements"][child.to_string()];
    assert_eq!(shown["type"], "math", "{shown}");
    assert_eq!(shown["properties"]["latex"], "2");
}
