//! A copy of an answer is its source's DoenetML written again, with what the
//! copy writes over it (COPIES-1.1, COPIES-1.9): one that writes an attribute
//! deciding how it grades, or content of its own, has its source's other
//! attributes, inputs and awards, and grades on its own.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::{text, type_into};

fn refused(doc: &Document) -> usize {
    (doc.diagnostics().iter())
        .filter(|d| d.code == "cells-unsupported")
        .count()
}

fn submit(doc: &mut Document, name: &str) {
    let answer = doc.resolve_path(name).unwrap();
    doc.act(answer, "submitAnswer", &[]);
}

/// Each kind of answer, by what a copy of it writes: none is refused, and
/// each has its source's weight and one response.
#[test]
fn a_copy_that_writes_how_it_grades_has_the_rest_of_its_source() {
    for content in [
        "<mathInput name=\"i\"/><award>1</award>",
        "<mathInput/><award>1</award>",
        "<label>L</label><award>1</award>",
        "1",
        "<textInput name=\"i\"/><award>x</award>",
        "<choice credit=\"1\">x</choice><choice>y</choice>",
        "<mathInput name=\"i\"/><award name=\"w\"><when>$i = 1</when></award>",
    ] {
        for setting in ["symbolicEquality", "maxNumAttempts=\"3\""] {
            let source = format!(
                r#"<answer name="a" weight="3">{content}</answer><answer name="c" copy="$a" {setting}/><p name="p">$c.weight $c.numResponses</p>"#
            );
            for load in [load, load_unpruned] {
                let doc = load(&source).unwrap();
                assert_eq!(refused(&doc), 0, "{source}");
                assert_eq!(text(&doc, "p"), "3 1", "{source}");
            }
        }
    }
}

/// It grades by its source's settings and its own, with its own attempts.
#[test]
fn it_grades_by_its_sources_settings_and_its_own() {
    let source = r#"<answer name="a" symbolicEquality maxNumAttempts="2"><mathInput name="i"/><award>x+x</award></answer>
<answer name="c" copy="$a" maxNumAttempts="1"/><answer name="d" copy="$a" symbolicEquality="false"/><answer name="e" copy="$a"><award credit="0.5">2x</award></answer>
<p name="p">$a.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved</p><p name="left">$a.numAttemptsLeft $c.numAttemptsLeft $d.numAttemptsLeft $e.numAttemptsLeft</p>"#;
    for load in [load, load_unpruned] {
        let mut doc = load(source).unwrap();
        assert_eq!(text(&doc, "left"), "2 1 2 2");
        for name in ["c", "d", "e"] {
            type_into(&mut doc, &format!("{name}.i"), "2x");
            submit(&mut doc, name);
        }
        assert_eq!(text(&doc, "p"), "0 0 1 0.5");
        assert_eq!(text(&doc, "left"), "2 0 1 1");
        type_into(&mut doc, "i", "x+x");
        submit(&mut doc, "a");
        assert_eq!(text(&doc, "p"), "1 0 1 0.5");
        let mut reloaded = load(source).unwrap();
        reloaded.restore_state(&doc.save_state()).unwrap();
        assert_eq!(text(&reloaded, "p"), "1 0 1 0.5");
        assert_eq!(text(&reloaded, "left"), "1 0 1 1");
    }
}

/// In an iteration, of the answer there and with its value; and a copy of a
/// copy. One named by an index too, or it is refused, where a setting reads
/// its iteration, not graded by less than its source writes.
#[test]
fn it_is_of_the_answer_its_name_gives() {
    let source = r#"<repeat name="r" for="1 2" valueName="v"><answer name="a" weight="3">$v</answer><answer name="c" copy="$a" symbolicEquality/><number name="w">$c.weight</number></repeat>
<answer name="b" displayDigitsForResponses="4" weight="2">x</answer><answer name="d" copy="$b" weight="5"/><answer name="f" copy="$d" symbolicEquality/><p name="p">$r[1].w $r[2].w $d.displayDigitsForResponses $f.weight $f.displayDigitsForResponses</p>"#;
    for load in [load, load_unpruned] {
        let doc = load(source).unwrap();
        assert_eq!(refused(&doc), 0);
        assert_eq!(text(&doc, "p"), "3 3 4 5 4");
    }
    for copy in ["symbolicEquality/>", "><award>2</award></answer>"] {
        for (weight, refusals) in [("3", 0), ("$v", 1)] {
            let source = format!(
                r#"<repeat name="r" for="1 2" valueName="v"><answer name="a" weight="{weight}"><award>1</award></answer></repeat><answer name="c" copy="$r[2].a" {copy}<p name="p">$c.weight</p>"#
            );
            let doc = load(&source).unwrap();
            assert_eq!(refused(&doc), refusals, "{source}");
            if refusals == 0 {
                assert_eq!(text(&doc, "p"), "3", "{source}");
            }
        }
    }
}

/// Of its source's `type` too, where it writes an award alone; an input it
/// writes has the type it is of.
#[test]
fn it_is_of_its_sources_type_where_it_writes_no_input() {
    let source = r#"<answer name="a" type="text"><textInput name="t"/><award>cat</award></answer><answer name="b" copy="$a"><award credit="0.5">dog</award></answer>
<answer name="e" type="text">cat</answer><answer name="c" copy="$e"><mathInput name="i"/></answer>
<p name="p">$b.creditAchieved $b.submittedResponse; $c.submittedResponses $c.numResponses</p>"#;
    for load in [load, load_unpruned] {
        let mut doc = load(source).unwrap();
        assert!(doc.diagnostics().iter().all(|d| d.code != "doenet-e0092"));
        type_into(&mut doc, "c.i", "z");
        submit(&mut doc, "c");
        let input = doc.resolve_path("b.t").unwrap();
        let dog = doc.typed_text("dog");
        doc.act(input, "updateImmediateValue", &[dog]);
        doc.act(input, "updateValue", &[]);
        submit(&mut doc, "b");
        assert_eq!(text(&doc, "p"), "0.5 dog; z 1");
    }
}
