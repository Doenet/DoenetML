//! Settings read at load until now that follow a reference as the document
//! runs (ATTRIBUTES-1.2, #4820): an operator's `simplify` and `renderMode`,
//! a container's `displayDigitsForCreditAchieved`, a spreadsheet's `height`.

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{DiagnosticKind, Document};

fn no_errors(doc: &Document, src: &str) {
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| matches!(d.kind, DiagnosticKind::Error | DiagnosticKind::Warning))
        .map(|d| &d.message)
        .collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
}

/// Each operator shows what it shows with the word written, and is a number
/// where what it is over is all numbers, whatever the word.
#[test]
fn an_operators_simplify_follows_its_reference() {
    let cases = [
        ("sum", "x x 2 3"),
        ("sum", "1 2"),
        ("sum", "$n 2.5"),
        ("product", "x x 2 3"),
        ("mean", "x x y"),
        ("max", "x+x y"),
        ("variance", "x y"),
        ("abs", "x+x"),
        ("round", "2.51x+x"),
        ("setSmallToZero", "x+x+2+3"),
        ("convertSetToList", "{x+x,2+3}"),
        ("matrix", "((x+x,1),(1,2+3))"),
    ];
    for (tag, content) in cases {
        for word in ["none", "full", "numbers", "numbersPreserveOrder"] {
            for expand in ["", "expand", r#"expand="$on""#] {
                let src = format!(
                    r#"<textInput name="w" prefill="{word}"/><booleanInput name="on"/><number name="n">2</number>
                       <{tag} name="f" simplify="$w" {expand}>{content}</{tag}><text name="p">$f</text>
                       <{tag} name="g" simplify="{word}" {expand}>{content}</{tag}><text name="q">$g</text>"#
                );
                let mut doc = load(&src).unwrap();
                no_errors(&doc, &src);
                for on in [0.0, 1.0] {
                    common::set(&mut doc, "on", "value", on);
                    let [p, q] = ["p", "q"].map(|n| common::text(&doc, n));
                    assert_eq!(p, q, "{src}, on {on}");
                }
            }
        }
    }
}

#[test]
fn an_operators_render_mode_follows_its_reference() {
    for mode in ["display", "inline"] {
        let src = format!(
            r#"<textInput name="w" prefill="{mode}"/><sum name="s" renderMode="$w">x y</sum><text name="p">$s.renderMode</text>"#
        );
        let doc = load(&src).unwrap();
        no_errors(&doc, &src);
        assert_eq!(common::text(&doc, "p"), mode);
        let mut view = cells_core::view::View::new(&doc, Default::default(), Default::default());
        let page = serde_json::to_string(&view.tree(&doc)).unwrap();
        assert!(
            page.contains(&format!(r#""renderMode":"{mode}""#)),
            "{page}"
        );
    }
}

#[test]
fn a_spreadsheets_height_follows_its_reference() {
    for (attr, height) in [("$n", "200px"), ("$n%", "200%"), ("$t", "35%")] {
        let src = format!(
            r#"<mathInput name="m" prefill="200"/><number name="n">$m</number><text name="t">35%</text>
               <spreadsheet name="s" height="{attr}"/><text name="p">$s.height</text>"#
        );
        let doc = load(&src).unwrap();
        no_errors(&doc, &src);
        assert_eq!(common::text(&doc, "p"), height, "{attr}");
    }
}

#[test]
fn a_containers_digits_for_its_credit_follow_their_reference() {
    for tag in ["section", "problem", "aside", "p"] {
        let scores = if tag == "section" {
            "aggregateScores"
        } else {
            ""
        };
        let src = format!(
            r#"<mathInput name="k" prefill="2"/>
               <{tag} name="s" {scores} displayDigitsForCreditAchieved="$k"><answer name="a"><mathInput prefill="1"/><award credit="0.123456">1</award></answer></{tag}>
               <{tag} name="t" {scores} displayDigitsForCreditAchieved="2"><answer name="b"><mathInput prefill="1"/><award credit="0.123456">1</award></answer></{tag}>
               <p name="p">$s.creditAchieved</p><p name="q">$t.creditAchieved</p>"#
        );
        let mut doc = load(&src).unwrap();
        no_errors(&doc, &src);
        for answer in ["a", "b"] {
            let at = doc.resolve_path(answer).unwrap();
            doc.act(at, "submitAnswer", &[]);
        }
        assert_eq!(common::text(&doc, "p"), "0.12", "{tag}");
        assert_eq!(common::text(&doc, "q"), "0.12", "{tag}");
    }
}
