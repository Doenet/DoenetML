//! A piecewise function as a piece of another, and a `<function>` made
//! from one (#5209): the whole's extrema search its pieces' pieces, each
//! on what of the domain is the piece's, and the function shows the cases.

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

mod common;

#[test]
fn the_extrema_of_a_piecewise_function_search_a_piecewise_piece() {
    let doc = load(
        r#"<setup>
          <piecewiseFunction name="f"><function domain="(-Infinity,0)">0</function><function>x^2</function></piecewiseFunction>
          <piecewiseFunction name="g"><piecewiseFunction extend="$f" domain="(-3,2]"/><function>1/x</function></piecewiseFunction>
          <piecewiseFunction name="h"><function domain="[1,2)">8-x</function>$f</piecewiseFunction>
        </setup>
        <p name="q">$g.maxima|$g.minima|$h.maxima|$h.minima</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "q"), "(2, 4)|(-3, -0.333)|(1, 7)|(2, 4)");
}

#[test]
fn a_function_made_from_a_piecewise_function_shows_its_cases() {
    let doc = load(
        r#"<function name="f"><piecewiseFunction domain="(-5,8]"><function domain="(-1,1]">x^2</function><function>cos(pi x)</function></piecewiseFunction></function>
        <p><m name="m">$f</m></p><p name="p">$f.maxima</p>"#,
    )
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.tree(&doc)).unwrap();
    let id = view.id_of(doc.resolve_path("m").unwrap()).unwrap();
    let latex = root["elements"][id.to_string()]["properties"]["latex"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        latex.starts_with("\\begin{cases}") && latex.contains("x^{2}"),
        "{latex}"
    );
    assert_eq!(
        common::text(&doc, "p"),
        "(-4, 1), (-2, 1), (1, 1), (2, 1), (4, 1), (6, 1), (8, 1)"
    );
}
