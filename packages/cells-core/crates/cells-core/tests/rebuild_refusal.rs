//! A change that asks a rebuild past the size budget is refused (#3042):
//! the tick says so in its refusals, once, at the input whose change was
//! refused, and nothing of it enters the tree or the document (ADR 0013,
//! step D: no message appears and disappears as values change). The input
//! is the instance that was changed, so in a repeat it is that
//! iteration's input, not the first one written from the same source.

mod common;
use common::set;

use cells_core::testing::test_utils::load;
use cells_core::{Document, RefusalReason, TickOutcome};

/// Nested repeats whose length `$n` reads: past the size budget at 3000.
fn grows(n: &str) -> String {
    format!(
        r#"<repeatForSequence length="{n}" maxNumber="1e9"><repeatForSequence length="{n}" maxNumber="1e9"><number>1</number></repeatForSequence></repeatForSequence>"#
    )
}

/// The tick's one refusal, which must be for its size, at `path`'s
/// component.
fn refused_at(doc: &Document, tick: &TickOutcome, path: &str) {
    assert_eq!(tick.refusals.len(), 1, "{tick:?}");
    let r = &tick.refusals[0];
    assert_eq!(r.reason, RefusalReason::TooLarge);
    assert_eq!(r.code, "cells-too-large");
    assert!(
        r.message.starts_with("A change was refused"),
        "{}",
        r.message
    );
    assert_eq!(r.component, doc.resolve_path(path), "{path}");
    assert!(tick.failure.is_none());
}

#[test]
fn at_the_top_level_it_is_at_the_input() {
    let src = format!(
        r#"<numberInput name="n" value="2"><label>n</label></numberInput>{}"#,
        grows("$n")
    );
    let mut doc = load(&src).unwrap();
    let diagnostics = doc.diagnostics().to_vec();
    let tick = set(&mut doc, "n", "value", 3000.0);
    refused_at(&doc, &tick, "n");
    // It is not kept: the document's diagnostics are the load's.
    assert_eq!(doc.diagnostics(), diagnostics.as_slice());
    // A tick that rebuilds refuses nothing.
    let tick = set(&mut doc, "n", "value", 3.0);
    assert!(tick.rebuilt);
    assert!(tick.refusals.is_empty(), "{tick:?}");
}

#[test]
fn in_a_repeat_it_is_at_the_iteration_whose_input_changed() {
    let src = format!(
        r#"<repeatForSequence name="r" length="3"><numberInput name="k" value="1"><label>k</label></numberInput>{}</repeatForSequence>"#,
        grows("$k")
    );
    let mut doc = load(&src).unwrap();
    let tick = set(&mut doc, "r[2].k", "value", 3000.0);
    refused_at(&doc, &tick, "r[2].k");
    assert_ne!(tick.refusals[0].component, doc.resolve_path("r[1].k"));
}

#[test]
fn in_a_graph_it_is_at_the_point() {
    let src = format!(
        r#"<graph name="g"><point name="P">(2, 0)</point></graph>{}"#,
        grows("$P.x")
    );
    let mut doc = load(&src).unwrap();
    let tick = set(&mut doc, "P", "x", 3000.0);
    refused_at(&doc, &tick, "P");
}

#[test]
fn an_input_not_shown_is_named_all_the_same() {
    let src = format!(
        r#"<p name="p" hide><numberInput name="n" value="2"><label>n</label></numberInput></p>{}"#,
        grows("$n")
    );
    let mut doc = load(&src).unwrap();
    let tick = set(&mut doc, "n", "value", 3000.0);
    refused_at(&doc, &tick, "n");
}
