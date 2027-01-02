//! An input a `<when>` reads is a response however deep in the condition it
//! is read (ANSWERS-2.1): in a `<boolean>` of an `<xor>`, in a `<number>` of
//! a `<max>`; the responses in the order the condition names them.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn an_input_in_a_component_of_a_condition_is_a_response() {
    for (condition, credit) in [
        (
            "<xor><boolean>$x = 1</boolean><boolean>$y = 3</boolean></xor>",
            "1",
        ),
        (
            "<and><boolean>$x = 1</boolean><boolean>$y = 2</boolean></and>",
            "1",
        ),
        (
            "<or><boolean>$x = 7</boolean><boolean>$y = 7</boolean></or>",
            "0",
        ),
        ("<max><number>$x</number><number>$y</number></max> = 2", "1"),
        (
            "<not><and><boolean>$x = 1</boolean><boolean>$y = 3</boolean></and></not>",
            "1",
        ),
        ("<boolean>$x = 1</boolean> and $y = 2", "1"),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="x" prefill="1"/><mathInput name="y" prefill="2"/><answer name="a"><award><when>{condition}</when></award></answer><p name="p">$a.creditAchieved $a.numResponses $a.submittedResponses</p>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        let submitted = format!("{credit} 2 1, 2");
        assert_eq!(text(&doc, "p"), submitted, "{condition}");
        // What is typed after counts at the next submission only.
        common::type_into(&mut doc, "y", "9");
        assert_eq!(text(&doc, "p"), submitted, "{condition}");
    }
}

// Each premise's, as `matching.saving` says, not the first's.
#[test]
fn the_responses_of_a_matching_are_those_of_every_premise() {
    let mut doc = load(
        r#"<matching name="m" shuffleOrder="false"><label>L</label><match><premise>p1</premise><response>r1</response></match><match><premise>p2</premise><response>r2</response></match></matching><p name="p">[$m.currentResponses] [$m.submittedResponses]</p>"#,
    )
    .unwrap();
    let m = doc.resolve_path("m").unwrap();
    doc.act(m, "setMatch", &[1.0, 2.0, 1.0]);
    doc.act(m, "setMatch", &[2.0, 1.0, 1.0]);
    assert_eq!(text(&doc, "p"), "[2, 1] []");
    doc.act(m, "submitAnswer", &[]);
    assert_eq!(text(&doc, "p"), "[2, 1] [2, 1]");
}

// The references in a conditional of a `<when>` are in the award
// (ANSWERS-2.1): those of its conditions, and those of each case.
#[test]
fn an_input_that_a_case_of_a_condition_reads_is_a_response() {
    for (condition, recorded) in [
        (
            "<conditionalContent><case condition='$x = 1'><boolean>true</boolean></case><else><boolean>false</boolean></else></conditionalContent>",
            "1 1",
        ),
        (
            "<conditionalContent><case condition='$x = 1'>$y</case><else>7</else></conditionalContent> = 2",
            "2 1, 2",
        ),
        (
            "<conditionalContent><case condition='$x = 1 and $y = 2'><number>$y</number></case><else>$x</else></conditionalContent> = 2",
            "2 1, 2",
        ),
        (
            "<math><conditionalContent><case condition='$x = 1'>$y</case></conditionalContent></math> = 2",
            "2 1, 2",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="x" prefill="1"/><mathInput name="y" prefill="2"/><answer name="a"><award><when>{condition}</when></award></answer><p name="p">$a.creditAchieved $a.numResponses $a.submittedResponses</p>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(text(&doc, "p"), format!("1 {recorded}"), "{condition}");
    }
}
