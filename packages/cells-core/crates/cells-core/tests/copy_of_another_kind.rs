//! A copy (`copy=`) holds the value its referent has when it is made, as
//! that value is held. A number's copy of a text would read the text's
//! string id as the number, and a debug build panicked in the seal's type
//! check, so it is refused until a seed of the converted value is made. A
//! text's copy of a value shows it (COPIES-1.8), and a copy of the same
//! type is unchanged.

use cells_core::testing::test_utils::load;

fn codes(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    doc.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn a_copy_of_another_kind_is_refused() {
    for src in [
        r#"<text name="t">3</text><number copy="$t"/>"#,
        r#"<text name="t">x</text><math copy="$t"/>"#,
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
        r#"<number name="n">3</number><text copy="$n"/>"#,
        r#"<math name="m">1</math><text copy="$m"/>"#,
    ] {
        let codes = codes(src);
        assert!(!codes.contains(&"cells-unsupported"), "{src}: {codes:?}");
    }
}
