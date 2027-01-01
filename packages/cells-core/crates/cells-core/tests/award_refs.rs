//! A bare reference to an award is whether it was awarded, and of two
//! `<when>`s in an award the last is used (REFERENCES).

use cells_core::Document;
use cells_core::testing::test_utils::load;
mod common;
use common::text as shown;

fn errors(doc: &Document) -> Vec<&str> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect()
}

/// `$aw` reads as a boolean: false before anything is submitted.
#[test]
fn a_bare_award_is_whether_it_was_awarded() {
    let doc = load(
        r#"<answer name="a"><mathInput name="mi"/><award name="aw"><when>$mi = x</when></award></answer><p name="p">$aw</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), Vec::<&str>::new());
    assert_eq!(shown(&doc, "p"), "false");
}

/// An award of two `<when>`s loads, with no error: the last is used.
#[test]
fn of_two_whens_the_last_is_used() {
    let doc = load(
        r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when><when>$mi = y</when></award></answer><p name="p">$a.creditAchieved</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), Vec::<&str>::new());
    assert_eq!(shown(&doc, "p"), "0");
}

/// An award of a math answer that holds a collection of texts, or of
/// booleans, can never earn credit: an error (ANSWERS-1.3, #3311).
#[test]
fn a_collection_of_texts_in_a_math_award_is_an_error() {
    let given = |content: &str| {
        let doc = load(&format!(
            r#"<setup><select name="s" numToSelect="2"><option><text>p</text></option><option><text>q</text></option></select>
               <select name="m" numToSelect="2"><option><math>p</math></option><option><math>q</math></option></select>
               <list name="l"><text>p</text><text>q</text></list></setup>
               <answer><mathInput list/><award>{content}</award></answer>"#
        ))
        .unwrap();
        errors(&doc)
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>()
    };
    for content in [
        "$s",
        "$l",
        "<textList>p q</textList>",
        "<booleanList>true false</booleanList>",
    ] {
        assert_eq!(given(content), ["doenet-w0205"], "{content}");
    }
    assert_eq!(given("$m"), Vec::<String>::new());
    // One error, with none about a list, in an input that takes one value.
    let doc = load(
        r#"<answer><mathInput/><award><list><text>p</text><text>q</text></list></award></answer>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), ["doenet-w0205"]);
}

/// An award compared with no input can never earn credit either.
#[test]
fn an_award_compared_with_no_input_is_an_error() {
    let doc = load(
        r#"<mathInput name="mi" forAnswer="$a"/><answer name="a"><considerAsResponses>$mi</considerAsResponses><award>1</award></answer>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), ["doenet-w0207"]);
}

/// A boolean in a number in a boolean answer is one error, at the boolean.
#[test]
fn a_mix_in_a_number_in_a_boolean_answer_is_one_error_at_it() {
    let doc = load(
        r#"<setup><boolean name="b">true</boolean></setup><answer><booleanInput/><number>$b</number></answer>"#,
    )
    .unwrap();
    let said: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| (d.code, d.message.starts_with("`$b`")))
        .collect();
    assert_eq!(said, [("doenet-w0203", true)]);
}

/// A reference to a `<when>` is its boolean value, which is no text a text
/// input gives, and beside two inputs is compared with none of them.
#[test]
fn a_when_named_in_an_award_is_one_error() {
    let w = r#"<setup><when name="w">1 = 1</when></setup>"#;
    let one = format!("{w}<answer><textInput/><award>$w</award></answer>");
    assert_eq!(errors(&load(&one).unwrap()), ["doenet-w0205"]);
    let two = format!("{w}<answer><mathInput/><mathInput/><award>$w</award></answer>");
    assert_eq!(errors(&load(&two).unwrap()), ["doenet-w0206"]);
}
