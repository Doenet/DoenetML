//! A list of components shows each pick of a select as an item, with a
//! comma between, as `numItems` counts them (LISTS-2.5). It drew `N, CC`.

use std::collections::HashMap;

use cells_core::api::{Child, Element, Tree};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
mod common;
use common::text;

fn drawn(t: &Tree, id: u32, out: &mut String) {
    if let Element::Component {
        children,
        properties,
        ..
    } = &t.elements[&id]
    {
        if let Some(latex) = properties.get("latex") {
            out.push_str(&format!("{latex:?}"));
        }
        for c in children {
            match c {
                Child::Element(e) => drawn(t, *e, out),
                Child::Text(s) => out.push_str(s),
            }
        }
    }
}

#[test]
fn its_picks_are_drawn_with_commas_between() {
    let picks = r#"<select name="s" numToSelect="2"><option><atom symbol="C"/></option><option><atom symbol="C"/></option></select>"#;
    for doc in [
        format!(
            r#"<p name="p"><list name="l"><atom symbol="N"/>{picks}</list></p><p name="q">$l.numItems</p>"#
        ),
        format!(
            r#"<setup>{picks}</setup><p name="p"><list name="l"><atom symbol="N"/>$s</list></p><p name="q">$l.numItems</p>"#
        ),
    ] {
        let d = load(&doc).unwrap();
        assert_eq!(
            (text(&d, "p"), text(&d, "q")),
            (r"\text{N}, \text{C}, \text{C}".into(), "3".into()),
            "{doc}"
        );
        let mut view = View::new(&d, DisplayFlags::default(), HashMap::new());
        let tree = view.tree(&d);
        let p = view.id_of(d.resolve_path("p").unwrap()).unwrap();
        let mut out = String::new();
        drawn(&tree, p, &mut out);
        assert_eq!(out.matches(", ").count(), 2, "{doc}: {out}");
    }
}
