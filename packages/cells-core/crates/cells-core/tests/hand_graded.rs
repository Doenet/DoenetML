//! A hand-graded answer (ADR 0098): the wording of the refusal of a
//! `handGraded` given by a reference. What a hand-graded answer records
//! and earns is the answer's spec, `src/components/values/answer.spec.rs`,
//! and how a cascade counts it complete the cascade's,
//! `src/components/containers/cascade.spec.rs`.

use cells_core::testing::test_utils::load_error;

#[test]
fn a_hand_graded_given_by_a_reference_is_refused_by_name() {
    let (code, message) = load_error(r#"<boolean name="b"/><answer name="a" handGraded="$b"/>"#);
    assert_eq!(code, "cells-unsupported");
    assert!(message.contains("handGraded"), "{message}");
}
