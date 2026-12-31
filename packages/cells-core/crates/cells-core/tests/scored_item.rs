//! Which of the document's scored items an answer counts in
//! ([`Document::scored_item`]), which a host is told of each submission.

use cells_core::testing::test_utils::{load, load_unpruned};

const ANSWER: &str = "<mathInput/><award>1</award></answer>";

/// The item of each answer `names` in `src`, as `number:name of the item`.
fn items(src: &str, names: &str) -> String {
    let told = [load(src).unwrap(), load_unpruned(src).unwrap()].map(|doc| {
        let of = |name: &str| {
            let answer = doc.resolve_path(name).unwrap();
            match doc.scored_item(answer) {
                Some((number, item)) if item == answer => format!("{number}"),
                Some((number, _)) => format!("{number} in"),
                None => "none".to_string(),
            }
        };
        names.split(' ').map(of).collect::<Vec<_>>().join(", ")
    });
    assert_eq!(told[0], told[1], "{src}");
    told[0].clone()
}

#[test]
fn a_container_that_aggregates_counts_as_one() {
    let src = format!(
        r#"<answer name="a">{ANSWER}<section><answer name="b">{ANSWER}</section>
           <problem><answer name="c">{ANSWER}<problem><answer name="d">{ANSWER}</problem></problem>
           <problem><p>Nothing to score.</p></problem><answer name="e">{ANSWER}"#
    );
    assert_eq!(items(&src, "a b c d e"), "1, 2, 3 in, 3 in, 4");
}

#[test]
fn an_answer_that_is_not_scored_is_in_no_item() {
    let src = format!(
        r#"<setup><answer name="a">{ANSWER}</setup><solution><answer name="b">{ANSWER}</solution>
           <answer extend="$nothing"/><answer name="c">{ANSWER}"#
    );
    assert_eq!(items(&src, "a b c"), "none, none, 1");
}

#[test]
fn an_item_is_counted_as_the_document_stands() {
    let src = format!(
        r#"<booleanInput name="on"/><section aggregateScores="$on"><answer name="a">{ANSWER}<answer name="b">{ANSWER}</section>
           <conditionalContent condition="$on"><answer name="c">{ANSWER}</conditionalContent><answer name="d">{ANSWER}"#
    );
    assert_eq!(items(&src, "a b c d"), "1, 2, none, 3");
    let on = src.replace(r#"name="on"/>"#, r#"name="on" prefill="true"/>"#);
    assert_eq!(items(&on, "a b c d"), "1 in, 1 in, 2, 3");
}
