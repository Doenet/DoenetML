//! A list target's `newValue` of text and references is read as a list's
//! children are, a list over a value among them its items (ACTIONS-1.4):
//! `newValue="$l 4"` adds an entry, from whatever count `$l` has.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn click(doc: &mut Document, name: &str) {
    let uv = doc.resolve_path(name).unwrap();
    let _ = doc.trigger(uv);
}

fn errors(doc: &Document) -> Vec<&str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

/// A list of its own grows by an entry on each click.
#[test]
fn a_list_grows_by_its_new_value() {
    let mut doc =
        load(r#"<list name="l">1 2 3</list><updateValue name="uv" target="$l" newValue="$l 4"/>"#)
            .unwrap();
    assert_eq!(errors(&doc), Vec::<&str>::new());
    click(&mut doc, "uv");
    assert_eq!(shown(&doc, "l"), "1, 2, 3, 4");
    click(&mut doc, "uv");
    assert_eq!(shown(&doc, "l"), "1, 2, 3, 4, 4");
}

/// An empty list's value adds no entry: the first click makes one.
#[test]
fn an_empty_list_grows_from_nothing() {
    let mut doc = load(
        r#"<list name="l" type="number"/><updateValue name="uv" target="$l" newValue="$l 4"/>"#,
    )
    .unwrap();
    click(&mut doc, "uv");
    assert_eq!(shown(&doc, "l"), "4");
    click(&mut doc, "uv");
    assert_eq!(shown(&doc, "l"), "4, 4");
}

/// A list of fixed entries among the parts is its entries; a missing
/// entry there stays one blank entry.
#[test]
fn a_fixed_list_and_a_missing_entry_join_as_entries() {
    let mut doc = load(
        r#"<list name="l"/><number name="m">5</number><updateValue name="uv" target="$l" newValue="$m $nothing 7"/>"#,
    )
    .unwrap();
    click(&mut doc, "uv");
    assert_eq!(shown(&doc, "l"), "5, ＿, 7");
}

/// Past `maxNumber`, the write is refused and the list is as it was.
#[test]
fn past_max_number_nothing_changes() {
    let mut doc = load(
        r#"<list name="l" maxNumber="3">1 2 3</list><updateValue name="uv" target="$l" newValue="$l 4"/>"#,
    )
    .unwrap();
    click(&mut doc, "uv");
    assert_eq!(shown(&doc, "l"), "1, 2, 3");
}
