//! An open endpoint written in a list of points is drawn open, as the
//! renderer reads `open`, while a plain point never sends it, so a style's
//! unfilled marker still draws it hollow (#5308).

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

/// The rendered properties of the element whose html id is `id`.
fn props_of(src: &str, id: &str) -> Value {
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.tree(&doc)).unwrap();
    let elements = root["elements"].as_object().unwrap();
    let el = elements.values().find(|el| el["htmlId"] == id);
    el.unwrap_or_else(|| panic!("{id}"))["properties"].clone()
}

#[test]
fn an_open_endpoint_in_a_list_of_points_is_drawn_open() {
    let src = r#"<graph><list name="pl" type="point"><endpoint open>(1,2)</endpoint> (3,4) <endpoint>(5,6)</endpoint></list></graph>"#;
    assert_eq!(props_of(src, "pl:1")["open"], Value::Bool(true));
    assert_eq!(props_of(src, "pl:2").get("open"), None);
    assert_eq!(props_of(src, "pl:3").get("open"), None);
}

#[test]
fn a_point_with_an_unfilled_marker_sends_no_open() {
    let src = r#"<graph><point name="P" markerFilled="false">(1,1)</point><list name="pl" type="point" markerFilled="false">(1,2)</list></graph>"#;
    let p = props_of(src, "P");
    assert_eq!(p.get("open"), None);
    assert_eq!(p["selectedStyle"]["markerFilled"], Value::Bool(false));
    assert_eq!(props_of(src, "pl:1").get("open"), None);
}
