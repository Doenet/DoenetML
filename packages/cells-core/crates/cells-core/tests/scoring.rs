//! Credit and section numbers where the core's machinery shows: a case
//! that flips is an ordinary tick, many answers combine through a tree of
//! means, and what `Document::section_title` composes. What a section, a
//! problem and the document score and number is in their specs
//! (`components/containers/section.spec.rs`, `document.spec.rs`).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_error};
use common::{close, set, type_into};

/// Type into `input` and submit `answer`.
fn answer(doc: &mut Document, input: &str, answer: &str, s: &str) {
    type_into(doc, input, s);
    let a = doc.resolve_path(answer).unwrap();
    doc.submit(a);
}

fn doc_credit(doc: &Document) -> f64 {
    doc.cells[doc.comp_cells(doc.root)[0].index()]
}

macro_rules! assert_credit {
    ($a:expr, $b:expr) => {
        let (a, b): (f64, f64) = ($a, $b);
        assert!(close(a, b), "expected credit {b}, got {a}");
    };
}

/// A case that flips changes credit and numbers on an ordinary tick, with
/// no rebuild.
#[test]
fn a_case_that_flips_is_no_rebuild() {
    // The paginator test's problem 1, in the section's spec.
    let mut doc = load(
        r#"
<numberInput name="n" value="1"/>
<problem name="pr">
  <conditionalContent name="cc">
    <case condition="$n = 1"><mathInput name="mx"/><answer name="ax" response="$mx">x</answer></case>
    <case condition="$n = 2"><mathInput name="my"/><answer name="ay" response="$my">y</answer></case>
  </conditionalContent>
  <conditionalContent condition="$n = 1"><mathInput name="m2x"/><answer name="a2x" response="$m2x">2x</answer></conditionalContent>
  <conditionalContent condition="$n = 2"><mathInput name="m2y"/><answer name="a2y" response="$m2y">2y</answer></conditionalContent>
</problem>
"#,
    )
    .unwrap();
    answer(&mut doc, "mx", "pr.cc.ax", "x");
    let tick = set(&mut doc, "n", "value", 2.0);
    assert!(!tick.rebuilt, "a flip changes credit on an ordinary tick");
    // Sections in the cases, also in the section's spec.
    let mut doc = load(
        r#"
<numberInput name="n" value="1"/>
<section name="intro"/>
<conditionalContent name="cc">
  <case condition="$n = 1"><section name="one"/></case>
  <case condition="$n = 2"><section name="two"/><section name="three"/></case>
</conditionalContent>
<group><section name="last"><subsection name="sub"/></section></group>
"#,
    )
    .unwrap();
    let tick = set(&mut doc, "n", "value", 2.0);
    assert!(!tick.rebuilt, "a flip changes numbers on an ordinary tick");
}

#[test]
fn many_answers_combine_through_a_tree_of_means() {
    // More than one `WeightedMean` holds: 70 answers, the last 7 of weight 2.
    let mut src = String::from(r#"<numberInput name="k" value="0"/>"#);
    for i in 1..=70 {
        let w = if i > 63 { r#" weight="2""# } else { "" };
        src.push_str(&format!(
            r#"<mathInput name="m{i}"/><answer name="a{i}" response="$m{i}"{w}>{i}</answer>"#
        ));
    }
    let mut doc = load(&src).unwrap();
    assert_credit!(doc_credit(&doc), 0.0);
    answer(&mut doc, "m1", "a1", "1");
    answer(&mut doc, "m70", "a70", "70");
    assert_credit!(doc_credit(&doc), 3.0 / 77.0);
}

/// A proof takes no number, nor a place among the divisions, and so no
/// title the document composes.
#[test]
fn a_proof_has_no_composed_title() {
    let doc = load(
        r#"<section name="s"><theorem name="e"/><proof name="pf"><p>Clear.</p></proof></section>"#,
    )
    .unwrap();
    assert_eq!(doc.section_title(doc.resolve_path("pf").unwrap()), None);
}

#[test]
fn section_flags_must_be_literals() {
    let (code, m) = load_error(r#"<booleanInput name="b"/><section aggregateScores="$b"/>"#);
    assert!(
        code == "cells-unsupported" && m.contains("aggregateScores"),
        "{code} {m}"
    );
}

/// A section with nothing to score has full credit but no progress, so
/// its heading is drawn not started, as the current core draws it (the
/// viewer's row 2); a cascade step holding nothing scored is still
/// complete once reached.
#[test]
fn a_section_with_nothing_to_score_has_no_progress() {
    let doc = cells_core::testing::test_utils::load_unpruned(
        r#"<section name="s" collapsible><title>T</title><p>Text</p></section>
        <section name="t" aggregateScores><title>U</title><p>Text</p></section>
        <section name="u"><answer name="a">1</answer></section>"#,
    )
    .unwrap();
    for name in ["s", "t"] {
        assert_eq!(
            doc.value(name, "creditAchievedForProgress"),
            Some(0.0),
            "{name}"
        );
        assert_eq!(doc.value(name, "creditAchieved"), Some(1.0), "{name}");
    }
    assert_eq!(doc.value("u", "creditAchievedForProgress"), Some(0.0));
    let doc = cells_core::testing::test_utils::load_unpruned(
        r#"<cascade name="c"><section><p>Read this.</p></section><section><answer>1</answer></section></cascade>"#,
    )
    .unwrap();
    assert_eq!(doc.value("c", "numCompleted"), Some(1.0));
}
