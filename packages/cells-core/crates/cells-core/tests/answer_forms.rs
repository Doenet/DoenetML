//! What a choice input says of the choice chosen (ADR 0077). The forms of
//! `<answer>` this file held are its spec,
//! `src/components/values/answer.spec.rs`.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load_unpruned;
use common::set;

#[test]
fn a_choice_input_says_which_choice_is_chosen() {
    for src in [
        r#"<choiceInput name="ci"><choice name="c1">cat</choice><choice name="c2">dog</choice><choice name="c3">mouse</choice></choiceInput>"#,
        r#"<choiceInput name="ci" shuffleOrder><choice name="c1">cat</choice><choice name="c2">dog</choice><choice name="c3">mouse</choice></choiceInput>"#,
    ] {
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
        assert_eq!(value(&doc), "", "{src}");
        assert_eq!(doc.value("ci", "selectedChoice"), Some(0.0));
        for place in 1..=3 {
            set(&mut doc, "ci", "selectedIndex", place as f64);
            let k = order[place - 1] as usize;
            assert_eq!(doc.value("ci", "selectedChoice"), Some(k as f64), "{src}");
            assert_eq!(value(&doc), names[k - 1], "{src}");
            for (j, c) in ["c1", "c2", "c3"].into_iter().enumerate() {
                assert_eq!(
                    doc.value(c, "selected"),
                    Some(f64::from(j + 1 == k)),
                    "{src}"
                );
            }
        }
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_choices_selected_inside_it_is_no_cycle() {
    let mut doc = load_unpruned(
        r#"<choiceInput name="ci"><choice name="c1">cat $c1.selected</choice><choice>dog</choice></choiceInput>"#,
    )
    .unwrap();
    set(&mut doc, "ci", "selectedIndex", 1.0);
    assert_eq!(doc.value("c1", "selected"), Some(1.0));
    let value = doc.text_value(doc.cell("ci", "selectedValue").unwrap());
    assert!(value.starts_with("cat "), "{value}");
    // Shown in text as a boolean.
    let p = load_unpruned(
        r#"<choiceInput name="ci"><choice name="c1">cat</choice><choice>dog</choice></choiceInput><p name="p">$c1.selected</p>"#,
    )
    .unwrap();
    assert_eq!(
        p.rendered_text(p.resolve_path("p").unwrap()).trim(),
        "false"
    );
    assert_eq!(reference::check(&doc), None);
}
