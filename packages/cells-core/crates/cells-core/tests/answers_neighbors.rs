//! Awards copied from a repeat, and the settings, selections, actions and
//! choices beside answers that were refused or misread.

use cells_core::BoxPlace;
use cells_core::DiagnosticKind::{self, Error, Info, Warning};
use cells_core::testing::test_utils::{load, load_with_seed};

/// The text of `z` in `src`, and its errors, warnings and infos, by code.
fn shown(src: &str) -> (String, Vec<(DiagnosticKind, String)>) {
    let doc = load(src).unwrap();
    let said = (doc.diagnostics().iter())
        .filter(|d| matches!(d.kind, Error | Warning | Info))
        .map(|d| (d.kind, d.code.to_string()))
        .collect();
    (doc.rendered_text(doc.resolve_path("z").unwrap()), said)
}

/// That `z` in `src` shows `text`, with `said` alone.
fn shows(src: &str, text: &str, said: &[(DiagnosticKind, &str)]) {
    let said: Vec<_> = said.iter().map(|&(k, c)| (k, c.to_string())).collect();
    assert_eq!(shown(src), (text.to_string(), said), "{src}");
}

/// A copy of an award in an iteration takes a condition of its own
/// (ANSWERS-2.2, #5078).
#[test]
fn a_copied_award_of_an_iteration_with_a_condition_of_its_own_is_made() {
    shows(
        r#"<answer name="a"><award copy="$r[1].aw"><when>$m = y</when></award></answer>
           <repeat name="r" for="1" valueName="v"><award name="aw" credit="0.5"/></repeat>
           <math name="m">y</math><p name="z">$a.creditAchieved</p>"#,
        "0",
        &[],
    );
}

/// `length` beside `from`, `to` and `step` is ignored, with a warning
/// (#3802).
#[test]
fn a_selection_with_all_four_ignores_its_length() {
    for (ty, text) in [("", "1, 3, 5"), (r#"type="letters""#, "a, c, e")] {
        let (from, to) = match ty {
            "" => ("1", "5"),
            _ => ("a", "e"),
        };
        shows(
            &format!(
                r#"<p name="z"><selectFromSequence {ty} from="{from}" to="{to}" step="2" length="2" numToSelect="3" sort/></p>"#
            ),
            text,
            &[(Warning, "cells-attribute-ignored")],
        );
    }
}

/// `numOutputs` read from an input is an info, and the formula's count
/// (#5422).
#[test]
fn outputs_counted_by_an_input_are_the_formulas() {
    shows(
        r#"<setup><mathInput name="n" prefill="2"/><function name="f" numOutputs="$n">(x, x+1)</function></setup>
           <p name="z">$f.numOutputs|$$f(3)</p>"#,
        "2|(3, 4)",
        &[(Info, "cells-setting-default")],
    );
}

/// An extend or a copy of a text read as LaTeX is read so in math, unless
/// it says otherwise (#4336).
#[test]
fn an_extend_of_a_latex_text_is_read_as_latex() {
    shows(
        r#"<setup><text name="t" isLatex>\frac{1}{2}</text><text name="u" extend="$t"/><text name="v" extend="$u" isLatex="false"/></setup>
           <p name="z"><math><text extend="$t"/></math>|<math><text copy="$t"/></math>|<math>$u</math>|<math>$v</math></p>"#,
        "1/2|1/2|1/2|＿",
        &[],
    );
}

/// A select made from what names nothing has the reference's error alone,
/// and is one combination (#5060).
#[test]
fn a_select_made_from_nothing_adds_no_variants() {
    let doc = load(r#"<select extend="$nothing"/><p><select>u v w</select></p>"#).unwrap();
    assert_eq!(doc.all_possible_variants().0.len(), 3);
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0104"]);
}

/// A new value that is no math can never be written: an error at the
/// action (#3190).
#[test]
fn a_new_value_that_does_not_parse_is_an_error() {
    shows(
        r#"<math name="m">y</math><updateValue target="$m" newValue="x+)"/><p name="z">$m</p>"#,
        "y",
        &[(Error, "cells-bad-math")],
    );
}

/// A `type` on an answer that holds only a `<parsons>` is ignored, with a
/// warning (#5244); one beside an input is the input's.
#[test]
fn a_type_on_an_answer_of_a_parsons_alone_is_ignored() {
    let answer = |more: &str| {
        format!(
            r#"<answer name="a" type="text"><parsons><label>L</label><block>o</block><block>q</block></parsons>{more}</answer><p name="z">$a.creditAchieved</p>"#
        )
    };
    shows(&answer(""), "0", &[(Warning, "cells-attribute-ignored")]);
    shows(&answer("<textInput><label>L</label></textInput>"), "0", &[]);
}

/// A branch that copies the one it is in makes its own choice the error;
/// the choice around it shows, and a name in the box is a blank
/// (NAMES-1.7, #3894).
#[test]
fn a_branch_that_copies_the_one_it_is_in_boxes_its_choice_alone() {
    shows(
        r#"<p name="z"><conditionalContent name="outer"><case name="k" condition="true"><math>3</math><conditionalContent><case condition="true"><math name="w">1</math></case><case copy="$k"/></conditionalContent></case></conditionalContent>|$outer.w</p>"#,
        "3|＿",
        &[(Error, "doenet-e0005")],
    );
    // What is made from the choice around it is of what else that holds.
    shows(
        r#"<p name="z"><conditionalContent name="outer"><case condition="false"><math>1</math></case><else name="e"><math>3</math><conditionalContent><case condition="false"><math>4</math></case><else copy="$e"/></conditionalContent></else></conditionalContent>|<math extend="$outer"/></p>"#,
        "3|3",
        &[(Error, "doenet-e0005")],
    );
    // One that is written nowhere is still an error of its own.
    let (_, said) = shown(
        r#"<p name="z"><conditionalContent><case name="k" condition="true"><conditionalContent><case copy="$k"/></conditionalContent></case></conditionalContent>$w</p>"#,
    );
    assert!(
        said.contains(&(Error, "doenet-e0104".to_string())),
        "{said:?}"
    );
}

/// The box of an error deep in an option a select didn't pick is where that
/// option was written, before what a later one shows (CHOICES-2.8).
#[test]
fn a_box_in_a_nested_option_not_picked_goes_before_the_pick() {
    let src = r#"<p name="p"><select name="s"><option>1<select><option><foo/></option></select></option><option><math>5</math></option></select></p>"#;
    let mut passed_over = 0;
    for seed in 0..16 {
        let doc = load_with_seed(src, seed).unwrap();
        if doc.rendered_text(doc.resolve_path("p").unwrap()) != "5" {
            continue;
        }
        passed_over += 1;
        let places: Vec<BoxPlace> = doc.error_boxes().iter().map(|b| b.place).collect();
        assert_eq!(places, [BoxPlace::Before], "seed {seed}");
    }
    assert!(passed_over > 0);
}

/// What a group or a repeat in a card sort, a matching or a parsons problem
/// gives are its items, as if written there; what can't be written out is
/// refused, not left out.
#[test]
fn a_problem_has_the_items_a_group_or_a_repeat_gives() {
    let shown = |src: &str| {
        let doc = load(&format!("<p name=\"p\">{src}</p>")).unwrap();
        let refused = (doc.diagnostics().iter())
            .filter(|d| d.code == "cells-unsupported")
            .count();
        (doc.rendered_text(doc.resolve_path("p").unwrap()), refused)
    };
    for (src, text) in [
        (
            r#"<cardSort shuffleOrder="false"><pile><group><card>p</card><card>q</card></group></pile><repeatForSequence to="2" valueName="v"><card>$v</card></repeatForSequence></cardSort>"#,
            "pq12",
        ),
        (
            r#"<matching shuffleOrder="false"><group><match><premise>p</premise><response>a</response></match></group><repeatForSequence to="2" valueName="v"><match><premise>$v</premise><response>a$v</response></match></repeatForSequence></matching>"#,
            "pa1a12a2",
        ),
        (
            r#"<parsons shuffle="false"><group><block>p</block></group><block>q</block><anyOrder><group><block>r</block><block>s</block></group></anyOrder></parsons>"#,
            "pqrs",
        ),
    ] {
        assert_eq!(shown(src), (text.to_string(), 0), "{src}");
    }
    for src in [
        r#"<cardSort><card>q</card><group hide="$b"><card>r</card></group></cardSort>"#,
        r#"<parsons><block>q</block><conditionalContent condition="$b"><block>r</block></conditionalContent></parsons>"#,
    ] {
        let src = format!("<booleanInput name=\"b\"/>{src}");
        assert_eq!(shown(&src).1, 1, "{src}");
    }
}

/// The cards of a hidden pile take no part, as a hidden card doesn't (#5877).
#[test]
fn a_hidden_pile_hides_its_cards() {
    let mut doc = load(
        r#"<booleanInput name="b"/><cardSort name="c" shuffleOrder="false"><pile><card>p</card><card>q</card></pile><pile hide="$b"><card>r</card><card>s</card></pile></cardSort>"#,
    )
    .unwrap();
    assert_eq!(doc.value("c", "activeCards"), Some(15.0));
    cells_core::testing::request_prop(&mut doc, "b.value", 1.0);
    assert_eq!(doc.value("c", "activeCards"), Some(3.0));
}

/// A name finds the nearest in a copy that holds a copy of its own (#4558).
#[test]
fn a_name_in_a_copy_is_its_own_not_an_inner_copys() {
    for tag in ["group", "module"] {
        let doc = load(&format!(
            r#"<{tag} name="m"><graph><point name="p" x="3" y="5"/></graph></{tag}><{tag} name="n"><graph><point name="p" x="1" y="2"/></graph><{tag} copy="$m" name="m2"/></{tag}><{tag} copy="$n" name="n2"/>"#
        ))
        .unwrap();
        for (path, x) in [("n.p", 1.0), ("n2.p", 1.0), ("n2.m2.p", 3.0)] {
            assert_eq!(doc.value(path, "x"), Some(x), "{tag} {path}");
        }
    }
}

/// An entry of what a choice input selecting several records is the text of
/// that choice, live and as submitted, beside awards too (#3706).
#[test]
fn an_entry_of_a_choice_inputs_record_is_a_choice() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"/><choiceInput name="ci" selectMultiple><choice>x, y</choice><choice>y</choice><choice>z</choice></choiceInput><award><when>true</when></award></answer><p name="p">$a.currentResponses.ci[1] | $a.submittedResponses.ci[1] | $a.submittedResponses.ci[2] | $a.submittedResponses.ci</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "＿ | ＿ | ＿ | ＿");
    let (a, ci) = (
        doc.resolve_path("a").unwrap(),
        doc.resolve_path("ci").unwrap(),
    );
    doc.act(ci, "updateSelectedIndices", &[1.0, 3.0]);
    assert_eq!(doc.rendered_text(p), "x, y | ＿ | ＿ | ＿");
    doc.submit(a);
    assert_eq!(doc.rendered_text(p), "x, y | x, y | z | x, y, z");
    doc.act(ci, "updateSelectedIndices", &[2.0]);
    assert_eq!(doc.rendered_text(p), "y | x, y | z | x, y, z");
}

/// A math takes what an action computes as it is written, of numbers too
/// (updateValue.simplify); a number takes its value.
#[test]
fn a_math_takes_a_new_value_unsimplified() {
    for (new, once, twice) in [
        ("$k/2", "1/2 0.5", "1/2/2 0.25"),
        ("$k+1", "1 + 1 2", "1 + 1 + 1 3"),
        ("sqrt($n)", "sqrt(2) 1.41", "sqrt(2) 1.41"),
        ("$n", "2 2", "2 2"),
    ] {
        let mut doc = load(&format!(
            r#"<math name="k">1</math><number name="n">2</number><p name="p">$k <number>$k</number></p><updateValue name="u" target="$k" newValue="{new}"/>"#
        ))
        .unwrap();
        let (u, p) = (
            doc.resolve_path("u").unwrap(),
            doc.resolve_path("p").unwrap(),
        );
        for shown in [once, twice] {
            doc.act(u, "updateValue", &[]);
            assert_eq!(doc.rendered_text(p), shown, "{new}");
        }
    }
}

/// A `<triggerSet>` presses what a wrapper in it holds as its own, and of a
/// conditional what is shown when it is pressed (PLACEMENT-1.2).
#[test]
fn a_trigger_set_presses_what_a_wrapper_holds() {
    let add = r#"<updateValue target="$n" newValue="$n+1"/>"#;
    for (wrapped, once) in [
        (format!("<group>{add}{add}</group>"), 2.0),
        (format!(r#"<repeat for="1 2 3">{add}</repeat>"#), 3.0),
        (
            format!(r#"<repeatForSequence length="$k">{add}</repeatForSequence>"#),
            2.0,
        ),
        (
            format!(r#"<conditionalContent condition="$n&lt;1">{add}</conditionalContent>"#),
            1.0,
        ),
        (
            format!(
                r#"<conditionalContent><case condition="$n>5">{add}</case><else><group>{add}{add}</group></else></conditionalContent>"#
            ),
            2.0,
        ),
    ] {
        let mut doc = load(&format!(
            r#"<number name="n">0</number><number name="k">2</number><triggerSet name="t">{wrapped}</triggerSet><callAction name="c" target="$t" actionName="trigger"/>"#
        ))
        .unwrap();
        let (t, c) = (
            doc.resolve_path("t").unwrap(),
            doc.resolve_path("c").unwrap(),
        );
        doc.act(t, "trigger", &[]);
        assert_eq!(doc.value("n", "value"), Some(once), "{wrapped}");
        doc.act(c, "trigger", &[]);
        assert!(doc.value("n", "value") >= Some(once), "{wrapped}");
    }
}
