//! A point and a vector of four coordinates (#4315): the fourth, `x4`
//! (and a vector's `tailX4`, `headX4`), given by the content or `xs`
//! alone; five or more are refused.

use cells_core::testing::test_utils::load;

fn shown(src: &str) -> String {
    let doc = load(&format!(r#"<p name="p">{src}</p>"#)).unwrap();
    let p = doc.resolve_path("p").unwrap();
    doc.rendered_text(p)
}

fn codes(src: &str) -> Vec<String> {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| d.kind != cells_core::DiagnosticKind::Accessibility)
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn a_point_of_four_coordinates_holds_and_shows_them() {
    assert_eq!(
        shown(
            r#"<point name="A">(1,2,3,4)</point>|<math>$A</math>|<number>$A.numDimensions</number>|<math>$A.x4</math>|<math>($A.xs)</math>"#
        ),
        "(1, 2, 3, 4)|(1, 2, 3, 4)|4|4|(1, 2, 3, 4)"
    );
    assert_eq!(
        shown(r#"<point name="A" xs="1 2 3 4"/>|$A"#),
        "(1, 2, 3, 4)|(1, 2, 3, 4)"
    );
    // A copy has its four.
    assert_eq!(
        shown(r#"<point name="A">(1,2,3,4)</point><point name="B">$A</point>|$B.numDimensions"#),
        "(1, 2, 3, 4)(1, 2, 3, 4)|4"
    );
}

#[test]
fn a_vector_of_four_coordinates_holds_and_shows_them() {
    assert_eq!(
        shown(
            r#"<vector name="V">(1,2,3,4)</vector>|$V.x4|$V.z|$V.numDimensions|$V.headX4|($V.xs)"#
        ),
        "(1, 2, 3, 4)|4|3|4|4|(1, 2, 3, 4)"
    );
    assert_eq!(
        shown(r#"<vector name="V" xs="1 2 3 4"/>|$V.numDimensions"#),
        "(1, 2, 3, 4)|4"
    );
    assert_eq!(
        shown(r#"<vector name="V" head="(1,2,3,4)"/>|$V.numDimensions"#),
        "(1, 2, 3, 4)|4"
    );
}

#[test]
fn a_list_among_the_coordinates_gives_up_to_four() {
    let lists = r#"<setup><list name="e" type="math"/><list name="l2">1 2</list><list name="l3" type="math">3 1 3</list></setup>"#;
    assert_eq!(
        shown(&format!(
            r#"{lists}<point name="S">(1, $l2, $e, 2)</point>|$S.numDimensions"#
        )),
        "(1, 1, 2, 2)|4"
    );
    assert_eq!(
        shown(&format!(
            r#"{lists}<vector name="V">($l3, 7)</vector>|$V.numDimensions|$V.x4|$V.magnitude"#
        )),
        "(3, 1, 3, 7)|4|7|8.25"
    );
}

#[test]
fn a_point_of_a_triple_has_three_and_no_fourth() {
    // A math of three entries read as a point's coordinates: the fourth is
    // the blank, and none is in error.
    let src = r#"<math name="m3">(1,2,3)</math><point name="R" coords="$m3"/><point name="Q">$m3</point>"#;
    assert!(codes(src).is_empty(), "{:?}", codes(src));
    assert_eq!(
        shown(r#"<math name="m3">(1,2,3)</math><point name="R" coords="$m3"/>|$R.numDimensions"#),
        // The math, then the point.
        "(1, 2, 3)(1, 2, 3)|3"
    );
}

#[test]
fn five_coordinates_are_refused() {
    for src in [
        r#"<point xs="1 2 3 4 5"/>"#,
        r#"<point>(1,2,3,4,5)</point>"#,
        r#"<vector xs="1 2 3 4 5"/>"#,
    ] {
        assert_eq!(codes(src), ["cells-unsupported"], "{src}");
    }
}
