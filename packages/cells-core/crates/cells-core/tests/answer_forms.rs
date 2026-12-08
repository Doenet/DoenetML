//! What a shuffled choice input says of the choice chosen (ADR 0077), at
//! whatever order the seed drew, and a choice's `selected` shown in text.
//! What a choice input and a choice say in document order is in their
//! specs, `src/components/inputs/choice_input.spec.rs` and
//! `choice.spec.rs`; the forms of `<answer>` this file held are the
//! answer's, `src/components/values/answer.spec.rs`.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load_unpruned;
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
    assert_eq!(value(&doc), "");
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

/// A choice's `selected`, shown in text, is a boolean. Read inside the
/// choice it is no cycle (the choice's spec); the text it makes of it is
/// left unchecked here, as it shows as `1`, not `true` (`cat 1`).
#[test]
fn a_choices_selected_shows_as_a_boolean() {
    let mut doc = load_unpruned(
        r#"<choiceInput name="ci"><choice name="c1">cat $c1.selected</choice><choice>dog</choice></choiceInput>"#,
    )
    .unwrap();
    set(&mut doc, "ci", "selectedIndex", 1.0);
    let value = doc.text_value(doc.cell("ci", "selectedValue").unwrap());
    assert!(value.starts_with("cat "), "{value}");
    let p = load_unpruned(
        r#"<choiceInput name="ci"><choice name="c1">cat</choice><choice>dog</choice></choiceInput><p name="p">$c1.selected</p>"#,
    )
    .unwrap();
    assert_eq!(
        p.rendered_text(p.resolve_path("p").unwrap()).trim(),
        "false"
    );
}
