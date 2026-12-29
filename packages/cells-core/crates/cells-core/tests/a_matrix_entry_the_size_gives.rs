//! An entry of a matrix that its size alone gives, filled with its
//! `defaultEntry`, takes a change bound to it, and a reload keeps it
//! (SAVING-2.1, #5363); the entries not changed keep following.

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
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    fresh
}

#[test]
fn an_entry_the_size_gives_takes_a_change_kept_through_a_reload() {
    let src = r#"<setup><matrix name="A" numRows="2" numColumns="2"/><matrix name="E" extend="$A"/></setup><mathInput name="i" bindValueTo="$A[1][2]"/><p name="p">$A|$E</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(p(&doc), "[[0, 0], [0, 0]]|[[0, 0], [0, 0]]");
    typ(&mut doc, "i", "5x");
    assert_eq!(p(&doc), "[[0, 5 x], [0, 0]]|[[0, 5 x], [0, 0]]");
    let doc = reloaded(&doc, src);
    assert_eq!(p(&doc), "[[0, 5 x], [0, 0]]|[[0, 5 x], [0, 0]]");
}

#[test]
fn an_entry_filled_beside_written_ones_takes_a_change() {
    let src = r#"<matrix name="A" numColumns="3" defaultEntry="q"><row>a</row><row>b c</row></matrix><mathInput name="i" bindValueTo="$A[2][3]"/><mathInput name="j" bindValueTo="$A[1][1]"/><p name="p">$A</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(p(&doc), "[[a, q, q], [b, c, q]]");
    typ(&mut doc, "i", "7");
    typ(&mut doc, "j", "y");
    assert_eq!(p(&doc), "[[y, q, q], [b, c, 7]]");
    let doc = reloaded(&doc, src);
    assert_eq!(p(&doc), "[[y, q, q], [b, c, 7]]");
}

#[test]
fn entries_filled_follow_a_default_entry_a_reader_sets_until_changed() {
    let src = r#"<mathInput name="e" prefill="q"/><setup><matrix name="A" numRows="2" numColumns="2" defaultEntry="$e"><row>a</row></matrix></setup>
    <mathInput name="i" bindValueTo="$A[1][1]"/><mathInput name="j" bindValueTo="$A[2][2]"/><p name="p">$A.text</p>"#;
    let mut doc = load(src).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-default-entry-from-a-reader"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(p(&doc), "[[a, q], [q, q]]");
    for (name, v, shows) in [
        ("i", "5", "[[5, q], [q, q]]"),
        ("e", "k", "[[5, k], [k, k]]"),
        ("j", "7", "[[5, k], [k, 7]]"),
        ("e", "m", "[[5, m], [m, 7]]"),
    ] {
        typ(&mut doc, name, v);
        assert_eq!(p(&doc), shows);
    }
    let doc = reloaded(&doc, src);
    assert_eq!(p(&doc), "[[5, m], [m, 7]]");
}
