//! A selection of booleans gives another selection's `withReplacement` or
//! `coprime` (CHOICES-2.6, #5347).
mod common;
use common::text;

use cells_core::testing::test_utils::{dast_json, load};
use cells_core::{Document, LoadOptions};

const PICKED: &str = r#"<setup><select name="b" type="boolean">true false</select></setup>"#;

/// The numbers shown, each of one digit.
fn numbers(shown: &str) -> Vec<u32> {
    shown.chars().filter_map(|n| n.to_digit(10)).collect()
}

/// Loads enough variants for each value `b` may have, giving each its `b`
/// and `p` as shown.
fn variants(doenet: &str) -> Vec<(bool, String)> {
    (1..=24)
        .map(|v| {
            let source = format!(
                r#"<variantControl uniqueVariants="false"/>{PICKED}<p name="s">$b</p>{doenet}"#
            );
            let options = LoadOptions {
                variant: Some(f64::from(v)),
                ..Default::default()
            };
            let (doc, _) = Document::load(dast_json(&source).as_bytes(), options).unwrap();
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            (text(&doc, "s") == "true", text(&doc, "p"))
        })
        .collect()
}

/// Whether both of `b`'s values came up, so each was tried.
fn tried_both(seen: &[(bool, String)]) {
    assert!(seen.iter().any(|s| s.0) && seen.iter().any(|s| !s.0));
}

#[test]
fn it_says_whether_a_value_may_come_twice() {
    for select in [
        r#"<selectFromSequence to="3" numToSelect="3" withReplacement="$b"/>"#,
        r#"<selectPrimeNumbers to="5" numToSelect="3" withReplacement="$b"/>"#,
        r#"<select type="number" numToSelect="3" withReplacement="$b">1 2 3</select>"#,
    ] {
        let seen = variants(&format!(r#"<p name="p">{select}</p>"#));
        tried_both(&seen);
        let twice = |shown: &str| {
            let n = numbers(shown);
            n[0] == n[1] || n[1] == n[2] || n[0] == n[2]
        };
        assert!(seen.iter().all(|(b, p)| *b || !twice(p)), "{select}");
        assert!(seen.iter().any(|(b, p)| *b && twice(p)), "{select}");
    }
}

#[test]
fn it_says_whether_numbers_are_coprime() {
    let seen = variants(
        r#"<p name="p"><selectFromSequence from="2" to="9" numToSelect="2" coprime="$b"/></p>"#,
    );
    tried_both(&seen);
    let common = |shown: &str| {
        let n = numbers(shown);
        (2..=9).any(|d| n.iter().all(|n| n.is_multiple_of(d)))
    };
    assert!(seen.iter().all(|(b, p)| !*b || !common(p)));
    assert!(seen.iter().any(|(b, p)| !*b && common(p)));
}

#[test]
fn two_say_both() {
    let seen = variants(
        r#"<setup><select name="c" type="boolean">true false</select></setup><p name="p"><selectFromSequence from="2" to="4" numToSelect="2" coprime="$b" withReplacement="$c"/> $c</p>"#,
    );
    // Whether they are coprime, whether one may come twice, the numbers.
    let seen: Vec<(bool, bool, Vec<u32>)> = (seen.into_iter())
        .map(|(b, p)| (b, p.contains("true"), numbers(&p)))
        .collect();
    let even = |n: &[u32]| n.iter().all(|n| n.is_multiple_of(2));
    let twice = |n: &[u32]| n[0] == n[1];
    for (b, c, n) in &seen {
        assert_eq!(n.len(), 2);
        assert!(!b || !even(n) && !twice(n), "coprime: {n:?}");
        assert!(*c || !twice(n), "without replacement: {n:?}");
    }
    for says in [(true, true), (true, false), (false, true), (false, false)] {
        assert!(seen.iter().any(|(b, c, _)| (*b, *c) == says), "{says:?}");
    }
    assert!(seen.iter().any(|(b, c, n)| !b && *c && twice(n)));
}

#[test]
fn one_that_reads_itself_is_a_cycle() {
    for doenet in [
        r#"<select name="a" type="boolean" withReplacement="$a">true false</select>"#,
        r#"<select name="a" type="boolean" withReplacement="$c">true false</select><select name="c" type="boolean" withReplacement="$a">true false</select>"#,
    ] {
        let doc = load(doenet).unwrap();
        assert!(
            doc.diagnostics().iter().any(|d| d.code == "doenet-e0005"),
            "{doenet}"
        );
    }
}
