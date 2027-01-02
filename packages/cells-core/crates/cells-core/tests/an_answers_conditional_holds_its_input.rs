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
        r#"<conditionalContent><case condition="$b"><mathInput name="mi"/><mathInput name="mj"/></case></conditionalContent><award>x</award>"#,
        r#"<conditionalContent><case condition="$b"><mathInput name="mi"/></case></conditionalContent><award><text>x</text></award>"#,
    ] {
        let doc = answer(inside);
        assert_eq!(codes(&doc), ["cells-unsupported"], "{inside}");
    }
}

/// A case may hold the awards beside its input, or no input at all; each
/// award counts while its case is shown (ANSWERS-1.3, #3709).
#[test]
fn awards_beside_the_input_in_each_case() {
    for (first, second) in [
        (
            r#"<p>x? <mathInput name="mi"/></p><award>x</award>"#,
            r#"<p>y? <mathInput name="mi"/></p><award>y</award>"#,
        ),
        (
            r#"<mathInput name="mi"/><award name="w"><when>$mi = x</when></award>"#,
            r#"<mathInput name="mi"/><group><award name="w2"><when>$mi = y</when></award></group>"#,
        ),
        (
            r#"<math name="k">x</math><mathInput name="mi"/><award>$k</award>"#,
            r#"<math name="k">y</math><mathInput name="mi"/><award>$k</award>"#,
        ),
    ] {
        let mut doc = answer(&format!(
            r#"<conditionalContent name="cc"><case condition="$b">{first}</case><else>{second}</else></conditionalContent>"#
        ));
        assert!(codes(&doc).is_empty(), "{first}: {:?}", codes(&doc));
        for (shown, right, wrong) in [(1.0, "x", "y"), (0.0, "y", "x")] {
            let cell = doc.cell("b", "value").unwrap();
            doc.request(&[cells_core::Request { cell, value: shown }]);
            type_into(&mut doc, "mi", right);
            assert_eq!(submit(&mut doc), format!("1 {right}"), "{first}");
            type_into(&mut doc, "mi", wrong);
            assert_eq!(submit(&mut doc), format!("0 {wrong}"), "{first}");
        }
    }
}

/// A case of words alone is no error, in the answer or in an extend of it.
#[test]
fn a_case_with_no_input_earns_nothing() {
    for (case, after) in [
        (r#"<mathInput name="m" prefill="1"/>"#, "<award>1</award>"),
        (r#"<mathInput prefill="1"/>"#, "<award>1</award>"),
        (r#"<mathInput name="m" prefill="1"/><award>1</award>"#, ""),
        (
            r#"<p><mathInput name="m" prefill="1"/></p><award><when>$m = 1</when></award>"#,
            "",
        ),
        (r#"<textInput prefill="1"/><award>1</award>"#, ""),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><answer name="a"><conditionalContent><case condition="$b">{case}</case><else>Not now.</else></conditionalContent>{after}</answer>
            <answer name="c" extend="$a"/><p name="p">$a.creditAchieved $c.creditAchieved $a.numResponses</p>"#
        ))
        .unwrap();
        assert!(codes(&doc).is_empty(), "{case}: {:?}", codes(&doc));
        assert_eq!(submit(&mut doc), "0 0 1", "{case}");
        let cell = doc.cell("b", "value").unwrap();
        doc.request(&[cells_core::Request { cell, value: 1.0 }]);
        submit(&mut doc);
        let c = doc.resolve_path("c").unwrap();
        doc.act(c, "submitAnswer", &[]);
        assert_eq!(text(&doc, "p"), "1 1 1", "{case}");
    }
}

/// One input in each case, by names nothing reads, is the one input.
#[test]
fn inputs_named_apart_in_the_cases() {
    let mut doc = answer(
        r#"<conditionalContent><case condition="$b"><mathInput name="m1" prefill="x"/></case><else><mathInput name="m2" prefill="y"/></else></conditionalContent><award>x</award>"#,
    );
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    assert_eq!(submit(&mut doc), "1 x");
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[cells_core::Request { cell, value: 0.0 }]);
    assert_eq!(submit(&mut doc), "0 y");
}

/// VALUES-1.4: a `<when>` compares a text a case holds with another text as
/// a text, as a `<boolean>` does.
#[test]
fn a_when_compares_a_text_a_case_holds_with_a_text() {
    for when in [
        "$m = $t",
        "$t = $m",
        "$m = <text>hi</text>",
        "not ($m != $t)",
    ] {
        for held in [
            r#"<text name="m">hi</text>"#,
            r#"<textInput name="m" prefill="hi"/>"#,
        ] {
            let mut doc = load(&format!(
                r#"<booleanInput name="b" prefill="true"/><text name="t">hi</text><conditionalContent condition="$b">{held}</conditionalContent>
                <answer name="a"><award><when>{when}</when></award></answer><p name="p">$a.creditAchieved</p>"#
            ))
            .unwrap();
            assert_eq!(submit(&mut doc), "1", "{when} {held}");
            let cell = doc.cell("b", "value").unwrap();
            doc.request(&[cells_core::Request { cell, value: 0.0 }]);
            assert_eq!(submit(&mut doc), "0", "{when} {held}");
        }
    }
}

/// A `<mathInput list>` in each case is recorded as its list, so it is
/// compared entry by entry, as one written in the answer is.
#[test]
fn a_list_input_a_case_holds_is_recorded_as_its_list() {
    for compared in ["<list>1 2</list>", r#"<sequence to="2"/>"#] {
        let mut doc = answer(&format!(
            r#"<conditionalContent><case condition="$b"><mathInput name="mi" list="true"/></case><else><mathInput name="mi" list="true"/></else></conditionalContent><award><when>$mi = {compared}</when></award>"#
        ));
        for (typed, shown) in [("1,2", "1 1, 2"), ("1", "0 1"), ("2,1", "0 2, 1")] {
            type_into(&mut doc, "mi", typed);
            assert_eq!(submit(&mut doc), shown, "{compared}");
        }
    }
}

/// Two inputs in one case that nothing reads are refused, where neither
/// could be told as the response; an input in no case is the response.
#[test]
fn inputs_in_cases_that_nothing_reads_are_refused_and_no_others() {
    let two = r#"<conditionalContent><case condition="$b"><mathInput name="i"/><mathInput name="j"/></case></conditionalContent>"#;
    assert!(codes(&answer(two)).contains(&"cells-unsupported"));
    for one in [
        r#"<mathInput name="mi"/>"#,
        r#"<p><mathInput name="mi"/></p>"#,
        r#"<label>x</label><mathInput name="mi"/>"#,
        r#"<matrixInput name="mi" numRows="2" numColumns="2"/>"#,
    ] {
        let doc = answer(one);
        assert!(!codes(&doc).contains(&"cells-unsupported"), "{one}");
    }
}
