//! A literal `splitSymbols="false"` on a `<mathInput>` or an `<answer>`
//! (ADR 0098): what a student types keeps its multi-letter symbols whole,
//! and so does the math an answer compares it with.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use cells_core::{Document, Request};

/// Type `s` into the first input of answer `name` and submit it.
fn submit(doc: &mut Document, name: &str, s: &str) -> f64 {
    let a = doc.resolve_path(name).unwrap();
    let input = doc.answer_inputs(a)[0];
    let value = doc.parse_math_for(input, s).unwrap();
    let cell = doc.prop_cells(input, "expr").unwrap()[0];
    doc.request(&[Request { cell, value }]);
    doc.submit(a);
    assert_eq!(reference::check(doc), None);
    doc.value(name, "creditAchieved").unwrap()
}

#[test]
fn an_answer_that_keeps_symbols_whole_reads_its_content_and_its_input_so() {
    let mut doc = load(
        r#"<answer name="whole" splitSymbols="false">xyz</answer>
           <answer name="split">xyz</answer>
           <answer name="award" splitSymbols="false"><award>xyz</award></answer>"#,
    )
    .unwrap();
    assert_eq!(submit(&mut doc, "whole", "xyz"), 1.0);
    assert_eq!(submit(&mut doc, "whole", "x y z"), 0.0);
    assert_eq!(submit(&mut doc, "split", "xyz"), 1.0);
    assert_eq!(submit(&mut doc, "split", "x y z"), 1.0);
    assert_eq!(submit(&mut doc, "award", "xyz"), 1.0);
    assert_eq!(submit(&mut doc, "award", "x y z"), 0.0);
}

#[test]
fn a_math_input_that_keeps_symbols_whole() {
    let mut doc = load(
        r#"<mathInput name="mins" splitSymbols="false"/><mathInput name="mis"/>
           <p name="pn">$mins</p><p name="ps">$mis</p>"#,
    )
    .unwrap();
    for name in ["mins", "mis"] {
        let input = doc.resolve_path(name).unwrap();
        let value = doc.parse_math_for(input, "xy").unwrap();
        let cell = doc.prop_cells(input, "expr").unwrap()[0];
        doc.request(&[Request { cell, value }]);
    }
    let text = |doc: &Document, p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert_eq!(text(&doc, "pn"), "xy");
    assert_eq!(text(&doc, "ps"), "x y");
}

#[test]
fn split_symbols_written_with_a_reference_is_refused() {
    for src in [
        r#"<booleanInput name="b"/><mathInput name="mi" splitSymbols="$b"/>"#,
        r#"<booleanInput name="b"/><answer name="a" splitSymbols="$b">xyz</answer>"#,
    ] {
        let (code, message) = load_error(src);
        assert_eq!(code, "cells-unsupported", "{src}");
        assert!(message.contains("splitSymbols"), "{src}: {message}");
    }
}
