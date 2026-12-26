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
