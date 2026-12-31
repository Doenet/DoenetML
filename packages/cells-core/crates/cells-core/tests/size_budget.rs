//! A document is no larger than the core builds (#3037): a repeat of many
//! iterations is refused with `cells-too-large`, never stamped until memory
//! runs out. Counts the source fixes are bounded by the compile's check,
//! which boxes the repeat at load; a count a student changes is checked by
//! the rebuild, which is refused and leaves the document as it was.

mod common;
use common::{set, v};

use std::time::{Duration, Instant};

use cells_core::Document;
use cells_core::testing::test_utils::load;

/// The diagnostics of `doc` with code `code`: their messages.
fn messages(doc: &Document, code: &str) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == code)
        .map(|d| d.message.clone())
        .collect()
}

/// `src` loaded, and how long the load took.
fn timed_load(src: &str) -> (Document, Duration) {
    let start = Instant::now();
    let doc = load(src).unwrap();
    (doc, start.elapsed())
}

#[test]
fn nested_repeats_of_3000_are_refused_at_load() {
    let (doc, took) = timed_load(
        r#"<number name="before">1</number>
<repeatForSequence name="a" length="3000">
  <repeatForSequence name="b" length="3000"><number>1</number></repeatForSequence>
</repeatForSequence>
<number name="after">2</number>"#,
    );
    assert!(took < Duration::from_secs(1), "{took:?}");
    let too_large = messages(&doc, "cells-too-large");
    assert_eq!(too_large.len(), 1, "{:?}", doc.diagnostics());
    // The outer repeat, which takes the document past the budget, is
    // named and boxed; the rest of the document loads.
    assert!(
        too_large[0].contains(r#"<repeatForSequence name="a"> with 3000 iterations"#),
        "{too_large:?}"
    );
    let d = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "cells-too-large")
        .unwrap();
    assert!(d.node.is_some(), "located");
    assert_eq!(v(&doc, "before", "value"), 1.0);
    assert_eq!(v(&doc, "after", "value"), 2.0);
}

#[test]
fn a_repeat_of_a_billion_is_refused_at_load() {
    for body in ["<number>1</number>", ""] {
        let (doc, took) = timed_load(&format!(
            r#"<repeatForSequence name="a" length="1e9" maxNumber="1e9">{body}</repeatForSequence>"#
        ));
        assert!(took < Duration::from_secs(1), "{took:?}");
        assert_eq!(messages(&doc, "cells-too-large").len(), 1, "{body:?}");
    }
}

#[test]
fn a_repeat_within_the_budget_loads() {
    let doc = load(
        r#"<repeatForSequence name="a" length="100">
  <repeatForSequence name="b" length="100"><number>1</number></repeatForSequence>
</repeatForSequence>
<number name="n">3</number>"#,
    )
    .unwrap();
    assert!(messages(&doc, "cells-too-large").is_empty());
    assert_eq!(v(&doc, "n", "value"), 3.0);
}

// A count a student sets is not the source's, so the compile cannot bound
// it: the rebuild at that count is refused, the request dropped, and the
// document stays as it was, ready for a count that fits.
#[test]
fn a_count_a_student_sets_past_the_budget_is_refused() {
    let mut doc = load(
        r#"<numberInput name="n" value="2"><label>n</label></numberInput>
<repeatForSequence name="a" length="$n" maxNumber="1e9">
  <repeatForSequence name="b" length="$n" maxNumber="1e9"><number>1</number></repeatForSequence>
</repeatForSequence>"#,
    )
    .unwrap();
    assert!(messages(&doc, "cells-too-large").is_empty());
    let tick = set(&mut doc, "n", "value", 3000.0);
    assert!(!tick.rebuilt);
    let error = tick
        .rebuild_error
        .as_deref()
        .expect("the rebuild is refused");
    assert!(error.contains("makes the document larger"), "{error}");
    // A warning a renderer shows at the input whose change was refused
    // (#3042), not only a string.
    let failure = tick.refused_rebuild().expect("a diagnostic");
    assert_eq!(failure.reason, cells_core::RefusalReason::TooLarge);
    assert_eq!(failure.code, "cells-too-large");
    // Its catalog entry says that nothing changed, not that the document as
    // written is too large.
    let reason = failure.args.iter().map(|(k, v)| (*k, v.to_string()));
    assert_eq!(
        reason.collect::<Vec<_>>(),
        [("reason", "change".to_string())]
    );
    assert!(
        failure.message.starts_with("A change was refused"),
        "{}",
        failure.message
    );
    let n = doc.resolve_path("n").unwrap();
    assert_eq!(failure.node, Some(doc.components.dast_node[n.index()]));
    assert_eq!(v(&doc, "n", "value"), 2.0, "the request is dropped");
    let tick = set(&mut doc, "n", "value", 3.0);
    assert!(tick.rebuilt && tick.rebuild_error.is_none() && tick.rebuild_error.is_none());
    assert_eq!(v(&doc, "n", "value"), 3.0);
}

// A count a follow-up sets (an `<updateValue triggerWhen>`) is refused as
// a student's is, and its tick says where, as its own would (#3042).
#[test]
fn a_count_a_follow_up_sets_past_the_budget_is_refused_at_the_input() {
    let mut doc = load(
        r#"<booleanInput name="go"/>
<numberInput name="n" value="2"><label>n</label></numberInput>
<repeatForSequence name="a" length="$n" maxNumber="1e9">
  <repeatForSequence name="b" length="$n" maxNumber="1e9"><number>1</number></repeatForSequence>
</repeatForSequence>
<updateValue target="$n" newValue="3000" type="number" triggerWhen="$go"/>"#,
    )
    .unwrap();
    let tick = set(&mut doc, "go", "value", 1.0);
    assert!(
        tick.rebuild_error.is_some(),
        "the follow-up's rebuild is refused"
    );
    let failure = tick.refused_rebuild().expect("a diagnostic");
    assert_eq!(failure.code, "cells-too-large");
    let n = doc.resolve_path("n").unwrap();
    assert_eq!(failure.node, Some(doc.components.dast_node[n.index()]));
    assert_eq!(v(&doc, "n", "value"), 2.0, "the write is dropped");
}

// Counting a selection's variants stops once the count is out of range,
// not after a billion factors.
#[test]
fn a_selection_of_a_billion_is_counted_quickly() {
    let (_, took) = timed_load(r#"<selectFromSequence name="s" length="1e9" numToSelect="1e9"/>"#);
    assert!(took < Duration::from_secs(1), "{took:?}");
}

/// A count too large at load that the source doesn't fix (typed, or an
/// input's prefill) is an error at its tag alone: the rest of the document
/// loads, where all of it was refused.
#[test]
fn a_count_from_an_input_too_large_at_load_boxes_its_tag() {
    for (body, errors) in [
        (r#"<sequence length="$n"/>"#, 1),
        (
            r#"<repeatForSequence length="$n"><p>a</p></repeatForSequence>"#,
            1,
        ),
        (
            r#"<sequence length="$n"/><math>1</math><sequence length="$n"/>"#,
            2,
        ),
        // A copy's own has no tag: the copy is the error.
        (
            r#"<group name="g"><repeat for="1 2"><sequence length="$n"/></repeat></group><group copy="$g"/>"#,
            1,
        ),
        (r#"<matrixInput numRows="$n" numColumns="$n"/>"#, 1),
    ] {
        let (doc, took) = timed_load(&format!(
            r#"<mathInput name="n" prefill="10^9"/><number name="after">2</number>{body}"#
        ));
        assert!(took < Duration::from_secs(30), "{body}: {took:?}");
        assert_eq!(messages(&doc, "cells-too-large").len(), errors, "{body}");
        assert!(doc.diagnostics().iter().all(|d| d.node.is_some()), "{body}");
        assert_eq!(v(&doc, "after", "value"), 2.0, "{body}");
    }
}

/// A `<matrixInput>` grown past the boxes its value is read from keeps its
/// size, and the change is refused; it had no value, in silence.
#[test]
fn a_matrix_input_grown_past_its_boxes_keeps_its_size() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><matrixInput name="m" numRows="$n" numColumns="13" defaultEntry="1"/>
           <math name="v">$m</math>"#,
    )
    .unwrap();
    let before = common::text(&doc, "v");
    assert!(before.contains('1'), "{before}");
    let out = common::set_unchecked(&mut doc, "n", "value", 20.0);
    let said = out.refused_rebuild().expect("the change is refused");
    assert_eq!(said.code, "cells-too-large");
    assert!(said.message.contains("260 boxes"), "{}", said.message);
    assert_eq!(common::text(&doc, "v"), before);
    set(&mut doc, "n", "value", 19.0);
    assert_eq!(v(&doc, "m", "numRows"), 19.0);
    assert!(common::text(&doc, "v").len() > before.len());
}
