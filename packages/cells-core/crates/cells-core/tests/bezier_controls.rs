//! A `<curve through>`'s Bézier controls (ADR 0091): its points' control
//! directions are state, and a drag of a control vector or point writes
//! what gives it, as its direction says (`curve.bezier.test.ts`).

mod common;
use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest, Request};
use common::*;

/// The cell of entry `k` (from 1) of named sequence `seq` of `name`.
fn at(doc: &Document, name: &str, seq: &str, k: usize) -> cells_core::CellIdx {
    let c = doc.resolve_path(name).unwrap();
    doc.prop_cells(c, seq).unwrap()[k - 1]
}

fn get(doc: &Document, name: &str, seq: &str, k: usize) -> f64 {
    doc.cells[at(doc, name, seq, k).index()]
}

/// The cells of point `k` (from 1) of named sequence of points `seq` of
/// `name`, x then y: two cells an entry (ADR 0091).
fn point_at(doc: &Document, name: &str, seq: &str, k: usize) -> [cells_core::CellIdx; 2] {
    let c = doc.resolve_path(name).unwrap();
    let cells = doc.prop_cells(c, seq).unwrap();
    [cells[2 * (k - 1)], cells[2 * (k - 1) + 1]]
}

/// The sequence of points holding a control vector, toward the previous
/// point (`side` 0) or the next (1).
const SIDES: [&str; 2] = ["previousControls", "nextControls"];

/// Drag a control vector, toward the previous point (`side` 0) or the
/// next (1), of point `k` of `name`; whether anything changed.
fn drag(doc: &mut Document, name: &str, k: usize, side: usize, to: (f64, f64)) -> bool {
    let t = doc.request_points(&[PointRequest {
        cells: point_at(doc, name, SIDES[side], k),
        values: [to.0, to.1],
    }]);
    !t.changed.is_empty()
}

fn set_direction(doc: &mut Document, name: &str, k: usize, code: f64) -> bool {
    let cell = at(doc, name, "vectorControlDirections", k);
    let t = doc.request(&[Request { cell, value: code }]);
    t.dropped.is_empty()
}

fn vector(doc: &Document, name: &str, k: usize, side: usize) -> (f64, f64) {
    let [x, y] = point_at(doc, name, SIDES[side], k);
    (doc.cells[x.index()], doc.cells[y.index()])
}

const NONE: f64 = 0.0;
const BOTH: f64 = 1.0;
const PREVIOUS: f64 = 2.0;
const NEXT: f64 = 3.0;
const SYMMETRIC: f64 = 4.0;

#[test]
fn a_symmetric_control_moves_both_sides_and_none_moves_neither() {
    let mut doc = load(
        r#"<graph name="g"><curve name="c" through="(1, 2) (3, 4) (-5, 6)">
             <bezierControls>(3,1) (-1,5)</bezierControls>
           </curve></graph>
           <graph name="g2"><curve extend="$g.c" name="c"/></graph>
           <graph extend="$g2" name="g3"/>"#,
    )
    .unwrap();
    assert_eq!(get(&doc, "g.c", "vectorControlDirections", 1), SYMMETRIC);
    assert_eq!(get(&doc, "g.c", "vectorControlDirections", 3), NONE);
    // The next side asked: the previous side its opposite, on every copy.
    assert!(drag(&mut doc, "g2.c", 2, 1, (2., 2.)));
    for name in ["g.c", "g2.c", "g3.c"] {
        assert_eq!(vector(&doc, name, 2, 0), (-2., -2.));
        assert_eq!(vector(&doc, name, 2, 1), (2., 2.));
    }
    // A control point's drag writes its vector.
    let t = doc.request_points(&[PointRequest {
        cells: point_at(&doc, "g.c", "previousControlPoints", 1),
        values: [0., 0.],
    }]);
    assert!(t.dropped.is_empty());
    assert_eq!(vector(&doc, "g3.c", 1, 0), (-1., -2.));
    assert_eq!(vector(&doc, "g3.c", 1, 1), (1., 2.));
    // A direction of none is the spline's: a drag moves nothing.
    let before = vector(&doc, "g.c", 3, 0);
    assert!(!drag(&mut doc, "g.c", 3, 0, (99., -98.)));
    assert_eq!(vector(&doc, "g.c", 3, 0), before);
}

#[test]
fn a_direction_is_state_and_each_side_then_its_own() {
    let mut doc = load(
        r#"<graph name="g"><curve name="c" through="(1, 2) (3, 4) (-5, 6) (2, 1)">
             <bezierControls>
               <controlVectors direction="both">(1,0) (0,1)</controlVectors>
               <controlVectors direction="previous">(2,2)</controlVectors>
               <controlVectors pointNumber="4" direction="next">(3,3)</controlVectors>
             </bezierControls>
           </curve></graph>
           <graph name="g2"><curve extend="$g.c" name="c"/></graph>"#,
    )
    .unwrap();
    assert_eq!(vector(&doc, "g.c", 1, 0), (1., 0.));
    assert_eq!(vector(&doc, "g.c", 1, 1), (0., 1.));
    assert_eq!(vector(&doc, "g.c", 4, 1), (3., 3.));
    // Both: each side apart.
    assert!(drag(&mut doc, "g.c", 1, 1, (5., 5.)));
    assert_eq!(vector(&doc, "g.c", 1, 0), (1., 0.));
    // Previous: its next side the spline's, which no drag moves.
    assert!(!drag(&mut doc, "g.c", 2, 1, (7., 7.)));
    assert!(drag(&mut doc, "g.c", 2, 0, (-1., 3.)));
    assert_eq!(vector(&doc, "g.c", 2, 0), (-1., 3.));
    // The third, none (no controlVectors), made next through the copy:
    // its next side its own state, 1 by each coordinate.
    assert!(set_direction(&mut doc, "g2.c", 3, NEXT));
    assert_eq!(get(&doc, "g.c", "vectorControlDirections", 3), NEXT);
    assert_eq!(vector(&doc, "g.c", 3, 1), (1., 1.));
    assert!(drag(&mut doc, "g.c", 3, 1, (-4., 2.)));
    assert_eq!(vector(&doc, "g2.c", 3, 1), (-4., 2.));
    let [x, _] = point_at(&doc, "g.c", "nextControlPoints", 3);
    assert_close!(doc.cells[x.index()], -9.);
    // The second made symmetric: its written vector, the next side its
    // opposite; and made both, its next side its own state.
    assert!(set_direction(&mut doc, "g.c", 2, SYMMETRIC));
    assert_eq!(vector(&doc, "g.c", 2, 0), (-1., 3.));
    assert_eq!(vector(&doc, "g.c", 2, 1), (1., -3.));
    assert!(set_direction(&mut doc, "g.c", 2, BOTH));
    assert_eq!(vector(&doc, "g.c", 2, 1), (1., 1.));
    assert!(set_direction(&mut doc, "g.c", 4, PREVIOUS));
    assert_eq!(vector(&doc, "g.c", 4, 0), (3., 3.));
}

#[test]
fn with_no_controls_every_direction_is_none_and_fixed() {
    let mut doc = load(r#"<graph><curve name="c" through="(1, 2) (3, 4)"/></graph>"#).unwrap();
    assert_eq!(get(&doc, "c", "vectorControlDirections", 1), NONE);
    assert!(!set_direction(&mut doc, "c", 1, SYMMETRIC));
    assert!(!drag(&mut doc, "c", 1, 1, (1., 1.)));
    // An empty bezierControls: each direction a student's to change.
    let mut doc =
        load(r#"<graph><curve name="c" through="(1, 2) (3, 4)"><bezierControls/></curve></graph>"#)
            .unwrap();
    assert!(set_direction(&mut doc, "c", 2, SYMMETRIC));
    assert_eq!(vector(&doc, "c", 2, 0), (1., 1.));
    assert!(drag(&mut doc, "c", 2, 1, (2., 0.)));
    assert_eq!(vector(&doc, "c", 2, 0), (-2., 0.));
}

#[test]
fn a_control_vector_given_by_a_point_is_written_through_it() {
    let mut doc = load(
        r#"<graph><point name="P">(1,1)</point>
             <curve name="c" through="(1, 2) (3, 4)">
               <bezierControls><controlVectors>($P.x, $P.y)</controlVectors></bezierControls>
             </curve></graph>"#,
    )
    .unwrap();
    assert!(drag(&mut doc, "c", 1, 1, (2., -3.)));
    assert_eq!((v(&doc, "P", "x"), v(&doc, "P", "y")), (-2., 3.));
}

/// A drag of a control vector, and a change of a point's direction, are
/// saved, and a reload keeps them (SAVING-2.1): each control is state the
/// curve's controls give by their place.
#[test]
fn a_dragged_control_and_a_direction_are_kept_through_a_reload() {
    let src = r#"<graph name="g"><curve name="c" through="(1, 2) (3, 4) (-5, 6) (2, 1)">
             <bezierControls>
               <controlVectors direction="both">(1,0) (0,1)</controlVectors>
               (2,2)
             </bezierControls>
           </curve></graph>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(
        cells_core::testing::unsaved_essentials(&doc),
        Vec::<String>::new()
    );
    assert!(drag(&mut doc, "g.c", 1, 1, (5., 5.)));
    assert!(drag(&mut doc, "g.c", 2, 0, (-1., 3.)));
    assert!(set_direction(&mut doc, "g.c", 3, NEXT));
    assert!(drag(&mut doc, "g.c", 3, 1, (-4., 2.)));
    let mut reloaded = load(src).unwrap();
    reloaded.restore_state(&doc.save_state()).unwrap();
    for (k, side) in [(1, 0), (1, 1), (2, 0), (2, 1), (3, 1), (4, 0)] {
        assert_eq!(
            vector(&reloaded, "g.c", k, side),
            vector(&doc, "g.c", k, side),
            "{k} {side}"
        );
    }
    assert_eq!(get(&reloaded, "g.c", "vectorControlDirections", 3), NEXT);
}

/// A control's coordinate that reads another control's, of the same curve
/// or of its own point, reads that coordinate alone, so nothing reads
/// itself, and a drag writes the one that gives it (#5278, #5260).
#[test]
fn a_controls_coordinate_reads_another_of_the_same_curve() {
    let mut doc = load(
        r#"<graph><curve name="a" through="(1,2) (3,4) (-5,6) (3,5)"><bezierControls>
             <controlVectors direction="both">(3,4) (-$a.controlVectors[1][1][2],$a.controlVectors[1][1][1])</controlVectors>
             <controlVectors>($a.controlVectors[2][2][2],5)</controlVectors>
             <controlVectors>($a.controlVectors[4][1][2],4)</controlVectors>
             <controlVectors>($a.controlVectors[3][1][2],-2)</controlVectors>
           </bezierControls></curve></graph>"#,
    )
    .unwrap();
    assert_eq!(vector(&doc, "a", 1, 0), (3., 4.));
    assert_eq!(vector(&doc, "a", 1, 1), (-4., 3.));
    assert_eq!(vector(&doc, "a", 2, 0), (-5., 5.));
    assert_eq!(vector(&doc, "a", 2, 1), (5., -5.));
    assert_eq!(vector(&doc, "a", 3, 0), (-2., 4.));
    assert_eq!(vector(&doc, "a", 4, 0), (4., -2.));
    assert!(drag(&mut doc, "a", 1, 1, (5., 6.)));
    assert_eq!(vector(&doc, "a", 1, 0), (6., -5.));
    assert_eq!(vector(&doc, "a", 1, 1), (5., 6.));
    assert!(drag(&mut doc, "a", 3, 0, (7., 1.)));
    assert_eq!(vector(&doc, "a", 3, 0), (7., 1.));
    assert_eq!(vector(&doc, "a", 4, 0), (1., 7.));
    // Both coordinates go to the one that is written, the second: the
    // first's change wins.
    assert!(drag(&mut doc, "a", 2, 1, (4., 3.)));
    assert_eq!(vector(&doc, "a", 2, 0), (-4., 4.));
    // One that is itself is still a cycle.
    let doc = load(
        r#"<graph><curve name="c" through="(1,2) (3,4)"><bezierControls>($c.controlVectors[1][1][1],4)</bezierControls></curve></graph>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0005"));
}

/// Coordinates found alone are the whole vector's, in every direction and
/// form of the spline.
#[test]
fn coordinates_found_alone_are_the_whole_vectors() {
    for form in ["uniform", "centripetal"] {
        for d in ["none", "both", "previous", "next", "symmetric"] {
            let curve = |name: &str, v: &str| {
                format!(
                    r#"<curve name="{name}" splineForm="{form}" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors direction="{d}">{v} (7,8)</controlVectors><controlVectors direction="{d}">(5,4) {v}</controlVectors><controlVectors direction="{d}">{v}</controlVectors></bezierControls></curve>"#
                )
            };
            // The 3 is read of the curve itself: its second point's x.
            let own = "($e.throughPoints[2][1],2)";
            let doc = load(&format!(
                "<graph>{}{}</graph>",
                curve("c", "(3,2)"),
                curve("e", own),
            ))
            .unwrap();
            let mut said = doc.diagnostics().iter();
            let error = said.find(|d| d.kind == cells_core::DiagnosticKind::Error);
            assert!(error.is_none(), "{form} {d} {error:?}");
            for k in 1..=3 {
                for side in 0..2 {
                    assert_eq!(
                        vector(&doc, "c", k, side),
                        vector(&doc, "e", k, side),
                        "{form} {d} {k} {side}"
                    );
                }
            }
        }
    }
}

/// A `pointNumber` a reader decides names the point, and follows it
/// (curve.controls, #5336): the vector goes with it, as dragged, and the
/// points it leaves have the spline's again.
#[test]
fn a_point_number_from_an_input_names_the_point() {
    let mut doc = load(
        r#"<numberInput name="n" value="2"/>
           <graph><curve name="c" through="(1,2) (3,4) (5,7)"><bezierControls>
             <controlVectors name="cv" pointNumber="$n">(1,0)</controlVectors>
             <controlVectors>(9,9)</controlVectors>
           </bezierControls></curve><curve name="d" through="(1,2) (3,4) (5,7)"/></graph>
           <p name="p">$cv.pointNumber</p>"#,
    )
    .unwrap();
    assert!(
        !(doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
    let vectors = |doc: &Document| [1, 2, 3].map(|k| vector(doc, "c", k, 0));
    let spline = [1, 2, 3].map(|k| vector(&doc, "d", k, 0));
    assert_eq!(vectors(&doc), [spline[0], (1., 0.), (9., 9.)]);
    set(&mut doc, "n", "value", 1.0);
    assert_eq!(vectors(&doc), [(1., 0.), (9., 9.), spline[2]]);
    assert_eq!(text(&doc, "p"), "1");
    // Dragged at one point, it is so dragged at another.
    assert!(drag(&mut doc, "c", 1, 0, (-2., 5.)));
    set(&mut doc, "n", "value", 3.0);
    assert_eq!(vectors(&doc), [spline[0], spline[1], (-2., 5.)]);
    // No point of the curve has it.
    set(&mut doc, "n", "value", 8.0);
    assert_eq!(vectors(&doc), spline);
    // No point's number: the one it is for with none written.
    for no in [0.0, 1.5, -1.0] {
        set(&mut doc, "n", "value", no);
        assert_eq!(vectors(&doc), [(-2., 5.), (9., 9.), spline[2]], "{no}");
    }
}
