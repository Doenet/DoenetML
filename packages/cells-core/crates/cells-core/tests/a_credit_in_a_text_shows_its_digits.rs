//! A credit read into a text, a math or a number, and its `text`, show the
//! digits `displayDigitsForCreditAchieved` says, as a paragraph that shows
//! the credit does (PROPERTIES-1.1, answer.credit-display). A text and the
//! credit's `text` showed three, a number and a math holding it ten.

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

#[test]
fn as_a_paragraph_shows_it() {
    for (digits, two, four) in [
        (r#"displayDigitsForCreditAchieved="2""#, "0.12", "0.12"),
        (r#"displayDigitsForCreditAchieved="$n""#, "0.12", "0.1235"),
        ("", "0.123", "0.123"),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="n" prefill="2"/>
            <section name="s" aggregateScores {digits}><answer name="a" {digits}><mathInput prefill="1"/><award credit="0.123456">1</award></answer></section>
            <p name="p">$a.creditAchieved</p>
            <p name="t"><text>$a.creditAchieved</text></p><p name="c"><text>c: $a.creditAchieved</text></p>
            <p name="x">$a.creditAchieved.text</p><p name="u"><text name="ut">$a.creditAchieved</text>|$ut.numCharacters</p>
            <p name="m"><math>$a.creditAchieved</math></p><p name="k"><number>$a.creditAchieved</number></p>
            <p name="o"><text>$s.creditAchieved</text></p>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        for (n, shown) in [(2.0, two), (4.0, four)] {
            set(&mut doc, "n", "value", n);
            let now = ["p", "t", "c", "x", "u", "m", "k", "o"].map(|p| text(&doc, p));
            let chars = shown.len();
            let wanted = [
                shown.to_string(),
                shown.to_string(),
                format!("c: {shown}"),
                shown.to_string(),
                format!("{shown}|{chars}"),
                shown.to_string(),
                shown.to_string(),
                shown.to_string(),
            ];
            assert_eq!(now, wanted, "{digits} {n}");
        }
    }
}

/// As an entry of a list too, where the list says nothing (LISTS-1.5).
#[test]
fn an_entry_of_a_list_shows_it() {
    let mut doc = load(
        r#"<answer name="a" displayDigitsForCreditAchieved="2"><mathInput prefill="1"/><award credit="0.123456">1</award></answer>
        <p name="p"><list name="l">$a.creditAchieved</list>|<list type="number">$a.creditAchieved 5</list>|$l[1]|<list>$l</list>|<text>$l</text></p>
        <p name="q"><list displayDigits="4">$a.creditAchieved</list></p>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(text(&doc, "p"), "0.12|0.12, 5|0.12|0.12|0.12");
    assert_eq!(text(&doc, "q"), "0.1235");
}
