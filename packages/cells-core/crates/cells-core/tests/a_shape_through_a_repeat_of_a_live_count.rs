//! A circle and a triangle through the points of a repeat whose count a value
//! gives are as those through as many written points, the defaults for those
//! not there, and are dragged so (LISTS-2.2, #5777). Each was an arity error.

use cells_core::testing::test_utils::load;
mod common;
use common::{move_points, set, text, v};

#[test]
fn it_follows_the_count() {
    let shown = |setup: &str, points: &str| {
        load(&format!(
            r#"{setup}<graph><circle name="c" through="{points}"/><circle name="d" radius="5" through="{points}"/><triangle name="t" vertices="{points}"/><triangle name="u" rigid vertices="{points}"/></graph>
            <p name="p">$c.center, $c.radius; $d.center, $d.radius; $t.vertices, $t.area; $u.vertices</p>"#
        ))
        .unwrap()
    };
    let mut live = shown(
        r#"<mathInput name="n" prefill="0"/><setup><repeatForSequence name="r" from="1" to="$n" valueName="k"><point>($k,$k^2)</point></repeatForSequence></setup>"#,
        "$r",
    );
    for (n, points) in ["", "(1,1)", "(1,1) (2,4)", "(1,1) (2,4) (3,9)"]
        .iter()
        .enumerate()
    {
        set(&mut live, "n", "value", n as f64);
        assert_eq!(text(&live, "p"), text(&shown("", points), "p"), "{n}");
    }
    assert!(
        live.diagnostics()
            .iter()
            .all(|d| d.code != "cells-arity-mismatch")
    );
}

#[test]
fn it_is_dragged_as_one_through_as_many_points() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="0"/><setup><repeatForSequence name="r" from="1" to="$n"><point>(3,4)</point></repeatForSequence></setup>
        <graph><circle name="c" through="$r"/><circle name="e" center="(1,0)" through="$r"/></graph>"#,
    )
    .unwrap();
    let at = |doc: &cells_core::Document, name| ["cx", "cy", "radius"].map(|p| v(doc, name, p));
    // None there: its own center.
    move_points(&mut doc, "c", &[("cx", "cy")], &[(2.0, 2.0)]);
    assert_eq!(at(&doc, "c"), [2.0, 2.0, 1.0]);
    move_points(&mut doc, "e", &[("cx", "cy")], &[(3.0, 1.0)]);
    assert_eq!(at(&doc, "e"), [3.0, 1.0, 1.0]);
    // One: the point, on top of the circle.
    set(&mut doc, "n", "value", 1.0);
    assert_eq!(at(&doc, "c"), [3.0, 3.0, 1.0]);
    assert_eq!(at(&doc, "e"), [3.0, 1.0, 3.0]);
    move_points(&mut doc, "c", &[("cx", "cy")], &[(6.0, 6.0)]);
    assert_eq!(at(&doc, "c"), [6.0, 6.0, 1.0]);
    assert_eq!(text(&doc, "r[1]"), "(6, 7)");
    // Two: the second is where it was written.
    set(&mut doc, "n", "value", 2.0);
    assert_eq!(at(&doc, "c")[..2], [4.5, 5.5]);
    move_points(&mut doc, "c", &[("cx", "cy")], &[(5.5, 5.5)]);
    assert_eq!(at(&doc, "c")[..2], [5.5, 5.5]);
    assert_eq!(text(&doc, "r[1]"), "(7, 7)");
}
