//! Arithmetic on coordinates that are no numbers, and how a number of one
//! shows (ADR 0139, #3441): as the current core computes and shows them.

use cells_core::testing::test_utils::load;

fn shows(doc: &str) -> String {
    let doc = load(doc).unwrap();
    doc.rendered_text(doc.resolve_path("t").unwrap())
}

#[test]
fn a_vector_from_ends_that_are_no_numbers_has_their_difference_as_math() {
    assert_eq!(
        shows(
            r#"<graph><vector name="w" tail="(1,b)" head="(a,2)"/>
            <ray name="r" endpoint="(1,b)" through="(a,2)"/></graph>
            <p name="t">$w | $w.displacement | $r.direction | <math>$w.x</math></p>"#
        ),
        "(a - 1, -b + 2) | (a - 1, -b + 2) | (a - 1, -b + 2) | a - 1"
    );
}

#[test]
fn a_number_written_with_a_coordinate_that_is_no_number_is_nan() {
    // A reference to the coordinate is its math; a `<number>` of it, and
    // a reference to that, evaluate it to a number: NaN.
    assert_eq!(
        shows(
            r#"<graph><point name="P">(a,2)</point></graph>
            <p name="t">$P.x|<number name="n">$P.x</number>|$n|<number>$P.x+1</number>|<math>$P.x</math></p>"#
        ),
        "a|NaN|NaN|NaN|a"
    );
}

#[test]
fn a_segment_with_an_end_that_is_no_number_has_its_midpoint_and_length_as_math() {
    // Its slope stays the blank (lineSegment.slope); a polygon's center
    // is math too.
    assert_eq!(
        shows(
            r#"<graph><lineSegment name="s" endpoints="(a,2) (3,4)"/>
            <polygon name="g" vertices="(b,0) (2,0) (2,2) (0,2)"/></graph>
            <p name="t">$s.midpoint | $s.length | $s.slope | <math>$s.midpoint.x</math> | <math>$s.length</math> | $g.center</p>"#
        ),
        "((a + 3)/2, 3) | sqrt(4 + (-a + 3)²) | ＿ | (a + 3)/2 | sqrt(4 + (-a + 3)²) | ((b + 4)/4, 1)"
    );
}

#[test]
fn the_length_of_a_vector_or_a_radius_to_a_point_that_is_no_number_is_math() {
    assert_eq!(
        shows(
            r#"<graph><vector name="v" displacement="(2,x)"/><vector name="w" head="(a,b)" tail="(1,2)"/>
            <vector name="z" displacement="(3,4)" tail="(a,0)"/><vector name="u">(3,x)</vector><vector name="e">(,2)</vector></graph>
            <p name="t">$v.magnitude | $w.magnitude | $z.magnitude | $u.magnitude | $e.magnitude | <math>$v.magnitude+1</math></p>"#
        ),
        "sqrt(x² + 4) | sqrt((a - 1)² + (b - 2)²) | 5 | sqrt(x² + 9) | ＿ | sqrt(x² + 4) + 1"
    );
    assert_eq!(
        shows(
            r#"<graph><circle name="c" center="(a,0)" through="(3,4)"/></graph>
            <p name="t">$c.radius | $c.diameter | $c.circumference | $c.area</p>"#
        ),
        "sqrt(16 + (-a + 3)²) | 2 sqrt(16 + (-a + 3)²) | 2 π sqrt(16 + (-a + 3)²) | π sqrt(16 + (-a + 3)²)²"
    );
}

/// A chain of 40 points, each one right of the one before, from one whose x
/// is a symbol, one holding a symbol a reader enters, or one a conditional
/// shows: the last is math too, however far it is and in whichever order
/// they are written.
#[test]
fn a_coordinate_far_along_a_chain_from_a_symbol_is_math() {
    for (first, n, shown) in [
        (r#"<point name="P0">(a,0)</point>"#, 40, "a + 40"),
        (r#"<point name="P0">($i,0)</point>"#, 40, "a + 40"),
        (r#"<point name="P0">(2,0)</point>"#, 40, "42"),
        (
            r#"<conditionalContent name="c"><case condition="true"><point name="q">(a,0)</point></case><else><point name="q">(1,0)</point></else></conditionalContent><point name="P0">($c.q.x,0)</point>"#,
            40,
            "a + 40",
        ),
    ] {
        let rest: Vec<String> = (1..=n)
            .map(|k| format!(r#"<point name="P{k}">($P{}.x+1,0)</point>"#, k - 1))
            .collect();
        for backward in [false, true] {
            let mut points = vec![first.to_string()];
            points.extend(rest.iter().cloned());
            if backward {
                points.reverse();
            }
            let source = format!(
                r#"<mathInput name="i" prefill="a"/><graph>{}</graph><p name="t">$P{n}.x</p>"#,
                points.concat()
            );
            assert_eq!(shows(&source), shown, "{first} {backward}");
        }
    }
}

#[test]
fn a_whole_drag_of_a_segment_with_an_end_that_is_no_number_moves_nothing() {
    // INTERACTION-1.4 (#4062): a point that can't take a number keeps the
    // whole object where it was; a drag of the other end alone moves it.
    let mut doc =
        load(r#"<graph><lineSegment name="s" endpoints="(a,0) (2,0)"/></graph>"#).unwrap();
    let cell = |doc: &cells_core::Document, p: &str| {
        let s = doc.resolve_path("s").unwrap();
        doc.prop_cells(s, p).unwrap()[0]
    };
    let point =
        |doc: &cells_core::Document, x: &str, y: &str, at: [f64; 2]| cells_core::PointRequest {
            cells: [cell(doc, x), cell(doc, y)],
            values: at,
        };
    let whole = [
        point(&doc, "x1", "y1", [1.0, 1.0]),
        point(&doc, "x2", "y2", [3.0, 1.0]),
    ];
    let t = doc.request_points(&whole);
    assert_eq!(t.dropped.len(), 1);
    let (x2, y2) = (cell(&doc, "x2"), cell(&doc, "y2"));
    assert_eq!((doc.cells[x2.index()], doc.cells[y2.index()]), (2.0, 0.0));
    let end = [point(&doc, "x2", "y2", [4.0, 4.0])];
    assert!(doc.request_points(&end).dropped.is_empty());
    assert_eq!(doc.cells[x2.index()], 4.0);
}

#[test]
fn a_drag_of_a_circle_whose_center_is_no_number_moves_nothing() {
    // One point, its center, that can't take a number (#4062).
    let mut doc = load(
        r#"<graph><circle name="c" center="(a,2)" radius="1"/></graph><p name="p">$c.center</p>"#,
    )
    .unwrap();
    let c = doc.resolve_path("c").unwrap();
    let cell = |p: &str| doc.prop_cells(c, p).unwrap()[0];
    let to = [cells_core::PointRequest {
        cells: [cell("cx"), cell("cy")],
        values: [2.0, 3.0],
    }];
    assert_eq!(doc.request_points(&to).dropped.len(), 1);
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "(a, 2)");
}

#[test]
fn a_drag_of_a_point_whose_coordinate_is_no_number_moves_nothing() {
    // INTERACTION-1.4 (#4775): a drag never leaves a value that isn't a
    // number, so a point with a coordinate that isn't one stays, its other
    // coordinate too, and what it reads keeps its value.
    for (src, shown) in [
        (r#"<point name="P">(a,2)</point>"#, "(a, 2)"),
        (r#"<point name="P" x="a+1" y="2"/>"#, "(a + 1, 2)"),
        (
            r#"<math name="m">a</math><point name="P" x="$m" y="2"/>"#,
            "(a, 2)",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<graph>{src}<point name="Q">(0,0)</point></graph><p name="p">$P</p>"#
        ))
        .unwrap();
        let at = |doc: &cells_core::Document, n: &str| {
            let c = doc
                .prop_cells(doc.resolve_path(n).unwrap(), "coords")
                .unwrap();
            [c[0], c[1]]
        };
        let to = [cells_core::PointRequest {
            cells: at(&doc, "P"),
            values: [2.0, 3.0],
        }];
        assert_eq!(doc.request_points(&to).dropped.len(), 1, "{src}");
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), shown);
        // A point that is a number still moves.
        let q = [cells_core::PointRequest {
            cells: at(&doc, "Q"),
            values: [2.0, 3.0],
        }];
        assert!(doc.request_points(&q).dropped.is_empty());
    }
}
