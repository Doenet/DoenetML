//! One drag writing one value along two paths keeps the first write,
//! for a point its first coordinate's (INTERACTION-2.4), whatever order
//! the inversion resolves them in; and a copy takes the hold flags its
//! source writes, not those of where the source sits (INHERITANCE-1.7).

use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};

fn drag(doc: &mut Document, name: &str, x: f64, y: f64) -> usize {
    let cells = [doc.cell(name, "x").unwrap(), doc.cell(name, "y").unwrap()];
    doc.request_points(&[PointRequest {
        cells,
        values: [x, y],
    }])
    .dropped
    .len()
}

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_drag_writing_one_value_twice_keeps_the_first_coordinates() {
    let mut doc = load(
        r#"<number name="a">1</number><graph><point name="P">($a,$a)</point></graph><p name="p">$a</p>"#,
    )
    .unwrap();
    drag(&mut doc, "P", 3.0, 5.0);
    assert_eq!(shown(&doc, "p"), "3");
}

#[test]
fn a_coordinate_written_from_the_other_keeps_the_first_coordinates_write() {
    let mut doc = load(
        r#"<graph><point name="P1">(3, 2$P1.x+1)</point><point name="P2">(2$P2.y+1, 3)</point></graph>
           <p name="p1">$P1</p><p name="p2">$P2</p>"#,
    )
    .unwrap();
    drag(&mut doc, "P1", -3.0, 5.0);
    assert_eq!(shown(&doc, "p1"), "(-3, -5)");
    // Here x's write reaches y through x's inverse, after y's own: x's
    // still wins, being the first coordinate's.
    drag(&mut doc, "P2", 9.0, -7.0);
    assert_eq!(shown(&doc, "p2"), "(9, 4)");
}

#[test]
fn a_copy_takes_the_fixed_its_source_writes_not_its_graphs() {
    let mut doc = load(
        r#"<graph fixed><point name="P">(1,2)</point></graph>
           <graph><point name="Q" copy="$P"/><point name="R" extend="$P"/></graph>
           <graph><point name="F" fixed>(0,0)</point><point name="G" copy="$F"/><point name="H" copy="$F" fixed="false"/></graph>
           <p name="p">$Q.fixed $R.fixed $G.fixed $H.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "false true true false");
    assert_eq!(drag(&mut doc, "Q", 3.0, 4.0), 0);
    assert_eq!(doc.value("Q", "x"), Some(3.0));
}
