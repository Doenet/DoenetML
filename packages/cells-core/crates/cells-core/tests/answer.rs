//! The forms of `<answer>`: which input is the response, what a submit
//! does, how awards combine, and what is refused.

mod common;

use cells_core::CompIdx;
use cells_core::Document;
use cells_core::components::{ComponentType, prop};
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use common::{set, type_into};

fn submit(doc: &mut Document, answer: &str) {
    let a = doc.resolve_path(answer).unwrap();
    doc.submit(a);
}

fn credit(doc: &Document, answer: &str) -> f64 {
    doc.value(answer, "credit").unwrap()
}

/// The inputs an answer reads, by component index.
fn inputs(doc: &Document, answer: &str) -> Vec<CompIdx> {
    doc.answer_inputs(doc.resolve_path(answer).unwrap())
}

#[test]
fn response_attribute_names_the_input() {
    let mut doc =
        load(r#"<mathInput name="mi"/><answer name="a" response="$mi">x+1</answer>"#).unwrap();
    assert_eq!(credit(&doc, "a"), 0.0);
    assert_eq!(inputs(&doc, "a"), vec![doc.resolve_path("mi").unwrap()]);
    type_into(&mut doc, "mi", "1+x");
    assert_eq!(credit(&doc, "a"), 0.0, "typing does not check");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 1.0);
    assert_eq!(doc.value("a", "numSubmissions"), Some(1.0));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_bare_answer_owns_an_implicit_math_input() {
    let mut doc = load(r#"<answer name="a">2x</answer>"#).unwrap();
    let a = doc.resolve_path("a").unwrap();
    let ins = doc.answer_inputs(a);
    assert_eq!(ins.len(), 1);
    let mi = ins[0];
    assert_eq!(doc.component_type(mi), ComponentType::MathInput);
    assert_eq!(
        doc.parent(mi),
        Some(a),
        "the input renders inside the answer"
    );
    assert_eq!(doc.name(mi), None);
    assert!(
        doc.is_essential(doc.comp_cells(mi)[prop::math_input::EXPR]),
        "an unbound input"
    );
    // Type into it by cell, as a renderer would.
    let h = doc.parse_math("x*2").unwrap();
    doc.request(&[cells_core::Request {
        cell: doc.comp_cells(mi)[prop::math_input::EXPR],
        value: h,
    }]);
    assert_eq!(credit(&doc, "a"), 0.0);
    doc.submit(a);
    assert_eq!(credit(&doc, "a"), 1.0);
    assert_eq!(
        doc.math_text(doc.comp_cells(a)[prop::answer::SUBMITTED]),
        "x * 2"
    );
    assert_eq!(doc.value("a", "numSubmissions"), Some(1.0));
    doc.submit(a);
    assert_eq!(doc.value("a", "numSubmissions"), Some(2.0));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn an_explicit_input_child_is_the_response() {
    let mut doc = load(r#"<answer name="a"><mathInput name="mi"/>x^2</answer>"#).unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    assert_eq!(inputs(&doc, "a"), vec![mi]);
    assert_eq!(doc.parent(mi), Some(doc.resolve_path("a").unwrap()));
    type_into(&mut doc, "mi", "x^2");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 1.0);
    type_into(&mut doc, "mi", "x^3");
    assert_eq!(credit(&doc, "a"), 1.0, "credit waits for the next submit");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 0.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn awards_with_content_take_the_most_credited() {
    let mut doc = load(
        r#"<answer name="a"><award>x+y</award><award credit="0.5">x</award><award credit="0.25" symbolicEquality>y+x</award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    let mi = doc.answer_inputs(a)[0];
    assert_eq!(doc.component_type(mi), ComponentType::MathInput);
    let typed = |doc: &mut Document, s: &str| {
        let h = doc.parse_math(s).unwrap();
        let cell = doc.comp_cells(mi)[prop::math_input::EXPR];
        doc.request(&[cells_core::Request { cell, value: h }]);
        doc.submit(a);
        credit(doc, "a")
    };
    assert_eq!(typed(&mut doc, "x"), 0.5);
    assert_eq!(typed(&mut doc, "y+x"), 1.0);
    assert_eq!(typed(&mut doc, "z"), 0.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_when_award_reads_the_submitted_response() {
    let mut doc = load(
        r#"<mathInput name="mi"/>
           <answer name="a"><award><when>$mi = x^2+1</when></award><award credit="0.5"><when>$mi = x^2</when></award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    assert_eq!(doc.answer_inputs(a), vec![mi]);
    // No implicit input: the awards name theirs.
    assert!(
        doc.children(a)
            .all(|c| !matches!(c, cells_core::Child::Component(k) if doc.component_type(k) == ComponentType::MathInput))
    );
    assert_eq!(credit(&doc, "a"), 0.0);
    type_into(&mut doc, "mi", "1+x^2");
    assert_eq!(credit(&doc, "a"), 0.0, "typing does not check");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 1.0);
    type_into(&mut doc, "mi", "x^2");
    assert_eq!(credit(&doc, "a"), 1.0, "credit waits for the next submit");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 0.5);
    type_into(&mut doc, "mi", "x");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 0.0);
    assert_eq!(doc.value("a", "numSubmissions"), Some(3.0));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_when_award_compares_as_written_under_symbolic_equality() {
    let mut doc = load(
        r#"<mathInput name="mi"/>
           <answer name="a"><award symbolicEquality><when>$mi = x^2+1</when></award></answer>
           <answer name="b" symbolicEquality simplifyOnCompare><award><when>$mi = x^2+1</when></award></answer>"#,
    )
    .unwrap();
    type_into(&mut doc, "mi", "1+x^2");
    submit(&mut doc, "a");
    submit(&mut doc, "b");
    assert_eq!(credit(&doc, "a"), 0.0, "as written, 1+x^2 is not x^2+1");
    assert_eq!(credit(&doc, "b"), 1.0, "simplified first, they agree");
}

#[test]
fn a_numeric_when_compares_the_submitted_value() {
    let mut doc = load(
        r#"<mathInput name="mi"/><numberInput name="n" value="3"/>
           <answer name="a"><award><when>$mi > $n</when></award></answer>"#,
    )
    .unwrap();
    type_into(&mut doc, "mi", "5");
    assert_eq!(credit(&doc, "a"), 0.0);
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 1.0);
    // The other side of the comparison is live.
    set(&mut doc, "n", "value", 7.0);
    assert_eq!(credit(&doc, "a"), 0.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_when_over_two_inputs_submits_both() {
    let mut doc = load(
        r#"<mathInput name="x"/><mathInput name="y"/>
           <answer name="a"><award><when>$x + $y = 3</when></award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(
        doc.answer_inputs(a),
        vec![
            doc.resolve_path("x").unwrap(),
            doc.resolve_path("y").unwrap()
        ]
    );
    assert_eq!(doc.answer_responses(a).len(), 2);
    type_into(&mut doc, "x", "1");
    type_into(&mut doc, "y", "2");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 1.0);
    type_into(&mut doc, "y", "5");
    assert_eq!(credit(&doc, "a"), 1.0);
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 0.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn an_explicit_input_child_can_be_named_by_a_when() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = 4</when></award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    assert_eq!(doc.answer_inputs(a), vec![mi]);
    type_into(&mut doc, "mi", "4");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 1.0);
}

#[test]
fn answers_with_awards_count_in_the_document_credit() {
    let mut doc = load(
        r#"<mathInput name="mi"/>
           <answer name="a"><award credit="0.5"><when>$mi = 1</when></award></answer>
           <answer name="b">2</answer>"#,
    )
    .unwrap();
    let total = |doc: &Document| doc.cells[doc.comp_cells(doc.root)[0].index()];
    assert_eq!(total(&doc), 0.0);
    type_into(&mut doc, "mi", "1");
    submit(&mut doc, "a");
    assert_eq!(total(&doc), 0.25);
}

#[test]
fn unsupported_answer_forms_are_refused() {
    let refused = |src: &str, what: &str| {
        let (code, m) = load_error(src);
        assert!(
            matches!(code, "cells-unsupported" | "doenet-e0002") && m.contains(what),
            "{src}: {code} {m}"
        );
    };
    refused(
        r#"<answer name="a" type="video">true</answer>"#,
        "type=\"video\"",
    );
    refused(
        r#"<answer name="a" numAwardsCredited="$n">x</answer>"#,
        "numAwardsCredited",
    );
    refused(
        r#"<answer name="a"><award feedback="good">x</award></answer>"#,
        "feedback",
    );
    // `<choice>`s beside other content; alone they are sugar for a
    // `<choiceInput>` (ADR 0088).
    refused(r#"<answer name="a"><choice>x</choice>y</answer>"#, "choice");
    refused(
        r#"<mathInput name="mi"/><answer name="a"><award><when><math>$mi</math> = x</when></award></answer>"#,
        "math",
    );
    refused(r#"<answer name="a"/>"#, "nothing to check");
    refused(r#"<award>x</award>"#, "outside an <answer>");
    refused(
        r#"<answer name="a"><award><when>1=1</when>x</award></answer>"#,
        "both",
    );
}

// The value type of an answer's props follows its form: a choice answer's
// `submitted` is an index, not an expression, so a math reading it is
// numeric rather than an `Evaluate` of handle 0 (a panic, once).
#[test]
fn a_math_of_a_choice_answers_submitted_is_a_number() {
    let mut doc = load(
        r#"<answer name="a"><choiceInput name="ci">
  <choice credit="1">cat</choice><choice>dog</choice>
</choiceInput></answer>
<math name="mm">$a.submitted</math>"#,
    )
    .unwrap();
    set(&mut doc, "ci", "selectedIndex", 2.0);
    submit(&mut doc, "a");
    assert_eq!(doc.value("mm", "value"), Some(2.0));
}

// A text answer's response is a text, never its string id: in math the
// number it writes (none for `hello`), and in a condition a text, which
// ordered against a number can never hold (D58), as `$t` of a `<text>` is.
#[test]
fn a_text_answers_response_is_read_as_a_text() {
    let doc = load(
        r#"<answer name="a" type="text"><textInput name="ti" prefill="hello"/><award>yes</award></answer>
<number name="n">$a.response + 1</number>
<boolean name="b">$a.response > 3</boolean>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error)
    );
    assert!(cells_core::program::is_missing(
        doc.value("n", "value").unwrap()
    ));
    assert!(cells_core::program::is_missing(
        doc.value("b", "value").unwrap()
    ));
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-type-mix-order")
    );
}

/// Type `s` into text input `ti`: intern, then request the id.
fn type_text(doc: &mut Document, ti: CompIdx, s: &str) {
    let id = doc.intern(s);
    let cell = doc.comp_cells(ti)[prop::text_input::VALUE];
    doc.request(&[cells_core::Request { cell, value: id }]);
}

// A text answer with no input of its own types into one it makes (ADR
// 0067), and compares texts as the current core does: trimmed, the first
// run of white space one space.
#[test]
fn a_bare_text_answer_owns_an_implicit_text_input() {
    let mut doc = load(r#"<answer name="a" type="text">hello there</answer>"#).unwrap();
    let a = doc.resolve_path("a").unwrap();
    let ins = doc.answer_inputs(a);
    assert_eq!(ins.len(), 1);
    let ti = ins[0];
    assert_eq!(doc.component_type(ti), ComponentType::TextInput);
    assert_eq!(doc.parent(ti), Some(a));
    for (typed, expected) in [
        (" hello there ", 1.0),
        ("hellothere", 0.0),
        ("hello  there", 1.0),
        ("Hello there", 0.0),
    ] {
        type_text(&mut doc, ti, typed);
        submit(&mut doc, "a");
        assert_eq!(credit(&doc, "a"), expected, "{typed:?}");
    }
    assert_eq!(doc.value("a", "numSubmissions"), Some(4.0));
    assert_eq!(reference::check(&doc), None);
}

// Its content may be one reference to a text, and its awards need no
// input child either.
#[test]
fn a_text_answer_reads_a_reference_and_awards_without_an_input() {
    let mut doc = load(
        r#"<text name="h">hello there</text><answer name="a" type="text">$h</answer>
<answer name="b" type="text"><award>  yes </award><award credit="0.5">maybe</award></answer>"#,
    )
    .unwrap();
    let ti = inputs(&doc, "a")[0];
    type_text(&mut doc, ti, "hello  there ");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 1.0);
    let ti = inputs(&doc, "b")[0];
    type_text(&mut doc, ti, "MAYBE");
    submit(&mut doc, "b");
    assert_eq!(credit(&doc, "b"), 0.0, "case matters");
    type_text(&mut doc, ti, "maybe");
    submit(&mut doc, "b");
    assert_eq!(credit(&doc, "b"), 0.5);
    type_text(&mut doc, ti, " yes");
    submit(&mut doc, "b");
    assert_eq!(credit(&doc, "b"), 1.0);
}

// Text and references together are their texts one after the other, the
// white space between them kept, in an answer's content and an award's.
#[test]
fn a_text_answers_content_joins_text_and_references() {
    let mut doc = load(
        r#"<text name="h">hello</text><text name="t">there</text>
<answer name="a" type="text">$h $t</answer>
<answer name="b" type="text"><award>$h there</award></answer>
<answer name="c" type="text">$h$t</answer>"#,
    )
    .unwrap();
    for (answer, typed, expected) in [
        ("a", "hello there", 1.0),
        ("a", "hellothere", 0.0),
        ("b", "hello there", 1.0),
        ("c", "hellothere", 1.0),
    ] {
        let ti = inputs(&doc, answer)[0];
        type_text(&mut doc, ti, typed);
        submit(&mut doc, answer);
        assert_eq!(credit(&doc, answer), expected, "{answer} {typed:?}");
    }
}

// A `<text>` child makes an answer a text answer, and an award's `<text>`
// child is its content; in a math answer's award one is refused.
#[test]
fn a_text_child_is_a_text_answers_content() {
    let mut doc = load(
        r#"<answer name="a"><text>hello there</text></answer>
<answer name="b" type="text"><award><text>  yes </text></award></answer>
<answer name="c" type="text"><text>no</text></answer>"#,
    )
    .unwrap();
    for (answer, typed) in [("a", "hello there"), ("b", "yes"), ("c", "no")] {
        let ti = inputs(&doc, answer)[0];
        assert_eq!(doc.component_type(ti), ComponentType::TextInput);
        type_text(&mut doc, ti, typed);
        submit(&mut doc, answer);
        assert_eq!(credit(&doc, answer), 1.0, "{answer}");
    }
    let (_, m) = load_error(r#"<answer name="a"><award><text>x</text></award></answer>"#);
    assert!(m.contains("a <text> in an <award> of a math answer"), "{m}");
    let (_, m) = load_error(r#"<answer name="a" type="math"><text>x</text></answer>"#);
    assert!(m.contains("a <text> inside an <answer>"), "{m}");
}

// `caseInsensitiveMatch` on a text answer compares lower-cased.
#[test]
fn a_text_answer_may_match_without_case() {
    let mut doc =
        load(r#"<answer name="a" type="text" caseInsensitiveMatch>Hello there!</answer>"#).unwrap();
    let ti = inputs(&doc, "a")[0];
    type_text(&mut doc, ti, "hello THERE!");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 1.0);
}

// Placed in a paragraph, a text answer's response shows as its text.
#[test]
fn a_placed_text_response_renders_its_text() {
    let doc = load(
        r#"<answer name="a" type="text"><textInput name="ti" prefill="hello"/><award>yes</award></answer>
<p name="p1">$a.response</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p1").unwrap()), "hello");
}

// Every form of answer reads a referenced `weight` the same way.
#[test]
fn a_referenced_weight_reaches_choice_and_text_answers() {
    let doc = load(
        r#"<number name="w">3</number>
<answer name="c" weight="$w"><choiceInput><choice credit="1">cat</choice><choice>dog</choice></choiceInput></answer>
<answer name="t" type="text" weight="$w"><textInput/><award>yes</award></answer>"#,
    )
    .unwrap();
    assert_eq!(doc.value("c", "weight"), Some(3.0));
    assert_eq!(doc.value("t", "weight"), Some(3.0));
}

// An answer whose input carries an attribute nothing reads: the input is
// boxed (ADR 0021), and the answer is refused with it, as any reader of a
// box is, never a panic in the check (once a debug assertion in
// `TemplateGraph::port`).
#[test]
fn an_answer_whose_input_is_refused_is_refused() {
    for src in [
        r#"<answer name="a" type="text"><textInput name="ti" bogus="400px" /><award>concave</award></answer><number name="n">3</number>"#,
        r#"<answer name="a"><choiceInput bogusOrder><choice>a</choice><choice credit="1">b</choice></choiceInput></answer><number name="n">3</number>"#,
        r#"<answer name="a"><mathInput name="mi" bogus="1"/><award>x</award></answer><number name="n">3</number>"#,
        r#"<answer name="a"><choiceInput><choice bogus>a</choice><choice credit="1">b</choice></choiceInput></answer><number name="n">3</number>"#,
    ] {
        let doc = load(src).unwrap();
        assert_eq!(doc.value("n", "value"), Some(3.0), "{src}");
        let a = doc.resolve_path("a").unwrap();
        assert_eq!(doc.component_type(a), ComponentType::Error, "{src}");
        let errs: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code == "cells-unsupported-attribute")
            .collect();
        assert_eq!(errs.len(), 1, "{src}: {:?}", doc.diagnostics());
        assert!(errs[0].message.contains("'bogus"), "{}", errs[0].message);
        let dast =
            cells_core::dast::load(cells_core::testing::test_utils::dast_json(src).as_bytes())
                .unwrap();
        let mut diagnosed: Vec<_> = cells_core::diagnose(&dast)
            .into_iter()
            .map(|d| (d.code, d.node))
            .collect();
        let mut loaded: Vec<_> = doc.diagnostics().iter().map(|d| (d.code, d.node)).collect();
        diagnosed.sort();
        loaded.sort();
        assert_eq!(diagnosed, loaded, "{src}");
    }
}

// D55, ADR 0076 §4: an answer's type follows its input. With no `type`,
// an answer whose input is a `<textInput>` is a text answer, and one
// whose input is a `<booleanInput>` a boolean answer.
#[test]
fn an_answers_type_follows_its_input() {
    let mut doc = load(
        r#"<answer name="a"><textInput name="ti"/><award><text>hello</text></award></answer>
           <answer name="b"><booleanInput name="bi"/><award><boolean>true</boolean></award></answer>
           <answer name="c"><textInput name="tc"/>x</answer>"#,
    )
    .unwrap();
    let ti = doc.resolve_path("ti").unwrap();
    type_text(&mut doc, ti, "hello");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 1.0);
    type_text(&mut doc, ti, "bye");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 0.0);
    submit(&mut doc, "b");
    assert_eq!(credit(&doc, "b"), 0.0);
    set(&mut doc, "bi", "value", 1.0);
    submit(&mut doc, "b");
    assert_eq!(credit(&doc, "b"), 1.0);
    let tc = doc.resolve_path("tc").unwrap();
    type_text(&mut doc, tc, "x");
    submit(&mut doc, "c");
    assert_eq!(credit(&doc, "c"), 1.0);
    assert_eq!(reference::check(&doc), None);
}

/// `forAnswer` (ADR 0094): the inputs outside an answer that name it are
/// its inputs, a response each, in document order; a reference its whens
/// read is a response only where `referencesAreResponses` names it; an
/// input naming no answer is ignored; an answer with content compares its
/// first `forAnswer` input.
#[test]
fn for_answer_inputs_are_the_answers_inputs() {
    let mut doc = load(
        r#"<mathInput name="mi1" forAnswer="$ans1"/><mathInput name="mi2" forAnswer="$ans1"/>
           <math name="a">x</math><math name="b">y</math>
           <answer name="ans1"><award><when>$mi1=$a and $mi2=$b</when></award></answer>
           <mathInput name="mi3" forAnswer="$nothing"/><mathInput name="mi4" forAnswer="$ans2"/>
           <mathInput name="mi5"/>
           <answer name="ans2"><award referencesAreResponses="$mi5"><when>$mi3=$a and $mi4=$b and $mi5=$a</when></award></answer>
           <mathInput name="mi6" forAnswer="$ans3"/>
           <answer name="ans3">x+1</answer>"#,
    )
    .unwrap();
    let id = |doc: &Document, n: &str| doc.resolve_path(n).unwrap();
    assert_eq!(inputs(&doc, "ans1"), vec![id(&doc, "mi1"), id(&doc, "mi2")]);
    assert_eq!(inputs(&doc, "ans2"), vec![id(&doc, "mi4"), id(&doc, "mi5")]);
    assert_eq!(inputs(&doc, "ans3"), vec![id(&doc, "mi6")]);
    type_into(&mut doc, "mi1", "x");
    type_into(&mut doc, "mi2", "y");
    submit(&mut doc, "ans1");
    assert_eq!(credit(&doc, "ans1"), 1.0);
    type_into(&mut doc, "mi6", "x+1");
    submit(&mut doc, "ans3");
    assert_eq!(credit(&doc, "ans3"), 1.0);
    assert_eq!(reference::check(&doc), None);
}

/// An answer's inputs of more than one type give its awards no one type
/// to compare (D55, ADR 0076 §4): an error at each award, naming the
/// chain from the award to the inputs.
#[test]
fn inputs_of_several_types_are_an_error_naming_the_chain() {
    let doc = load(
        r#"<answer name="a"><mathInput name="m"/><booleanInput name="b"/>
             <award><when>$m=1</when></award><award><when>$b</when></award></answer>"#,
    )
    .unwrap();
    let errors: Vec<&str> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-type-several")
        .map(|d| d.message.as_str())
        .collect();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors[0].contains("<award>'s content takes the type of <answer name=\"a\">'s content")
            && errors[0].contains("(<boolean>, <math>)"),
        "{}",
        errors[0]
    );
}

/// An answer's responses are a record reached by name (D84): a field is
/// the path to the input from the answer; the singular names the one
/// response of an answer that has one; a field naming none is
/// `doenet-e0101`, the singular of several `doenet-e0102`, and an index
/// after the record is refused.
#[test]
fn an_answers_responses_are_reached_by_name() {
    let text = |doc: &Document, n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    let mut doc = load(
        r#"<answer name="a"><mathInput name="m1"/><mathInput name="m2"/>
             <award><when>$m1 = 1 and $m2 = 2</when></award></answer>
           <answer name="b"><mathInput name="mb"/><award>x</award></answer>
           <math name="r1">$a.submittedResponses.m1</math>
           <math name="r2">$a.currentResponses.m2</math>
           <math name="rb">$b.submittedResponse</math>
           <math name="rbf">$b.submittedResponses.mb</math>"#,
    )
    .unwrap();
    type_into(&mut doc, "m1", "1");
    type_into(&mut doc, "m2", "2");
    assert_eq!(text(&doc, "r2"), "2");
    assert_eq!(text(&doc, "r1"), "＿");
    submit(&mut doc, "a");
    assert_eq!(text(&doc, "r1"), "1");
    type_into(&mut doc, "mb", "x");
    submit(&mut doc, "b");
    assert_eq!(text(&doc, "rb"), "x");
    assert_eq!(text(&doc, "rbf"), "x");
    let codes = |src: &str| -> Vec<String> {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .map(|d| d.code.to_string())
            .collect()
    };
    let two = r#"<answer name="a"><mathInput name="m1"/><mathInput name="m2"/>
             <award><when>$m1 = 1 and $m2 = 2</when></award></answer>"#;
    assert!(
        codes(&format!(r#"{two}<math>$a.submittedResponse</math>"#))
            .contains(&"doenet-e0102".to_string())
    );
    assert!(
        codes(&format!(
            r#"{two}<math name="z">1</math><math>$a.submittedResponses.z</math>"#
        ))
        .contains(&"doenet-e0101".to_string())
    );
    assert!(
        codes(&format!(r#"{two}<math>$a.submittedResponses[1]</math>"#))
            .contains(&"cells-banned".to_string())
    );
}

/// A field of an answer's responses is the path to its input from the
/// answer (`.sec.m`); every input written in an answer that makes
/// responses is one of them, read by its awards or not (D84 item 8); and
/// each response's source is named for a host (item 6).
#[test]
fn a_field_is_a_path_and_every_written_input_is_a_response() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="m1"/><mathInput name="m2"/>
             <award><when>$m1 = 1</when></award></answer>
           <math name="r2">$a.submittedResponses.m2</math>
           <answer name="b"><mathInput name="mb"/><award>x</award></answer>"#,
    )
    .unwrap();
    type_into(&mut doc, "m2", "7");
    submit(&mut doc, "a");
    assert_eq!(doc.rendered_text(doc.resolve_path("r2").unwrap()), "7");
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(
        doc.answer_response_names(a),
        [Some("m1".to_string()), Some("m2".to_string())]
    );
    let b = doc.resolve_path("b").unwrap();
    assert_eq!(doc.answer_response_names(b), [Some("mb".to_string())]);
    // A path through a named element outside the answer (a `forAnswer`
    // input in a section).
    let doc = load(
        r#"<section name="s"><mathInput name="m" forAnswer="$a"/></section>
           <answer name="a"><award><when>$s.m = 1</when></award></answer>
           <math name="r">$a.currentResponses.s.m</math>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().all(|d| d.code != "doenet-e0101"),
        "{:?}",
        doc.diagnostics()
    );
}

/// Inputs inside content, a group or a `<repeat>` in an answer are its
/// inputs (D84 item 8): a `<when>` reads each one's submitted copy, an
/// input in a repeat one per iteration, and a field reaches it by its
/// path from the answer, an index included (`.r[2].mi`).
#[test]
fn inputs_inside_composites_in_an_answer_are_its_responses() {
    let mut doc = load(
        r#"<answer name="g"><group name="grp"><mathInput name="gi"/></group>
             <award><when>$grp.gi = 1</when></award></answer>
           <math name="gr">$g.submittedResponses.grp.gi</math>
           <answer name="p"><p>Type: <mathInput name="pi"/></p><award>x</award></answer>
           <answer name="a"><repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat>
             <award><when>$r[1].mi = 1 and $r[2].mi = 2</when></award></answer>
           <math name="s2">$a.submittedResponses.r[2].mi</math>
           <math name="c1">$a.currentResponses.r[1].mi</math>"#,
    )
    .unwrap();
    let text = |doc: &Document, n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    type_into(&mut doc, "gi", "1");
    submit(&mut doc, "g");
    assert_eq!(credit(&doc, "g"), 1.0);
    assert_eq!(text(&doc, "gr"), "1");
    type_into(&mut doc, "pi", "x");
    submit(&mut doc, "p");
    assert_eq!(credit(&doc, "p"), 1.0);
    type_into(&mut doc, "r[1].mi", "1");
    type_into(&mut doc, "r[2].mi", "2");
    // Credit follows the submitted copies, not what is typed.
    assert_eq!(credit(&doc, "a"), 0.0);
    assert_eq!(text(&doc, "c1"), "1");
    assert_eq!(text(&doc, "s2"), "＿");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 1.0);
    assert_eq!(text(&doc, "s2"), "2");
    type_into(&mut doc, "r[2].mi", "3");
    submit(&mut doc, "a");
    assert_eq!(credit(&doc, "a"), 0.0);
    // Each response's source, named as a field reaches it.
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(
        doc.answer_response_names(a),
        [Some("r[1].mi".to_string()), Some("r[2].mi".to_string())]
    );
    assert_eq!(reference::check(&doc), None);
}
