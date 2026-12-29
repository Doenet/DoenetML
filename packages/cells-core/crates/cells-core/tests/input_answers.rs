//! The answer whose credit an input shows (answer.color-correctness), and
//! the input a submission records (ANSWERS-1.2).

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};

/// The document loaded pruned, and with every cell kept.
fn both(src: &str) -> [Document; 2] {
    [load(src).unwrap(), load_unpruned(src).unwrap()]
}

/// Input `input` shows the credit of `answer`, whose submission records it.
fn colored(doc: &Document, input: &str, answer: &str) {
    let i = doc.resolve_path(input).unwrap();
    let a = doc.resolve_path(answer).unwrap();
    assert_eq!(doc.input_answer(i), Some(a), "{input} in {answer}");
    let inputs: Vec<_> = (doc.answer_recorded(a).into_iter())
        .map(|(_, input)| input)
        .collect();
    assert_eq!(inputs, [Some(i)], "{answer} records {input}");
    let name = input.rsplit('.').next().map(str::to_string);
    assert_eq!(doc.answer_response_names(a), [name]);
}

// The copied answer reads its input through a copy of its own.
#[test]
fn an_input_of_a_copied_answer_shows_that_answers_credit() {
    for (input, compared) in [
        ("<mathInput name=\"mi\"/>", "$mi = 1"),
        ("<textInput name=\"mi\"/>", "$mi = x"),
        ("<booleanInput name=\"mi\"/>", "$mi"),
        (
            "<choiceInput name=\"mi\"><choice>x</choice><choice>y</choice></choiceInput>",
            "$mi = x",
        ),
        (
            "<choiceInput name=\"mi\" selectMultiple><choice>x</choice><choice>y</choice></choiceInput>",
            "$mi = x",
        ),
    ] {
        let src = format!(
            r#"<group name="g"><answer name="a">{input}<award><when>{compared}</when></award></answer></group>
               <group name="h" copy="$g"/>"#
        );
        for doc in both(&src) {
            colored(&doc, "g.a.mi", "g.a");
            colored(&doc, "h.a.mi", "h.a");
        }
    }
}

#[test]
fn a_list_input_shows_its_answers_credit() {
    for award in [
        "<award><when>$mi = (1,2)</when></award>",
        "<award>1,2</award>",
    ] {
        let src = format!(r#"<answer name="a"><mathInput name="mi" list/>{award}</answer>"#);
        for doc in both(&src) {
            colored(&doc, "mi", "a");
        }
    }
}

// An input written elsewhere is the answer's only with `forAnswer`, the one
// it names, not the first that reads it.
#[test]
fn an_input_written_elsewhere_shows_the_credit_of_its_for_answer() {
    let src = r#"<mathInput name="mb" forAnswer="$b"/><mathInput name="mk"/>
        <answer name="a"><award><when>$mb = 1</when></award></answer>
        <answer name="b"><award><when>$mb = 1</when></award></answer>
        <answer name="c"><award><when>$mk = 1</when></award></answer>
        <group name="g"><mathInput name="mi" forAnswer="$d"/><answer name="d"><award><when>$mi = 1</when></award></answer></group>
        <group name="h" copy="$g"/>"#;
    for doc in both(src) {
        colored(&doc, "mb", "b");
        colored(&doc, "g.mi", "g.d");
        colored(&doc, "h.mi", "h.d");
        assert_eq!(doc.input_answer(doc.resolve_path("mk").unwrap()), None);
    }
}
