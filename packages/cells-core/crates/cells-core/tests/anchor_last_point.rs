//! An anchor made from a math a reader enters stays at the last point while
//! the math is none (graph.anchor, #3488).

mod common;

use cells_core::testing::prop_value as value;
use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};
use common::type_into;

const SOURCE: &str =
    r#"<graph><math name="m" anchor="$ai">x^2</math></graph><mathInput name="ai" prefill="x"/>"#;

fn at(doc: &Document, name: &str) -> (f64, f64) {
    (
        value(doc, &format!("{name}.anchorX")),
        value(doc, &format!("{name}.anchorY")),
    )
}

#[test]
fn an_anchor_stays_at_the_last_point_entered() {
    let mut doc = load(SOURCE).unwrap();
    assert_eq!(at(&doc, "m"), (0.0, 0.0));
    type_into(&mut doc, "ai", "(1,2)");
    assert_eq!(at(&doc, "m"), (1.0, 2.0));
    for none in ["q", "(4,5,6)", ""] {
        type_into(&mut doc, "ai", none);
        assert_eq!(at(&doc, "m"), (1.0, 2.0), "{none}");
    }
    type_into(&mut doc, "ai", "(3,4)");
    assert_eq!(at(&doc, "m"), (3.0, 4.0));
}

#[test]
fn the_last_point_is_saved() {
    let mut doc = load(&SOURCE.replace(r#"prefill="x""#, r#"prefill="(5,6)""#)).unwrap();
    type_into(&mut doc, "ai", "q");
    assert_eq!(at(&doc, "m"), (5.0, 6.0));
    let state = doc.save_state();
    let mut again = load(&SOURCE.replace(r#"prefill="x""#, r#"prefill="(5,6)""#)).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(at(&again, "m"), (5.0, 6.0));
}

/// A point with a coordinate that is no number is a point: what is
/// anchored there isn't drawn until it is one.
#[test]
fn a_coordinate_that_is_no_number_is_not_the_last_one() {
    let mut doc = load(SOURCE).unwrap();
    type_into(&mut doc, "ai", "(1,b)");
    let (x, y) = at(&doc, "m");
    assert!(x == 1.0 && y.is_nan(), "{x} {y}");
}

#[test]
fn a_drag_moves_the_point_the_input_holds() {
    let mut doc = load(SOURCE).unwrap();
    let drag = |doc: &mut Document, x, y| {
        let cell = |p: &str| doc.prop_cells(doc.resolve_path("m").unwrap(), p).unwrap()[0];
        let cells = [cell("anchorX"), cell("anchorY")];
        doc.request_points(&[PointRequest {
            cells,
            values: [x, y],
        }])
    };
    // One that holds none has nowhere to write it (INTERACTION-2.2).
    drag(&mut doc, 7.0, 8.0);
    assert_eq!(at(&doc, "m"), (0.0, 0.0));
    type_into(&mut doc, "ai", "(1,2)");
    drag(&mut doc, 3.0, 4.0);
    assert_eq!(at(&doc, "m"), (3.0, 4.0));
    type_into(&mut doc, "ai", "q");
    assert_eq!(at(&doc, "m"), (3.0, 4.0));
}
