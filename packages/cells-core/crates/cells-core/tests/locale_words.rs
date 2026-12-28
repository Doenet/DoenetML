//! The core's own words in the document's language (CORE-REQUESTS 216,
//! 217): an answer's resting button label, and a table's and a figure's
//! name, from the words the host renders (`@doenet/i18n`'s
//! `answer-submit-label`, `table-name`, `figure-name`). Without them, and
//! where the author writes one, the label is as written or English.

mod common;
use cells_core::testing::test_utils::dast_json;
use cells_core::{Document, LoadOptions, Words};

fn load(source: &str, words: Words) -> Document {
    let json = dast_json(source);
    Document::load(
        json.as_bytes(),
        LoadOptions {
            prune: false,
            words,
            ..Default::default()
        },
    )
    .unwrap()
    .0
}

fn spanish() -> Words {
    Words::new(
        [
            ("answer-submit-label", "Revisar"),
            ("answer-submit-label-no-correctness", "Enviar respuesta"),
            ("table-name", "Tabla"),
            ("figure-name", "Figura"),
        ]
        .map(|(id, w)| (id.to_string(), w.to_string())),
    )
}

const DOC: &str = r#"<answer name="a">x</answer><answer name="h" showCorrectness="false">x</answer><answer name="w" submitLabel="Go">x</answer>
<table name="t"><tabular><row><cell>1</cell></row></tabular></table><figure name="f"><caption>c</caption><image source="a.png" description="a"/></figure>
<p name="p">$a.submitLabel|$h.submitLabel|$w.submitLabel|$t.tableName|$f.figureName</p>"#;

#[test]
fn the_core_s_words_are_in_the_document_s_language() {
    let doc = load(DOC, spanish());
    assert_eq!(
        common::text(&doc, "p"),
        "Revisar|Enviar respuesta|Go|Tabla 1|Figura 2"
    );
}

#[test]
fn with_no_words_they_are_english() {
    let doc = load(DOC, Words::default());
    assert_eq!(
        common::text(&doc, "p"),
        "Check Work|Submit Response|Go|Table 1|Figure 2"
    );
}

/// An `<intComma>` groups its digits as the host's samples do (#3005), and
/// as English does without any.
#[test]
fn an_int_comma_groups_as_the_language_does() {
    let doc = r#"<number name="n">-1234.5</number><p name="p"><intComma>25236501.35</intComma> <intComma>$n</intComma> <intComma>007 m</intComma></p>"#;
    for (samples, shown) in [
        (None, "25,236,501.35 -1,234.5 007 m"),
        (
            Some("1.111.111,1\n-1.111.111,1"),
            "25.236.501,35 -1.234,5 007 m",
        ),
        (
            Some("11,11,111.1\n-11,11,111.1"),
            "2,52,36,501.35 -1,234.5 007 m",
        ),
    ] {
        let words = samples.map(|s| ("number-samples".to_string(), s.to_string()));
        let doc = load(doc, Words::new(words));
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), shown);
    }
}
