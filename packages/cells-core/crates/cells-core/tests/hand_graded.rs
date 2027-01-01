//! A hand-graded answer (ADR 0098): the wording of the refusal of a
//! `handGraded` given by a reference. What a hand-graded answer records
//! and earns is the answer's spec, `src/components/values/answer.spec.rs`,
//! and how a cascade counts it complete the cascade's,
//! `src/components/containers/cascade.spec.rs`.

mod common;
use cells_core::testing::test_utils::{load, load_error};

#[test]
fn a_hand_graded_given_by_a_reference_is_refused_by_name() {
    let (code, message) =
        load_error(r#"<booleanInput name="b"/><answer name="a" handGraded="$b"/>"#);
    assert_eq!(code, "doenet-e0090");
    assert!(message.contains("handGraded"), "{message}");
}

/// An edit after a submission makes it not just submitted, so its button
/// can submit again (answer.just-submitted), in a load pruned as a
/// viewer's is: nothing else there reads whether it is hand-graded.
#[test]
fn an_edit_clears_just_submitted_in_a_pruned_load() {
    let mut doc = load(r#"<answer name="a" handGraded><mathInput name="m"/></answer>"#).unwrap();
    let a = doc.resolve_path("a").unwrap();
    common::type_into(&mut doc, "m", "x");
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(common::v(&doc, "a", "justSubmitted"), 1.0);
    common::type_into(&mut doc, "m", "y");
    assert_eq!(common::v(&doc, "a", "justSubmitted"), 0.0);
}
