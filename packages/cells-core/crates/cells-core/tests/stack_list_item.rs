//! A `<stack>` that leads a list item says so in the view, and forwards
//! the lead, as a `<div>` does (CORE-REQUESTS row 251).

use std::collections::HashMap;

use cells_core::Document;
use cells_core::api::{FlatDastElement, FlatDastRoot};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

fn view(doc: &Document, flags: DisplayFlags) -> (View, FlatDastRoot) {
    let mut view = View::new(doc, flags, HashMap::new());
    let root = view.flat_dast(doc);
    (view, root)
}

fn element<'a>(
    root: &'a FlatDastRoot,
    view: &View,
    doc: &Document,
    name: &str,
) -> &'a FlatDastElement {
    let c = doc.resolve_path(name).unwrap();
    &root.elements[&view.id_of(c).unwrap()]
}

fn props(e: &FlatDastElement) -> &std::collections::BTreeMap<String, Value> {
    match e {
        FlatDastElement::Element { data, .. } => &data.props,
        FlatDastElement::Error { .. } => panic!("an error box"),
    }
}

/// A `<stack>` in a side-by-side that leads a list item leads it, and
/// forwards the lead to its first child that renders, as a `<div>` does:
/// the current core's pass-through (CORE-REQUESTS row 251).
#[test]
fn a_stack_that_leads_a_list_item_forwards_the_lead() {
    let doc = load(
        r#"<problem><task><sideBySide name="sbs"><blockQuote name="q"><p>Blockquote</p></blockQuote><pre>Pre</pre><div><p>Div</p></div><stack name="stack8"><div name="d"><p name="dp">Div</p></div><p name="after">Stacked</p></stack></sideBySide></task></problem>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let lead = |name: &str| {
        let p = props(element(&root, &view, &doc, name));
        (
            p["renderInlineForListItem"].clone(),
            p["listItemInlineAlignment"].clone(),
        )
    };
    assert_eq!(lead("q"), (Value::from(true), Value::from("baseline")));
    assert_eq!(lead("stack8"), (Value::from(true), Value::from("baseline")));
    assert_eq!(lead("d"), (Value::from(true), Value::from("baseline")));
    assert_eq!(lead("dp"), (Value::from(true), Value::from("baseline")));
    // The stack's second child doesn't lead.
    assert_eq!(lead("after"), (Value::from(false), Value::from("none")));
}
