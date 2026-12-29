//! A math input bound to a formula (`$x+1`) shows the formula once typing
//! writes through it, and so does a math that reads it: not the exact
//! number its value now holds (INTERACTION-1.3, #4951).

mod common;

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::*;

#[test]
fn a_reference_to_a_formula_input_shows_the_formula_after_typing() {
    let mut doc = load(
        r#"<setup><math name="x">1</math></setup><mathInput name="own">$x+1</mathInput><p name="p">$x|$own</p>"#,
    )
    .unwrap();
    let mi = doc.resolve_path("own").unwrap();
    let h = doc.parse_math("5").unwrap();
    let id = doc.typed_text("5");
    doc.act(mi, "updateImmediateValue", &[h, id]);
    doc.act(mi, "updateValue", &[]);
    assert_eq!(text(&doc, "p"), "4|4 + 1");
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.flat_dast(&doc)).unwrap();
    let latexes: Vec<String> = root["elements"]
        .as_object()
        .unwrap()
        .values()
        .filter(|e| e["name"] == "math")
        .map(|e| {
            e["data"]["props"]["latex"]
                .as_str()
                .unwrap_or("")
                .to_string()
        })
        .collect();
    assert!(latexes.contains(&"4 + 1".to_string()), "{latexes:?}");
    assert!(!latexes.contains(&"5".to_string()), "{latexes:?}");
}
