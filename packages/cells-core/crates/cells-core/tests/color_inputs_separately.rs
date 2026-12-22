//! An answer that colors its inputs separately (`colorInputsSeparately`,
//! ADR 0077, Migration 2026-12-03): each input's own credit.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_error, load_unpruned};
use common::type_into;

/// Each input's own credit under an answer that colors its inputs
/// separately (`colorInputsSeparately`, ADR 0077): the most the credited
/// awards reading it earn over the most they give; NaN (the answer's
/// credit shows) for an input no award reads.
#[test]
fn an_answer_colors_its_inputs_separately() {
    let mut doc = load(
        r#"<mathInput name="mi1" forAnswer="$ans"/>
    <mathInput name="mi2" forAnswer="$ans"/>
    <mathInput name="mi3" forAnswer="$ans"/>
    <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
      <award credit="0.4"><when>$mi1 = x</when></award>
      <award credit="0.2"><when>$mi1 = x^2</when></award>
      <award credit="0.6"><when>$mi2 = y</when></award>
      <award credit="0"><when>$mi1 = z</when></award>
    </answer>
    <answer name="plain"><award><when>$mi1 = x</when></award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("ans").unwrap();
    let own = |doc: &Document, input: &str| {
        let i = doc.resolve_path(input).unwrap();
        assert_eq!(doc.input_answer(i), Some(a));
        doc.cells[doc.answer_input_credit(a, i).unwrap().index()]
    };
    let submit = |doc: &mut Document, m1: &str, m2: &str| {
        type_into(doc, "mi1", m1);
        type_into(doc, "mi2", m2);
        doc.submit(a);
        (
            doc.value("ans", "credit").unwrap(),
            own(doc, "mi1"),
            own(doc, "mi2"),
        )
    };
    let close = |(c, m1, m2): (f64, f64, f64), want: (f64, f64, f64)| {
        assert!(
            (c - want.0).abs() < 1e-12
                && (m1 - want.1).abs() < 1e-12
                && (m2 - want.2).abs() < 1e-12,
            "{:?} != {want:?}",
            (c, m1, m2)
        );
    };
    close(submit(&mut doc, "x", "y"), (1.0, 1.0, 1.0));
    close(submit(&mut doc, "x^2", "y"), (0.8, 0.5, 1.0));
    close(submit(&mut doc, "z", "y"), (0.6, 0.0, 1.0));
    close(submit(&mut doc, "a", "b"), (0.0, 0.0, 0.0));
    // No award reads it: the answer's credit shows.
    assert!(own(&doc, "mi3").is_nan());
    // An answer that does not color separately has no per-input credit.
    let plain = doc.resolve_path("plain").unwrap();
    let mi1 = doc.resolve_path("mi1").unwrap();
    assert!(doc.cells[doc.answer_input_credit(plain, mi1).unwrap().index()].is_nan());
    let unpruned = load_unpruned(r#"<answer name="a" colorInputsSeparately>x</answer>"#).unwrap();
    assert_eq!(unpruned.value("a", "colorInputsSeparately"), Some(1.0));
    let (code, m) = load_error(
        r#"<mathInput name="m"/><answer colorInputsSeparately="$m"><award><when>$m = x</when></award></answer>"#,
    );
    assert!(
        code == "cells-unsupported" && m.contains("colorInputsSeparately"),
        "{m}"
    );
}
