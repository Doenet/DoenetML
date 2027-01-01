//! What the core builds for an `<answer>`: the inputs it reads and the one
//! it makes, a placed text response, an answer refused with its input, the
//! inputs of several types its whens read, text comparisons joined, and the names of its
//! responses for a host.
//! What an author sees of an answer (its credit after a submit, its forms,
//! its responses reached by name, what is refused) is its spec,
//! `src/components/values/answer.spec.rs`.

mod common;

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

// An answer whose input carries an attribute nothing reads: the attribute
// is an error, and the input is made without it (DIAGNOSTICS-2.8), so the
// answer works; never a panic in the check (once a debug assertion in
// `TemplateGraph::port`, when the input was boxed).
#[test]
fn an_answer_whose_input_has_an_attribute_nothing_reads_works() {
    for src in [
        r#"<answer name="a" type="text"><textInput name="ti" bogus="400px" /><award>concave</award></answer><number name="n">3</number>"#,
        r#"<answer name="a"><choiceInput bogusOrder><choice>a</choice><choice credit="1">b</choice></choiceInput></answer><number name="n">3</number>"#,
        r#"<answer name="a"><mathInput name="mi" bogus="1"/><award>x</award></answer><number name="n">3</number>"#,
        r#"<answer name="a"><choiceInput><choice bogus>a</choice><choice credit="1">b</choice></choiceInput></answer><number name="n">3</number>"#,
    ] {
        let doc = load(src).unwrap();
        assert_eq!(doc.value("n", "value"), Some(3.0), "{src}");
        let a = doc.resolve_path("a").unwrap();
        assert_eq!(doc.component_type(a), ComponentType::Answer, "{src}");
        let errs: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code == "doenet-e0004")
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
/// its inputs, in document order; a reference its whens read is an input
/// only where `referencesAreResponses` names it; an input naming no answer
/// is ignored. The credits are in the answer's spec.
#[test]
fn for_answer_inputs_are_the_answers_inputs() {
    let doc = load(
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
    // Its content is compared with an input it adds (ANSWERS-1.3).
    let ans3 = inputs(&doc, "ans3");
    assert!(ans3.contains(&id(&doc, "mi6")));
    assert_eq!(ans3.len(), 2);
}

/// An answer's inputs of more than one type are no type of the answer when
/// every award is decided by a `<when>` (ANSWERS-1.3: what a `<when>` reads is not
/// part of the type), as types.md's `<mathInput>` and
/// `<textInput>` read by `$mi = x and $ti = hi` (VALUES-1.4). An award
/// with content there is compared with none of them: a warning at it.
#[test]
fn inputs_of_several_types_are_read_by_whens() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"/><textInput name="ti"/>
             <award><when>$mi = x and $ti = hi</when></award></answer>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a")),
        "{:?}",
        doc.diagnostics()
    );
    let a = doc.resolve_path("a").unwrap();
    for (m, w, credit) in [
        ("x", "hi", 1.0),
        ("y", "hi", 0.0),
        ("x", "ho", 0.0),
        ("x", "hi", 1.0),
    ] {
        common::type_into(&mut doc, "mi", m);
        let id = doc.intern(w);
        common::set(&mut doc, "ti", "value", id);
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(credit), "{m} {w}");
    }
    assert_eq!(reference::check(&doc), None);
    let doc = load(
        r#"<answer name="a"><mathInput name="m"/><textInput name="t"/><award>1</award></answer>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-w0206"),
        "{:?}",
        doc.diagnostics()
    );
}

/// Text comparisons joined by `and`, `or`, `not` and parentheses in a text
/// answer's `<when>` (VALUES-1.4), each compared as a text.
#[test]
fn text_comparisons_join() {
    for (when, holds) in [
        ("$ti = hello or $ti = bye", [true, true, false]),
        ("not ($ti = hello) and $ti != bye", [false, false, true]),
        (
            "($ti = hello || $ti = bye) && $ti != bye",
            [true, false, false],
        ),
    ] {
        let mut doc = load(&format!(
            r#"<answer name="a"><textInput name="ti"/><award><when>{when}</when></award></answer>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code.starts_with("doenet-a")),
            "{when}: {:?}",
            doc.diagnostics()
        );
        let a = doc.resolve_path("a").unwrap();
        for (word, holds) in ["hello", "bye", "nope"].into_iter().zip(holds) {
            let id = doc.intern(word);
            common::set(&mut doc, "ti", "value", id);
            doc.submit(a);
            let credit = if holds { 1.0 } else { 0.0 };
            assert_eq!(
                doc.value("a", "creditAchieved"),
                Some(credit),
                "{when}: {word}"
            );
        }
    }
}

/// Each response's source is named for a host (ANSWERS-1.2) as a field
/// reaches it: the path to its input from the answer, an index included
/// (`r[2].mi`), for every input written in the answer (item 8). What the
/// fields hold is in the answer's spec.
#[test]
fn each_response_is_named_by_its_path_from_the_answer() {
    let names = |doc: &Document, n: &str| doc.answer_response_names(doc.resolve_path(n).unwrap());
    let doc = load(
        r#"<answer name="a"><mathInput name="m1"/><mathInput name="m2"/>
             <award><when>$m1 = 1</when></award></answer>
           <math name="r2">$a.submittedResponses.m2</math>
           <answer name="b"><mathInput name="mb"/><award>x</award></answer>"#,
    )
    .unwrap();
    assert_eq!(
        names(&doc, "a"),
        [Some("m1".to_string()), Some("m2".to_string())]
    );
    assert_eq!(names(&doc, "b"), [Some("mb".to_string())]);
    let doc = load(
        r#"<answer name="a"><repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat>
             <award><when>$r[1].mi = 1 and $r[2].mi = 2</when></award></answer>
           <math name="s2">$a.submittedResponses.r[2].mi</math>"#,
    )
    .unwrap();
    assert_eq!(
        names(&doc, "a"),
        [Some("r[1].mi".to_string()), Some("r[2].mi".to_string())]
    );
    assert_eq!(reference::check(&doc), None);
}

/// A `<when>` in a text answer's award (ADR 0076 step 6): its `$ti` is the
/// submitted text, so its credit changes on submit alone; an answer of a
/// `<textInput>` with no `type` is a text answer too (ANSWERS-1.3).
#[test]
fn a_when_in_a_text_answer_reads_the_submitted_text() {
    for kind in [r#" type="text""#, ""] {
        let mut doc = load(&format!(
            r#"<answer name="a"{kind}><textInput name="ti"/><award><when>$ti = hello</when></award><award credit="0.5"><when>$ti != hello</when></award></answer>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code.starts_with("doenet-a")),
            "{:?}",
            doc.diagnostics()
        );
        let a = doc.resolve_path("a").unwrap();
        for (word, credit) in [("hello", 1.0), ("hi", 0.5), ("hello", 1.0)] {
            let before = doc.value("a", "creditAchieved");
            let id = doc.intern(word);
            common::set(&mut doc, "ti", "value", id);
            assert_eq!(
                doc.value("a", "creditAchieved"),
                before,
                "{kind} {word}: before submit"
            );
            doc.submit(a);
            assert_eq!(
                doc.value("a", "creditAchieved"),
                Some(credit),
                "{kind} {word}"
            );
        }
        assert_eq!(reference::check(&doc), None);
    }
}

/// A reference to a list with no entries yet (a list response before its
/// first submission, a draw of no categories) loads as the missing value,
/// never a panic (exit criterion 5).
#[test]
fn a_reference_to_an_empty_list_loads_as_missing() {
    for src in [
        r#"<answer name="a" matchBlanks><mathInput name="mi" list/><choiceInput name="ci" selectMultiple><choice>p</choice><choice>q</choice></choiceInput><award><when>true</when></award></answer>
           <p>[$a.submittedResponses.mi] [$a.submittedResponses.ci]</p>"#,
        r#"<answer name="a"><mathInput name="mi"/><choiceInput name="ci" selectMultiple><choice>p</choice><choice>q</choice></choiceInput><award><when>$mi = x</when></award></answer>
           <p>$a.submittedResponses.mi | $a.submittedResponses.ci</p>"#,
        r#"<p>a<sampleMultivariateRandomNumber name="s" type="hypergeometric" numDraws="0"/>b</p>
           <p>|$s.numItems|$s.numCategories|$s.means|$s.variances|</p>"#,
    ] {
        load(src).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    }
}

/// The input an answer adds takes a list where the answer's content, or
/// an award's, is one (ANSWERS-1.8): a `<list>`, written unordered or
/// not, or values separated by commas. A list typed into it is compared
/// whole.
#[test]
fn an_answer_whose_content_is_a_list_adds_a_list_input() {
    for (src, typed) in [
        (
            r#"<answer name="a"><label>Enter</label><list>1 2 3</list></answer>"#,
            "1,2,3",
        ),
        (
            r#"<answer name="a"><list unordered>1 2 3</list></answer>"#,
            "3,2,1",
        ),
        (r#"<answer name="a">1, 2</answer>"#, "1,2"),
        (
            r#"<answer name="a"><award><list>1 2</list></award></answer>"#,
            "1,2",
        ),
    ] {
        let mut doc = load(src).unwrap();
        let a = doc.resolve_path("a").unwrap();
        let input = inputs(&doc, "a")[0];
        assert!(doc.takes_list(input), "{src}");
        let cell = doc.prop_cells(input, "expr").unwrap()[0];
        let value = doc.parse_math_for(input, typed).unwrap();
        doc.request(&[cells_core::Request { cell, value }]);
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(1.0), "{src}");
    }
    let doc = load(r#"<answer name="a">x</answer>"#).unwrap();
    assert!(!doc.takes_list(inputs(&doc, "a")[0]));
}

/// A text answer whose content is a list of texts compares with the
/// list's text, its entries joined, as the current core reads it: no
/// longer an arity error at the answer.
#[test]
fn a_text_answer_whose_content_is_a_list_compares_its_text() {
    for (src, typed, credit) in [
        (
            r#"<textList name="b">0b 1 0 1</textList><answer name="a" type="text">$b</answer>"#,
            "0b, 1, 0, 1",
            1.0,
        ),
        (
            r#"<textList name="b">0b 1 0 1</textList><answer name="a" type="text">$b</answer>"#,
            "0b, 1, 0, 0",
            0.0,
        ),
    ] {
        let mut doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code != "cells-arity-mismatch"),
            "{:?}",
            doc.diagnostics()
        );
        let a = doc.resolve_path("a").unwrap();
        let input = inputs(&doc, "a")[0];
        let cell = doc.prop_cells(input, "value").unwrap()[0];
        let value = doc.intern(typed);
        doc.request(&[cells_core::Request { cell, value }]);
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(credit), "{typed}");
    }
}

/// Choice inputs written outside the answer with `forAnswer` (a real
/// document's ordering question) are read, no unsupported attribute: the
/// answer's when compares the choices chosen.
#[test]
fn choice_inputs_for_an_answer_are_compared_by_its_when() {
    let src = r#"<choiceInput name="ds1" forAnswer="$ans"><choice>A</choice><choice>B</choice><choice>C</choice></choiceInput>
    <choiceInput name="ds2" forAnswer="$ans"><choice>A</choice><choice>B</choice><choice>C</choice></choiceInput>
    <answer name="ans"><award><when>$ds1 = C and $ds2 = B</when></award></answer>"#;
    for (first, credit) in [(3.0, 1.0), (1.0, 0.0)] {
        let mut doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| !d.code.starts_with("cells")),
            "{:?}",
            doc.diagnostics()
        );
        for (name, k) in [("ds1", first), ("ds2", 2.0)] {
            let input = doc.resolve_path(name).unwrap();
            doc.act(input, "updateSelectedIndices", &[k]);
        }
        doc.submit(doc.resolve_path("ans").unwrap());
        assert_eq!(doc.value("ans", "creditAchieved"), Some(credit));
    }
}

/// A choice input written outside its answer with `forAnswer` is an
/// input of the answer (ADR 0094, amended): under `colorInputsSeparately`
/// the award reading it gives it its own credit (#3879).
#[test]
fn a_choice_input_for_an_answer_takes_its_awards_credit() {
    let mut doc = load(
        r#"<choiceInput name="ci" forAnswer="$ans"><choice>A</choice><choice>B</choice></choiceInput>
        <mathInput name="mi" forAnswer="$ans"/>
        <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
          <award credit="0.5"><when>$ci = B</when></award>
          <award credit="0.5"><when>$mi = x</when></award>
        </answer>"#,
    )
    .unwrap();
    let (a, ci, mi) = (
        doc.resolve_path("ans").unwrap(),
        doc.resolve_path("ci").unwrap(),
        doc.resolve_path("mi").unwrap(),
    );
    // In the order the awards read them.
    assert_eq!(doc.answer_inputs(a), vec![ci, mi]);
    doc.act(ci, "updateSelectedIndices", &[2.0]);
    doc.submit(a);
    assert_eq!(doc.value("ans", "creditAchieved"), Some(0.5));
    let credit = |doc: &Document, input| {
        let cell = doc.answer_input_credit(a, input).unwrap();
        doc.cells[cell.index()]
    };
    assert_eq!(credit(&doc, ci), 1.0);
    assert_eq!(credit(&doc, mi), 0.0);
}

/// An answer holding a choice input whose awards each decide by a
/// `<when>` credits as the whens say (#3754), and nothing chosen earns
/// nothing, though `!=` holds of it (ANSWERS-1.9).
#[test]
fn a_choice_input_with_awards_decided_by_whens() {
    let mut doc = load(
        r#"<answer name="a"><choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
        <award><when>$ci.selectedIndex != 1</when></award></answer>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells")),
        "{:?}",
        doc.diagnostics()
    );
    let (a, ci) = (
        doc.resolve_path("a").unwrap(),
        doc.resolve_path("ci").unwrap(),
    );
    doc.submit(a);
    assert_eq!(
        doc.value("a", "creditAchieved"),
        Some(0.0),
        "nothing chosen"
    );
    doc.act(ci, "updateSelectedIndices", &[2.0]);
    doc.submit(a);
    assert_eq!(doc.value("a", "creditAchieved"), Some(1.0));
    doc.act(ci, "updateSelectedIndices", &[1.0]);
    doc.submit(a);
    assert_eq!(doc.value("a", "creditAchieved"), Some(0.0));
}

/// A copied award's `<when>` reads its references under the copy (ADR
/// 0130): each answer holding the when, written or copied, credits from
/// its own submission, and an award in a `<setup>` copied into several
/// answers is each one's own (#3705).
#[test]
fn a_copied_award_with_a_when_credits_from_its_own_answer() {
    let mut doc = load(
        r#"<mathInput name="mi"/>
        <answer name="a1"><award name="aw1"><when>$mi = 2</when></award></answer>
        <answer name="a2"><award copy="$aw1"/></answer>
        <setup><award name="aw"><when>$mi = 2</when></award></setup>
        <answer name="b"><award copy="$aw" credit="0.5"/></answer>"#,
    )
    .unwrap();
    let credits =
        |doc: &Document| ["a1", "a2", "b"].map(|a| doc.value(a, "creditAchieved").unwrap());
    common::type_into(&mut doc, "mi", "2");
    let a1 = doc.resolve_path("a1").unwrap();
    doc.submit(a1);
    assert_eq!(credits(&doc), [1.0, 0.0, 0.0]);
    for a in ["a2", "b"] {
        let a = doc.resolve_path(a).unwrap();
        doc.submit(a);
    }
    assert_eq!(credits(&doc), [1.0, 1.0, 0.5]);
    common::type_into(&mut doc, "mi", "3");
    let a2 = doc.resolve_path("a2").unwrap();
    doc.submit(a2);
    assert_eq!(credits(&doc), [1.0, 0.0, 0.5]);
}

/// An answer holding a copy of an award types as the written-out award
/// would: a copied `<text>` makes a text input, a copied `<boolean>` a
/// boolean one, and a copy of a lone `<when>` with content of its own
/// compares that content (COPIES-1.1, #3705).
#[test]
fn an_answer_holding_a_copied_award_gets_its_input() {
    let mut doc = load(
        r#"<setup><award name="text"><text>hi</text></award><award name="boolean"><boolean>true</boolean></award><award name="when"><when>$mi = 2</when></award></setup><mathInput name="mi"/>
        <answer name="t"><award copy="$text"/></answer>
        <answer name="b"><award copy="$boolean"/></answer>
        <answer name="w"><award copy="$when"><text>hi</text></award></answer>"#,
    )
    .unwrap();
    let kinds: Vec<_> = ["t", "b", "w"]
        .iter()
        .map(|a| doc.component_type(inputs(&doc, a)[0]).tag())
        .collect();
    assert_eq!(kinds, ["textInput", "booleanInput", "textInput"]);
    for a in ["t", "w"] {
        let input = inputs(&doc, a)[0];
        let id = doc.typed_text("hi");
        doc.act(input, "updateImmediateValue", &[id]);
        doc.act(input, "updateValue", &[]);
    }
    let b = inputs(&doc, "b")[0];
    let value = doc.prop_cells(b, "value").unwrap()[0];
    doc.request(&[cells_core::Request {
        cell: value,
        value: 1.0,
    }]);
    for a in ["t", "b", "w"] {
        let x = doc.resolve_path(a).unwrap();
        doc.submit(x);
        assert_eq!(doc.value(a, "creditAchieved"), Some(1.0), "{a}");
    }
}

/// An input `referencesAreResponses` names that no reference in the
/// `<when>` names is no response: the answer records none, so its empty
/// value takes no credit away, and the when reads its input live
/// (ANSWERS-2.1, #3705).
#[test]
fn an_input_named_as_a_response_that_no_when_reads_is_none() {
    let mut doc = load(
        r#"<mathInput name="mi"/><mathInput name="mi2"/>
        <answer name="b"><award referencesAreResponses="$mi2"><when>$mi = 2</when></award></answer>"#,
    )
    .unwrap();
    common::type_into(&mut doc, "mi", "2");
    let b = doc.resolve_path("b").unwrap();
    doc.submit(b);
    assert_eq!(doc.value("b", "creditAchieved"), Some(1.0));
}

/// An answer holding an input and no award draws its input and earns
/// nothing, whatever the input's type (#2928, CORE-REQUESTS 131).
#[test]
fn an_answer_holding_an_input_and_nothing_to_check_earns_nothing() {
    let mut doc = load(
        r#"<answer name="m" showPreview><mathInput name="mi"/></answer>
        <answer name="t"><textInput name="ti"/></answer>
        <answer name="b"><booleanInput name="bi"/></answer>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    common::type_into(&mut doc, "mi", "2");
    for a in ["m", "t", "b"] {
        assert_eq!(inputs(&doc, a).len(), 1, "{a}");
        let x = doc.resolve_path(a).unwrap();
        doc.submit(x);
        assert_eq!(doc.value(a, "creditAchieved"), Some(0.0), "{a}");
    }
}

/// A bare reference to a collect, read as a value, is the list of its
/// items' values: in a `<math>`, and compared in an answer's `<when>`
/// (ADR 0041 decision 5, CORE-REQUESTS 126).
#[test]
fn a_collect_read_as_a_value_is_the_list_of_its_items() {
    let mut doc = load(
        r#"<repeatForSequence from="1" to="2" name="r"><mathInput name="v"/></repeatForSequence>
        <collect from="$r" componentType="mathInput" name="c"/>
        <p name="q"><math>1</math><math>x+2</math></p>
        <collect from="$q" componentType="math" name="c2"/>
        <p><math name="m">$c</math><math name="m2">$c2</math></p>
        <answer name="ans"><award><when>$c = <list>1 2</list></when></award></answer>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "m2"), "1, x + 2");
    for (k, v) in [(1, "1"), (2, "2")] {
        let input = doc.resolve_path(&format!("r[{k}].v")).unwrap();
        let h = doc.parse_math_for(input, v).unwrap();
        let cell = doc.prop_cells(input, "expr").unwrap()[0];
        doc.request(&[cells_core::Request { cell, value: h }]);
    }
    assert_eq!(common::text(&doc, "m"), "1, 2");
    let ans = doc.resolve_path("ans").unwrap();
    doc.submit(ans);
    assert_eq!(doc.value("ans", "creditAchieved"), Some(1.0));
}

/// A collect of inputs whose values are no math (texts, booleans, choice
/// indices) is no list of maths: read as a value it is refused, as a
/// component with no value is, and its cells are never read as
/// expressions (lists.md, a collected input).
#[test]
fn a_collect_of_inputs_that_hold_no_math_reads_no_math() {
    let doc = cells_core::testing::test_utils::load_unpruned(
        r#"<group name="g"><mathInput name="a" prefill="x"/><textInput name="b" prefill="hello"/><booleanInput name="c"/><choiceInput name="d"><choice>p</choice></choiceInput></group>
        <collect name="ct" from="$g" componentType="textInput"/>
        <collect name="cb" from="$g" componentType="booleanInput"/>
        <collect name="cc" from="$g" componentType="choiceInput"/>
        <collect name="cm" from="$g" componentType="mathInput"/>
        <p><math name="mt">$ct</math><math name="mb">$cb</math><math name="mc">$cc</math><math name="mm">$cm</math></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "mm"), "x");
    let refused = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-no-default-prop")
        .count();
    assert_eq!(refused, 3, "{:?}", doc.diagnostics());
}

/// An entry of a list that `<considerAsResponses>` names is a response,
/// whether its index is written or read from a number, and one past the
/// list's end is a missing one (#3680).
#[test]
fn a_list_entry_considered_as_a_response_is_recorded() {
    let mut doc = cells_core::testing::test_utils::load_unpruned(
        r#"<number name="five">5</number> <list name="ml">x y</list> <list name="tl" type="text">a b</list>
        <answer name="a"><award><when>true</when></award><considerAsResponses>$tl[2]</considerAsResponses></answer>
        <answer name="b"><award><when>true</when></award><considerAsResponses>$ml[$five]</considerAsResponses></answer>
        <answer name="c"><award><when>true</when></award><considerAsResponses>$ml[1]</considerAsResponses></answer>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    for a in ["a", "b", "c"] {
        let x = doc.resolve_path(a).unwrap();
        doc.submit(x);
        assert_eq!(doc.value(a, "numSubmittedResponses"), Some(1.0), "{a}");
    }
}

/// A response read from its answer, by reference or in a math made from
/// it, shows the digits the answer's `displayDigitsForResponses` asks, 10
/// without it (#2991).
#[test]
fn a_response_shows_the_digits_its_answer_asks() {
    let mut doc = cells_core::testing::test_utils::load_unpruned(
        r#"<answer name="d"><mathInput name="md"/>1.23456789</answer>
        <answer name="s" displayDigitsForResponses="3"><mathInput name="ms"/>1.23456789</answer>
        <p name="p"><math extend="$d.currentResponse"/> | <math extend="$s.currentResponse"/> $s.submittedResponse</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    common::type_into(&mut doc, "md", "1.23456789");
    common::type_into(&mut doc, "ms", "1.23456789");
    let s = doc.resolve_path("s").unwrap();
    doc.submit(s);
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1.23456789 | 1.23 1.23");
}

/// The response of an answer recording a choice input of its own that
/// selects one is the choice's text, blank until one is chosen and
/// submitted: what a reference shows, and what a `<text>` made from it
/// holds (a text, never the place chosen, a number).
#[test]
fn a_choice_answers_response_is_the_choice_text() {
    let mut doc = load(
        r#"<answer name="a"><choiceInput name="ci"><choice credit="1">dog</choice><choice>cat</choice></choiceInput></answer>
        <p name="p"><text extend="$a.submittedResponse"/>|<text extend="$a.currentResponse"/>|$a.submittedResponse</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "＿|＿|＿");
    let cell = doc.cell("ci", "selectedIndex").unwrap();
    doc.request(&[cells_core::Request { cell, value: 2.0 }]);
    assert_eq!(doc.rendered_text(p), "＿|cat|＿");
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(doc.rendered_text(p), "cat|cat|cat");
}

/// A response of an answer is held, and typed, as what it records (ADR
/// 0132): an outside input's text, a choice's text and a recorded value
/// a `<text>` can be made from; a point it records can't make one
/// (TYPES-2.1).
#[test]
fn a_response_is_typed_as_what_it_records() {
    let mut doc = load(
        r#"<textInput name="ti"/><choiceInput name="ci"><choice>dog</choice><choice>cat</choice></choiceInput>
        <text name="t0">q</text>
        <answer name="a1"><award><when>$ti = dog</when></award></answer>
        <answer name="a2"><award><when>$ci = cat</when></award></answer>
        <answer name="a3"><award><when>true</when></award><considerAsResponses>$t0</considerAsResponses></answer>
        <p name="p"><text extend="$a1.submittedResponse"/>|<text extend="$a2.submittedResponse"/>|<text extend="$a3.submittedResponse"/></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let ti = doc.resolve_path("ti").unwrap();
    let id = doc.typed_text("dog");
    doc.act(ti, "updateImmediateValue", &[id]);
    doc.act(ti, "updateValue", &[]);
    let cell = doc.cell("ci", "selectedIndex").unwrap();
    doc.request(&[cells_core::Request { cell, value: 2.0 }]);
    for a in ["a1", "a2", "a3"] {
        let x = doc.resolve_path(a).unwrap();
        doc.submit(x);
    }
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "dog|cat|q");
    let doc = load(
        r#"<circle name="c"/><answer name="a"><award><when>$c.center = (0,0)</when></award></answer>
        <p><text extend="$a.currentResponse"/></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-e0065"),
        "{:?}",
        doc.diagnostics()
    );
}

/// The response of an answer whose one input is a choice input that
/// selects several is the chosen choices' texts, joined by commas: blank
/// before the first submission, the current ones as chosen (#3762).
#[test]
fn a_select_multiple_answers_response_is_the_chosen_texts() {
    let mut doc = load(
        r#"<answer name="a"><choiceInput name="ci" selectMultiple><choice credit="1">cat</choice><choice credit="1">dog</choice><choice>monkey</choice></choiceInput></answer>
        <p name="p">$a.currentResponse|$a.submittedResponse|$a.creditAchieved</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "|＿|0");
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0, 3.0]);
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(doc.rendered_text(p), "cat, monkey|cat, monkey|0");
    doc.act(ci, "updateSelectedIndices", &[1.0, 2.0]);
    doc.submit(a);
    assert_eq!(doc.rendered_text(p), "cat, dog|cat, dog|1");
}

/// An answer in a group an `extend` shows again is the same answer, and
/// shows its input again, sharing it; a `copyWithState` copy grades an
/// input of its own (CORE-REQUESTS row 75, #4073).
#[test]
fn an_answer_in_an_extended_group_shows_the_input_it_shares() {
    let mut doc = load(
        r#"<group name="g"><p>Enter <number name="n">3</number>. <answer name="ans">$n</answer></p></group>
        <group extend="$g" name="g2"/><group copyWithState="$g" name="g3"/>
        <p name="p">$g.ans.creditAchieved $g2.ans.creditAchieved $g3.ans.creditAchieved</p>"#,
    )
    .unwrap();
    let input = |doc: &Document, path: &str| {
        let a = doc.resolve_path(path).unwrap();
        let [mi] = doc.answer_inputs(a)[..] else {
            panic!("{path}: one input");
        };
        assert!(doc.children(a).count() > 0, "{path} shows its input");
        doc.comp_cells(mi)[prop::math_input::EXPR]
    };
    let (g, g2, g3) = (
        input(&doc, "g.ans"),
        input(&doc, "g2.ans"),
        input(&doc, "g3.ans"),
    );
    assert_eq!(g, g2, "the extend shares the input");
    assert_ne!(g, g3, "the copy has its own");
    let h = doc.parse_math("3").unwrap();
    doc.request(&[cells_core::Request { cell: g, value: h }]);
    let a2 = doc.resolve_path("g2.ans").unwrap();
    doc.submit(a2);
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1 1 0");
}

/// A `<list>` of maths marked `isResponse` in a `<when>` is one response,
/// its list of values, not a response per reference in it, and the
/// answer grades it entry by entry (#3668, ANSWERS-1.8).
#[test]
fn a_list_marked_is_response_is_one_response() {
    let mut doc = cells_core::testing::test_utils::load_unpruned(
        r#"<mathInput name="mi1"/><mathInput name="mi2"/>
        <answer matchPartial name="a"><award><when><list isResponse>$mi1 $mi2</list> = <list>x+y z</list></when></award></answer>
        <p name="p">$a.creditAchieved $a.numSubmittedResponses $a.submittedResponse</p>"#,
    )
    .unwrap();
    common::type_into(&mut doc, "mi1", "z");
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "0.5 1 z, ＿");
    common::type_into(&mut doc, "mi1", "x+y");
    common::type_into(&mut doc, "mi2", "z");
    doc.submit(a);
    assert_eq!(doc.rendered_text(p), "1 1 x + y, z");
}

/// The bare record of an answer's several responses (`$a.submittedResponses`)
/// shows their values joined, the submitted ones nothing before the first
/// submission, as the current core shows its list; the one response of
/// several stays an error (ANSWERS-1.2, CORE-REQUESTS row 100).
#[test]
fn the_bare_record_of_several_responses_lists_them() {
    let mut doc = load(
        r#"<graph><point name="P">(-1,-1)</point></graph>
        <answer name="a"><award><when>$P.x > 0 and $P.y > 0</when></award></answer>
        <p name="p">$a.submittedResponses|$a.currentResponses</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "|-1, -1");
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(doc.rendered_text(p), "-1, -1|-1, -1");
}

/// An answer or award whose content is a list of texts compares the text
/// typed, split at commas, entry by entry, with a fraction per entry under
/// `matchPartial`; two lists of texts in a `<when>` compare the same way,
/// each text one entry (answer.text-list, #3668).
#[test]
fn lists_of_texts_compare_entry_by_entry() {
    let mut doc = cells_core::testing::test_utils::load_unpruned(
        r#"<answer name="a" matchPartial><list type="text">hello there</list></answer>
        <answer name="b"><award matchPartial><list type="text">  hello there </list></award></answer>
        <textInput name="ti1"/><textInput name="ti2"/>
        <answer name="c"><award matchPartial><when><list type="text">$ti1 $ti2</list> = <list type="text">hello there</list></when></award></answer>
        <p name="p">$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>"#,
    )
    .unwrap();
    let type_text = |doc: &mut Document, input: cells_core::CompIdx, s: &str| {
        let id = doc.typed_text(s);
        doc.act(input, "updateImmediateValue", &[id]);
        doc.act(input, "updateValue", &[]);
    };
    let own = |doc: &Document, a: &str| doc.answer_inputs(doc.resolve_path(a).unwrap())[0];
    let (ia, ib) = (own(&doc, "a"), own(&doc, "b"));
    let (t1, t2) = (
        doc.resolve_path("ti1").unwrap(),
        doc.resolve_path("ti2").unwrap(),
    );
    type_text(&mut doc, ia, " hello  , there ");
    type_text(&mut doc, ib, "hello,then");
    type_text(&mut doc, t1, "hello");
    type_text(&mut doc, t2, "then");
    for a in ["a", "b", "c"] {
        let x = doc.resolve_path(a).unwrap();
        doc.submit(x);
    }
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1 0.5 0.5");
}

/// A credit written by an action, an award's and a choice's, is saved
/// and restored by a reload (#3758): each is held as a named prop.
#[test]
fn a_written_credit_is_saved() {
    let src = r#"<answer name="ans"><mathInput name="x"/><award name="aw"><when>true</when></award></answer>
        <updateValue name="uv" target="$aw.credit" newValue="0.3"/>
        <choiceInput name="ci"><label>c</label><choice name="c">a</choice></choiceInput>
        <updateValue name="uc" target="$c.credit" newValue="0.5"/>"#;
    let mut doc = cells_core::testing::test_utils::load(src).unwrap();
    for name in ["uv", "uc"] {
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "updateValue", &[]);
    }
    assert_eq!(doc.value("aw", "credit"), Some(0.3));
    assert_eq!(doc.value("c", "credit"), Some(0.5));
    let state = doc.save_state();
    let mut again = cells_core::testing::test_utils::load(src).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(again.value("aw", "credit"), Some(0.3));
    assert_eq!(again.value("c", "credit"), Some(0.5));
}

/// A point can't be made from a text response, decided at load
/// (TYPES-2.2): `$a.currentResponses.ti` is re-planned once the answer's
/// responses are made, as the text it is.
#[test]
fn a_point_of_a_text_response_is_refused() {
    let doc = cells_core::testing::test_utils::load(
        r#"<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hi</when></award></answer><point extend="$a.currentResponses.ti"/><text name="t" extend="$a.currentResponses.ti"/>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(
        codes.iter().filter(|c| **c == "doenet-e0065").count(),
        1,
        "{codes:?}"
    );
    assert!(!codes.iter().any(|c| c.starts_with("cells")), "{codes:?}");
}

/// An answer holding a list math input and a choice input that selects
/// several loads (#3746: the core once stopped at load, an index out of
/// bounds in the build), and so does one whose when reads the math input.
#[test]
fn an_answer_of_a_list_input_and_a_select_multiple_input_loads() {
    for src in [
        r#"<answer name="a"><mathInput name="mi" list/><choiceInput name="ci" selectMultiple><choice>p</choice><choice>q</choice></choiceInput><award><when>true</when></award></answer><p>[$a.submittedResponses.mi]</p>"#,
        r#"<answer name="a"><mathInput name="mi"/><choiceInput name="ci" selectMultiple><choice>p</choice><choice>q</choice></choiceInput><award><when>$mi = x</when></award></answer><p>$a.submittedResponses.mi | $a.submittedResponses.ci</p>"#,
    ] {
        let doc = cells_core::testing::test_utils::load(src).unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.code.starts_with("cells")),
            "{:?}",
            doc.diagnostics()
        );
    }
}

/// A comparison in an award's `credit` is the boolean it is, 1 or 0, as
/// the current core reads it (values.md, "credit takes a boolean").
#[test]
fn a_comparison_in_credit_is_its_boolean() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"/><award credit="$mi > 2"><when>$mi > 0</when></award></answer>"#,
    )
    .unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    let a = doc.resolve_path("a").unwrap();
    for (typed, credit) in [("3", 1.0), ("1", 0.0)] {
        let h = doc.parse_math(typed).unwrap();
        doc.request(&[cells_core::Request {
            cell: doc.comp_cells(mi)[prop::math_input::EXPR],
            value: h,
        }]);
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(credit), "{typed}");
    }
    assert_eq!(reference::check(&doc), None);
}

/// A component written in a `<considerAsResponses>` is a response of its
/// value, as a reference to it is (#3680): a subset of the reals, written
/// or extended, recorded at submit by its name.
#[test]
fn a_component_written_in_consider_as_responses_is_a_response() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<subsetOfReals name="sor">(0,1)</subsetOfReals><answer name="ans"><considerAsResponses><subsetOfReals name="s1">[2,3)</subsetOfReals><subsetOfReals name="s2" extend="$sor" /> $sor</considerAsResponses><award><when>true</when></award></answer>
        <p name="p">$ans.submittedResponses.s1 | $ans.submittedResponses.s2 | $ans.submittedResponses.sor</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells") || d.code == "doenet-e0101"),
        "{:?}",
        doc.diagnostics()
    );
    let a = doc.resolve_path("ans").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "[2, 3) | (0, 1) | (0, 1)"
    );
}

/// An extend of an answer whose award records a value it reads
/// (`referencesAreResponses`, ADR 0098) is the same answer: its submitted
/// response is the referent's (REFERENCES-1.9).
#[test]
fn an_extend_of_an_answer_recording_a_value_shows_its_response() {
    let mut doc = load(
        r#"<point name="P">(1,2)</point><setup><answer name="s"><award referencesAreResponses="$P"><when>$P = (1,2)</when></award></answer></setup><answer name="e" extend="$s"/><p name="p">$e.submittedResponse $e.creditAchieved</p>"#,
    )
    .unwrap();
    let e = doc.resolve_path("e").unwrap();
    doc.submit(e);
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "(1, 2) 1"
    );
}

/// The references a `<repeat>` in a `<considerAsResponses>` makes are
/// responses of their own, one per iteration, beside the answer's other
/// responses (#3680).
#[test]
fn the_references_a_repeat_in_consider_as_responses_makes_are_responses() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<mathInput name="mi" list prefill="1,2"/><text name="t">a b</text>
        <answer name="a"><considerAsResponses><repeat for="1 2" valueName="v">$mi[$v]</repeat></considerAsResponses><award><when>true</when></award></answer>
        <answer name="b"><considerAsResponses>$mi[1] <repeat for="$t" valueName="v" type="text">$v</repeat></considerAsResponses><award><when>true</when></award></answer>
        <p name="p">$a.numResponses $a.numSubmittedResponses $b.numResponses $b.numSubmittedResponses</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells")),
        "{:?}",
        doc.diagnostics()
    );
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "2 0 2 0");
    for name in ["a", "b"] {
        let x = doc.resolve_path(name).unwrap();
        doc.act(x, "submitAnswer", &[]);
    }
    assert_eq!(doc.rendered_text(p), "2 2 2 2");
}

/// A copy of an answer that writes an award of its own is an answer of
/// its own: the source's input, cloned, beside its own award (ADR 0056).
#[test]
fn an_answer_copy_with_an_award_of_its_own_grades_its_cloned_input() {
    let mut doc = load(
        r#"<answer name="s"><textInput name="ti"/><award>hi</award></answer><answer name="a" copy="$s"><award>yo</award></answer><p name="p">$s.creditAchieved $a.creditAchieved</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells")),
        "{:?}",
        doc.diagnostics()
    );
    let kinds: Vec<_> = inputs(&doc, "a")
        .iter()
        .map(|&c| doc.component_type(c).tag())
        .collect();
    assert_eq!(kinds, ["textInput"]);
    let input = inputs(&doc, "a")[0];
    let id = doc.typed_text("yo");
    doc.act(input, "updateImmediateValue", &[id]);
    doc.act(input, "updateValue", &[]);
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "0 1");
}

/// A copy of a list answer makes a list input too (ANSWERS-1.8).
#[test]
fn a_copy_of_a_list_answer_takes_a_list() {
    let mut doc =
        load(r#"<answer name="a">1, 2</answer><answer name="b" copy="$a"/><p name="p">$b.creditAchieved</p>"#)
            .unwrap();
    let input = inputs(&doc, "b")[0];
    let h = doc.parse_math_for(input, "1, 2").unwrap();
    doc.act(input, "updateImmediateValue", &[h]);
    doc.act(input, "updateValue", &[]);
    let b = doc.resolve_path("b").unwrap();
    doc.submit(b);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1");
}

/// A `<conditionalContent>` named by, or written in, a
/// `<considerAsResponses>`, its cases one math each, is a math response of
/// the case shown; cases of several types are an error at the conditional
/// (`doenet-e0082`, CHOICES-1.5), not at the answer (#3680).
#[test]
fn a_conditional_in_consider_as_responses_is_a_response_of_the_case_shown() {
    for src in [
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>x</math></case><else><math>y</math></else></conditionalContent><answer name="a"><considerAsResponses>$cc</considerAsResponses><award><when>$cc = x</when></award></answer><p name="p"><text extend="$a.currentResponse"/></p>"#,
        r#"<booleanInput name="b"/><answer name="a"><considerAsResponses><conditionalContent><case condition="$b"><math>x</math></case><else><math>y</math></else></conditionalContent></considerAsResponses><award><when>true</when></award></answer><p name="p"><text extend="$a.currentResponse"/></p>"#,
    ] {
        let mut doc = cells_core::testing::test_utils::load(src).unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.code.starts_with("cells") || d.code.starts_with("doenet-e")),
            "{src}: {:?}",
            doc.diagnostics()
        );
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "y", "{src}");
        let cell = doc.cell("b", "value").unwrap();
        doc.request(&[cells_core::Request { cell, value: 1.0 }]);
        assert_eq!(doc.rendered_text(p), "x", "{src}");
    }
    let doc = cells_core::testing::test_utils::load(
        r#"<booleanInput name="b"/><answer name="a"><considerAsResponses><conditionalContent><case condition="$b"><math>x</math></case><else><text>y</text></else></conditionalContent></considerAsResponses><award><when>true</when></award></answer>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells") || d.code.starts_with("doenet-e"))
        .map(|d| d.code)
        .collect();
    assert_eq!(codes, ["doenet-e0082"]);
}

/// `$a.submittedResponse[k]` of an answer whose one response is a list of
/// maths or numbers marked isResponse is that entry of the list, as an
/// index into a math holding the list reads it (#3668).
#[test]
fn an_index_into_a_list_response_is_its_entry() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<mathInput name="mi1" prefill="x+y"/><mathInput name="mi2" prefill="z"/>
        <answer matchPartial name="a"><award><when><list isResponse>$mi1 $mi2</list> = <list>x+y z</list></when></award></answer>
        <answer matchPartial name="b"><award><when><list type="number" isResponse>$mi1 $mi2</list> = <list type="number">1 2</list></when></award></answer>
        <p name="p">$a.submittedResponse[1] | $a.submittedResponse[2] | $a.numSubmittedResponses</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells") || d.code.starts_with("doenet-e")),
        "{:?}",
        doc.diagnostics()
    );
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "x + y | z | 1"
    );
}

/// `hide` on an answer's extend, the same answer again, hides the extend
/// alone (REFERENCES-1.9, #4590).
#[test]
fn hide_on_an_answer_extend_hides_it_alone() {
    let doc = load(
        r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer name="e" extend="$a" hide/><answer name="f" extend="$a"/>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells") || d.code == "doenet-e0083"),
        "{:?}",
        doc.diagnostics()
    );
    let hidden: Vec<bool> = ["a", "e", "f"]
        .iter()
        .map(|n| doc.hidden_value(doc.resolve_path(n).unwrap()))
        .collect();
    assert_eq!(hidden, [false, true, false]);
}

/// A `<group>` in an answer holding only awards: its awards are the
/// answer's, comparing with the input it adds or holds (#3709, #3668).
#[test]
fn the_awards_a_group_in_an_answer_holds_are_the_answers() {
    for (src, typed) in [
        (
            r#"<answer name="a"><group><award><math>1</math></award></group></answer><p name="p">$a.creditAchieved</p>"#,
            "1",
        ),
        (
            r#"<answer name="a"><group><award>1, 2</award></group></answer><p name="p">$a.creditAchieved</p>"#,
            "1, 2",
        ),
        (
            r#"<answer name="a"><textInput/><group><award>hello</award></group></answer><p name="p">$a.creditAchieved</p>"#,
            "hello",
        ),
    ] {
        let mut doc = cells_core::testing::test_utils::load(src).unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.code.starts_with("cells") || d.code.starts_with("doenet-e")),
            "{src}: {:?}",
            doc.diagnostics()
        );
        let a = doc.resolve_path("a").unwrap();
        let input = doc.answer_inputs(a)[0];
        if src.contains("textInput") {
            let cell = doc.prop_cells(input, "value").unwrap()[0];
            let value = doc.intern(typed);
            doc.request(&[cells_core::Request { cell, value }]);
        } else {
            let h = doc.parse_math_for(input, typed).unwrap();
            let cell = doc.prop_cells(input, "expr").unwrap()[0];
            doc.request(&[cells_core::Request { cell, value: h }]);
        }
        doc.submit(a);
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            "1",
            "{src}"
        );
    }
}

/// An award holding a group of one collect of maths compares a list,
/// and the input the answer makes takes one (#3668).
#[test]
fn an_award_of_a_group_of_a_collect_of_maths_is_a_list() {
    let mut doc = load(
        r#"<p name="p"><math>1</math><math>2</math></p><answer name="a"><award><group><group><collect componentType="math" from="$p"/></group></group></award></answer><p name="c">$a.creditAchieved</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells")),
        "{:?}",
        doc.diagnostics()
    );
    let input = inputs(&doc, "a")[0];
    let h = doc.parse_math_for(input, "1, 2").unwrap();
    doc.act(input, "updateImmediateValue", &[h]);
    doc.act(input, "updateValue", &[]);
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(doc.rendered_text(doc.resolve_path("c").unwrap()), "1");
}

/// A select's pick of a list, and a group holding a reference to it, are
/// lists as an answer's content: the input it makes takes one (#3668).
#[test]
fn a_pick_of_a_list_and_a_group_of_a_reference_to_it_are_lists() {
    for content in ["$sl", "$g"] {
        let mut doc = load(&format!(
            r#"<setup><select name="sl"><option><list>1 2</list></option></select><group name="g">$sl</group></setup><answer name="a">{content}</answer><p name="c">$a.creditAchieved</p>"#
        ))
        .unwrap();
        let input = inputs(&doc, "a")[0];
        let h = doc.parse_math_for(input, "1, 2").unwrap();
        doc.act(input, "updateImmediateValue", &[h]);
        doc.act(input, "updateValue", &[]);
        let a = doc.resolve_path("a").unwrap();
        doc.submit(a);
        assert_eq!(
            doc.rendered_text(doc.resolve_path("c").unwrap()),
            "1",
            "{content}"
        );
    }
}

/// A reference in a `<considerAsResponses>` naming no property is an
/// error at it, and the answer records its other responses (#3680).
#[test]
fn a_reference_in_error_in_consider_as_responses_leaves_the_others() {
    let doc = cells_core::testing::test_utils::load(
        r#"<text name="t">hi</text> <point name="P">(1,2)</point><answer name="a"><considerAsResponses>$t.foo $P.X $t</considerAsResponses><award><when>true</when></award></answer><p name="p">$a.currentResponses.t</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "hi");
}

/// An input in a case not shown that a `<considerAsResponses>` names is
/// a field of the answer by its name, missing until the case shows
/// (#3680).
#[test]
fn an_input_in_a_case_not_shown_is_a_field_missing_until_shown() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<booleanInput name="b"/><conditionalContent><case condition="$b"><mathInput name="m2"/></case></conditionalContent>
        <answer name="a"><mathInput name="m1"/><considerAsResponses>$m2</considerAsResponses><award><when>$m1 = 1</when></award></answer>
        <p name="p">$a.currentResponses.m2</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells") || d.code.starts_with("doenet-e")),
        "{:?}",
        doc.diagnostics()
    );
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "＿");
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[cells_core::Request { cell, value: 1.0 }]);
    common::type_into(&mut doc, "m2", "3");
    assert_eq!(doc.rendered_text(p), "3");
}

/// A reference to an answer in a copy of a section, a clone with no node
/// of its own, is typed as the answer it was copied from: the compile
/// followed no node there, and failed (#3705).
#[test]
fn a_reference_to_an_answer_in_a_copied_section_is_typed_as_its_original() {
    let doc = load(
        r#"<setup><section name="sec"><answer name="s1"><mathInput name="q" prefill="4"/><award><when>$q = 4</when></award></answer></section></setup>
           <section name="sec4" copy="$sec" />
           <number name="ny">$sec4.s1.submittedResponse</number>"#,
    )
    .unwrap();
    let a = doc.resolve_path("sec4.s1").unwrap();
    let mut doc = doc;
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(common::v(&doc, "ny", "value"), 4.0);
}

/// A select picking several, named whole or written in an answer, is the
/// list of its picks, in order; the input the answer makes takes a list
/// (#3668).
#[test]
fn a_select_of_several_picks_is_their_list() {
    for content in [
        r#"<setup><select name="sel" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></setup><answer name="a">$sel</answer>"#,
        r#"<answer name="a"><select name="sel" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></answer>"#,
    ] {
        let mut doc = load(&format!(
            r#"{content}<p name="c">$a.creditAchieved</p><math name="m">($sel)</math>"#
        ))
        .unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.code.starts_with("cells")),
            "{:?}",
            doc.diagnostics()
        );
        let order = doc.rendered_text(doc.resolve_path("m").unwrap());
        let typed = order
            .trim_start_matches('(')
            .trim_end_matches(')')
            .to_string();
        let input = inputs(&doc, "a")[0];
        let h = doc.parse_math_for(input, &typed).unwrap();
        doc.act(input, "updateImmediateValue", &[h]);
        doc.act(input, "updateValue", &[]);
        let a = doc.resolve_path("a").unwrap();
        doc.submit(a);
        assert_eq!(
            doc.rendered_text(doc.resolve_path("c").unwrap()),
            "1",
            "{content}"
        );
    }
}

/// A select of text options, a group of a list, a conditional of a list
/// and a named group of a collect, each named whole as an answer's
/// content, are lists: the input the answer makes takes one (#3668).
#[test]
fn composites_holding_a_list_are_lists_as_answer_content() {
    let setup = r#"<setup><select name="s2"><option>1, 2</option><option>1, 2</option></select><group name="g1"><list>1 2</list></group><boolean name="b">true</boolean><conditionalContent name="c"><case condition="$b"><list>1 2</list></case></conditionalContent><p name="p"><math>1</math><math>2</math></p><group name="g3"><collect componentType="math" from="$p"/></group></setup>"#;
    for content in ["$s2", "$g1", "$c", "$g3"] {
        let mut doc = load(&format!(
            r#"{setup}<answer name="a">{content}</answer><p name="cr">$a.creditAchieved</p>"#
        ))
        .unwrap();
        let input = inputs(&doc, "a")[0];
        let h = doc.parse_math_for(input, "1, 2").unwrap();
        doc.act(input, "updateImmediateValue", &[h]);
        doc.act(input, "updateValue", &[]);
        let a = doc.resolve_path("a").unwrap();
        doc.submit(a);
        assert_eq!(
            doc.rendered_text(doc.resolve_path("cr").unwrap()),
            "1",
            "{content}"
        );
    }
}

/// An award holding a list of maths, a sequence or a select of one whose
/// option is a list warns that it is one entry (`doenet-w0221`); a select
/// of booleans or a list of texts does not (#3668).
#[test]
fn a_list_in_an_award_warns_only_when_it_holds_maths() {
    let setup = r#"<setup><p name="p"><math>1</math><math>2</math></p></setup>"#;
    for (award, warns) in [
        (r#"<collect componentType="math" from="$p"/>"#, true),
        (r#"<sequence length="2"/>"#, true),
        (
            r#"<select><option><list>1 2</list></option></select>"#,
            true,
        ),
        (r#"<list type="text">a b</list>"#, false),
        (
            r#"<select><option><boolean>true</boolean></option><option><boolean>false</boolean></option></select>"#,
            false,
        ),
    ] {
        let doc = load(&format!(
            r#"{setup}<answer name="a"><mathInput/><award>{award}</award></answer>"#
        ))
        .unwrap();
        assert_eq!(
            doc.diagnostics().iter().any(|d| d.code == "doenet-w0221"),
            warns,
            "{award}: {:?}",
            doc.diagnostics()
        );
    }
}

/// A copy of an answer whose award records a value it names
/// (`referencesAreResponses` naming no input), and the answer in an
/// extend of a section holding one, record it at their own submit:
/// their `submittedResponse` is the value (#3705).
#[test]
fn a_copied_or_extended_answer_records_the_value_its_award_names() {
    let base = r#"<number name="k">4</number><mathInput name="m"/>"#;
    let award = r#"<award referencesAreResponses="$k"><when>$k = $m</when></award>"#;
    for (src, who) in [
        (
            format!(
                r#"{base}<answer name="a">{award}</answer><answer name="b" copy="$a"/><number name="nx">$b.submittedResponse</number>"#
            ),
            "b",
        ),
        (
            format!(
                r#"{base}<setup><section name="s"><answer name="a">{award}</answer></section></setup><section name="s2" extend="$s"/><number name="nx">$s2.a.submittedResponse</number>"#
            ),
            "s2.a",
        ),
    ] {
        let mut doc = load(&src).unwrap();
        let a = doc.resolve_path(who).unwrap();
        assert!(common::v(&doc, "nx", "value").is_nan(), "{who}");
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::v(&doc, "nx", "value"), 4.0, "{who}");
    }
}

/// A `<repeat isResponse>` in a `<when>` is a response per iteration, its
/// body's math each; the iteration's `valueName` is no reference of the
/// when's, so no warning names it.
#[test]
fn a_repeat_is_response_in_a_when_is_a_response_per_iteration() {
    let mut doc = load(
        r#"<mathInput name="mi"/><answer name="a"><award><when><repeat isResponse for="1 2" valueName="v"><math>$v$mi</math></repeat> = (x, 2x)</when></award></answer><p name="n">$a.numSubmittedResponses</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a")),
        "{:?}",
        doc.diagnostics()
    );
    common::type_into(&mut doc, "mi", "x");
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(common::text(&doc, "n"), "2");
}

/// A `<list type="text" isResponse>` of references in a when is one
/// response holding its entries: `$a.submittedResponse[k]` is entry k as
/// submitted, missing until a submit (#3668).
#[test]
fn a_text_list_marked_is_response_is_one_response_of_its_entries() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<textInput name="ti1" prefill="hello"/><textInput name="ti2" prefill=" there "/>
        <answer name="a"><award matchPartial><when><list type="text" isResponse>$ti1 $ti2</list> = <list type="text">hello there</list></when></award></answer>
        <p name="p">$a.numSubmittedResponses|$a.submittedResponse[2]|$a.currentResponse[1]|$a.creditAchieved</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells") || d.code.starts_with("doenet-e")),
        "{:?}",
        doc.diagnostics()
    );
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "0|＿|hello|0");
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(doc.rendered_text(p), "1| there |hello|1");
}

/// An answer directly in an iteration whose content is one reference, to
/// the iteration's value or to a list written unordered beside it: it is
/// compared with what that names, never a panic.
#[test]
fn an_answer_in_a_repeat_holding_one_reference_compares_with_it() {
    let credit = |src: &str, typed: &str| {
        let mut doc = load(src).unwrap();
        let a = doc.resolve_path("r[2].a").expect("the second answer");
        let input = (0..doc.n_components() as u32)
            .map(cells_core::CompIdx::new)
            .find(|&c| doc.parent(c) == Some(a) && doc.component_type(c).tag() == "mathInput")
            .expect("its input");
        let cell = doc.prop_cells(input, "expr").unwrap()[0];
        let value = doc.parse_math_for(input, typed).unwrap();
        doc.request(&[cells_core::Request { cell, value }]);
        doc.submit(a);
        doc.cells[doc.prop_cells(a, "creditAchieved").unwrap()[0].index()]
    };
    let value = r#"<repeat name="r" for="4 5" valueName="v"><answer name="a">$v</answer></repeat>"#;
    assert_eq!((credit(value, "5"), credit(value, "4")), (1.0, 0.0));
    let list = |unordered: &str| {
        format!(
            r#"<repeat name="r" for="4 5" valueName="v"><setup><list name="l" {unordered}>1 $v</list></setup><answer name="a">$l</answer></repeat>"#
        )
    };
    assert_eq!(credit(&list("unordered"), "5,1"), 1.0);
    assert_eq!(credit(&list(""), "5,1"), 0.0);
}

/// A `<list>` in a when holding alone the reference an award's
/// `referencesAreResponses` names (a repeat's points) is that response:
/// one value of its entries, which the award compares (#3668).
#[test]
fn a_list_holding_what_references_are_responses_names_is_the_response() {
    let mut doc = load(
        r#"<point name="g1">(1,1)</point><point name="g2">(2,1)</point><mathInput name="n" prefill="2"/>
        <graph><setup><sequence fixed="false" from="1" to="$n" name="seq"/></setup>
        <repeat name="r" for="$seq" valueName="i"><point x="$i" y="1" name="P"/></repeat></graph>
        <answer name="a"><award unorderedCompare referencesAreResponses="$r"><when><list>$r</list> = <list>$g1 $g2</list></when></award></answer>
        <p name="c">$a.creditAchieved|$a.numSubmittedResponses</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells") && d.code != "cells-parameter-may-empty"),
        "{:?}",
        doc.diagnostics()
    );
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(common::text(&doc, "c"), "1|1");
}

/// A feedback with `updateWith` shows or hides by its condition only when
/// what it names is submitted: hidden before the first, kept in between
/// (FEEDBACK update-with).
#[test]
fn a_feedback_with_update_with_follows_its_condition_only_at_a_submission() {
    let mut doc = load(
        r#"<mathInput name="mi"/><answer name="ans"><award><when>$mi = x</when></award></answer>
        <section name="s"><feedback condition="$mi = y" updateWith="$ans"><p>Y!</p></feedback></section>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a")),
        "{:?}",
        doc.diagnostics()
    );
    let shown = |doc: &Document| common::text(doc, "s").contains("Y!");
    let a = doc.resolve_path("ans").unwrap();
    common::type_into(&mut doc, "mi", "y");
    assert!(!shown(&doc), "before the first submission");
    doc.submit(a);
    assert!(shown(&doc), "at the submission");
    common::type_into(&mut doc, "mi", "x");
    assert!(shown(&doc), "between submissions");
    doc.submit(a);
    assert!(!shown(&doc), "at the next submission");
}

/// An index after the one response of a choice input that selects
/// several is the text of the choice at that place, live or as submitted
/// (#4551, NAMES-1.3).
#[test]
fn an_index_into_a_several_choice_response_is_the_chosen_text() {
    let mut doc = load(
        r#"<answer name="a"><choiceInput name="ci" selectMultiple><choice credit="1">x</choice><choice preSelect>y</choice><choice>z</choice></choiceInput></answer>
        <p name="c">$a.currentResponse[1]</p><p name="s">$a.submittedResponse[2]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "c"), "y");
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0, 3.0]);
    assert_eq!(common::text(&doc, "c"), "x");
    assert_eq!(common::text(&doc, "s"), "＿");
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(common::text(&doc, "s"), "z");
}

/// An index on a list input named as a field of its answer's record
/// (`$a.submittedResponses.mi[2]`) is that entry of the response, as
/// `$a.submittedResponse[2]` is (#3706).
#[test]
fn an_entry_of_a_list_field_is_the_responses_entry() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<answer name="a"><mathInput name="mi" list><label>m</label></mathInput><award><when>$mi = (1,2)</when></award></answer>
        <p name="p">$a.submittedResponses.mi | $a.submittedResponse[2] | $a.submittedResponses.mi[2] | $a.currentResponses.mi[1]</p>"#,
    )
    .unwrap();
    // An entry of what a reader enters, blank until then (#5180).
    assert!(
        (doc.diagnostics().iter()).all(|d| d.code == "doenet-i0054"),
        "{:?}",
        doc.diagnostics()
    );
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "＿ | ＿ | ＿ | ＿");
    let mi = doc.resolve_path("mi").unwrap();
    let h = doc.parse_math_for(mi, "1,2").unwrap();
    doc.act(mi, "updateImmediateValue", &[h]);
    doc.act(mi, "updateValue", &[]);
    assert_eq!(doc.rendered_text(p), "＿ | ＿ | ＿ | 1");
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(doc.rendered_text(p), "1, 2 | 2 | 2 | 1");
}

/// A `<list type="boolean" isResponse>` of references in a when is one
/// response holding its entries as booleans: `$a.submittedResponse[k]`
/// is entry k as submitted, `true` or `false`, kept through a save and a
/// restore (#3668).
#[test]
fn a_boolean_list_marked_is_response_is_one_response_of_booleans() {
    let src = r#"<booleanInput name="b1"/><booleanInput name="b2"/>
        <answer name="a"><award matchPartial matchByExactPositions><when><list type="boolean" isResponse>$b1 $b2</list> = <list type="boolean">false true</list></when></award></answer>
        <p name="p">$a.numSubmittedResponses|$a.submittedResponse[2]|$a.submittedResponse|$a.creditAchieved</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "p"), "0|＿|＿, ＿|0");
    common::set(&mut doc, "b2", "value", 1.0);
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(common::text(&doc, "p"), "1|true|false, true|1");
    // What was submitted is kept: the inputs change, the record doesn't.
    common::set(&mut doc, "b2", "value", 0.0);
    let state = doc.save_state();
    let mut again = load(src).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(common::text(&again, "p"), "1|true|false, true|1");
}

/// A boolean answer whose award holds a `<when>` is graded by the
/// condition, its credit recorded at the submission (CORE-REQUESTS row
/// 180).
#[test]
fn a_boolean_answer_with_a_when_in_its_award_is_graded_by_it() {
    let mut doc = load(
        r#"<answer name="b"><booleanInput name="bi"/><award><when>$bi</when></award></answer><p name="p">$b.creditAchieved</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a")),
        "{:?}",
        doc.diagnostics()
    );
    let b = doc.resolve_path("b").unwrap();
    doc.submit(b);
    assert_eq!(common::text(&doc, "p"), "0");
    common::set(&mut doc, "bi", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "0", "only at a submission");
    doc.submit(b);
    assert_eq!(common::text(&doc, "p"), "1");
}

/// A `forAnswer` naming what isn't an answer is a warning at the
/// attribute, and the input is for no answer (#3686).
#[test]
fn a_for_answer_naming_no_answer_is_a_warning() {
    let doc = load(
        r#"<mathInput name="mi" forAnswer="$m"/><math name="m">x</math><answer name="a">x</answer>"#,
    )
    .unwrap();
    let w = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "doenet-w0270")
        .expect("the warning");
    assert_eq!(w.attribute.as_deref(), Some("forAnswer"));
}

/// A boolean input's response, named through the answer's record, is a
/// boolean, `true` or `false` (#3688).
#[test]
fn a_boolean_response_in_the_record_shows_as_a_boolean() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"/><booleanInput name="bi"/><award><when>$mi = x and $bi</when></award></answer><p name="p">$a.currentResponses.bi</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "false");
    common::set(&mut doc, "bi", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "true");
}

/// An answer's short description names its one written input, which is
/// then no accessibility finding; with several inputs it names none, a
/// warning at it (#4249).
#[test]
fn an_answers_short_description_names_its_one_input() {
    let doc = load(
        r#"<answer name="a"><shortDescription>Speed</shortDescription><mathInput name="mi"/><award>x</award></answer>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "doenet-a0003" || d.code == "doenet-w0209"),
        "{:?}",
        doc.diagnostics()
    );
    let doc = load(
        r#"<answer><shortDescription>Speed</shortDescription><mathInput/><mathInput/><award><when>true</when></award></answer>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "doenet-w0209" && d.message.contains("shortDescription")),
        "{:?}",
        doc.diagnostics()
    );
}

/// A credit written as text that is no number gives no credit, a warning
/// at it; a number, math (`1/2`) or `true` is no warning (#3734).
#[test]
fn a_credit_that_is_no_number_is_a_warning_and_no_credit() {
    let mut doc = load(
        r#"<answer name="a"><award credit="abc"><when>true</when></award></answer><answer name="b"><award credit="1/2"><when>true</when></award></answer><answer name="c"><award credit="true"><when>true</when></award></answer><p name="p">$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>"#,
    )
    .unwrap();
    let warned: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0271")
        .collect();
    assert_eq!(warned.len(), 1, "{:?}", doc.diagnostics());
    assert_eq!(warned[0].attribute.as_deref(), Some("credit"));
    for n in ["a", "b", "c"] {
        let x = doc.resolve_path(n).unwrap();
        doc.submit(x);
    }
    assert_eq!(common::text(&doc, "p"), "0 0.5 1");
}

/// A credit written as logic, or a choice's written as a comparison, is
/// 1 or 0 as it holds (#3759).
#[test]
fn a_credit_written_as_a_condition_is_one_or_zero() {
    let mut doc = load(
        r#"<boolean name="t">true</boolean><boolean name="f">false</boolean><textInput name="animal" prefill="cat"/>
        <answer name="a"><award credit="$t and not $f"><when>true</when></award></answer>
        <answer name="b"><choiceInput name="ci"><choice credit="$animal=cat">meow</choice><choice credit="$animal=dog">woof</choice></choiceInput></answer>
        <p name="p">$a.creditAchieved $b.creditAchieved</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics().iter().any(|d| d.code == "doenet-w0203"),
        "{:?}",
        doc.diagnostics()
    );
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0]);
    for n in ["a", "b"] {
        let x = doc.resolve_path(n).unwrap();
        doc.submit(x);
    }
    assert_eq!(common::text(&doc, "p"), "1 1");
}

#[test]
fn a_boolean_response_is_a_blank_before_the_first_submission_and_a_boolean_made_from_it_false() {
    // ANSWERS-1.2: a boolean response not yet submitted is missing, shown
    // `＿`; a `<boolean>` made from it is false (VALUES-1.3).
    let mut doc = load(
        r#"<answer name="b"><booleanInput name="bi"/><award><when>$bi</when></award></answer>
        <p name="p">$b.submittedResponse|$b.submittedResponses.bi|<boolean extend="$b.submittedResponse" />|<boolean>$b.submittedResponse</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "＿|＿|false|false");
    common::set(&mut doc, "bi", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "＿|＿|false|false");
    let b = doc.resolve_path("b").unwrap();
    doc.submit(b);
    assert_eq!(common::text(&doc, "p"), "true|true|true|true");
    common::set(&mut doc, "bi", "value", 0.0);
    doc.submit(b);
    assert_eq!(common::text(&doc, "p"), "false|false|false|false");
}

#[test]
fn a_boolean_made_from_a_text_response_is_still_a_type_mismatch() {
    // VALUES-1.2: a missing text response is a text, which no boolean is
    // made from; only a boolean response reads as false (ANSWERS-1.2).
    let doc = load(
        r#"<list name="l" type="text">a b</list><answer name="a"><award><when>$l[3] = c</when></award></answer><p name="p"><boolean extend="$a.currentResponse"/></p>"#,
    )
    .unwrap();
    assert_ne!(common::text(&doc, "p"), "false");
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
}

/// A point's coordinates as a list (`$P.xs`, #2989) are a list where an
/// answer reads them as its content (ANSWERS-1.8, #3668), and in a
/// comparison: entry by entry, not as the point's tuple. A write to them,
/// or to a list of them, still goes to the point (ACTIONS-1.1).
#[test]
fn a_point_s_xs_is_a_list_an_answer_compares_entry_by_entry() {
    for body in ["$P.xs"] {
        let src = format!(
            r#"<setup><point name="P">(1,2)</point></setup><answer name="q">{body}</answer>"#
        );
        let mut doc = load(&src).unwrap();
        let a = doc.resolve_path("q").unwrap();
        let input = doc.answer_inputs(a)[0];
        for (typed, credit) in [("1,2", 1.0), ("2,1", 0.0)] {
            let cell = doc.prop_cells(input, "expr").unwrap()[0];
            let value = doc.parse_math_for(input, typed).unwrap();
            doc.request(&[cells_core::Request { cell, value }]);
            doc.submit(a);
            assert_eq!(
                doc.value("q", "creditAchieved"),
                Some(credit),
                "{body} {typed}"
            );
        }
    }
    let doc = load(
        r#"<setup><point name="P">(1,2)</point><list name="l">1 2</list></setup>
        <p name="p"><boolean>$P.xs = $l</boolean> <boolean>$P.xs = 1, 2</boolean> <boolean>$P.xs = (1, 2)</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "true true false"
    );
    for target in ["$P.xs", "$l"] {
        let src = format!(
            r#"<point name="P">(1,2)</point><list name="l">$P.xs</list><updateValue name="u" target="{target}" newValue="(5,6)"/>"#
        );
        let doc = load(&src).unwrap();
        assert!(
            doc.diagnostics().iter().all(|d| d.code != "doenet-w0223"),
            "{target}: {:?}",
            doc.diagnostics()
        );
    }
}

/// A `<math>` made by `copy` or `extend` in an award, holding nothing of
/// its own, is the award's content: its value, compared with the input
/// (#3668). A copy of a math in error is missing, which earns nothing.
#[test]
fn a_copy_of_a_math_in_an_award_is_its_content() {
    for (src, credits) in [
        (
            r#"<math name="m">x+1</math><answer name="b"><award><math copy="$m"/></award></answer>"#,
            [1.0, 0.0],
        ),
        (
            r#"<math name="m">x+1</math><answer name="b"><award><math extend="$m"/></award></answer>"#,
            [1.0, 0.0],
        ),
        (
            r#"<math name="m">1, 4</math><answer name="b"><award><math copy="$m"/></award></answer>"#,
            [0.0, 0.0],
        ),
    ] {
        let mut doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code != "cells-unsupported"),
            "{src}: {:?}",
            doc.diagnostics()
        );
        let b = doc.resolve_path("b").unwrap();
        let input = doc.answer_inputs(b)[0];
        for (typed, credit) in ["x+1", "x"].into_iter().zip(credits) {
            let cell = doc.prop_cells(input, "expr").unwrap()[0];
            let value = doc.parse_math_for(input, typed).unwrap();
            doc.request(&[cells_core::Request { cell, value }]);
            doc.submit(b);
            assert_eq!(
                doc.value("b", "creditAchieved"),
                Some(credit),
                "{src} {typed}"
            );
        }
    }
}

/// A collection of texts or booleans in an award of a math answer can
/// never earn credit: compared with nothing (#3668), an error at it, as a
/// list of texts written alone is (#3311). One in a group in a group, or
/// in a group named, is not told. A
/// `<collect>` with no `componentType` is its own error, nothing more.
#[test]
fn a_collection_of_texts_in_an_award_of_a_math_answer_earns_nothing() {
    let setup = r#"<setup>
        <group name="g"><text>a</text><text>b</text></group>
        <group name="gm"><math>1</math><math>2</math></group>
        <collect name="c" from="$g" componentType="text"/>
        <group name="gr">$c</group>
        <repeat name="r" for="a b" valueName="v"><text>$v</text></repeat>
        <select name="s1"><option><list type="text">a b</list></option></select>
    </setup>"#;
    for (award, codes) in [
        (
            r#"<collect from="$g" componentType="text"/>"#,
            &["doenet-w0205"][..],
        ),
        ("$c", &["doenet-w0205"]),
        ("$r", &["doenet-w0205"]),
        ("$gr", &[]),
        ("$s1", &["doenet-w0205"]),
        (
            r#"<sequence type="letters" length="2"/>"#,
            &["doenet-w0205"],
        ),
        (
            r#"<group><group><collect from="$g" componentType="text"/></group></group>"#,
            &["doenet-w0205"],
        ),
        (
            r#"<group><list type="text">a b</list></group>"#,
            &["doenet-w0205"],
        ),
        (
            r#"<select><option><list type="text">c d</list></option></select>"#,
            &["doenet-w0205"],
        ),
        (r#"<collect from="$gm"/>"#, &["cells-bad-collect"]),
        (
            r#"<group><collect from="$gm"/></group>"#,
            &["cells-bad-collect"],
        ),
    ] {
        let src = format!(
            r#"{setup}<answer name="b"><mathInput><label>x</label></mathInput><award>{award}</award></answer>"#
        );
        let mut doc = load(&src).unwrap();
        let got: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(got, codes, "{award}");
        let b = doc.resolve_path("b").unwrap();
        let input = doc.answer_inputs(b)[0];
        for typed in ["a", "b"] {
            let cell = doc.prop_cells(input, "expr").unwrap()[0];
            let value = doc.parse_math_for(input, typed).unwrap();
            doc.request(&[cells_core::Request { cell, value }]);
            doc.submit(b);
            assert_eq!(
                doc.value("b", "creditAchieved"),
                Some(0.0),
                "{award} {typed}"
            );
        }
    }
}

/// A select whose options are each one bare reference (`<option>$m</option>`)
/// is read in math as the copy of what its pick names (#3668): `$s + 1`, and
/// an answer of `$s`. A reference to a math in error is the missing value
/// there: its own error is the one reported (DIAGNOSTICS-2.5).
#[test]
fn a_pick_of_bare_references_is_read_in_math() {
    let doc = load(
        r#"<math name="m">x</math><math name="n">y</math>
        <select name="s"><option>$m</option><option>$n</option></select>
        <math name="q">$s + 1</math><p name="p">$s</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.rendered_text(doc.resolve_path("p").unwrap());
    let q = doc.rendered_text(doc.resolve_path("q").unwrap());
    assert_eq!(q, format!("{p} + 1"));
    let doc = load(
        r#"<math name="m">1, 2</math>
        <select name="s"><option>$m</option><option>$m</option></select>
        <answer name="b"><label>x</label>$s</answer>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0098"]);
}

/// A `<collect isResponse>` in a when makes what it collects responses, a
/// response each (#3668): beside a text marked so, a collect of one math is
/// two responses; a collect of two maths, two.
#[test]
fn a_collect_marked_is_response_records_a_response_per_component() {
    for (src, after) in [
        (
            r#"<mathInput name="mi" prefill="x"><label>m</label></mathInput><textInput name="ti" prefill="t"><label>t</label></textInput><group name="g"><math>$mi</math></group>
            <answer name="a"><award><when><collect from="$g" componentType="math" isResponse/> = x and <text isResponse>$ti</text> = t</when></award></answer>
            <p name="p">$a.numSubmittedResponses $a.creditAchieved</p>"#,
            "2 1",
        ),
        (
            r#"<mathInput name="mi" prefill="x"><label>m</label></mathInput><mathInput name="mj" prefill="y"><label>n</label></mathInput><group name="g"><math>$mi</math><math>$mj</math></group>
            <answer name="a"><award><when><collect from="$g" componentType="math" isResponse/> = x, y</when></award></answer>
            <p name="p">$a.numSubmittedResponses $a.creditAchieved</p>"#,
            "2 1",
        ),
    ] {
        let mut doc = load(src).unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let a = doc.resolve_path("a").unwrap();
        doc.submit(a);
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), after);
    }
}

/// A list input in a case not shown is a list of none as a response, not
/// the blank (ANSWERS-1.2, #3681): a `<mathInput list>`'s an empty list, a
/// `<choiceInput selectMultiple>`'s the empty text, current and, once
/// submitted, submitted.
#[test]
fn a_list_input_in_a_case_not_shown_is_an_empty_response() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent><case condition="$b"><mathInput name="ml" list/><choiceInput name="cl" selectMultiple><choice>p</choice><choice>q</choice></choiceInput></case></conditionalContent>
        <answer name="a"><mathInput name="m"/><considerAsResponses>$ml $cl</considerAsResponses><award><when>$m = 1</when></award></answer>
        <p name="p">[$a.currentResponses.ml] [$a.currentResponses.cl] [$a.submittedResponses.ml] [$a.submittedResponses.cl]</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "[] [] [＿] [＿]");
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(doc.rendered_text(p), "[] [] [] []");
}

/// A `<conditionalContent>` with no else in a `<considerAsResponses>`
/// (#3680, row 211): its one case is a response, the blank while not shown.
/// Beside a response of another type, their places are known only as the
/// document runs, so a reference that reads them all is `doenet-e0091`
/// at it (TYPES-2.3).
#[test]
fn a_conditional_with_no_else_considered_a_response() {
    for (c, shows) in [("false", "＿"), ("true", "x")] {
        let doc = load(&format!(
            r#"<answer name="ans"><considerAsResponses><conditionalContent><case condition="{c}"><math>x</math></case></conditionalContent></considerAsResponses><award><when>true</when></award></answer><p name="p">$ans.numResponses $ans.currentResponse</p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            format!("1 {shows}")
        );
    }
    let doc = load(
        r#"<answer name="ans"><considerAsResponses><conditionalContent><case condition="true"><math>x</math></case></conditionalContent><text>a</text></considerAsResponses><award><when>true</when></award></answer><p name="p">$ans</p><p name="q">$ans.creditAchieved</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0091"]);
    assert_eq!(doc.rendered_text(doc.resolve_path("q").unwrap()), "0");
    // Cases of two types: e0082 at the conditional, the answer the box.
    let doc = load(
        r#"<answer name="ans"><considerAsResponses><conditionalContent><case condition="true"><math>x</math></case><else><text>y</text></else></conditionalContent></considerAsResponses><award><when>true</when></award></answer>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0082"]);
}

/// Several inputs none of whose answer's awards read are a response each,
/// recorded by a submission (ANSWERS-1.2, #3706), and with nothing entered
/// the answer earns nothing (ANSWERS-1.9).
#[test]
fn inputs_no_award_reads_are_responses() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="m"/><mathInput name="l" list/><award><when>true</when></award></answer>
        <p name="p">$a.currentResponses.m $a.submittedResponses.m [$a.submittedResponses.l] $a.numResponses $a.creditAchieved</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(doc.rendered_text(p), "＿ ＿ [＿] 2 0");
    doc.submit(a);
    assert_eq!(doc.rendered_text(p), "＿ ＿ [] 2 0");
    common::type_into(&mut doc, "m", "3");
    doc.submit(a);
    assert_eq!(doc.rendered_text(p), "3 3 [] 2 1");
}

/// An answer's record of several responses, read whole, is one item per
/// response, in the order of its inputs, whichever its awards read first
/// (#3706).
#[test]
fn the_record_of_several_responses_is_an_item_each() {
    let doc = load(
        r#"<answer name="a"><mathInput name="m1">1</mathInput><mathInput name="m2">2</mathInput><award><when>$m2 = 2 and $m1 = 1</when></award></answer>
        <p name="p"><list extend="$a.currentResponses" name="l"/>; $l.numItems; <sum>$a.currentResponses</sum>; <math>($a.currentResponses, 5)</math>; $a.currentResponses</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1, 2; 2; 3; (1, 2, 5); 1, 2");
}

/// An answer in an extend of a `<conditionalContent>` is the answer it
/// extends: each submission of either, the same response again too, leaves
/// both just submitted, and a change of the response neither, now and
/// after a reload.
#[test]
fn an_answer_in_an_extended_conditional_is_just_submitted_by_either() {
    for (switch, condition) in [
        ("", "true"),
        (r#"<booleanInput name="b" prefill="true"/>"#, "$b"),
    ] {
        let src = format!(
            r#"{switch}<conditionalContent name="cc"><case condition="{condition}"><answer name="ans"><mathInput name="mi"/><award>x</award></answer></case></conditionalContent><conditionalContent extend="$cc" name="e"/><p name="g">$e.ans.justSubmitted, $cc.ans.justSubmitted</p>"#
        );
        let mut doc = load(&src).unwrap();
        let shown = |doc: &Document| {
            let mut fresh = load(&src).unwrap();
            fresh.restore_state(&doc.save_state()).unwrap();
            [doc, &fresh].map(|d| d.rendered_text(d.resolve_path("g").unwrap()))
        };
        for (name, value) in [("cc", "x"), ("e", "x"), ("e", "x"), ("cc", "y"), ("e", "y")] {
            common::type_into(&mut doc, &format!("{name}.ans.mi"), value);
            let answer = doc.resolve_path(&format!("{name}.ans")).unwrap();
            doc.act(answer, "submitAnswer", &[]);
            assert_eq!(shown(&doc), ["true, true"; 2], "{condition} {name} {value}");
        }
        common::type_into(&mut doc, "e.ans.mi", "x");
        assert_eq!(shown(&doc), ["false, false"; 2], "{condition}");
    }
}

/// A boolean answer whose `<when>` names its own input records it once, and
/// several booleans among the responses are written `true` or `false`.
#[test]
fn a_boolean_response_is_recorded_once_and_written_as_one() {
    let doc = load(
        r#"<answer name="a"><booleanInput name="i"/><award><when>$i</when></award></answer>
        <answer name="b"><booleanInput name="j"/><booleanInput name="k"/><award><when>$j and $k</when></award></answer>
        <p name="p">$b.currentResponses</p>"#,
    )
    .unwrap();
    let names = |n: &str| doc.answer_response_names(doc.resolve_path(n).unwrap());
    assert_eq!(names("a"), [Some("i".to_string())]);
    assert_eq!(names("b"), [Some("j".to_string()), Some("k".to_string())]);
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "false, false");
}

/// An answer that extends or copies a component of another type is an error
/// at it, whatever is written in it: the input outlining made for it was
/// planned by no one, and the load panicked.
#[test]
fn an_answer_made_from_another_type_is_an_error() {
    for from in [
        "<text name=\"t\">7</text>",
        "<number name=\"t\">7</number>",
        "<p name=\"t\">7</p>",
    ] {
        for how in ["extend", "copyWithState"] {
            for inside in ["", "x", "<award>x</award>", "<math>x</math>"] {
                let src = format!(r#"{from}<answer name="b" {how}="$t">{inside}</answer>"#);
                let doc = cells_core::testing::test_utils::load(&src).unwrap();
                let codes: Vec<&str> = (doc.diagnostics().iter())
                    .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                    .map(|d| d.code)
                    .collect();
                assert_eq!(codes.len(), 1, "{src}: {codes:?}");
                assert!(
                    ["doenet-e0063", "doenet-e0065"].contains(&codes[0]),
                    "{src}: {codes:?}"
                );
            }
        }
    }
}

/// A `forAnswer` input is reached only through a `<when>`, so it gives an
/// answer no type: the answer adds an input of its content's (ANSWERS-1.3).
#[test]
fn a_for_answer_input_does_not_type_the_answer() {
    for (input, answer, adds) in [
        ("mathInput", r#"<award>$t</award>"#, "textInput"),
        (
            "mathInput",
            r#"<award><text>cat</text></award>"#,
            "textInput",
        ),
        ("mathInput", r#"$t"#, "textInput"),
        (
            "mathInput",
            r#"<award><boolean>true</boolean></award>"#,
            "booleanInput",
        ),
        ("mathInput", r#"<boolean>true</boolean>"#, "booleanInput"),
        ("textInput", r#"<award>$m</award>"#, "mathInput"),
        ("textInput", r#"<award><math>x</math></award>"#, "mathInput"),
        ("textInput", r#"x"#, "mathInput"),
    ] {
        let source = format!(
            r#"<text name="t">cat</text><math name="m">x</math><{input} forAnswer="$a"/><answer name="a">{answer}</answer>"#
        );
        let doc = load(&source).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert!(codes.contains(&"doenet-w0207"), "{source}: {codes:?}");
        assert!(
            !codes.iter().any(|c| c.starts_with("cells-")),
            "{source}: {codes:?}"
        );
        let own = doc.resolve_path("a[1]").unwrap();
        assert_eq!(doc.component_type(own).tag(), adds, "{source}");
    }
}

/// A container copied or shown again holds the answers it holds, one made
/// from another among them: a copy's extend shares the copy's answer, and
/// a copy in it is an answer of its own.
#[test]
fn a_container_holding_an_extend_of_its_answer_is_copied() {
    // What submitting `h.b` earns: `g.a`, `g.b`, `h.a`, `h.b`.
    for (tag, inner, outer, want) in [
        ("group", "extend", "extend", [1.0, 1.0, 1.0, 1.0]),
        ("group", "extend", "copy", [0.0, 0.0, 1.0, 1.0]),
        ("group", "copy", "copy", [0.0, 0.0, 0.0, 1.0]),
        ("group", "copy", "extend", [0.0, 1.0, 0.0, 1.0]),
        ("section", "extend", "copy", [0.0, 0.0, 1.0, 1.0]),
    ] {
        let source = format!(
            r#"<{tag} name="g"><answer name="a">2</answer><answer name="b" {inner}="$a"/></{tag}><{tag} name="h" {outer}="$g"/>"#
        );
        let mut doc = load(&source).unwrap();
        common::type_into(&mut doc, "h.b[1]", "2");
        let b = doc.resolve_path("h.b").unwrap();
        doc.act(b, "submitAnswer", &[]);
        let earned = ["g.a", "g.b", "h.a", "h.b"].map(|n| common::v(&doc, n, "creditAchieved"));
        assert_eq!(earned, want, "{source}");
    }
}

// A value that is infinite is submitted as it is, and keeps through a
// reload.
#[test]
fn an_infinite_value_is_submitted() {
    let src = r#"<number name="k">1/0</number><answer name="a"><award><when>$k > 5</when></award></answer>
        <p name="p">$a.submittedResponse $a.creditAchieved</p>"#;
    let mut doc = load(src).unwrap();
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "∞ 1");
}

// `$w` is whether the when's condition holds of what it names now, a
// boolean (answer.when-condition); the award's `fractionSatisfied` is of
// the last submission (answer.awards-credited).
#[test]
fn a_when_named_is_whether_it_holds_now() {
    let mut doc = load(
        r#"<mathInput name="i"/><mathInput name="j"/>
           <answer name="a"><award name="aw"><when name="w" matchPartial>$i=1 and $j=2</when></award></answer>
           <p name="p">[$w] $w.conditionSatisfied $w.fractionSatisfied $aw.fractionSatisfied $a.creditAchieved</p>"#,
    )
    .unwrap();
    let (a, p) = (
        doc.resolve_path("a").unwrap(),
        doc.resolve_path("p").unwrap(),
    );
    assert_eq!(doc.rendered_text(p), "[false] false 0 0 0");
    for (input, typed, now, sent) in [
        (
            "i",
            "1",
            "[false] false 0.5 0 0",
            "[false] false 0.5 0.5 0.5",
        ),
        ("j", "2", "[true] true 1 0.5 0.5", "[true] true 1 1 1"),
        (
            "i",
            "3",
            "[false] false 0.5 1 1",
            "[false] false 0.5 0.5 0.5",
        ),
    ] {
        let id = doc.parse_math(typed).unwrap();
        common::set(&mut doc, input, "expr", id);
        assert_eq!(doc.rendered_text(p), now, "{input} {typed}");
        doc.submit(a);
        assert_eq!(doc.rendered_text(p), sent, "{input} {typed}, submitted");
    }
    assert_eq!(reference::check(&doc), None);
}

// A host is told a choice's math as it records it, and may ask for it as
// it is shown.
#[test]
fn a_choice_of_a_math_is_told_as_recorded_and_as_shown() {
    let doc = load(
        r#"<answer name="a"><choiceInput name="c"><choice credit="1"><math>x^2</math></choice><choice><math>y</math></choice></choiceInput></answer>"#,
    )
    .unwrap();
    let c = doc.resolve_path("c").unwrap();
    let told = |place| {
        (
            doc.choice_recorded_text(c, place),
            doc.choice_shown_text(c, place),
        )
    };
    let some = |s: &str| Some(s.to_string());
    assert_eq!(told(1.0), (some("x^2"), some("x²")));
    assert_eq!(told(2.0), (some("y"), some("y")));
    assert_eq!(told(3.0), (None, None));
}

/// An answer that records nothing shows a blank for its response, before a
/// submission and after, not `NaN`.
#[test]
fn an_answer_with_no_response_shows_a_blank() {
    for answer in [
        "<when>$i = 4</when>",
        "<when>true</when>",
        "<award><when>true</when></award>",
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="i"/><answer name="a">{answer}</answer><p name="p">$a.currentResponses $a.currentResponse $a.submittedResponse</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), "＿ ＿ ＿", "{answer}");
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), "＿ ＿ ＿", "{answer}");
    }
}

/// An entry of a response of a fixed count, `<list isResponse>$m1 $m2</list>`,
/// is there whatever a reader enters: no info at it. One in a list a reader
/// enters may not be (DIAGNOSTICS-2.9).
#[test]
fn an_entry_every_submission_fills_has_no_info() {
    let infos = |inputs: &str, list: &str, read: &str| {
        let src = format!(
            r#"{inputs}<answer name="a"><award><when><list isResponse>{list}</list> = <list>1 2</list></when></award></answer><p>{read}</p>"#
        );
        let doc = cells_core::testing::test_utils::load(&src).unwrap();
        (doc.diagnostics().iter())
            .filter(|d| d.code == "doenet-i0054")
            .count()
    };
    let two = r#"<mathInput name="m1"/><mathInput name="m2"/>"#;
    let read = "$a.submittedResponse[1] $a.submittedResponse[2]";
    assert_eq!(infos(two, "$m1 $m2", read), 0);
    let one_a_list = r#"<mathInput name="m1"/><mathInput name="m2" list/>"#;
    assert_eq!(infos(one_a_list, "$m1 $m2", read), 2);
}
