//! graph.crossed-bounds (#4079): reversed bounds are kept, the axis drawn
//! reversed, with an info at the graph; equal bounds leave no range to
//! draw, an error at the graph with a box in its place.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

fn kinds(src: &str) -> Vec<(DiagnosticKind, &'static str)> {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| d.kind != DiagnosticKind::Accessibility)
        .map(|d| (d.kind, d.code))
        .collect()
}

#[test]
fn reversed_bounds_are_an_info_and_equal_ones_an_error() {
    let info = (DiagnosticKind::Info, "cells-graph-bounds-cross");
    let error = (DiagnosticKind::Error, "cells-graph-bounds-cross");
    assert_eq!(kinds(r#"<graph xMin="5" xMax="-5"/>"#), [info]);
    assert_eq!(kinds(r#"<graph xMin="20"/>"#), [info]);
    assert_eq!(kinds(r#"<graph yMin="3" yMax="3"/>"#), [error]);
    assert_eq!(kinds(r#"<graph xMin="10"/>"#), [error]);
    assert_eq!(kinds(r#"<graph xMin="-20" yMax="3"/>"#), []);
}
