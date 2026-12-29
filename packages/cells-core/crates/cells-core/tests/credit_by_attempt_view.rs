//! What an answer with `creditByAttempt` gives its check-work button, as
//! the current core does (CORE-REQUESTS row 252): whether any factor is
//! below 1, how many submissions were incorrect, the last included, the
//! factor the last submission took and the one the next takes.

mod common;

use cells_core::testing::test_utils::load;
use common::{type_into, v};

#[test]
fn the_factors_and_the_count_follow_each_submission() {
    let mut doc =
        load(r#"<answer name="a" creditByAttempt="1 0.8 0.7"><mathInput name="mi"/>x</answer>"#)
            .unwrap();
    let a = doc.resolve_path("a").unwrap();
    let read = |doc: &cells_core::Document| {
        (
            v(doc, "a", "numIncorrectSubmissions"),
            v(doc, "a", "creditFactorUsed"),
            v(doc, "a", "nextCreditFactor"),
            v(doc, "a", "credit"),
        )
    };
    assert_eq!(v(&doc, "a", "creditIsReducedByAttempt"), 1.0);
    // Before a submission: none incorrect, the first factor next.
    assert_eq!(read(&doc), (0.0, 1.0, 1.0, 0.0));
    type_into(&mut doc, "mi", "y");
    doc.submit(a);
    // An incorrect one counts at once, and the next takes the second.
    assert_eq!(read(&doc), (1.0, 1.0, 0.8, 0.0));
    type_into(&mut doc, "mi", "x");
    doc.submit(a);
    assert_eq!(read(&doc), (1.0, 0.8, 0.8, 0.8));
    type_into(&mut doc, "mi", "z");
    doc.submit(a);
    assert_eq!(read(&doc), (2.0, 0.8, 0.7, 0.0));
    type_into(&mut doc, "mi", "q");
    doc.submit(a);
    // Past the list, its last.
    assert_eq!(read(&doc), (3.0, 0.7, 0.7, 0.0));
    // Kept through a reload.
    let mut again =
        load(r#"<answer name="a" creditByAttempt="1 0.8 0.7"><mathInput name="mi"/>x</answer>"#)
            .unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    assert_eq!(read(&again), (3.0, 0.7, 0.7, 0.0));
}

#[test]
fn factors_of_1_reduce_nothing() {
    for src in [
        r#"<answer name="a" creditByAttempt="1 1"><mathInput/>x</answer>"#,
        r#"<answer name="a"><mathInput/>x</answer>"#,
    ] {
        let doc = load(src).unwrap();
        assert_eq!(v(&doc, "a", "creditIsReducedByAttempt"), 0.0, "{src}");
        assert_eq!(v(&doc, "a", "nextCreditFactor"), 1.0, "{src}");
    }
}

/// The flat DAST's answer element carries them, as its renderer reads them.
#[test]
fn the_view_sends_the_factors() {
    use std::collections::HashMap;

    use cells_core::view::{DisplayFlags, View};
    let mut doc =
        load(r#"<answer name="a" creditByAttempt="1 0.8 0.7"><mathInput name="mi"/>x</answer>"#)
            .unwrap();
    let a = doc.resolve_path("a").unwrap();
    type_into(&mut doc, "mi", "y");
    doc.submit(a);
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.flat_dast(&doc)).unwrap();
    let answer = root["elements"]
        .as_object()
        .unwrap()
        .values()
        .find(|e| e["name"] == "answer")
        .unwrap();
    let p = &answer["data"]["props"];
    assert_eq!(p["creditIsReducedByAttempt"], true);
    assert_eq!(p["numIncorrectSubmissions"], 1.0);
    assert_eq!(p["creditFactorUsed"], 1.0);
    assert_eq!(p["nextCreditFactor"], 0.8);
}
