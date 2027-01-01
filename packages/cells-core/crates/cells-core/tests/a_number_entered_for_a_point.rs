//! A number a reader enters for a point of a shape is no point: blank in
//! both coordinates until they enter one (polygon.vertex-not-a-point,
//! #5965).

mod common;
use cells_core::testing::test_utils::load;
use common::{text, type_into};

#[test]
fn a_shapes_point_is_blank_while_a_number_is_entered() {
    for (shape, point) in [
        (
            r#"<polygon name="g" vertices="$i (1,2) (3,4)"/>"#,
            "vertices",
        ),
        (
            r#"<polyline name="g" vertices="$i (1,2) (3,4)"/>"#,
            "vertices",
        ),
        (r#"<line name="g" through="$i (1,2)"/>"#, "points"),
        (
            r#"<lineSegment name="g" endpoints="$i (1,2)"/>"#,
            "endpoints",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="i" prefill="(0,1)"/><graph>{shape}</graph>
            <p name="p">$g.{point}[1][1]|$g.{point}[1][2]</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "0|1", "{shape}");
        for (typed, shows) in [
            ("5", "＿|＿"),
            ("(5,1)", "5|1"),
            ("2+3", "＿|＿"),
            ("A", "A|＿"),
        ] {
            type_into(&mut doc, "i", typed);
            assert_eq!(text(&doc, "p"), shows, "{shape} {typed}");
        }
    }
}

/// A `<point>` of one number has one coordinate.
#[test]
fn a_point_keeps_its_one_coordinate() {
    let mut doc = load(
        r#"<mathInput name="i" prefill="(0,1)"/><graph><point name="P">$i</point></graph><p name="p">$P.x|$P.y</p>"#,
    )
    .unwrap();
    type_into(&mut doc, "i", "5");
    assert_eq!(text(&doc, "p"), "5|＿");
}

/// The blank vertex can still be given a point, or one coordinate of it.
#[test]
fn a_point_written_to_the_blank_one_lands() {
    for (target, value, shows) in [
        ("$g.vertices[1]", "(7,8)", "(7, 8)"),
        ("$g.vertices[1][2]", "8", "(＿, 8)"),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="i" prefill="5"/><graph><polygon name="g" vertices="$i (1,2) (3,4)"/></graph>
            <updateValue name="u" target="{target}" newValue="{value}"/><p name="p">$i</p>"#
        ))
        .unwrap();
        let u = doc.resolve_path("u").unwrap();
        doc.act(u, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), shows, "{target}");
    }
}
