//! What a submission counts toward ([`Document::scored_item`], #5944): the
//! document's scored items, numbered from 1 in document order as they stand
//! now. The events test of `doenetml-worker` compares
//! what a host is sent with the JavaScript core.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn right(name: &str) -> String {
    format!(r#"<answer name="{name}"><award><when>true</when></award></answer>"#)
}

/// The item of what `path` names, by its number.
fn item(doc: &Document, path: &str) -> Option<usize> {
    let c = doc.resolve_path(path).unwrap_or_else(|| panic!("{path}"));
    doc.scored_item(c).map(|(n, _)| n)
}

#[test]
fn an_answer_or_the_outermost_section_that_aggregates() {
    let doc = load(&format!(
        r#"{}<section name="s" aggregateScores>{}<problem name="p">{}</problem></section><section name="u">{}</section>"#,
        right("a"),
        right("b"),
        right("c"),
        right("d"),
    ))
    .unwrap();
    for (path, n) in [("a", 1), ("s.b", 2), ("s.p.c", 2), ("u.d", 3)] {
        assert_eq!(item(&doc, path), Some(n), "{path}");
    }
}

#[test]
fn a_setup_scores_nothing() {
    let doc = load(&format!(r#"<setup>{}</setup>{}"#, right("a"), right("b"))).unwrap();
    assert_eq!(item(&doc, "a"), None);
    assert_eq!(item(&doc, "b"), Some(1));
}

/// A section that aggregates while a value is on is an item while it is,
/// and what it holds are the items while it isn't.
#[test]
fn a_section_that_aggregates_for_now() {
    let mut doc = load(&format!(
        r#"<booleanInput name="i"/><section name="s" aggregateScores="$i">{}{}</section>{}"#,
        right("a"),
        right("b"),
        right("c"),
    ))
    .unwrap();
    let numbers = |doc: &Document| ["s.a", "s.b", "c"].map(|p| item(doc, p));
    assert_eq!(numbers(&doc), [Some(1), Some(2), Some(3)]);
    let i = doc.resolve_path("i").unwrap();
    let cell = doc.prop_cells(i, "value").unwrap()[0];
    doc.request(&[cells_core::Request { cell, value: 1.0 }]);
    assert_eq!(numbers(&doc), [Some(1), Some(1), Some(2)]);
}
