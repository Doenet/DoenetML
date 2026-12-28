//! An angle in text shows its measure rounded by its display settings, 3
//! digits unless it asks otherwise, as the current core's.

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

#[test]
fn an_angle_in_text_is_rounded() {
    let doc = load(
        r#"<angle name="a">1.23456789</angle> <angle name="b" displayDigits="5">1.23456789</angle>
           <angle name="c" displayDecimals="1">1.96</angle> <angle name="d" inDegrees through="(2,0) (0,0) (1,1.7)"/>
           <angle name="e">pi/7</angle> <angle name="f" through="(2,0) (0,0) (0,1)"/>"#,
    )
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.flat_dast(&doc)).unwrap();
    let shown = ["a", "b", "c", "d", "e", "f"].map(|name| {
        let id = view.id_of(doc.resolve_path(name).unwrap()).unwrap();
        let latex = &root["elements"][id.to_string()]["data"]["props"]["latex"];
        latex.as_str().unwrap().to_string()
    });
    let expected = [
        "1.23",
        "1.2346",
        "2",
        "59.53^\\circ",
        "\\frac{\\pi}{7}",
        "1.57",
    ];
    assert_eq!(shown, expected);
}
