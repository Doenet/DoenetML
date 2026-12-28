//! An extend of a container that aggregates its scores, or a reference to
//! it, is one part of the score around it, with its weight, as the container
//! is (ANSWERS-1.5).

mod common;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::type_into;

/// The document's credit with one of `p`'s two answers right, and `z` wrong.
fn credit(copied: &str, copy: &str) -> f64 {
    let src = format!(
        r#"<document name="d">{copied}<answer name="z">4</answer>{copy}</document>"#
    )
    .replace(
        "{X}",
        r#"<answer name="x"><mathInput name="mx"/><award><when>$mx = 2</when></award></answer><answer name="y">3</answer>"#,
    );
    let [pruned, whole] = [load(&src), load_unpruned(&src)].map(|doc| {
        let mut doc = doc.unwrap();
        type_into(&mut doc, "mx", "2");
        for answer in ["x", "y", "z"] {
            let answer = doc.resolve_path(answer).unwrap();
            doc.submit(answer);
        }
        doc.value("d", "creditAchieved").unwrap()
    });
    assert_eq!(pruned, whole, "{src}");
    pruned
}

#[test]
fn it_is_one_part_of_the_score() {
    // Halves of p and of its copy, none of z.
    for (copied, copy) in [
        (
            r#"<problem name="p">{X}</problem>"#,
            r#"<problem extend="$p"/>"#,
        ),
        (r#"<problem name="p">{X}</problem>"#, "$p"),
        (
            r#"<section name="p" aggregateScores>{X}</section>"#,
            r#"<section extend="$p"/>"#,
        ),
        (
            r#"<div name="p" aggregateScores>{X}</div>"#,
            r#"<div extend="$p"/>"#,
        ),
        // One in a container that is extended or referenced.
        (
            r#"<group name="g"><problem name="p">{X}</problem></group>"#,
            r#"<group extend="$g"/>"#,
        ),
        (
            r#"<group name="g"><problem name="p">{X}</problem></group>"#,
            "$g",
        ),
    ] {
        let got = credit(copied, copy);
        assert!((got - 1.0 / 3.0).abs() < 1e-12, "{copied} {copy}: {got}");
    }
}

#[test]
fn it_has_its_weight() {
    let got = credit(
        r#"<problem name="p" weight="3">{X}</problem>"#,
        r#"<problem extend="$p"/>"#,
    );
    assert!((got - 3.0 / 7.0).abs() < 1e-12, "{got}");
}

#[test]
fn an_extend_of_an_extend_is_one_too() {
    let got = credit(
        r#"<problem name="p">{X}</problem>"#,
        r#"<problem name="q" extend="$p"/><problem extend="$q"/>"#,
    );
    assert!((got - 1.5 / 4.0).abs() < 1e-12, "{got}");
}

#[test]
fn what_does_not_aggregate_still_does_not() {
    // Two right answers of five.
    let got = credit(
        r#"<section name="p">{X}</section>"#,
        r#"<section extend="$p"/>"#,
    );
    assert!((got - 2.0 / 5.0).abs() < 1e-12, "{got}");
}
