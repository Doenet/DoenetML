//! In a document in another language than English, a `<pluralize>` with
//! no `pluralForm` leaves its text unchanged, with doenet-w0111; with
//! one, it chooses as in English (pluralize.english-only, #4935).

use cells_core::testing::test_utils::dast_json;
use cells_core::{Document, LoadOptions, Words};

fn load(source: &str, locale: Option<&str>) -> Document {
    let words = Words::new(locale.map(|l| ("locale".to_string(), l.to_string())));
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

const DOC: &str = r#"<p name="p"><pluralize>perro</pluralize>|<pluralize pluralForm="perros">perro</pluralize>|<pluralize pluralForm="perros" basedOnNumber="1">perro</pluralize>|<pluralize pluralForm="perros">3 perro</pluralize>|<pluralize basedOnNumber="3">gato</pluralize></p>"#;

fn shows(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

fn codes(doc: &Document) -> Vec<&str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn in_spanish_only_plural_form_makes_a_plural() {
    let doc = load(DOC, Some("es"));
    assert_eq!(shows(&doc), "perro|perros|perro|3 perros|gato");
    assert_eq!(codes(&doc), ["doenet-w0111", "doenet-w0111"]);
}

#[test]
fn in_english_the_plural_is_made() {
    for locale in [None, Some("en"), Some("en-GB")] {
        let doc = load(DOC, locale);
        assert_eq!(
            shows(&doc),
            "perros|perros|perro|3 perros|gatos",
            "{locale:?}"
        );
        assert!(codes(&doc).is_empty(), "{locale:?}");
    }
}
