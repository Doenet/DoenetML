//! Choices: `<conditionalContent>` under both mechanisms, the branch
//! interface, conditions, and `<select>` picks.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{dast_json, load, load_cycle, load_error};
use common::{set, v};

/// The value of the `<number>` named `probe`, which the document defines to
/// read a path as a number.
fn num(doc: &Document, probe: &str) -> f64 {
    v(doc, probe, "value")
}

const SIGN: &str = r#"
<numberInput name="n" value="5"/>
<conditionalContent name="cc">
  <case condition="$n > 0"><number name="x">1</number> <numberInput name="w" value="10"/></case>
  <case condition="$n < 0"><number name="x">-1</number> <numberInput name="w" value="20"/></case>
  <else><number name="x">0</number> <numberInput name="w" value="30"/></else>
</conditionalContent>
<number name="sx">$cc.x</number>
<number name="sw">$cc.w</number>
"#;

#[test]
fn interface_names_follow_the_active_case() {
    let mut doc = load(SIGN).unwrap();
    assert_eq!(reference::check(&doc), None);
    assert_eq!(v(&doc, "cc", "choice"), 1.0);
    assert_eq!(num(&doc, "sx"), 1.0);
    assert_eq!(num(&doc, "sw"), 10.0);
    let tick = set(&mut doc, "n", "value", -3.0);
    assert!(!tick.rebuilt, "a flip is an ordinary tick");
    assert_eq!(v(&doc, "cc", "choice"), 2.0);
    assert_eq!(num(&doc, "sx"), -1.0);
    assert_eq!(num(&doc, "sw"), 20.0);
    set(&mut doc, "n", "value", 0.0);
    assert_eq!(num(&doc, "sx"), 0.0);
    // NaN: no comparison holds, so the else.
    set(&mut doc, "n", "value", f64::NAN);
    assert_eq!(num(&doc, "sx"), 0.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_request_moves_the_active_branch_and_returning_restores_state() {
    let mut doc = load(SIGN).unwrap();
    // Write through the interface: only case 1's input changes.
    set(&mut doc, "sw", "value", 11.0);
    assert_eq!(num(&doc, "sw"), 11.0);
    set(&mut doc, "n", "value", -1.0);
    assert_eq!(num(&doc, "sw"), 20.0);
    set(&mut doc, "sw", "value", 21.0);
    set(&mut doc, "n", "value", 2.0);
    assert_eq!(num(&doc, "sw"), 11.0, "case 1 kept what was typed");
    set(&mut doc, "n", "value", -2.0);
    assert_eq!(num(&doc, "sw"), 21.0, "case 2 kept what was typed");
}

#[test]
fn a_request_cannot_flip_a_branch() {
    let mut doc = load(SIGN).unwrap();
    let tick = set(&mut doc, "cc", "choice", 3.0);
    assert_eq!(tick.dropped.len(), 1);
    assert_eq!(v(&doc, "cc", "choice"), 1.0);
}

#[test]
fn built_cases_report_which_is_active() {
    let doc = load(SIGN).unwrap();
    let cc = doc.resolve_path("cc").unwrap();
    let active: Vec<f64> = doc
        .children(cc)
        .filter_map(|ch| match ch {
            cells_core::Child::Component(c) => {
                let active = doc.comp_cells(c)[cells_core::components::prop::case::ACTIVE];
                Some(doc.cells[active.index()])
            }
            _ => None,
        })
        .collect();
    assert_eq!(active, vec![1.0, 0.0, 0.0]);
    // A test path finds the active case's component.
    let x = doc.resolve_path("cc.x").unwrap();
    assert_eq!(
        doc.cells[(doc.prop_cells(x, "value").unwrap()[0]).index()],
        1.0
    );
}

/// The error the load reports: the choice, or the reference into it, is
/// an `_error` component and the rest of the document loads.
fn load_err(src: &str) -> (&'static str, String) {
    load_error(src)
}

#[test]
fn a_name_whose_kind_depends_on_the_branch_is_not_in_the_interface() {
    let e = load_err(
        r#"
<numberInput name="ni"/>
<conditionalContent name="cc">
  <case condition="$ni = 1"><math name="x">a + 2 b</math></case>
  <else><text name="x">Hi there</text></else>
</conditionalContent>
<math>$cc.x</math>"#,
    );
    assert!(
        e.0 == "cells-not-in-interface" && e.1.contains("<math> in case 1 but a <text> in case 2"),
        "{e:?}"
    );
}

#[test]
fn a_name_missing_from_a_branch_or_without_an_else_is_not_in_the_interface() {
    let e = load_err(
        r#"
<numberInput name="n"/>
<conditionalContent name="cc">
  <case condition="$n > 0"><number name="x">1</number></case>
  <else><number name="y">2</number></else>
</conditionalContent>
<number>$cc.x</number>"#,
    );
    assert!(
        e.0 == "cells-not-in-interface" && e.1.contains("case 2 has no 'x'"),
        "{e:?}"
    );
    let e = load_err(
        r#"
<numberInput name="n"/>
<conditionalContent name="cc" condition="$n > 0"><number name="x">1</number></conditionalContent>
<number>$cc.x</number>"#,
    );
    assert!(
        e.0 == "cells-not-in-interface" && e.1.contains("no <else>"),
        "{e:?}"
    );
    // A bare name inside a branch is private: a reference to it names
    // nothing, a warning and the missing value (ADR 0046).
    let doc = load(
        r#"
<numberInput name="n"/>
<conditionalContent name="cc"><case condition="$n > 0"><number name="x">1</number></case><else><number name="x">2</number></else></conditionalContent>
<number name="m">$x</number>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-w0104"),
        "{:?}",
        doc.diagnostics()
    );
    assert!(cells_core::program::is_missing(
        doc.value("m", "value").unwrap()
    ));
}

#[test]
fn conditions_parse_connectives_parentheses_and_entities() {
    let src = r#"
<numberInput name="n" value="0"/>
<booleanInput name="b"/>
<conditionalContent name="pos" condition="$n > 0"><number name="k">1</number></conditionalContent>
<conditionalContent name="cc">
  <case condition="not ($n>0 or $n<0 or $n=0)"><number name="r">1</number></case>
  <case condition="$n &gt;= 2 and !$b"><number name="r">2</number></case>
  <case condition="($n + 1) * 2 = 4 || $b"><number name="r">3</number></case>
  <case condition="$n != 0 && true"><number name="r">4</number></case>
  <else><number name="r">5</number></else>
</conditionalContent>
<number name="out">$cc.r</number>
"#;
    let mut doc = load(src).unwrap();
    let at = |doc: &mut Document, n: f64, b: f64| {
        set(doc, "n", "value", n);
        set(doc, "b", "value", b);
        num(doc, "out")
    };
    assert_eq!(at(&mut doc, 0.0, 0.0), 5.0);
    assert_eq!(at(&mut doc, f64::NAN, 0.0), 1.0);
    assert_eq!(at(&mut doc, 3.0, 0.0), 2.0);
    assert_eq!(at(&mut doc, 1.0, 0.0), 3.0);
    assert_eq!(at(&mut doc, 3.0, 1.0), 3.0);
    assert_eq!(at(&mut doc, -1.0, 0.0), 4.0);
    assert_eq!(v(&doc, "pos", "choice"), 0.0);
}

#[test]
fn a_condition_may_read_another_choices_interface() {
    let src = r#"
<numberInput name="n" value="1"/>
<conditionalContent name="cc1">
  <case condition="$n > 0"><number name="sign">1</number></case>
  <else><number name="sign">-1</number></else>
</conditionalContent>
<conditionalContent name="cc2">
  <case condition="$cc1.sign > 0"><number name="v">100</number></case>
  <else><number name="v">200</number></else>
</conditionalContent>
<number name="out">$cc2.v</number>
"#;
    let mut doc = load(src).unwrap();
    assert_eq!(num(&doc, "out"), 100.0);
    set(&mut doc, "n", "value", -1.0);
    assert_eq!(num(&doc, "out"), 200.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_condition_reading_its_own_interface_is_a_cycle() {
    // A cycle boxes the component it names; the document loads.
    load_cycle(
        r#"
<conditionalContent name="cc">
  <case condition="$cc.x > 0"><number name="x">1</number></case>
  <else><number name="x">2</number></else>
</conditionalContent>"#,
    );
}

#[test]
fn texts_choose_like_numbers() {
    let src = r#"
<booleanInput name="b"/>
<conditionalContent name="cc">
  <case condition="$b"><text name="t">dog</text></case>
  <else><text name="t">cat</text></else>
</conditionalContent>
<text name="copy">$cc.t</text>
"#;
    let mut doc = load(src).unwrap();
    let s = |doc: &Document| {
        doc.strings
            .get(cells_core::dast::StrId::from_value(v(doc, "copy", "value")))
            .trim()
            .to_string()
    };
    assert_eq!(s(&doc), "cat");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(s(&doc), "dog");
}

#[test]
fn an_interface_math_can_be_symbolic() {
    let src = r#"
<booleanInput name="b"/>
<conditionalContent name="cc">
  <case condition="$b"><math name="m">x^2</math></case>
  <else><math name="m">x+1</math></else>
</conditionalContent>
<math name="copy" expand>2 $cc.m</math>
"#;
    let mut doc = load(src).unwrap();
    let cell = doc.cell("copy", "expr").unwrap();
    assert_eq!(doc.math_text(cell).replace(" ", ""), "2x+2");
    set(&mut doc, "b", "value", 1.0);
    let cell = doc.cell("copy", "expr").unwrap();
    assert_eq!(doc.math_text(cell).replace(" ", ""), "2x^2");
}

const SELECT: &str = r#"
<select name="s" numToSelect="2">
  <option><number name="v">1</number></option>
  <option><number name="v">2</number></option>
  <option><number name="v">3</number></option>
  <option><number name="v">4</number></option>
</select>
<number name="a">$s[1].v</number>
<number name="b">$s[2].v</number>
"#;

fn load_seeded(src: &str, seed: u64) -> Document {
    Document::load(
        dast_json(src).as_bytes(),
        cells_core::LoadOptions {
            seed,
            ..Default::default()
        },
    )
    .unwrap()
    .0
}

#[test]
fn a_select_draws_from_the_seed_without_replacement() {
    let mut seen = std::collections::HashSet::new();
    for seed in 0..40 {
        let doc = load_seeded(SELECT, seed);
        let (a, b) = (num(&doc, "a"), num(&doc, "b"));
        assert_ne!(a, b, "seed {seed}");
        assert!((1.0..=4.0).contains(&a) && (1.0..=4.0).contains(&b));
        // Unchosen options are never built.
        assert_eq!(doc.children(doc.resolve_path("s").unwrap()).count(), 2);
        // The same seed draws the same way.
        let again = load_seeded(SELECT, seed);
        assert_eq!((num(&again, "a"), num(&again, "b")), (a, b));
        seen.insert((a as i64, b as i64));
    }
    assert!(
        seen.len() > 6,
        "40 seeds gave only {} distinct draws",
        seen.len()
    );
}

#[test]
fn a_select_inside_a_repeat_draws_per_iteration_and_keeps_its_draw_across_rebuilds() {
    let src = r#"
<numberInput name="n" value="6"/>
<repeatForSequence name="r" length="$n">
  <select name="s"><option><number name="v">1</number></option><option><number name="v">2</number></option><option><number name="v">3</number></option><option><number name="v">4</number></option><option><number name="v">5</number></option></select>
  <number name="c">$s.v</number>
</repeatForSequence>
"#;
    let mut doc = load_seeded(src, 7);
    let draws = |doc: &Document, k: usize| -> Vec<f64> {
        (1..=k)
            .map(|i| {
                doc.cells[(doc
                    .prop_cells(doc.resolve_path(&format!("r[{i}].c")).unwrap(), "value")
                    .unwrap()[0])
                    .index()]
            })
            .collect()
    };
    let before = draws(&doc, 6);
    assert!(
        before.iter().any(|&v| v != before[0]),
        "every iteration drew {before:?}"
    );
    set(&mut doc, "n", "value", 8.0);
    assert_eq!(&draws(&doc, 8)[..6], &before[..]);
}

#[test]
fn select_references_by_position_are_banned_and_bare_names_need_one_pick() {
    let e = load_err(&format!("{SELECT}<number>$s[1][1]</number>"));
    assert_eq!(e.0, "cells-banned", "{}", e.1);
    let e = load_err(&format!("{SELECT}<number>$s.v</number>"));
    assert_eq!(e.0, "cells-banned", "{}", e.1);
    // A student can change `n`: what the seed chose would move under them
    // (ADR 0037), and the error says through what.
    let e = load_err(
        r#"<select name="s" numToSelect="$n"><option><number>1</number></option></select><numberInput name="n"/>"#,
    );
    assert_eq!(e.0, "cells-choice-not-constant", "{}", e.1);
    assert!(
        e.1.contains("'n.value'") && e.1.contains("through 'n'"),
        "{}",
        e.1
    );
    let e = load_err(
        r#"<numberInput name="n"/><conditionalContent name="cc" condition="$n>0"><number>1</number></conditionalContent><conditionalContent extend="$cc"/>"#,
    );
    assert_eq!(e.0, "cells-banned", "{}", e.1);
}

#[test]
fn select_string_sugar_picks_a_math() {
    let doc = load_seeded(
        r#"<select name="s">x y z</select><math name="m">$s</math>"#,
        3,
    );
    let cell = doc.cell("m", "expr").unwrap();
    assert!(["x", "y", "z"].contains(&doc.math_text(cell).as_str()));
}

#[test]
fn group_rendered_is_a_single_case() {
    let src = r#"
<booleanInput name="b"/>
<group name="g" rendered="$b"><number name="k">7</number></group>
"#;
    let mut doc = load(src).unwrap();
    assert_eq!(v(&doc, "g", "choice"), 0.0);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(v(&doc, "g", "choice"), 1.0);
    assert!(doc.resolve_path("g.k").is_some());
}

#[test]
fn an_option_math_copies_an_input_outside_the_select() {
    let src = r#"<mathInput prefill="a" name="x"/><select name="s" withReplacement numToSelect="3"><option><math name="v">$x</math></option></select>"#;
    let doc = load_seeded(src, 1);
    let v = doc.resolve_path("s[2].v").unwrap();
    let e = doc.prop_cells(v, "expr").unwrap()[0];
    assert_eq!(doc.math_text(e), "a");
}

const NESTED: &str = r#"
<numberInput name="n" value="5"/>
<conditionalContent name="cc">
  <case condition="$n > 0"><group name="h"><graph><point name="P" x="1" y="2"/></graph><number name="k">10</number></group></case>
  <else><group name="h"><graph><point name="P" x="3" y="4"/></graph><number name="k">30</number></group></else>
</conditionalContent>
<number name="px">$cc.h.P.x</number>
<number name="k">$cc.h.k</number>
"#;

/// A name inside an interface name, `$cc.h.P`, names it inside `h` in
/// whichever branch is chosen, and a prop may follow it.
#[test]
fn a_path_inside_an_interface_name_follows_the_branch() {
    let mut doc = load(NESTED).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!((num(&doc, "px"), num(&doc, "k")), (1.0, 10.0));
    set(&mut doc, "n", "value", -1.0);
    assert_eq!((num(&doc, "px"), num(&doc, "k")), (3.0, 30.0));
    // A write through the path lands on the chosen branch's point.
    set(&mut doc, "px", "value", 7.0);
    assert_eq!(v(&doc, "cc.h.P", "x"), 7.0);
    set(&mut doc, "n", "value", 1.0);
    assert_eq!(num(&doc, "px"), 1.0);
    assert_eq!(reference::check(&doc), None);
}

/// A path whose element is of another type in some branch is no
/// interface name, said of the path.
#[test]
fn a_path_of_two_types_is_not_in_the_interface() {
    let (code, message) = load_error(
        r#"<boolean name="b">true</boolean>
<conditionalContent name="cc">
  <case condition="$b"><group name="h"><number name="k">1</number></group></case>
  <else><group name="h"><text name="k">a</text></group></else>
</conditionalContent>
<number name="x">$cc.h.k</number>"#,
    );
    assert_eq!(code, "cells-not-in-interface");
    assert!(message.contains("'h.k'"), "{message}");
}

/// A select's interface takes a path too.
#[test]
fn a_path_inside_a_select_pick() {
    let doc = load(
        r#"<select name="s"><option><group name="h"><number name="k">4</number></group></option><option><group name="h"><number name="k">4</number></group></option></select>
<number name="x">$s.h.k</number>"#,
    )
    .unwrap();
    assert_eq!(num(&doc, "x"), 4.0);
}
