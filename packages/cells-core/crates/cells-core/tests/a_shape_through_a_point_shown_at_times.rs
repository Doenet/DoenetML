//! A point that a conditional shows at times, among the points a shape is
//! given: no point of it while it isn't shown (CHOICES-1.8), where it was a
//! blank one, and the shape's own values blank with it.

mod common;

use cells_core::testing::test_utils::load;
use common::{move_point, move_points, set, text, type_into};

fn doc(shape: &str, read: &str) -> cells_core::Document {
    load(&format!(
        r#"<booleanInput name="b"/><setup><conditionalContent name="k" condition="$b"><point>(1,5)</point></conditionalContent></setup>
        <graph>{shape}</graph><p name="p">{read}</p><p name="k2">$k.x</p>"#
    ))
    .unwrap()
}

#[test]
fn it_is_a_point_of_the_shape_only_while_shown() {
    for (shape, read, hidden, shown) in [
        (
            r#"<polygon name="s" vertices="(2,4) (3,9) $k"/>"#,
            "$s.vertices|$s.numVertices|$s.area",
            "(2, 4), (3, 9)|2|0",
            "(2, 4), (3, 9), (1, 5)|3|3",
        ),
        (
            r#"<polygon name="s" vertices="(0,0) $k (4,0) (4,4)"/>"#,
            "$s.vertices",
            "(0, 0), (4, 0), (4, 4)",
            "(0, 0), (1, 5), (4, 0), (4, 4)",
        ),
        (
            r#"<polyline name="s" vertices="(2,4) (3,9) $k"/>"#,
            "$s.vertices|$s.numVertices",
            "(2, 4), (3, 9)|2",
            "(2, 4), (3, 9), (1, 5)|3",
        ),
        (
            r#"<curve name="s" through="(2,4) (3,9) $k"/>"#,
            "$s.throughPoints",
            "(2, 4), (3, 9)",
            "(2, 4), (3, 9), (1, 5)",
        ),
        (
            r#"<circle name="s" through="(0,0) (2,0) $k"/>"#,
            "$s.center",
            "(1, 0)",
            "(1, 2.4)",
        ),
        (
            r#"<line name="s" through="(2,4) $k"/>"#,
            "$s.equation",
            "0 = 4 x - 2 y",
            "0 = -x - y + 6",
        ),
        (
            r#"<parabola name="s" through="(2,4) (3,9) $k"/>"#,
            "$s.equation",
            "y = x²",
            "y = 3 x² - 10 x + 12",
        ),
        // A shape's one point is as not written then (VALUES-1.7), and was
        // the hidden point.
        (
            r#"<circle name="s" center="$k"/>"#,
            "$s.center",
            "(0, 0)",
            "(1, 5)",
        ),
        (
            r#"<vector name="s" head="$k"/>"#,
            "$s.head",
            "(1, 0)",
            "(1, 5)",
        ),
    ] {
        let mut doc = doc(shape, read);
        for (b, as_read) in [(0.0, hidden), (1.0, shown), (0.0, hidden)] {
            set(&mut doc, "b", "value", b);
            assert_eq!(text(&doc, "p"), as_read, "{shape} {b}");
        }
    }
}

/// A vector's head and displacement too, from its tail; and a drag of the
/// head moves the point that gives it.
#[test]
fn a_vector_is_as_without_it_while_it_is_not_shown() {
    for (attributes, read, hidden, shown) in [
        (r#"tail="(2,2)" head="$k""#, "$s.head", "(3, 2)", "(1, 5)"),
        (
            r#"tail="(2,2)" displacement="$k""#,
            "$s.head",
            "(3, 2)",
            "(3, 7)",
        ),
    ] {
        let mut doc = doc(&format!(r#"<vector name="s" {attributes}/>"#), read);
        for (b, as_read) in [(0.0, hidden), (1.0, shown), (0.0, hidden), (1.0, shown)] {
            set(&mut doc, "b", "value", b);
            assert_eq!(text(&doc, "p"), as_read, "{attributes} {b}");
        }
        move_points(&mut doc, "s", &[("headX", "headY")], &[(4.0, 6.0)]);
        assert_eq!(text(&doc, "p"), "(4, 6)", "{attributes}");
        let x = if attributes.contains("head") {
            "4"
        } else {
            "2"
        };
        assert_eq!(text(&doc, "k2"), x, "{attributes}");
    }
}

/// Moving a vertex moves the point the conditional holds.
#[test]
fn a_move_of_the_vertex_is_one_of_the_point() {
    let mut doc = doc(
        r#"<polygon name="s" vertices="(2,4) (3,9) $k"/><point name="d" extend="$s.vertices[3]"/>"#,
        "$s.vertices",
    );
    set(&mut doc, "b", "value", 1.0);
    move_point(&mut doc, "d", 3.0, 6.0);
    assert_eq!(text(&doc, "p"), "(2, 4), (3, 9), (3, 6)");
    assert_eq!(text(&doc, "k2"), "3");
}

/// A parabola goes through the first three points of a repeat whose count a
/// value gives, as many as there are: it was an error.
#[test]
fn a_parabola_through_a_repeats_points() {
    let mut doc = load(
        r#"<number name="n">3</number><mathInput name="i" bindValueTo="$n"/>
        <setup><repeatForSequence name="r" from="1" to="$i" valueName="v"><point>($v,2$v^2)</point></repeatForSequence></setup>
        <graph><parabola name="a" through="$r"/><parabola name="v" vertex="(0,1)" through="$r"/></graph><p name="p">$a.equation|$v.equation</p>"#,
    )
    .unwrap();
    for (n, of) in [
        (3.0, "y = 2 x²|y = x² + 1"),
        (2.0, "y = x² + 3 x - 2|y = x² + 1"),
        (1.0, "y = x² - 2 x + 3|y = x² + 1"),
        (0.0, "y = x²|y = x² + 1"),
        (5.0, "y = 2 x²|y = x² + 1"),
    ] {
        set(&mut doc, "n", "value", n);
        assert_eq!(text(&doc, "p"), of, "{n}");
    }
}

/// An empty input is a blank, which the center keeps (circle.empty-attribute);
/// a conditional that shows nothing is as not written (VALUES-1.7).
#[test]
fn a_blank_center_is_a_blank_and_one_not_shown_is_the_default() {
    let mut doc = doc(
        r#"<mathInput name="mi"/><circle name="s" center="$mi"/><circle name="t" center="$k"/>"#,
        "$s.center|$t.center",
    );
    assert_eq!(text(&doc, "p"), "(＿, ＿)|(0, 0)");
    type_into(&mut doc, "mi", "(2,3)");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "(2, 3)|(1, 5)");
    type_into(&mut doc, "mi", "");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(text(&doc, "p"), "(＿, ＿)|(0, 0)");
}
