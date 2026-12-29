//! `<constraintUnion>` and `<attractToConstraint>` among a point's
//! constraints (ADR 0080): the scenarios of the current core's
//! `point.test.ts` ("point constrained to union of lines and grid",
//! "point attracted to union of lines and grid"). They are members of a
//! point's constraints, so they have no spec of their own.

mod common;
use cells_core::testing::test_utils::load_unpruned;
use common::*;

fn xy(doc: &cells_core::Document, name: &str) -> (f64, f64) {
    (v(doc, name, "x"), v(doc, name, "y"))
}

const LINES: &str = r#"
    <line name="l1">x+y=0</line>
    <line name="l2">x=y</line>
    <line name="l3">x=2y+8</line>
    <line name="l4">x=-2y-8</line>"#;

const UNION: &str = r#"
    <constraintUnion>
        <constrainTo>$l1</constrainTo>
        <constrainTo>$l2 $l3</constrainTo>
        <constrainTo>$l4</constrainTo>
        <constrainToGrid dx="2" dy="2"/>
    </constraintUnion>"#;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

#[test]
fn a_point_goes_to_the_nearest_of_a_union() {
    let source = format!(r#"<graph>{LINES}<point name="A" xs="7 3">{UNION}</point></graph>"#);
    let mut doc = load_unpruned(&source).unwrap();
    // The grid is nearest.
    let (x, y) = xy(&doc, "A");
    assert!(close(x, 8.0) && close(y, 4.0), "{x} {y}");
    assert_eq!(v(&doc, "A", "constraintUsed"), 1.0);
    // Near each line in turn.
    move_point(&mut doc, "A", -7.1, 8.2);
    let (x, y) = xy(&doc, "A");
    assert!(close(x + y, 0.0), "{x} {y}");
    move_point(&mut doc, "A", 7.1, 8.2);
    let (x, y) = xy(&doc, "A");
    assert!(close(x - y, 0.0), "{x} {y}");
    move_point(&mut doc, "A", 3.5, -2.5);
    let (x, y) = xy(&doc, "A");
    assert!(close(x - 2.0 * y, 8.0), "{x} {y}");
    move_point(&mut doc, "A", -3.5, -2.5);
    let (x, y) = xy(&doc, "A");
    assert!(close(x + 2.0 * y, -8.0), "{x} {y}");
    assert_eq!(v(&doc, "A", "constraintUsed"), 1.0);
}

#[test]
fn a_point_is_attracted_to_a_union_within_its_threshold() {
    let source = format!(
        r#"<graph>{LINES}<point name="A" xs="7 3">
             <attractToConstraint>{UNION}</attractToConstraint>
           </point></graph>"#
    );
    let mut doc = load_unpruned(&source).unwrap();
    assert_eq!(xy(&doc, "A"), (7.0, 3.0));
    assert_eq!(v(&doc, "A", "constraintUsed"), 0.0);
    move_point(&mut doc, "A", 0.2, -1.8);
    let (x, y) = xy(&doc, "A");
    assert!(close(x, 0.0) && close(y, -2.0), "{x} {y}");
    assert_eq!(v(&doc, "A", "constraintUsed"), 1.0);
    // Not close enough to x + y = 0, then close enough.
    move_point(&mut doc, "A", -7.1, 8.2);
    assert_eq!(xy(&doc, "A"), (-7.1, 8.2));
    assert_eq!(v(&doc, "A", "constraintUsed"), 0.0);
    move_point(&mut doc, "A", -7.5, 7.8);
    let (x, y) = xy(&doc, "A");
    assert!(close(x + y, 0.0), "{x} {y}");
    assert_eq!(v(&doc, "A", "constraintUsed"), 1.0);
    // And x = y.
    move_point(&mut doc, "A", 7.1, 8.2);
    assert_eq!(xy(&doc, "A"), (7.1, 8.2));
    move_point(&mut doc, "A", 7.5, 7.8);
    let (x, y) = xy(&doc, "A");
    assert!(close(x - y, 0.0), "{x} {y}");
}

#[test]
fn an_attraction_takes_its_threshold() {
    let mut doc = load_unpruned(
        r#"<graph><point name="A" xs="1.4 1.4">
             <attractToConstraint threshold="1"><constrainToGrid dx="2" dy="2"/></attractToConstraint>
           </point></graph>"#,
    )
    .unwrap();
    assert_eq!(xy(&doc, "A"), (2.0, 2.0));
    move_point(&mut doc, "A", 3.0, 3.0);
    assert_eq!(xy(&doc, "A"), (3.0, 3.0));
    assert_eq!(v(&doc, "A", "constraintUsed"), 0.0);
}

#[test]
fn a_union_of_one_is_that_constraint() {
    let doc = load_unpruned(
        r#"<graph><line name="l">y=0</line><point name="A" xs="3 5">
             <constraintUnion><constrainTo>$l</constrainTo></constraintUnion>
           </point></graph>"#,
    )
    .unwrap();
    assert_eq!(xy(&doc, "A"), (3.0, 0.0));
}

#[test]
fn an_attraction_around_two_constraints_is_refused() {
    let doc = load_unpruned(
        r#"<graph><point name="A" xs="3 5">
             <attractToConstraint><constrainToGrid/><constrainToGrid/></attractToConstraint>
           </point></graph>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("attractToConstraint")),
        "{:?}",
        doc.diagnostics()
    );
}
