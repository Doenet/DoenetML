//! A `<legend>` with no `styleNumber` is in style 0, the page's text, as
//! the current core's: its labels are black (white in dark mode), not
//! style 1's blue (CORE-REQUESTS row 256, spec question #5306).

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

#[test]
fn a_legend_is_in_style_zero() {
    let doc = load(
        r#"<graph><function name="f">x^2</function><legend boxed><label forObject="$f">a</label></legend></graph>"#,
    )
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let tree = serde_json::to_value(view.tree(&doc)).unwrap();
    let elements: Vec<_> = match &tree["elements"] {
        serde_json::Value::Object(o) => o.values().cloned().collect(),
        serde_json::Value::Array(a) => a.clone(),
        _ => panic!("elements"),
    };
    let legend = elements
        .iter()
        .find(|e| e["type"] == "legend")
        .expect("a legend");
    let style = &legend["properties"]["selectedStyle"];
    assert_eq!(style["textColor"], "black", "{style}");
    assert_eq!(style["textColorDarkMode"], "white", "{style}");
}
