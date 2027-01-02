//! A list of its own pieces in a copied or extended container, or a copy of
//! a copy, is written whole as the list it comes from is, with any number of
//! entries (ACTIONS-1.4): a copy's write stays in it, an extend's reaches its
//! source (COPIES-1.1).

use cells_core::testing::test_utils::load;
mod common;

/// What `p` shows after a click of `u`, which writes `to` in `$h.x`.
fn clicked(source: &str, to: &str) -> String {
    let mut doc = load(&format!(
        r#"<setup>{source}</setup><updateValue name="u" target="$h.x" newValue="{to}"/><p name="p">$h.x|$g.x</p>"#
    ))
    .unwrap();
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    common::text(&doc, "p")
}

#[test]
fn a_copys_list_is_its_own() {
    for (list, was) in [
        (r#"<list name="x">4 5 6</list>"#, "4, 5, 6"),
        (r#"<list name="x" type="text">red blue</list>"#, "red, blue"),
    ] {
        let source = format!(r#"<group name="g">{list}</group><group name="h" copy="$g"/>"#);
        assert_eq!(clicked(&source, "7"), format!("7|{was}"));
        let source = format!(
            r#"<group name="g">{list}</group><group name="i" copy="$g"/><group name="h" copy="$i"/>"#
        );
        assert_eq!(clicked(&source, "7 8 9 1"), format!("7, 8, 9, 1|{was}"));
    }
}

#[test]
fn an_extends_list_is_its_sources() {
    let source =
        r#"<group name="g"><list name="x">4 5 6</list></group><group name="h" extend="$g"/>"#;
    assert_eq!(clicked(source, "7"), "7|7");
}

#[test]
fn a_list_of_references_keeps_its_count() {
    let source = r#"<group name="g"><number name="a">1</number><list name="x">$a 5</list></group><group name="h" copy="$g"/>"#;
    let doc = load(&format!(
        r#"<setup>{source}</setup><updateValue target="$h.x" newValue="7"/>"#
    ))
    .unwrap();
    assert!((doc.diagnostics().iter()).any(|d| d.code == "cells-action-never-acts"));
}

/// A group of a list alone stands for it (LISTS-2.4), and so does a copy or
/// an extend of the group.
#[test]
fn a_list_written_by_the_name_of_its_group() {
    for (how, is) in [("copy", "7|p, q, 7"), ("extend", "7|7")] {
        let mut doc = load(&format!(
            r#"<setup><group name="g"><list type="math">p q 7</list></group><group name="h" {how}="$g"/></setup><updateValue name="u" target="$h" newValue="7"/><p name="p">$h|$g</p>"#
        ))
        .unwrap();
        let u = doc.resolve_path("u").unwrap();
        doc.act(u, "updateValue", &[]);
        assert_eq!(common::text(&doc, "p"), is, "{how}");
    }
}
