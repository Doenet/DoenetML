//! `<page>` and the list items (ADR 0058): which divisions on a page
//! `Document::is_list_item` makes items of a list, in the scenarios of the
//! current core's `page.test.ts`. The numbers and scores on pages are the
//! page's spec, `src/components/containers/blocks/page.spec.rs`.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn list_item(doc: &Document, name: &str) -> bool {
    doc.is_list_item(doc.resolve_path(name).unwrap())
}

#[test]
fn problems_each_on_a_page_in_a_problems_list_are_its_items() {
    let doc = load(
        r#"<problems name="ps">
  <page name="p1"><problem name="a"><p>a</p></problem></page>
  <page name="p2"><problem name="b"><p>b</p></problem></page>
  <page name="p3"><problem name="c"><p>c</p></problem></page>
</problems>"#,
    )
    .unwrap();
    for name in ["a", "b", "c"] {
        assert!(list_item(&doc, name), "{name}");
    }
}

#[test]
fn a_page_outside_a_list_does_not_make_its_sections_list_items() {
    let doc = load(
        r#"<section name="s"><page name="p"><problem name="a"><p>a</p></problem></page></section>"#,
    )
    .unwrap();
    assert!(!list_item(&doc, "a"));
}
