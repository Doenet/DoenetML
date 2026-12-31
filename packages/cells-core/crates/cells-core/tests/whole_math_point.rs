//! A vertex, an endpoint, a center or a through point written as a symbol
//! or another math that is no point keeps its math, isn't drawn, and has
//! no diagnostic (#4070; `polygon.vertex-not-a-point`,
//! `line.point-not-a-point`).

use cells_core::testing::test_utils::load;

fn shows(src: &str) -> String {
    let doc = load(src).unwrap();
    // An undescribed graph's (accessibility) aside.
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| *c != "doenet-a0001")
        .collect();
    assert!(codes.is_empty(), "{codes:?}");
    doc.rendered_text(doc.resolve_path("t").unwrap())
}

#[test]
fn a_vertex_that_is_a_symbol_is_its_math() {
    assert_eq!(
        shows(
            r#"<graph><polygon name="g" vertices="(1,2) A (5,6)"/><polyline name="q" vertices="A"/></graph>
            <p name="t">$g.numVertices|$q.numVertices|$g.vertices[2]|$g.vertices[2].x|$g.vertices[2][2]|$g.vertices[3][1]|<math>$g.vertices[2]</math>|<math>$g.vertices[2]+1</math>|$g.vertices</p>"#
        ),
        "3|1|A|A|＿|5|A|A + 1|(1, 2), A, (5, 6)"
    );
}

#[test]
fn a_segments_a_lines_and_a_circles_points_are_their_math() {
    assert_eq!(
        shows(
            r#"<graph><lineSegment name="s" endpoints="A 2B"/><line name="l" through="A B"/>
            <circle name="c" center="A" radius="1"/><circle name="d" center="A+1" through="B"/></graph>
            <p name="t">$s.endpoints[1]|$s.endpoints[2]|$l.points[1]|$l.points[2]|$c.center|$d.center|$d.throughPoints[1]</p>"#
        ),
        "A|2 B|A|B|A|A + 1|B"
    );
}

#[test]
fn an_extend_and_a_point_of_one_keep_the_math() {
    assert_eq!(
        shows(
            r#"<graph name="h"><polygon name="g" vertices="(1,2) A (5,6)"/><polygon name="k" extend="$g"/><point name="P" extend="$g.vertices[2]"/></graph>
            <p name="t">$k.vertices[2]|$P|$P.coords|$P.x</p>"#
        ),
        "A|A|A|A"
    );
}

#[test]
fn a_point_with_one_blank_coordinate_shows_both() {
    // A blank coordinate is a warning at the attribute (#5482).
    let doc = load(
        r#"<graph><polygon name="g" vertices="(1,2) (A, ) (5,6)"/></graph><p name="t">$g.vertices[2]|<math>$g.vertices[2]</math></p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| *c != "doenet-a0001")
        .collect();
    assert_eq!(codes, ["cells-blank-coordinate"]);
    assert_eq!(
        doc.rendered_text(doc.resolve_path("t").unwrap()),
        "(A, ＿)|(A, ＿)"
    );
}

#[test]
fn a_math_that_is_a_point_with_a_symbolic_coordinate_keeps_it() {
    assert_eq!(
        shows(
            r#"<graph><point name="P">(a,3)</point><lineSegment name="s" endpoints="(a,2) (3,4)"/></graph>
            <p name="t"><math>$P</math>|<math>$P+1</math>|<math>$s.endpoints[1]</math></p>"#
        ),
        "(a, 3)|(a, 3) + 1|(a, 2)"
    );
}

#[test]
fn a_number_among_the_points_is_an_error_and_a_blank() {
    let doc = load(
        r#"<graph><polygon name="g" vertices="(1,2) 1+2 A -3 (5,6)"/></graph><p name="t">$g.numVertices|$g.vertices</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"cells-bad-math"), "{codes:?}");
    assert_eq!(
        doc.rendered_text(doc.resolve_path("t").unwrap()),
        "5|(1, 2), ＿, A, ＿, (5, 6)"
    );
}

#[test]
fn a_symbol_beside_arithmetic_over_points_keeps_its_math() {
    assert_eq!(
        shows(
            r#"<graph><point name="P">(1,2)</point><polygon name="g" vertices="2$P A $P"/></graph><p name="t">$g.vertices</p>"#
        ),
        "(2, 4), A, (1, 2)"
    );
}
