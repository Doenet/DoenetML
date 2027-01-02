//! A group of one component beside text is one item of a shuffle, moved and
//! shown whole, its text too, as one of several is (LISTS-2.5, #3163).

use std::collections::HashMap;

use cells_core::api::{Child, Tree};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// The texts sent in element `e` of `tree`, in order.
fn texts(tree: &Tree, e: u32, out: &mut String) {
    for c in tree.elements[&e].children() {
        match c {
            Child::Text(t) => out.push_str(t),
            Child::Element(e) => texts(tree, *e, out),
        }
    }
}

#[test]
fn its_text_is_sent_with_it() {
    for (group, text) in [
        ("<mathInput/> text", " text"),
        ("before <mathInput/>", "before "),
    ] {
        let doc = load(&format!("<shuffle><group>{group}</group></shuffle>")).unwrap();
        let tree = View::new(&doc, DisplayFlags::default(), HashMap::new()).tree(&doc);
        let mut sent = String::new();
        texts(&tree, tree.root, &mut sent);
        assert_eq!(sent, text, "{group}");
    }
}

#[test]
fn one_of_a_math_is_not_the_math_alone() {
    let doc = load(
        r#"<p name="p"><shuffle name="s"><group><math>3</math> text</group></shuffle></p><p name="q">$s.numItems [$s[1]]</p>"#,
    )
    .unwrap();
    let text = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(
        (text("p"), text("q")),
        ("3 text".into(), "1 [3 text]".into())
    );
}
