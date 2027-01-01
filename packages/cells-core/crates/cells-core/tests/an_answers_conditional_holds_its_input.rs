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

/// What the document says, but for labels its inputs lack.
fn codes(doc: &Document) -> Vec<&str> {
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

/// The content of an award is compared with the one input the answer has,
/// wherever it is shown (ANSWERS-1.3).
#[test]
fn an_awards_content_is_compared_with_the_input_a_case_holds() {
    let cases = |mi: &str| {
        format!(
            r#"<conditionalContent><case condition="$b"><p>One <mathInput{mi}/></p></case><else>Two <mathInput{mi}/></else></conditionalContent>"#
        )
    };
    for (mi, awards) in [
        (r#" name="mi""#, "<award>x+1</award>"),
        (r#" name="mi""#, "<award><math>x+1</math></award>"),
        (r#" name="mi""#, "x+1"),
        (
            r#" name="mi""#,
            r#"<award credit="0.5">x</award><award>$m</award>"#,
        ),
    ] {
        let mut doc = load(&format!(
            r#"<math name="m">x+1</math><booleanInput name="b" prefill="true"/><answer name="a">{}{awards}</answer>
            <p name="p">$a.creditAchieved $a.submittedResponses $a.numResponses</p>"#,
            cases(mi)
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "0 ＿ 1", "{awards}");
        type_into(&mut doc, "mi", "1+x");
        assert_eq!(submit(&mut doc), "1 1 + x 1", "{awards}");
        type_into(&mut doc, "mi", "y");
        assert_eq!(submit(&mut doc), "0 y 1", "{awards}");
        assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    }
    // One with no name, which a case may not show.
    let mut doc = answer(
        r#"<conditionalContent><case condition="$b"><mathInput/></case></conditionalContent><award>x</award>"#,
    );
    assert_eq!(submit(&mut doc), "0 ＿");
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
}

#[test]
fn a_texts_award_is_compared_with_the_text_input_an_option_holds() {
    let mut doc = answer(
        r#"<select><option><textInput name="ti"/></option></select><award>hello there</award>"#,
    );
    enter(&mut doc, "ti", "hello there");
    assert_eq!(submit(&mut doc), "1 hello there");
}

/// With several inputs, or a value of another type, it is refused, as with
/// inputs written in the answer.
#[test]
fn content_beside_two_inputs_in_cases_is_refused() {
    for inside in [
        r#"<conditionalContent><case condition="$b"><mathInput name="mi"/></case><else><mathInput name="mj"/></else></conditionalContent><award>x</award>"#,
        r#"<conditionalContent><case condition="$b"><mathInput name="mi"/></case></conditionalContent><award><text>x</text></award>"#,
    ] {
        let doc = answer(inside);
        assert_eq!(codes(&doc), ["cells-unsupported"], "{inside}");
    }
}
