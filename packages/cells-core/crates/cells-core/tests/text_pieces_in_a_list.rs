//! A text's `list` or `words` in a list or a list operator is its items,
//! one entry each, as many as the text has now (#2988, LISTS-2.5).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn type_text(doc: &mut Document, name: &str, s: &str) -> bool {
    let id = doc.typed_text(s);
    common::set(doc, name, "value", id).dropped.is_empty()
}

/// `reader` in `q`, its `numItems` and second item in `n`.
fn page(reader: &str) -> Document {
    load(&format!(
        r#"<textInput name="t" prefill="Hello there, friend!"/><p name="q">{reader}</p>
        <p name="n">$l.numItems: $l[2]</p>"#
    ))
    .unwrap()
}

#[test]
fn a_list_has_each_item_and_follows_the_text() {
    for reader in [
        r#"<list type="text" name="l">$t.list</list>"#,
        r#"<list name="l">$t.list</list>"#,
    ] {
        let mut doc = page(reader);
        let is = |doc: &Document, q: &str, n: &str| {
            assert_eq!((&*shown(doc, "q"), &*shown(doc, "n")), (q, n), "{reader}");
        };
        is(&doc, "Hello there, friend!", "2: friend!");
        assert!(type_text(&mut doc, "t", "(1, 2), b c"));
        is(&doc, "(1, 2), b c", "2: b c");
        assert!(type_text(&mut doc, "t", ""));
        assert_eq!(shown(&doc, "q"), "");
        assert!(shown(&doc, "n").starts_with("0:"));
    }
}

#[test]
fn operators_read_each_item() {
    let mut doc = load(
        r#"<textInput name="t" prefill="c, a, b"/><p name="s"><sort>$t.list</sort></p>
        <p name="c"><count>$t.list</count> <count>$t.words</count></p>
        <p name="z"><list type="text">$t.list z</list></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "s"), "a, b, c");
    assert_eq!(shown(&doc, "c"), "3 3");
    assert_eq!(shown(&doc, "z"), "c, a, b, z");
    assert!(type_text(&mut doc, "t", "e f, d"));
    assert_eq!(shown(&doc, "s"), "d, e f");
    assert_eq!(shown(&doc, "c"), "2 3");
    assert_eq!(shown(&doc, "z"), "e f, d, z");
}

/// No repeat follows the count, so nothing else rebuilds the page: the
/// tick itself sees that the list needs room (#3847).
#[test]
fn a_text_of_more_items_than_the_list_took_is_read_whole_or_refused() {
    let items = |n: usize| {
        (1..=n)
            .map(|i| format!("i{i}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut doc = page(r#"<list type="text" name="l">$t.list</list>"#);
    for n in [40, 3, 100] {
        assert!(type_text(&mut doc, "t", &items(n)));
        assert_eq!(shown(&doc, "q"), items(n));
        assert_eq!(shown(&doc, "n"), format!("{n}: i2"));
    }
    // A list holds as many as 1000 (#5983).
    assert!(!type_text(&mut doc, "t", &items(1001)));
    assert_eq!(shown(&doc, "n"), "100: i2");
}
