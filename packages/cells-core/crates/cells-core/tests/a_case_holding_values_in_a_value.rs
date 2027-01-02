//! A `<conditionalContent>` in a math, a number or a text whose cases hold
//! values (`<case …><number>1</number></case>`), alone or beside other
//! content, is the case shown, read where it is written (PLACEMENT-1.1,
//! CHOICES-1.8, conditionalContent.in-math, #5626).

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::{set, text};

const TWO: &str = r#"<conditionalContent><case condition="$b"><number>1</number></case><else><number>2</number></else></conditionalContent>"#;

fn cases(first: &str, other: &str) -> String {
    format!(
        r#"<conditionalContent><case condition="$b">{first}</case><else>{other}</else></conditionalContent>"#
    )
}

fn at_times(content: &str) -> String {
    format!(r#"<conditionalContent condition="$b">{content}</conditionalContent>"#)
}

/// What `content` shows while `b` is checked, and then not.
fn both(content: &str, checked: &str, unchecked: &str) {
    let src = format!(
        r#"<booleanInput name="b" prefill="true"/><number name="n">4</number><function name="f">x^2</function><p name="p">{content}</p>"#
    );
    let mut doc = load(&src).unwrap();
    let told: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .collect();
    assert!(told.is_empty(), "{content}: {told:?}");
    assert_eq!(reference::check(&doc), None, "{content}");
    assert_eq!(text(&doc, "p"), checked, "{content}");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(text(&doc, "p"), unchecked, "{content}");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), checked, "{content}");
}

#[test]
fn a_number_is_the_case_shown() {
    let number = |held: &str| format!("<number>{held}</number>");
    both(&number(TWO), "1", "2");
    both(&format!("<integer>{TWO}</integer>"), "1", "2");
    both(
        &number(&cases("<math>1</math>", "<math>2</math>")),
        "1",
        "2",
    );
    both(&number(&cases("<number>$n+1</number>", "2")), "5", "2");
    both(&number(&cases("<number>1</number>+3", "2")), "4", "2");
    both(
        &number(&cases("<sum>1 2</sum>", "<max>1 2</max>")),
        "3",
        "2",
    );
    both(&number(&at_times("<number>1</number>")), "1", "＿");
}

#[test]
fn beside_other_content_it_is_read_there() {
    both(&format!("<number>{TWO}+1</number>"), "2", "3");
    both(&format!("<number>{TWO}*{TWO}+3</number>"), "4", "7");
    both(&format!("<number>{TWO}*<sum>1 2</sum></number>"), "3", "6");
    both(&format!("<math>{TWO}+x</math>"), "1 + x", "2 + x");
    both(
        &format!("<number>{}+1</number>", at_times("<number>1</number>")),
        "2",
        "1",
    );
    both(
        &format!(
            r#"<math format="latex">{}</math>"#,
            cases(r"\frac{<number>1</number>}{x}", "2")
        ),
        "1/x",
        "2",
    );
}

#[test]
fn a_case_may_hold_a_conditional_or_an_evaluation() {
    let inner = cases("20", "10");
    both(&format!("<math>{}</math>", cases(&inner, "30")), "20", "30");
    both(
        &format!("<math>{}+x</math>", cases("7", &format!("{inner}*2"))),
        "7 + x",
        "10 * 2 + x",
    );
    both(
        &format!("<math>{}</math>", cases("$$f($n) - 1", "0")),
        "16 - 1",
        "0",
    );
}

#[test]
fn a_text_joins_the_text_of_the_case_shown() {
    let text = |held: &str| format!("<text>{held}</text>");
    both(&text(TWO), "1", "2");
    both(&text(&format!("a {TWO} b")), "a 1 b", "a 2 b");
    both(
        &text(&format!(
            "a {} b",
            cases("x <number>$n+0.5</number> y", "z")
        )),
        "a x 4.5 y b",
        "a z b",
    );
    both(
        &text(&cases("<text>v $n</text>", "<text>z</text>")),
        "v 4",
        "z",
    );
    both(&text(&cases("<math>x^2</math>", "none")), "x²", "none");
    both(
        &text(&format!("[{}]", at_times("<number>1</number>"))),
        "[1]",
        "[]",
    );
    both(
        &text(&format!("[{}]", at_times("<text>v $n</text>"))),
        "[v 4]",
        "[]",
    );
}

#[test]
fn a_name_in_a_case_still_names_it() {
    let named = cases(
        r#"<number name="z">1</number>+3"#,
        r#"<number name="z">8</number>"#,
    );
    both(&format!("<number>{named}</number> $z"), "4 1", "8 8");
}

#[test]
fn a_text_is_the_case_shown_of_a_conditional_in_a_case() {
    let text = |held: &str| format!("<text>{held}</text>");
    let inner = r#"<conditionalContent><case condition="$n > 5">big</case><else>small $n</else></conditionalContent>"#;
    both(&text(&cases(inner, "none")), "small 4", "none");
    both(
        &text(&format!(
            "It is {}.",
            cases(&format!("very {inner}"), "none")
        )),
        "It is very small 4.",
        "It is none.",
    );
    // The words in a case, or a value, and one that shows nothing.
    let deep = cases(&cases("<number>$n+1</number>", "x"), &at_times("y"));
    both(&text(&format!("[{deep}]")), "[5]", "[]");
}

/// A list in a case beside brackets is its items there, as one written in
/// them is (LISTS-2.9, #3796).
#[test]
fn a_list_in_a_case_is_its_items_in_brackets() {
    let list = "<list>1 2</list>";
    both(
        &format!("<math>{{{}}}</math>", cases(list, "4")),
        "{1, 2}",
        "{4}",
    );
    both(
        &format!("<math>(0, {})</math>", cases(list, "<math>x</math>")),
        "(0, 1, 2)",
        "(0, x)",
    );
}
