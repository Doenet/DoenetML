//! An extend of a tag that makes its own content can't write an attribute
//! that decides the content (`doenet-e0056`, REFERENCES-1.9); one of how it
//! looks is its own.

mod common;

use cells_core::testing::test_utils::load;

/// The codes of the errors of `body`, in order.
fn errors(body: &str) -> Vec<String> {
    let doc = load(&format!(r#"<section name="p">{body}</section>"#))
        .unwrap_or_else(|e| panic!("{body}: {e:?}"));
    doc.diagnostics()
        .iter()
        .filter(|d| matches!(d.kind, cells_core::DiagnosticKind::Error))
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn an_attribute_that_decides_the_content_is_an_error() {
    for (source, tag, attr) in [
        (r#"<sequence name="s" to="3"/>"#, "sequence", r#"to="5""#),
        (
            r#"<sequence name="s" to="3"/>"#,
            "sequence",
            r#"length="2""#,
        ),
        (
            r#"<mathInput name="n" prefill="3"/><sequence name="s" to="$n"/>"#,
            "sequence",
            r#"step="2""#,
        ),
        (r#"<sort name="s">3 1</sort>"#, "sort", r#"type="text""#),
        (
            r#"<shuffle name="s">3 1</shuffle>"#,
            "shuffle",
            r#"type="text""#,
        ),
        (
            r#"<split name="s">cat</split>"#,
            "split",
            r#"splitBy="word""#,
        ),
        (
            r#"<substitute name="s" match="x" replacement="y">x</substitute>"#,
            "substitute",
            r#"replacement="z""#,
        ),
        (
            r#"<substitute name="s" match="x" replacement="y">x</substitute>"#,
            "substitute",
            r#"type="text""#,
        ),
        (
            r#"<selectFromSequence name="s" to="3"/>"#,
            "selectFromSequence",
            r#"to="5""#,
        ),
        (
            r#"<sampleRandomNumbers name="s" to="3"/>"#,
            "sampleRandomNumbers",
            r#"to="5""#,
        ),
    ] {
        let extend = format!(r#"{source}<{tag} extend="$s" {attr}/>"#);
        assert_eq!(errors(&extend), ["doenet-e0056"], "{extend}");
        // The extend of an extend, and one in a repeat, are no different.
        let twice = format!(r#"{source}<{tag} name="e" extend="$s"/><{tag} extend="$e" {attr}/>"#);
        assert_eq!(errors(&twice), ["doenet-e0056"], "{twice}");
        let plain = format!(r#"{source}<{tag} extend="$s" name="e" hide/>"#);
        assert_eq!(errors(&plain), [""; 0], "{plain}");
    }
}

#[test]
fn a_copy_may_write_one() {
    assert_eq!(
        errors(r#"<sequence name="s" to="3"/><sequence copy="$s" to="5"/>"#),
        [""; 0]
    );
}

#[test]
fn an_input_extended_takes_no_content() {
    for (tag, content) in [
        ("mathInput", "x"),
        ("textInput", "a"),
        ("booleanInput", "true"),
    ] {
        let doc = format!(r#"<{tag} name="i"/><{tag} extend="$i">{content}</{tag}>"#);
        assert_eq!(errors(&doc), ["doenet-e0057"], "{doc}");
    }
}
