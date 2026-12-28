//! A section's automatic title in the document's language (#2945): the
//! host renders `@doenet/i18n`'s messages and hands them to the load as
//! [`Words`]; the core fills in a template's placeholders and holds no
//! translated text of its own.

mod common;

use cells_core::testing::test_utils::dast_json;
use cells_core::words::{NAME, NUMBER};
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

fn words(entries: &[(&str, String)]) -> Words {
    Words::new(entries.iter().map(|(id, w)| (id.to_string(), w.clone())))
}

fn spanish() -> Words {
    words(&[
        ("section-name.problem", "Problema".into()),
        ("section-name.section", "Sección".into()),
        (
            "section-title-prefix[name-number]",
            format!("{NAME} {NUMBER}"),
        ),
    ])
}

/// The title of `name`, read through a `<text>` that extends it, as an
/// author's `$sec.title` reads.
fn title(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(&format!("{name}Title")).unwrap())
}

const DOC: &str = r#"<problem name="p"/><problem name="q"><section name="s"/></problem>
<text extend="$p.title" name="pTitle"/><text extend="$q.title" name="qTitle"/>
<text extend="$s.title" name="sTitle"/>"#;

#[test]
fn with_no_words_the_title_is_english() {
    let doc = load(DOC, Words::default());
    assert_eq!(title(&doc, "p"), "Problem 1");
    assert_eq!(title(&doc, "s"), "Section 2.1");
}

#[test]
fn a_word_and_template_give_the_title_in_the_document_language() {
    let doc = load(DOC, spanish());
    assert_eq!(title(&doc, "p"), "Problema 1");
    assert_eq!(title(&doc, "q"), "Problema 2");
    assert_eq!(title(&doc, "s"), "Sección 2.1");
}

#[test]
fn a_template_orders_and_punctuates_the_name_and_number() {
    let doc = load(
        DOC,
        words(&[
            ("section-name.problem", "Aufgabe".into()),
            (
                "section-title-prefix[name-number]",
                format!("{NUMBER}. {NAME}"),
            ),
        ]),
    );
    assert_eq!(title(&doc, "q"), "2. Aufgabe");
    // No word for a section: its English name goes into the template.
    assert_eq!(title(&doc, "s"), "2.1. Section");
}

#[test]
fn a_word_without_a_template_joins_with_a_space() {
    let doc = load(DOC, words(&[("section-name.problem", "Problema".into())]));
    assert_eq!(title(&doc, "p"), "Problema 1");
}

#[test]
fn rename_to_passes_through_untranslated() {
    let doc = load(
        r#"<problems name="p" renameTo="Puzzles"><problem/></problems>
        <text extend="$p.title" name="pTitle"/>"#,
        spanish(),
    );
    assert_eq!(title(&doc, "p"), "Puzzles 1");
}

#[test]
fn an_authored_title_is_not_translated() {
    let doc = load(
        r#"<problem name="p"><title>Mine</title></problem><text extend="$p.title" name="pTitle"/>"#,
        spanish(),
    );
    assert_eq!(title(&doc, "p"), "Mine");
}

#[test]
fn a_word_holding_a_placeholder_is_refused_and_its_english_stays() {
    let w = words(&[
        ("section-name.problem", format!("Pro{NAME}blema")),
        (
            "section-title-prefix[name-number]",
            format!("{NAME} {NAME} {NUMBER}"),
        ),
    ]);
    assert_eq!(
        w.refused(),
        ["section-name.problem", "section-title-prefix[name-number]"]
    );
    let doc = load(DOC, w);
    assert_eq!(title(&doc, "p"), "Problem 1");
}

#[test]
fn a_title_with_only_the_name_or_only_the_number_takes_its_own_template() {
    let source = r#"<section name="h" includeAutoNumberIfNoTitle="false"/>
        <section name="i" includeAutoNameIfNoTitle="false"/>
        <text extend="$h.title" name="hTitle"/><text extend="$i.title" name="iTitle"/>"#;
    let doc = load(
        source,
        words(&[
            ("section-name.section", "Abschnitt".into()),
            ("section-title-prefix[name]", format!("[{NAME}]")),
            ("section-title-prefix[number]", format!("Nr. {NUMBER}")),
        ]),
    );
    assert_eq!(title(&doc, "h"), "[Abschnitt]");
    assert_eq!(title(&doc, "i"), "Nr. 2");
}

/// A boolean's `text` is the word of the document's language, its value and
/// what it shows are not, and a text input bound to it takes either
/// (boolean.text, boolean.change, #3537).
#[test]
fn a_booleans_text_is_in_the_document_language() {
    let es = || {
        words(&[
            ("boolean-true", "Verdadero".into()),
            ("boolean-false", "falso".into()),
        ])
    };
    let source = r#"<boolean name="b">true</boolean><booleanInput name="bi" prefill="false"/>
        <when name="w">1=1</when><textInput name="ti">$b</textInput>
        <p name="p">$b|$b.text|$bi.text|$w.text|$ti</p>"#;
    let shows = |doc: &Document| common::text(doc, "p");
    let mut doc = load(source, es());
    assert_eq!(shows(&doc), "true|Verdadero|falso|Verdadero|true");
    for (typed, want) in [
        (" FALSO ", "false|falso|falso|Verdadero|false"),
        ("sí", "false|falso|falso|Verdadero|false"),
        ("verdadero", "true|Verdadero|falso|Verdadero|true"),
        ("False", "false|falso|falso|Verdadero|false"),
    ] {
        let input = doc.resolve_path("ti").unwrap();
        let id = doc.typed_text(typed);
        doc.act(input, "updateImmediateValue", &[id]);
        doc.act(input, "updateValue", &[]);
        assert_eq!(shows(&doc), want, "{typed}");
    }
    assert_eq!(
        shows(&load(source, Words::default())),
        "true|true|false|true|true"
    );
}
