//! A math's `format` never takes a change (ATTRIBUTES, Tier 3, #5337): an
//! input bound to it is a warning at load, and an entry snaps back.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn an_input_bound_to_a_format_is_warned_and_snaps_back() {
    let doc = load(
        r#"<math name="m">sin(x)</math><p name="p"><textInput name="ti">$m.format</textInput> <textInput name="tb" bindValueTo="$m.format"/></p>"#,
    )
    .unwrap();
    let warned: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-request-lands-nowhere")
        .collect();
    assert_eq!(warned.len(), 2);
    assert_eq!(common::text(&doc, "p"), "text text");
}
