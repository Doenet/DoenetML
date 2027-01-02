//! A typed input's edit (#3277): what a student types into a `<textInput>`
//! or a `<mathInput>` is its `immediateValue`, and `value` moves only when
//! the edit is entered (`updateValue`, a blur or Enter). An edit typed
//! against a value that has since moved is not entered over it, and an edit
//! saved typed and not entered is entered on a reload (SAVING-2.4).
//!
//! Each document loads pruned, as a session does: a cell nothing reads is
//! not computed there, so entering must read the edit's own state, not a
//! derived `immediateValue` a pruned load leaves undefined.
//!
//! Why it earns CI time: an input that entered each keystroke, or entered a
//! stale edit over a newer value, changes what a student submits; no other
//! test types without entering.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::v;

fn text(doc: &Document, name: &str, prop: &str) -> String {
    doc.text_value(doc.cell(name, prop).unwrap())
}

/// What `name` renders: a paragraph showing a math input's value.
fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn type_text(doc: &mut Document, name: &str, s: &str) {
    let id = doc.typed_text(s);
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateImmediateValue", &[id]);
}

fn type_math(doc: &mut Document, name: &str, s: &str) {
    let h = doc.parse_math(s).unwrap();
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
}

fn enter(doc: &mut Document, name: &str) {
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateValue", &[]);
}

#[test]
fn a_text_edit_moves_value_only_when_entered() {
    let mut doc = load(
        r#"<textInput name="ti" prefill="a"/>
           <p name="now">$ti.immediateValue</p><p name="was">$ti</p>"#,
    )
    .unwrap();
    type_text(&mut doc, "ti", "ab");
    assert_eq!(text(&doc, "ti", "immediateValue"), "ab");
    assert_eq!(text(&doc, "ti", "value"), "a");
    assert_eq!(v(&doc, "ti", "immediateValueChanged"), 1.0);
    assert_eq!(v(&doc, "ti", "valueChanged"), 0.0);
    enter(&mut doc, "ti");
    assert_eq!(text(&doc, "ti", "value"), "ab");
    assert_eq!(text(&doc, "ti", "immediateValue"), "ab");
    assert_eq!(v(&doc, "ti", "valueChanged"), 1.0);
}

#[test]
fn a_math_edit_moves_value_only_when_entered() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="x"/>
           <p name="now">$mi.immediateValue</p><p name="was">$mi</p>"#,
    )
    .unwrap();
    type_math(&mut doc, "mi", "x+1");
    assert_eq!(shown(&doc, "now"), "x + 1");
    assert_eq!(shown(&doc, "was"), "x");
    enter(&mut doc, "mi");
    assert_eq!(shown(&doc, "was"), "x + 1");
    assert_eq!(shown(&doc, "now"), "x + 1");
    assert_eq!(v(&doc, "mi", "valueChanged"), 1.0);
}

/// An edit typed against `a`, then `value` set to `z` by another input
/// bound to it: entering does not write the stale edit over `z`, and the
/// input shows `z`.
#[test]
fn a_stale_edit_is_not_entered_over_a_newer_value() {
    let mut doc = load(
        r#"<textInput name="ti" prefill="a"/>
           <textInput name="other" bindValueTo="$ti"/>"#,
    )
    .unwrap();
    type_text(&mut doc, "ti", "ab");
    type_text(&mut doc, "other", "z");
    enter(&mut doc, "other");
    assert_eq!(text(&doc, "ti", "value"), "z");
    enter(&mut doc, "ti");
    assert_eq!(text(&doc, "ti", "value"), "z");
    assert_eq!(text(&doc, "ti", "immediateValue"), "z");
}

/// Saved with an edit typed and not entered, a session reloads with the
/// edit entered (SAVING-2.4): nothing is being edited after a reload.
#[test]
fn an_edit_saved_unentered_is_entered_on_reload() {
    let src = r#"<textInput name="ti" prefill="a"/><mathInput name="mi" prefill="x"/>
                 <p name="t">$ti</p><p name="m">$mi</p>"#;
    let mut doc = load(src).unwrap();
    type_text(&mut doc, "ti", "typed");
    type_math(&mut doc, "mi", "2y");
    assert_eq!(text(&doc, "ti", "value"), "a");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(text(&fresh, "ti", "value"), "typed");
    assert_eq!(shown(&fresh, "m"), "2 y");
}

/// An edit typed over an entered value, saved and not entered, is entered
/// on a reload too (SAVING-2.4, CORE-REQUESTS row 43): the edit's base is
/// saved by what it is, the value entered, not by a handle a reload makes
/// anew.
#[test]
fn an_edit_typed_over_an_entered_value_is_entered_on_reload() {
    let src = r#"<textInput name="ti"/><answer name="a"><mathInput name="mi"/><award><when>$mi=1</when></award></answer>
                 <p name="t">$ti</p><p name="m">$mi</p>"#;
    let mut doc = load(src).unwrap();
    type_math(&mut doc, "mi", "2x^2/3");
    enter(&mut doc, "mi");
    type_math(&mut doc, "mi", "2x^2/3*5");
    type_text(&mut doc, "ti", "a");
    enter(&mut doc, "ti");
    type_text(&mut doc, "ti", "b");
    let before = shown(&doc, "m");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    // Another session interns expressions in another order: the handles
    // the saved base held name others here.
    for k in 0..5 {
        fresh.parse_math(&format!("q{k}+r")).unwrap();
    }
    fresh.restore_state(&saved).unwrap();
    assert_ne!(shown(&fresh, "m"), before);
    assert_eq!(text(&fresh, "ti", "value"), "b");
}

/// An input whose value does not run backward (a text of several pieces,
/// INTERACTION-2.2): entering is refused, and the input shows its value
/// again, not the edit.
#[test]
fn a_refused_edit_snaps_back_to_the_value() {
    let mut doc = load(
        r#"<text name="t">world</text><text name="h">Hello $t</text>
           <textInput name="ti">$h</textInput>"#,
    )
    .unwrap();
    type_text(&mut doc, "ti", "Hi");
    assert_eq!(text(&doc, "ti", "immediateValue"), "Hi");
    enter(&mut doc, "ti");
    assert_eq!(text(&doc, "h", "value"), "Hello world");
    assert_eq!(text(&doc, "ti", "value"), "Hello world");
    assert_eq!(text(&doc, "ti", "immediateValue"), "Hello world");
}

/// An input hidden by its own `hide` enters the edit typed into it, as one
/// a case turns off does (SAVING-2.4): nothing is being edited out of
/// sight.
#[test]
fn an_edit_in_an_input_hidden_is_entered() {
    let mut doc =
        load(r#"<booleanInput name="b"/><textInput name="ti" hide="$b"/><p name="t">$ti</p>"#)
            .unwrap();
    type_text(&mut doc, "ti", "hello");
    assert_eq!(text(&doc, "ti", "value"), "");
    doc.request(&[common::req(&doc, "b", "value", 1.0)]);
    assert_eq!(text(&doc, "ti", "value"), "hello");
}

/// An input disabled enters the edit typed into it (SAVING-2.4, ADR
/// 0122): it can't be left, so nothing else would. The document enters
/// it, which a disabled input takes though a reader's entry it refuses.
#[test]
fn an_edit_in_an_input_disabled_is_entered() {
    let mut doc =
        load(r#"<booleanInput name="b"/><textInput name="ti" disabled="$b"/><p name="t">$ti</p>"#)
            .unwrap();
    type_text(&mut doc, "ti", "hello");
    assert_eq!(text(&doc, "ti", "value"), "");
    doc.request(&[common::req(&doc, "b", "value", 1.0)]);
    assert_eq!(text(&doc, "ti", "value"), "hello");
}

/// An input's edit bookkeeping is the core's own (#3277): `immediateEdit`
/// and `immediateBase` name nothing, as on the current core, while what an
/// author reads of a typed input resolves.
#[test]
fn an_inputs_edit_bookkeeping_is_no_prop() {
    for tag in ["textInput", "mathInput", "codeEditor"] {
        for prop in ["immediateEdit", "immediateBase"] {
            let src = format!(r#"<{tag} name="i"/><p>$i.{prop}</p>"#);
            let doc = load(&src).unwrap();
            let unknown = doc.diagnostics().iter().any(|d| d.code == "doenet-e0106");
            assert!(unknown, "{src}: {:?}", doc.diagnostics());
        }
        let src = format!(
            r#"<{tag} name="i"/><p>$i.immediateValue $i.immediateValueChanged $i.value $i.valueChanged</p>"#
        );
        let doc = load(&src).unwrap();
        let unknown = doc.diagnostics().iter().any(|d| d.code == "doenet-e0106");
        assert!(!unknown, "{src}: {:?}", doc.diagnostics());
    }
}

/// After a submit, the first keystroke in the answer's input makes it not
/// just submitted, before the edit is entered (ANSWERS-1.1), as the JS
/// core's comparison of `immediateValue` with what was submitted does.
/// Entering with nothing typed changes nothing.
#[test]
fn a_keystroke_after_a_submit_makes_an_answer_not_just_submitted() {
    let mut doc = load(
        r#"<answer name="a" type="text"><textInput name="ti"/><award><text>hi</text></award></answer>
           <answer name="b"><mathInput name="mi"/><award>x</award></answer>"#,
    )
    .unwrap();
    type_text(&mut doc, "ti", "hi");
    enter(&mut doc, "ti");
    type_math(&mut doc, "mi", "x");
    enter(&mut doc, "mi");
    for name in ["a", "b"] {
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "submitAnswer", &[]);
        assert_eq!(v(&doc, name, "justSubmitted"), 1.0, "{name}");
    }
    enter(&mut doc, "ti");
    enter(&mut doc, "mi");
    assert_eq!(v(&doc, "a", "justSubmitted"), 1.0);
    assert_eq!(v(&doc, "b", "justSubmitted"), 1.0);
    type_text(&mut doc, "ti", "hiz");
    assert_eq!(v(&doc, "a", "justSubmitted"), 0.0);
    assert_eq!(v(&doc, "b", "justSubmitted"), 1.0);
    type_math(&mut doc, "mi", "x+1");
    assert_eq!(v(&doc, "b", "justSubmitted"), 0.0);
    assert_eq!(v(&doc, "a", "credit"), 1.0);
    assert_eq!(v(&doc, "b", "credit"), 1.0);
}

/// A keystroke in an input outside the answer that its awards read, by
/// `<math isResponse extend>` or by reference, makes it not just submitted
/// too, and it stays so when the edit is typed back to what was submitted,
/// as the current core does (CORE-REQUESTS row 41).
#[test]
fn a_keystroke_in_an_input_outside_the_answer_makes_it_not_just_submitted() {
    let mut doc = load(
        r#"<p><mathInput name="mi1"/> <mathInput name="mi2"/><answer name="a"><award><when><math><math isResponse extend="$mi1"/>+<math isResponse extend="$mi2"/></math> = <math>3x</math></when></award><award credit="0.5"><when><math>$mi1+$mi2</math> = <math>3</math></when></award></answer></p>"#,
    )
    .unwrap();
    type_math(&mut doc, "mi1", "x+y");
    enter(&mut doc, "mi1");
    type_math(&mut doc, "mi2", "2x-y");
    enter(&mut doc, "mi2");
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(v(&doc, "a", "justSubmitted"), 1.0);
    assert_eq!(v(&doc, "a", "credit"), 1.0);
    type_math(&mut doc, "mi1", "z");
    assert_eq!(v(&doc, "a", "justSubmitted"), 0.0);
    type_math(&mut doc, "mi1", "x+y");
    assert_eq!(v(&doc, "a", "justSubmitted"), 0.0);
    assert_eq!(v(&doc, "a", "credit"), 1.0);
}

/// An edit typed into a blank input, whose expression is NaN, is its
/// `immediateValue` too: a copy of it follows the keystroke before Enter
/// (CORE-REQUESTS row 39).
#[test]
fn an_edit_typed_into_a_blank_input_is_copied_as_typed() {
    let mut doc = load(
        r#"<p><mathInput name="n"/></p>
           <p name="iv"><math extend="$n.immediateValue"/></p>
           <p name="iv2">$n.immediateValue</p><p name="was">$n</p>"#,
    )
    .unwrap();
    type_math(&mut doc, "n", "1");
    assert_eq!(shown(&doc, "iv"), "1");
    assert_eq!(shown(&doc, "iv2"), "1");
    assert_eq!(shown(&doc, "was"), "＿");
    enter(&mut doc, "n");
    assert_eq!(shown(&doc, "was"), "1");
    assert_eq!(shown(&doc, "iv"), "1");
}

/// Type `latex` in the math input `name` and don't enter it.
fn edit(doc: &mut cells_core::Document, name: &str, typed: &str) {
    let c = doc.resolve_path(name).unwrap();
    let h = doc.parse_math_for(c, typed).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
}

/// An edit goes on while the input typed in is in sight: also where an
/// extend of it sits in a case not shown, or comes and goes (#4445), and
/// where what is typed makes content (#4436). It is entered once that input
/// is not (SAVING-2.4).
#[test]
fn an_edit_goes_on_while_its_input_is_in_sight() {
    let mut doc = load(
        r#"<mathInput name="a" prefill="1"/><mathInput name="e" extend="$a"/><booleanInput name="b"/><booleanInput name="h"/>
           <conditionalContent><case condition="$b"><mathInput name="f" extend="$a"/></case></conditionalContent>
           <conditionalContent name="cc"><case condition="not $h"><mathInput name="g" extend="$a"/></case></conditionalContent>
           <p name="p">$a</p>"#,
    )
    .unwrap();
    edit(&mut doc, "e", "4");
    assert_eq!(common::text(&doc, "p"), "1");
    for shown in [1.0, 0.0, 1.0, 0.0] {
        common::set(&mut doc, "b", "value", shown);
        assert_eq!(common::text(&doc, "p"), "1");
    }
    // The one typed in goes, `a` still shown.
    edit(&mut doc, "cc.g", "5");
    assert_eq!(common::text(&doc, "p"), "1");
    common::set(&mut doc, "h", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "5");

    let mut doc = load(
        r#"<mathInput name="mi" prefill="1"/>
           <conditionalContent><case condition="$mi.immediateValue > 3"><mathInput name="other" prefill="2"/></case></conditionalContent>
           <repeatForSequence name="r" length="$mi.immediateValue"><mathInput/></repeatForSequence><p name="p">$mi</p><p name="n"><count>$r</count></p>"#,
    )
    .unwrap();
    edit(&mut doc, "mi", "4");
    assert_eq!(common::text(&doc, "p"), "1");
    assert_eq!(common::text(&doc, "n"), "4");
}

/// So is one typed over the value a bound input shows, which is not the
/// input's own: what it is bound to takes the entry.
#[test]
fn an_edit_typed_over_a_bound_value_is_entered_on_reload() {
    let src = r#"<number name="n">1</number><math name="e">x</math><text name="s">a</text>
                 <mathInput name="i">$n</mathInput><mathInput name="j">$e</mathInput><textInput name="ti">$s</textInput>
                 <p name="p">$n $e $s</p>"#;
    let mut doc = load(src).unwrap();
    type_math(&mut doc, "i", "4");
    type_math(&mut doc, "j", "y+z");
    type_text(&mut doc, "ti", "b");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    for k in 0..5 {
        fresh.parse_math(&format!("q{k}+r")).unwrap();
    }
    fresh.restore_state(&saved).unwrap();
    assert_eq!(shown(&fresh, "p"), "4 y + z b", "{saved}");
}

/// Hidden or disabled, an input bound to a number enters its edit too; one
/// that is no number is refused, and a number of -1 is no sign of an edit.
#[test]
fn an_edit_over_a_bound_number_is_entered_out_of_sight() {
    for out in ["hide", "disabled"] {
        let src = format!(
            r#"<number name="n">-1</number><booleanInput name="b"/><mathInput name="i" {out}="$b">$n</mathInput><p name="p">$n</p><text name="t">$i.immediateValue</text>"#
        );
        let mut doc = load(&src).unwrap();
        assert_eq!(text(&doc, "t", "value"), "-1");
        doc.request(&[common::req(&doc, "b", "value", 1.0)]);
        doc.request(&[common::req(&doc, "b", "value", 0.0)]);
        assert_eq!(shown(&doc, "p"), "-1");
        type_math(&mut doc, "i", "7/2");
        assert_eq!(shown(&doc, "p"), "-1");
        doc.request(&[common::req(&doc, "b", "value", 1.0)]);
        assert_eq!(shown(&doc, "p"), "3.5");
        doc.request(&[common::req(&doc, "b", "value", 0.0)]);
        type_math(&mut doc, "i", "x");
        enter(&mut doc, "i");
        assert_eq!(shown(&doc, "p"), "3.5");
        assert_eq!(text(&doc, "t", "value"), "3.5");
    }
}

/// An edit a change from elsewhere replaced is not entered over the new
/// number (INTERACTION-1.8).
#[test]
fn a_replaced_edit_over_a_bound_number_is_dropped() {
    let src = r#"<number name="n">1</number><mathInput name="i">$n</mathInput><p name="p">$n</p>"#;
    let mut doc = load(src).unwrap();
    type_math(&mut doc, "i", "4");
    doc.request(&[common::req(&doc, "n", "value", 2.0)]);
    let saved = doc.save_state();
    enter(&mut doc, "i");
    assert_eq!(shown(&doc, "p"), "2");
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(shown(&fresh, "p"), "2");
}

/// An entry equal to the prefill an input follows is an entry at a reload
/// too: the input follows it no more (INTERACTION-1.8). A blank entry over
/// a number is the blank.
#[test]
fn an_edit_equal_to_the_prefill_or_blank_is_entered_on_reload() {
    let src = r#"<mathInput name="a" prefill="1"/><mathInput name="b" prefill="$a"/><textInput name="s" prefill="x"/><textInput name="t" prefill="$s"/>
        <number name="n">3</number><mathInput name="i">$n</mathInput><p name="p">$b $t</p><p name="q">$n</p>"#;
    let mut doc = load(src).unwrap();
    type_math(&mut doc, "b", "1");
    type_text(&mut doc, "t", "x");
    type_math(&mut doc, "i", "");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    type_math(&mut fresh, "a", "5");
    enter(&mut fresh, "a");
    type_text(&mut fresh, "s", "y");
    enter(&mut fresh, "s");
    assert_eq!(shown(&fresh, "p"), "1 x");
    enter(&mut doc, "i");
    assert_eq!(
        (shown(&fresh, "q"), shown(&doc, "q")),
        ("3".into(), "3".into())
    );
}

/// So is one in an iteration the reader's own count makes, and one in a
/// later iteration of a fixed repeat.
#[test]
fn an_edit_in_a_later_iteration_is_entered_on_reload() {
    for (n, k) in [("2", "2"), ("$n", "2")] {
        let src = format!(
            r#"<mathInput name="n" prefill="1"/><repeatForSequence name="r" length="{n}"><mathInput name="i"/><textInput name="ti"/><p name="p">$i $ti</p></repeatForSequence>"#
        );
        let mut doc = load(&src).unwrap();
        type_math(&mut doc, "n", "2");
        enter(&mut doc, "n");
        for k in 1..=2 {
            type_math(&mut doc, &format!("r[{k}].i"), &format!("x+{k}"));
            type_text(&mut doc, &format!("r[{k}].ti"), &format!("t{k}"));
        }
        let saved = doc.save_state();
        let mut fresh = load(&src).unwrap();
        fresh.restore_state(&saved).unwrap();
        assert_eq!(shown(&fresh, &format!("r[{k}].p")), "x + 2 t2", "{saved}");
        assert_eq!(shown(&fresh, "r[1].p"), "x + 1 t1", "{saved}");
    }
}

/// One in an iteration that isn't there after the reload waits, shown
/// nowhere, and is saved again as it was; the iteration, once back, has it.
#[test]
fn an_edit_in_an_iteration_that_is_gone_waits_through_a_reload() {
    let src = r#"<mathInput name="n" prefill="2"/><repeatForSequence name="r" length="$n"><mathInput name="i"/><p name="p">$i</p></repeatForSequence><p name="q">$r[2].i $r[2].i.immediateValue</p>"#;
    let mut doc = load(src).unwrap();
    type_math(&mut doc, "r[2].i", "x+2");
    type_math(&mut doc, "n", "1");
    enter(&mut doc, "n");
    let saved = doc.save_state();
    assert!(saved.contains("immediateEdit"), "{saved}");
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(shown(&fresh, "q"), shown(&doc, "q"));
    assert!(!shown(&fresh, "q").contains('x'));
    let entries = |s: &str| {
        let v: serde_json::Value = serde_json::from_str(s).unwrap();
        let mut e: Vec<String> = (v["state"].as_array().unwrap().iter())
            .map(|e| e.to_string())
            .filter(|e| e.contains("immediateEdit") || e.contains("immediateBase"))
            .filter(|e| !e.starts_with("[[],"))
            .collect();
        e.sort();
        e
    };
    assert_eq!(entries(&fresh.save_state()), entries(&saved));
    type_math(&mut fresh, "n", "2");
    enter(&mut fresh, "n");
    assert_eq!(shown(&fresh, "r[2].p"), "x + 2");
}

/// Entering what an input shows ends its edit, so a reload saves the same.
#[test]
fn an_entry_equal_to_the_value_saves_the_same_after_a_reload() {
    let src = r#"<math name="a">1</math><graph><point name="P" x="2$a" y="1"/></graph><mathInput name="i" bindValueTo="$P.x"/><text name="u">b</text><textInput name="t" bindValueTo="$u"/><codeEditor name="c" bindValueTo="$u"/>"#;
    let mut doc = load(src).unwrap();
    for _ in 0..2 {
        type_math(&mut doc, "i", "5");
        enter(&mut doc, "i");
        for (name, typed) in [("t", "a"), ("c", "a")] {
            type_text(&mut doc, name, typed);
            enter(&mut doc, name);
        }
    }
    for name in ["i", "t", "c"] {
        let base = doc.value(name, "immediateBase");
        assert_eq!(base, Some(-9007199254740991.0), "{name}");
    }
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(fresh.save_state(), saved);
}

/// LaTeX typed after a submit that parses to what was submitted (a space
/// after `x+y`) makes the answer not just submitted too, as the current
/// core's comparison of the raw value does (CORE-REQUESTS row 41, #5165).
#[test]
fn latex_typed_that_parses_the_same_makes_an_answer_not_just_submitted() {
    let mut doc = load(
        r#"<p><answer name="a"><award><math>x+y</math></award><award credit="0.3215"><math>x+z</math></award></answer></p>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    let mi = doc
        .children(a)
        .find_map(|c| match c {
            cells_core::Child::Component(k) if doc.component_type(k).tag() == "mathInput" => {
                Some(k)
            }
            _ => None,
        })
        .unwrap();
    let typed = |doc: &mut Document, latex: &str| {
        let h = doc.parse_math("x+y").unwrap();
        let id = doc.typed_text(latex);
        doc.act(mi, "updateImmediateValue", &[h, id]);
    };
    typed(&mut doc, "x+y");
    doc.act(mi, "updateValue", &[]);
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(v(&doc, "a", "justSubmitted"), 1.0);
    assert_eq!(v(&doc, "a", "credit"), 1.0);
    typed(&mut doc, "x+y\\ ");
    assert_eq!(v(&doc, "a", "justSubmitted"), 0.0);
    assert_eq!(v(&doc, "a", "credit"), 1.0);
}

/// The box `path` leads to, of a matrix input, or the `k`th of a fraction
/// input.
fn part(doc: &Document, name: &str, k: usize) -> cells_core::CompIdx {
    let c = doc.resolve_path(name).unwrap();
    doc.children(c)
        .filter_map(|c| match c {
            cells_core::Child::Component(k) => Some(k),
            _ => None,
        })
        .filter(|&c| doc.component_type(c).tag() == "_fractionInputComponent")
        .nth(k)
        .unwrap()
}

/// What is typed in a box of a matrix input or a fraction input is the
/// input's `immediateValue` and not its value until it is entered, by the
/// reader or a reload (INTERACTION-1.8, SAVING-2.4, #5820); an answer
/// submitted meanwhile takes what was entered.
#[test]
fn an_edit_in_a_box_is_no_value_until_it_is_entered() {
    let src = r#"<answer name="a"><matrixInput name="m" numRows="2"/><award><math>(1,2)</math></award></answer>
<answer name="b"><fractionInput name="f"/><award><math>1/2</math></award></answer>
<p name="p">$m.text|$m.immediateValue|$m.valueChanged $m.immediateValueChanged</p>
<p name="q">$f.text|$f.immediateValue|$f.valueChanged $f.immediateValueChanged</p>
<p name="s">$a.submittedResponse|$b.submittedResponse</p>"#;
    let mut doc = load(src).unwrap();
    let edit = |doc: &mut Document, c, s: &str| {
        let h = doc.parse_math_for(c, s).unwrap();
        doc.act(c, "updateImmediateValue", &[h]);
    };
    let (m1, m2) = (
        doc.resolve_path("m[1][1][1]").unwrap(),
        doc.resolve_path("m[2][1][1]").unwrap(),
    );
    let (num, den) = (part(&doc, "f", 0), part(&doc, "f", 1));
    edit(&mut doc, m1, "1");
    edit(&mut doc, num, "1");
    let blank = "\u{ff3f}";
    assert_eq!(
        shown(&doc, "p"),
        format!("[[{blank}], [{blank}]]|[[1], [{blank}]]|false true")
    );
    assert_eq!(shown(&doc, "q"), format!("{blank}|1/{blank}|false true"));
    for (c, s) in [(m1, "1"), (m2, "2"), (num, "1"), (den, "2")] {
        edit(&mut doc, c, s);
        doc.act(c, "updateValue", &[]);
    }
    edit(&mut doc, m2, "9");
    edit(&mut doc, den, "9");
    for name in ["a", "b"] {
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "submitAnswer", &[]);
    }
    assert_eq!(v(&doc, "b", "credit"), 1.0);
    assert_eq!(shown(&doc, "s"), "[[1], [2]]|1/2");
    assert_eq!(shown(&doc, "p"), "[[1], [2]]|[[1], [9]]|true true");
    assert_eq!(shown(&doc, "q"), "1/2|1/9|true true");
    // A reload enters it; what was submitted stays.
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(shown(&fresh, "p"), "[[1], [9]]|[[1], [9]]|true true");
    assert_eq!(shown(&fresh, "q"), "1/9|1/9|true true");
    assert_eq!(shown(&fresh, "s"), "[[1], [2]]|1/2");
}

/// An extend's box shares its source's edit, and a value changed from
/// elsewhere drops the edit typed over it (#5820).
#[test]
fn an_edit_in_a_box_is_shared_by_an_extend_and_dropped_by_a_change() {
    let mut doc = load(
        r#"<math name="x">(1,2)</math><matrixInput name="m" bindValueTo="$x"/><matrixInput name="n"/><matrixInput name="e" extend="$n"/><mathInput name="i" bindValueTo="$x"/><p name="p">$m.immediateValue|$n.immediateValue|$e.immediateValue</p>"#,
    )
    .unwrap();
    let edit = |doc: &mut Document, c, s: &str| {
        let h = doc.parse_math_for(c, s).unwrap();
        doc.act(c, "updateImmediateValue", &[h]);
    };
    let e = doc.resolve_path("e[1][1][1]").unwrap();
    edit(&mut doc, e, "z");
    assert_eq!(shown(&doc, "p"), "[[1], [2]]|[[z]]|[[z]]");
    let m = (0..doc.n_components())
        .map(|i| cells_core::CompIdx::new(i as u32))
        .find(|&c| doc.component_type(c).tag() == "_matrixComponentInput")
        .unwrap();
    edit(&mut doc, m, "7");
    assert_eq!(shown(&doc, "p"), "[[7], [2]]|[[z]]|[[z]]");
    common::type_into(&mut doc, "i", "(3,4)");
    assert_eq!(shown(&doc, "p"), "[[3], [4]]|[[z]]|[[z]]");
    // An entry over a value that has moved is none.
    doc.act(m, "updateValue", &[]);
    assert_eq!(shown(&doc, "i"), "(3, 4)");
}
