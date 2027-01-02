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
/// submitted, through a reload (answer.consider-as-responses); so is a
/// list of texts, entry by entry.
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
    // A list of texts, one response holding it, entry by entry (#3412).
    for considered in ["$tl", r#"<list type="text">a b</list>"#] {
        let mut doc = load(&source(considered)).unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-unsupported"),
            "{considered}"
        );
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(text(&doc), "1|a, b|a, b", "{considered}");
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

/// What `p` shows once every answer named is submitted.
fn after_submit(doenetml: &str, answers: &[&str]) -> String {
    let mut doc = load(doenetml).unwrap();
    for a in answers {
        submit(&mut doc, a);
    }
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// A bare `$a` is the one response, of its type (ANSWERS-1.2), whether a
/// value is recorded or an input elsewhere read, as is an extend's.
#[test]
fn a_bare_reference_to_an_answer_is_its_one_response() {
    for (made, when, shown) in [
        (r#"<number name="n">3</number>"#, "$n = 3", "3"),
        (r#"<text name="n">x</text>"#, "$n = x", "x"),
        (r#"<math name="n">y</math>"#, "$n = y", "y"),
        (r#"<boolean name="n">true</boolean>"#, "$n", "true"),
        (r#"<boolean name="n">false</boolean>"#, "$n", "false"),
        (r#"<booleanInput name="n" prefill="true"/>"#, "$n", "true"),
        (r#"<textInput name="n" prefill="x"/>"#, "$n = x", "x"),
        (r#"<mathInput name="n" prefill="y"/>"#, "$n = y", "y"),
        ("", "<boolean isResponse>2 = 2</boolean>", "true"),
    ] {
        let doenetml = format!(
            r#"{made}<answer name="a"><award><when>{when}</when></award></answer><answer name="k" extend="$a"/><p name="p">$a $a.submittedResponse $k $k.submittedResponse</p>"#
        );
        assert_eq!(after_submit(&doenetml, &[]), "＿ ＿ ＿ ＿", "{made}{when}");
        assert_eq!(
            after_submit(&doenetml, &["a"]),
            [shown; 4].join(" "),
            "{made}{when}"
        );
    }
    let read = r#"<boolean name="b">true</boolean><answer name="a"><award><when>$b</when></award></answer><p name="p"><boolean>$a</boolean> <text>$a</text></p>"#;
    assert_eq!(after_submit(read, &["a"]), "true true");
}

/// An answer whose every recorded value is blank has nothing entered, and
/// earns nothing (ANSWERS-1.9); one with some value earns by its condition.
#[test]
fn a_recorded_value_that_is_blank_earns_nothing() {
    for (made, when, credit) in [
        (r#"<number name="n">0/0</number>"#, "$n != 3", "0"),
        (r#"<number name="n">1/0</number>"#, "$n != 3", "1"),
        (r#"<number name="n">-1/0</number>"#, "$n != 3", "1"),
        (
            r#"<mathInput name="i"/><number name="n">$i</number>"#,
            "$n != 3",
            "0",
        ),
        (
            r#"<mathInput name="i"/><math name="n">$i</math>"#,
            "$n != 3",
            "0",
        ),
        (
            r#"<mathInput name="i"/><math name="n">$i+1</math>"#,
            "$n != 3",
            "1",
        ),
        (r#"<text name="n"></text>"#, "$n != x", "0"),
        (r#"<text name="n">y</text>"#, "$n != x", "1"),
        (r#"<list name="n" type="number"></list>"#, "$n != 3", "0"),
        (r#"<list name="n" type="number">1 2</list>"#, "$n != 3", "1"),
        (r#"<boolean name="n">false</boolean>"#, "not $n", "1"),
        (
            r#"<number name="n">0/0</number><number name="k">3</number>"#,
            "$n != 1 and $k = 3",
            "1",
        ),
        (
            r#"<mathInput name="i"/><number name="n">3</number>"#,
            "$i != 1 and $n = 3",
            "1",
        ),
    ] {
        let doenetml = format!(
            r#"{made}<answer name="a"><award><when>{when}</when></award></answer><p name="p">$a.creditAchieved</p>"#
        );
        assert_eq!(after_submit(&doenetml, &["a"]), credit, "{made}{when}");
    }
    let matched = r#"<number name="n">0/0</number><answer name="a" matchBlanks><award><when>$n != 3</when></award></answer><p name="p">$a.creditAchieved</p>"#;
    assert_eq!(after_submit(matched, &["a"]), "1");
}

/// What a `<considerAsResponses>` holds are responses in the order
/// written, inputs among values, before what the awards after it read, as
/// in the JavaScript core.
#[test]
fn considered_responses_are_in_the_order_written() {
    for (held, when, shown) in [
        ("$n $m2 $mi", "true", "3, 8, 7"),
        ("$mi $n $t $m2", "true", "7, 3, x, 8"),
        ("$n $m2 $mi", "$mi = 7", "3, 8, 7"),
        ("$n $m2 $t", "$t = x", "3, 8, x"),
        (
            "$n <number>4</number> $m2 <text>q</text> $mi",
            "true",
            "3, 4, 8, q, 7",
        ),
        ("$n $m2", "<number isResponse>9</number> = 9", "3, 8, 9"),
    ] {
        let doenetml = format!(
            r#"<number name="n">3</number><mathInput name="mi" prefill="7"/><mathInput name="m2" prefill="8"/><text name="t">x</text><answer name="a"><considerAsResponses>{held}</considerAsResponses><award><when>{when}</when></award></answer><p name="p">$a.submittedResponses $a.creditAchieved</p>"#
        );
        assert_eq!(
            after_submit(&doenetml, &["a"]),
            format!("{shown} 1"),
            "{held} {when}"
        );
    }
}

/// A `<conditionalContent>` an award reads is one response, the value of
/// the case shown, missing while none is: it then earns nothing
/// (ANSWERS-1.9, #3680).
#[test]
fn a_conditional_an_award_reads_is_one_response() {
    for (b, content, when, shown) in [
        ("false", "", "$cc != 4", "1 ＿ 0"),
        ("true", "", "$cc != 4", "1 3 1"),
        (
            "false",
            "<else><number>5</number></else>",
            "$cc != 4",
            "1 5 1",
        ),
        (
            "true",
            "<else><number>5</number></else>",
            "$cc = 3",
            "1 3 1",
        ),
    ] {
        let doenetml = format!(
            r#"<booleanInput name="b" prefill="{b}"/><conditionalContent name="cc"><case condition="$b"><number>3</number></case>{content}</conditionalContent><answer name="a"><award><when>{when}</when></award></answer><p name="p">$a.numSubmittedResponses $a $a.creditAchieved</p>"#
        );
        assert_eq!(
            after_submit(&doenetml, &["a"]),
            shown,
            "{b} {content} {when}"
        );
    }
}

/// Only an entry in its input, or a submission, changes an answer's
/// response (answer.current-response, #3735): what is bound to one, itself,
/// through an extend or in an expression, reads it and takes no entry.
#[test]
fn what_names_a_response_never_writes_it() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"/>x</answer><math name="z" extend="$a.submittedResponse"/><mathInput name="b" bindValueTo="$a.submittedResponse"/><mathInput name="c" bindValueTo="$a.currentResponse"/><mathInput name="d" bindValueTo="$z"/><mathInput name="e" bindValueTo="$a.submittedResponse+1"/><mathInput name="f" bindValueTo="$a"/><p name="p"><math>$a.submittedResponse</math> <math>$a.currentResponse</math> <math>$b</math> <math>$c</math> <math>$e</math></p>"#,
    )
    .unwrap();
    let marked: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code == "cells-request-lands-nowhere")
        .map(|d| d.attribute.as_deref())
        .collect();
    assert_eq!(marked, [Some("bindValueTo"); 4]);
    let shown = |doc: &Document| {
        let p = doc.resolve_path("p").unwrap();
        doc.rendered_text(p)
    };
    let enter = |doc: &mut Document, name: &str, math: &str| {
        type_into(doc, name, math);
        assert_eq!(reference::check(doc), None);
    };
    enter(&mut doc, "mi", "x");
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(shown(&doc), "x x x x x + 1");
    for name in ["b", "c", "d", "e", "f"] {
        enter(&mut doc, name, "y");
        assert_eq!(shown(&doc), "x x x x x + 1", "{name}");
    }
    enter(&mut doc, "mi", "y");
    assert_eq!(shown(&doc), "x y x y x + 1");
}

/// Nor does an action, an error at load as any whose target takes no
/// change is (ACTIONS-1.2).
#[test]
fn an_update_of_a_response_is_an_error() {
    let doc = load(
        r#"<answer name="a"><mathInput name="mi"/>x</answer><updateValue target="$a.submittedResponse" newValue="y" type="math"/>"#,
    )
    .unwrap();
    assert!((doc.diagnostics().iter()).any(|d| d.code == "cells-action-never-acts"));
}

/// A tag in a when made from a value or an input reads it as a reference
/// does: it is a response, and a blank one earns nothing (ANSWERS-2.1,
/// ANSWERS-1.9).
#[test]
fn what_a_tag_in_a_when_extends_is_a_response() {
    for (made, when, shown) in [
        (
            r#"<math name="n">x</math>"#,
            r#"<math extend="$n"/> = x"#,
            "1 x 1",
        ),
        (
            r#"<number name="n">3</number>"#,
            r#"<number copy="$n"/> = 3"#,
            "1 3 1",
        ),
        (
            r#"<text name="n">q</text>"#,
            r#"<text extend="$n"/> = q"#,
            "1 q 1",
        ),
        (
            r#"<number name="n">3</number>"#,
            r#"<sum><number extend="$n"/> 1</sum> = 4"#,
            "1 3 1",
        ),
        (
            r#"<number name="n">3</number>"#,
            r#"<number extend="$n"/> = $n"#,
            "1 3 1",
        ),
        (
            r#"<mathInput name="n" prefill="x"/>"#,
            r#"<math extend="$n"/> = x"#,
            "1 x 1",
        ),
        (
            r#"<mathInput name="n"/>"#,
            r#"<math extend="$n"/> != 1"#,
            "1 ＿ 0",
        ),
        (
            r#"<textInput name="n" prefill="q"/>"#,
            r#"<text extend="$n"/> = q"#,
            "1 q 1",
        ),
        (
            r#"<booleanInput name="n" prefill="true"/>"#,
            r#"<boolean extend="$n"/>"#,
            "1 true 1",
        ),
    ] {
        let doenetml = format!(
            r#"{made}<answer name="a"><award><when>{when}</when></award></answer><p name="p">$a.numSubmittedResponses $a $a.creditAchieved</p>"#
        );
        assert_eq!(after_submit(&doenetml, &["a"]), shown, "{made}{when}");
    }
}

/// A value made from an answer is its one response, as `$a` in text is, a
/// blank before a submission and a boolean false (ANSWERS-1.2, #4016).
#[test]
fn a_value_made_from_an_answer_is_its_response() {
    let mut doc = load(
        r#"<section name="s"><answer name="x"><mathInput name="mi"/>x</answer></section><answer name="t" type="text">hi</answer><answer name="b" type="boolean">true</answer><p name="p"><math extend="$x"/>;<math extend="$s.x"/>;<text extend="$t"/>;<boolean extend="$b"/></p><answer name="two"><mathInput/><mathInput/><award><when>true</when></award></answer><math extend="$two"/>"#,
    )
    .unwrap();
    assert!((doc.diagnostics().iter()).any(|d| d.code == "doenet-e0102"));
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "＿;＿;＿;false");
    type_into(&mut doc, "mi", "x");
    submit(&mut doc, "x");
    assert_eq!(doc.rendered_text(p), "x;x;＿;false");
}

/// Content written in an answer beside its awards is the shortcut for an
/// award of its own, one run of it; what follows the run is compared with
/// nothing, a warning (answer.content-award, #3666).
#[test]
fn content_beside_awards_is_an_award() {
    let warned = |doc: &Document| {
        (doc.diagnostics().iter())
            .filter(|d| d.code == "doenet-w0107")
            .count()
    };
    let earns = |source: &str, typed: &[(&str, &str)], warnings: usize| {
        let source =
            format!(r#"<answer name="a">{source}</answer><p name="p">$a.creditAchieved</p>"#);
        let mut doc = load(&source).unwrap();
        assert_eq!(warned(&doc), warnings, "{source}");
        let p = doc.resolve_path("p").unwrap();
        for (value, credit) in typed {
            type_into(&mut doc, "m", value);
            submit(&mut doc, "a");
            assert_eq!(doc.rendered_text(p), *credit, "{source}: {value}");
        }
    };
    let both = &[("x", "1"), ("y", "0.5"), ("z", "0")];
    let award = r#"<award credit="0.5">y</award>"#;
    let input = r#"<mathInput name="m"/>"#;
    earns(&format!("{input}x{award}"), both, 0);
    earns(&format!("{input}{award}x"), both, 0);
    earns(&format!("{input}<label>L</label> x {award} "), both, 0);
    earns(&format!("{input}<when>$m=x</when>{award}"), both, 0);
    earns(&format!("{input}x<group>{award}</group>"), both, 0);
    earns(&format!("{award}x{input}z"), both, 1);
    earns(
        &format!("{input}<math>x</math>{award}<math>z</math>"),
        both,
        1,
    );
    earns(&format!("x{input}z"), &[("x", "1"), ("z", "0")], 1);
}

/// Each value read is recorded, one that is no number too: a `NaN` beside
/// others isn't taken for the answer's own response, which it has none of.
#[test]
fn a_value_that_is_no_number_is_recorded_beside_others() {
    for n in ["0/0", "sqrt(-1)", "x", "NaN"] {
        let mut doc = load(&format!(
            r#"<number name="n">{n}</number><number name="k">1/0</number><answer name="a"><award><when>$n=1 and $k=2</when></award></answer>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        let sent: Vec<(String, Option<String>)> = (doc.submission(a).into_iter())
            .map(|r| (r.text, r.source))
            .collect();
        assert_eq!(
            sent,
            [
                ("NaN".to_string(), Some("n".to_string())),
                ("Infinity".to_string(), Some("k".to_string()))
            ],
            "{n}"
        );
    }
}
