//! A piecewise function's cases, a pagination's controls and a hint's title
//! in the document's language, from the words the host renders
//! (`piecewise-condition-*`, `paginator-*`, `hint-title`), and the chemistry
//! tags' names (`element-name.*`, `chemistry-invalid-*`, #5573); English
//! without them.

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
            ("piecewise-condition-if", "si"),
            ("piecewise-condition-or", "o"),
            ("piecewise-condition-otherwise", "en otro caso"),
            ("paginator-previous", "Anterior"),
            ("paginator-next", "Siguiente"),
            ("paginator-page", "Página"),
            ("hint-title", "Pista"),
            ("element-name.h", "Hidrógeno"),
            ("element-name.fe", "Hierro"),
            ("element-name.o", "Oxígeno"),
            ("element-anion-name.o", "Óxido"),
            (
                "ion-name-oxidation-state[name-numeral]",
                "\u{E000} (\u{E001})",
            ),
            ("chemistry-invalid-symbol", "Símbolo químico no válido"),
            (
                "chemistry-invalid-ionic-compound",
                "Compuesto iónico no válido",
            ),
        ]
        .map(|(id, w)| (id.to_string(), w.to_string())),
    )
}

const DOC: &str = r#"<paginator name="p"><p>a</p></paginator><paginatorControls name="c" paginator="$p"/>
<p name="q">$c.previousLabel|$c.nextLabel|$c.pageLabel</p>
<hint name="h"><p>k</p></hint><p name="t">$h.title</p>
<piecewiseFunction name="f"><function domain="(0,Infinity)">x^2</function><function>-x^2</function></piecewiseFunction>
<p name="l">$f.latex</p>
<atom name="fe" symbol="Fe"/><ion name="i" symbol="Fe" charge="2"/><ion name="o" symbol="O" charge="-2"/><textInput name="ti" prefill="Xx"/><setup><atom name="x" symbol="$ti"/></setup>
<ionicCompound name="c2"><ion symbol="Na" charge="1"/><ion symbol="K" charge="1"/></ionicCompound>
<p name="k">$fe.name|$fe.groupName|$i.name|$o.name|$x.text|$c2.text</p>"#;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn the_words_are_the_document_s_language_s() {
    let doc = load(DOC, spanish());
    assert_eq!(text(&doc, "q"), "Anterior|Siguiente|Página");
    assert_eq!(text(&doc, "t"), "Pista");
    let l = text(&doc, "l");
    assert!(
        l.contains(r"\text{si }") && l.contains(r"\text{en otro caso}"),
        "{l}"
    );
    assert_eq!(
        text(&doc, "k"),
        "Hierro|Transition Metal|Hierro (II)|Óxido|[Símbolo químico no válido]|[Compuesto iónico no válido]"
    );
}

#[test]
fn and_english_without_them() {
    let doc = load(DOC, Words::default());
    assert_eq!(text(&doc, "q"), "Previous|Next|Page");
    assert_eq!(text(&doc, "t"), "Hint");
    let l = text(&doc, "l");
    assert!(
        l.contains(r"\text{if }") && l.contains(r"\text{otherwise}"),
        "{l}"
    );
    assert_eq!(
        text(&doc, "k"),
        "Iron|Transition Metal|Iron (II)|Oxide|[Invalid Chemical Symbol]|[Invalid Ionic Compound]"
    );
}
