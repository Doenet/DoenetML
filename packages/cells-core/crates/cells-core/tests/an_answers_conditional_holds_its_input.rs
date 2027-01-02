//! An answer whose conditional or select holds its input, whatever is
//! around the input there: it is drawn, graded by the `<when>` that names
//! the input, and records what was entered (ANSWERS-1.2, CHOICES-1.5).

use cells_core::Document;
use cells_core::testing::test_utils::load;

mod common;
use common::{text, type_into};

/// The document of an answer `a` holding `inside`, with what it shows.
fn answer(inside: &str) -> Document {
    load(&format!(
        r#"<booleanInput name="b" prefill="true"/><answer name="a">{inside}</answer>
        <p name="p">$a.creditAchieved $a.submittedResponses</p>"#
    ))
    .unwrap()
}

fn submit(doc: &mut Document) -> String {
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    text(doc, "p")
}

fn enter(doc: &mut Document, name: &str, value: &str) {
    let value = doc.typed_text(value);
    let cell = doc.cell(name, "value").unwrap();
    doc.request(&[cells_core::Request { cell, value }]);
}

#[test]
fn a_math_input_in_a_paragraph_of_each_case() {
    let mut doc = answer(
        r#"<conditionalContent name="cc"><case condition="$b"><p>One <mathInput name="mi"/></p></case><else><p>Two <mathInput name="mi"/></p></else></conditionalContent><award><when>$cc.mi = x</when></award>"#,
    );
    type_into(&mut doc, "cc.mi", "x");
    assert_eq!(submit(&mut doc), "1 x");
    type_into(&mut doc, "cc.mi", "y");
    assert_eq!(submit(&mut doc), "0 y");
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[cells_core::Request { cell, value: 0.0 }]);
    type_into(&mut doc, "cc.mi", "x");
    assert_eq!(submit(&mut doc), "1 x");
}

#[test]
fn a_text_input_in_a_paragraph_of_a_conditional() {
    let mut doc = answer(
        r#"<conditionalContent condition="$b"><p>Enter <textInput name="mi"/></p></conditionalContent><award><when>$mi = x</when></award>"#,
    );
    enter(&mut doc, "mi", "x");
    assert_eq!(submit(&mut doc), "1 x");
    enter(&mut doc, "mi", "y");
    assert_eq!(submit(&mut doc), "0 y");
}

#[test]
fn a_text_input_in_a_case_beside_a_math_input() {
    for around in [
        r#"<conditionalContent condition="$b"><textInput name="mi"/></conditionalContent>"#,
        r#"<select><option><p><textInput name="mi"/></p></option></select>"#,
    ] {
        let mut doc = answer(&format!(
            r#"<mathInput name="n"/>{around}<award><when>$mi = x and $n = 2</when></award>"#
        ));
        enter(&mut doc, "mi", "x");
        assert!(submit(&mut doc).starts_with('0'), "{around}");
        type_into(&mut doc, "n", "2");
        assert!(submit(&mut doc).starts_with('1'), "{around}");
    }
}

/// VALUES-1.4: a text compares as a text, also one a case holds.
#[test]
fn a_boolean_compares_a_text_a_case_holds() {
    let doc = load(
        r#"<boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><text name="t">hi there</text></case><else><text name="t">bye</text></else></conditionalContent>
        <p name="p"><boolean>$cc.t = hi there</boolean> <boolean>$t != bye</boolean> <boolean>$t = bye or 1 = 2</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "true true false");
    assert!(doc.diagnostics().is_empty());
}
