//! What a sweep of teachers' documents of maths and numbers found: a
//! repeat counted back from `to`, `binom`, running totals of written
//! numbers beside an input, a written decimal kept exact.

use cells_core::testing::test_utils::{load, load_unpruned};

mod common;
use common::{text, type_into};

/// `source`'s paragraph `z`, loaded pruned and not, as it starts and after
/// each of `entries` is typed into the input `n`.
fn shows(source: &str, start: &str, entries: &[(&str, &str)]) {
    for doc in [load(source), load_unpruned(source)] {
        let mut doc = doc.unwrap();
        assert_eq!(text(&doc, "z"), start, "{source}");
        for (entry, shown) in entries {
            type_into(&mut doc, "n", entry);
            assert_eq!(text(&doc, "z"), *shown, "{source} with {entry}");
        }
    }
}

#[test]
fn a_repeat_with_no_from_ends_at_its_to() {
    let repeat = |attrs: &str| {
        format!(
            r#"<mathInput name="n" prefill="3.2"/><p name="z"><repeatForSequence {attrs} valueName="v">[$v]</repeatForSequence></p>"#
        )
    };
    shows(
        &repeat(r#"to="$n""#),
        "[1.2], [2.2], [3.2]",
        &[("4", "[1], [2], [3], [4]")],
    );
    shows(
        &repeat(r#"to="21" step="3""#),
        "[3], [6], [9], [12], [15], [18], [21]",
        &[],
    );
    shows(&repeat(r#"to="$n" length="2""#), "[2.2], [3.2]", &[]);
    shows(
        &repeat(r#"to="4" length="3" step="0.5""#),
        "[3], [3.5], [4]",
        &[],
    );
    shows(&repeat(r#"to="-1" step="-1""#), "[1], [0], [-1]", &[]);
    shows(
        &repeat(r#"from="1" to="4" length="3""#),
        "[1], [2.5], [4]",
        &[],
    );
}

#[test]
fn a_repeats_length_is_rounded() {
    shows(
        r#"<mathInput name="n" prefill="2.5"/><p name="z"><repeatForSequence length="$n" valueName="v">[$v]</repeatForSequence></p>"#,
        "[1], [2], [3]",
        &[("1.4", "[1]"), ("0.4", "")],
    );
}

#[test]
fn binom_is_the_number_of_combinations() {
    shows(
        r#"<mathInput name="n" prefill="5"/><function name="f">binom(x,2)</function><p name="z"><number>binom($n,2)</number> <math>binom($n,2)</math> <math simplify>binom($n,2)</math> <number>$$f(5)</number> <boolean>binom($n,2)=10</boolean></p>"#,
        "10 binom(5, 2) 10 10 true",
        &[
            ("6", "15 binom(6, 2) 15 10 false"),
            ("k", "NaN binom(k, 2) nCr(k, 2) 10 false"),
        ],
    );
}

#[test]
fn a_running_total_of_written_numbers_is_a_number_beside_an_input() {
    shows(
        r#"<mathInput name="n" prefill="5"/><p name="z"><cumulativeSum>1 2 $n</cumulativeSum> | <cumulativeProduct>2 3 $n</cumulativeProduct> | <cumulativeMax>2 1 $n</cumulativeMax> | <differences>2 1 $n</differences></p>"#,
        "1, 3, 8 | 2, 6, 30 | 2, 2, 5 | -1, 4",
        &[("7", "1, 3, 10 | 2, 6, 42 | 2, 2, 7 | -1, 6")],
    );
    // With no reference, as written; and so is a fraction.
    shows(
        r#"<mathInput name="n" prefill="5"/><p name="z"><cumulativeSum>1 2 y</cumulativeSum> | <sum>1/2 $n</sum></p>"#,
        "1, 1 + 2, 1 + 2 + y | 1/2 + 5",
        &[],
    );
}

#[test]
fn a_number_in_scientific_notation_keeps_its_digits() {
    shows(
        r#"<p name="z"><math simplify>6.02*10^23</math> | <math simplify>-6.02*10^23</math> | <math simplify>0.1+0.2</math></p>"#,
        "6.02 * 10²³ | -6.02 * 10²³ | 0.3",
        &[],
    );
}
