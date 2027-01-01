//! A `<sort sortByProp>` of a `<collect>` of components sorts what the
//! collect gathers, as it sorts components written in it (LISTS-2.5,
//! #5528).

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
mod common;

#[test]
fn a_sort_of_a_collect_of_atoms_sorts_them() {
    let doc = load(
        r#"<setup><group name="g"><atom symbol="C"/><atom symbol="He"/><atom symbol="as"/><atom symbol="o"/></group></setup>
        <p name="p"><sort sortByProp="atomicNumber"><collect componentType="atom" from="$g"/></sort></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(
        common::text(&doc, "p"),
        "\\text{He}, \\text{C}, \\text{O}, \\text{As}"
    );
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let json = serde_json::to_value(view.tree(&doc)).unwrap();
    let elements = &json["elements"];
    let p = (elements.as_object().unwrap().values())
        .find(|e| e["htmlId"] == "p")
        .unwrap();
    let drawn: Vec<String> = (p["children"].as_array().unwrap().iter())
        .filter_map(|c| c.as_u64())
        .map(|id| {
            elements[id.to_string()]["properties"]["latex"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(
        drawn,
        ["\\text{He}", "\\text{C}", "\\text{O}", "\\text{As}"]
    );
}
