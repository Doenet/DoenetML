//! Text in the tick (ADR 0053), as a renderer shows it: a text reading a
//! sequence is its entries joined (ADR 0041 decision 5), a string made in
//! the tick and interned, so a text the document made before adds none;
//! a sort shows texts compared as text, and numbers or expressions as
//! values. A list's text, a comparison of joined texts and an
//! `<updateValue type="text">` are the specs of `<list>`, `<boolean>` and
//! `<updateValue>`.

mod common;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use common::text;
use common::*;

/// A text joined in the tick interns its string; going back to a text
/// the document made before adds no string. (What the text shows is the
/// text's spec.)
#[test]
fn a_joined_text_reuses_a_string_it_made_before() {
    let mut doc = load(
        r#"<textInput name="ti" prefill="kiwi"><label>t</label></textInput>
           <list type="text" name="tl">apple $ti</list>
           <text name="t">$tl</text>"#,
    )
    .unwrap();
    let before = doc.strings.len();
    let fig = doc.intern("fig");
    set(&mut doc, "ti", "value", fig);
    assert_eq!(text(&doc, "t"), "apple, fig");
    let kiwi = doc.intern("kiwi");
    let grown = doc.strings.len();
    set(&mut doc, "ti", "value", kiwi);
    assert_eq!(text(&doc, "t"), "apple, kiwi");
    assert_eq!(doc.strings.len(), grown);
    assert!(grown > before);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_sort_of_texts_is_alphabetical() {
    let doc = load(
        r#"<p name="p"><sort>
             <text>banana</text> <text>apple</text>
             <list type="text">grape cherry</list> <text>passion fruit</text>
           </sort></p>
           <p name="bare"><sort>10 2 x</sort></p>
           <p name="typed"><sort type="text">orange apple above</sort></p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "apple, banana, cherry, grape, passion fruit"
    );
    // Bare text that is not every piece a number is maths (TYPES-2.6):
    // those with a numerical value first, by value.
    assert_eq!(text(&doc, "bare"), "2, 10, x");
    assert_eq!(text(&doc, "typed"), "above, apple, orange");
    assert_eq!(reference::check(&doc), None);
}

/// LISTS-2.5: a sort's items have one type, decided at load, a number and a
/// math one (LISTS-2.5). Texts beside numbers and maths are `doenet-e0076`, no
/// longer compared as text, as the current core's `compareExtractedValues`
/// did.
#[test]
fn a_sort_of_texts_numbers_and_maths_is_a_type_mix() {
    let (code, message) = load_error(
        r#"<p name="p"><sort>
             <text>b</text> <number>3</number> <math>5</math>
             <list type="text">1 z 15 orange</list> <math>x</math> <number>222</number>
             <list>8 u</list> <list type="number">99 765</list>
           </sort></p>"#,
    );
    assert_eq!(code, "doenet-e0076");
    assert_eq!(
        message,
        "a <sort> of items of more than one type: <text>, <number>"
    );
    // The numbers and maths alone sort by value.
    let doc = load(
        r#"<p name="p"><sort>
             <number>3</number> <math>5</math> <number>222</number>
             <list>8 1/2</list> <list type="number">99 765</list>
           </sort></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1/2, 3, 5, 8, 99, 222, 765");
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_sort_of_maths_compares_values_or_text() {
    let doc = load(
        r#"<p name="v"><sort><math>pi</math> <math>1</math> <number>-3</number>
             <list>1/e sin(2)</list></sort></p>
           <p name="t"><sort type="math">z b a x</sort></p>
           <p name="mixed"><sort><math>y</math> <list>2 a 1</list></sort></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "v"), "-3, 1/e, sin(2), 1, π");
    assert_eq!(text(&doc, "t"), "a, b, x, z");
    assert_eq!(text(&doc, "mixed"), "1, 2, a, y");
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn bare_text_is_numbers_when_every_piece_is_one() {
    for (children, sorted) in [
        ("d a b", "a, b, d"),
        ("10 2 1", "1, 2, 10"),
        // A fraction is a math, by its value and shown as written
        // (LISTS-2.5, types.md "plain text in a sort is maths, ...").
        ("1/2 2 1", "1/2, 1, 2"),
        // Not every piece is a number: maths (TYPES-2.6), each with no
        // numerical value, compared by their text.
        ("1e3 5e2 2e4", "1 e3, 2 e4, 5 e2"),
        // Maths with a numerical value first, by value (TYPES-2.6).
        ("10 9 x", "9, 10, x"),
    ] {
        let doc = load(&format!(r#"<p name="p"><sort>{children}</sort></p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), sorted, "{children}");
    }
}

#[test]
fn a_sort_follows_a_math_input() {
    let mut doc = load(
        r#"<mathInput name="m1" prefill="sqrt(2)"><label>a</label></mathInput>
           <mathInput name="m2" prefill="5/6"><label>b</label></mathInput>
           <p name="p"><sort>$m1 $m2 <number>70</number> <math>-pi</math></sort></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "-π, 5/6, sqrt(2), 70");
    type_into(&mut doc, "m1", "-5");
    assert_eq!(text(&doc, "p"), "-5, -π, 5/6, 70");
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn as_list_false_shows_no_separator() {
    let doc = load(
        r#"<p name="a"><sort name="s" type="math">z b a</sort></p>
           <p name="b"><sort extend="$s" displayWithCommas="false"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a"), "a, b, z");
    assert_eq!(text(&doc, "b"), "abz");
}
