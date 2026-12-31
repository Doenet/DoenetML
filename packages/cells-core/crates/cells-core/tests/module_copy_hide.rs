//! COPIES-1.12 (#4881): in a copy of a module, an element's `hide` is read
//! with the attributes the copy writes, a constant where they make one,
//! and the viewer is sent what that hide shows, not what the module's does.

use std::collections::HashMap;

use cells_core::api::{Child, Element, Tree};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// The texts the viewer is sent, in order, each `<text>`'s value.
fn sent(src: &str) -> String {
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let tree: Tree = view.tree(&doc);
    let mut out = String::new();
    fn walk(tree: &Tree, id: u32, out: &mut String) {
        let Element::Component {
            component_type,
            children,
            properties,
            ..
        } = &tree.elements[&id]
        else {
            return;
        };
        if component_type == "text"
            && let Some(v) = properties.get("value").and_then(|v| v.as_str())
        {
            out.push_str(v);
        }
        for c in children {
            if let Child::Element(k) = c {
                walk(tree, *k, out);
            } else if let Child::Text(t) = c {
                out.push_str(t.trim());
            }
        }
        if component_type == "p" {
            out.push('|');
        }
    }
    walk(&tree, tree.root, &mut out);
    out
}

#[test]
fn a_copy_shows_what_its_own_attribute_leaves_shown() {
    let module = |b: &str, copy: &str| {
        format!(
            r#"<module name="m"><moduleAttributes><boolean name="b">{b}</boolean></moduleAttributes><p>door <text hide="$b">x</text></p></module><module copy="$m" b="{copy}"/>"#
        )
    };
    assert_eq!(sent(&module("true", "false")), "door|doorx|");
    assert_eq!(sent(&module("false", "true")), "doorx|door|");
}

#[test]
fn a_copy_of_a_module_holding_copies_reads_its_own_attributes() {
    let src = r#"<setup><module name="t">
      <moduleAttributes><number name="s">0</number></moduleAttributes>
      <setup><module name="d">
        <moduleAttributes><number name="n">1</number></moduleAttributes>
        <p><text hide="$n = $s">c</text><text hide="$n != $s">g</text></p>
      </module></setup>
      <module copy="$d" n="1"/><module copy="$d" n="2"/>
    </module></setup>
    <module copy="$t" s="1"/>"#;
    assert_eq!(sent(src), "g|c|");
}
