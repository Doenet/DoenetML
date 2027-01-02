//! Where a ref leads: the address of what it names (ref.link, ref.url,
//! #5970), and nowhere while that isn't shown (#5973).

use std::collections::HashMap;

use cells_core::Document;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
mod common;
use common::{set, text};

/// Where the ref `name` is drawn to lead, as a viewer reads it.
fn link(doc: &Document, name: &str) -> Option<String> {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let tree = view.tree(doc);
    let id = view.id_of(doc.resolve_path(name).unwrap()).unwrap();
    let Element::Component {
        properties: props, ..
    } = &tree.elements[&id]
    else {
        panic!("{name} is an error");
    };
    if let Some(address) = props.get("targetRendererId") {
        return Some(format!("#{}", address.as_str().unwrap()));
    }
    let target = props["targetId"].as_u64()? as u32;
    let Element::Component { html_id, .. } = &tree.elements[&target] else {
        panic!("{name} leads to an error");
    };
    html_id.as_ref().map(|id| format!("#{id}"))
}

#[test]
fn its_url_is_the_address_it_leads_to() {
    for (held, to, address) in [
        (
            r#"<repeatForSequence name="r" length="3"><p name="item">a</p></repeatForSequence>"#,
            "$r[2]",
            "#r:2",
        ),
        (
            r#"<repeatForSequence name="r" length="3"><p name="item">a</p></repeatForSequence>"#,
            "$r[2].item",
            "#r:2.item",
        ),
        (
            r#"<repeatForSequence name="r" length="3"><p name="item">a</p><p name="b">a</p></repeatForSequence>"#,
            "$r[2].item",
            "#r:2.item",
        ),
        (
            r#"<section name="s"><repeatForSequence name="r" length="3"><p name="item">a</p></repeatForSequence></section>"#,
            "$s.r[2].item",
            "#r:2.item",
        ),
        (
            r#"<section name="s"><p name="q">a</p></section>"#,
            "$s.q",
            "#q",
        ),
        (
            r#"<section name="s"><p name="q">a</p></section><p name="q">b</p>"#,
            "$s.q",
            "#s.q",
        ),
        (
            r#"<list type="point" name="pl">(1,2) (3,4)</list>"#,
            "$pl[2]",
            "#pl:2",
        ),
        (
            r#"<conditionalContent name="cc" condition="true"><p name="b">a</p></conditionalContent>"#,
            "$cc.b",
            "#cc.b",
        ),
        (
            r#"<booleanInput name="h"/><conditionalContent name="cc"><case condition="$h"><p name="b">a</p></case><else><p name="b">a</p></else></conditionalContent>"#,
            "$cc.b",
            "#cc.b",
        ),
    ] {
        let source =
            format!(r#"{held}<p><ref name="a" to="{to}">x</ref></p><p name="p">$a.url</p>"#);
        let doc = load(&source).unwrap();
        assert_eq!(link(&doc, "a").as_deref(), Some(address), "{source}");
        assert_eq!(text(&doc, "p"), address, "{source}");
    }
}

#[test]
fn it_leads_nowhere_while_what_it_names_is_not_shown() {
    let doc = r#"<booleanInput name="h" prefill="true"/><section name="a" hide="$h"><title>A</title><p name="in">x</p></section>
        <conditionalContent name="cc" condition="not $h"><p name="b">y</p></conditionalContent>
        <conditionalContent name="dd"><case condition="$h"><section name="c"><title>one</title></section></case><else><section name="c"><title>two</title></section></else></conditionalContent>
        <p name="p"><ref name="r" to="$a">1</ref> <ref name="s" to="$in">2</ref> <ref name="t" to="$cc.b">3</ref> <ref name="u" to="$dd.c"/></p>"#;
    let mut doc = load(doc).unwrap();
    let links = |doc: &Document| ["r", "s", "t", "u"].map(|n| link(doc, n));
    assert_eq!(text(&doc, "p"), "1 2 3 one");
    assert_eq!(links(&doc), [None, None, None, Some("#dd.c".to_string())]);
    set(&mut doc, "h", "value", 0.0);
    assert_eq!(text(&doc, "p"), "1 2 3 two");
    let all = ["#a", "#in", "#cc.b", "#dd.c"].map(|l| Some(l.to_string()));
    assert_eq!(links(&doc), all);
}
