//! An alignment or a border of a table read from a text that can't change
//! and is none of its words, a deprecated one (`right`) too, is a warning
//! at the attribute (ATTRIBUTES-1.4), as any setting of words is: it was
//! read as not written and nothing said so.

use cells_core::testing::test_utils::load;

#[test]
fn one_that_is_no_word_is_a_warning() {
    for (settings, word, warnings) in [
        (r#"hAlign="$w"><row><cell>"#, "right", 1),
        (r#"><row hAlign="$w"><cell hAlign="$w">"#, "right", 2),
        (r#"endBorder="$w"><row vAlign="$w"><cell>"#, "center", 2),
        (r#"hAlign="$w"><row><cell>"#, "End", 0),
        (r#"><row><cell hAlign="$w">"#, "center", 0),
    ] {
        let doc = load(&format!(
            r#"<text name="w">{word}</text><tabular {settings}a</cell></row></tabular>"#
        ))
        .unwrap();
        let codes: Vec<_> = doc
            .diagnostics()
            .iter()
            .map(|d| d.code.to_string())
            .collect();
        assert_eq!(codes, vec!["doenet-w0279"; warnings], "{settings} {word}");
    }
}
