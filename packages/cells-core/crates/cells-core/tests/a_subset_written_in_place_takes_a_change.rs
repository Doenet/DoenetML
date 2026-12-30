//! A subset written in place, or with a reference in it, takes the subset
//! typed or written by a button, kept through a reload; what is no subset
//! is refused, and an input cleared makes it a blank (#5493).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn typ(doc: &mut Document, name: &str, v: &str) {
    let c = doc.resolve_path(name).unwrap();
    let h = doc.parse_math(v).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

fn p(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

fn reloaded(doc: &Document, src: &str) -> Document {
    let saved = doc.save_state();
    let mut doc = load(src).unwrap();
    doc.restore_state(&saved).unwrap();
    doc
}

#[test]
fn a_subset_written_in_place_or_with_a_reference_takes_a_change() {
    let src = r#"<mathInput name="m" prefill="1"/>
    <p name="p"><subsetOfReals name="a">(0,1)</subsetOfReals> | <subsetOfReals name="b">($m,5)</subsetOfReals> | $m</p>
    <mathInput name="ia" bindValueTo="$a"/><mathInput name="ib" bindValueTo="$b"/><updateValue name="u" target="$a" newValue="(6,7)"/>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(p(&doc), "(0, 1) | (1, 5) | 1");
    typ(&mut doc, "ia", "(2,3)");
    assert_eq!(p(&doc), "(2, 3) | (1, 5) | 1");
    typ(&mut doc, "ib", "(3,5)");
    assert_eq!(p(&doc), "(2, 3) | (3, 5) | 3");
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(p(&doc), "(6, 7) | (3, 5) | 3");
    assert_eq!(p(&reloaded(&doc, src)), "(6, 7) | (3, 5) | 3");
}

#[test]
fn what_is_no_subset_is_refused_and_a_cleared_input_blanks_it() {
    let src = r#"<p name="p"><subsetOfReals name="a">(0,1)</subsetOfReals></p><mathInput name="i" bindValueTo="$a"/><mathInput name="j" bindValueTo="$a.value"/>"#;
    let mut doc = load(src).unwrap();
    for (input, v, shows) in [
        ("i", "x", "(0, 1)"),
        ("i", "(2,3)", "(2, 3)"),
        ("j", "q+1", "(2, 3)"),
        ("i", "x >= 3", "[3, ∞)"),
        ("i", "", "＿"),
    ] {
        typ(&mut doc, input, v);
        assert_eq!(p(&doc), shows, "after {v:?}");
    }
    assert_eq!(p(&reloaded(&doc, src)), "＿");
}

#[test]
fn one_written_in_latex_takes_a_change() {
    let src = r#"<p name="p"><subsetOfReals name="a" format="latex">(4,5) \cup (6,7)</subsetOfReals></p><mathInput name="i" bindValueTo="$a"/>"#;
    let mut doc = load(src).unwrap();
    assert!(
        doc.diagnostics().iter().all(|d| d.code != "cells-bad-math"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(p(&doc), "(4, 5) ∪ (6, 7)");
    typ(&mut doc, "i", "(1,2)");
    assert_eq!(p(&doc), "(1, 2)");
}
