//! A `<legend>` sends its style (`selectedStyle`), which a boxed one fills
//! its box and colors its labels from (CORE-REQUESTS row 254).

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

#[test]
fn a_legend_sends_its_style() {
    let doc = load(
        r##"<graph><function name="f">x^2</function><legend name="l" boxed styleNumber="10"><label forObject="$f">f</label></legend></graph>
           <setup><styleDefinition styleNumber="10" backgroundColor="#ffff00" backgroundColorDarkMode="#00007f" /></setup>"##,
    )
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let tree = serde_json::to_value(view.tree(&doc)).unwrap();
    let id = view.id_of(doc.resolve_path("l").unwrap()).unwrap();
    let found = serde_json::to_string(&tree).unwrap();
    let style = tree["elements"]
        .as_object()
        .and_then(|m| m.get(&id.to_string()))
        .map(|e| e.to_string())
        .unwrap_or(found);
    assert!(style.contains("\"selectedStyle\""), "{style}");
    assert!(style.contains("#ffff00"), "{style}");
    assert!(style.contains("#00007f"), "{style}");
}
