//! A bare reference to a choice answer reads its submitted response, the
//! text of the choice submitted, as `$a.submittedResponse` does
//! (ANSWERS-1.2, #4016, #5182); an extend of it is still the answer.

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{CompIdx, Document};

fn choose_first(doc: &mut Document) {
    let a = doc.resolve_path("a").unwrap();
    let ci = doc.resolve_path("ci").unwrap_or_else(|| {
        (0..doc.n_components() as u32)
            .map(CompIdx::new)
            .find(|&c| doc.parent(c) == Some(a) && doc.component_type(c).tag() == "choiceInput")
            .expect("the answer's choice input")
    });
    doc.act(ci, "updateSelectedIndices", &[1.0]);
    doc.act(a, "submitAnswer", &[]);
}

#[test]
fn a_bare_choice_answer_is_the_text_chosen() {
    for answer in [
        r#"<answer name="a"><choiceInput name="ci"><choice credit="1">red</choice><choice>blue</choice></choiceInput></answer>"#,
        r#"<answer name="a"><choice credit="1">red</choice><choice>blue</choice></answer>"#,
    ] {
        let mut doc = load(&format!(
            r#"{answer}<p name="p">$a, $a.submittedResponse, <boolean>$a = red</boolean>, <text>$a</text></p>"#
        ))
        .unwrap();
        choose_first(&mut doc);
        assert_eq!(common::text(&doc, "p"), "red, red, true, red", "{answer}");
    }
}

#[test]
fn an_extend_of_a_choice_answer_is_the_answer() {
    let mut doc = load(
        r#"<answer name="a"><choiceInput name="ci"><choice credit="1">red</choice><choice>blue</choice></choiceInput></answer><answer name="e" extend="$a"/><p name="p">$e.creditAchieved</p>"#,
    )
    .unwrap();
    choose_first(&mut doc);
    assert_eq!(common::text(&doc, "p"), "1");
}

/// A choice answer, bare or by its submitted response, compared with a
/// text or a reference to one: equal once the text's choice is submitted
/// (#4487).
#[test]
fn a_choice_answer_compares_with_a_text() {
    for answer in [
        r#"<answer name="a"><choice credit="1"><text name="t1">red</text></choice><choice><text>blue</text></choice></answer>"#,
        r#"<text name="t1">red</text><answer name="a"><choiceInput name="ci"><choice credit="1">red</choice><choice>blue</choice></choiceInput></answer>"#,
    ] {
        let mut doc = load(&format!(
            r#"{answer}<p name="p"><boolean>$a.submittedResponse = $t1</boolean> <boolean>$a = $t1</boolean> <boolean>$a = <text>red</text></boolean></p>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code.starts_with("doenet-a")),
            "{:?}",
            doc.diagnostics()
        );
        assert_eq!(common::text(&doc, "p"), "false false false", "{answer}");
        choose_first(&mut doc);
        assert_eq!(common::text(&doc, "p"), "true true true", "{answer}");
    }
}
