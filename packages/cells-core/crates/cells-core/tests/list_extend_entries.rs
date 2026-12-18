//! The entries written inside a list's extend come after its source's
//! (REFERENCES-1.6), and the extend reads them as its source's type.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

/// `1 2` extended with `3 4` is four entries; the source keeps its two.
#[test]
fn an_extends_entries_follow_its_sources() {
    let doc = load(
        r#"<list name="l">1 2</list><p name="p"><list name="e" extend="$l">3 4</list></p><p name="q">$l.numItems $e.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "1, 2, 3, 4");
    assert_eq!(shown(&doc, "q"), "2 4");
}

/// An extend with nothing inside is its source's entries, as before.
#[test]
fn a_bare_extend_is_its_sources_entries() {
    let doc = load(r#"<list name="l">1 2</list><p name="p"><list extend="$l"/></p>"#).unwrap();
    assert_eq!(shown(&doc, "p"), "1, 2");
}

/// Through an extend of an extend, the entries of the list the chain
/// reaches come first; a list of texts keeps its type.
#[test]
fn a_chain_and_a_type_carry_through() {
    let chain = load(
        r#"<list name="a" type="math">1</list><list name="b" extend="$a"/><p name="p"><list extend="$b"><point>(1,2)</point></list></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&chain, "p"), "1, (1, 2)");
    let texts =
        load(r#"<list name="l" type="text">a b</list><p name="p"><list extend="$l">c</list></p>"#)
            .unwrap();
    assert_eq!(shown(&texts, "p"), "a, b, c");
}
