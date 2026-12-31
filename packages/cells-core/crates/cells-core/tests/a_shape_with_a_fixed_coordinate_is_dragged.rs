//! A shape with a coordinate held by a fixed number is dragged where the
//! drag leaves that coordinate as it is (INTERACTION-1.3, 1.4, #4886).

mod common;
use common::v;

use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};

const NUMBERS: &str = r#"<number name="f" fixed>1</number><number name="g">5</number>"#;

/// The points of `s` asked together; the held coordinates' requests drop.
fn drag(doc: &mut Document, props: &[(&str, &str)], at: &[(f64, f64)]) {
    let pts: Vec<PointRequest> = (props.iter().zip(at))
        .map(|(&(px, py), &(x, y))| PointRequest {
            cells: [doc.cell("s", px).unwrap(), doc.cell("s", py).unwrap()],
            values: [x, y],
        })
        .collect();
    doc.request_points(&pts);
}

#[test]
fn a_whole_shape_moves_along_the_fixed_coordinate() {
    for (shape, props, at) in [
        (
            r#"<lineSegment name="s" endpoints="($f,$g) (3,$g)"/>"#,
            &[("x1", "y1"), ("x2", "y2")][..],
            &[(1.0, 7.0), (3.0, 7.0)][..],
        ),
        (
            r#"<line name="s" through="($f,$g) (3,$g)"/>"#,
            &[("x1", "y1"), ("x2", "y2")],
            &[(1.0, 7.0), (3.0, 7.0)],
        ),
        (
            r#"<circle name="s" center="($f,$g)" radius="1"/>"#,
            &[("cx", "cy")],
            &[(1.0, 7.0)],
        ),
        (
            r#"<point name="P">(1,$g)<constrainToGrid/></point><lineSegment name="s" endpoints="($P.x,$P.y) ($P.x,$f)"/>"#,
            &[("x1", "y1"), ("x2", "y2")],
            &[(1.0, 7.0), (1.0, 1.0)],
        ),
    ] {
        let mut doc = load(&format!("{NUMBERS}<graph>{shape}</graph>")).unwrap();
        drag(&mut doc, props, at);
        assert_eq!(v(&doc, "g", "value"), 7.0, "{shape}");
        assert_eq!(v(&doc, "f", "value"), 1.0, "{shape}");
    }
}
