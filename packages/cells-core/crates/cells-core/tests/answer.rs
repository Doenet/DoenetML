//! What the core builds for an `<answer>`: the inputs it reads and the one
//! it makes, a placed text response, and an answer refused with its input.
//! What an author sees of an answer (its credit after a submit, its forms,
//! what is refused) is its spec, `src/components/values/answer.spec.rs`.

use cells_core::Document;
use cells_core::components::{ComponentType, prop};
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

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
