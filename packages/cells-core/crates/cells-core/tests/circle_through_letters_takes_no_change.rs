//! A circle through points written with letters keeps their math
//! (circle.point-not-a-point): a math input bound to its radius can never
//! write, a warning at it; one through numbers takes a change (#5299).

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn a_radius_through_letters_is_warned() {
    let doc = load(
        r#"<graph><circle name="c" through="(a,b) (c,d)"/></graph><mathInput name="mi">$c.radius</mathInput><graph><circle name="e" through="(1,2) (3,4)"/></graph><mathInput name="mj">$e.radius</mathInput><p name="p">$c.throughPoints</p>"#,
    )
    .unwrap();
    let warned: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-request-lands-nowhere")
        .collect();
    assert_eq!(warned.len(), 1);
    assert_eq!(common::text(&doc, "p"), "(a, b), (c, d)");
}
