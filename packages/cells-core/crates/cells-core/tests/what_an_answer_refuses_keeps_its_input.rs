//! An award whose content the answer's input can't give earns nothing, with
//! an error at it, and what the student enters is recorded all the same
//! (ANSWERS-1.3); and two rules of grading both cores keep: an infinite
//! answer is right within an allowed error, and an input selecting several
//! never disables its choices.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::text;

fn submit_math(doc: &mut Document, latex: &str) {
    common::type_into(doc, "mi", latex);
    submit(doc);
}

fn submit(doc: &mut Document) {
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
}

fn choose(doc: &mut Document, places: &[f64]) {
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", places);
    submit(doc);
}

fn errors(doc: &Document) -> usize {
    (doc.diagnostics().iter())
        .filter(|d| format!("{:?}", d.kind) == "Error")
        .count()
}

#[test]
fn a_text_beside_a_math_input_earns_nothing_and_the_other_award_does() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"/><award><text>3</text></award><award credit="0.5">4</award></answer><p name="p">$a.creditAchieved $a.submittedResponse</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), 1);
    submit_math(&mut doc, "3");
    assert_eq!(text(&doc, "p"), "0 3");
    submit_math(&mut doc, "4");
    assert_eq!(text(&doc, "p"), "0.5 4");
}

#[test]
fn a_text_in_a_math_answer_earns_nothing() {
    let mut doc = load(
        r#"<answer name="a" type="math"><text>3</text></answer><p name="p">$a.creditAchieved $a.submittedResponse</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), 1);
    let a = doc.resolve_path("a").unwrap();
    let mi = (0..doc.n_components() as u32)
        .map(cells_core::CompIdx::new)
        .find(|&c| doc.parent(c) == Some(a) && doc.component_type(c).tag() == "mathInput")
        .unwrap();
    let three = doc.parse_math_for(mi, "3").unwrap();
    let cell = doc.prop_cells(mi, "expr").unwrap()[0];
    doc.request(&[cells_core::Request { cell, value: three }]);
    submit(&mut doc);
    assert_eq!(text(&doc, "p"), "0 3");
}

#[test]
fn a_choice_input_beside_an_award_it_cant_match_is_recorded() {
    for (rest, credit) in [
        ("", "0"),
        (
            r#"<award credit="0.5"><when>$ci = dog</when></award>"#,
            "0.5",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<answer name="a"><choiceInput name="ci"><choice>cat</choice><choice>dog</choice></choiceInput><award><text>cat</text></award>{rest}</answer><p name="p">$a.creditAchieved $a.submittedResponse</p>"#
        ))
        .unwrap();
        assert_eq!(errors(&doc), 1, "{rest}");
        choose(&mut doc, &[2.0]);
        assert_eq!(text(&doc, "p"), format!("{credit} dog"), "{rest}");
    }
}

#[test]
fn infinity_is_right_within_an_allowed_error() {
    for (error, right) in [
        (r#"allowedErrorInNumbers="0.01""#, "infinity"),
        (
            r#"allowedErrorInNumbers="0.01" allowedErrorIsAbsolute"#,
            "infinity",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<answer name="a" {error}><mathInput name="mi"/><award>infinity</award></answer><p name="p">$a.creditAchieved</p>"#
        ))
        .unwrap();
        submit_math(&mut doc, right);
        assert_eq!(text(&doc, "p"), "1", "{error}");
        for wrong in ["-infinity", "5"] {
            submit_math(&mut doc, wrong);
            assert_eq!(text(&doc, "p"), "0", "{error} {wrong}");
        }
    }
}

#[test]
fn a_selection_of_several_disables_no_choice() {
    let mut doc = load(
        r#"<answer name="a" disableWrongChoices><choiceInput name="ci" selectMultiple><choice credit="1">cat</choice><choice name="dog">dog</choice><choice credit="1">cow</choice></choiceInput></answer><p name="p">$a.creditAchieved $dog.disabled</p>"#,
    )
    .unwrap();
    choose(&mut doc, &[1.0, 2.0]);
    assert_eq!(text(&doc, "p"), "0 false");
    choose(&mut doc, &[1.0, 2.0, 3.0]);
    assert_eq!(text(&doc, "p"), "0 false");
    choose(&mut doc, &[1.0, 3.0]);
    assert_eq!(text(&doc, "p"), "1 false");
}
