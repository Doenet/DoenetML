//! A setting read from what a reader enters is an info at it, at load,
//! where a reader could make it a value it can't use, and none where the
//! DoenetML shows none can (DIAGNOSTICS-2.9, #5180, #3734, #4173, #5643).

use cells_core::testing::test_utils::load;

/// The attribute of each info for a setting, sorted.
fn at(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    let mut attrs: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-setting-default")
        .map(|d| d.attribute.clone().unwrap_or_default().to_string())
        .collect();
    attrs.sort();
    attrs
}

#[test]
fn each_setting_an_input_gives() {
    for (src, attrs) in [
        (r#"<list maxNumber="$n">1 2 3</list>"#, &["maxNumber"][..]),
        (r#"<atom atomicNumber="$n"/>"#, &["atomicNumber"]),
        (r#"<atom symbol="$t"/>"#, &["symbol"]),
        (r#"<ion symbol="$t" charge="$n"/>"#, &["charge", "symbol"]),
        (
            r#"<p><pluralize basedOnNumber="$n">cat</pluralize></p>"#,
            &["basedOnNumber"],
        ),
        (
            r#"<p><isBetween limits="$n 3">2</isBetween></p>"#,
            &["limits"],
        ),
        (
            r#"<answer maxNumAttempts="$n">x</answer>"#,
            &["maxNumAttempts"],
        ),
        (
            r#"<answer><award credit="$n"><when>true</when></award></answer>"#,
            &["credit"],
        ),
        (
            r#"<chart type="histogram" bins="$n">1 2 3 4</chart>"#,
            &["bins"],
        ),
        (r#"<textInput name="u" expanded width="$n%"/>"#, &["width"]),
    ] {
        let src =
            format!(r#"<mathInput name="n" prefill="2"/><textInput name="t" prefill="H"/>{src}"#);
        assert_eq!(at(&src), attrs, "{src}");
    }
}

#[test]
fn once_where_it_is_written() {
    let src = r#"<mathInput name="n" prefill="2"/><section name="s"><p><list name="l" maxNumber="$n">1 2 3</list> <list extend="$l"/></p></section><section extend="$s"/>"#;
    assert_eq!(at(src), ["maxNumber"]);
}

#[test]
fn none_where_no_reader_can_make_it_unusable() {
    for src in [
        r#"<slider name="n" from="1" to="3"/><list maxNumber="$n">1 2 3</list>"#,
        r#"<number name="n">2</number><list maxNumber="$n">1 2 3</list>"#,
        r#"<choiceInput name="n" preselectChoice="1"><choice>H</choice><choice>He</choice></choiceInput><atom symbol="$n"/>"#,
        r#"<answer name="a">x</answer><answer><award credit="$a.creditAchieved"><when>true</when></award></answer>"#,
        r#"<booleanInput name="b"/><answer><award credit="$b"><when>true</when></award></answer>"#,
        r#"<textInput name="t"/><answer><award credit="$t=cat"><when>true</when></award></answer>"#,
        r#"<textInput name="t" width="5px"/><textInput width="$t.width"/>"#,
    ] {
        assert!(at(src).is_empty(), "{src}: {:?}", at(src));
    }
}
