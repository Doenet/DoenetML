//! A `<setup>` in a `<paginator>` is never drawn, so it is no page (#5555),
//! as a `<setup>` in a `<sideBySide>` is no panel (#5540).

use std::collections::HashMap;

use cells_core::api::{Child, Element};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

#[test]
fn a_setup_is_no_page() {
    let doc = load(
        r#"<paginator name="p"><setup><number>1</number></setup><section name="a"><p>one</p></section><section name="b"><p>two</p></section></paginator>
<p name="q">$p.numPages $p.currentPage</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("q").unwrap()), "2 1");
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let tree = view.tree(&doc);
    let id = |name: &str| view.id_of(doc.resolve_path(name).unwrap());
    let Element::Component { children, .. } = &tree.elements[&id("p").unwrap()] else {
        panic!("an error box");
    };
    let drawn: Vec<u32> = children
        .iter()
        .filter_map(|c| match c {
            Child::Element(e) => Some(*e),
            _ => None,
        })
        .collect();
    assert_eq!(drawn, vec![id("a").unwrap()], "page 1 is the first section");
}
