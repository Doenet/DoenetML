//! The one input written in an `<answer>` with a `<label>` takes that label,
//! so it gets no accessibility info that it has none (#4194).

use cells_core::testing::test_utils::load;

/// The `doenet-a0003` infos of a document.
fn unlabeled(doc: &cells_core::Document) -> usize {
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-a0003")
        .count()
}

#[test]
fn the_one_input_of_an_answer_with_a_label_is_labeled() {
    let doc = load(
        r#"<p><answer name="ans"><label>Simplify <m>\frac{-8}{-16}</m></label><mathInput name="mi" /><award>1/2</award></answer></p>"#,
    )
    .unwrap();
    assert_eq!(unlabeled(&doc), 0);
}

/// Of two inputs, neither takes the answer's label.
#[test]
fn two_inputs_of_an_answer_with_a_label_are_not() {
    let doc = load(
        r#"<answer><label>Both</label><mathInput name="a"/><mathInput name="b"/><award><when>$a = $b</when></award></answer>"#,
    )
    .unwrap();
    assert_eq!(unlabeled(&doc), 2);
}
