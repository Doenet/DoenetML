//! A list's text with brackets that don't balance is split ignoring them,
//! with `doenet-i0058` (LISTS-1.6, DIAGNOSTICS-2.2).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

/// The level and code of each diagnostic.
fn diagnostics(doc: &Document) -> Vec<(String, &str)> {
    doc.diagnostics()
        .iter()
        .map(|d| (format!("{:?}", d.kind), d.code))
        .collect()
}

/// In a list of maths, unbalanced brackets are ignored, with a warning:
/// `(1, 2` is two entries, the first no valid value.
#[test]
fn unbalanced_brackets_in_a_list_of_maths_are_a_warning() {
    let doc = load(r#"<list name="l">(1, 2</list><p name="p">$l.numItems</p>"#).unwrap();
    assert_eq!(shown(&doc, "l"), "＿, 2");
    assert_eq!(shown(&doc, "p"), "2");
    assert_eq!(diagnostics(&doc), [("Warning".to_string(), "doenet-i0058")]);
}

/// In a list of texts, an unbalanced bracket is valid text: an info.
#[test]
fn unbalanced_brackets_in_a_list_of_texts_are_an_info() {
    let doc =
        load(r#"<list name="l" type="text">a) apple, b) banana</list><p name="p">$l.numItems</p>"#)
            .unwrap();
    assert_eq!(shown(&doc, "p"), "2");
    assert_eq!(diagnostics(&doc), [("Info".to_string(), "doenet-i0058")]);
}

/// Balanced brackets keep their commas: `(1, 2) 3` is two entries.
#[test]
fn balanced_brackets_keep_their_commas() {
    let doc = load(r#"<list name="l">(1, 2) 3</list>"#).unwrap();
    assert_eq!(shown(&doc, "l"), "(1, 2), 3");
    assert_eq!(diagnostics(&doc), []);
}
