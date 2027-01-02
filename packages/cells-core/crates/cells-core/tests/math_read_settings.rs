//! The settings that say how a `<math>`'s text is read (`splitSymbols`,
//! `functionSymbols`, `parseScientificNotation`, `format`,
//! `referencesAreFunctionSymbols`): on a copy, which reads its source's
//! text again with its own (REFERENCES-2.4), on a tuple, and on a `<list>`,
//! which gives them to the maths in it (INHERITANCE-1.8). An extend takes
//! none of them (REFERENCES-1.9).

use cells_core::testing::test_utils::{load, load_unpruned};

mod common;
use common::{text, type_into};

/// Paragraph `z` of `source`, loaded pruned and not, then after each of
/// `entries` typed into math input `i`.
fn shows(source: &str, at_load: &str, entries: &[(&str, &str)]) {
    for doc in [load(source), load_unpruned(source)] {
        let mut doc = doc.unwrap();
        assert_eq!(text(&doc, "z"), at_load, "{source}");
        for (typed, shown) in entries {
            type_into(&mut doc, "i", typed);
            assert_eq!(text(&doc, "z"), *shown, "{source} with {typed}");
        }
    }
}

#[test]
fn a_copy_reads_the_text_again() {
    shows(
        r#"<math name="a">xyz</math><math name="b" splitSymbols="false">xyz</math><math name="c">f(x)+m(x)</math><math name="d">2E3</math>
           <p name="z"><math copy="$a" splitSymbols="false"/>|<math copy="$b" splitSymbols/>|<math copy="$c" functionSymbols="m"/>|<math copy="$d" parseScientificNotation/>|<math copy="$a" splitSymbols="false"/></p>"#,
        "xyz|x y z|f x + m(x)|2000|xyz",
        &[],
    );
    // The nearest of a chain that writes a setting says; one it does not
    // write is as before.
    shows(
        r#"<math name="f">h</math><math name="m">$f(x) + xy</math><math name="k" copy="$m" referencesAreFunctionSymbols="$f" simplify="none"/>
           <p name="z"><math extend="$k"/>|<math copy="$k" splitSymbols="false"/>|<math copy="$k" referencesAreFunctionSymbols=""/></p>"#,
        "h(x) + x y|h(x) + xy|h x + x y",
        &[],
    );
    // In a repeat, and of one's, with what its references name.
    shows(
        r#"<mathInput name="i" prefill="4"/><p name="z"><repeatForSequence name="r" length="2" valueName="v"><math name="m">h($v+$i)</math>;<math copy="$m" functionSymbols="h"/></repeatForSequence>|<math copy="$r[2].m" functionSymbols="h"/></p>"#,
        "h (1 + 4);h(1 + 4), h (2 + 4);h(2 + 4)|h(2 + 4)",
        &[("q", "h (1 + q);h(1 + q), h (2 + q);h(2 + q)|h(2 + q)")],
    );
}

#[test]
fn a_tuple_and_a_list_read_with_the_settings() {
    shows(
        r#"<math name="f">h</math><math name="b">q</math>
           <p name="z"><math splitSymbols="false">(xy, 3, $b)</math>|<math functionSymbols="h">(h(x), f(x))</math>|<math parseScientificNotation>(2E3, 1E-3y)</math>|<math referencesAreFunctionSymbols="$f">(x, $f(x), $f(2), 3 $f)</math></p>"#,
        "(xy, 3, q)|(h(x), f x)|(2000, 1 E - 3 y)|(x, h(x), h(2), 3 h)",
        &[],
    );
    shows(
        r#"<math name="f">h</math><p name="z"><list functionSymbols="h">f(x) h(x)</list>|<list splitSymbols="false">xy <math splitSymbols>yz</math> <math>zx</math></list>|<list referencesAreFunctionSymbols="$f">$f(x) 3</list>|<list parseScientificNotation>2E3 x</list></p>"#,
        "f x, h(x)|xy, y z, zx|h(x), 3|2000, x",
        &[],
    );
    // One number read with a setting is a number still.
    shows(
        r#"<math name="a" splitSymbols="false">3</math><math name="b" splitSymbols="false" simplify>3</math><p name="z">$a $a.isNumber $b $b.isNumber</p>"#,
        "3 true 3 true",
        &[],
    );
}

/// Words a list reads as symbols are no products to tell of.
#[test]
fn whole_words_in_a_list_give_no_hint() {
    let hints = |source: &str| -> Vec<String> {
        let doc = load(source).unwrap();
        doc.diagnostics()
            .iter()
            .map(|d| d.code.to_string())
            .collect()
    };
    assert!(hints(r#"<list splitSymbols="false">xy yz</list>"#).is_empty());
    assert_eq!(hints("<list>xy yz</list>"), ["doenet-i0062"]);
    assert_eq!(hints("<list splitSymbols>xy yz</list>"), ["doenet-i0062"]);
}

/// How a number shows, written on what shows none: an error there, not
/// silently ignored. A container takes one, by a value that can change too,
/// for what is in it (INHERITANCE-1.5, #3214).
#[test]
fn a_display_setting_with_no_effect_is_refused() {
    let given = ["section", "p", "div", "problem", "group", "m"].map(|tag| (tag, "$n"));
    for (tag, digits) in given.into_iter().chain([("text", "2")]) {
        let source = format!(
            r#"<mathInput name="n" prefill="2"/><{tag} displayDigits="{digits}">3</{tag}>"#
        );
        let doc = load(&source).unwrap();
        let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(
            codes.contains(&"cells-unsupported-attribute"),
            tag == "text",
            "<{tag}>: {codes:?}"
        );
    }
    for taken in [
        r#"<number displayDigits="2">3.14159</number>"#,
        r#"<section displayDigits="2"><p>3</p></section>"#,
        r#"<list displayDigits="2">3.14159 2</list>"#,
        r#"<sort displayDigits="3">2 1</sort><shuffle displayDigits="3">2 1</shuffle>"#,
        r#"<repeatForSequence length="2" indexName="k"><list type="number" displayDigits="$k+1">1.2345 2</list></repeatForSequence>"#,
        r#"<list type="math" displayDigits="2">x 2</list>"#,
    ] {
        assert!(load(taken).unwrap().diagnostics().is_empty(), "{taken}");
    }
}

/// An extend's `format` that is none has one error, for writing it, not one
/// of its value too (DIAGNOSTICS-2.4, #5970).
#[test]
fn a_format_that_is_none_has_one_error_on_an_extend() {
    let codes = |format: &str| -> Vec<String> {
        let doc = load(&format!(
            r#"<math name="m">x</math><p><math extend="$m" format="{format}"/></p>"#
        ))
        .unwrap();
        (doc.diagnostics().iter())
            .map(|d| d.code.to_string())
            .collect()
    };
    assert_eq!(codes("new"), ["doenet-e0056"]);
    assert_eq!(codes("latex"), ["doenet-e0056"]);
}
