//! A sort of components draws its items in its order, a list in a list
//! it reads among them: the view flattens every level, as the sort's
//! operands do (LISTS-2.5, #5316). It drew N first, before H, He, C.

use std::collections::HashMap;

use cells_core::api::{Child, Element, Tree};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

fn drawn(t: &Tree, id: u32, out: &mut Vec<String>) {
    if let Element::Component {
        component_type,
        children,
        properties,
        ..
    } = &t.elements[&id]
    {
        if component_type == "math" {
            out.push(format!("{:?}", properties.get("latex").unwrap()));
        }
        for c in children {
            if let Child::Element(e) = c {
                drawn(t, *e, out);
            }
        }
    }
}

fn order(source: &str) -> Vec<String> {
    let doc = load(source).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let tree = view.tree(&doc);
    let q = view.id_of(doc.resolve_path("q").unwrap()).unwrap();
    let mut out = vec![];
    drawn(&tree, q, &mut out);
    out
}

#[test]
fn a_list_in_a_list_a_sort_reads_is_drawn_in_its_order() {
    let nested = order(
        r#"<setup><list name="l"><atom symbol="H"/><list><atom symbol="He"/><atom symbol="C"/></list></list></setup><p name="q"><sort sortByProp="atomicNumber"><atom symbol="N"/> $l</sort></p>"#,
    );
    let flat = order(
        r#"<p name="q"><sort sortByProp="atomicNumber"><atom symbol="N"/><atom symbol="H"/><atom symbol="He"/><atom symbol="C"/></sort></p>"#,
    );
    assert_eq!(nested.len(), 4);
    assert_eq!(nested, flat);
}
