//! Settings written with references (ATTRIBUTES-1.2). What an answer's or a
//! container's check-work button says, written with
//! references (answer.submit-label, #4820): the text they make, followed.
//! Written so, it leaves the answer's other settings as they are.

mod common;
use cells_core::testing::test_utils::load;
use common::*;

const IN: &str = "<mathInput/><award>1</award>";

#[test]
fn a_submit_label_of_text_and_references_follows_them() {
    let mut doc = load(&format!(
        r#"<text name="t">Me</text><mathInput name="n" prefill="3"/>
        <answer name="a" submitLabel="Check $t">{IN}</answer><answer name="b" submitLabel="$n">{IN}</answer>
        <section name="s" sectionWideCheckWork submitLabel="Go $n $t!"><answer>{IN}</answer></section>
        <answer name="e" extend="$a"/><answer name="c" copy="$b"/>
        <p name="p">$a.submitLabel|$b.submitLabel|$s.submitLabel|$e.submitLabel|$c.submitLabel</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "Check Me|3|Go 3 Me!|Check Me|3");
    type_into(&mut doc, "n", "5");
    assert_eq!(text(&doc, "p"), "Check Me|5|Go 5 Me!|Check Me|5");
}

/// The answer's `showCorrectness` and `colorCorrectness` were read as not
/// written.
#[test]
fn a_setting_written_with_a_reference_leaves_the_others() {
    for attr in [
        r#"submitLabel="$t""#,
        r#"submitLabel="Go $t""#,
        r#"displayDigitsForCreditAchieved="$n""#,
    ] {
        let doc = load(&format!(
            r#"<text name="t">Me</text><number name="n">3</number><answer name="a" {attr} showCorrectness="false" colorCorrectness="false">{IN}</answer>
            <p name="p">$a.showCorrectness $a.colorCorrectness</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "false false", "{attr}");
    }
}

/// `<paginatorControls>` says whether its own `disabled` disables it, a
/// reference or an expression followed.
#[test]
fn paginator_controls_disabled_by_a_reference_follow_it() {
    let mut doc = load(
        r#"<booleanInput name="b"/><mathInput name="n" prefill="1"/><paginator name="pg"><section><p>1</p></section><section><p>2</p></section></paginator>
        <paginatorControls name="c" paginator="$pg" disabled="$b"/><paginatorControls name="d" paginator="$pg" disabled="$n > 2"/><p name="p">$c.disabledDirectly $d.disabledDirectly</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false false");
    set(&mut doc, "b", "value", 1.0);
    type_into(&mut doc, "n", "5");
    assert_eq!(text(&doc, "p"), "true true");
}
