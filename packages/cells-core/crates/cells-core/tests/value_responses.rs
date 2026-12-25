//! Values an answer records as responses (ADR 0098), where the core's
//! bookkeeping is the point: which are its inputs and which values it
//! records beside them, and what a refusal says. How they credit a
//! submit is in `src/components/values/answer.spec.rs`.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::{type_into, v};

fn submit(doc: &mut Document, name: &str) {
    let a = doc.resolve_path(name).unwrap();
    doc.submit(a);
    assert_eq!(reference::check(doc), None);
}

#[test]
fn consider_as_responses_naming_inputs_makes_them_its_inputs() {
    let doc = load(
        r#"<mathInput name="P"/><mathInput name="Q"/>
           <answer name="a">
             <considerAsResponses>$P $Q</considerAsResponses>
             <award><when>$Q > $P</when></award>
           </answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(doc.answer_inputs(a).len(), 2);
}

/// A text is recorded as a text (ANSWERS-2.1), and an entry of a list as
/// its value (#3680), in the spec; a repeat in it makes a response of each
/// reference in its body, one per iteration (#3680).
#[test]
fn consider_as_responses_holding_a_repeat_records_each_iteration() {
    let mut doc = load(
        r#"<number name="n">3</number>
           <answer name="a"><considerAsResponses>$n <repeat for="1 2" valueName="v">$v</repeat></considerAsResponses>
             <award><when>$n = 3</when></award></answer>
           <p name="p">$a.numResponses $a.numSubmittedResponses</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "3 0");
    submit(&mut doc, "a");
    assert_eq!(doc.rendered_text(p), "3 3");
}

#[test]
fn an_answer_records_each_value_with_or_without_an_input() {
    let mut doc = load(
        r#"<number name="n">3</number><mathInput name="mi"/>
           <answer name="a"><considerAsResponses>$n</considerAsResponses>
             <award><when>$mi = $n</when></award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(doc.answer_inputs(a).len(), 0);
    let recorded = doc.answer_recorded(a);
    assert_eq!(recorded.len(), 1);
    assert!(recorded[0].1.is_none());
    type_into(&mut doc, "mi", "3");
    submit(&mut doc, "a");
    assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
    assert_eq!(doc.cells[recorded[0].0.index()], 3.0);
}

/// A response of one value has no entry, the first or another, whether its
/// input is in the answer, one of several, recorded from outside or
/// copied: `doenet-e0101` at load. One of a list input has its entries.
#[test]
fn a_response_of_one_value_has_no_entry() {
    let setup = r#"<mathInput name="out" prefill="5"/><mathInput name="lo" list="true" prefill="7,8"/>
        <answer name="a"><mathInput name="mi" prefill="5"/><award>5</award></answer>
        <answer name="b"><mathInput name="mj" prefill="5"/><mathInput name="mk" prefill="6"/><award><when>$mj=5 and $mk=6</when></award></answer>
        <answer name="d"><award><when>$out=5</when></award><considerAsResponses>$out $lo</considerAsResponses></answer>
        <answer name="e" copy="$a"/>"#;
    let shown = |read: &str| {
        let doc =
            cells_core::testing::test_utils::load(&format!(r#"{setup}<p name="p">{read}</p>"#))
                .unwrap();
        let codes: Vec<String> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| d.code.to_string())
            .collect();
        (doc.rendered_text(doc.resolve_path("p").unwrap()), codes)
    };
    for read in [
        "$a.currentResponses.mi[1]",
        "$a.submittedResponses.mi[2]",
        "$b.currentResponses.mj[1]",
        "$d.currentResponses.out[1]",
        "$e.currentResponses.mi[1]",
    ] {
        assert_eq!(shown(read).1, ["doenet-e0101"], "{read}");
    }
    assert_eq!(shown("$d.currentResponses.lo[2]"), ("8".into(), vec![]));
}

/// A list of points, numbers or maths a `<considerAsResponses>` holds is
/// one response holding the list, of as many items as it has when
/// submitted, through a reload (answer.consider-as-responses); a list of
/// texts, which no math holds, is refused.
#[test]
fn a_list_considered_as_a_response_is_one_holding_it() {
    let text = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    let source = |considered: &str| {
        format!(
            r#"<mathInput name="n" prefill="2"/><graph><function name="f">x+1</function><cobwebPolyline name="cw" function="$f" initialPoint="(1,0)" numPoints="$n"/><polyline name="pl" vertices="(1,2) (3,4)"/></graph><list name="nl" type="number">5 6</list><list name="tl" type="text">a b</list><answer name="a"><award><when>true</when></award><considerAsResponses>{considered}</considerAsResponses></answer><p name="p">$a.numResponses|$a.currentResponses|$a.submittedResponses</p>"#
        )
    };
    for (considered, two, three) in [
        ("$cw.vertices", "(1, 0), (0, 0)", "(1, 0), (0, 0), (0, 0)"),
        (
            r#"<list type="math">$cw.vertices</list>"#,
            "(1, 0), (0, 0)",
            "(1, 0), (0, 0), (0, 0)",
        ),
        ("$pl.vertices", "(1, 2), (3, 4)", "(1, 2), (3, 4)"),
        ("$nl", "5, 6", "5, 6"),
    ] {
        let src = source(considered);
        let mut doc = load(&src).unwrap();
        assert_eq!(text(&doc), format!("1|{two}|\u{ff3f}"), "{considered}");
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        common::type_into(&mut doc, "n", "3");
        assert_eq!(text(&doc), format!("1|{three}|{two}"), "{considered}");
        let mut fresh = load(&src).unwrap();
        fresh.restore_state(&doc.save_state()).unwrap();
        assert_eq!(text(&fresh), text(&doc), "{considered}, reloaded");
    }
    for considered in ["$tl", r#"<list type="text">a b</list>"#] {
        let doc = load(&source(considered)).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-unsupported"),
            "{considered}"
        );
    }
}

/// A field naming one of an answer's responses, where it also records a
/// list whole, whose reference is written nowhere: the load read that
/// reference's path and stopped the core.
#[test]
fn a_field_beside_a_list_recorded_whole_names_its_response() {
    let doc = load(
        r#"<setup><list name="l" type="math">1 2</list><number name="k">7</number></setup>
           <graph decorative><cobwebPolyline name="c" function="x/2" initialPoint="(1,0)" numPoints="3"/></graph>
           <answer name="a"><award><when>true</when></award>
             <considerAsResponses><number name="n">$k</number> $c.vertices $l</considerAsResponses></answer>
           <boolean name="b">$a.submittedResponses.n = 1</boolean>
           <boolean name="none">$a.submittedResponses.other = 1</boolean>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics().iter().any(|d| d.message.contains(".n'")),
        "{:?}",
        doc.diagnostics()
    );
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "doenet-e0101" && d.message.contains("other")),
        "{:?}",
        doc.diagnostics()
    );
}

/// Every boolean a `<number convertBoolean>` writes counts as 1 or 0, in
/// any arithmetic, function or comparison around it (VALUES-1.4, #3511).
#[test]
fn a_number_counts_the_logic_written_in_it() {
    let cases = [
        ("(1 &lt; 2) + 1 = 2", "1"),
        ("($n > 1) = $b", "1"),
        ("not (($n > 1) + 1 = 2)", "0"),
        ("(($n > 1) + 1) * (($n &lt; 1) + 3)", "6"),
        ("max($n > 1, 5, $b)", "5"),
        ("isnumber($n) + 1", "2"),
        ("isnumber(($n > 1) + 1) = $b", "1"),
        ("2($n > 1)", "2"),
        ("($n > 1)^2 + ($b or false)", "2"),
        ("sec($n > 9)", "1"),
        ("($m = $k) + 1", "2"),
        ("(1 &lt; $n &lt; 3) + 1", "2"),
        ("$n.hide + ($n > 1)", "1"),
        // A number is no operand of a connective, nor is a sum of counts.
        ("$n and $b", "0"),
        ("(($n > 1) + 1) and $b", "\u{ff3f}"),
    ];
    for (content, shows) in cases {
        let doc = load(&format!(
            r#"<setup><boolean name="b">true</boolean><number name="n">2</number><math name="m">y</math><math name="k">y</math></setup>
               <p name="p"><number convertBoolean>{content}</number></p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), shows, "{content}");
    }
}

/// A boolean input in an answer whose award holds on another boolean input
/// is a response of it, and loads: its plan was never made, a panic.
#[test]
fn a_boolean_answer_whose_award_reads_another_input_loads_and_grades() {
    for when in ["$o", "not $o", "$o = true", "$o and true"] {
        let mut doc = load(&format!(
            r#"<booleanInput name="o"/><answer name="a"><booleanInput name="i"/><award><when>{when}</when></award></answer>
               <p name="p">$a.submittedResponses.i|$a.creditAchieved</p>"#
        ))
        .unwrap();
        let text = |doc: &Document| doc.rendered_text(doc.resolve_path("p").unwrap());
        assert_eq!(text(&doc), "\u{ff3f}|0", "{when}");
        let credit = if when == "not $o" { "0" } else { "1" };
        for name in ["o", "i"] {
            common::set(&mut doc, name, "value", 1.0);
        }
        submit(&mut doc, "a");
        assert_eq!(text(&doc), format!("true|{credit}"), "{when}");
    }
}

/// With no input of its own, an answer's responses are all its awards read,
/// an input elsewhere and a value beside it alike (ANSWERS-2.1, #4338); with
/// one of its own, or one `forAnswer` gives it, those alone.
#[test]
fn a_value_read_beside_an_input_elsewhere_is_a_response_too() {
    let of = |src: &str| {
        let doc = cells_core::testing::test_utils::load(&format!(
            r#"<graph><point name="P">(1,2)</point></graph><number name="n">3</number><numberList name="l">1 2</numberList>{src}<p name="c">$a.numResponses</p>"#
        ))
        .unwrap();
        common::text(&doc, "c")
    };
    let mi = r#"<mathInput name="mi"/>"#;
    for (src, n) in [
        (format!("{mi}<answer name='a'><award><when>$P.x > 0 and $mi = 1</when></award></answer>"), "2"),
        (format!("{mi}<answer name='a'><award><when>$mi = $n</when></award></answer>"), "2"),
        (format!("{mi}<answer name='a'><award><when>$mi = $l[1] and $mi != $l[2]</when></award></answer>"), "3"),
        (format!("{mi}<answer name='a'><award><when>$mi = $n</when></award><award><when>$n = $mi</when></award></answer>"), "2"),
        (format!("{mi}<answer name='a'><award referencesAreResponses='$mi'><when>$mi = $n</when></award></answer>"), "1"),
        (format!("<answer name='a'>{mi}<award><when>$mi = $n</when></award></answer>"), "1"),
        ("<mathInput name='mi' forAnswer='$a'/><answer name='a'><award><when>$mi = $n</when></award></answer>".into(), "1"),
    ] {
        assert_eq!(of(&src), n, "{src}");
    }
}

/// A bare `$a` of an answer with several responses is refused, whatever they
/// are (ANSWERS-1.2), not the first of them alone.
#[test]
fn a_bare_reference_to_an_answer_of_several_values_is_an_error() {
    let doc = cells_core::testing::test_utils::load(
        r#"<booleanInput name="b"/><number name="n">3</number>
        <answer name="a"><award><when>$b or $n = 3</when></award></answer><p>$a</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0102"));
}

/// A host's event has the responses in the order the awards read them, an
/// input elsewhere among the values (ANSWERS-2.1), as the JavaScript core
/// sends them.
#[test]
fn an_events_responses_are_in_the_order_read() {
    for (when, texts) in [
        ("$n = $mi", ["3", "7"].as_slice()),
        ("$mi = $n", &["7", "3"]),
        ("$n = $m2 and $mi = $k", &["3", "8", "7", "x"]),
    ] {
        let mut doc = load(&format!(
            r#"<number name="n">3</number><math name="k">x</math><mathInput name="mi" prefill="7"/><mathInput name="m2" prefill="8"/><answer name="a"><award><when>{when}</when></award></answer>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        submit(&mut doc, "a");
        let sent: Vec<String> = (doc.submission(a).into_iter()).map(|r| r.text).collect();
        assert_eq!(sent, texts, "{when}");
    }
}
