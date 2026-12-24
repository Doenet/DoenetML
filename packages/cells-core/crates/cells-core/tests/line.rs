//! Machinery around `<line>`: a group of point requests against a
//! constrained point, and an equation's references resolved whatever the
//! document order. What a line shows and where a drag lands is its spec,
//! `src/components/geometry/line.spec.rs`.

mod common;
use cells_core::PointRequest;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::*;

/// Two points requested as one group, as a renderer drags a whole line,
/// one of them constrained to a grid: both move by the snapped shift.
/// The same requests as plain scalars move only what they name.
#[test]
fn a_group_of_point_requests_moves_by_the_snapped_shift_and_scalars_do_not() {
    let mut doc = load(
        r#"<graph>
             <point name="a">(0,0)<constraints><constrainToGrid dx="2" dy="3"/></constraints></point>
             <point name="b">(5,5)</point>
             <line name="l" through="$a $b"/>
           </graph>"#,
    )
    .unwrap();
    let pts = [
        PointRequest {
            cells: [doc.cell("a", "x").unwrap(), doc.cell("a", "y").unwrap()],
            values: [1.2, 1.9],
        },
        PointRequest {
            cells: [doc.cell("b", "x").unwrap(), doc.cell("b", "y").unwrap()],
            values: [6.2, 6.9],
        },
    ];
    doc.request_points(&pts);
    assert_eq!((v(&doc, "a", "x"), v(&doc, "a", "y")), (2.0, 3.0));
    assert_close!(v(&doc, "b", "x"), 7.0);
    assert_close!(v(&doc, "b", "y"), 8.0);
    doc.request(&[
        req(&doc, "a", "x", 3.1),
        req(&doc, "a", "y", 5.9),
        req(&doc, "b", "x", 8.1),
        req(&doc, "b", "y", 10.9),
    ]);
    assert_eq!((v(&doc, "a", "x"), v(&doc, "a", "y")), (4.0, 6.0));
    assert_close!(v(&doc, "b", "x"), 8.1);
}

/// A line's equation inlines the maths it names, and the maths they name,
/// though they are written after it: the line reads their source, not
/// their plans. (Written before it, the line spec's case.)
#[test]
fn a_line_equation_inlines_maths_written_after_it() {
    let doc = load_unpruned(
        r#"<graph><line name="l">y = $b</line></graph>
           <number name="k">1</number><math name="a">x</math><math name="b">2$a + x - x + $k</math>"#,
    )
    .unwrap();
    assert_close!(v(&doc, "l", "slope"), 2.0);
    assert_close!(v(&doc, "l", "yIntercept"), 1.0);
}

/// An equilibrium line is a line (the current core's `EquilibriumLine`
/// extends `Line`): its equation's variables, and its equation as text
/// and as LaTeX in them, as the current core's.
#[test]
fn an_equilibrium_lines_equation_reads_as_a_lines() {
    let d = cells_core::testing::test_utils::load(
        r#"<graph><equilibriumLine name="e" through="(1,2) (3,7)"/>
           <equilibriumLine name="v" variables="s t" through="(1,2) (3,7)" displayDigits="2"/></graph>
           <p name="p">$e.variables|$e.text|$e.latex</p><p name="q">$v.variables|$v.text|$v.latex</p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&d, "p"),
        "x, y|0 = -5 x + 2 y + 1|0 = -5 x + 2 y + 1"
    );
    assert_eq!(
        common::text(&d, "q"),
        "s, t|0 = -5 s + 2 t + 1|0 = -5 s + 2 t + 1"
    );
}
