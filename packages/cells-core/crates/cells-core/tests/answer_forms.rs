//! What a shuffled choice input says of the choice chosen (ADR 0077), at
//! whatever order the seed drew, and a choice's `selected` shown in text.
//! What a choice input and a choice say in document order is in their
//! specs, `src/components/inputs/choice_input.spec.rs` and
//! `choice.spec.rs`; the forms of `<answer>` this file held are the
//! answer's, `src/components/values/answer.spec.rs`.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::set;

#[test]
fn a_shuffled_choice_input_says_which_choice_is_chosen() {
    let src = r#"<choiceInput name="ci" shuffleOrder><choice name="c1">cat</choice><choice name="c2">dog</choice><choice name="c3">mouse</choice></choiceInput>"#;
    let mut doc = load_unpruned(src).unwrap();
    let ci = doc.resolve_path("ci").unwrap();
    let order: Vec<f64> = doc
        .prop_cells(ci, "choiceOrder")
        .unwrap()
        .iter()
        .map(|cell| doc.cells[cell.index()])
        .collect();
    let names = ["cat", "dog", "mouse"];
    let value = |doc: &Document| doc.text_value(doc.cell("ci", "selectedValue").unwrap());
    assert_eq!(value(&doc), "＿");
    assert_eq!(doc.value("ci", "selectedChoice"), Some(0.0));
    for place in 1..=3 {
        set(&mut doc, "ci", "selectedIndex", place as f64);
        let k = order[place - 1] as usize;
        assert_eq!(doc.value("ci", "selectedChoice"), Some(k as f64));
        assert_eq!(value(&doc), names[k - 1]);
        for (j, c) in ["c1", "c2", "c3"].into_iter().enumerate() {
            assert_eq!(doc.value(c, "selected"), Some(f64::from(j + 1 == k)));
        }
    }
    assert_eq!(reference::check(&doc), None);
}

/// A choice's `selected`, shown in text, is a boolean: `true` or `false`,
/// inside the choice (no cycle, the choice's spec) as outside it.
#[test]
fn a_choices_selected_shows_as_a_boolean() {
    let mut doc = load_unpruned(
        r#"<choiceInput name="ci"><choice name="c1">cat $c1.selected</choice><choice>dog</choice></choiceInput>"#,
    )
    .unwrap();
    set(&mut doc, "ci", "selectedIndex", 1.0);
    let value = doc.text_value(doc.cell("ci", "selectedValue").unwrap());
    assert_eq!(value, "cat true");
    let p = load_unpruned(
        r#"<choiceInput name="ci"><choice name="c1">cat</choice><choice>dog</choice></choiceInput><p name="p">$c1.selected</p>"#,
    )
    .unwrap();
    assert_eq!(
        p.rendered_text(p.resolve_path("p").unwrap()).trim(),
        "false"
    );
}

/// A copied award's `<when>` holding a plain `<math>` reads it as its
/// content under the copy, so the copy grades its own answer's
/// submission (ADR 0130, #3705); another element there, and a `<math
/// simplify>` compared symbolically, stay refused.
#[test]
fn a_copied_when_reads_a_plain_math_under_the_copy() {
    let mut doc = load(
        r#"<number name="n">3</number><mathInput name="mi"/><point name="P">(1,2)</point>
        <answer name="src"><mathInput name="dummy"/>
          <award name="aw3"><when><math>$n</math> = 3 and $mi = x</when></award>
          <award name="aw5"><when><math>$P</math> = (1,2)</when></award>
          <award name="aw6"><when><math extend="$mi" simplify /> = x</when></award>
        </answer>
        <answer name="c3"><award copy="$aw3" referencesAreResponses="$n"/></answer>
        <answer name="c5"><award copy="$aw5" referencesAreResponses="$P"/></answer>
        <answer name="c6"><award copy="$aw6" referencesAreResponses="$mi"/></answer>
        <p name="p">$c3.submittedResponse $c3.creditAchieved | $c5.submittedResponse $c5.creditAchieved | $c6.submittedResponse $c6.creditAchieved | $src.creditAchieved</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells")),
        "{:?}",
        doc.diagnostics()
    );
    let p = doc.resolve_path("p").unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    let h = doc.parse_math_for(mi, "x").unwrap();
    doc.act(mi, "updateImmediateValue", &[h]);
    doc.act(mi, "updateValue", &[]);
    assert_eq!(doc.rendered_text(p), "＿ 0 | ＿ 0 | ＿ 0 | 0");
    for a in ["c3", "c5", "c6"] {
        let x = doc.resolve_path(a).unwrap();
        doc.act(x, "submitAnswer", &[]);
    }
    assert_eq!(doc.rendered_text(p), "3 1 | (1, 2) 1 | x 1 | 0");

    // In an extend of a section, the answer reading its input only through
    // an attribute records it at the extend's submit, as its referent does.
    let mut doc = load(
        r#"<mathInput name="mi"/><setup><section name="sec"><answer name="s"><award referencesAreResponses="$mi"><when><math extend="$mi" simplify /> = x</when></award></answer></section></setup>
        <section name="sec2" extend="$sec"/>
        <p name="p">$sec2.s.submittedResponse $sec2.s.creditAchieved</p>"#,
    )
    .unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    let h = doc.parse_math_for(mi, "x").unwrap();
    doc.act(mi, "updateImmediateValue", &[h]);
    doc.act(mi, "updateValue", &[]);
    let s = doc.resolve_path("sec2.s").unwrap();
    doc.act(s, "submitAnswer", &[]);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "x 1");

    for (when, on) in [
        ("<number>$n</number> = 3", ""),
        (r#"<math extend="$mi" simplify /> = x"#, " symbolicEquality"),
    ] {
        let doc = load(&format!(
            r#"<number name="n">3</number><mathInput name="mi"/>
            <answer name="src"><mathInput name="dummy"/><award name="aw"><when>{when}</when></award></answer>
            <answer name="c"{on}><award copy="$aw"/></answer>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-unsupported"),
            "{when}: {:?}",
            doc.diagnostics()
        );
    }
}
