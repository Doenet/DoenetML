//! A subset's `displayMode` read from an input follows it, as a change
//! typed for the subset is written through, kept through a reload
//! (ATTRIBUTES-1.2, #5469).

use cells_core::Document;
use cells_core::testing::test_utils::load;

const SRC: &str = r#"<mathInput name="v" prefill="x"/><mathInput name="i" prefill="x > 1"/>
    <choiceInput name="m" preselectChoice="1"><choice>intervals</choice><choice>inequalities</choice></choiceInput>
    <p name="p"><subsetOfReals name="r" variable="$v" displayMode="$m">$i</subsetOfReals></p><mathInput name="w" bindValueTo="$r"/>"#;

fn typ(doc: &mut Document, name: &str, v: &str) {
    let c = doc.resolve_path(name).unwrap();
    let h = doc.parse_math(v).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

fn choose(doc: &mut Document, k: usize) {
    let c = doc.resolve_path("m").unwrap();
    doc.act(c, "updateSelectedIndices", &[k as f64]);
}

fn p(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn the_display_mode_follows_the_input() {
    let mut doc = load(SRC).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-unsupported-attribute")
    );
    assert_eq!(p(&doc), "(1, ∞)");
    choose(&mut doc, 2);
    assert_eq!(p(&doc), "x > 1");
    typ(&mut doc, "v", "y");
    assert_eq!(p(&doc), "＿");
    typ(&mut doc, "i", "y>1");
    assert_eq!(p(&doc), "y > 1");
    choose(&mut doc, 1);
    assert_eq!(p(&doc), "(1, ∞)");
    typ(&mut doc, "i", "(y>1) and (y<3) or (y>6)");
    assert_eq!(p(&doc), "(1, 3) ∪ (6, ∞)");
    choose(&mut doc, 2);
    assert_eq!(p(&doc), "(1 < y < 3) or (y > 6)");
    typ(&mut doc, "w", "y < 0");
    assert_eq!(p(&doc), "y < 0");
    let saved = doc.save_state();
    let mut doc = load(SRC).unwrap();
    doc.restore_state(&saved).unwrap();
    assert_eq!(p(&doc), "y < 0");
}
