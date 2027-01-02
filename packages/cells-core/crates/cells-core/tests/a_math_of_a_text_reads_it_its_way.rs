//! A math extending a text is the first to read it as math, so what it
//! writes of how says so (REFERENCES-1.9, #5970); on an extend of a math
//! or of a math input each such attribute is an error.

use cells_core::Document;
use cells_core::testing::test_utils::load;
mod common;
use common::text;

/// The codes of `doc`'s diagnostics but those of accessibility.
fn codes(doc: &Document) -> Vec<&'static str> {
    (doc.diagnostics().iter().map(|d| d.code))
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn a_math_of_a_text_reads_it_with_its_own_settings() {
    for (attribute, shown) in [
        ("", "a b + h x"),
        (r#"splitSymbols="false""#, "ab + h x"),
        (r#"functionSymbols="h""#, "a b + h(x)"),
    ] {
        for of in ["$t", "$t.value", "$i"] {
            let source = format!(
                r#"<setup><text name="t">ab+h(x)</text></setup><textInput name="i" prefill="ab+h(x)"/><p name="p"><math extend="{of}" {attribute}/></p>"#
            );
            let doc = load(&source).unwrap();
            assert_eq!(text(&doc, "p"), shown, "{source}");
            assert!(codes(&doc).is_empty(), "{source}");
        }
    }
}

#[test]
fn an_extend_of_a_math_says_nothing_of_how_it_is_read() {
    for attribute in [
        "splitSymbols",
        r#"functionSymbols="g""#,
        r#"splitSymbols="false""#,
        "parseScientificNotation",
        r#"format="latex""#,
        r#"referencesAreFunctionSymbols="$m""#,
    ] {
        for of in ["$m", "$m.value", "$n", "$l[1]", "$i"] {
            let source = format!(
                r#"<math name="m">xy</math><number name="n">2</number><list name="l" type="math">x y</list><mathInput name="i"/><p name="p"><math extend="{of}" {attribute}/>|</p>"#
            );
            let doc = load(&source).unwrap();
            assert_eq!(codes(&doc), ["doenet-e0056"], "{source}");
            assert_eq!(text(&doc, "p"), "|", "{source}");
        }
    }
    // Nor does an extend of a math input, the same input again; one bound
    // to it, and a copy, do.
    let of_an_input = r#"<mathInput name="i"/><mathInput extend="$i" splitSymbols="false"/>"#;
    assert_eq!(codes(&load(of_an_input).unwrap()), ["doenet-e0056"]);
    let fine = r#"<mathInput name="i"/><mathInput bindValueTo="$i" splitSymbols="false"/><mathInput copy="$i" splitSymbols="false"/><math name="m">xy</math><math copy="$m" splitSymbols="false"/>"#;
    assert!(codes(&load(fine).unwrap()).is_empty());
}
