//! In a list shown with commas, the space in a text beside a comma is not
//! shown, in the view as in the core's text (LISTS-1.1, #3015).

use std::collections::HashMap;

use cells_core::api::{Child, Element, Tree};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// The texts the view sends in the one `<p>` of `source`, and the core's.
fn shown(p: &str) -> (String, String) {
    let doc = load(&format!(
        r#"<setup><number name="n">4</number></setup><p name="p">{p}</p>"#
    ))
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    fn text(root: &Tree, children: &[Child], out: &mut String) {
        for ch in children {
            match ch {
                Child::Text(t) => out.push_str(t),
                Child::Element(id) => match &root.elements[id] {
                    Element::Component { children, .. } if !children.is_empty() => {
                        text(root, children, out)
                    }
                    _ => out.push('#'),
                },
            }
        }
    }
    let p = root.elements.values().find_map(|e| match e {
        Element::Component {
            component_type,
            children,
            ..
        } if component_type == "p" => Some(children),
        _ => None,
    });
    let mut out = String::new();
    text(&root, p.unwrap(), &mut out);
    (
        out,
        doc.rendered_text(doc.resolve_path("p").unwrap()),
    )
}

#[test]
fn text_beside_a_comma_loses_its_space() {
    let (view, core) = shown("[<group asList>-6 $n-8</group>]");
    assert_eq!(core, "[-6, 4, -8]");
    assert_eq!(view, "[-6, #, -8]");
}

#[test]
fn with_no_commas_the_space_stays() {
    let (view, core) = shown(r#"[<group>-6 $n -8</group>]"#);
    assert_eq!(core, "[-6 4 -8]");
    assert_eq!(view, "[-6 # -8]");
}
