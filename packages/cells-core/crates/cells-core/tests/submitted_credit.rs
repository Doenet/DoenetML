//! The credit an answer records is decided when it is submitted
//! (answer.just-submitted, "the credit recorded stays"): no change after
//! it, one that rebuilds the document among them, raises or lowers it.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::type_into;

/// Answer `a`'s recorded credit, and whether it was just submitted.
fn recorded(doc: &Document) -> (f64, f64) {
    let read = |prop| doc.value("a", prop).unwrap();
    (read("creditAchieved"), read("justSubmitted"))
}

fn submit(doc: &mut Document) {
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
}

fn reloaded(doc: &Document, source: &str) -> Document {
    let mut again = load(source).unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    again
}

/// Documents whose answer `a` earns 1 with `n` 3 and other credit with
/// `n` 1, by a list that `n` makes longer or shorter.
const LIVE: [(&str, &str, f64); 7] = [
    (
        "a list of a repeat",
        r#"<list name="l"><repeatForSequence length="$n" valueName="v"><math>$v</math></repeatForSequence></list>
        <answer name="a"><award><when>$l = <list>1 2 3</list></when></award></answer>"#,
        0.0,
    ),
    (
        "a sum over a repeat",
        r#"<repeatForSequence name="r" length="$n" valueName="v"><number>$v</number></repeatForSequence>
        <answer name="a"><award><when><sum>$r</sum> = 6</when></award></answer>"#,
        0.0,
    ),
    (
        "a collect of a repeat's items",
        r#"<p name="p"><repeatForSequence length="$n" valueName="v"><math>$v</math></repeatForSequence></p>
        <collect name="c" from="$p" componentType="math"/>
        <answer name="a"><award><when><count>$c</count> = 3</when></award></answer>"#,
        0.0,
    ),
    (
        "a match of a part, whose whole is the list's",
        r#"<list name="l"><repeatForSequence length="$n" valueName="v"><math>$v</math></repeatForSequence></list>
        <answer name="a" matchPartial><award><when>$l = <list>1 2 3</list></when></award></answer>"#,
        1.0 / 3.0,
    ),
    (
        "a case",
        r#"<conditionalContent name="c"><case condition="$n=3"><math>x</math></case><else><math>y</math></else></conditionalContent>
        <answer name="a"><award><when>$c = x</when></award></answer>"#,
        0.0,
    ),
    (
        "a sequence",
        r#"<sequence name="l" length="$n"/>
        <answer name="a"><award><when>$l = <list>1 2 3</list></when></award></answer>"#,
        0.0,
    ),
    (
        "an answer in a section, the list elsewhere",
        r#"<list name="l"><repeatForSequence length="$n" valueName="v"><math>$v</math></repeatForSequence></list>
        <problem name="s"><answer name="a"><award><when>$l = <list>1 2 3</list></when></award></answer></problem>"#,
        0.0,
    ),
];

#[test]
fn a_credit_stays_as_submitted_whatever_changes_after() {
    for (what, body, other) in LIVE {
        let source = format!(r#"<mathInput name="n"/>{body}"#);
        for load in [load, load_unpruned] {
            for (at, credit, after) in [("3", 1.0, "1"), ("1", other, "3")] {
                let mut doc = load(&source).unwrap();
                type_into(&mut doc, "n", at);
                submit(&mut doc);
                assert_eq!(recorded(&doc), (credit, 1.0), "{what}, submitted at {at}");
                assert_eq!(
                    recorded(&reloaded(&doc, &source)),
                    (credit, 1.0),
                    "{what}, submitted at {at}, reloaded"
                );
                for n in [after, at] {
                    type_into(&mut doc, "n", n);
                    let want = (credit, 0.0);
                    assert_eq!(recorded(&doc), want, "{what}, {at} then {n}");
                    let again = reloaded(&doc, &source);
                    assert_eq!(recorded(&again), want, "{what}, {at} then {n}, reloaded");
                }
                submit(&mut doc);
                assert_eq!(recorded(&doc), (credit, 1.0), "{what}, submitted again");
            }
        }
    }
}

/// A rebuild that changes nothing the credit reads leaves the answer just
/// submitted.
#[test]
fn a_repeat_the_answer_does_not_read_leaves_it_just_submitted() {
    let mut doc = load(
        r#"<mathInput name="n"/><mathInput name="m"/>
        <repeatForSequence length="$n" valueName="v"><math>$v</math></repeatForSequence>
        <answer name="a"><award><when>$m = 1</when></award></answer>"#,
    )
    .unwrap();
    type_into(&mut doc, "m", "1");
    submit(&mut doc);
    type_into(&mut doc, "n", "4");
    assert_eq!(recorded(&doc), (1.0, 1.0));
}

/// A submission that rebuilds the document records its credit, and that of
/// no other answer.
#[test]
fn a_submission_that_rebuilds_records_its_own_credit_alone() {
    let source = r#"<mathInput name="m"/>
        <list name="l"><repeatForSequence length="$a.numSubmissions" valueName="v"><math>$v</math></repeatForSequence></list>
        <answer name="b"><award><when>$l = <list>1 2</list></when></award></answer>
        <answer name="a"><award><when>$m = 1</when></award></answer>"#;
    let mut doc = load(source).unwrap();
    type_into(&mut doc, "m", "1");
    submit(&mut doc);
    assert_eq!(recorded(&doc), (1.0, 1.0));
    let b = doc.resolve_path("b").unwrap();
    doc.submit(b);
    assert_eq!(doc.value("b", "creditAchieved"), Some(0.0));
    submit(&mut doc);
    assert_eq!(recorded(&doc), (1.0, 1.0));
    assert_eq!(doc.value("b", "creditAchieved"), Some(0.0));
    assert_eq!(doc.value("b", "justSubmitted"), Some(0.0));
}
