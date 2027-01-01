//! An award's and a choice's feedback given by a reference is shown, as it
//! is now (ATTRIBUTES-1.2, ANSWERS): it was not, with a warning.

use cells_core::testing::test_utils::load;
mod common;
use common::{set, text, type_into};

fn submit(doc: &mut cells_core::Document, name: &str) {
    let a = doc.resolve_path(name).unwrap();
    assert_eq!(doc.act(a, "submitAnswer", &[]).dropped, []);
}

#[test]
fn an_award_s() {
    let mut doc = load(
        r#"<text name="t">hint</text><textInput name="ti" prefill="live"/><number name="n">2</number><text name="c">goodjob</text>
        <answer name="an"><mathInput name="i"/>
          <award name="w" feedbackText="$ti $n!"><when>$i=x</when></award>
          <award feedbackText="$t" credit="0" feedbackCodes="$c"><when>$i=y</when></award></answer>
        <p name="p">$an.feedbacks</p><p name="k">$an.numFeedbacks</p><p name="q">$w.feedbackText</p>"#,
    )
    .unwrap();
    assert_eq!(
        (text(&doc, "p").as_str(), text(&doc, "k").as_str()),
        ("", "0")
    );
    assert_eq!(text(&doc, "q"), "live 2!");
    type_into(&mut doc, "i", "x");
    submit(&mut doc, "an");
    assert_eq!(
        (text(&doc, "p").as_str(), text(&doc, "k").as_str()),
        ("live 2!", "1")
    );
    let now = doc.typed_text("now");
    set(&mut doc, "ti", "value", now);
    assert_eq!(text(&doc, "p"), "now 2!");
    type_into(&mut doc, "i", "y");
    submit(&mut doc, "an");
    assert_eq!(
        (text(&doc, "p").as_str(), text(&doc, "k").as_str()),
        ("Good job! hint", "2")
    );
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-unsupported-attribute")
    );
}

#[test]
fn a_choice_s_and_a_definition_s() {
    let mut doc = load(
        r#"<textInput name="ti" prefill="live"/><number name="n">2</number><text name="m">mine</text><text name="c">own</text>
        <setup><feedbackDefinition code="$c" text="$m"/></setup>
        <answer name="an"><choiceInput name="ci"><choice credit="1" feedbackText="$ti">a</choice><choice feedbackText="$n" feedbackCodes="$c">b</choice></choiceInput></answer>
        <p name="p">$an.feedbacks</p>"#,
    )
    .unwrap();
    for (pick, shown) in [(1.0, "live"), (2.0, "mine 2")] {
        set(&mut doc, "ci", "selectedIndex", pick);
        submit(&mut doc, "an");
        assert_eq!(text(&doc, "p"), shown);
    }
}
