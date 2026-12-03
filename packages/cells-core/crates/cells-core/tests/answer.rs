//! What the core builds for an `<answer>`: the inputs it reads and the one
//! it makes, a placed text response, an answer refused with its input, and
//! its responses as a record reached by name.
//! What an author sees of an answer (its credit after a submit, its forms,
//! what is refused) is its spec, `src/components/values/answer.spec.rs`.

mod common;

use cells_core::Document;
use cells_core::components::{ComponentType, prop};
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::type_into;

fn submit(doc: &mut Document, answer: &str) {
    let a = doc.resolve_path(answer).unwrap();
    doc.submit(a);
}

fn credit(doc: &Document, answer: &str) -> f64 {
    doc.value(answer, "credit").unwrap()
}

/// The inputs `answer` reads, by name.
fn inputs(doc: &Document, answer: &str) -> Vec<cells_core::CompIdx> {
    doc.answer_inputs(doc.resolve_path(answer).unwrap())
}

fn named(doc: &Document, names: &[&str]) -> Vec<cells_core::CompIdx> {
    names.iter().map(|n| doc.resolve_path(n).unwrap()).collect()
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
    doc.submit(a);
    assert_eq!(doc.value("a", "credit"), Some(1.0));
    assert_eq!(reference::check(&doc), None);
}

/// The inputs an answer reads: the one `response` names, its input child,
/// those its awards' conditions name (and then it makes none), one it
/// makes of its `<choice>`s or of nothing, whatever its label.
#[test]
fn the_inputs_an_answer_reads() {
    let doc = load(
        r#"<mathInput name="mi"/><mathInput name="x"/><mathInput name="y"/>
           <answer name="r" response="$mi">x+1</answer>
           <answer name="c"><mathInput name="mc"/>x^2</answer>
           <answer name="w"><award><when>$mi = x^2+1</when></award><award credit="0.5"><when>$mi = x^2</when></award></answer>
           <answer name="two"><award><when>$x + $y = 3</when></award></answer>
           <answer name="ch"><choiceInput name="ci"><choice credit="1">a</choice><choice>b</choice></choiceInput></answer>
           <answer name="l"><label>Enter y:</label><mathInput name="ml"/>y</answer>
           <answer name="made"><label>Pick</label><choice>cat</choice><choice credit="1">dog</choice></answer>
           <answer name="t" type="text">hello</answer>"#,
    )
    .unwrap();
    assert_eq!(inputs(&doc, "r"), named(&doc, &["mi"]));
    assert_eq!(inputs(&doc, "c"), named(&doc, &["mc"]));
    assert_eq!(
        doc.parent(doc.resolve_path("mc").unwrap()),
        doc.resolve_path("c")
    );
    assert_eq!(inputs(&doc, "w"), named(&doc, &["mi"]));
    let w = doc.resolve_path("w").unwrap();
    assert!(
        doc.children(w)
            .all(|c| !matches!(c, cells_core::Child::Component(k) if doc.component_type(k) == ComponentType::MathInput)),
        "no implicit input: the awards name theirs"
    );
    assert_eq!(inputs(&doc, "two"), named(&doc, &["x", "y"]));
    assert_eq!(
        doc.answer_responses(doc.resolve_path("two").unwrap()).len(),
        2
    );
    assert_eq!(inputs(&doc, "ch"), named(&doc, &["ci"]));
    assert_eq!(inputs(&doc, "l"), named(&doc, &["ml"]));
    let made = inputs(&doc, "made");
    assert_eq!(made.len(), 1);
    assert_eq!(doc.component_type(made[0]), ComponentType::ChoiceInput);
    let t = inputs(&doc, "t");
    assert_eq!(t.len(), 1);
    assert_eq!(doc.component_type(t[0]), ComponentType::TextInput);
    assert_eq!(doc.parent(t[0]), doc.resolve_path("t"));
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
