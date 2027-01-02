//! A repeat or a collect named in an iteration, a case or a pick is read as
//! one named by its own name is: shown whole in a paragraph, typed in a
//! list, joined in a text input's prefill, written whole by an update, and
//! an error where it can't be read (REFERENCES-2.2, LISTS-1.7).

use cells_core::testing::test_utils::load;
mod common;
use common::text;

const HOLD: &str = r#"<section name="hold"><number>4</number><number>5</number></section>"#;

fn said(doc: &str, code: &str) -> usize {
    let doc = load(doc).unwrap();
    (doc.diagnostics().iter())
        .filter(|d| d.code == code)
        .count()
}

#[test]
fn a_paragraph_shows_what_a_collect_gathers() {
    let doc = load(&format!(
        r#"<setup>{HOLD}<repeat name="r" for="1 2"><collect name="x" componentType="number" from="$hold"/></repeat><repeat name="s" for="1 2"><collect componentType="number" from="$hold"/></repeat></setup><p name="p">[$r[2].x] [$s[1]]</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "[4, 5] [4, 5]");
}

#[test]
fn a_list_takes_the_type_it_makes() {
    let doc = r#"<setup><repeat name="r" for="1 2"><repeat name="x" for="4 5" valueName="v"><number>$v</number></repeat></repeat></setup><p name="p"><list name="l">$r[2].x 1</list>|$l.numItems</p>"#;
    assert_eq!(said(doc, "doenet-w0213"), 0);
    assert_eq!(text(&load(doc).unwrap(), "p"), "4, 5, 1|3");
}

#[test]
fn a_group_of_a_selection_of_one_is_one_item() {
    let doc = load(
        r#"<setup><group name="g"><selectFromSequence from="5" to="5"/></group></setup><p name="p"><list name="l">$g 1</list>|$l.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "5, 1|2");
}

#[test]
fn a_prefill_joins_what_a_sort_orders() {
    let doc = load(
        r#"<setup><repeat name="r" for="1 2"><sort name="x">6 4 5</sort></repeat></setup><p name="p"><textInput name="ti" prefill="$r[2].x"/><text>$ti</text></p>"#,
    )
    .unwrap();
    assert!(text(&doc, "p").ends_with("4, 5, 6"), "{}", text(&doc, "p"));
}

#[test]
fn a_group_s_list_in_an_iteration_is_a_target() {
    let doc = load(
        r#"<setup><repeat name="r" for="1 2"><group name="g"><list type="number" name="x">1 2 3</list></group></repeat></setup><updateValue target="$r[2].g" newValue="7"/><p name="p">$r[2].g</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 2, 3");
}

/// A choice whose cases each show a repeat is a list, whose count only the
/// case tells: said where it can't be read, never a number of no meaning.
#[test]
fn a_choice_of_repeats_is_no_value() {
    let one = r#"<repeat for="4 5" valueName="v"><number>$v</number></repeat>"#;
    for c in [
        format!(
            r#"<conditionalContent name="c"><case condition="true">{one}</case><else>{one}</else></conditionalContent>"#
        ),
        format!(r#"<select name="c"><option>{one}</option><option>{one}</option></select>"#),
    ] {
        for read in ["<math>$c</math>", "<number>$c</number>"] {
            let doc = format!(r#"<setup>{c}</setup><p name="p">{read}</p>"#);
            assert_eq!(said(&doc, "doenet-w0203"), 1, "{doc}");
        }
        for read in ["<sum>$c</sum>", "<list>$c 1</list>"] {
            let doc = format!(r#"<setup>{c}</setup><p name="p">{read}</p>"#);
            assert_eq!(said(&doc, "cells-unsupported"), 1, "{doc}");
        }
    }
}
