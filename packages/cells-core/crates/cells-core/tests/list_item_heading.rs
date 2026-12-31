//! problem.parts (#4091): a list item (a `<part>`, a `<task>`, a
//! `<problems>`' problem) sends its number, its marker, and its title
//! element, which the renderer heads it with: "1.", then the title.

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

#[test]
fn a_part_sends_its_number_and_its_title_element() {
    let doc = load(
        r#"<problem><part name="pa"><p>a</p></part><part name="pb"><title name="t">Second</title><p>b</p></part></problem><problem><task name="ta"><p>t</p></task></problem><section name="s"><p>z</p></section>"#,
    )
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let tree = view.tree(&doc);
    let props = |name: &str| {
        let id = view.id_of(doc.resolve_path(name).unwrap()).unwrap();
        match &tree.elements[&id] {
            Element::Component { properties, .. } => properties.clone(),
            Element::Error { .. } => panic!("an error box"),
        }
    };
    let title = view.id_of(doc.resolve_path("t").unwrap()).unwrap();
    assert_eq!(props("pa")["sectionNumber"], "1");
    assert_eq!(props("pa").get("titleChildName"), None);
    assert_eq!(props("pb")["sectionNumber"], "2");
    assert_eq!(props("pb")["titleChildName"], Value::from(title));
    assert_eq!(props("ta")["sectionNumber"], "1");
    // A division that is no list item is headed by its label and number.
    assert_eq!(props("s").get("sectionNumber"), None);
}
