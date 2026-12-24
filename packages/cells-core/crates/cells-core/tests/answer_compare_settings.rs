//! How an answer, an award or a when compares (#2866): the export names
//! the settings `compare_attrs` reads on each, and a math answer takes
//! each written on any of them, refusing none.

use cells_core::components::schema;
use cells_core::testing::test_utils::load;

const SETTINGS: &[(&str, &str)] = &[
    ("symbolicEquality", "true"),
    ("simplifyOnCompare", "full"),
    ("expandOnCompare", "true"),
    ("unorderedCompare", "true"),
    ("matchByExactPositions", "true"),
    ("allowedErrorInNumbers", "0.01"),
    ("allowedErrorIsAbsolute", "true"),
    ("includeErrorInNumberExponents", "true"),
    ("numSignErrorsMatched", "1"),
    ("caseInsensitiveMatch", "true"),
    ("matchBlanks", "true"),
];

fn attributes(tag: &str) -> Vec<String> {
    let schema = schema();
    let element = schema["elements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["name"] == tag)
        .expect("the tag");
    element["attributes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn the_export_names_how_an_answer_an_award_and_a_when_compare() {
    for tag in ["answer", "award", "when"] {
        let names = attributes(tag);
        for (name, _) in SETTINGS {
            assert!(names.iter().any(|n| n == name), "<{tag}> {name}");
        }
    }
    let answer = attributes("answer");
    for name in [
        "numAwardsCredited",
        "disableAfterCorrect",
        "displayDigitsForResponses",
    ] {
        assert!(answer.iter().any(|n| n == name), "<answer> {name}");
    }
    assert!(attributes("award").iter().any(|n| n == "feedbackText"));
}

#[test]
fn a_math_answer_takes_each_setting_on_itself_its_award_and_its_when() {
    for (name, value) in SETTINGS {
        for src in [
            format!(r#"<answer {name}="{value}">x+x</answer>"#),
            format!(
                r#"<answer><mathInput name="mi"/><award {name}="{value}">x+x</award></answer>"#
            ),
            format!(
                r#"<answer><mathInput name="mi"/><award><when {name}="{value}">$mi = x+x</when></award></answer>"#
            ),
        ] {
            let doc = load(&src).unwrap();
            // Refused nowhere: a warning that a setting changes nothing
            // here aside (`warns_where_a_setting_changes_nothing`).
            let codes: Vec<_> = doc
                .diagnostics()
                .iter()
                .filter(|d| {
                    d.kind == cells_core::DiagnosticKind::Error
                        || d.code.starts_with("cells-unsupported")
                })
                .map(|d| d.code.to_string())
                .collect();
            assert!(codes.is_empty(), "{src}: {codes:?}");
        }
    }
}

fn warnings(src: &str) -> Vec<String> {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0071" || d.code == "cells-attribute-ignored")
        .map(|d| d.code.to_string())
        .collect()
}

/// `simplifyOnCompare` and `expandOnCompare` without `symbolicEquality`,
/// an `unorderedCompare` beside `matchByExactPositions`, and a
/// `matchByExactPositions` with nothing unordered to compare and no
/// `matchPartial`, or against a set, change nothing: a warning at each
/// (`answer.compare-settings`, DIAGNOSTICS-2.8).
#[test]
fn warns_where_a_setting_changes_nothing() {
    for (src, want) in [
        (
            r#"<answer simplifyOnCompare expandOnCompare>x</answer>"#,
            &["doenet-w0071", "doenet-w0071"][..],
        ),
        (
            r#"<answer symbolicEquality simplifyOnCompare expandOnCompare>x</answer>"#,
            &[],
        ),
        (
            r#"<mathInput name="r"/><answer><award matchByExactPositions><when>$r = (1,2)</when></award></answer>"#,
            &["cells-attribute-ignored"],
        ),
        (
            r#"<setup><math name="u" unordered>(1,2)</math></setup><mathInput name="r"/><answer><award matchByExactPositions><when>$r = $u</when></award></answer>"#,
            &[],
        ),
        (
            r#"<mathInput name="r"/><answer><award matchPartial matchByExactPositions unorderedCompare><when>$r = (1,2)</when></award></answer>"#,
            &["cells-attribute-ignored"],
        ),
        (
            r#"<answer><mathInput/><award matchPartial matchByExactPositions>{1,2}</award></answer>"#,
            &["cells-attribute-ignored"],
        ),
        (
            r#"<answer><mathInput/><award matchPartial matchByExactPositions>(1,2)</award></answer>"#,
            &[],
        ),
    ] {
        assert_eq!(warnings(src), want, "{src}");
    }
}

/// A set's elements have no positions: under `matchByExactPositions` a set
/// still compares as a set (ANSWERS-1.6).
#[test]
fn a_set_compares_as_a_set_under_match_by_exact_positions() {
    let mut doc = load(
        r#"<answer name="a"><mathInput prefill="{3,1,2}"/><award matchByExactPositions>{1,2,3}</award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(doc.value("a", "creditAchieved"), Some(1.0));
}

/// With an allowed error, two expressions that differ only in their
/// numbers match number by number, an exponent's exactly unless
/// `includeErrorInNumberExponents`; ones that differ in more are compared
/// by value (`boolean.allowed-error`, #3744).
#[test]
fn an_allowed_error_compares_each_number_with_its_counterpart() {
    let e = r#"allowedErrorInNumbers="0.0001""#;
    let x = "includeErrorInNumberExponents";
    for (c, want) in [
        (
            format!("<boolean {e}>10.002x^(2.0004)-4.0008 = 10x^2-4</boolean>"),
            "false",
        ),
        (
            format!("<boolean {e} {x}>10.002x^(2.0002)-4.0008 = 10x^2-4</boolean>"),
            "false",
        ),
        (
            format!("<boolean {e}>10.001x^(2.00005)-4.0004 = 10x^2-4</boolean>"),
            "false",
        ),
        (
            format!("<boolean {e} {x}>10.001x^(2.00005)-4.0004 = 10x^2-4</boolean>"),
            "true",
        ),
        (format!("<boolean {e}>10.0001x = 10x</boolean>"), "true"),
        (
            r#"<boolean allowedErrorInNumbers="0.01">1.005x = x</boolean>"#.into(),
            "true",
        ),
        (
            r#"<boolean allowedErrorInNumbers="0.01">(x+1)^2 = x^2+2x+1.001</boolean>"#.into(),
            "true",
        ),
    ] {
        let doc = load(&format!(r#"<p name="p">{c}</p>"#)).unwrap();
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            want,
            "{c}"
        );
    }
}

/// `unorderedCompare="false"` written on a when compares in order, a math
/// written `unordered` included (#3710).
#[test]
fn unordered_compare_false_on_a_when_compares_in_order() {
    for (when, want) in [("<when>", 1.0), (r#"<when unorderedCompare="false">"#, 0.0)] {
        let mut doc = load(&format!(
            r#"<mathInput name="m" prefill="(4,3)"/><answer name="a"><award>{when}$m = <math unordered>(3,4)</math></when></award></answer>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(want), "{when}");
    }
}
