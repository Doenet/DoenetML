//! Geometry found wrong by the parity triage, whose documents the spec
//! runner's round trip refuses: a rectangle whose size reads its other
//! size, and a regular polygon's whole drag against a constrained
//! defining point. The rectangle's whole drag against a constrained corner
//! and the slope line dragged onto its point are their specs' cases now
//! (`src/components/geometry/rectangle.spec.rs`, `line.spec.rs`).

mod common;
use cells_core::testing::test_utils::load_unpruned as load;
use cells_core::{Document, PointRequest};
use common::*;

const V: [(&str, &str); 4] = [("x1", "y1"), ("x2", "y2"), ("x3", "y3"), ("x4", "y4")];

/// The shape's first `n` vertices.
fn vertices(doc: &Document, name: &str, n: usize) -> Vec<(f64, f64)> {
    V[..n]
        .iter()
        .map(|&(x, y)| (v(doc, name, x), v(doc, name, y)))
        .collect()
}

/// `height="$R.width"`: each axis is its own pair, so the height reads
/// the width without a loop, and the rectangle stays square. (A corner
/// drag of it writes the height back through the width, about the
/// center the rectangle had before the drag: not yet the current
/// core's.)
///
/// Not a spec case: it fails the spec runner's round trip, a corner drag
/// of either rectangle landing elsewhere than asked (the note above). The
/// drag is one point, whose x and y write the width and the height as
/// two scalars, so the later write wins (ADR 0006); dropping a whole
/// drag whose writes disagree (ADR 0006, 2026-12-09) does not reach it.
#[test]
fn a_size_may_read_the_other_size() {
    for src in [
        r#"<graph><rectangle name="R" width="4" height="$R.width"/></graph>"#,
        r#"<graph><rectangle name="R" height="4" width="$R.height"/></graph>"#,
    ] {
        let mut doc = load(src).unwrap();
        assert_eq!(
            vertices(&doc, "R", 4),
            [(0., 0.), (4., 0.), (4., 4.), (0., 4.)]
        );
        move_points(&mut doc, "R", &V, &[(5., 3.), (9., 3.), (9., 7.), (5., 7.)]);
        assert_eq!(
            vertices(&doc, "R", 4),
            [(5., 3.), (9., 3.), (9., 7.), (5., 7.)]
        );
        assert_eq!((v(&doc, "R", "width"), v(&doc, "R", "height")), (4., 4.));
    }
}

/// A whole drag of a regular polygon given by two adjacent vertices, one
/// constrained to a grid, whose vertices are its iterations' points (ADR
/// 0091): a whole drag asks for the center (the vertices' mean) and the
/// first vertex, as the bridge's movePolygon does, and the other defining
/// vertex moves by the same shift.
///
/// Not a spec case: it fails the spec runner's round trip, a drag of the
/// polygon's vertex points landing elsewhere than asked. It is the grid:
/// without `constrainToGrid` on `P` every request lands. The requests that
/// miss are drags of one vertex point, which the rule dropping a whole
/// drag whose writes disagree (ADR 0006, 2026-12-09) does not reach.
#[test]
fn a_whole_drag_keeps_two_vertices_together_against_a_constraint() {
    let mut doc = load(
        r#"<graph>
             <point name="P">(1,3)<constrainToGrid dx="3" dy="2"/></point>
             <point name="Q">(6,5)</point>
             <regularPolygon numSides="3" vertices="$P $Q" name="p"/>
           </graph>"#,
    )
    .unwrap();
    let vertex = |doc: &Document, k: usize| -> (f64, f64) {
        let c = doc.resolve_path(&format!("p[{k}]")).unwrap();
        let cells = doc.prop_cells(c, "coords").unwrap();
        (doc.cells[cells[0].index()], doc.cells[cells[1].index()])
    };
    let to: Vec<(f64, f64)> = (1..=3)
        .map(|k| vertex(&doc, k))
        .map(|(x, y)| (x - 7., y - 4.6))
        .collect();
    let mean = (
        to.iter().map(|p| p.0).sum::<f64>() / 3.,
        to.iter().map(|p| p.1).sum::<f64>() / 3.,
    );
    let first = doc.resolve_path("p[1]").unwrap();
    let first = doc.prop_cells(first, "coords").unwrap();
    let t = doc.request_points(&[
        PointRequest {
            cells: [doc.cell("p", "cx").unwrap(), doc.cell("p", "cy").unwrap()],
            values: [mean.0, mean.1],
        },
        PointRequest {
            cells: [first[0], first[1]],
            values: [to[0].0, to[0].1],
        },
    ]);
    assert!(t.dropped.is_empty(), "dropped {:?}", t.dropped);
    let got = [vertex(&doc, 1), vertex(&doc, 2)];
    assert_close!(got[0].0, -6.);
    assert_close!(got[0].1, 0.);
    assert_close!(got[1].0, 0.);
    assert_close!(got[1].1, 1.);
}

/// A drag of a vector's tail holds its head where both coordinates of its
/// displacement are entries of one input, given as its `displacement` or
/// its content: both entries land (#2989, INTERACTION-1.4).
#[test]
fn a_tail_dragged_holds_the_head_of_a_vector_an_input_gives() {
    for vector in [
        r#"<vector name="v" displacement="$mi"/>"#,
        r#"<vector name="v">$mi</vector>"#,
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="mi" prefill="(1,2)"/><graph>{vector}</graph>
            <p name="p">$mi; $v.head; $v.tail</p>"#
        ))
        .unwrap();
        let v = doc.resolve_path("v").unwrap();
        let point = |x: &str, y: &str, values: [f64; 2]| PointRequest {
            cells: [x, y].map(|n| doc.prop_cells(v, n).unwrap()[0]),
            values,
        };
        let asked = [
            point("tailX", "tailY", [3.0, -4.0]),
            point("headX", "headY", [1.0, 2.0]),
        ];
        doc.request_points(&asked);
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            "(-2, 6); (1, 2); (3, -4)",
            "{vector}"
        );
    }
}

/// A vector whose tail and displacement are one input, dragged whole,
/// takes the tail asked for: its head reads the input too, and is held
/// back by no constraint (INTERACTION-1.4, INTERACTION-2.4).
#[test]
fn a_vector_of_one_input_dragged_whole_takes_its_tail() {
    for vector in [
        r#"<vector name="v" tail="$mi" displacement="$mi"/>"#,
        r#"<vector name="v" tail="$mi">$mi</vector>"#,
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="mi" prefill="(1,2)"/><graph>{vector}</graph>
            <p name="p">$mi; $v.head; $v.tail</p>"#
        ))
        .unwrap();
        let v = doc.resolve_path("v").unwrap();
        let point = |x: &str, y: &str, values: [f64; 2]| PointRequest {
            cells: [x, y].map(|n| doc.prop_cells(v, n).unwrap()[0]),
            values,
        };
        let asked = [
            point("tailX", "tailY", [4.0, 1.0]),
            point("headX", "headY", [5.0, 3.0]),
        ];
        doc.request_points(&asked);
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            "(4, 1); (8, 2); (4, 1)",
            "{vector}"
        );
    }
}
