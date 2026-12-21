//! `<constrainToAngles>` and `<attractToAngles>` among a point's
//! constraints (ADR 0080): the scenarios of the current core's
//! `constrainToAngles.test.ts`. They are members of a point's constraints,
//! so they have no spec of their own. Also an element written in a
//! `<constrainTo>`, built as its target (ADR 0113).

mod common;
use cells_core::testing::test_utils::load_unpruned;
use common::*;
use std::f64::consts::PI;

fn xy(doc: &cells_core::Document, name: &str) -> (f64, f64) {
    (v(doc, name, "x"), v(doc, name, "y"))
}

/// Where `(x, y)` lands moved to the nearest of `angles` about `center`,
/// keeping its distance from the center, computed apart from the core (the
/// platform's math is close enough for a test's tolerance).
#[allow(clippy::disallowed_methods)]
fn on_nearest_angle(x: f64, y: f64, angles: &[f64], center: (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (x - center.0, y - center.1);
    let found = dy.atan2(dx);
    let mut best = (angles[0], f64::INFINITY);
    for &a in angles {
        let d = (a - found).abs() % (2.0 * PI);
        let d = d.min(2.0 * PI - d);
        if d < best.1 {
            best = (a, d);
        }
    }
    let r = (dx * dx + dy * dy).sqrt();
    (center.0 + r * best.0.cos(), center.1 + r * best.0.sin())
}

fn assert_at(doc: &cells_core::Document, name: &str, (ex, ey): (f64, f64)) {
    let (x, y) = xy(doc, name);
    assert!(
        (x - ex).abs() < 1e-9 && (y - ey).abs() < 1e-9,
        "{name}: ({x}, {y}), expected ({ex}, {ey})"
    );
}

#[test]
fn a_point_constrained_to_one_angle_stays_on_it() {
    let mut doc = load_unpruned(
        r#"<graph><point name="P" x="3" y="1"><constrainToAngles>pi/4</constrainToAngles></point></graph>"#,
    )
    .unwrap();
    assert_at(
        &doc,
        "P",
        on_nearest_angle(3.0, 1.0, &[PI / 4.0], (0.0, 0.0)),
    );
    assert_eq!(v(&doc, "P", "constraintUsed"), 1.0);
    move_point(&mut doc, "P", -2.0, 5.0);
    assert_at(
        &doc,
        "P",
        on_nearest_angle(-2.0, 5.0, &[PI / 4.0], (0.0, 0.0)),
    );
}

#[test]
fn several_angles_in_a_constraints_wrapper_with_a_center() {
    let mut doc = load_unpruned(
        r#"<graph><point name="P" x="3" y="2.5"><constraints>
             <constrainToAngles center="(1,1)">0, pi/2, pi, 3pi/2</constrainToAngles>
           </constraints></point></graph>"#,
    )
    .unwrap();
    let angles = [0.0, PI / 2.0, PI, 3.0 * PI / 2.0];
    assert_at(&doc, "P", on_nearest_angle(3.0, 2.5, &angles, (1.0, 1.0)));
    for (mx, my) in [(1.5, 5.0), (-4.0, 0.0), (0.5, -6.0)] {
        move_point(&mut doc, "P", mx, my);
        assert_at(&doc, "P", on_nearest_angle(mx, my, &angles, (1.0, 1.0)));
    }
}

#[test]
fn angles_from_references_and_as_components() {
    let doc = load_unpruned(
        r#"<list name="angles" type="math">0 pi/3</list>
           <math name="a">pi/3</math>
           <graph>
             <point name="P" x="1" y="3"><constrainToAngles>$angles</constrainToAngles></point>
             <point name="Q" x="1" y="3"><constrainToAngles>0, $a</constrainToAngles></point>
             <point name="R" x="1" y="3"><constrainToAngles><angle>0</angle><angle>pi/3</angle></constrainToAngles></point>
             <point name="S" x="1" y="3"><constrainToAngles><number>0</number><math>pi/3</math></constrainToAngles></point>
             <point name="T" x="1" y="3"><constrainToAngles><list type="math">0, pi/3</list></constrainToAngles></point>
             <point name="U" x="1" y="3"><constrainToAngles><angle>0</angle><angle degrees="60"/></constrainToAngles></point>
           </graph>"#,
    )
    .unwrap();
    let expected = on_nearest_angle(1.0, 3.0, &[0.0, PI / 3.0], (0.0, 0.0));
    for name in ["P", "Q", "R", "S", "T", "U"] {
        assert_at(&doc, name, expected);
    }
}

/// LISTS-1.6: split by commas if there is one, else by spaces; a piece
/// that is no math (`/`) is dropped, with `doenet-w0222`.
#[test]
fn angles_written_as_text_are_a_list() {
    let doc = load_unpruned(
        r#"<graph>
             <point name="P" xs="1 1"><constrainToAngles>pi/4 3pi/4</constrainToAngles></point>
             <point name="Q" xs="-1 1.1"><constrainToAngles>0, pi/2, pi</constrainToAngles></point>
             <point name="R" xs="1 0.1"><constrainToAngles>3 pi / 4</constrainToAngles></point>
             <point name="S" xs="-1 1.1"><constrainToAngles>3 pi / 4, 0</constrainToAngles></point>
           </graph>"#,
    )
    .unwrap();
    assert_at(
        &doc,
        "P",
        on_nearest_angle(1.0, 1.0, &[PI / 4.0, 3.0 * PI / 4.0], (0.0, 0.0)),
    );
    assert_at(
        &doc,
        "Q",
        on_nearest_angle(-1.0, 1.1, &[0.0, PI / 2.0, PI], (0.0, 0.0)),
    );
    assert_at(
        &doc,
        "R",
        on_nearest_angle(1.0, 0.1, &[3.0, PI, 4.0], (0.0, 0.0)),
    );
    assert_at(
        &doc,
        "S",
        on_nearest_angle(-1.0, 1.1, &[3.0 * PI / 4.0, 0.0], (0.0, 0.0)),
    );
    let dropped: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0222")
        .collect();
    assert_eq!(dropped.len(), 1, "{dropped:?}");
    assert!(dropped[0].message.contains("`/`"), "{}", dropped[0].message);
}

#[test]
fn an_attraction_applies_within_its_threshold() {
    let mut doc = load_unpruned(
        r#"<graph><point name="P" xs="3 2.7"><attractToAngles>pi/4</attractToAngles></point>
                  <point name="Q" xs="3 0.5"><attractToAngles threshold="1">pi/4</attractToAngles></point></graph>"#,
    )
    .unwrap();
    // Near the angle: moved onto it (the default threshold is 0.3).
    assert_at(
        &doc,
        "P",
        on_nearest_angle(3.0, 2.7, &[PI / 4.0], (0.0, 0.0)),
    );
    assert_eq!(v(&doc, "P", "constraintUsed"), 1.0);
    // Far from it: left where it is.
    assert_at(&doc, "Q", (3.0, 0.5));
    assert_eq!(v(&doc, "Q", "constraintUsed"), 0.0);
    move_point(&mut doc, "P", 4.0, 1.0);
    assert_at(&doc, "P", (4.0, 1.0));
}

#[test]
fn a_center_or_an_angle_with_no_number_leaves_the_point_alone() {
    let doc = load_unpruned(
        r#"<graph><point name="P" xs="3 1"><constrainToAngles center="(a,1)">0</constrainToAngles></point>
                  <point name="Q" xs="3 1"><constrainToAngles>t</constrainToAngles></point></graph>"#,
    )
    .unwrap();
    assert_at(&doc, "P", (3.0, 1.0));
    assert_at(&doc, "Q", (3.0, 1.0));
    assert_eq!(v(&doc, "Q", "constraintUsed"), 0.0);
}

#[test]
fn angles_in_a_union_and_an_attraction_to_a_constraint() {
    let doc = load_unpruned(
        r#"<graph>
             <point name="P" xs="3 0.5"><constraintUnion>
               <constrainToAngles>pi/2</constrainToAngles><constrainToGrid/>
             </constraintUnion></point>
             <point name="Q" xs="3 2.6"><attractToConstraint threshold="0.5">
               <constrainToAngles>pi/4</constrainToAngles>
             </attractToConstraint></point>
           </graph>"#,
    )
    .unwrap();
    // The grid is nearer than the angle.
    assert_at(&doc, "P", (3.0, 1.0));
    assert_at(
        &doc,
        "Q",
        on_nearest_angle(3.0, 2.6, &[PI / 4.0], (0.0, 0.0)),
    );
}

/// An element written in a `<constrainTo>` is its target (ADR 0113), as a
/// reference to it would be.
#[test]
fn an_element_in_a_constrain_to_is_its_target() {
    let mut doc = load_unpruned(
        r#"<graph><point name="P" xs="3 1"><constrainTo><line>y=x</line></constrainTo></point>
                  <point name="Q" xs="3 0"><constrainTo><circle radius="2"/><point>(0,5)</point></constrainTo></point></graph>"#,
    )
    .unwrap();
    assert_at(&doc, "P", (2.0, 2.0));
    assert_at(&doc, "Q", (2.0, 0.0));
    move_point(&mut doc, "P", 0.0, 4.0);
    assert_at(&doc, "P", (2.0, 2.0));
}
