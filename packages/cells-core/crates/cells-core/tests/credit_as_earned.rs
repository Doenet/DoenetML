//! What an award earns, and what its answer records, where a value reaches
//! it through a text, a group or a joined condition.

mod common;

use cells_core::testing::test_utils::load;
use common::{text, type_into};

/// `p` of `source` once each of `answers` is submitted, after typing.
fn submitted(source: &str, typed: &[(&str, &str)], answers: &[&str]) -> String {
    let mut doc = load(source).unwrap();
    for (input, v) in typed {
        type_into(&mut doc, input, v);
    }
    for a in answers {
        let a = doc.resolve_path(a).unwrap();
        doc.submit(a);
    }
    text(&doc, "p")
}

/// A `credit` read from a text is the number the text writes, and none
/// where it writes none (#5739).
#[test]
fn a_credit_from_a_text_is_the_number_it_writes() {
    let source = r#"<text name="t">foo</text><text name="u">0.5</text>
        <answer name="a"><booleanInput/><award credit="$t"><when>true</when></award></answer>
        <answer name="b"><booleanInput/><award credit="$u"><when>true</when></award></answer>
        <p name="p">$a.creditAchieved $b.creditAchieved</p>"#;
    assert_eq!(submitted(source, &[], &["a", "b"]), "0 0.5");
}

/// With `matchPartial`, an `or` earns its best part (#5719), a text
/// comparison beside it too, and an `xor` or a `not` only what holds whole.
#[test]
fn a_part_that_earns_some_credit_does_not_hold() {
    let source = r#"<mathInput name="l" list/><mathInput name="x"/><textInput name="ti"/>
        <answer name="a"><award><when matchPartial>$l = <list>1 6</list> or $x = 3</when></award></answer>
        <answer name="b"><award><when matchPartial>$l = <list>1 6</list> or $ti = hi</when></award></answer>
        <answer name="c"><award><when matchPartial>$l = <list>1 6</list> xor $x = 3</when></award></answer>
        <p name="p">$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>"#;
    let after = |typed: &[(&str, &str)]| submitted(source, typed, &["a", "b", "c"]);
    assert_eq!(after(&[("l", "1, 5")]), "0.5 0.5 0");
    assert_eq!(after(&[("l", "1, 6")]), "1 1 1");
    assert_eq!(after(&[("l", "1, 5"), ("x", "3")]), "1 0.5 1");
}

/// A group of one component stands for it (LISTS-2.4): a response is that
/// component's, once, however it is named (#5411).
#[test]
fn a_group_of_one_is_that_component_s_response() {
    let shown = "<p name=\"p\">$a.numSubmittedResponses $a.creditAchieved $a.submittedResponse</p>";
    for (before, when) in [
        (
            r#"<group name="g"><math name="m">1</math></group>"#,
            "$g = 1",
        ),
        (
            r#"<math name="m">1</math><group name="h">$m</group><group name="g"><group>$h</group></group>"#,
            "$g = $m",
        ),
        (
            r#"<group name="g"><mathInput name="m" prefill="1"/></group>"#,
            "$g = 1",
        ),
    ] {
        let source = format!(
            r#"{before}<answer name="a"><award><when>{when}</when></award></answer>{shown}"#
        );
        assert_eq!(submitted(&source, &[], &["a"]), "1 1 1", "{source}");
    }
    let named = r#"<group name="g"><math name="m">1</math></group><mathInput name="z"/>
        <answer name="a"><award referencesAreResponses="$g"><when>$g = 1 and $z = 2</when></award></answer>
        <answer name="b"><mathInput/><considerAsResponses>$g</considerAsResponses><award>1</award></answer>
        <p name="p">$a.submittedResponse $b.numResponses</p>"#;
    assert_eq!(submitted(named, &[], &["a"]), "1 2");
}

/// A group of a `<when>` named in an award is its condition, whether the
/// input it reads is the answer's own or not (#5091).
#[test]
fn a_group_of_a_when_is_the_condition() {
    let group = r#"<group name="g"><when>$mi = x</when></group>"#;
    for answer in [
        r#"<answer name="a"><mathInput name="mi"/><award>$g</award></answer>"#,
        r#"<mathInput name="mi"/><answer name="a"><award>$g</award></answer>"#,
    ] {
        let source = format!(r#"{group}{answer}<p name="p">$a.creditAchieved</p>"#);
        assert_eq!(submitted(&source, &[("mi", "x")], &["a"]), "1", "{source}");
        assert_eq!(submitted(&source, &[("mi", "y")], &["a"]), "0", "{source}");
    }
}

/// An `<award copy>` of an award in an iteration or a case, or copied into
/// one, writes it again there (ANSWERS-2.2, #5078), what its repeat names
/// read by the iteration.
#[test]
fn an_award_in_another_scope_is_copied() {
    let shown = r#"<p name="p">$a.creditAchieved</p>"#;
    let nested = r#"<answer name="a"><mathInput name="mi"/><award copy="$r[2].q[1].aw" credit="0.5"/></answer>
        <repeat name="r" for="4 5" valueName="v"><repeat name="q" for="7 8" valueName="w"><math name="m">$v+$w</math><award name="aw"><when>$mi = $m and $v = 5</when></award></repeat></repeat>"#;
    let from_case = r#"<answer name="a"><mathInput name="mi"/><award copy="$aw"/></answer>
        <conditionalContent><case condition="true"><math name="k">12</math><award name="aw">$k</award></case></conditionalContent>"#;
    let into_case = r#"<award name="aw"><when>$mi = 12</when></award>
        <conditionalContent><case condition="true"><answer name="a"><mathInput name="mi"/><award copy="$aw"/></answer><p name="p">$a.creditAchieved</p></case></conditionalContent>"#;
    for (source, shown, credit) in [
        (nested, shown, "0.5"),
        (from_case, shown, "1"),
        (into_case, "", "1"),
    ] {
        let source = format!("{source}{shown}");
        assert_eq!(
            submitted(&source, &[("mi", "12")], &["a"]),
            credit,
            "{source}"
        );
        assert_eq!(submitted(&source, &[("mi", "11")], &["a"]), "0", "{source}");
    }
}

/// A choice answer named by a path, or an extend of one, is the choice
/// submitted, as one named alone is (ANSWERS-1.2, #5928).
#[test]
fn a_choice_answer_by_a_path_is_the_choice_submitted() {
    let choices = r#"<choice credit="1">red</choice><choice>blue</choice>"#;
    let source = format!(
        r#"<section name="s"><answer name="a"><choiceInput name="ci">{choices}</choiceInput></answer></section>
        <answer name="b" extend="$s.a"/>
        <p name="p">$s.a, <boolean>$s.a = <text>red</text></boolean>, $b</p>"#
    );
    let mut doc = load(&source).unwrap();
    assert_eq!(text(&doc, "p"), "\u{ff3f}, false, \u{ff3f}");
    let ci = doc.resolve_path("s.ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0]);
    let a = doc.resolve_path("s.a").unwrap();
    doc.submit(a);
    assert_eq!(text(&doc, "p"), "red, true, red");
}

/// A group of one text is that text in a condition (LISTS-2.4), in an
/// answer or outside one, beside others and in an iteration.
#[test]
fn a_group_of_a_text_is_compared_as_the_text() {
    let source = r#"<group name="g"><textInput name="ti"/></group><group name="n"><math>3</math></group>
        <repeat name="r" for="1 2"><group name="h"><text>hi</text></group></repeat>
        <answer name="a"><award><when>$g = hi there and $n = 3</when></award></answer>
        <p name="p">$a.creditAchieved <boolean>$g = hi there</boolean> <boolean>$g != hi</boolean> <boolean>$r[2].h = hi</boolean></p>"#;
    let mut doc = load(source).unwrap();
    let typed = doc.typed_text("hi there");
    common::set(&mut doc, "ti", "value", typed);
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(text(&doc, "p"), "1 true true true");
}

/// A response shows to the answer's `displayDigitsForResponses`, 10 by
/// default, however it is read: by the answer's name, in a text or a math,
/// and among several (answer.display-digits-for-responses).
#[test]
fn a_response_shows_to_its_answers_digits_however_it_is_read() {
    let of = |digits: &str| {
        format!(
            r#"<number name="n">4</number><answer name="a"{digits}><mathInput name="mi"/><award>1</award></answer>
            <answer name="b"{digits}><mathInput name="m1"/><mathInput name="m2"/><award><when>$m1 = $m2</when></award></answer>
            <p name="p">$a <text>$a</text> <math>$a</math> <text>$a.submittedResponse</text> <text><math>$a</math></text>|$b.submittedResponses|<text>$b.submittedResponses.m1</text></p>"#
        )
    };
    let typed: Vec<_> = ["mi", "m1", "m2"]
        .map(|n| (n, "0.33333333333333333"))
        .into();
    for (digits, x) in [
        ("", "0.3333333333"),
        (r#" displayDigitsForResponses="2""#, "0.33"),
        (r#" displayDigitsForResponses="$n""#, "0.3333"),
    ] {
        assert_eq!(
            submitted(&of(digits), &typed, &["a", "b"]),
            format!("{x} {x} {x} {x} {x}|{x}, {x}|{x}"),
            "{digits}"
        );
    }
}
