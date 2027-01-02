//! A `<document>` in a `<document>`: its language, and the words in it
//! (document.language, document.marked-language, #5574).

mod common;

use cells_core::testing::test_utils::{dast_json, load};
use cells_core::{Document, LoadOptions, Words};

/// `source` loaded with the host's words in Spanish, and those of German and
/// English for the documents in it.
fn in_spanish(source: &str) -> Document {
    let words = |locale: &str, entries: &[(&str, &str)]| {
        let given = entries.iter().map(|(k, v)| (k.to_string(), v.to_string()));
        Words::new(given.chain([("locale".to_string(), locale.to_string())]))
    };
    let german = words(
        "de",
        &[
            ("boolean-true", "wahr"),
            ("answer-submit-label", "Prüfen"),
            ("section-name.section", "Abschnitt"),
        ],
    );
    let spanish = words(
        "es",
        &[
            ("boolean-true", "verdadero"),
            ("answer-submit-label", "Revisar"),
            ("section-name.section", "Sección"),
        ],
    )
    .with_nested(
        [
            ("de".to_string(), german),
            ("en".to_string(), words("en", &[])),
        ]
        .into_iter()
        .collect(),
    );
    Document::load(
        dast_json(source).as_bytes(),
        LoadOptions {
            words: spanish,
            ..Default::default()
        },
    )
    .unwrap()
    .0
}

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn it_has_its_own_language_or_that_around_it() {
    let doc = load(
        r#"<document name="d" lang="es"><document name="i" lang=" de "><document name="n"/></document><document name="k" lang=""/><p name="p">$d.locale|$i.locale|$n.locale|$k.locale</p></document>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "es|de|de|es");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn the_words_in_it_are_in_its_language() {
    let doc = in_spanish(
        r#"<document name="d"><boolean name="b">true</boolean><booleanInput name="bi" prefill="true"/>
<document name="i" lang="DE"><boolean name="c">true</boolean><booleanInput name="ci" prefill="true"/><answer name="a">1</answer></document>
<document name="e" lang="en"><boolean name="f">true</boolean><answer name="g">1</answer></document>
<p name="p">$b.text $bi.text|$c.text $ci.text $a.submitLabel|$f.text $g.submitLabel</p></document>"#,
    );
    assert_eq!(
        shown(&doc, "p"),
        "verdadero verdadero|wahr wahr Prüfen|true Check Work"
    );
}

#[test]
fn its_answers_count_in_the_one_around_it() {
    let source = r#"<document name="d"><mathInput name="m"/><answer name="a" response="$m">1</answer><document name="i" lang="de"><mathInput name="n"/><answer name="b" response="$n">2</answer></document><p name="p">$d.creditAchieved $i.creditAchieved</p></document>"#;
    let mut doc = load(source).unwrap();
    assert_eq!(shown(&doc, "p"), "0 0");
    let n = doc.resolve_path("n").unwrap();
    let two = doc.parse_math_latex_for(n, "2").unwrap();
    doc.act(n, "updateImmediateValue", &[two]);
    doc.act(n, "updateValue", &[]);
    let b = doc.resolve_path("b").unwrap();
    doc.act(b, "submitAnswer", &[]);
    assert_eq!(shown(&doc, "p"), "0.5 1");
    // Saved and loaded again, it is the same.
    let saved = doc.save_state();
    let mut again = load(source).unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!(shown(&again, "p"), "0.5 1");
    assert_eq!(again.save_state(), saved);
}

#[test]
fn its_sections_are_numbered_among_those_around_it() {
    let doc = load(
        r#"<document><section name="a"/><figure name="f"/><document><section name="b"/><figure name="g"/></document><section name="c"/><p name="p">$a.title|$b.title|$c.title|$f.figureName|$g.figureName</p></document>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "Section 1|Section 2|Section 3|Figure 1|Figure 2"
    );
}
