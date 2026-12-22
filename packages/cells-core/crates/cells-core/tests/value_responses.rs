//! Values an answer records as responses (ADR 0098), where the core's
//! bookkeeping is the point: which are its inputs and which values it
//! records beside them, and what a refusal says. How they credit a
//! submit is in `src/components/values/answer.spec.rs`.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use common::{type_into, v};

fn submit(doc: &mut Document, name: &str) {
    let a = doc.resolve_path(name).unwrap();
    doc.submit(a);
    assert_eq!(reference::check(doc), None);
}

#[test]
fn consider_as_responses_naming_inputs_makes_them_its_inputs() {
    let doc = load(
        r#"<mathInput name="P"/><mathInput name="Q"/>
           <answer name="a">
             <considerAsResponses>$P $Q</considerAsResponses>
             <award><when>$Q > $P</when></award>
           </answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(doc.answer_inputs(a).len(), 2);
}

/// The refusal's message names `<considerAsResponses>`; its code is in
/// the spec. A text is recorded as a text (ANSWERS-2.1), and an entry of a
/// list as its value (#3680), in the spec; a repeat in it, a varying number
/// of responses (#3412), is refused.
#[test]
fn consider_as_responses_holding_a_repeat_is_refused_naming_it() {
    let src = r#"<number name="n">3</number>
           <answer><considerAsResponses>$n <repeat for="1 2" valueName="v">$v</repeat></considerAsResponses>
             <award><when>$n = 3</when></award></answer>"#;
    let (_, message) = load_error(src);
    assert!(message.contains("considerAsResponses"), "{src}: {message}");
}

#[test]
fn an_answer_records_each_value_with_or_without_an_input() {
    let mut doc = load(
        r#"<number name="n">3</number><mathInput name="mi"/>
           <answer name="a"><considerAsResponses>$n</considerAsResponses>
             <award><when>$mi = $n</when></award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(doc.answer_inputs(a).len(), 1);
    let recorded = doc.answer_recorded(a);
    assert_eq!(recorded.len(), 2);
    assert!(recorded[0].1.is_some() && recorded[1].1.is_none());
    type_into(&mut doc, "mi", "3");
    submit(&mut doc, "a");
    assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
    assert_eq!(doc.cells[recorded[1].0.index()], 3.0);
}
