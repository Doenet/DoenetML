//! A copy (`copy=`) holds the value its referent has when it is made, as
//! that value is held. A text's copy of a number, or a number's of a text,
//! would read one as the other (a number as a string id), and a debug
//! build panicked in the seal's type check. It is refused until a seed of
//! the converted value is made. A copy of the same type is unchanged.

use cells_core::testing::test_utils::load;

fn codes(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    doc.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn a_copy_of_another_kind_is_refused() {
    for src in [
        r#"<number name="n">3</number><text copy="$n"/>"#,
        r#"<math name="m">1</math><text copy="$m"/>"#,
        r#"<text name="t">3</text><number copy="$t"/>"#,
    ] {
        let codes = codes(src);
        assert!(codes.contains(&"cells-unsupported"), "{src}: {codes:?}");
    }
}

#[test]
fn a_copy_of_the_same_kind_is_unchanged() {
    for src in [
        r#"<number name="n">3</number><number copy="$n"/>"#,
        r#"<text name="t">a</text><text copy="$t"/>"#,
    ] {
        let codes = codes(src);
        assert!(!codes.contains(&"cells-unsupported"), "{src}: {codes:?}");
    }
}
