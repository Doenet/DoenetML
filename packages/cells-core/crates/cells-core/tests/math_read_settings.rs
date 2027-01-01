//! The settings that say how a `<math>`'s text is read (`splitSymbols`,
//! `functionSymbols`, `parseScientificNotation`, `format`,
//! `referencesAreFunctionSymbols`): on an extend, which reads its source's
//! text again with its own (REFERENCES-2.4), on a tuple, and on a `<list>`,
//! which gives them to the maths in it (INHERITANCE-1.8).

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
fn an_extend_reads_the_text_again() {
    shows(
        r#"<math name="a">xyz</math><math name="b" splitSymbols="false">xyz</math><math name="c">f(x)+m(x)</math><math name="d">2E3</math>
           <p name="z"><math extend="$a" splitSymbols="false"/>|<math extend="$b" splitSymbols/>|<math extend="$c" functionSymbols="m"/>|<math extend="$d" parseScientificNotation/>|<math copy="$a" splitSymbols="false"/></p>"#,
        "xyz|x y z|f x + m(x)|2000|xyz",
        &[],
    );
    // The nearest of a chain that writes a setting says; one it does not
    // write is as before.
    shows(
        r#"<math name="f">h</math><math name="m">$f(x) + xy</math><math name="k" extend="$m" referencesAreFunctionSymbols="$f" simplify="none"/>
           <p name="z"><math extend="$k"/>|<math extend="$k" splitSymbols="false"/>|<math extend="$k" referencesAreFunctionSymbols=""/></p>"#,
        "h(x) + x y|h(x) + xy|h x + x y",
        &[],
    );
    // In a repeat, and of one's copy, with what its references name.
    shows(
        r#"<mathInput name="i" prefill="4"/><p name="z"><repeatForSequence name="r" length="2" valueName="v"><math name="m">h($v+$i)</math>;<math extend="$m" functionSymbols="h"/></repeatForSequence>|<math extend="$r[2].m" functionSymbols="h"/></p>"#,
        "h (1 + 4);h(1 + 4), h (2 + 4);h(2 + 4)|h(2 + 4)",
        &[("q", "h (1 + q);h(1 + q), h (2 + q);h(2 + q)|h(2 + q)")],
    );
}

/// What is written to the source is the extend's too, and the other way,
/// where the setting reads the text as the source does.
#[test]
fn an_extend_that_reads_alike_shares_what_is_written() {
    for (content, typed, shown) in [
        ("x+1", "y", "y"),
        ("3", "4", "4"),
        ("(1,x)", "(4,5)", "(4, 5)"),
    ] {
        for bound in ["m", "e", "g"] {
            let source = format!(
                r#"<mathInput name="i" bindValueTo="${bound}"/><math name="m">{content}</math><math name="e" extend="$m" splitSymbols="false"/>
                   <math name="g" extend="$e" functionSymbols="q"/><p name="z">$m|$e|$g|<math extend="$e" simplify/></p>"#
            );
            for doc in [load(&source), load_unpruned(&source)] {
                let mut doc = doc.unwrap();
                type_into(&mut doc, "i", typed);
                assert_eq!(text(&doc, "z"), [shown; 4].join("|"), "{source}");
            }
        }
    }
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

/// How a number shows, written on what shows none, or given to a container by
/// a value that can change, which it doesn't pass down (#3214): an error
/// there, not silently ignored.
#[test]
fn a_display_setting_with_no_effect_is_refused() {
    let given = ["section", "p", "div", "problem", "group", "m"].map(|tag| (tag, "$n"));
    for (tag, digits) in given.into_iter().chain([("text", "2")]) {
        let source = format!(
            r#"<mathInput name="n" prefill="2"/><{tag} displayDigits="{digits}">3</{tag}>"#
        );
        let doc = load(&source).unwrap();
        let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert!(
            codes.contains(&"cells-unsupported-attribute"),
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
