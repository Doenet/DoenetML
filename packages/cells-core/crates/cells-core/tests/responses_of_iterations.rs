//! `$a.currentResponses` and `$a.submittedResponses`, bare, of an answer
//! whose inputs are in a `<repeat>` of a written count: each iteration's
//! responses joined, iteration by iteration (ANSWERS-1.2, #3680). Of a
//! count only the run knows, still refused.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn type_math(doc: &mut Document, path: &str, v: &str) {
    let mi = doc.resolve_path(path).unwrap();
    let h = doc.parse_math_latex_for(mi, v).unwrap();
    doc.act(mi, "updateImmediateValue", &[h]);
    doc.act(mi, "updateValue", &[]);
}

fn run(d: &str) -> Vec<String> {
    let mut doc = load(d).unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
    let mut shown = vec![common::text(&doc, "p")];
    type_math(&mut doc, "r[1].mi", "1");
    type_math(&mut doc, "r[2].mi", "2");
    shown.push(common::text(&doc, "p"));
    let a = doc.resolve_path("ans").unwrap();
    doc.act(a, "submitAnswer", &[]);
    shown.push(common::text(&doc, "p"));
    let mut reloaded = load(d).unwrap();
    reloaded.restore_state(&doc.save_state()).unwrap();
    shown.push(common::text(&reloaded, "p"));
    shown
}

#[test]
fn the_responses_of_a_repeat_in_the_answer_are_joined() {
    assert_eq!(
        run(
            r#"<answer name="ans"><repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat><award><when>$r[1].mi = 1 and $r[2].mi = 2</when></award></answer><p name="p">$ans.currentResponses|$ans.submittedResponses|$ans.creditAchieved</p>"#
        ),
        ["＿, ＿||0", "1, 2||0", "1, 2|1, 2|1", "1, 2|1, 2|1"]
    );
}

#[test]
fn a_boolean_among_them_is_true_or_false() {
    assert_eq!(
        run(
            r#"<answer name="ans"><repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/><booleanInput name="b"/></repeat><award><when>$r[1].mi = 1 and $r[2].mi = 2</when></award></answer><p name="p">$ans.currentResponses|$ans.submittedResponses</p>"#
        )[2],
        "1, false, 2, false|1, false, 2, false"
    );
}

#[test]
fn those_a_consider_as_responses_names_are_its_responses() {
    assert_eq!(
        run(
            r#"<answer name="ans"><repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat><considerAsResponses>$r[1].mi $r[2].mi</considerAsResponses><award><when>$r[1].mi = 1 and $r[2].mi = 2</when></award></answer><p name="p">$ans.currentResponses|$ans.submittedResponses|$ans.creditAchieved</p>"#
        ),
        ["＿, ＿||0", "1, 2||0", "1, 2|1, 2|1", "1, 2|1, 2|1"]
    );
}

#[test]
fn of_a_count_only_the_run_knows_they_are_refused() {
    let doc = load(
        r#"<mathInput name="n" prefill="2"/><answer name="ans"><repeatForSequence name="r" length="$n"><mathInput name="mi"/></repeatForSequence><award><when>$r[1].mi = 1</when></award></answer><p name="p">$ans.currentResponses</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported")
    );
}
