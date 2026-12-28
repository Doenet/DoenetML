//! An emptied entry (the plain NaN) into a value that starts as the blank
//! is the blank again, live as after a reload (#4555, #4604); one into a
//! `<number>` is refused (INTERACTION-1.1, #3202).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

fn cleared(doenet: &str) -> (String, String) {
    let mut doc = load(doenet).unwrap();
    set(&mut doc, "mi", "value", 0.5);
    assert_eq!(text(&doc, "p"), "0.5|1.5", "{doenet}");
    set(&mut doc, "mi", "value", f64::NAN);
    let live = text(&doc, "p");
    let mut reloaded = load(doenet).unwrap();
    reloaded.restore_state(&doc.save_state()).unwrap();
    (live, text(&reloaded, "p"))
}

#[test]
fn an_images_aspect_ratio_cleared_is_the_blank_through_a_reload() {
    let blank = "\u{ff3f}|\u{ff3f}".to_string();
    assert_eq!(
        cleared(
            r#"<graph><image source="a.png" name="im" decorative/></graph><mathInput name="mi" bindValueTo="$im.aspectRatio"/><p name="p">$im.aspectRatio|<number>$im.aspectRatio + 1</number></p>"#
        ),
        (blank.clone(), blank)
    );
}

#[test]
fn a_number_keeps_its_value_when_a_reader_clears_its_input() {
    let kept = "0.5|1.5".to_string();
    assert_eq!(
        cleared(
            r#"<number name="n">3</number><mathInput name="mi" bindValueTo="$n"/><p name="p">$n|<number>$n + 1</number></p>"#
        ),
        (kept.clone(), kept)
    );
}

/// A number response computed with no value (`0/0`) is recorded as NaN,
/// and one computed from a blank as the blank, live and after a reload
/// (VALUES-2.3, #4338).
#[test]
fn a_response_of_no_value_is_recorded_as_nan() {
    let src = r#"<mathInput name="mi"/>
<answer name="a"><award><when><number isResponse>2$mi</number> = 6</when></award></answer>
<answer name="c"><award><when><number isResponse>0/0</number> = 1</when></award></answer>
<p name="p">[$a.submittedResponse] [$c.submittedResponse]</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(text(&doc, "p"), "[\u{ff3f}] [\u{ff3f}]");
    for a in ["a", "c"] {
        let a = doc.resolve_path(a).unwrap();
        doc.submit(a);
    }
    assert_eq!(text(&doc, "p"), "[\u{ff3f}] [NaN]");
    let mut reloaded = load(src).unwrap();
    reloaded.restore_state(&doc.save_state()).unwrap();
    assert_eq!(text(&reloaded, "p"), "[\u{ff3f}] [NaN]");
}

/// A boolean response with no value is recorded as false: a boolean is
/// never blank, but a response not yet submitted is (VALUES-1.3, #4372).
#[test]
fn a_boolean_response_of_no_value_is_recorded_as_false() {
    let mut doc = load(
        r#"<number name="five">5</number><list type="boolean" name="bl">true</list>
<answer name="a"><award><when><boolean isResponse>$bl[$five]</boolean></when></award></answer>
<p name="p">$a.submittedResponse</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "\u{ff3f}");
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(text(&doc, "p"), "false");
}

/// A condition compares an answer's text response as a text, as it does the
/// input's: before a submission, a blank, which equals nothing (#4487).
#[test]
fn a_text_response_compares_in_a_condition() {
    let mut doc = load(
        r#"<answer name="a"><textInput name="ti"/><award>hello</award></answer>
<p name="p"><boolean>$a.submittedResponse = hello</boolean> <boolean>$a.submittedResponse = <text/></boolean> <boolean>$a.submittedResponse = $a.currentResponse and $a.currentResponses.ti != b</boolean> <conditionalContent><case condition="$a.submittedResponse = hello">y</case><else>n</else></conditionalContent></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.diagnostics()
            .iter()
            .filter(|d| d.message.contains("text value"))
            .count(),
        0
    );
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(text(&doc, "p"), "false false false n");
    doc.submit(a);
    assert_eq!(text(&doc, "p"), "false true true n");
    let ti = doc.resolve_path("ti").unwrap();
    let hello = doc.typed_text("hello");
    doc.act(ti, "updateImmediateValue", &[hello]);
    doc.act(ti, "updateValue", &[]);
    assert_eq!(text(&doc, "p"), "false true false n");
    doc.submit(a);
    assert_eq!(text(&doc, "p"), "true false true y");
}
