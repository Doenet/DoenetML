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

/// A weight a reference gives counts as 1, the weight none is written
/// with, while it is no finite number, and as 0 below 0: no credit is ever
/// `NaN`, or past 0 to 1 (#4813).
#[test]
fn a_weight_that_is_no_number_counts_as_one() {
    let right = "<award><when>$m = 3</when></award>";
    let wrong = "<award><when>$m = 4</when></award>";
    let shapes = [
        // The document, and its credit by the weight counted.
        (
            format!(r#"<answer name="a" weight="$n">{wrong}</answer>"#),
            [0.0, 1.0],
        ),
        (
            format!(
                r#"<answer name="a" weight="$n">{right}</answer><answer name="b">{wrong}</answer>"#
            ),
            [0.5, 0.0],
        ),
        (
            format!(
                r#"<problem weight="$n"><answer name="a">{right}</answer></problem><answer name="b">{wrong}</answer>"#
            ),
            [0.5, 0.0],
        ),
        (
            format!(
                r#"<section aggregateScores weight="$n"><answer name="a">{right}</answer></section><answer name="b">{wrong}</answer>"#
            ),
            [0.5, 0.0],
        ),
        (
            format!(
                r#"<proof aggregateScores weight="$n"><answer name="a">{right}</answer></proof><answer name="b">{wrong}</answer>"#
            ),
            [0.5, 0.0],
        ),
        (
            format!(
                r#"<cascade revealAll><section aggregateScores weight="$n"><answer name="a">{right}</answer></section><section><answer name="b">{wrong}</answer></section></cascade>"#
            ),
            [0.5, 0.0],
        ),
    ];
    for (body, [as_one, as_zero]) in &shapes {
        let source = format!(
            r#"<document name="d"><mathInput name="n"/><mathInput name="m"/>{body}</document>"#
        );
        let mut doc = load(&source).unwrap();
        let credit = |doc: &Document| doc.value("d", "creditAchieved").unwrap();
        assert_eq!(credit(&doc), 0.0, "{body}, at load");
        type_into(&mut doc, "m", "3");
        for a in ["a", "b"] {
            if let Some(a) = doc.resolve_path(a) {
                doc.submit(a);
            }
        }
        assert_eq!(credit(&doc), *as_one, "{body}, no weight entered");
        for (weight, want) in [
            ("x", as_one),
            ("0/0", as_one),
            ("1/0", as_one),
            ("-1/0", as_one),
            ("1", as_one),
            ("0", as_zero),
            ("-2", as_zero),
        ] {
            type_into(&mut doc, "n", weight);
            assert_eq!(credit(&doc), *want, "{body}, weight {weight}");
        }
    }
}

/// A write to a weight a reference gives still goes to what gives it.
#[test]
fn a_write_to_a_weight_goes_through() {
    let mut doc = load(
        r#"<number name="n">2</number><answer name="a" weight="$n"><mathInput/><award>1</award></answer>
        <updateValue name="u" target="$a.weight" newValue="5"/>"#,
    )
    .unwrap();
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(doc.value("n", "value"), Some(5.0));
}

/// An award's or a choice's credit a reference gives earns nothing while it
/// is no finite number, as in the current core.
#[test]
fn a_credit_that_is_no_number_earns_nothing() {
    for body in [
        r#"<answer name="a"><award credit="$n"><when>$m = 3</when></award></answer>"#,
        r#"<answer name="a"><choiceInput name="c"><choice credit="$n">x</choice><choice>y</choice></choiceInput></answer>"#,
    ] {
        let mut doc = load(&format!(
            r#"<document name="d"><mathInput name="n"/><mathInput name="m"/>{body}</document>"#
        ))
        .unwrap();
        for (credit, want) in [
            ("x", 0.0),
            ("0.5", 0.5),
            ("1/0", 0.0),
            ("0/0", 0.0),
            ("-1/0", 0.0),
            ("7", 1.0),
        ] {
            type_into(&mut doc, "n", credit);
            type_into(&mut doc, "m", "3");
            if let Some(c) = doc.resolve_path("c") {
                doc.act(c, "updateSelectedIndices", &[1.0]);
            }
            let a = doc.resolve_path("a").unwrap();
            doc.submit(a);
            let got = doc.value("d", "creditAchieved");
            assert_eq!(got, Some(want), "{body}, credit {credit}");
        }
    }
}

/// An answer lost for what the author wrote is no item of the score, and
/// one this core alone refuses is one that earns nothing (#4818).
#[test]
fn an_answer_lost_for_the_authors_error_is_not_scored() {
    let other = r#"<answer name="b"><mathInput name="m"/><award>1</award></answer>"#;
    for (lost, credit) in [
        (r#"<answer><foo/></answer>"#, 1.0),
        (r#"<answer><award><foo/></award></answer>"#, 1.0),
        (r#"<answer extend="$nope"/>"#, 1.0),
        (r#"<p name="q">x</p><answer copy="$q"/>"#, 1.0),
        (
            r#"<section aggregateScores><answer><foo/></answer></section>"#,
            1.0,
        ),
        (r#"<answer><answer>1</answer></answer>"#, 0.5),
        // Built, and an item: no name it reads names anything.
        (
            r#"<answer><award><when>$nope=1</when></award></answer>"#,
            0.5,
        ),
    ] {
        let source = format!(r#"<document name="d">{lost}{other}</document>"#);
        for mut doc in [load(&source).unwrap(), load_unpruned(&source).unwrap()] {
            type_into(&mut doc, "m", "1");
            let b = doc.resolve_path("b").unwrap();
            doc.submit(b);
            assert_eq!(doc.value("d", "creditAchieved"), Some(credit), "{lost}");
        }
    }
}
