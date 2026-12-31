//! Writes to one math that differ by rounding alone agree, whether the
//! math is written as a fraction or a tuple in LaTeX (#4844), and a
//! coordinate with a term times 0 is the number the rest gives (#4846).
//! A rectangle by its center, or a circle through points, takes the first of
//! writes that disagree (#4845). A whole list of points takes arithmetic on
//! tuples as the coordinates it gives, and a point of one coordinate no
//! tuple (#4857).

use cells_core::PointRequest;
use cells_core::testing::test_utils::load;
mod common;
use common::text;

fn drag(doc: &mut cells_core::Document, name: &str, at: [(f64, f64); 3]) {
    let pts: Vec<PointRequest> = [("x1", "y1"), ("x2", "y2"), ("x3", "y3")]
        .iter()
        .zip(at)
        .map(|(&(px, py), (x, y))| PointRequest {
            cells: [doc.cell(name, px).unwrap(), doc.cell(name, py).unwrap()],
            values: [x, y],
        })
        .collect();
    let t = doc.request_points(&pts);
    assert!(t.dropped.is_empty(), "{name}: dropped {:?}", t.dropped);
}

#[test]
fn writes_to_a_fraction_that_differ_by_rounding_agree() {
    for x in [
        r#"<math name="x">1/5</math>"#,
        r#"<math name="x" format="latex">\frac{1}{5}</math>"#,
    ] {
        let mut doc = load(&format!(
            r#"<p name="p">{x}</p><graph><point name="A">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point><polyline name="pl" vertices="($x,1) ($x+0.1,3) $A"/></graph><p name="q">$pl.vertices</p>"#
        ))
        .unwrap();
        drag(
            &mut doc,
            "pl",
            [(-0.00999999999999998, 1.0), (0.09, 3.0), (4.79, 5.0)],
        );
        assert_eq!(text(&doc, "q"), "(0, 1), (0.1, 3), (4.8, 5)", "{x}");
    }
}

#[test]
fn writes_to_a_latex_tuple_that_differ_by_rounding_agree() {
    for rigid in ["", "rigid"] {
        let mut doc = load(&format!(
            r#"<p name="p"><math name="P" format="latex">\left(0,1\right)</math></p><graph><point name="A">(5,5)<attractTo threshold="0.4"><point>(5.4,5.3)</point></attractTo></point><polyline name="pl" {rigid} vertices="$P ($P.x+0.1,3) $A"/></graph><p name="q">$pl.vertices</p>"#
        ))
        .unwrap();
        drag(
            &mut doc,
            "pl",
            [(0.33, 1.0), (0.43000000000000005, 3.0), (5.33, 5.0)],
        );
        assert_eq!(
            text(&doc, "q"),
            "(0.4, 1.3), (0.5, 3.3), (5.4, 5.3)",
            "{rigid}"
        );
    }
}

#[test]
fn a_term_times_zero_leaves_the_number_the_rest_gives() {
    let doc = load(
        r#"<math name="k">1/3 + 0y</math><graph><polyline name="c" rigid vertices="($k,1) (2$k,3) (5,5)"/></graph><p name="q">$c.vertex1.x</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), "0.333");
}

/// A rectangle by a corner and its center, or by its center alone, whose
/// coordinates read one value takes the first coordinate's write, as a
/// point does (INTERACTION-2.4, #4845).
#[test]
fn a_rectangle_by_its_center_whose_coordinates_read_one_value_takes_the_first_write() {
    let mut doc = load(
        r#"<p name="p"><number name="x7">1</number> <math name="x8">1</math></p><graph><rectangle name="c7" vertices="($x7,$x7+1)" center="(8,9)"/><rectangle name="c8" center="($x8,$x8+1)"/></graph><p name="q">$c8.vertices</p>"#,
    )
    .unwrap();
    let t = doc.request(&[
        common::req(&doc, "c7", "x1", 3.0),
        common::req(&doc, "c7", "y1", 10.0),
    ]);
    assert!(t.dropped.is_empty(), "c7: dropped {:?}", t.dropped);
    assert_eq!(text(&doc, "p"), "3 1");
    let at = [(2.5, 9.5), (3.5, 9.5), (3.5, 10.5), (2.5, 10.5)];
    let pts: Vec<PointRequest> = [("x1", "y1"), ("x2", "y2"), ("x3", "y3"), ("x4", "y4")]
        .iter()
        .zip(at)
        .map(|(&(px, py), (x, y))| PointRequest {
            cells: [doc.cell("c8", px).unwrap(), doc.cell("c8", py).unwrap()],
            values: [x, y],
        })
        .collect();
    let t = doc.request_points(&pts);
    assert!(t.dropped.is_empty(), "c8: dropped {:?}", t.dropped);
    assert_eq!(text(&doc, "p"), "3 3");
    assert_eq!(
        text(&doc, "q"),
        "(2.5, 3.5), (3.5, 3.5), (3.5, 4.5), (2.5, 4.5)"
    );
}

/// A circle through two points, one of whose coordinates read one value,
/// dragged by its center takes that point's first coordinate's write
/// (INTERACTION-2.4, #4845).
#[test]
fn a_circle_through_a_point_whose_coordinates_read_one_value_takes_the_first_write() {
    let mut doc = load(
        r#"<p name="p"><number name="x3">1</number></p><graph><circle name="c3" through="($x3,$x3+1) (8,9)"/></graph>"#,
    )
    .unwrap();
    let t = doc.request(&[
        common::req(&doc, "c3", "cx", 3.0),
        common::req(&doc, "c3", "cy", 10.0),
    ]);
    assert!(t.dropped.is_empty(), "dropped {:?}", t.dropped);
    assert_eq!(text(&doc, "p"), "-0.5");
}

/// Arithmetic on tuples in a newValue written to a whole list of points is
/// written as the coordinates it gives, an entry of another count as
/// written (INTERACTION-1.6, #4857).
#[test]
fn arithmetic_on_tuples_written_to_a_whole_list_of_points_is_its_coordinates() {
    let mut doc = load(
        r#"<graph><list name="pl" type="point">(1,2) (3,4)</list></graph><p name="q">$pl</p>
        <updateValue name="u" target="$pl" newValue="(1,1)+(2,2) (1,2,3)"/>"#,
    )
    .unwrap();
    let c = doc.resolve_path("u").unwrap();
    doc.act(c, "updateValue", &[]);
    assert_eq!(text(&doc, "q"), "(3, 3), (1, 2, 3)");
}

/// A math input bound to a point of one coordinate shows it and takes a
/// number, and refuses a tuple, or arithmetic that gives one, which is no
/// one coordinate (INTERACTION-1.6, #4857).
#[test]
fn an_input_bound_to_a_point_of_one_coordinate_takes_a_number_not_a_tuple() {
    let mut doc = load(
        r#"<p name="p"><point name="One">3</point></p><mathInput name="i">$One</mathInput><p name="v">$i</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "v"), "3");
    common::type_into(&mut doc, "i", "(1,2)+(3,4)");
    assert_eq!(text(&doc, "p"), "3");
    common::type_into(&mut doc, "i", "4");
    assert_eq!(text(&doc, "p"), "4");
    common::type_into(&mut doc, "i", "(5,6)");
    assert_eq!(text(&doc, "p"), "4");
}
