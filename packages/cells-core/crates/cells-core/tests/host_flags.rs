//! The host's behavior flags, as load options: `maxNumAttempts`, a cap on
//! every answer's and every section-wide check work's submissions that
//! only lowers a limit (#2498), and `autoSubmit`, which submits an answer
//! as its response changes. The display flags are the worker's (its
//! bridge withholds what they hide); `readOnly` is `tests/read_only.rs`.

mod common;

use cells_core::api::SolutionDisplayMode;
use cells_core::testing::test_utils::dast_json;
use cells_core::{Document, LoadOptions};
use common::{set, v};

fn load_with(source: &str, options: LoadOptions) -> Document {
    let json = dast_json(source);
    Document::load(
        json.as_bytes(),
        LoadOptions {
            prune: false,
            ..options
        },
    )
    .unwrap()
    .0
}

fn capped(source: &str, cap: Option<f64>) -> Document {
    load_with(
        source,
        LoadOptions {
            max_num_attempts: cap,
            ..Default::default()
        },
    )
}

fn answer(max: &str) -> String {
    format!(
        r#"<booleanInput name="b"/>
        <answer name="a"{max}><award><when>$b</when></award></answer>"#
    )
}

#[test]
fn the_cap_limits_an_answer_with_no_limit_of_its_own() {
    let mut doc = capped(&answer(""), Some(2.0));
    assert_eq!(v(&doc, "a", "maxNumAttempts"), 2.0);
    assert_eq!(v(&doc, "a", "numAttemptsLeft"), 2.0);
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    set(&mut doc, "b", "value", 1.0);
    doc.submit(a);
    assert_eq!(v(&doc, "a", "numAttemptsLeft"), 0.0);
    assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
    // No attempt left: a third submission is refused.
    set(&mut doc, "b", "value", 0.0);
    doc.submit(a);
    assert_eq!(v(&doc, "a", "numSubmissions"), 2.0);
    assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
}

#[test]
fn the_cap_only_lowers_a_limit() {
    let doc = capped(&answer(r#" maxNumAttempts="1""#), Some(3.0));
    assert_eq!(v(&doc, "a", "maxNumAttempts"), 1.0);
    let doc = capped(&answer(r#" maxNumAttempts="5""#), Some(2.0));
    assert_eq!(v(&doc, "a", "maxNumAttempts"), 2.0);
}

#[test]
fn a_fraction_rounds_down_a_negative_cap_is_zero_and_no_number_caps_nothing() {
    assert_eq!(
        v(&capped(&answer(""), Some(2.7)), "a", "maxNumAttempts"),
        2.0
    );
    let doc = capped(&answer(""), Some(-1.0));
    assert_eq!(v(&doc, "a", "maxNumAttempts"), 0.0);
    assert_eq!(v(&doc, "a", "numAttemptsLeft"), 0.0);
    assert_eq!(
        v(
            &capped(&answer(""), Some(f64::NEG_INFINITY)),
            "a",
            "maxNumAttempts"
        ),
        0.0
    );
    for cap in [None, Some(f64::NAN), Some(f64::INFINITY)] {
        let doc = capped(&answer(""), cap);
        assert_eq!(v(&doc, "a", "maxNumAttempts"), f64::INFINITY, "{cap:?}");
    }
}

#[test]
fn an_authors_limit_that_is_no_number_does_not_defeat_the_cap() {
    // A literal that is no number is refused at load; one a reference
    // gives is NaN.
    let source = format!(
        r#"<number name="n">x</number>{}"#,
        answer(r#" maxNumAttempts="$n""#)
    );
    let doc = capped(&source, None);
    assert!(v(&doc, "a", "maxNumAttempts").is_nan());
    let doc = capped(&source, Some(2.0));
    assert_eq!(v(&doc, "a", "maxNumAttempts"), 2.0);
}

#[test]
fn the_cap_holds_on_section_wide_check_work_and_nowhere_else() {
    let source = r#"<section name="wide" sectionWideCheckWork>
            <booleanInput name="b"/><answer name="a"><award><when>$b</when></award></answer>
        </section>
        <section name="plain" maxNumAttempts="3">
            <booleanInput name="c"/><answer name="d"><award><when>$c</when></award></answer>
        </section>"#;
    let doc = capped(source, Some(1.0));
    assert_eq!(v(&doc, "wide", "maxNumAttempts"), 1.0);
    assert_eq!(v(&doc, "wide", "numAttemptsLeft"), 1.0);
    assert_eq!(v(&doc, "plain", "maxNumAttempts"), 3.0);
    assert_eq!(v(&doc, "d", "maxNumAttempts"), 1.0);
}

/// Whether a container has section-wide check work may come from a
/// reference: the cap holds while it has, and its own limit otherwise.
#[test]
fn the_cap_follows_section_wide_check_work_a_reference_turns_on() {
    let source = r#"<booleanInput name="w"/>
        <problem name="s" sectionWideCheckWork="$w" maxNumAttempts="3">
            <booleanInput name="b"/><answer name="a"><award><when>$b</when></award></answer>
        </problem>"#;
    let mut doc = capped(source, Some(1.0));
    assert_eq!(v(&doc, "s", "maxNumAttempts"), 3.0);
    set(&mut doc, "w", "value", 1.0);
    assert_eq!(v(&doc, "s", "maxNumAttempts"), 1.0);
    set(&mut doc, "w", "value", 0.0);
    assert_eq!(v(&doc, "s", "maxNumAttempts"), 3.0);
}

#[test]
fn auto_submit_submits_an_answer_as_its_response_changes() {
    let source = answer("");
    let mut doc = load_with(
        &source,
        LoadOptions {
            auto_submit: true,
            ..Default::default()
        },
    );
    assert!(doc.auto_submit());
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(v(&doc, "a", "numSubmissions"), 1.0);
    assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
    // A request that changes nothing submits nothing.
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(v(&doc, "a", "numSubmissions"), 1.0);
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(v(&doc, "a", "numSubmissions"), 2.0);
    assert_eq!(v(&doc, "a", "creditAchieved"), 0.0);

    // Without the flag, only a submission changes the credit.
    let mut doc = load_with(&source, LoadOptions::default());
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(v(&doc, "a", "numSubmissions"), 0.0);
    assert_eq!(v(&doc, "a", "creditAchieved"), 0.0);
}

/// The tag an element was written with, which the worker's bridge reads to
/// withhold feedback (`showFeedback`): a `<feedback>` is a
/// `<conditionalContent>`.
#[test]
fn a_component_keeps_the_tag_it_was_written_with() {
    let doc = cells_core::testing::test_utils::load(
        r#"<booleanInput name="b"/>
        <feedback name="f" condition="$b"><p>yes</p></feedback>
        <conditionalContent name="c"><case condition="$b"><p>yes</p></case></conditionalContent>"#,
    )
    .unwrap();
    let f = doc.resolve_path("f").unwrap();
    let c = doc.resolve_path("c").unwrap();
    assert_eq!(doc.component_type(f), doc.component_type(c));
    assert_eq!(doc.written_tag(f), Some("feedback"));
    assert_eq!(doc.written_tag(c), Some("conditionalContent"));
}

/// An answer a submission's follow-up already submitted is not submitted
/// again: `a1`'s credit sets `c`, which changes `a2`'s response once more,
/// so `a2` is submitted inside `a1`'s submission, with both inputs set.
#[test]
fn auto_submit_submits_an_answer_once_when_a_follow_up_changes_it() {
    let source = r#"<booleanInput name="b"/><booleanInput name="c"/>
        <answer name="a1"><award><when>$b</when></award></answer>
        <answer name="a2"><award><when>$b and $c</when></award></answer>
        <updateValue target="$c" newValue="true" type="boolean" triggerWhen="$a1.creditAchieved=1"/>"#;
    let mut doc = load_with(
        source,
        LoadOptions {
            auto_submit: true,
            ..Default::default()
        },
    );
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(v(&doc, "c", "value"), 1.0);
    assert_eq!(v(&doc, "a1", "numSubmissions"), 1.0);
    assert_eq!(v(&doc, "a2", "numSubmissions"), 1.0);
    assert_eq!(v(&doc, "a2", "creditAchieved"), 1.0);
}

/// A submission whose follow-up asks for more than the core builds is
/// refused, and the tick that submitted it says where, as the
/// submission's own tick would (#3042).
#[test]
fn auto_submit_reports_a_failed_rebuild_of_its_submission() {
    let source = r#"<booleanInput name="b"/>
        <numberInput name="n" value="2"><label>n</label></numberInput>
        <repeatForSequence length="$n" maxNumber="1e9">
          <repeatForSequence length="$n" maxNumber="1e9"><number>1</number></repeatForSequence>
        </repeatForSequence>
        <answer name="a"><award><when>$b</when></award></answer>
        <updateValue target="$n" newValue="3000" type="number" triggerWhen="$a.creditAchieved=1"/>"#;
    let mut doc = load_with(
        source,
        LoadOptions {
            auto_submit: true,
            ..Default::default()
        },
    );
    let tick = set(&mut doc, "b", "value", 1.0);
    assert_eq!(v(&doc, "a", "numSubmissions"), 1.0);
    assert!(tick.rebuild_error.is_some());
    let failure = tick.refused_rebuild().expect("a diagnostic");
    assert_eq!(failure.code, "cells-too-large");
    let n = doc.resolve_path("n").unwrap();
    assert_eq!(failure.node, Some(doc.components.dast_node[n.index()]));
    assert_eq!(v(&doc, "n", "value"), 2.0);
}

/// A submission whose follow-up changes its own answer's response submits
/// it again, within the submission: the submissions nested in one are at
/// most the follow-ups one act runs (64), not a recursion without end.
#[test]
fn auto_submit_stops_a_submission_that_changes_its_own_response() {
    let source = r#"<numberInput name="x"><label>x</label></numberInput>
        <answer name="a"><award><when>$x > 1000</when></award></answer>
        <updateValue target="$x" newValue="$x+1" type="number" triggerWhen="$a.justSubmitted"/>"#;
    let mut doc = load_with(
        source,
        LoadOptions {
            auto_submit: true,
            ..Default::default()
        },
    );
    set(&mut doc, "x", "value", 1.0);
    // The tick's own submission, and 64 nested in it.
    assert_eq!(v(&doc, "a", "numSubmissions"), 65.0);
    // The last submission's follow-up changed x, and it stays unsubmitted.
    assert_eq!(v(&doc, "x", "value"), 66.0);
    assert_eq!(v(&doc, "a", "justSubmitted"), 0.0);
    // The count starts again at the next tick: the next change gets as many.
    set(&mut doc, "x", "value", 1.0);
    assert_eq!(v(&doc, "a", "numSubmissions"), 130.0);
}

/// The bound counts only nested submissions: one change that reaches more
/// answers than that submits every one of them.
#[test]
fn auto_submit_submits_every_answer_one_change_reaches() {
    let mut source = String::from(r#"<numberInput name="x"><label>x</label></numberInput>"#);
    for i in 0..100 {
        source.push_str(&format!(
            r#"<answer name="a{i}"><award><when>$x = {i}</when></award></answer>"#
        ));
    }
    let mut doc = load_with(
        &source,
        LoadOptions {
            auto_submit: true,
            ..Default::default()
        },
    );
    set(&mut doc, "x", "value", 99.0);
    for i in 0..100 {
        assert_eq!(v(&doc, &format!("a{i}"), "numSubmissions"), 1.0, "a{i}");
    }
    assert_eq!(v(&doc, "a99", "creditAchieved"), 1.0);
}

/// A `<pretzel>` is under the cap, as an answer is: its attempts left
/// count down from the cap, and none is left after that many.
#[test]
fn the_cap_limits_a_pretzel() {
    let src = r#"<pretzel name="p">
  <problem><statement>1+1</statement><givenAnswer>2</givenAnswer></problem>
  <problem><statement>2+2</statement><givenAnswer>4</givenAnswer></problem>
</pretzel>"#;
    let doc = capped(src, Some(2.0));
    assert_eq!(v(&doc, "p", "maxNumAttempts"), 2.0);
    assert_eq!(v(&doc, "p", "numAttemptsLeft"), 2.0);
    let doc = capped(
        &src.replace(r#"name="p""#, r#"name="p" maxNumAttempts="1""#),
        Some(3.0),
    );
    assert_eq!(v(&doc, "p", "maxNumAttempts"), 1.0);
    let doc = capped(src, None);
    assert_eq!(v(&doc, "p", "maxNumAttempts"), f64::INFINITY);
}

/// Under the cap, a write to a limit written as a number is saved, and a
/// reload keeps it, held under the cap (#3786).
#[test]
fn a_write_to_a_capped_literal_limit_survives_a_reload() {
    let src = r#"<answer name="a" maxNumAttempts="1">x</answer>
        <updateValue name="uv" target="$a.maxNumAttempts" newValue="5"/>"#;
    let mut doc = capped(src, Some(2.0));
    assert_eq!(v(&doc, "a", "maxNumAttempts"), 1.0);
    let uv = doc.resolve_path("uv").unwrap();
    let _ = doc.trigger(uv);
    assert_eq!(v(&doc, "a", "maxNumAttempts"), 2.0);
    assert_eq!(v(&doc, "a", "numAttemptsLeft"), 2.0);
    let saved = doc.save_state();
    let mut fresh = capped(src, Some(2.0));
    fresh.restore_state(&saved).unwrap();
    assert_eq!(v(&fresh, "a", "maxNumAttempts"), 2.0, "{saved}");
    assert_eq!(v(&fresh, "a", "numAttemptsLeft"), 2.0);
}

/// Every solution is open under `displayed`, and none under `none`: its
/// `open` says so, an extend's and one in an iteration too, and nothing
/// changes it (solution.display-mode, #4529). What the reader opened is
/// kept for a host that goes back to the button.
#[test]
fn the_display_mode_fixes_whether_a_solution_is_open() {
    let source = r#"<solution name="s"><p>A</p></solution><solution name="x" extend="$s"/>
        <repeatForSequence name="r" length="2"><solution name="s"><p>B</p></solution></repeatForSequence>
        <text name="t">$s.open $x.open $r[2].s.open</text>
        <updateValue name="u" target="$s.open" newValue="!$s.open" type="boolean"/>"#;
    let shown = |doc: &Document| doc.text_value(doc.cell("t", "value").unwrap());
    let load = |mode| {
        load_with(
            source,
            LoadOptions {
                solution_display_mode: mode,
                ..Default::default()
            },
        )
    };
    let mut doc = load(SolutionDisplayMode::Button);
    assert_eq!(shown(&doc), "false false false");
    set(&mut doc, "x", "open", 1.0);
    assert_eq!(shown(&doc), "false true false");
    let mut saved = doc.save_state();
    for (mode, open) in [
        (SolutionDisplayMode::Displayed, "true true true"),
        (SolutionDisplayMode::None, "false false false"),
    ] {
        let mut doc = load(mode);
        assert_eq!(shown(&doc), open);
        assert_eq!(doc.diagnostics().len(), 0, "{:?}", doc.diagnostics());
        doc.restore_state(&saved).unwrap();
        assert_eq!(shown(&doc), open);
        let u = doc.resolve_path("u").unwrap();
        doc.act(u, "updateValue", &[]);
        assert_eq!(shown(&doc), open);
        saved = doc.save_state();
    }
    let mut doc = load(SolutionDisplayMode::Button);
    doc.restore_state(&saved).unwrap();
    assert_eq!(shown(&doc), "false true false");
}
