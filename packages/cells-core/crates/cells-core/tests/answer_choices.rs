//! `<choice>`s written in an `<answer>` are sugar for the `<choiceInput>`
//! the answer makes of them, which outlining makes and the answer plans
//! from its own attributes (ADR 0088): the order it shuffles them in
//! follows the seed. The rest is the answer's spec,
//! `src/components/values/answer.spec.rs`.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::load_with_seed;
use cells_core::{CellIdx, CompIdx, Document, Request};
use common::v;

/// The one input answer `a` reads: the choice input it made.
fn input_of(doc: &Document, a: &str) -> CompIdx {
    let inputs = doc.answer_inputs(doc.resolve_path(a).unwrap());
    assert_eq!(inputs.len(), 1, "one input");
    inputs[0]
}

fn cell_of(doc: &Document, c: CompIdx, prop: &str) -> CellIdx {
    doc.prop_cells(c, prop).unwrap()[0]
}

fn choose(doc: &mut Document, a: &str, shown: f64) {
    let ci = input_of(doc, a);
    let cell = cell_of(doc, ci, "selectedIndex");
    doc.request(&[Request { cell, value: shown }]);
}

fn submit(doc: &mut Document, a: &str) {
    let a = doc.resolve_path(a).unwrap();
    doc.submit(a);
}

fn order_of(doc: &Document, a: &str) -> Vec<f64> {
    let ci = input_of(doc, a);
    doc.prop_cells(ci, "choiceOrder")
        .unwrap()
        .iter()
        .map(|c| doc.cells[c.index()])
        .collect()
}

const CHOICES: &str =
    r#"<choice>cat</choice><choice credit="1">dog</choice><choice credit="0.5">monkey</choice>"#;

#[test]
fn the_answer_shuffles_its_choices_as_asked() {
    let mut orders = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let src = format!(
            r#"<answer name="a" shuffleOrder>{CHOICES}<choice>none</choice></answer>
               <answer name="b" shuffleOrder preserveLastChoice>{CHOICES}<choice>none</choice></answer>"#
        );
        let mut doc = load_with_seed(&src, seed).unwrap();
        let order = order_of(&doc, "a");
        let mut sorted = order.clone();
        sorted.sort_by(f64::total_cmp);
        assert_eq!(sorted, [1.0, 2.0, 3.0, 4.0], "seed {seed}");
        orders.insert(order.iter().map(|&x| x as u8).collect::<Vec<_>>());
        assert_eq!(order_of(&doc, "b")[3], 4.0, "seed {seed}");
        // The credit is the one of the choice shown at the place chosen.
        for (shown, &child) in order.iter().enumerate() {
            choose(&mut doc, "a", (shown + 1) as f64);
            submit(&mut doc, "a");
            let want = [0.0, 1.0, 0.5, 0.0][child as usize - 1];
            assert_eq!(v(&doc, "a", "credit"), want, "seed {seed}, shown {shown}");
        }
        assert_eq!(reference::check(&doc), None);
    }
    assert!(orders.len() > 1, "the order follows the seed: {orders:?}");
}

// An answer whose choice input selects several records a list (ADR 0077,
// amended), and reached by name its response is the whole list (ANSWERS-1.2 item
// 1): the texts of the choices chosen, as the current core shows them (#3762),
// those submitted once submitted.
#[test]
fn a_list_response_reached_by_name_is_the_list() {
    let src = r#"<answer name="a"><choiceInput name="ci" selectMultiple>
        <choice credit="1">cat</choice><choice>dog</choice><choice>monkey</choice>
        </choiceInput></answer>
        <p name="s">$a.submittedResponse</p><p name="c">$a.currentResponses.ci</p>"#;
    let mut doc = load_with_seed(src, 0).unwrap();
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[3.0, 1.0]);
    let text = |doc: &Document, p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert!(text(&doc, "c").contains("monkey"), "{}", text(&doc, "c"));
    assert!(text(&doc, "c").contains("cat"), "{}", text(&doc, "c"));
    assert!(!text(&doc, "s").contains("monkey"), "{}", text(&doc, "s"));
    submit(&mut doc, "a");
    assert_eq!(text(&doc, "s"), text(&doc, "c"));
}

/// A choice input beside another input in an answer is one of its
/// responses (#4604): the record's fields are each input's, live and as
/// submitted, a choice input's the text of the choices chosen, joined by
/// commas, and the other input's is unchanged by it.
#[test]
fn a_choice_input_beside_another_input_is_a_response_of_its_own() {
    let src = r#"<answer name="a"><mathInput name="mi"/><choiceInput name="ci" selectMultiple><choice>p</choice><choice>q</choice></choiceInput><award><when>$mi = x</when></award></answer>
        <p name="s">$a.submittedResponses.mi | $a.submittedResponses.ci</p><p name="c">$a.currentResponses.mi | $a.currentResponses.ci</p>"#;
    let mut doc = load_with_seed(src, 0).unwrap();
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0, 2.0]);
    common::type_into(&mut doc, "mi", "x+1");
    let text = |doc: &Document, p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert_eq!(text(&doc, "c"), "x + 1 | p, q");
    // Nothing submitted yet: each a blank, the text one too.
    assert_eq!(text(&doc, "s"), "＿ | ＿");
    submit(&mut doc, "a");
    assert_eq!(text(&doc, "s"), "x + 1 | p, q");
    // A reload keeps them.
    let state = doc.save_state();
    let mut again = load_with_seed(src, 0).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(text(&again, "s"), "x + 1 | p, q");
    // And an answer never submitted reloads with its blanks.
    let fresh = load_with_seed(src, 0).unwrap();
    let mut reloaded = load_with_seed(src, 0).unwrap();
    reloaded.restore_state(&fresh.save_state()).unwrap();
    assert_eq!(text(&reloaded, "s"), "＿ | ＿");
}
