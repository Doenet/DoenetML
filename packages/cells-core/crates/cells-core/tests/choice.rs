//! `<select>` picks across seeds and rebuilds, and paths through a choice's
//! interface names; what a choice shows at one seed is in the specs of
//! `<conditionalContent>` and `<select>`.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{dast_json, load, load_error};
use common::{set, text, type_into, v};

/// The value of the `<number>` named `probe`, which the document defines to
/// read a path as a number.
fn num(doc: &Document, probe: &str) -> f64 {
    v(doc, probe, "value")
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
/// A path whose element is of another type in some branch is an error at
/// the reference (`doenet-e0094`, CHOICES-1.5), said of the path.
#[test]
fn a_path_of_two_types_is_an_error_at_the_reference() {
    let (code, message) = load_error(
        r#"<boolean name="b">true</boolean>
<conditionalContent name="cc">
  <case condition="$b"><group name="h"><number name="k">1</number></group></case>
  <else><group name="h"><text name="k">a</text></group></else>
</conditionalContent>
<number name="x">$cc.h.k</number>"#,
    );
    assert_eq!(code, "doenet-e0094");
    assert!(
        message.contains("`$cc.h.k`") && message.contains("`h.k`"),
        "{message}"
    );
}

/// An extend of a reactive choice whose cases each hold one component is of
/// the chosen case's component, typed where the cases' types join (ADR 0076
/// §5): a number and a math are maths. A math leaf reading it has the
/// number when a case's value is one, a lowered math's as a number's.
#[test]
fn an_extend_of_a_reactive_choice_is_of_its_cases_one_component() {
    for (cases, tag, on, off) in [
        (
            r#"<case condition="$b"><number>3</number></case><else><math>x+1</math></else>"#,
            "math",
            ("3", "2 * 3"),
            ("x + 1", "2 (x + 1)"),
        ),
        (
            r#"<case condition="$b"><math>3</math></case><else><math>x+1</math></else>"#,
            "math",
            ("3", "2 * 3"),
            ("x + 1", "2 (x + 1)"),
        ),
        (
            r#"<case condition="$b"><number>3</number></case><else><number>4</number></else>"#,
            "number",
            // A math shows what is written, the number in it (#3471).
            ("3", "2 * 3"),
            ("4", "2 * 4"),
        ),
        (
            r#"<case condition="$b"><number>3</number></case><else><math>x+1</math></else>"#,
            "text",
            ("3", "2 * 3"),
            ("x + 1", "2 (x + 1)"),
        ),
    ] {
        let src = format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc">{cases}</conditionalContent><{tag} name="y" extend="$cc"/><math name="z">2$y</math>"#
        );
        let mut doc = load(&src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code.starts_with("doenet-a")),
            "{src}: {:?}",
            doc.diagnostics()
        );
        let shown = |doc: &Document| {
            let text = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
            (text("y"), text("z"))
        };
        assert_eq!(shown(&doc), (off.0.to_string(), off.1.to_string()), "{src}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(shown(&doc), (on.0.to_string(), on.1.to_string()), "{src}");
        set(&mut doc, "b", "value", 0.0);
        assert_eq!(shown(&doc), (off.0.to_string(), off.1.to_string()), "{src}");
    }
}

/// Cases whose components join at no type are no one component.
#[test]
fn an_extend_of_a_choice_with_no_one_component_is_refused() {
    let (code, _) = load_error(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><text>a</text></case><else><math>x</math></else></conditionalContent><math name="y" extend="$cc"/>"#,
    );
    assert_eq!(code, "doenet-e0065");
}

/// An extend of an interface name that is a group of one list holds that
/// list's hold flags as the interface's stand-in, the list, has them: the
/// path is typed as the group's one component, as sealing and the build
/// make it (ADR 0076 §5). It loaded with a hold flag read off the group,
/// which the build resolves to the list (CORE-REQUESTS row 32).
#[test]
fn an_extend_of_a_group_of_one_through_an_interface_loads() {
    let doc = load(
        r#"<conditionalContent name="c"><case condition="true"><group name="x"><list>1 2</list></group></case></conditionalContent><list name="l" extend="$c.x"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(v(&doc, "l", "fixed"), 0.0);
}

/// A name a select's picks hold, each a one-pick select, read through a
/// pick (`$item`, found in the pick): the build reads what the inner select
/// picked, as the interface's stand-in and the load's check do. It was the
/// inner select, a whole select copied, which the load had not reported
/// (CORE-REQUESTS row 71).
#[test]
fn a_name_a_pick_holds_as_a_one_pick_select_is_what_it_picked() {
    let doc = load(
        r#"<select name="p"><option><p name="par">A <select name="item"><option><text>red</text></option></select></p></option><option><p name="par">B <select name="item"><option><text>blue</text></option></select></p></option></select><p name="q">$item</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let shown = doc.rendered_text(doc.resolve_path("q").unwrap());
    assert!(shown == "red" || shown == "blue", "{shown}");
}

/// A conditional in a math whose cases are text is read as the case shown,
/// a math of its own, where it is written (CORE-REQUESTS row 14).
#[test]
fn a_conditional_in_a_math_reads_the_case_shown() {
    let doc = load(
        r#"<number name="n">2</number><math name="k"><conditionalContent><case condition="$n > 1">$n</case><else>0</else></conditionalContent>+1</math>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(v(&doc, "k", "value"), 3.0);
}

/// A math list read through a conditional's interface shows its entries,
/// as maths: its stand-in's entries were read as numbers, the handles of
/// their expressions ("0, 1" for "1, 2").
#[test]
fn a_math_list_through_an_interface_shows_its_entries() {
    let doc = load(
        r#"<conditionalContent name="c"><case condition="true"><list name="x">7 9</list></case><else><list name="x">4 5</list></else></conditionalContent><p name="p">$c.x</p>
           <conditionalContent name="d"><case condition="true"><group name="y"><list>1 2</list></group></case></conditionalContent><list name="l" extend="$d.y"/>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "7, 9");
    assert_eq!(doc.rendered_text(doc.resolve_path("l").unwrap()), "1, 2");
}

/// `$$k`, an evaluation with no input, in an index is `$k`, as the current
/// core reads it (`$hex[$$hex2number]`, the hardware assignment).
#[test]
fn an_evaluation_with_no_input_in_an_index_is_its_value() {
    let doc = load(
        r#"<textList name="hex">a b c</textList><integer name="k">2</integer><p name="p">$hex[$$k]</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "b");
}

/// A name a select's picks hold, a `<text>` in one and a one-pick letters
/// `<selectFromSequence>` in another, is a text: the selectFromSequence
/// reads as the letter it draws, as the current core reads it
/// (CORE-REQUESTS row 71).
#[test]
fn a_letters_select_from_sequence_beside_a_text_is_a_text() {
    let doc = load(
        r#"<select name="p"><option><p name="par">A <select name="item"><option><text>red</text></option></select></p></option><option><p name="par">B <select name="item"><option><selectFromSequence type="letters" to="g"/></option></select></p></option></select><p name="q">$item</p>
           <p>X <selectFromSequence name="s" type="letters" to="c"/></p><p name="r">$s</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let q = doc.rendered_text(doc.resolve_path("q").unwrap());
    assert!(
        q == "red" || (q.len() == 1 && ("a"..="g").contains(&q.as_str())),
        "{q}"
    );
    let r = doc.rendered_text(doc.resolve_path("r").unwrap());
    assert!(["a", "b", "c"].contains(&r.as_str()), "{r}");
}

/// An extend of a conditional of one case is rebuilt as a conditional of
/// its own, whose case's components are their counterparts in the source's
/// case (ADR 0140 decision 3, #3868): what is typed in either shows in
/// both, and comes back as it was when the case is shown again.
#[test]
fn an_extend_of_a_conditional_of_one_case_shares_its_inputs() {
    let src = r#"<booleanInput name="r" prefill="true"/><conditionalContent name="g" condition="$r"><mathInput name="mi"/></conditionalContent><conditionalContent extend="$g" name="e"/>"#;
    let mut doc = load(src).unwrap();
    type_into(&mut doc, "e.mi", "5");
    assert_eq!((text(&doc, "g"), text(&doc, "e")), ("5".into(), "5".into()));
    set(&mut doc, "r", "value", 0.0);
    set(&mut doc, "r", "value", 1.0);
    assert_eq!((text(&doc, "g"), text(&doc, "e")), ("5".into(), "5".into()));
    type_into(&mut doc, "g.mi", "7");
    assert_eq!((text(&doc, "g"), text(&doc, "e")), ("7".into(), "7".into()));
}

/// An extend of a paragraph holding a conditional or a select of one
/// shows them again: the clone's case or pick holds its source's
/// components, so an input typed in either shows in both (ADR 0140
/// decision 3, #3868).
#[test]
fn an_extend_of_what_holds_a_choice_shares_its_inputs() {
    for src in [
        r#"<booleanInput name="b" prefill="true"/><p name="p1"><conditionalContent><case condition="$b"><mathInput name="mi"/></case><else>no</else></conditionalContent></p><p extend="$p1" name="p2"/>"#,
        r#"<p name="p1"><select><option><mathInput name="mi"/></option><option><mathInput name="mi"/></option></select></p><p extend="$p1" name="p2"/>"#,
    ] {
        let mut doc = load(src).unwrap();
        type_into(&mut doc, "p2.mi", "5");
        assert_eq!(
            (text(&doc, "p1"), text(&doc, "p2")),
            ("5".into(), "5".into()),
            "{src}"
        );
        type_into(&mut doc, "p1.mi", "7");
        assert_eq!(
            (text(&doc, "p1"), text(&doc, "p2")),
            ("7".into(), "7".into()),
            "{src}"
        );
    }
}

/// A name no branch carries, after a conditional or a select of one, is a
/// property of the one component every branch holds, all of one type
/// (REFERENCES-1.2, #4514), as after a group of one.
#[test]
fn a_property_after_a_choice_is_its_one_components() {
    let src = r#"<setup><conditionalContent name="cc"><case condition="true"><line through="(0,0) (1,2)"/></case></conditionalContent>
        <group name="g"><line through="(0,0) (1,2)"/></group><select name="s"><option><line through="(0,0) (1,2)"/></option></select></setup>
        <p name="v"><number>$cc.slope</number>|<number>$g.slope</number>|<number>$s.slope</number></p>"#;
    let doc = load(src).unwrap();
    assert_eq!(text(&doc, "v"), "2|2|2");
}

/// A name that is an `<integer>` in one case and a `<number>` in another
/// is one type (CHOICES-1.5), and a property after it is the property of
/// the one shown, whichever case it is in: never another of its slots
/// (#4599).
#[test]
fn a_property_of_a_name_an_integer_in_one_case_and_a_number_in_another_is_the_shown_ones() {
    let cases = r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><integer name="x">1</integer></case><else><number name="x">2.5</number></else></conditionalContent>"#;
    for body in [
        r#"<number extend="$x.value"/>"#,
        r#"<number extend="$cc.x.value"/>"#,
        r#"[$x.value]"#,
        r#"<math extend="$x.value"/>"#,
    ] {
        let mut doc = load(&format!(r#"{cases}<p name="p">{body}</p>"#)).unwrap();
        let p = doc.resolve_path("p").unwrap();
        let shown = doc.rendered_text(p).replace(['[', ']'], "");
        assert_eq!(shown, "2.5", "{body}");
        let cell = doc.cell("b", "value").unwrap();
        doc.request(&[cells_core::Request { cell, value: 1.0 }]);
        let shown = doc.rendered_text(p).replace(['[', ']'], "");
        assert_eq!(shown, "1", "{body}");
    }
}

/// A literal index past the picks a select's written count makes names
/// nothing in any state: an error at the reference, bare or on a tag,
/// with a property after it or not (DIAGNOSTICS-2.7, #3075); one within
/// is the pick.
#[test]
fn an_index_past_a_written_count_of_picks_is_an_error() {
    // Both options alike, so a pick within shows the same at any seed.
    let select = r#"<setup><select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">1</math></option></select></setup>"#;
    for (body, past) in [
        ("$s[3]", true),
        ("$s[3].x", true),
        (r#"<math extend="$s[3]"/>"#, true),
        (r#"<math extend="$s[3].x"/>"#, true),
        ("$s[2]", false),
        ("$s[2].x", false),
    ] {
        let doc = load(&format!(r#"{select}<p name="p">{body}</p>"#)).unwrap();
        let never: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code == "cells-no-entry")
            .map(|d| d.message.clone())
            .collect();
        assert_eq!(never.len(), usize::from(past), "{body}: {never:?}");
        if past {
            assert!(
                never[0].starts_with("'$s[3]'") && never[0].contains("makes 2 picks"),
                "{body}: {never:?}"
            );
        } else {
            assert_eq!(
                doc.rendered_text(doc.resolve_path("p").unwrap()),
                "1",
                "{body}"
            );
        }
    }
}

/// A selection's `numToSelect` naming a number outside the case it is in
/// reads that number: the name is looked up in the template around the
/// case, not the case's own (a panic before).
#[test]
fn a_count_read_from_outside_a_case_is_that_number() {
    let doc = load(
        r#"<number name="n">2</number><conditionalContent name="cc"><case condition="true"><selectFromSequence name="x" numToSelect="$n" from="1" to="1" withReplacement/></case></conditionalContent><p name="p">$cc.x</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 1");
}

/// A group made from a select, of one pick or several, shows the same
/// picks: the select made again where the group stands, following its
/// source (ADR 0140, #3893).
#[test]
fn a_group_made_from_a_select_shows_its_picks() {
    for seed in 0..4 {
        for src in [
            r#"<p name="p1"><select name="s"><option><math>1</math></option><option><math>2</math></option></select></p><p name="p2"><group extend="$s"/></p>"#,
            r#"<p name="p1"><select name="s"><option><text>a</text></option><option><text>b</text></option></select></p><group name="g" extend="$s"/><p name="p2">$g</p>"#,
        ] {
            let doc = load_seeded(src, seed);
            assert_eq!(text(&doc, "p1"), text(&doc, "p2"), "seed {seed}: {src}");
        }
    }
    // Its options holding a list of a type (`<list type="math">`), as the
    // select's are.
    let doc = load(
        r#"<select name="s"><option><list type="math">1 2 3</list></option></select><group name="gs" extend="$s"/><p name="p">$gs</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    // A select of several is a collection: no group (REFERENCES-2.2).
    let doc = load(
        r#"<select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select><group extend="$s"/>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(codes, ["doenet-e0065"], "{:?}", doc.diagnostics());
}

/// A select of several named bare through a group made from a pick, or
/// from a group, is shown again whole once the group's clones are made,
/// as one named directly is (ADR 0140, #3894).
#[test]
fn a_select_of_several_named_through_a_group_made_by_extend_shows_its_picks() {
    let doc = load(
        r#"<group name="g"><select name="s" numToSelect="2" type="text">a e i o u</select></group><group extend="$g" name="g2"/><p name="p">|$g.s|$g2.s|</p><select name="o" numToSelect="2" withReplacement><option><select name="s" numToSelect="2" type="text">a e i o u</select></option></select><p name="q">|<group extend="$o[2]" name="h"/>|$o[2].s[1]$o[2].s[2]|$h.s|</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert!(codes.is_empty(), "{:?}", doc.diagnostics());
    let p = text(&doc, "p");
    let parts: Vec<&str> = p.split('|').collect();
    assert_eq!(parts[1], parts[2], "{p}");
    let q = text(&doc, "q");
    let parts: Vec<&str> = q.split('|').collect();
    assert_eq!(parts[2], parts[3], "{q}");
}

/// A repeat in a select's one option is the same in every pick: read
/// through a pick it is that repeat, shown again, indexed, and a path
/// goes on into its iterations (#3901).
#[test]
fn a_repeat_in_a_select_of_one_option_is_read_through_a_pick() {
    let doc = load(
        r#"<select name="o" numToSelect="2" withReplacement><option><repeat name="r" for="2 3" valueName="x"><number>$x^2</number></repeat></option></select><p name="a">$o[2].r</p><p name="b">$o[2].r[2]</p><select name="t" numToSelect="2" withReplacement><option><repeat name="r" for="2 3" valueName="x"><select numToSelect="2" name="s"><option><number name="p">$x^2</number></option><option><number name="p">$x^3</number></option></select></repeat></option></select><p name="c">$t[2].r[2].s[1].p $t[1].r[1].s[2].p</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert!(codes.is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "a"), "4, 9");
    assert_eq!(text(&doc, "b"), "9");
    let c = text(&doc, "c");
    let (x, y) = c.split_once(' ').unwrap();
    assert!(["9", "27"].contains(&x) && ["4", "8"].contains(&y), "{c}");
}

/// An index after an interface name that stands for a conditional, each
/// case one math, reads the shown case's entry, also through a select of
/// one pick each branch holds and whose options each hold the conditional
/// (`$ok.s.cc[1]`), and follows the case (#3894).
#[test]
fn an_index_after_a_name_standing_for_a_conditional_reads_the_shown_case() {
    let cc = r#"<conditionalContent name="cc"><case condition="$bb"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent>"#;
    let src = format!(
        r#"<booleanInput name="bb"/><conditionalContent name="ok"><case condition="$bb"><select name="s"><option>{cc}</option><option>{cc}</option></select></case><else><select name="s"><option>{cc}</option><option>{cc}</option></select></else></conditionalContent><conditionalContent name="ok2"><case condition="$bb">{cc}</case><else>{cc}</else></conditionalContent><p name="a">$ok.s.cc[1] <math extend="$ok.s.cc[2]"/> $ok2.cc[1]</p>"#
    );
    let mut doc = load(&src).unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert!(codes.is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "a"), "3 4 3");
    set(&mut doc, "bb", "value", 1.0);
    assert_eq!(text(&doc, "a"), "1 2 1");
}

/// An `<updateValue>` named in every case of a conditional is not one
/// action a stand-in could be: a reference that would show it is an error.
/// What waits on it waits on each case's (actions.md, #3163;
/// `props_and_tags.rs`).
#[test]
fn an_update_value_in_a_branch_interface_is_refused_where_shown() {
    let cases = r#"<number name="n">0</number><number name="m">0</number><conditionalContent><case condition="$n=0"><updateValue name="a" target="$n" newValue="1"/></case><else><updateValue name="a" target="$n" newValue="0"/></else></conditionalContent>"#;
    for (reads, wanted) in [
        ("<p>$a</p>", vec!["cells-unsupported"]),
        (
            r#"<updateValue triggerWith="$a" target="$m" newValue="$m+1"/>"#,
            vec![],
        ),
    ] {
        let doc = load(&format!("{cases}{reads}")).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, wanted, "{:?}", doc.diagnostics());
    }
}

/// The codes of a document's diagnostics, its accessibility ones aside.
fn codes_of(doc: &Document) -> Vec<&'static str> {
    doc.diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

/// A list of another length in each branch, by the name they share, is the
/// shown one's: its entries, its count, an entry past its end blank, what
/// extends or holds it, and a write (ADR 0143, #4584).
#[test]
fn lists_of_different_lengths_in_the_branches_follow_the_case_shown() {
    for (ty, one, two) in [
        ("math", "1 2", "3 4 5"),
        ("number", "1 2", "3 4 5"),
        ("text", "a b", "c d e"),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><mathInput name="k" prefill="3"/>
            <p name="r"><list extend="$cc.x" name="e"/>|$e[3]|$e.numItems|<list type="{ty}">$cc.x 9</list></p>
            <conditionalContent name="cc"><case condition="$b"><list type="{ty}" name="x">{one}</list></case><else><list type="{ty}" name="x">{two}</list></else></conditionalContent>
            <conditionalContent name="d" extend="$cc"/>
            <p name="p">$cc.x|$cc.x[3]|$cc.x[$k]|$cc.x.numItems|$d.x</p>"#
        ))
        .unwrap();
        let list = |s: &str| s.split(' ').collect::<Vec<_>>().join(", ");
        let last = two.split(' ').next_back().unwrap();
        for _ in 0..2 {
            assert_eq!(told(&doc), Vec::<String>::new(), "{ty}");
            let l = list(two);
            assert_eq!(text(&doc, "p"), format!("{l}|{last}|{last}|3|{l}"), "{ty}");
            assert_eq!(text(&doc, "r"), format!("{l}|{last}|3|{l}, 9"), "{ty}");
            set(&mut doc, "b", "value", 1.0);
            let l = list(one);
            assert_eq!(
                text(&doc, "p"),
                format!("{l}|\u{ff3f}|\u{ff3f}|2|{l}"),
                "{ty}"
            );
            assert_eq!(text(&doc, "r"), format!("{l}|\u{ff3f}|2|{l}, 9"), "{ty}");
            set(&mut doc, "b", "value", 0.0);
        }
        assert_eq!(reference::check(&doc), None);
    }
}

/// Its items are items of a list or an operator that holds it by that name,
/// whether the branches' lists are as long or not (LISTS-2.4, #4584); two
/// of changing lengths in one list are packed together, whatever its type.
#[test]
fn a_list_named_in_the_branches_gives_its_items_where_it_is_held() {
    let cases = |ty: &str, one: &str| {
        format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list name="x" type="{ty}">{one}</list></case><else><list name="x" type="{ty}">2 3</list></else></conditionalContent>"#
        )
    };
    for (ty, one) in [
        ("math", "1"),
        ("math", "1 7"),
        ("number", "1"),
        ("number", "1 7"),
        ("text", "1"),
        ("text", "1 7"),
    ] {
        let mut doc = load(&format!(
            r#"{}<p name="p"><list type="{ty}" name="w">8 $cc.x 9</list>|$w.numItems|$w[4]|<list type="{ty}" name="v">$cc.x</list>|$v.numItems|$v[2]|<count>$cc.x</count></p>"#,
            cases(ty, one)
        ))
        .unwrap();
        assert_eq!(told(&doc), Vec::<String>::new(), "{ty} {one}");
        assert_eq!(text(&doc, "p"), "8, 2, 3, 9|4|9|2, 3|2|3|2", "{ty} {one}");
        set(&mut doc, "b", "value", 1.0);
        let shown = match one {
            "1" => "8, 1, 9|3|\u{ff3f}|1|1|\u{ff3f}|1",
            _ => "8, 1, 7, 9|4|9|1, 7|2|7|2",
        };
        assert_eq!(text(&doc, "p"), shown, "{ty} {one}");
        assert_eq!(reference::check(&doc), None);
    }
    for one in ["1", "1 7"] {
        let mut doc = load(&format!(
            r#"{}<p name="p"><sum>$cc.x</sum>|<sum>1 $cc.x</sum>|<max>$cc.x</max>|<mean>$cc.x</mean>|<sort>$cc.x</sort></p>"#,
            cases("number", one)
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "5|6|3|2.5|2, 3");
        set(&mut doc, "b", "value", 1.0);
        let shown = if one == "1" {
            "1|2|1|1|1"
        } else {
            "8|9|7|4|1, 7"
        };
        assert_eq!(text(&doc, "p"), shown);
    }
    let mut doc = load(&format!(
        r#"{}<p name="p"><list type="number" name="w">$cc.x 5 $cc.x</list>|$w.numItems|$w[4]|<sum>$w</sum></p>"#,
        cases("number", "1")
    ))
    .unwrap();
    assert_eq!(told(&doc), Vec::<String>::new());
    assert_eq!(text(&doc, "p"), "2, 3, 5, 2, 3|5|2|15");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1, 5, 1|3|\u{ff3f}|7");
    for ty in ["math", "text"] {
        let mut doc = load(&format!(
            r#"{}<p name="p"><list type="{ty}" name="w">$cc.x $cc.x</list>|$w.numItems|$w[3]</p>"#,
            cases(ty, "1")
        ))
        .unwrap();
        assert_eq!(told(&doc), Vec::<String>::new(), "{ty}");
        assert_eq!(text(&doc, "p"), "2, 3, 2, 3|4|2", "{ty}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "1, 1|2|\u{ff3f}", "{ty}");
        assert_eq!(reference::check(&doc), None);
    }
}

/// A list every branch gives a name is indexed through an iteration or a
/// group that holds only that name, in each of its forms, and a literal
/// index past every branch's is an error (LISTS-2.4, DIAGNOSTICS-2.7, #3811).
#[test]
fn a_list_named_in_the_branches_is_indexed_through_what_holds_it() {
    for ty in ["math", "number", "text"] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list name="x" type="{ty}">1 2 3</list></case><else><list name="x" type="{ty}">4 5</list></else></conditionalContent><repeat name="r" for="1 2">$cc.x</repeat><group name="e" extend="$r[1]"/><group name="g">$cc.x</group><group name="h">$g</group><group name="gg" extend="$g"/><p name="p">$r[2][2]|$e[2]|$g[2]|$h[2]|$gg[2]|$g[3]</p>"#
        ))
        .unwrap();
        assert_eq!(told(&doc), Vec::<String>::new(), "{ty}");
        assert_eq!(text(&doc, "p"), "5|5|5|5|5|\u{ff3f}", "{ty}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "2|2|2|2|2|3", "{ty}");
        assert_eq!(reference::check(&doc), None);
    }
    for past in ["$cc.x[4]", "$r[1][4]", "$e[4]", "$g[4]"] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list name="x" type="math">1 2 3</list></case><else><list name="x" type="math">4 5</list></else></conditionalContent><repeat name="r" for="1 2">$cc.x</repeat><group name="e" extend="$r[1]"/><group name="g">$cc.x</group><p name="p">{past}</p>"#
        ))
        .unwrap();
        assert_eq!(told(&doc), ["cells-no-entry"], "{past}");
        assert_eq!(text(&doc, "p"), "\u{ff3f}", "{past}");
    }
}

/// A literal index past an end the DoenetML fixes is an error on a tag made
/// from it, which is made without it, and through an iteration or a pick of
/// several, as it is bare; one that a value decides is not
/// (DIAGNOSTICS-2.7).
#[test]
fn an_index_past_a_fixed_end_is_an_error_wherever_it_is_written() {
    let source = r#"<list name="l" type="number">4 5</list><list name="m">4 5</list><list type="point" name="q">(1,2)</list><repeat name="r" for="1 2">$m</repeat><repeat name="u" for="1 2"><list>7 8</list></repeat><select name="s" numToSelect="2"><option><list>1 2</list></option><option><list>1 2</list></option></select>"#;
    for past in [
        r#"<number extend="$l[7]"/>"#,
        r#"<math extend="$m[7]"/>"#,
        r#"<math copy="$m[7]"/>"#,
        r#"<point extend="$q[7]"/>"#,
        r#"<math extend="$r[1][3]"/>"#,
        "$r[1][3]",
        "$u[2][3]",
        "$s[1][3]",
    ] {
        let doc = load(&format!(r#"{source}<p name="p">{past}</p>"#)).unwrap();
        assert_eq!(told(&doc), ["cells-no-entry"], "{past}");
        assert_eq!(text(&doc, "p"), "\u{ff3f}", "{past}");
    }
    let doc = load(
        r#"<repeat name="r" for="1 2" indexName="i"><list><sequence to="$i"/> 5</list></repeat><p name="p">$r[1][2]|$r[2][3]|$r[1][3]</p>"#,
    )
    .unwrap();
    assert_eq!(told(&doc), Vec::<String>::new());
    assert_eq!(text(&doc, "p"), "5|5|\u{ff3f}");
}

/// An index into a list of points every branch gives a name is the point
/// of the case shown, and one past every branch's is an error; through an
/// iteration it is refused, never blank with nothing said (LISTS-2.3).
#[test]
fn a_point_of_a_list_named_in_the_branches_is_the_shown_case_s() {
    let cases = r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list type="point" name="q">(1,2) (3,4) (9,9)</list></case><else><list type="point" name="q">(5,6) (7,8)</list></else></conditionalContent>"#;
    let mut doc = load(&format!(
        r#"{cases}<p name="p">$cc.q[2]|$cc.q[1].x|<point extend="$cc.q[1]"/>|$cc.q[3]</p>"#
    ))
    .unwrap();
    assert_eq!(told(&doc), Vec::<String>::new());
    assert_eq!(text(&doc, "p"), "(7, 8)|5|(5, 6)|\u{ff3f}");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "(3, 4)|1|(1, 2)|(9, 9)");
    assert_eq!(reference::check(&doc), None);
    for (at, code) in [
        ("$cc.q[4]", "cells-no-entry"),
        ("$r[1][2]", "cells-not-indexable"),
    ] {
        let even = cases.replace(" (9,9)", "");
        let doc = load(&format!(
            r#"{even}<repeat name="r" for="1">$cc.q</repeat><p>{at}</p>"#
        ))
        .unwrap();
        assert_eq!(told(&doc), [code], "{at}");
    }
}

/// A tag that makes its own content isn't made from what a choice shows,
/// however the branches' lists compare, by an extend or a copy: an error at
/// load at it, where a reference to what is shown and a new tag that holds
/// it are none (REFERENCES-1.9, COPIES-2.4, #4743).
#[test]
fn a_tag_that_makes_its_content_is_not_made_from_what_a_choice_shows() {
    for (tag, one, other) in [
        ("sort", ">3 1 2<", ">9 8<"),
        ("sort", ">3 1 2<", ">9 8 7<"),
        ("shuffle", ">3 1 2<", ">9 8<"),
        ("sequence", r#" to="3"><"#, r#" to="5"><"#),
        ("selectFromSequence", r#" to="3"><"#, r#" to="5"><"#),
    ] {
        for by in ["extend", "copy"] {
            let doc = load(&format!(
                r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><{tag} name="c"{one}/{tag}></case><else><{tag} name="c"{other}/{tag}></else></conditionalContent><conditionalContent name="cw"><case condition="$b"><{tag}{one}/{tag}></case><else><{tag}{other}/{tag}></else></conditionalContent><conditionalContent name="cd" condition="$b"><{tag} name="c"{one}/{tag}></conditionalContent><select name="s"><option><{tag}{one}/{tag}></option></select><p><{tag} {by}="$cc.c"/><{tag} {by}="$cw"/><{tag} {by}="$cd.c"/><{tag} {by}="$s"/></p>"#
            ))
            .unwrap();
            assert_eq!(told(&doc), ["doenet-e0071"; 4], "{by} {tag} {one} {other}");
        }
    }
    let doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><sort name="c">3 1 2</sort></case><else><sort name="c">9 8</sort></else></conditionalContent><section name="sec"><sort name="c">6 5</sort></section><p name="p">$cc.c;<sort>$cc.c</sort>;<sort extend="$sec.c"/></p>"#,
    )
    .unwrap();
    assert_eq!(told(&doc), Vec::<String>::new());
    assert_eq!(text(&doc, "p"), "8, 9;8, 9;5, 6");
}

/// So is one that extends a list elsewhere, whose own references are as
/// before, an index past its end an error at load.
#[test]
fn a_branch_s_extend_of_a_longer_list_follows_the_case_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"/><list name="l" type="text">p q r</list><list name="m" extend="$l"/><conditionalContent name="cc"><case condition="$b"><list name="x" type="text">a</list></case><else><list name="x" extend="$m"/></else></conditionalContent><p name="p">$cc.x|$cc.x[3]|$m|$l[4]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "p, q, r|r|p, q, r|\u{ff3f}");
    assert_eq!(told(&doc), ["cells-no-entry"]);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "a|\u{ff3f}|p, q, r|\u{ff3f}");
    assert_eq!(reference::check(&doc), None);
}

/// A conditional among a math's text is the text of the case it shows, read
/// where it is written (conditionalContent.in-math, #4504), several of them
/// and an empty case included.
#[test]
fn a_conditional_among_a_math_s_text_is_the_text_of_the_case_shown() {
    let mut doc = load(
        r#"<slider name="n" from="0" to="5"/><p name="p"><math>2<conditionalContent><case condition="$n=1">x</case><else>y+1</else></conditionalContent></math>; <math>2<conditionalContent condition="$n>1">x</conditionalContent>+<conditionalContent condition="$n>2">y</conditionalContent>z</math></p>"#,
    )
    .unwrap();
    assert_eq!(told(&doc), Vec::<String>::new());
    assert_eq!(text(&doc, "p"), "2 y + 1; 2 + z");
    set(&mut doc, "n", "value", 1.0);
    assert_eq!(text(&doc, "p"), "2 x; 2 + z");
    set(&mut doc, "n", "value", 2.0);
    assert_eq!(text(&doc, "p"), "2 y + 1; 2 x + z");
    set(&mut doc, "n", "value", 3.0);
    assert_eq!(text(&doc, "p"), "2 y + 1; 2 x + y z");
    assert_eq!(reference::check(&doc), None);
}

/// So is one among a number's.
#[test]
fn a_conditional_among_a_number_s_text_is_the_text_of_the_case_shown() {
    let mut doc = load(
        r#"<slider name="n" from="0" to="5"/><p name="p"><number>3<conditionalContent condition="$n=1">*2</conditionalContent><conditionalContent condition="$n=2">+$n^2</conditionalContent></number></p>"#,
    )
    .unwrap();
    assert_eq!(told(&doc), Vec::<String>::new());
    let mut shown = Vec::new();
    for v in [0.0, 1.0, 2.0] {
        set(&mut doc, "n", "value", v);
        shown.push(text(&doc, "p"));
    }
    assert_eq!(shown, ["3", "6", "7"]);
    assert_eq!(reference::check(&doc), None);
}

/// A case's math of numbers alone is shown as written by what reads the
/// conditional, as by what names the math (#3471).
#[test]
fn a_math_of_numbers_in_a_case_is_read_as_written() {
    let mut doc = load(
        r#"<number name="v">1</number><slider name="n" from="0" to="5"/><conditionalContent name="c"><case condition="$n=1"><math name="z">$v+2</math></case><else><math name="z">$v+1</math></else></conditionalContent><p name="p"><math>$c</math>; <math>$c.z+3</math>; <number>$c.z</number>; <math><conditionalContent><case condition="$n=1">x</case><else>$v+1</else></conditionalContent></math></p>"#,
    )
    .unwrap();
    assert_eq!(told(&doc), Vec::<String>::new());
    assert_eq!(text(&doc, "p"), "1 + 1; 1 + 1 + 3; 2; 1 + 1");
    set(&mut doc, "n", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1 + 2; 1 + 2 + 3; 3; x");
    assert_eq!(reference::check(&doc), None);
}

/// Lists of points of different lengths a name has in the branches follow
/// the case shown, whole, by index and as a list's points; so do those of a
/// conditional read whole, by an extend too (#4457).
#[test]
fn lists_of_points_of_different_lengths_in_the_branches_follow_the_case() {
    let doc = |name: &str, p: &str| {
        load(&format!(
            r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><list type="point"{name}>(1,2)</list></case><else><list type="point"{name}>(1,2) (3,4)</list></else></conditionalContent><p name="p">{p}</p>"#
        ))
        .unwrap()
    };
    let mut named = doc(
        r#" name="x""#,
        r#"$cc.x|<list name="l" extend="$cc.x"/>|<list type="point">(0,0) $cc.x (9,9)</list>|$l.numItems"#,
    );
    assert!(named.diagnostics().is_empty(), "{:?}", named.diagnostics());
    assert_eq!(
        text(&named, "p"),
        "(1, 2), (3, 4)|(1, 2), (3, 4)|(0, 0), (1, 2), (3, 4), (9, 9)|2"
    );
    set(&mut named, "b", "value", 1.0);
    assert_eq!(text(&named, "p"), "(1, 2)|(1, 2)|(0, 0), (1, 2), (9, 9)|1");
    let whole = r#"<list name="l" extend="$cc"/>|$l.numItems|<list>$cc</list>|<list>$cc (9,9)</list>|<math>($cc,3)</math>"#;
    let mut whole = doc("", whole);
    assert_eq!(told(&whole), Vec::<String>::new());
    assert_eq!(
        text(&whole, "p"),
        "(1, 2), (3, 4)|2|(1, 2), (3, 4)|(1, 2), (3, 4), (9, 9)|((1, 2), (3, 4), 3)"
    );
    set(&mut whole, "b", "value", 1.0);
    assert_eq!(
        text(&whole, "p"),
        "(1, 2)|1|(1, 2)|(1, 2), (9, 9)|((1, 2), 3)"
    );
}

/// A count of a conditional named whole is of what the case shown holds, a
/// list its items (CHOICES-1.8): one where a case holds a list and another
/// a value, none in an empty case; refused where a value gives a list's
/// length.
#[test]
fn a_count_of_a_conditional_is_of_the_items_of_the_case_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><booleanInput name="c"><label>c</label></booleanInput><conditionalContent name="v"><case condition="$b"><math>1</math></case><else><list type="math">3 4</list></else></conditionalContent><conditionalContent name="e"><case condition="$b"><list>1 2</list></case><case condition="$c"></case><else><math>5</math></else></conditionalContent><p name="p"><count>$v</count> <count>$e</count> <count>$e 4 5</count></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "2 1 3");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1 2 4");
    set(&mut doc, "b", "value", 0.0);
    set(&mut doc, "c", "value", 1.0);
    assert_eq!(text(&doc, "p"), "2 0 2");
    let live = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><mathInput name="n" prefill="2"><label>n</label></mathInput><conditionalContent name="cc"><case condition="$b"><list><sequence length="$n"/></list></case><else><math>5</math></else></conditionalContent><count>$cc</count>"#,
    )
    .unwrap();
    assert_eq!(told(&live), ["cells-unsupported"]);
}

/// A conditional read whole as a list's items, an operator's or a function's
/// inputs is what the case shown holds, whatever the numbers of values the
/// cases hold: none for an empty case and while no case is shown
/// (CHOICES-1.8, #4581).
#[test]
fn a_conditional_whose_cases_hold_different_numbers_of_values_is_those_of_the_case_shown() {
    const F: &str = r#"<setup><function name="f" variables="x y">x+y</function><function name="g">x+1</function></setup><booleanInput name="b"><label>b</label></booleanInput><booleanInput name="c"><label>c</label></booleanInput>"#;
    const READ: &str = "<list>$cc</list>;<sum>$cc</sum>;<count>$cc</count>;$$f($cc);$$g($cc);$$f($cc, 7);$$g($cc, 7)";
    let run = |cases: &str, shown: [&str; 3]| {
        let mut doc = load(&format!(
            r#"{F}<conditionalContent name="cc">{cases}</conditionalContent><p name="p">{READ}</p>"#
        ))
        .unwrap();
        // How many inputs an evaluation gets is what a reader decides: an
        // info at load, nothing more (DIAGNOSTICS-2.9, #5180).
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code == "doenet-w0249" && d.kind == cells_core::DiagnosticKind::Info),
            "{:?}",
            doc.diagnostics()
        );
        assert_eq!(text(&doc, "p"), shown[0], "{cases}");
        set(&mut doc, "c", "value", 1.0);
        assert_eq!(text(&doc, "p"), shown[1], "{cases}, c");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), shown[2], "{cases}, b and c");
    };
    const NONE: &str = ";0;0;＿;＿;＿;8";
    const FIVE: &str = "5;5;1;＿;6;12;＿";
    const TWO: &str = "1, 2;3;2;3;＿;＿;＿";
    run(
        r#"<case condition="$b"><list>1 2</list></case><case condition="$c"></case><else><math>5</math></else>"#,
        [FIVE, NONE, TWO],
    );
    run(
        r#"<case condition="$b"><list>1 2</list></case><case condition="$c"><math>5</math></case>"#,
        [NONE, FIVE, TWO],
    );
    // One in a case, and one that shows nothing there.
    run(
        r#"<case condition="$c"><conditionalContent><case condition="$b"><list>1 2</list></case><else><math>5</math></else></conditionalContent></case><else><list/></else>"#,
        [NONE, FIVE, TWO],
    );
    run(
        r#"<case condition="$c"><conditionalContent><case condition="$b"><list>1 2</list></case></conditionalContent></case><else><math>5</math></else>"#,
        [FIVE, NONE, TWO],
    );
}

/// One whose every condition is written false gives a function no input: too
/// few are a warning (DIAGNOSTICS-2.1, #4581), and the others are enough.
#[test]
fn a_conditional_that_never_shows_gives_a_function_no_input() {
    let doc = load(
        r#"<setup><function name="f" variables="x y">x+y</function><function name="g">x+1</function></setup><conditionalContent name="n"><case condition="false"><list>1 2</list></case></conditionalContent><p name="p">$$f($n, 4);$$g($n, 4);$$f(1, $n, 4)</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿;5;5");
    assert_eq!(told(&doc), ["doenet-w0249"]);
}

/// An input that is all a case or an option in a list holds stands for no
/// value: an error at the input and a blank in its place, of the type of the
/// other items (LISTS-2.5, #4575).
#[test]
fn an_input_in_a_case_in_a_list_is_an_error_and_a_blank() {
    for (list, shown) in [
        (
            r#"<list><conditionalContent><case condition="true"><textInput/></case></conditionalContent> <text>a</text></list>"#,
            "＿, a",
        ),
        (
            r#"<list><conditionalContent><case condition="true"><mathInput/></case></conditionalContent></list>"#,
            "＿",
        ),
        (
            r#"<list type="text"><conditionalContent><case condition="false"><text>b</text></case><else><textInput/></else></conditionalContent> <text>a</text></list>"#,
            "＿, a",
        ),
        (
            r#"<list><select><option><group><textInput/></group></option></select> <text>a</text></list>"#,
            "＿, a",
        ),
    ] {
        let doc = load(&format!(r#"<p name="p">{list}</p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{list}");
        assert_eq!(told(&doc), ["doenet-e0100"], "{list}");
    }
}

/// A list made from a name the cases type differently is the every-branch
/// error at the reference, as the name in a list is (#4597).
#[test]
fn a_list_made_from_a_name_of_unlike_lists_is_the_every_branch_error() {
    for attribute in ["extend", "copy"] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list name="x" type="text"/></case><else><list name="x" type="math">1</list></else></conditionalContent><list {attribute}="$cc.x"/>"#,
        ))
        .unwrap();
        assert_eq!(told(&doc), ["doenet-e0094"], "{attribute}");
    }
}

/// A component named in the list a case's list extends is read, and written,
/// through the case shown, and through an extend of the conditional (#4437).
#[test]
fn a_name_in_the_list_a_cases_list_extends_is_the_shown_cases() {
    let mut doc = load(
        r#"<booleanInput name="b"/><mathInput name="mi" prefill="x"/><list name="m" type="math"><math name="h">$mi</math> 3</list><list name="m2" type="math"><math name="h">z</math> 5</list><conditionalContent name="cc"><case condition="$b"><list name="Q" extend="$m"/></case><else><list name="Q" extend="$m2"/></else></conditionalContent><conditionalContent name="c2" extend="$cc"/><p name="p">$cc.Q.h;$c2.Q.h</p>"#,
    )
    .unwrap();
    assert_eq!(told(&doc), [""; 0]);
    assert_eq!(text(&doc, "p"), "z;z");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "x;x");
}

/// So it is of texts, in an iteration, and in a copy of a module, where a
/// repeat a name stands for in a case is read too.
#[test]
fn a_conditional_read_whole_is_the_case_shown_of_texts_in_a_repeat_and_in_a_module_copy() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><list type="text">a b</list></case><case condition="not $b and false"></case><else><text>hi yo</text></else></conditionalContent><p name="p"><list>$cc</list> <count>$cc</count></p><p name="q"><repeat for="1 3" valueName="v"><conditionalContent name="d" hide><case condition="$b"><list>$v 2</list></case><else><math>5</math></else></conditionalContent><sum>$d</sum></repeat></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "hi yo 1");
    let sums = |doc: &Document| text(doc, "q").replace(' ', "");
    assert_eq!(sums(&doc), "5,5");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "a, b 2");
    assert_eq!(sums(&doc), "3,5");
    let mut doc = load(
        r#"<setup><module name="M"><moduleAttributes><boolean name="k">false</boolean></moduleAttributes><conditionalContent name="cc" hide><case condition="$k"><list>1 2</list></case><else><math>5</math></else></conditionalContent><conditionalContent name="d" hide><case condition="$k"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><list name="x">5</list></else></conditionalContent><p><sum>$cc</sum>;<list>$cc</list>;<list>$d.x</list></p></module></setup><booleanInput name="b"><label>b</label></booleanInput><module copy="$M" k="$b" name="m"/>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "m").trim(), "5;5;5");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "m").trim(), "3;1, 2;1, 2");
}

/// Lists of different lengths in the cases, read whole by an operator, a
/// comparison or an attribute, are the shown case's items, whichever is
/// shown first, with no blanks past them (CHOICES-1.8, #4581).
#[test]
fn lists_of_different_lengths_in_cases_are_the_shown_cases_items_to_any_reader() {
    for first in ["true", "false"] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b" prefill="{first}"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><list>1 2</list></case><else><list>1 2 3</list></else></conditionalContent><list name="l">1 2</list><p name="p"><number>max($cc)</number>;<boolean>$cc = $l</boolean></p><p name="q"><text hide="$cc = $l">shown</text></p>"#,
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        for (b, p, q) in [(1.0, "2;true", ""), (0.0, "3;false", "shown")] {
            set(&mut doc, "b", "value", b);
            assert_eq!((text(&doc, "p"), text(&doc, "q")), (p.into(), q.into()));
        }
    }
}

/// In brackets in a math or a number, a conditional whose cases hold a list
/// and one value is the shown case's items (CHOICES-1.8, LISTS-2.9).
#[test]
fn unlike_cases_in_brackets_are_the_shown_cases_items() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><list>1 2</list></case><else><number>7</number></else></conditionalContent><p name="p"><math>f($cc, 3)</math>;<number>max($cc)</number></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "f(7, 3);7");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "f(1, 2, 3);2");
}

/// A list named in cases, one by an index and a pick's are their items in
/// brackets beside others, and a type mismatch outside them, as a list by
/// its name is (LISTS-1.7, LISTS-2.9).
#[test]
fn a_list_in_cases_or_by_an_index_is_its_items_in_brackets() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><list name="x">1 2</list></case><else><list name="x"/></else></conditionalContent><repeat name="r" for="1 2" valueName="v"><list name="L">$v 7</list></repeat><select name="s"><option><list>3 4</list></option></select><p name="p"><math>(2, $cc.x, 1)</math> <math>($r[2], 1)</math> <math>($r[2].L, 1)</math> <math>($s, 1)</math></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "(2, 1) (2, 7, 1) (2, 7, 1) (3, 4, 1)");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(
        text(&doc, "p"),
        "(2, 1, 2, 1) (2, 7, 1) (2, 7, 1) (3, 4, 1)"
    );
    let outside = load(
        r#"<repeat name="r" for="1 2" valueName="v"><list>$v 7</list></repeat><p name="p"><math>$r[2] + 1</math></p>"#,
    )
    .unwrap();
    assert_eq!(told(&outside), ["doenet-w0203"]);
    assert_eq!(text(&outside, "p"), "＿ + 1");
}

/// Of collections named in the branches, a property one branch's lacks
/// is the every-branch error, and an entry of collections whose items
/// differ is too (ADR 0143, decision 3).
#[test]
fn a_property_or_an_entry_the_branches_collections_disagree_on_is_an_error() {
    let doc = load(
        r#"<conditionalContent name="cc"><case condition="true"><sampleRandomNumbers name="x" numSamples="2" from="1" to="1"/></case><else><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></else></conditionalContent><p name="p">$cc.x.from</p>"#,
    )
    .unwrap();
    assert_eq!(codes_of(&doc), ["doenet-e0093"]);
    let doc = load(
        r#"<conditionalContent name="cc"><case condition="true"><list name="x" type="math">1 2</list></case><else><list name="x" type="text">a b</list></else></conditionalContent><math name="m" extend="$cc.x[1]"/>"#,
    )
    .unwrap();
    assert_eq!(codes_of(&doc).len(), 1);
}

/// A repeat made from the repeat in a select's one option is an error, as
/// one made from any one branch is, while a bare reference through a pick
/// shows it (#3901).
#[test]
fn a_repeat_made_from_a_select_of_one_options_repeat_is_an_error() {
    let doc = load(
        r#"<select name="s1"><option><repeat name="r1s" for="1 2" valueName="v"><text>a$v</text></repeat></option></select><p name="p"><repeat extend="$s1.r1s"/></p>"#,
    )
    .unwrap();
    assert_eq!(codes_of(&doc).len(), 1, "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "");
}

/// A group holding one reference to a collection, or to a group holding
/// one, is that collection in a branch interface: compared by its items
/// beside a list, and read whole through the shown case (ADR 0143,
/// decision 2, #3840).
#[test]
fn a_group_of_a_reference_to_a_list_is_compared_by_its_items() {
    let doc = load(
        r#"<list name="ml" type="math">1 2</list><conditionalContent name="cc"><case condition="true"><group name="x">$ml</group></case><else><list name="x" type="math">3</list></else></conditionalContent><p name="p">$cc.x</p>"#,
    )
    .unwrap();
    assert!(codes_of(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "1, 2");
    let doc = load(
        r#"<list name="ml" type="math">1 2</list><group name="g">$ml</group><group name="g2">$g</group><conditionalContent name="cc"><case condition="true"><group name="x">$g2</group></case><else><list name="x" type="math">3</list></else></conditionalContent><p name="p">$cc.x</p>"#,
    )
    .unwrap();
    assert!(codes_of(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "1, 2");
    // One of texts beside a list of maths is still the type error.
    let doc = load(
        r#"<list name="tl" type="text">a b</list><conditionalContent name="cc"><case condition="true"><group name="x">$tl</group></case><else><list name="x" type="math">3</list></else></conditionalContent><p name="p">$cc.x</p>"#,
    )
    .unwrap();
    assert_eq!(codes_of(&doc).len(), 1);
}

/// A `<selectFromSequence>` of several picks is a collection of the type
/// its `type` lists, compared by its items with a repeat of one name: its
/// count is read in every case, and a property only it has is an error in
/// the case without it (ADR 0143, decision 2, #3840).
#[test]
fn a_select_from_sequence_of_several_picks_is_a_collection_in_a_branch_interface() {
    let src = |p: &str| {
        format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2 3" valueName="v"><number>$v</number></repeat></case><else><selectFromSequence name="x" from="3" to="4" numToSelect="2"/></else></conditionalContent><p name="p">{p}</p>"#
        )
    };
    let mut doc = load(&src("$cc.x.numItems")).unwrap();
    assert!(codes_of(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "2");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "3");
    let doc = load(&src("$cc.x.displayDigits")).unwrap();
    assert_eq!(codes_of(&doc), ["doenet-e0093"]);
}

/// A boolean in a selection's parameter is a type mix, one error, at it:
/// none besides at the attribute it leaves unanalysable (VALUES-1.4,
/// #3311), but the info on what the document's variants can count.
#[test]
fn a_boolean_in_a_parameter_is_one_error_at_it() {
    let doc = load(
        r#"<setup><boolean name="b">true</boolean></setup><p name="p"><selectFromSequence from="0" to="$b + 2"/></p>"#,
    )
    .unwrap();
    let marked: Vec<_> = codes_of(&doc)
        .into_iter()
        .zip(doc.diagnostics().iter().map(|d| d.attribute.clone()))
        .collect();
    assert_eq!(
        marked,
        [("doenet-w0203", None), ("doenet-i0027", None)],
        "{:?}",
        doc.diagnostics()
    );
}

/// A copy of a select that writes a count of its own picks as many, and
/// one that writes none picks as many as its referent: a copy picking one
/// of a select of several is a math (REFERENCES-2.2, #3893).
#[test]
fn a_copy_of_a_select_picks_as_many_as_it_writes_or_its_referent() {
    let doc = load(
        r#"<select name="s" numToSelect="2"><option><math>1</math></option><option><math>1</math></option><option><math>1</math></option></select><select name="t" copy="$s" numToSelect="1"/><math name="m" extend="$t"/><p name="p">$t</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "m"), "1");
    assert_eq!(text(&doc, "p"), "1");
    let doc = load(
        r#"<select name="s"><option><math>1</math></option><option><math>1</math></option></select><select name="t" copy="$s" numToSelect="2"/><select name="u" copy="$t"/><p name="p">$u</p>"#,
    )
    .unwrap();
    // Two picks, joined with no separator in this text.
    assert_eq!(text(&doc, "p"), "11");
}

/// An option that is a group of one, beside options of its component's
/// type, stands for that component in a whole pick, whichever is drawn
/// (CHOICES-1.5, #3668). One that writes a `hide` is refused, as the hide
/// would be lost.
#[test]
fn a_group_of_one_is_picked_as_its_component() {
    let src = r#"<math name="m">3</math><group name="g"><math>4</math></group>
<select name="s"><option>$m</option><option>$g</option><option><group>$m</group></option></select>
<p name="p">$s</p><math name="t" simplify>$s+1</math>"#;
    let mut seen = std::collections::HashSet::new();
    for seed in 0..20 {
        let doc = load_seeded(src, seed);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let shown = text(&doc, "p");
        let more: f64 = text(&doc, "t").parse().unwrap();
        assert_eq!(shown.parse::<f64>().unwrap() + 1.0, more, "seed {seed}");
        seen.insert(shown);
    }
    assert_eq!(seen.len(), 2);
    let (_, e) = load_error(
        r#"<select name="s"><option><group hide><math>3</math></group></option><option><math>3</math></option></select><math>$s</math>"#,
    );
    assert!(e.contains("names a whole pick"), "{e}");
}

/// A bare reference to a select of one shows its pick whole, whatever it
/// holds: several components, text beside one, a paragraph, components of
/// different types, a hidden group (#3015).
#[test]
fn a_bare_reference_shows_the_whole_pick() {
    for options in [
        "<option><math>1</math> z</option><option>w <math>2</math></option>",
        "<option><group><math>1</math> z</group></option><option><math>2</math></option>",
        "<option><math>1</math> and <text>t</text></option><option><text>u</text></option>",
        "<option><p>a</p></option><option><p>b</p></option>",
        "<option><math>1</math></option><option><text>u</text></option>",
        "<option><group hide><math>1</math></group></option><option><math>2</math></option>",
        "<option>$g</option><option><math>2</math></option>",
    ] {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..12 {
            let doc = load_seeded(
                &format!(
                    r#"<setup><group name="g"><math>8</math> y</group></setup><section name="a"><select name="s">{options}</select></section><section name="b">$s</section><section name="c"><group>$s</group></section>"#
                ),
                seed,
            );
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            let shown = text(&doc, "a");
            assert_eq!(text(&doc, "b"), shown, "{options}, seed {seed}");
            assert_eq!(text(&doc, "c"), shown, "{options}, seed {seed}");
            seen.insert(shown);
        }
        assert_eq!(seen.len(), 2, "{options}");
    }
}

/// A choice shown again shows what its source drew, in a select or a
/// sampler inside a branch, or in a repeat there, too (CHOICES-1.1,
/// #3015).
#[test]
fn a_choice_shown_again_draws_nothing_anew() {
    let select = r#"<select type="number">1 2 3 4 5 6 7 8 9 10 11 12</select>"#;
    let sampler = r#"<selectFromSequence from="1" to="1000"/>"#;
    for held in [
        select.to_string(),
        sampler.to_string(),
        format!("<select><option>{select} y</option></select>"),
        format!(r#"<repeat for="1 2">{sampler}</repeat>"#),
    ] {
        for choice in [
            format!(r#"<select name="s"><option>{held} z</option></select>"#),
            format!(
                r#"<conditionalContent name="s"><case condition="true">{held} z</case></conditionalContent>"#
            ),
        ] {
            for seed in 0..6 {
                let doc = load_seeded(
                    &format!(r#"<p name="a">{choice}</p><p name="b">$s</p>"#),
                    seed,
                );
                assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
                assert_eq!(text(&doc, "b"), text(&doc, "a"), "{choice}, seed {seed}");
            }
        }
    }
}

/// An input in a pick of a select of several shown again is the pick's own
/// (ADR 0140): typed in one, the other follows.
#[test]
fn an_input_in_a_pick_of_several_shown_again_is_one_input() {
    for seed in 0..3 {
        let mut doc = load_seeded(
            r#"<select name="s" numToSelect="2"><option><mathInput name="m" prefill="a"/></option><option><mathInput name="m" prefill="b"/></option><option><mathInput name="m" prefill="c"/></option></select>
<select name="s2" extend="$s"/><p name="p">$s[1].m $s[2].m</p><p name="q">$s2[1].m $s2[2].m</p>"#,
            seed,
        );
        assert_eq!(text(&doc, "p"), text(&doc, "q"));
        type_into(&mut doc, "s2[2].m", "x");
        assert!(text(&doc, "p").ends_with('x'), "{}", text(&doc, "p"));
        assert_eq!(text(&doc, "p"), text(&doc, "q"));
        type_into(&mut doc, "s[1].m", "y");
        assert_eq!(text(&doc, "p"), "y x");
        assert_eq!(text(&doc, "p"), text(&doc, "q"));
    }
}

/// A property after a conditional is the shown component's, whatever its
/// type (LISTS-2.4, #4514): a warning where some case's lacks it, a blank
/// while that case shows, and nothing said where every one has it.
#[test]
fn a_property_after_a_conditional_is_the_shown_components() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput>
<conditionalContent name="cc"><case condition="$b"><math>(5,6)</math></case><else><text>hi</text></else></conditionalContent>
<group name="g">$cc</group><p name="p">$cc.x|$cc.value|$g.x</p><math name="m">$cc.x+1</math><point name="Q" x="$cc.x" y="3"/><p name="q">$Q</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿|hi|＿");
    assert_eq!(text(&doc, "q"), "(＿, 3)");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "5|(5, 6)|5");
    assert_eq!(text(&doc, "q"), "(5, 3)");
    assert_eq!(codes_of(&doc), ["doenet-w0192"; 4]);

    let doc = load(
        r#"<select name="s"><option><point>(1,2)</point></option><option><vector>(1,4)</vector></option></select><p name="p">$s.x</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1");
    assert!(codes_of(&doc).is_empty());
}

/// The name a property's elements carry hides none an author writes: `$x`
/// in a case is the `x` around it.
#[test]
fn a_property_read_after_a_conditional_hides_no_name_in_its_cases() {
    let doc = load(
        r#"<math name="x">7</math><conditionalContent name="cc"><case condition="true"><point>($x,2)</point></case><else><text>$x</text></else></conditionalContent><p name="p">$cc.x $cc.y</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "7 2");
}

/// A number in one case beside a tag of nothing in the other is read as a
/// number, not as a math's handle.
#[test]
fn a_number_beside_an_extend_of_nothing_is_read_as_a_number() {
    let doc = load(
        r#"<conditionalContent name="cc"><case condition="true"><math name="h">5</math></case><else><math name="h" extend="$nn"/></else></conditionalContent><point name="Q" x="$cc.h" y="3"/><p name="q">$Q</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), "(5, 3)");
}

/// A select with no options reports its own error, and what reads it
/// nothing more, through groups too (DIAGNOSTICS-2.4, #3903).
#[test]
fn a_reference_into_a_select_of_no_options_reports_nothing_more() {
    let doc = load(
        r#"<select name="s"/><group name="g">$s</group><group name="h">$g</group><p name="p">$s[1]|$g[1]|$h[1]|<math extend="$g[1]"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿|＿|＿|＿");
    assert_eq!(codes_of(&doc).len(), 1);
}

/// A property no branch gives leaves nothing of its reading behind, where a
/// branch holds an extend whose content was copied on the way.
#[test]
fn a_property_read_after_a_branch_holding_an_extend_leaves_the_document_whole() {
    let doc = load(
        r#"<setup><list name="ml">1 2</list><conditionalContent name="cc"><case condition="true"><group extend="$ml"/></case></conditionalContent></setup><p name="p">$cc.x</p><p name="q">after</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), "after");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.message.contains("suppressAnswerSubmitButtons"))
    );
}

/// A name after a select in each case, whose types differ, is reported once,
/// at the tag that reads it, which is a blank.
#[test]
fn a_name_after_a_select_in_each_case_is_reported_where_it_is_read() {
    let doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><select name="s"><option><math name="x">1</math></option><option><text name="x">t</text></option></select><conditionalContent><case condition="$b"><select name="t" copy="$s"/></case><else><select name="t" copy="$s"/></else></conditionalContent><p name="p">|<math extend="$t.x"/>|</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "|＿|");
    assert_eq!(codes_of(&doc).len(), 1);
}

/// A choice shown again shows the choices its branches name, followed, and
/// one that holds itself, straight or through another, is refused (#3015).
#[test]
fn a_choice_shown_again_shows_the_choices_it_names() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>B</label></booleanInput><setup><conditionalContent name="c"><case condition="$b">yes <math>x</math></case><else>no</else></conditionalContent><conditionalContent name="d"><case condition="$b">1 $c</case><else>2 $c</else></conditionalContent><select name="s"><option>s $d <math>y</math></option></select></setup><p name="p">$d</p><p name="q">$s</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!((&*text(&doc, "p"), &*text(&doc, "q")), ("2 no", "s 2 no y"));
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(
        (&*text(&doc, "p"), &*text(&doc, "q")),
        ("1 yes x", "s 1 yes x y")
    );
    for src in [
        r#"<conditionalContent name="a"><case condition="true">a $a</case></conditionalContent><p>$a</p>"#,
        r#"<conditionalContent name="a"><case condition="true">a $b</case></conditionalContent><conditionalContent name="b"><case condition="true">b $a</case></conditionalContent><p>$a</p>"#,
        r#"<select name="a"><option>a <math>1</math> $a</option></select><p>$a</p>"#,
    ] {
        load_error(src);
    }
}

/// The errors of `doc`, each with what it is about.
fn error_texts(doc: &Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect()
}

/// An index after a one-pick select, a conditional or a group of one of
/// them reads into the one component it shows, written there or named by a
/// reference, a setup beside it aside (LISTS-2.4, CHOICES-1.8, #4584).
#[test]
fn an_index_after_what_stands_for_one_component_reads_into_it() {
    const HELD: &str = r#"<setup><list name="nl" type="math">a b c</list><repeat name="rp" for="1 2" valueName="w"><math>$w</math></repeat></setup>"#;
    for (src, want) in [
        (
            r#"<select name="s"><option><list extend="$nl"/></option></select><p name="p">$s[1]$s[2]</p>"#,
            "ab",
        ),
        (
            r#"<select name="s"><option>$nl</option></select><p name="p">$s[1]$s[2]</p>"#,
            "ab",
        ),
        (
            r#"<select name="s"><option>$rp</option></select><p name="p">$s[1]$s[2]</p>"#,
            "12",
        ),
        (
            r#"<select name="s"><option>$nl<setup><number>5</number></setup></option></select><p name="p">$s[2]</p>"#,
            "b",
        ),
        (
            r#"<conditionalContent name="g"><case condition="true">$nl</case></conditionalContent><p name="p">$g[2]</p>"#,
            "b",
        ),
        (
            r#"<conditionalContent name="cc"><case condition="true"><math>(4,5)</math></case></conditionalContent><group name="x">$cc</group><group name="g">$x</group><select name="s"><option>$x</option></select><p name="p">$g[1]$s[2]</p>"#,
            "45",
        ),
        (
            r#"<repeatForSequence name="r" length="2">$nl</repeatForSequence><p name="p">$r[1][1]$r[2][3]</p>"#,
            "ac",
        ),
    ] {
        let doc = load(&format!("{HELD}{src}")).unwrap();
        assert_eq!(text(&doc, "p"), want, "{src}");
        assert!(
            error_texts(&doc).is_empty(),
            "{src}: {:?}",
            error_texts(&doc)
        );
    }
    // It follows the case shown.
    let mut doc = load(&format!(
        r#"{HELD}<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">$nl</case><else><list type="math">x y z</list></else></conditionalContent><p name="p">$cc[2]</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "y");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "b");
}

/// An index past an end the DoenetML fixes, or into a scalar, in what a
/// one-pick select or a conditional of one case shows, is one error, at
/// the reference (DIAGNOSTICS-2.7, #4584).
#[test]
fn an_index_past_what_a_choice_shows_is_an_error() {
    for (src, written) in [
        (
            r#"<setup><list name="nl" type="math">a b c</list></setup><select name="s"><option>$nl</option></select><p name="p">$s[4]</p>"#,
            "$s[4]",
        ),
        (
            r#"<setup><list name="nl" type="math">a b c</list></setup><conditionalContent name="g"><case condition="true">$nl</case></conditionalContent><p name="p">$g[5]</p>"#,
            "$g[5]",
        ),
        (
            r#"<select name="s"><option><math>x</math></option><option><math>y</math></option></select><p name="p">$s[1]</p>"#,
            "$s[1]",
        ),
        (
            r#"<repeat name="r" for="a b" valueName="v"><text>$v</text></repeat><p name="p">$r[1][2]</p>"#,
            "$r[1][2]",
        ),
    ] {
        let doc = load(src).unwrap();
        // A blank, or no text where the reference is an error box.
        assert!(["\u{ff3f}", ""].contains(&&*text(&doc, "p")), "{src}");
        let errors = error_texts(&doc);
        assert_eq!(errors.len(), 1, "{src}: {errors:?}");
        assert!(errors[0].contains(written), "{src}: {errors:?}");
    }
}

/// No boolean is made from a number, a math or a point a path reaches: an
/// error at the tag (REFERENCES-2.2, #4584).
#[test]
fn a_boolean_from_an_entry_or_a_coordinate_is_an_error() {
    for made in ["$cc[1]", "$m[1]", "$P.x", "$P.coords"] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent><math name="m">(1,2)</math><point name="P">(1,2)</point><p><boolean extend="{made}"/></p>"#
        ))
        .unwrap();
        let errors = error_texts(&doc);
        assert_eq!(errors.len(), 1, "{made}: {errors:?}");
        assert!(
            errors[0].contains(&format!("\"{made}\"")) && errors[0].contains("is not a <boolean>"),
            "{made}: {errors:?}"
        );
    }
}

/// An index into a conditional whose cases hold lists of other lengths
/// reads the entry of the list shown, whichever case is longer, and a
/// blank past its end: a list's cells sit where its length puts them
/// (#4584).
#[test]
fn an_index_into_lists_of_other_lengths_reads_the_one_shown() {
    for (short, long, want) in [
        (
            "<list>1 2</list>",
            "<list>3 4 5</list>",
            ["3|4|5", "1|2|\u{ff3f}"],
        ),
        (
            r#"<list type="math">a b</list>"#,
            r#"<list type="math">x y z</list>"#,
            ["x|y|z", "a|b|\u{ff3f}"],
        ),
        (
            "<sort>2 1</sort>",
            "<sort>5 4 3</sort>",
            ["3|4|5", "1|2|\u{ff3f}"],
        ),
        ("$l", "$k", ["3|4|5", "1|2|\u{ff3f}"]),
    ] {
        for swapped in [false, true] {
            let (first, last) = if swapped {
                (long, short)
            } else {
                (short, long)
            };
            let mut doc = load(&format!(
                r#"<setup><list name="l">1 2</list><list name="k">3 4 5</list></setup><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">{first}</case><else>{last}</else></conditionalContent><p name="p">$cc[1]|$cc[2]|$cc[3]</p>"#
            ))
            .unwrap();
            assert_eq!(
                text(&doc, "p"),
                want[usize::from(swapped)],
                "{first} {last}"
            );
            set(&mut doc, "b", "value", 1.0);
            assert_eq!(
                text(&doc, "p"),
                want[usize::from(!swapped)],
                "{first} {last}"
            );
        }
    }
}

/// A reference past a fixed end is one error, though its tag's children
/// are read more than once (DIAGNOSTICS-1.2, #4584).
#[test]
fn an_index_past_a_fixed_end_is_reported_once() {
    let doc = load(
        r#"<setup><sequence name="s" from="1" to="3"/><vector name="v" tail="(1,1)" head="(4,5)"/></setup>
           <p>$s[7].value.latex|$v.xs[3].text</p>"#,
    )
    .unwrap();
    let past = doc
        .diagnostics()
        .iter()
        .filter(|d| d.message.contains("$s[7]"))
        .count();
    assert_eq!(past, 1);
}

/// A copy of an iteration that holds a repeat makes that repeat again, its
/// names read in the iteration it is written in, before the place of the
/// copy, and an index after the copy is an index of it (REFERENCES-1.10,
/// LISTS-2.4, #3811).
#[test]
fn a_copy_of_an_iteration_holding_a_repeat_reads_the_iterations_names() {
    const NESTED: &str = r#"<repeat name="r" for="1 2" valueName="v"><repeat name="i" for="7 8" valueName="w"><math>$v+$w</math></repeat></repeat>"#;
    for (copy, want) in [
        (r#"<group extend="$r[2]"/>"#, "2 + 7, 2 + 8"),
        (r#"<group copy="$r[1]"/>"#, "1 + 7, 1 + 8"),
        (r#"<repeat copy="$r[2].i"/>"#, "2 + 7, 2 + 8"),
        (
            r#"<repeat copy="$r[2].i"/>;<repeat copy="$r[1].i"/>"#,
            "2 + 7, 2 + 8;1 + 7, 1 + 8",
        ),
        (
            r#"<group name="g" copy="$r[2]"/>;$g;$g[2]"#,
            "2 + 7, 2 + 8;2 + 7, 2 + 8;2 + 8",
        ),
    ] {
        // A `v` where the copy stands is another.
        let doc = load(&format!(
            r#"{NESTED}<section><setup><math name="v">z</math></setup><p name="p">{copy}</p></section>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), want, "{copy}");
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind != cells_core::DiagnosticKind::Error),
            "{copy}: {:?}",
            doc.diagnostics()
        );
    }
    // An attribute's name, following what the reader enters.
    let mut doc = load(
        r#"<numberInput name="n" value="2"/><repeat name="r" for="$n 1" valueName="v"><repeatForSequence length="$v" valueName="w"><math>$v+$w</math></repeatForSequence></repeat><p name="p"><group copy="$r[1]"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2 + 1, 2 + 2");
    set(&mut doc, "n", "value", 3.0);
    assert_eq!(text(&doc, "p"), "3 + 1, 3 + 2, 3 + 3");
}

/// An index into a group or a select made from a one-pick select reads
/// what the pick holds, a reference there too, and one past its fixed end
/// is an error (CHOICES-1.8, DIAGNOSTICS-2.7, #3811).
#[test]
fn an_index_into_a_copy_of_a_one_pick_select_reads_what_it_picks() {
    for options in [
        "<option><list>1 2 3</list></option>",
        "<option>$l</option>",
        "<option>$l</option><option>$l</option>",
    ] {
        for tag in ["group", "select"] {
            let doc = load(&format!(
                r#"<setup><list name="l">1 2 3</list></setup><select name="s">{options}</select><{tag} name="g" extend="$s"/><p name="p">$g[2]</p><p>$g[4]</p>"#
            ))
            .unwrap();
            assert_eq!(text(&doc, "p"), "2", "{tag} {options}");
            let errors: Vec<_> = doc
                .diagnostics()
                .iter()
                .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                .collect();
            assert_eq!(errors.len(), 1, "{tag} {options}: {errors:?}");
            assert!(errors[0].message.contains("$g[4]"), "{errors:?}");
        }
    }
}

/// A copy of a repeat in a case or an option is made in a copy of the
/// conditional or select too, and one that fails there is one error.
#[test]
fn a_copy_of_a_repeat_in_a_branch_is_in_a_copy_of_its_choice() {
    let rest = r#"<repeat name="r" for="7 8" valueName="w"><math>$w</math></repeat><repeatForSequence name="q" length="2" valueName="w"><math>$w</math></repeatForSequence><math name="m">1</math>"#;
    for (copy, want) in [
        (r#"<repeat extend="$r"/>"#, "7, 8"),
        (r#"<repeat copy="$r"/>"#, "7, 8"),
        (r#"<repeatForSequence extend="$q"/>"#, "1, 2"),
    ] {
        for (tag, choice) in [
            (
                "conditionalContent",
                format!(
                    r#"<conditionalContent name="c"><case condition="false"><math>a</math></case><else>{copy}</else></conditionalContent>"#
                ),
            ),
            (
                "group",
                format!(r#"<select name="c"><option>{copy}</option></select>"#),
            ),
        ] {
            let doc = load(&format!(
                r#"{rest}{choice}<p name="p">$c;<{tag} extend="$c"/></p>"#
            ))
            .unwrap();
            assert_eq!(text(&doc, "p"), format!("{want};{want}"), "{choice}");
        }
    }
    let doc = load(&format!(
        r#"{rest}<conditionalContent name="c"><else><repeat extend="$m"/></else></conditionalContent><p>$c</p>"#
    ))
    .unwrap();
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .count();
    assert_eq!(errors, 1, "{:?}", doc.diagnostics());
}

/// What a copy of a choice writes inside comes after its source's
/// (COPIES-1.10): options to pick from, cases to show, through a copy of
/// the copy and a container shown again or copied.
#[test]
fn a_copy_of_a_choice_adds_its_own_branches() {
    let sorted = |s: &str| {
        let mut c: Vec<char> = s.chars().filter(|c| c.is_alphabetic()).collect();
        c.sort_unstable();
        c.into_iter().collect::<String>()
    };
    for seed in 0..4 {
        let doc = load_seeded(
            r#"<group name="g"><p name="p"><select name="s"><option><text>a</text></option></select></p><p name="q"><select name="t" copy="$s" numToSelect="2"><option><text>b</text></option></select></p><p name="r"><select name="u" copy="$t" numToSelect="3"><option><text>c</text></option></select></p></group>
<group name="h" extend="$g"/><group name="k" copy="$g"/>"#,
            seed,
        );
        assert_eq!(sorted(&text(&doc, "q")), "ab");
        assert_eq!(sorted(&text(&doc, "r")), "abc");
        assert_eq!(text(&doc, "h.r"), text(&doc, "r"));
        assert_eq!(sorted(&text(&doc, "k.r")), "abc");
        assert!(codes_of(&doc).is_empty(), "{:?}", codes_of(&doc));
    }
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="c" condition="$b">yes</conditionalContent><p name="p"><conditionalContent name="d" copy="$c"><else>no</else></conditionalContent></p><p name="q"><conditionalContent extend="$d"/></p>"#,
    )
    .unwrap();
    assert_eq!((&*text(&doc, "p"), &*text(&doc, "q")), ("no", "no"));
    set(&mut doc, "b", "value", 1.0);
    assert_eq!((&*text(&doc, "p"), &*text(&doc, "q")), ("yes", "yes"));
}

/// An extend of a choice is the same choice again: what would choose
/// otherwise is an error at it (REFERENCES-1.9).
#[test]
fn an_extend_of_a_choice_cannot_change_what_it_chooses() {
    for (extend, code) in [
        (
            r#"<select extend="$s"><option><text>b</text></option></select>"#,
            "doenet-e0057",
        ),
        (r#"<select extend="$s" numToSelect="1"/>"#, "doenet-e0056"),
        (
            r#"<conditionalContent extend="$c"><else>no</else></conditionalContent>"#,
            "doenet-e0057",
        ),
        (
            r#"<conditionalContent extend="$c" condition="true"/>"#,
            "doenet-e0056",
        ),
        (r#"<select extend="$s" hide/>"#, ""),
    ] {
        let doc = load(&format!(
            r#"<select name="s"><option><text>a</text></option></select><conditionalContent name="c" condition="false">yes</conditionalContent><p>{extend}</p>"#
        ))
        .unwrap();
        let want: Vec<&str> = Some(code).filter(|c| !c.is_empty()).into_iter().collect();
        assert_eq!(codes_of(&doc), want, "{extend}");
    }
}

/// A choice in a copied select's option that extends another is still that
/// one; the copy's count is its own, not the inner select's.
#[test]
fn a_choice_inside_a_copied_option_is_read_as_written() {
    let doc = load(
        r#"<select name="s"><option><conditionalContent extend="$c"/></option></select><conditionalContent name="c" condition="true"><text>hi</text></conditionalContent><p name="p"><select copy="$s"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "hi");
}

/// A pick of a bare text or a math, read whole by a `<text>`, is an error
/// at the text.
#[test]
fn a_pick_of_text_or_a_math_read_by_a_text_is_an_error() {
    let doc = load(
        r#"<select name="s"><option>x</option><option><math>4</math></option></select><text name="t">$s</text>"#,
    )
    .unwrap();
    assert_eq!(codes_of(&doc), ["cells-unsupported"]);
}

/// A copy of a copy is written with what each wrote: the condition the
/// first gave, the content each joined to the one case (COPIES-1.12), a
/// count that is no literal.
#[test]
fn a_copy_of_a_copied_choice_keeps_what_the_first_wrote() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="c" condition="$b">yes</conditionalContent>
<conditionalContent name="d" copy="$c" condition="true"><text>more</text></conditionalContent>
<p name="p"><conditionalContent name="e" copy="$d"/></p><p name="q"><conditionalContent copy="$e"><text>still</text></conditionalContent></p><p name="r"><conditionalContent extend="$d"/></p>
<p name="u"><conditionalContent copy="$c" condition="false"><else>no</else></conditionalContent></p>"#,
    )
    .unwrap();
    for on in [0.0, 1.0] {
        set(&mut doc, "b", "value", on);
        assert_eq!(text(&doc, "p"), "yesmore");
        assert_eq!(text(&doc, "q"), "yesmorestill");
        assert_eq!(text(&doc, "r"), "yesmore");
        assert_eq!(text(&doc, "u"), "no");
    }
    assert!(codes_of(&doc).is_empty(), "{:?}", codes_of(&doc));

    let doc = load(
        r#"<integer name="n">2</integer><select name="s" numToSelect="$n"><option><text>a</text></option><option><text>b</text></option></select><select name="t" copy="$s"/><p name="p"><select copy="$t"/></p><p name="q"><select extend="$t"/></p>"#,
    )
    .unwrap();
    for name in ["p", "q"] {
        let shown = text(&doc, name);
        assert!(
            shown.contains('a') && shown.contains('b'),
            "{name}: {shown}"
        );
    }
}

/// A condition beside cases is ignored, with a warning at it, written on
/// the conditional or on a copy of one written with cases
/// (conditionalContent.condition-with-cases, COPIES-1.12).
#[test]
fn a_condition_beside_cases_is_ignored_with_a_warning() {
    let doc = load(
        r#"<p name="p"><conditionalContent name="c" condition="false"><case condition="true">A</case></conditionalContent></p><p name="q"><conditionalContent copy="$c"/></p>"#,
    )
    .unwrap();
    assert_eq!((&*text(&doc, "p"), &*text(&doc, "q")), ("A", "A"));
    assert_eq!(codes_of(&doc), ["doenet-w0079"]);
    let doc = load(
        r#"<conditionalContent name="c"><case condition="true">A</case></conditionalContent><p name="q"><conditionalContent copy="$c" condition="false"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), "A");
    assert_eq!(codes_of(&doc), ["doenet-w0079"]);
}

/// A copied feedback takes the condition written on it (COPIES-1.12).
#[test]
fn a_copy_of_a_feedback_takes_the_condition_it_writes() {
    let doc = load(
        r#"<feedback name="f" condition="true"><p>fb</p></feedback><section name="q"><feedback copy="$f" condition="false"/></section><section name="r"><feedback copy="$f"/></section>"#,
    )
    .unwrap();
    assert!(!text(&doc, "q").contains("fb"));
    assert!(text(&doc, "r").contains("fb"));
    assert!(codes_of(&doc).is_empty(), "{:?}", codes_of(&doc));
}

/// An index after a group whose one component is a reference in error, or
/// on a cycle, is a blank: the error is where that reference is written
/// (DIAGNOSTICS-2.4, NAMES-1.7, #4584).
#[test]
fn an_index_through_a_reference_in_error_reports_nothing_more() {
    for (held, want) in [
        (r#"<group name="g">$nothere</group>"#, 1),
        (r#"<select name="g"><option>$nothere</option></select>"#, 1),
        (r#"<group name="g">$g[1]</group>"#, 1),
        (
            r#"<group name="g">$b[1]</group><group name="b">$g[1]</group>"#,
            2,
        ),
    ] {
        for doc in [
            format!(r#"{held}<p name="p">[$g[1]]</p>"#),
            format!(r#"<p name="p">[$g[1]]</p>{held}"#),
        ] {
            let d = load(&doc).unwrap();
            assert_eq!(text(&d, "p"), "[＿]", "{doc}");
            let errors = d
                .diagnostics()
                .iter()
                .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                .count();
            assert_eq!(errors, want, "{doc}: {:?}", d.diagnostics());
        }
    }
}

/// A name that is a repeat of several components in one case and a select
/// of maths in another is the every-branch error at an index after it, on a
/// tag too, which is made with the blank (CHOICES-1.5, #4594).
#[test]
fn an_index_into_items_of_several_in_one_case_is_the_every_branch_error() {
    for at in [r#"$cc.x[1]"#, r#"<math extend="$cc.x[1]"/>"#] {
        let doc = load(&format!(
            r#"<conditionalContent name="cc"><case condition="true"><repeat name="x" for="1 2" valueName="v"><math>$v</math><text>a</text></repeat></case><else><select name="x" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></else></conditionalContent><p>{at}</p>"#
        ))
        .unwrap();
        let codes: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        assert_eq!(codes, ["doenet-e0094"], "{at}");
    }
}

/// A group made from a conditional shows its case, and content written in
/// the group comes after it, for a select's pick too (COPIES-1.10).
#[test]
fn a_group_made_from_a_choice_shows_it_and_its_own_content() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><math name="x">6</math></case><else><math name="x">7</math></else></conditionalContent>
<p name="p"><group extend="$cc"/></p>
<p name="q"><group name="g" extend="$cc"><text name="y">more</text></group>|$g.x|$g.y|<group extend="$g"/>|<group copy="$g"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "7");
    assert_eq!(text(&doc, "q"), "7more|7|more|7more|7more");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "6");
    assert_eq!(text(&doc, "q"), "6more|6|more|6more|6more");
    assert!(codes_of(&doc).is_empty(), "{:?}", codes_of(&doc));
    let doc = load(
        r#"<select name="s"><option><math>6</math></option></select><p name="p"><group extend="$s"><text>more</text></group>|<group copy="$s"><text>more</text></group></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "6more|6more");
}

/// A math made from a conditional is the component its case shows, beside
/// a setup too, and is missing, with an info at it, while none is
/// (VALUES-1.2).
#[test]
fn a_math_made_from_a_conditional_with_no_else() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><setup><number name="n">3</number></setup><math>x+$n</math></case></conditionalContent><p name="p">|<math extend="$cc"/>|</p>"#,
    )
    .unwrap();
    assert_eq!(codes_of(&doc), ["doenet-i0055"]);
    assert_eq!(text(&doc, "p"), "|\u{ff3f}|");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "|x + 3|");
}

/// A group copied from a conditional holds the case shown when it was
/// made, and so does a group made from that one or a copy of a container
/// holding it (COPIES-1.1); its own `hide` hides it.
#[test]
fn a_group_copied_from_a_conditional_holds_its_case() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b">yes</case><else>no</else></conditionalContent>
<p name="p"><group copy="$cc" name="g"/>|<group copyWithState="$cc"/>|<group extend="$g"/>|<group copy="$g"/>|<group copy="$cc"><text>more</text></group>|<group copy="$cc" hide/></p>
<p name="q"><group extend="$cc" name="h"/>|<group extend="$h"/>|<conditionalContent copy="$cc"/></p>
<section name="n"><group copy="$cc"/></section><section name="m" extend="$n"/>"#,
    )
    .unwrap();
    for (on, live) in [(0.0, "no"), (1.0, "yes"), (0.0, "no")] {
        set(&mut doc, "b", "value", on);
        assert_eq!(text(&doc, "p"), "no|no|no|no|nomore|");
        assert_eq!(text(&doc, "q"), format!("{live}|{live}|{live}"));
        assert_eq!((&*text(&doc, "n"), &*text(&doc, "m")), ("no", "no"));
    }
    assert!(codes_of(&doc).is_empty(), "{:?}", codes_of(&doc));
}

/// A group made from a conditional shows its case, as the conditional does,
/// by name and by index, in a copy of the group and in a case of another
/// conditional too (REFERENCES-2.2, #3811).
#[test]
fn a_group_made_from_a_conditional_shows_its_case() {
    let cc = r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list name="x">1 2</list></case><else><list name="x">3 4 5</list></else></conditionalContent>"#;
    for (rest, before, after) in [
        (
            r#"<p name="p"><group name="g" extend="$cc"/>;<group extend="$g"/>;$g;$g[2]</p>"#,
            "3, 4, 5;3, 4, 5;3, 4, 5;4",
            "1, 2;1, 2;1, 2;2",
        ),
        (
            r#"<conditionalContent name="dd"><else><group extend="$cc"/></else></conditionalContent><p name="p">$dd</p>"#,
            "3, 4, 5",
            "1, 2",
        ),
        (
            r#"<conditionalContent name="dd"><else><conditionalContent extend="$cc"/></else></conditionalContent><p name="p">$dd</p>"#,
            "3, 4, 5",
            "1, 2",
        ),
        (
            r#"<p name="p"><group extend="$e"/>;<conditionalContent extend="$e"/></p><conditionalContent name="e"><else>$cc|$r|$h</else></conditionalContent><repeat name="r" for="7 8" valueName="v"><math>$v</math></repeat><group name="h"><math>6</math></group>"#,
            "3, 4, 5|7, 8|6;3, 4, 5|7, 8|6",
            "1, 2|7, 8|6;1, 2|7, 8|6",
        ),
    ] {
        let mut doc = load(&format!("{cc}{rest}")).unwrap();
        assert_eq!(text(&doc, "p"), before, "{rest}");
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind != cells_core::DiagnosticKind::Error),
            "{rest}: {:?}",
            doc.diagnostics()
        );
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), after, "{rest}");
    }
}

/// A conditional or a select copied into itself, alone or through another,
/// is an error at each copy, and the rest shows (NAMES-1.7).
#[test]
fn a_choice_copied_into_itself_is_a_cycle() {
    for (tag, branch) in [("conditionalContent", "else"), ("select", "option")] {
        for made in [tag, "group"] {
            let one = format!(
                r#"<{tag} name="c"><{branch}>a<{made} extend="$c"/></{branch}></{tag}><p name="p">$c</p>"#
            );
            let two = format!(
                r#"<{tag} name="c"><{branch}>a<{made} extend="$d"/><{made} extend="$d"/></{branch}></{tag}><{tag} name="d"><{branch}>b<{made} extend="$c"/><{made} extend="$c"/></{branch}></{tag}><p name="p">$c</p>"#
            );
            for (doc, errors) in [(one, 1), (two, 4)] {
                let d = load(&doc).unwrap();
                assert!(text(&d, "p").starts_with('a'), "{doc}");
                let codes: Vec<_> = d
                    .diagnostics()
                    .iter()
                    .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                    .map(|d| d.code)
                    .collect();
                assert_eq!(codes, vec!["doenet-e0005"; errors], "{doc}");
            }
        }
    }
}

/// Lists of different lengths named alike in the cases are the shown one by
/// that name in a copy of the conditional too.
#[test]
fn lists_of_different_lengths_in_an_extended_conditional_follow_the_case() {
    for tag in ["conditionalContent", "group"] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list name="x">1 2</list></case><else><list name="x">3 4 5</list></else></conditionalContent><{tag} name="d" extend="$cc"/><{tag} name="k" extend="$d"/><p name="p">$d.x|$k.x</p>"#
        ))
        .unwrap();
        assert_eq!(told(&doc), Vec::<String>::new(), "{tag}");
        assert_eq!(text(&doc, "p"), "3, 4, 5|3, 4, 5", "{tag}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "1, 2|1, 2", "{tag}");
    }
}

/// A copy of a group made from a conditional, or of one made from that,
/// holds the case shown when it was made too (#3841).
#[test]
fn a_group_copied_through_a_group_of_a_conditional_is_not_linked() {
    for of in ["$cc", "$g", "$h"] {
        for copy in ["copy", "copyWithState"] {
            let mut doc = load(&format!(
                r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><math>1</math></case><else><math>2</math></else></conditionalContent><group name="g" extend="$cc"/><group name="h" extend="$g"/><p name="p"><group {copy}="{of}"/></p>"#
            ))
            .unwrap();
            set(&mut doc, "b", "value", 1.0);
            assert_eq!(text(&doc, "p"), "2", "{copy} {of}");
            assert!(
                codes_of(&doc).is_empty(),
                "{copy} {of}: {:?}",
                codes_of(&doc)
            );
        }
    }
}

/// An input in a conditional is read by name, though another conditional's
/// case holds that conditional again.
#[test]
fn an_input_of_a_conditional_shown_again_in_a_case_is_read() {
    for made in ["conditionalContent", "group"] {
        let mut doc = load(&format!(
            r#"<conditionalContent name="cc"><else><mathInput name="mi" prefill="2"/></else></conditionalContent><conditionalContent name="dd"><else><{made} name="ee" extend="$cc"/></else></conditionalContent><p name="p">$cc.mi $dd.ee.mi</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "2 2", "{made}");
        type_into(&mut doc, "cc.mi", "5");
        assert_eq!(text(&doc, "p"), "5 5", "{made}");
    }
}

/// A value copied from what a conditional's cases name or hold is made of
/// the case shown when it is made, and an input so copied keeps its own
/// state (COPIES-1.1); an extend follows the case.
#[test]
fn a_value_copied_from_a_case_holds_it() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent>
<p name="p"><math copy="$cc.x"/>|<math name="w" copyWithState="$cc.x"/>|<math copy="$cc"/>|<text copy="$cc"/>|$w.value|<math extend="$w"/>|<math extend="$cc.x"/></p>
<conditionalContent name="ci"><case condition="$b"><mathInput name="x" prefill="1"><label>x</label></mathInput></case><else><mathInput name="x" prefill="2"><label>x</label></mathInput></else></conditionalContent>
<mathInput name="k" copy="$ci.x"/><p name="q">$k.value $ci.x.value</p>
<conditionalContent name="cl"><case condition="$b"><list name="l">1 2</list></case><else><list name="l">3 4</list></else></conditionalContent><p name="r"><list copy="$cl.l"/></p>
<conditionalContent name="cp"><case condition="$b"><point name="P">(1,2)</point></case><else><point name="P">(3,4)</point></else></conditionalContent><point name="Q" copy="$cp.P"/><p name="s">$Q.x</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2|2|2|2|2|2|2");
    assert_eq!(text(&doc, "q"), "2 2");
    type_into(&mut doc, "k", "7");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "2|2|2|2|2|2|1");
    assert_eq!(text(&doc, "q"), "7 1");
    assert_eq!(text(&doc, "r"), "3, 4");
    assert_eq!(text(&doc, "s"), "3");
    assert!(codes_of(&doc).is_empty(), "{:?}", codes_of(&doc));
}

/// What is copied whole from a hidden conditional is hidden with it, as an
/// extend is; what is copied from a name in it is shown (INHERITANCE-2.4).
#[test]
fn a_copy_of_a_hidden_conditional_is_hidden_with_it() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc" hide="$b"><case condition="true"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent>
<p name="p"><math copy="$cc"/>|<math copy="$cc.x"/>|<math extend="$cc"/>|<math extend="$cc.x"/>|<group copy="$cc"/>|<conditionalContent copy="$cc"/>|<math copyWithState="$cc"/>|<math copy="$cc" hide="false"/></p>"#,
    )
    .unwrap();
    for (on, shown) in [
        (0.0, "1|1|1|1|1|1|1|1"),
        (1.0, "|1||1||||1"),
        (0.0, "1|1|1|1|1|1|1|1"),
    ] {
        set(&mut doc, "b", "value", on);
        assert_eq!(text(&doc, "p"), shown);
    }
}

/// A setup beside the one component of an option, a case or a group is no
/// component of it (LISTS-2.4): among a list's items, the wrapper is that
/// component.
#[test]
fn a_setup_in_a_wrapper_among_a_lists_items_is_no_item() {
    let one = r#"<math name="e">1</math><setup><number name="k">3</number></setup>"#;
    for wrapper in [
        format!("<select><option>{one}</option></select>"),
        format!("<conditionalContent><else>{one}</else></conditionalContent>"),
        format!("<group>{one}</group>"),
    ] {
        let doc = load(&format!(
            r#"<list name="l">{wrapper} <math>2</math></list><p name="p">$l;$l[1];$l.numItems;$e</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "1, 2;1;2;1", "{wrapper}");
        assert_eq!(
            doc.diagnostics().len(),
            0,
            "{wrapper}: {:?}",
            doc.diagnostics()
        );
    }
}

/// A literal index past what every case holds, or below 1, is an error at
/// the reference (DIAGNOSTICS-2.7), in a copy of the conditional as in the
/// conditional itself.
#[test]
fn an_index_past_every_case_is_an_error_through_copies_too() {
    let repeat = |of: &str| format!(r#"<repeat for="{of}" valueName="v"><math>$v</math></repeat>"#);
    for (first, second, k) in [
        (
            "<list>1 2</list>".to_string(),
            "<list>3 4 5</list>".into(),
            4,
        ),
        (
            "<math>(1,2)</math>".into(),
            "<math>(3,4,5)</math>".into(),
            4,
        ),
        ("<math>1</math>".into(), "<math>2</math>".into(), 1),
        (repeat("1 2"), repeat("3 4 5"), 4),
        (repeat("1 2"), repeat("3 4 5"), 0),
    ] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">{first}</case><else>{second}</else></conditionalContent><conditionalContent name="d" extend="$cc"/><conditionalContent name="e" extend="$d"/><group name="g" extend="$e"/><p name="p">$cc[{k}]|$d[{k}]|$e[{k}]|$g[{k}]</p>"#
        ))
        .unwrap();
        assert_eq!(
            text(&doc, "p"),
            "\u{ff3f}|\u{ff3f}|\u{ff3f}|\u{ff3f}",
            "{second} {k}"
        );
        let errors: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .collect();
        assert_eq!(errors.len(), 4, "{second} {k}: {errors:?}");
    }
}

/// An index some case has is that case's entry while it shows, whichever
/// case is written first, and however each writes its entries.
#[test]
fn an_index_one_case_has_is_its_entry_whichever_is_first() {
    let doc_of = |first: &str, second: &str| {
        load(&format!(
            r#"<booleanInput name="b"/><setup><math name="m">(7,8,9)</math></setup><conditionalContent name="cc"><case condition="$b"><math name="x">{first}</math></case><else><math name="x">{second}</math></else></conditionalContent><p name="p">$cc[3];$cc.x[3];$cc.x.value[3];$cc[1]</p>"#
        ))
        .unwrap()
    };
    for (first, second, before, after) in [
        ("(1,2)", "(3,4,5)", "5;5;5;3", "_;_;_;1"),
        ("(3,4,5)", "(1,2)", "_;_;_;1", "5;5;5;3"),
        ("(1,2)", "$m", "9;9;9;7", "_;_;_;1"),
    ] {
        let mut doc = doc_of(first, second);
        assert_eq!(
            doc.diagnostics()
                .iter()
                .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                .count(),
            0,
            "{first} {second}"
        );
        assert_eq!(
            text(&doc, "p"),
            before.replace('_', "\u{ff3f}"),
            "{first} {second}"
        );
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(
            text(&doc, "p"),
            after.replace('_', "\u{ff3f}"),
            "{first} {second}"
        );
    }
}

/// A list joins the list a choice in it shows, named or written, entry by
/// entry (LISTS-2.4, #4531), by the case shown.
#[test]
fn a_list_joins_the_list_a_choice_shows() {
    let mut doc = load(
        r#"<booleanInput name="b"/>
<select name="s"><option><list>1 2 3</list></option></select>
<conditionalContent name="cc"><case condition="$b"><list>1 2 3</list></case><else><list>4 5 6</list></else></conditionalContent>
<p name="p1"><list name="u">$s 9</list>|$u[4]|$u.numItems</p>
<p name="p2"><list><select><option><list>1 2 3</list></option></select> 9</list></p>
<p name="p3"><list name="w">$cc 9</list>|$w[2]|$w.numItems</p>
<p name="p4"><mean>$s</mean>|<max>$cc 2</max>|<sort>$s 0</sort></p>"#,
    )
    .unwrap();
    assert!(codes_of(&doc).is_empty(), "{:?}", codes_of(&doc));
    assert_eq!(text(&doc, "p1"), "1, 2, 3, 9|9|4");
    assert_eq!(text(&doc, "p2"), "1, 2, 3, 9");
    assert_eq!(text(&doc, "p3"), "4, 5, 6, 9|5|4");
    assert_eq!(text(&doc, "p4"), "2|6|0, 1, 2, 3");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p3"), "1, 2, 3, 9|2|4");
    assert_eq!(text(&doc, "p4"), "2|3|0, 1, 2, 3");
}

/// One whose cases hold lists of different lengths is as many items as the
/// shown one has (LISTS-2.4, #4273).
#[test]
fn a_choice_of_lists_of_different_lengths_is_the_shown_ones_items() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list>1 2 3</list></case><else><list>4 5</list></else></conditionalContent><p name="p"><list name="w">$cc 9</list>|$w.numItems</p>"#,
    )
    .unwrap();
    assert!(codes_of(&doc).is_empty(), "{:?}", codes_of(&doc));
    assert_eq!(text(&doc, "p"), "4, 5, 9|3");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1, 2, 3, 9|4");
}

/// A select of several written in a list gives its picks, as one named
/// there does; picks that are lists are an error at it (LISTS-2.11).
#[test]
fn a_select_of_several_written_in_a_list_gives_its_picks() {
    let doc = load(
        r#"<p name="p"><list name="w"><select numToSelect="2"><option><number>1</number></option><option><number>1</number></option></select> 9</list>|$w[2]|$w.numItems</p>"#,
    )
    .unwrap();
    assert!(codes_of(&doc).is_empty(), "{:?}", codes_of(&doc));
    assert_eq!(text(&doc, "p"), "1, 1, 9|1|3");
    let doc = load(
        r#"<list><select numToSelect="2"><option><list>1 2</list></option><option><list>1 2</list></option></select> 9</list>"#,
    )
    .unwrap();
    assert_eq!(codes_of(&doc), ["cells-list-of-lists"]);
}

#[test]
fn an_index_into_a_collection_every_case_has_reads_the_shown_cases_item_anywhere() {
    let errors = |doc: &Document| {
        doc.diagnostics()
            .iter()
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .count()
    };
    let cases = |a: &str, b: &str| {
        format!(
            r#"<mathInput name="k" prefill="1"/><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v">{a}</repeat></case><else><repeat name="x" for="3 4 5" valueName="v">{b}</repeat></else></conditionalContent>"#
        )
    };
    let maths = cases("<math>$v</math>", "<math>$v</math>");
    // A tag made from it, math written around it, a property and a name
    // after it, and past what one case has (#4584, ADR 0143).
    let mut doc = load(&format!(
        r#"{maths}<p name="p"><math extend="$cc.x[1]"/>;<math>$cc.x[2]+1</math>;$cc.x[2].value;$cc.x[1].v;<math extend="$cc[2]"/>;<math extend="$cc.x[3]"/></p>"#
    ))
    .unwrap();
    assert_eq!(errors(&doc), 0);
    assert_eq!(text(&doc, "p"), "3;4 + 1;4;3;4;5");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1;2 + 1;2;1;2;\u{ff3f}");
    // By a cell, from an iteration too.
    let mut doc = load(&format!(
        r#"{maths}<p name="p">$cc.x[$k];<math extend="$cc.x[$k]"/>;<repeat for="7 8" valueName="w"><math>$cc.x[$k+1]+$w</math></repeat></p>"#
    ))
    .unwrap();
    assert_eq!(errors(&doc), 0);
    assert_eq!(text(&doc, "p"), "3;3;4 + 7, 4 + 8");
    type_into(&mut doc, "k", "2");
    assert_eq!(text(&doc, "p"), "4;4;5 + 7, 5 + 8");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "2;2;\u{ff3f} + 7, \u{ff3f} + 8");
    // Points, a coordinate after the index.
    let points = cases("<point>($v,1)</point>", "<point>($v,2)</point>");
    let mut doc = load(&format!(
        r#"{points}<graph><point name="P" extend="$cc.x[2]"/></graph><p name="p">$P;$cc.x[2].x</p>"#
    ))
    .unwrap();
    assert_eq!(errors(&doc), 0);
    assert_eq!(text(&doc, "p"), "(4, 2);4");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "(2, 1);2");
}

#[test]
fn a_component_a_cell_picks_in_each_case_is_refused_where_it_is_read() {
    // Refused at the reference: it was a panic, or a blank with no message.
    let paragraphs = r#"<repeat name="x" for="1 2" valueName="v"><p>$v</p></repeat>"#;
    let select = r#"<select name="x" numToSelect="2"><option><math>5</math></option><option><math>5</math></option></select>"#;
    for (held, read) in [
        (paragraphs, r#"$cc.x[$k]"#),
        (paragraphs, r#"<p extend="$cc.x[$k]"/>"#),
        (select, r#"<p>$cc.x[$k]</p>"#),
    ] {
        let doc = load(&format!(
            r#"<mathInput name="k" prefill="1"/><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">{held}</case><else>{held}</else></conditionalContent><section>{read}</section><p name="after">seen</p>"#
        ))
        .unwrap();
        assert_eq!(
            doc.diagnostics()
                .iter()
                .filter(|d| d.code == "cells-unsupported")
                .count(),
            1,
            "{read}"
        );
        assert_eq!(text(&doc, "after"), "seen");
    }
}

#[test]
fn a_conditional_is_the_one_value_its_cases_show_however_they_hold_it() {
    // A conditional, a one-pick select, a group, and references to them, in
    // the cases (CHOICES-1.8, #3015).
    let cond = |name: &str, a: &str, b: &str| {
        format!(
            r#"<conditionalContent name="{name}"><case condition="$b">{a}</case><else>{b}</else></conditionalContent>"#
        )
    };
    let select = |k: u32| format!("<select><option><math>{k}</math></option></select>");
    let group = |k: u32| format!("<group><math>{k}</math></group>");
    let nested = |x: u32, y: u32| {
        cond(
            "inner",
            &format!("<math>{x}</math>"),
            &format!("<math>{y}</math>"),
        )
        .replace(" name=\"inner\"", "")
    };
    let through = format!(
        r#"<group name="g2"><math>7</math></group>{}{}"#,
        cond("g1", "$g2", "$g2"),
        cond("cc", "$g1", "$g1")
    );
    for (setup, off, on) in [
        (cond("cc", "<math>1</math>", "<math>4</math>"), 4, 1),
        (cond("cc", &nested(1, 2), &nested(3, 4)), 4, 1),
        (cond("cc", &nested(1, 2), "<math>4</math>"), 4, 1),
        (cond("cc", &select(1), &select(4)), 4, 1),
        (cond("cc", &group(1), &group(4)), 4, 1),
        (through, 7, 7),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><setup>{setup}</setup><p name="p"><math>$cc+1</math>|$cc|<math extend="$cc"/>|<number>$cc</number>|<boolean>$cc = {off}</boolean></p>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind != cells_core::DiagnosticKind::Error),
            "{setup}"
        );
        assert_eq!(
            text(&doc, "p"),
            format!("{off} + 1|{off}|{off}|{off}|true"),
            "{setup}"
        );
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(
            text(&doc, "p"),
            format!("{on} + 1|{on}|{on}|{on}|{}", on == off),
            "{setup}"
        );
    }
    // With no else, nothing while no case is shown; a boolean is never
    // blank (VALUES-1.3).
    let mut doc = load(
        r#"<booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><math>3</math></case></conditionalContent><conditionalContent name="cb"><case condition="$b"><boolean>true</boolean></case></conditionalContent></setup><p name="p"><number>$cc</number>|<boolean>$cb</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "\u{ff3f}|false");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "3|true");
}

#[test]
fn a_group_named_after_an_index_in_each_case_is_copied_as_the_shown_cases() {
    let mut doc = load(
        r#"<booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="1 2"><group name="m"><math>x</math></group></repeat></case><else><repeat name="r" for="1 2"><group name="m"><math>y</math></group></repeat></else></conditionalContent></setup><p name="p"><group extend="$cc.r[1].m"/>|<math>$cc.r[2].m+1</math></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "y|y + 1");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "x|x + 1");
}

#[test]
fn an_index_after_a_conditional_named_in_each_option_is_the_every_branch_error() {
    // The conditionals differ from option to option, or one holds several
    // in a case (CHOICES-1.8): the error is the index's, bare and on a tag.
    let cond = |a: &str, b: &str| {
        format!(
            r#"<option><conditionalContent name="cc"><case condition="$b">{a}</case><else>{b}</else></conditionalContent></option>"#
        )
    };
    let maths = cond("<math>1</math>", "<math>2</math>");
    let texts = cond("<text>a</text>", "<text>b</text>");
    let several = cond("<math>1</math><math>2</math>", "<math>3</math>");
    for (options, says) in [
        (format!("{maths}{texts}"), "in one option of `s`"),
        (format!("{several}{several}"), "case 1 holds several"),
    ] {
        for read in ["$s.cc[1]", r#"<math extend="$s.cc[1]"/>"#] {
            let doc = load(&format!(
                r#"<booleanInput name="b"/><select name="s">{options}</select><p>{read}</p>"#
            ))
            .unwrap();
            let errors: Vec<_> = doc
                .diagnostics()
                .iter()
                .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                .collect();
            assert_eq!(errors.len(), 1, "{read}: {errors:?}");
            assert_eq!(errors[0].code, "doenet-e0095", "{read}");
            assert!(errors[0].message.contains(says), "{}", errors[0].message);
        }
    }
}

#[test]
fn a_group_in_a_case_made_from_an_iteration_holding_a_repeat_does_not_fail_the_document() {
    // A copy of it is a copy of a repeat written in the source (#3811).
    let doc = load(
        r#"<booleanInput name="b"/><repeat name="r" for="1 2" valueName="v"><repeatForSequence length="2"><math>x</math></repeatForSequence></repeat>
        <conditionalContent name="cc"><case condition="$b"><group name="x"><math>a</math><math>b</math></group></case><else><group name="x" extend="$r[1]"/></else></conditionalContent>
        <group name="g" extend="$cc.x"/><p name="p">[$g[2]]</p><p name="q">fine</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "[\u{ff3f}]");
    assert_eq!(text(&doc, "q"), "fine");
}

/// The codes of `doc`'s errors and warnings.
fn told(doc: &Document) -> Vec<&'static str> {
    doc.diagnostics()
        .iter()
        .filter(|d| {
            matches!(
                d.kind,
                cells_core::DiagnosticKind::Error | cells_core::DiagnosticKind::Warning
            )
        })
        .map(|d| d.code)
        .collect()
}

#[test]
fn a_group_of_one_repeat_named_in_each_case_is_that_repeat() {
    // LISTS-2.4: written in the case, made from an iteration, or around
    // the conditional.
    let group = |w: &str| {
        format!(
            r#"<group name="x"><repeat for="{w}" valueName="w"><math>$w</math></repeat></group>"#
        )
    };
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">{}</case><else>{}</else></conditionalContent>
        <p name="p">$cc.x[2] <math>$cc.x[1]+1</math> <math extend="$cc.x[2]"/> [<group name="g" extend="$cc.x"/>] $g[2]</p>"#,
        group("7 8"),
        group("1 2 3")
    ))
    .unwrap();
    assert_eq!(told(&doc), [""; 0]);
    assert_eq!(text(&doc, "p"), "2 1 + 1 2 [1, 2, 3] 2");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "8 7 + 1 8 [7, 8] 8");

    let mut doc = load(
        r#"<booleanInput name="b"/><repeat name="r" for="5 2" valueName="v"><repeatForSequence length="2" valueName="w"><math>$v$w</math></repeatForSequence></repeat>
        <conditionalContent name="cc"><case condition="$b"><group name="x" extend="$r[2]"/></case><else><group name="x" extend="$r[1]"/></else></conditionalContent>
        <p name="p">$cc.x[2] [<group extend="$cc.x"/>] [<group copy="$cc.x"/>]</p>"#,
    )
    .unwrap();
    assert_eq!(told(&doc), [""; 0]);
    assert_eq!(text(&doc, "p"), "5 * 2 [5 * 1, 5 * 2] [5 * 1, 5 * 2]");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "2 * 2 [2 * 1, 2 * 2] [5 * 1, 5 * 2]");

    let mut doc = load(
        r#"<booleanInput name="b"/><group name="g"><conditionalContent><case condition="$b"><repeat for="7 8" valueName="w"><math>$w</math></repeat></case><else><repeat for="1 2 3" valueName="w"><math>$w</math></repeat></else></conditionalContent></group><p name="p">$g[2] <math>$g[2]+1</math></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2 2 + 1");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "8 8 + 1");
}

#[test]
fn a_group_of_several_beside_a_group_of_one_repeat_is_the_every_branch_error() {
    let several = r#"<group name="x"><math>a</math><math>b</math></group>"#;
    let one = r#"<group name="x"><repeat for="1 2"><math>c</math></repeat></group>"#;
    for (a, b) in [(several, one), (one, several)] {
        for read in ["$cc.x[2]", r#"<group extend="$cc.x"/>"#, "$cc.x"] {
            let doc = load(&format!(
                r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">{a}</case><else>{b}</else></conditionalContent><p>{read}</p>"#
            ))
            .unwrap();
            assert_eq!(told(&doc), ["doenet-e0094"], "{read}: {a} {b}");
        }
    }
}

/// A group made from a group every case names holds what the case shown
/// names, by its names too, and a copy of it does (REFERENCES-2.2, #4596).
#[test]
fn a_group_made_from_a_group_named_in_every_case_follows_the_case() {
    for (one, two, first, second) in [
        // One value in each: read through the name.
        (
            r#"<math name="m">1</math>"#,
            r#"<math name="m">2</math>"#,
            "2|2|2|2",
            "1|1|2|1",
        ),
        // Several.
        (
            r#"<math name="m">1</math><text>u</text>"#,
            r#"<math name="m">2</math><text>v</text>"#,
            "2v|2v|2v|2",
            "1u|1u|2v|1",
        ),
        // A point, no value.
        (
            r#"<point name="m">(1,2)</point>"#,
            r#"<point name="m">(3,4)</point>"#,
            "(3, 4)|(3, 4)|(3, 4)|(3, 4)",
            "(1, 2)|(1, 2)|(3, 4)|(1, 2)",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="x">{one}</group></case><else><group name="x">{two}</group></else></conditionalContent>
            <p name="p"><group name="g" extend="$cc.x"/>|$g|<group copy="$x"/>|$g.m</p>"#
        ))
        .unwrap();
        let p = |doc: &Document| doc.rendered_text(doc.resolve_path("p").unwrap());
        assert_eq!(told(&doc), Vec::<String>::new());
        assert_eq!(p(&doc), first);
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(p(&doc), second);
        assert_eq!(reference::check(&doc), None);
    }
}

/// On a group's tag, a name the branches lack or give other types is the
/// every-branch error at the reference, and what reads into the group is
/// blank, with no error of its own (CHOICES-1.5, DIAGNOSTICS-2.4, #4596).
#[test]
fn a_group_made_from_a_name_the_cases_differ_on_is_the_every_branch_error() {
    for (other, code) in [
        (r#"<text name="x">t</text>"#, "doenet-e0094"),
        (r#"<math name="y">2</math>"#, "doenet-e0093"),
    ] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else>{other}</else></conditionalContent>
            <p name="p">[<group name="g" extend="$cc.x"/>|$g[2]|$g.m]</p>"#
        ))
        .unwrap();
        assert_eq!(told(&doc), [code]);
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            "[|\u{ff3f}|\u{ff3f}]"
        );
    }
}

/// An extend of a name in the cases shows by the display settings of the
/// case shown, with nothing else reading the name.
#[test]
fn an_extend_of_a_name_in_the_cases_shows_by_the_case_s_settings() {
    for ty in ["number", "math"] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent><case condition="$b"><{ty} name="x" displayDigits="2">1.23456</{ty}></case><else><{ty} name="x" displayDigits="4">1.23456</{ty}></else></conditionalContent><p name="p"><{ty} extend="$x"/></p>"#
        ))
        .unwrap();
        let p = |doc: &Document| doc.rendered_text(doc.resolve_path("p").unwrap());
        assert_eq!(p(&doc), "1.235");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(p(&doc), "1.2");
    }
}

/// A number's extend has its source's display settings where it writes
/// none, read by name too, of a name in the cases as of one written once;
/// one it writes is its own (INHERITANCE-1.8). In a list, the list's come
/// first (LISTS-1.5).
#[test]
fn an_extend_s_display_setting_read_by_name_is_its_source_s() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent><case condition="$b"><number name="x" displayDigits="2">1.23456</number></case><else><number name="x" displayDigits="4">1.23456</number></else></conditionalContent>
        <p name="p"><number extend="$x" name="y"/> $y.displayDigits <number extend="$y" name="z" displayDigits="5"/> $z.displayDigits</p>
        <number name="n" displayDigits="5">3.14159265</number><number extend="$n" name="m"/><p name="q">$m.displayDigits <list displayDigits="3"><number extend="$n"/><repeat for="1"><number extend="$n"/></repeat><number><number extend="$n"/></number></list></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1.235 4 1.2346 5");
    assert_eq!(text(&doc, "q"), "5 3.14, 3.14, 3.14");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1.2 2 1.2346 5");
    assert_eq!(reference::check(&doc), None);
}

/// What `p` shows as loaded, then with `b` checked, then with `d` too, the
/// same whether or not unread slots are pruned; and the codes at load.
fn through_two(body: &str) -> (Vec<String>, Vec<&'static str>) {
    let src = format!(r#"<booleanInput name="b"/><booleanInput name="d"/>{body}"#);
    let mut doc = load(&src).unwrap();
    let mut full = cells_core::testing::test_utils::load_unpruned(&src).unwrap();
    let p = doc.resolve_path("p").unwrap();
    let mut shown = vec![doc.rendered_text(p)];
    for name in ["b", "d"] {
        for doc in [&mut doc, &mut full] {
            set(doc, name, "value", 1.0);
        }
        let q = full.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), full.rendered_text(q), "{src}");
        shown.push(doc.rendered_text(p));
    }
    // Beside what an input with no label is told.
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    (shown, codes)
}

/// Conditional `dd` holding several components, `w` among them, in each
/// case of conditional `cc`.
const NESTED: &str = r#"<conditionalContent name="cc"><case condition="$b"><conditionalContent name="dd"><case condition="$d"><text>t</text><math name="w">x</math></case><else><text>t</text><math name="w">y</math></else></conditionalContent></case><else><conditionalContent name="dd" ><case condition="$d"><text>t</text><math name="w">z</math></case><else><text>t</text><math name="w">u</math></else></conditionalContent></else></conditionalContent>"#;

/// A name inside a conditional in a case of another, beside other content,
/// is reached through both, through the outer alone, and bare
/// (CHOICES-1.5).
#[test]
fn a_name_in_a_conditional_in_a_case_is_seen_outside_both() {
    let (shown, codes) = through_two(&format!(
        r#"{NESTED}<p name="p">$cc.dd.w|$dd.w|$cc.w|$w</p>"#
    ));
    assert_eq!(shown, ["u|u|u|u", "y|y|y|y", "x|x|x|x"]);
    assert_eq!(codes, [""; 0]);
    // Through a section or a repeat's iteration holding them, a property
    // after the name, and a section between the two.
    let (shown, codes) = through_two(&format!(
        r#"<section name="s">{NESTED}</section><repeat name="r" for="1 2" valueName="v">{NESTED}</repeat><p name="p">$s.cc.dd.w|$s.w|$r[2].cc.w|$r[1].w</p>"#
    ));
    assert_eq!(shown, ["u|u|u|u", "y|y|y|y", "x|x|x|x"]);
    assert_eq!(codes, [""; 0]);
    let (shown, codes) = through_two(
        r#"<conditionalContent name="cc" condition="$b"><section name="s"><conditionalContent condition="$d"><text>t</text><point name="w">(3,4)</point></conditionalContent></section></conditionalContent><p name="p">$cc.s.w.x|$s.w.y|$cc.w</p>"#,
    );
    assert_eq!(shown, ["＿|＿|＿", "＿|＿|＿", "3|4|(3, 4)"]);
    // With no `<else>`, each is a blank while no case is shown, as a
    // reader decides: an info at load at each (DIAGNOSTICS-2.9, #5180).
    assert_eq!(codes, ["doenet-i0055"; 3]);
}

/// A case of either conditional without the name, or giving it another
/// type, is an error at the reference, never an empty box (CHOICES-1.5);
/// one beside the outer conditional makes the bare name ambiguous.
#[test]
fn a_name_not_in_every_case_of_nested_conditionals_is_an_error() {
    let two = |inner: &str, other: &str, read: &str| {
        through_two(&format!(
            r#"<conditionalContent name="cc"><case condition="$b"><conditionalContent name="dd"><case condition="$d"><text>t</text><math name="w">x</math></case><else>{inner}</else></conditionalContent></case><else>{other}</else></conditionalContent><p name="p">{read}</p>"#
        ))
        .1
    };
    let w = r#"<text>t</text><math name="w">y</math>"#;
    assert_eq!(two("<text>t</text>", w, "$cc.w"), ["doenet-e0093"]);
    assert_eq!(two(w, "<text>t</text>", "$w"), ["doenet-e0093"]);
    assert_eq!(
        two(w, r#"<text name="w">t</text>"#, "$cc.w"),
        ["doenet-e0094"]
    );
    assert_eq!(two(w, w, "$cc.w"), [""; 0]);
    let (_, codes) = through_two(&format!(
        r#"<number name="w">4</number>{NESTED}<p name="p">$w</p>"#
    ));
    assert_eq!(codes, ["doenet-e0105"]);
    // A component there that is itself an error.
    let (_, codes) = through_two(
        r#"<conditionalContent name="cc" condition="$b"><conditionalContent name="dd"><case condition="$d"><text>t</text><point name="w">(1,2)</point></case><else><text>t</text><point name="w">(1,2)(3,4)</point></else></conditionalContent></conditionalContent><p name="p">$cc.w.x</p>"#,
    );
    assert_eq!(codes, ["cells-bad-math", "doenet-e0094"]);
}

/// A module extending one in a case holds its names, and a paragraph named
/// in a conditional of a copied module, or of an iteration, is shown.
#[test]
fn a_copy_of_a_container_with_a_conditional_keeps_its_names() {
    for tag in ["module", "section", "group"] {
        let (shown, codes) = through_two(&format!(
            r#"<conditionalContent name="m" condition="true"><{tag} name="ga"><text name="t">a</text>{NESTED}</{tag}></conditionalContent><{tag} name="g2" extend="$m.ga"/><p name="p">$m.ga.cc.w|$g2.cc.w|$g2.t|$t</p>"#
        ));
        assert_eq!(shown, ["u|u|a|a", "y|y|a|a", "x|x|a|a"], "{tag}");
        assert_eq!(codes, [""; 0], "{tag}");
    }
    let cc = r#"<conditionalContent name="cc"><case condition="$b"><p name="w">x</p></case><else><p name="w">y</p></else></conditionalContent>"#;
    let (shown, codes) = through_two(&format!(
        r#"<module name="m">{cc}</module><module name="m2" extend="$m"/><repeat name="r" for="1 2">{cc}</repeat><section name="p">$m2.cc.w$r[1].cc.w</section>"#
    ));
    assert_eq!(shown, ["yy", "xx", "xx"]);
    assert_eq!(codes, [""; 0]);
}

/// What a reader types through a select of several options lands on the
/// pick, whichever option it is (INTERACTION-1.7).
#[test]
fn a_write_through_a_select_lands_on_whichever_option_is_picked() {
    let src = r#"<select name="s"><option><math name="m">a</math></option><option><math name="m">b</math></option></select>
<p name="p">$s</p><mathInput name="i">$s</mathInput><mathInput name="j">$s.m</mathInput>"#;
    let mut picked = std::collections::BTreeSet::new();
    for seed in 0..8 {
        let mut doc = load_seeded(src, seed);
        picked.insert(text(&doc, "p"));
        type_into(&mut doc, "i", "x");
        assert_eq!(text(&doc, "p"), "x", "seed {seed}");
        type_into(&mut doc, "j", "y");
        assert_eq!(text(&doc, "p"), "y", "seed {seed}");
    }
    assert_eq!(picked.len(), 2, "both options are picked by some seed");
}

/// A list input bound to a select of one, or to a list holding one, writes
/// the list it picks whole, any count (ACTIONS-1.4, #4531).
#[test]
fn a_list_input_writes_the_list_a_select_picks_whole() {
    let options = r#"<option><list type="math">1 2</list></option><option><list type="math">1 2</list></option>"#;
    for src in [
        format!(
            r#"<select name="s">{options}</select><mathInput list name="i">$s</mathInput><p name="p">$s</p>"#
        ),
        format!(
            r#"<select name="s">{options}</select><list name="w">$s</list><mathInput list name="i">$w</mathInput><p name="p">$w</p>"#
        ),
        format!(
            r#"<list name="w"><select>{options}</select></list><mathInput list name="i">$w</mathInput><p name="p">$w</p>"#
        ),
    ] {
        for seed in 0..4 {
            let mut doc = load_seeded(&src, seed);
            assert_eq!(text(&doc, "p"), "1, 2", "{src}");
            for typed in ["5, 6, 7", "8"] {
                type_into(&mut doc, "i", typed);
                assert_eq!(text(&doc, "p"), typed, "seed {seed}: {src}");
            }
        }
    }
}

/// Where something reads the select's entries in a way a list written whole
/// has none for, they stay written one by one (#4531).
#[test]
fn a_select_whose_entries_are_ordered_keeps_them() {
    let doc = load(
        r#"<select name="s"><option><list type="math">1 2</list></option></select>
<mathInput list name="i">$s</mathInput><indexOf name="x" target="2">$s</indexOf><p name="p">$x</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2");
}

/// A list whose only content is a list an input writes has that list's
/// items, not one (LISTS-2.4).
#[test]
fn a_list_of_one_written_list_counts_its_items() {
    let mut doc = load(
        r#"<list name="w"><list name="e" type="math">1 2</list></list><mathInput list name="i">$w</mathInput>
<p name="p">$w.numItems|$w[2]|<mean>$w 7</mean></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p").split('|').next(), Some("2"));
    assert_eq!(text(&doc, "p").split('|').nth(1), Some("2"));
    type_into(&mut doc, "i", "4, 5, 6");
    assert_eq!(text(&doc, "p"), "3|5|5.5");
}

/// A list of texts an input writes is drawn by a bare reference, and read
/// by a list of another type as its items (REFERENCES-2.2).
#[test]
fn a_list_of_texts_written_whole_is_read_and_drawn() {
    let mut doc = load(
        r#"<list name="u" type="text">a b</list><mathInput list name="i">$u</mathInput>
<p name="p">$u|<list name="w" type="math">$u</list>|$w.numItems</p>
<list name="m" type="math">1 2</list><mathInput list name="j">$m</mathInput>
<p name="q"><list name="v" type="text">$m</list>|$v|$v.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "a, b|a, b|2");
    assert_eq!(text(&doc, "q"), "1, 2|1, 2|2");
    type_into(&mut doc, "i", "c, d, e");
    type_into(&mut doc, "j", "3");
    assert_eq!(text(&doc, "p"), "c, d, e|c, d, e|3");
    assert_eq!(text(&doc, "q"), "3|3|1");
}

/// A list made from, or holding, a collection that every case names is
/// that of the case shown, of its length, whatever collection each names,
/// loaded pruned as the viewer loads it or not (LISTS-1.8, ADR 0143,
/// #3840).
#[test]
fn a_list_of_a_collection_the_cases_name_follows_the_case() {
    use cells_core::testing::test_utils::load_unpruned;
    let maths =
        |of: &str| format!(r#"<repeat name="x" for="{of}" valueName="v"><math>$v</math></repeat>"#);
    let select = r#"<select name="x" numToSelect="2"><option><math>1</math></option><option><math>1</math></option></select>"#;
    let texts = r#"<repeat name="x" for="1 2" valueName="v"><text>t$v</text></repeat>"#;
    for (shown, other, before, after) in [
        (maths("1 2"), maths("4 5 6"), "4, 5, 6|3|6", "1, 2|2|＿"),
        (select.into(), maths("4 5 6"), "4, 5, 6|3|6", "1, 1|2|＿"),
        (
            select.into(),
            r#"<list name="x">7 8 9</list>"#.into(),
            "7, 8, 9|3|9",
            "1, 1|2|＿",
        ),
        (
            texts.into(),
            r#"<list type="text" name="x">a b c</list>"#.into(),
            "a, b, c|3|c",
            "t1, t2|2|＿",
        ),
    ] {
        let src = format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">{shown}</case><else>{other}</else></conditionalContent>
<list name="l" extend="$cc.x"/><p name="p">$l|$l.numItems|$l[3]</p><p name="q"><list>$cc.x</list></p>"#
        );
        for mut doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            let items = |s: &str| s.split('|').next().unwrap().to_string();
            assert_eq!(text(&doc, "p"), before, "{src}");
            assert_eq!(text(&doc, "q"), items(before), "{src}");
            set(&mut doc, "b", "value", 1.0);
            assert_eq!(text(&doc, "p"), after, "{src}");
            assert_eq!(text(&doc, "q"), items(after), "{src}");
        }
    }
}

/// A list written whole among other items is its items there, of a count
/// its writes give, and a write of the joined list's count reaches each
/// (LISTS-2.4, ACTIONS-1.4).
#[test]
fn a_list_joins_the_list_an_input_writes() {
    let mut doc = load(
        r#"<list name="e" type="math">x y</list><mathInput list name="i">$e</mathInput><math name="m">z</math>
<p name="p"><list name="w" type="math">$e $m 5</list>|$w.numItems|$w[3]</p><mathInput list name="k">$w</mathInput>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "x, y, z, 5|4|z");
    type_into(&mut doc, "i", "a, b, c");
    assert_eq!(text(&doc, "p"), "a, b, c, z, 5|5|c");
    type_into(&mut doc, "k", "q, r, s, t, u");
    assert_eq!(text(&doc, "p"), "q, r, s, t, u|5|s");
    // Another count snaps back.
    type_into(&mut doc, "k", "q, r");
    assert_eq!(text(&doc, "p"), "q, r, s, t, u|5|s");
}

/// So of a list of texts, one of booleans, a repeat not last and a list
/// input.
#[test]
fn a_list_of_any_type_joins_what_holds_several() {
    let mut doc = load(
        r#"<list name="e" type="text">a c</list><mathInput list name="i">$e</mathInput>
<p name="p"><list name="w" type="text">$e d</list>|$w.numItems|$w[3]</p><mathInput list name="k">$w</mathInput>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "a, c, d|3|d");
    type_into(&mut doc, "i", "a, b, c");
    assert_eq!(text(&doc, "p"), "a, b, c, d|4|c");
    type_into(&mut doc, "k", "q, r, s, t");
    assert_eq!(text(&doc, "p"), "q, r, s, t|4|s");
    assert_eq!(text(&doc, "e"), "q, r, s");
    let doc = load(
        r#"<mathInput list name="i" prefill="x,y"/><repeat name="r" for="$i" valueName="v"><math>$v</math></repeat>
<p name="p"><list name="w" type="math">$r $i z</list>|$w.numItems|$w[5]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "x, y, x, y, z|5|z");
}

/// A list that is again one written whole outside the repeat it is in has
/// that list's count.
#[test]
fn a_list_in_an_iteration_is_the_list_written_whole_around_it() {
    let mut doc = load(
        r#"<list name="l" type="math">x y</list><mathInput list name="i">$l</mathInput>
<p name="p"><repeat name="q" for="1 2" valueName="v"><list name="w" type="math">$l</list>;$w.numItems;<list name="u" type="math">$v $l</list>;$u.numItems </repeat></p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p").split_whitespace().collect::<String>(),
        "x,y;2;1,x,y;3,x,y;2;2,x,y;3"
    );
    type_into(&mut doc, "i", "a");
    assert_eq!(
        text(&doc, "p").split_whitespace().collect::<String>(),
        "a;1;1,a;2,a;1;2,a;2"
    );
}

/// A value made by `extend` from a selection or a sample of one is what is
/// picked (CHOICES-1.8), as `<text>$r</text>` of it is: in an option, a
/// case and a copied container too, and a number of a math that is none is
/// no number.
#[test]
fn a_value_made_from_a_selection_of_one_is_its_pick() {
    let letter = r#"<selectFromSequence type="letters" name="r" from="a" to="t"/>"#;
    let doc = load(&format!(
        r#"<p name="k">{letter}|<text name="n" extend="$r"/>|<text>$r</text></p>
<p name="e" extend="$k"/><p name="c" copy="$k"/>
<select name="s"><option><p>{letter}<text name="t" extend="$r"/></p></option></select><p name="o">$s.r|$s.t|$s.t</p>
<selectRandomNumbers name="q" from="3" to="3"/><sampleRandomNumbers name="u" type="discreteUniform" from="4" to="4"/>
<p name="p"><number extend="$q"/>|<math extend="$q"/>|<text extend="$q"/>|<number extend="$u"/></p>
<selectFromSequence type="math" name="m" from="x" step="y" length="1"/>
<number name="v" extend="$m"/><number name="w">$m</number><p name="x"><math extend="$m"/></p>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for p in ["k", "e", "c", "o"] {
        let shown = text(&doc, p);
        let picks: Vec<&str> = shown.split('|').collect();
        assert!(picks.len() == 3 && picks[0].len() == 1, "{p}: {shown}");
        assert!(picks.iter().all(|x| *x == picks[0]), "{p}: {shown}");
    }
    assert_eq!(text(&doc, "p"), "3|3|3|4");
    assert_eq!(text(&doc, "x"), "x");
    assert!(v(&doc, "v", "value").is_nan() && v(&doc, "w", "value").is_nan());
}

/// A collect from a container a case names (`from="$c.g"`) gathers what it
/// holds while the case is shown, and nothing while it is not (#3840).
#[test]
fn a_collect_from_a_container_in_a_case_follows_the_case() {
    let mut doc = load(
        r#"<booleanInput name="bi"/><conditionalContent name="c" condition="$bi"><graph name="g"><point>(1,2)</point><point>(3,4)</point></graph></conditionalContent>
<p name="p"><collect from="$c.g" componentType="point" name="k"/> $k.numItems</p>"#,
    )
    .unwrap();
    // Beside the accessibility notes on the input and the graph, that it
    // finds no source while the case isn't shown.
    let said = doc.diagnostics();
    let codes: Vec<_> = (said.iter().map(|d| d.code))
        .filter(|code| !code.starts_with("doenet-a"))
        .collect();
    assert_eq!(codes, ["doenet-w0072"], "{said:?}");
    assert_eq!(text(&doc, "p").trim(), "0");
    for _ in 0..2 {
        set(&mut doc, "bi", "value", 1.0);
        assert_eq!(text(&doc, "p"), "(1, 2), (3, 4) 2");
        set(&mut doc, "bi", "value", 0.0);
        assert_eq!(text(&doc, "p").trim(), "0");
    }
}

/// A copy of what a conditional's cases hold, written in a case of another,
/// is made when that case is first shown, from the case its source shows
/// then, and holds it (COPIES-1.1, #3840): a container, a value and a group.
#[test]
fn a_copy_in_a_case_holds_the_case_shown_when_its_own_is_first_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"/><booleanInput name="d"/>
<conditionalContent name="cc"><case condition="$b"><p name="x">1</p></case><else><p name="x">2</p></else></conditionalContent>
<conditionalContent name="cv"><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent>
<p name="p"><conditionalContent condition="$d"><p copy="$cc.x"/>|<math copy="$cv.x"/>|<math copy="$cv"/>|<group copy="$cv"/></conditionalContent></p>"#,
    )
    .unwrap();
    set(&mut doc, "b", "value", 1.0);
    set(&mut doc, "d", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1|1|1|1");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(text(&doc, "p"), "1|1|1|1");
    set(&mut doc, "d", "value", 0.0);
    set(&mut doc, "d", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1|1|1|1");
}

/// A list with a `hide` or a display setting is written whole as one
/// without is (ACTIONS-1.4): a write of another count reaches it.
#[test]
fn a_list_with_a_hide_or_a_setting_takes_a_write_of_another_count() {
    for attrs in ["hide", r#"displayDecimals="1""#, r#"styleNumber="2""#] {
        let mut doc = load(&format!(
            r#"<list name="e" type="math" {attrs}>x y</list><mathInput list name="i">$e</mathInput><p name="p">$e.numItems</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "2", "{attrs}");
        type_into(&mut doc, "i", "a, b, c");
        assert_eq!(text(&doc, "p"), "3", "{attrs}");
    }
}

/// A list of numbers an input writes holds what its items evaluate to: a
/// sum and a max of it read numbers, and an entry with one that is no
/// number, or is blank, is refused whole (INTERACTION-1.1, INTERACTION-1.7).
#[test]
fn a_list_of_numbers_written_whole_holds_numbers() {
    let mut doc = load(
        r#"<list name="e" type="number">1+1 2+1</list><mathInput list name="i">$e</mathInput>
<p name="p"><sum>$e</sum>|<sum>$e 1</sum>|<max>$e</max>|<list name="w" type="number">$e 4+4</list>|<sum>$w</sum></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "5|6|3|2, 3, 8|13");
    type_into(&mut doc, "i", "1/2, 2+2, 3");
    assert_eq!(text(&doc, "p"), "7.5|8.5|4|0.5, 4, 3, 8|15.5");
    for refused in ["3, x", "3,,4"] {
        type_into(&mut doc, "i", refused);
        assert_eq!(text(&doc, "p"), "7.5|8.5|4|0.5, 4, 3, 8|15.5", "{refused}");
    }
}

/// The same edit into every form of a list of numbers an input shows is
/// refused whole, and one of numbers alone taken (INTERACTION-1.1).
#[test]
fn a_list_input_on_numbers_takes_no_part_of_an_entry() {
    for list in [
        r#"<numberList name="e">1 2</numberList>"#,
        r#"<list name="e" type="number">1 2</list>"#,
        r#"<number name="a">1</number><number name="b">2</number><list name="e">$a $b</list>"#,
        r#"<number name="a">1</number><number name="b">2</number><numberList name="e">$a $b</numberList>"#,
    ] {
        let mut doc = load(&format!(
            r#"{list}<mathInput list name="i">$e</mathInput><p name="p">$e</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "1, 2", "{list}");
        type_into(&mut doc, "i", "3, x");
        assert_eq!(text(&doc, "p"), "1, 2", "{list}");
        type_into(&mut doc, "i", "3, 4");
        assert_eq!(text(&doc, "p"), "3, 4", "{list}");
    }
}

/// A list named alone between commas in a new value is its items there, as
/// between spaces (LISTS-1.6, #4105), an empty list none.
#[test]
fn a_list_between_commas_in_a_new_value_is_its_items() {
    for (content, once, twice) in [("", "3", "3, 3"), ("5 6", "5, 6, 3", "5, 6, 3, 3")] {
        let mut doc = load(&format!(
            r#"<list name="l" type="number">{content}</list><updateValue name="u" target="$l" newValue="$l, 3"/><p name="p">$l</p>"#
        ))
        .unwrap();
        for shown in [once, twice] {
            let u = doc.resolve_path("u").unwrap();
            doc.act(u, "updateValue", &[]);
            assert_eq!(text(&doc, "p"), shown);
        }
    }
}

/// A copy of a list an input writes, of a select's option holding one or
/// of a list input is a list of its own (COPIES-1.1): it holds what its
/// source loads with, by its settings, and a write to one doesn't reach
/// the other, a reload included.
#[test]
fn a_copy_of_a_list_written_whole_is_on_its_own() {
    for (source, copy) in [
        (r#"<list name="w" type="math">x y</list>"#, "$w"),
        (r#"<list name="w" type="text">x y</list>"#, "$w"),
        (
            r#"<select name="w"><option><list name="q" type="math">x y</list></option><option><list name="q" type="math">x y</list></option></select>"#,
            "$w.q",
        ),
        (
            r#"<select name="w"><option><list name="q" type="math">x y</list></option></select>"#,
            "$w",
        ),
    ] {
        for attr in ["copy", "copyWithState"] {
            let mut doc = load(&format!(
                r#"{source}<mathInput list name="i">$w</mathInput><p name="p">$w.numItems</p>
<p name="shown"><list {attr}="{copy}" name="c"/>|$c.numItems</p>"#
            ))
            .unwrap();
            assert_eq!(text(&doc, "shown"), "x, y|2", "{attr} {source}");
            type_into(&mut doc, "i", "a, b, c");
            assert_eq!(text(&doc, "shown"), "x, y|2", "{attr} {source}");
        }
    }
    let mut doc = load(
        r#"<mathInput list name="m" prefill="x,y"/><p name="shown"><list copy="$m"/></p>
<list name="w" type="number" displayDigits="2">1.2345 2+1</list><mathInput list name="i">$w</mathInput>
<list copy="$w" name="c"/><mathInput list name="j">$c</mathInput><p name="p">$w|$c</p>"#,
    )
    .unwrap();
    type_into(&mut doc, "m", "a, b, c");
    assert_eq!(text(&doc, "shown"), "x, y");
    type_into(&mut doc, "j", "4.5678, 5, 6");
    assert_eq!(text(&doc, "p"), "1.2, 3|4.6, 5, 6");
}

/// A letter, a math or a number drawn with `fixed="false"` takes a write,
/// by an input bound to it or to a value made from it by `extend`
/// (INHERITANCE-2.3, #3861); a copy with state made after starts at what
/// was written (COPIES-1.2), a copy at the draw.
#[test]
fn a_value_drawn_and_not_fixed_takes_a_write() {
    let mut doc = load(
        r#"<booleanInput name="d"/>
<selectFromSequence name="b" type="letters" from="d" to="d" fixed="false"/><text extend="$b" name="b2"/>
<selectFromSequence name="m" type="math" from="x" step="y" length="1" fixed="false"/><math extend="$m" name="m2"/>
<selectFromSequence name="n" from="3" to="3" fixed="false"/><selectFromSequence name="f" type="letters" from="d" to="d"/>
<p name="p">$b $b2 $m $m2 $n $f</p>
<p name="q"><conditionalContent condition="$d"><selectFromSequence copyWithState="$b"/><selectFromSequence copyWithState="$m"/><selectFromSequence copyWithState="$n"/><selectFromSequence copy="$b"/><selectFromSequence copy="$m"/><selectFromSequence copy="$n"/></conditionalContent></p>
<textInput name="tb">$b</textInput><textInput name="tb2">$b2</textInput><mathInput name="tm">$m</mathInput><mathInput name="tm2">$m2</mathInput><mathInput name="tn">$n</mathInput><textInput name="tf">$f</textInput>"#,
    )
    .unwrap();
    let write = |doc: &mut Document, name: &str, s: &str| {
        let id = doc.typed_text(s);
        set(doc, name, "value", id);
    };
    write(&mut doc, "tb", "g");
    type_into(&mut doc, "tm", "z");
    type_into(&mut doc, "tn", "5");
    write(&mut doc, "tf", "g");
    assert_eq!(text(&doc, "p"), "g g z z 5 d");
    write(&mut doc, "tb2", "j");
    type_into(&mut doc, "tm2", "w");
    assert_eq!(text(&doc, "p"), "j j w w 5 d");
    set(&mut doc, "d", "value", 1.0);
    assert_eq!(text(&doc, "q"), "jw5dx3");
}

/// A `<setup>` among a select's options or a conditional's cases is none of
/// them, and what it holds is read by name, from the branches too; one among
/// the items of a list, or in a text, adds nothing to it (PLACEMENT-1.4,
/// #3899).
#[test]
fn a_setup_among_branches_or_items_is_none_of_them() {
    let src = r#"<select name="s"><setup><number name="n">5</number></setup><option><math>$n+1</math></option></select>
<conditionalContent name="c"><setup><number name="m">7</number></setup><case condition="false"><math>1</math></case><else><math>$m+1</math></else></conditionalContent>
<list name="l"><setup><math name="k">3</math></setup>$k 4 <select><setup><number name="h">1</number></setup><option><math>9</math></option></select></list>
<p name="p">$s|$n|$s.n|$c|$m|$l|$l.numItems|<text>a<setup><text name="b">q</text></setup>c$b</text></p>"#;
    let doc = load(src).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "5 + 1|5|5|7 + 1|7|3, 4, 9|3|acq"
    );
}

/// A child of a select that is no option does nothing, with a warning at
/// it; a reference to an option is an error, and no option (#3899).
#[test]
fn a_child_of_a_select_that_is_no_option_is_reported() {
    for (src, codes) in [
        (
            r#"<p name="p"><select><sort>3 1 2</sort><option><math>1</math></option></select></p>"#,
            vec!["doenet-w0107"],
        ),
        (
            r#"<select name="t"><option name="a"><math>x</math></option></select><p name="p"><select>$t.a<option><math>1</math></option></select></p>"#,
            vec!["doenet-w0104"],
        ),
        (
            r#"<select name="t"><setup><selectFromSequence name="q" from="1" to="9"/></setup><option><math>$q</math></option></select><p name="p"><math>1</math><select copy="$t"/></p>"#,
            vec!["cells-unsupported"],
        ),
    ] {
        let doc = load(src).unwrap();
        let found: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(found, codes, "{src}");
        assert!(
            doc.rendered_text(doc.resolve_path("p").unwrap())
                .contains('1'),
            "{src}"
        );
    }
}

/// A group or a conditional named inside a choice in another choice is read
/// as the one component it stands for, as the cases shown change (#3840).
#[test]
fn a_group_or_a_conditional_inside_two_choices_is_read_as_its_one() {
    let mut doc = load(
        r#"<booleanInput name="b"/><booleanInput name="d"/>
<conditionalContent name="o"><case condition="$b"><p>k</p><conditionalContent name="s"><case condition="$d"><group name="cc"><math>1</math></group></case><else><group name="cc"><math>2</math></group></else></conditionalContent></case><else><math name="cc">3</math></else></conditionalContent>
<select name="s2"><option><section name="s1"><select name="s"><option><p>a</p><conditionalContent name="cc"><case condition="$d"><math>x</math></case></conditionalContent></option></select></section></option></select>
<p name="p">$o.cc <math>$o.cc+1</math> $s2.s1.cc $s2.s1.s.cc</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3 3 + 1 ＿ ＿");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "2 2 + 1 ＿ ＿");
    set(&mut doc, "d", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1 1 + 1 x x");
}

/// A conditional named in an option is what its case shows, whole, in math
/// and in an extend, and a list there is as long as the one shown.
#[test]
fn a_conditional_in_an_option_follows_its_case() {
    let mut doc = load(
        r#"<booleanInput name="d"/>
<select name="s"><option><p>a</p><conditionalContent name="cc"><case condition="$d"><math>x</math></case><else><math>y</math></else></conditionalContent><conditionalContent name="l"><case condition="$d"><list type="number">1 2 3</list></case><else><list type="number">4</list></else></conditionalContent></option></select>
<p name="p">$s.cc <math>$s.cc+1</math> <math extend="$s.cc"/> $s.l</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "y y + 1 y 4");
    set(&mut doc, "d", "value", 1.0);
    assert_eq!(text(&doc, "p"), "x x + 1 x 1, 2, 3");
}

/// A property after an index past the end of what one case has is nothing
/// while that case shows, as the index alone is (#4584).
#[test]
fn a_property_past_the_end_of_one_case_is_blank_there() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/>
<graph><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="1 2" valueName="v"><point>($v,1)</point></repeat></case><else><repeat name="r" for="3" valueName="v"><point>($v,7)</point></repeat></else></conditionalContent></graph>
<p name="p">$cc.r[1].x|$cc.r[2].x</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1|2");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(text(&doc, "p"), "3|＿");
}

/// The condition of a conditional shown again names what it names where the
/// conditional is written (REFERENCES-1.9), and follows it.
#[test]
fn an_extend_of_a_conditional_shows_its_case() {
    let mut doc = load(
        r#"<section name="s"><mathInput name="x" prefill="5"><label>x</label></mathInput><conditionalContent name="c"><case condition="$x=5">y</case><else>n</else></conditionalContent></section>
        <number name="x">6</number>
        <p name="p">$s.c<conditionalContent extend="$s.c"/></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty());
    let shown = |doc: &Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(shown(&doc), "yy");
    type_into(&mut doc, "s.x", "6");
    assert_eq!(shown(&doc), "nn");
    type_into(&mut doc, "s.x", "5");
    assert_eq!(shown(&doc), "yy");
}

/// A list made from a name the cases declare holds the components of the
/// case shown: its count, its items and what each index reads follow (#3840).
#[test]
fn a_list_of_components_named_in_the_cases_follows_the_case() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/><number name="k">2</number>
<conditionalContent name="cc"><case condition="$b"><repeat name="r" for="1 2" valueName="v"><atom atomicNumber="$v"/></repeat></case><else><repeat name="r" for="3" valueName="v"><atom atomicNumber="$v"/></repeat></else></conditionalContent>
<list name="l" extend="$cc.r"/>
<p name="p">$l|$l.numItems|$l[1]|$l[2]|$l[2].name|$l[$k].name</p>
<conditionalContent name="cw"><case condition="$b"><list name="z"><atom symbol="C"/><atom symbol="O"/></list></case><else><list name="z"><atom symbol="N"/></list></else></conditionalContent>
<p name="w">$cw.z|$cw.z.numItems|$cw.z[2].name|$cw.z[2]</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        r"\text{H}, \text{He}|2|\text{H}|\text{He}|Helium|Helium"
    );
    assert_eq!(text(&doc, "w"), r"\text{C}, \text{O}|2|Oxygen|\text{O}");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(text(&doc, "p"), r"\text{Li}|1|\text{Li}|＿|＿|＿");
    assert_eq!(text(&doc, "w"), r"\text{N}|1|＿|＿");
}

/// With no else, such a list is one blank while no case is shown.
#[test]
fn a_list_of_components_named_in_a_case_is_one_blank_while_none_shows() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="1 2" valueName="v"><atom atomicNumber="$v"/></repeat></case></conditionalContent>
<list name="l" extend="$cc.r"/><p name="p">$l.numItems: $l</p>"#,
    )
    .unwrap();
    let told = |d: &&cells_core::Diagnostic| d.code == "doenet-i0055";
    assert_eq!(doc.diagnostics().iter().filter(told).count(), 1);
    assert_eq!(text(&doc, "p"), "1: ＿");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), r"2: \text{H}, \text{He}");
}

/// Points and vectors the cases' repeats make are components of the list,
/// which draws them; beside a list of points it is refused as it was.
#[test]
fn a_list_of_points_named_in_the_cases_holds_points() {
    let doc = |x: &str| {
        load(&format!(
            r#"<booleanInput name="b" prefill="true"/><graph><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><point>($v, 1)</point></repeat></case><else>{x}</else></conditionalContent><list name="l" extend="$cc.x"/></graph><p name="p">$l|$l.numItems|$l[2].x</p>"#
        ))
        .unwrap()
    };
    let mut same = doc(r#"<repeat name="x" for="7" valueName="v"><point>($v, 7)</point></repeat>"#);
    assert_eq!(text(&same, "p"), "(1, 1), (2, 1)|2|2");
    set(&mut same, "b", "value", 0.0);
    assert_eq!(text(&same, "p"), "(7, 7)|1|＿");
    let mixed = doc(r#"<list name="x"><point>(7, 7)</point></list>"#);
    assert!(
        mixed
            .diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported")
    );
}

/// A `<p>` no name leads to is not warned about when another's `text` is
/// read: nothing can read its own.
#[test]
fn a_paragraph_no_name_reaches_has_no_warning_about_its_text() {
    let warned = |name: &str| {
        load(&format!(
            r#"<p name="q">k</p><p{name}>a <repeat for="1 2"><repeat for="1 2">b.</repeat></repeat></p><text name="t">$q.text</text>"#
        ))
        .unwrap()
        .diagnostics()
        .iter()
        .any(|d| d.message.contains("text is not known"))
    };
    assert!(!warned(""));
    assert!(warned(r#" name="r""#));
}

/// A value copied from a conditional with no else holds what the case shown
/// when it is made holds; one of a case of two components is refused, not a
/// blank in silence.
#[test]
fn a_value_copied_from_a_conditional_with_no_else_holds_its_case() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/><conditionalContent name="cc"><case condition="$b"><math>3</math></case></conditionalContent>
<conditionalContent name="ct" condition="true"><text>hi</text></conditionalContent>
<math name="k" copy="$cc"/><text name="w" copy="$ct"/><p name="p">$k|<math>$k+1</math>|$w</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3|3 + 1|hi");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(text(&doc, "p"), "3|3 + 1|hi");
    for of in [
        r#"<conditionalContent name="cc" condition="true"><math>3</math><math>4</math></conditionalContent>"#,
        r#"<group name="cc"><math>3</math><math>4</math></group>"#,
    ] {
        let doc = load(&format!(
            r#"{of}<math name="k" copy="$cc"/><p name="p">$k</p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0065"));
    }
}

/// A name every case gives a list of components without a value, given to a
/// function, is a blank with a warning at the reference, as such a list
/// itself is (LISTS-1.7, #4581).
#[test]
fn a_list_of_components_named_in_cases_is_no_argument_of_a_function() {
    let mut doc = load(
        r#"<setup><function name="f" variables="x y">x+y</function></setup><booleanInput name="b"><label>b</label></booleanInput>
<conditionalContent name="cc"><case condition="$b"><list name="z"><circle/><circle/></list></case><else><list name="z"><circle/></list></else></conditionalContent>
<p name="p">$$f($cc.z)|<evaluate function="$f" input="$cc.z"/>|$$f($cc.z, 3)</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-w0203"; 3]);
    assert_eq!(text(&doc, "p"), "＿|＿|＿ + 3");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "＿|＿|＿ + 3");
}

/// A select whose `numToSelect` a selection or an iteration gives picks as
/// many as that is, wherever it is read, through what a student adds and a
/// repeat over its picks (ADR 0129).
#[test]
fn a_select_picks_as_many_as_a_value_says() {
    let src = r#"<selectFromSequence name="n" from="1" to="3" hide/><mathInput name="k" prefill="2"/>
<p name="p"><select name="v" type="number" numToSelect="$n">4 5 6 7</select></p>
<p name="q">$v</p><p name="r"><repeat for="$v" valueName="x"><number>$x</number></repeat></p>
<p name="e"><select name="w" numToSelect="$v.numItems" withReplacement><option><text>w</text></option></select></p>
<repeatForSequence name="rs" length="$k" indexName="i"><p name="t"><select numToSelect="$i" withReplacement><option><text>t</text></option></select></p></repeatForSequence>
<number name="m">$v.numItems</number><number name="c">$n</number>"#;
    let mut counts = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let mut doc = load_seeded(src, seed);
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .collect();
        assert!(errors.is_empty(), "seed {seed}: {errors:?}");
        let n = num(&doc, "c");
        counts.insert(n as u32);
        assert_eq!(num(&doc, "m"), n, "seed {seed}");
        let items = |doc: &Document, name: &str| {
            text(doc, name)
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .count()
        };
        for name in ["p", "q", "r", "e"] {
            assert_eq!(items(&doc, name), n as usize, "seed {seed}: {name}");
        }
        assert_eq!(text(&doc, "p"), text(&doc, "q"), "seed {seed}");
        type_into(&mut doc, "k", "4");
        for i in 1..=4 {
            assert_eq!(items(&doc, &format!("rs[{i}].t")), i, "seed {seed}");
        }
        assert_eq!(items(&doc, "p"), n as usize, "seed {seed}");
    }
    assert_eq!(counts.into_iter().collect::<Vec<_>>(), [1, 2, 3]);
}

/// The picks of a select whose count a value gives are items of a list,
/// operands of an operator and a function's inputs, named, written there or
/// reached by a path of names, as those of a written count are (LISTS-2.5,
/// #4531); picks that each hold a list are a list of lists (LISTS-2.11).
#[test]
fn a_list_holds_the_picks_a_value_counts() {
    let of = |n: &str, body: &str| {
        let select = |name: &str, ty: &str, held: &str| {
            format!(
                r#"<select {name} numToSelect="{n}" withReplacement><option><{ty}>{held}</{ty}></option></select>"#
            )
        };
        let src = format!(
            r#"<selectFromSequence name="n" from="2" to="2" hide/>{}{}{}<group name="g">{}</group><p name="p">{}</p>"#,
            select(r#"name="s""#, "math", "5"),
            select(r#"name="t""#, "text", "a"),
            select(r#"name="z""#, r#"list"#, "1 2"),
            select(r#"name="q""#, "number", "7"),
            body.replace("INLINE", &select("", "math", "5"))
                .replace("TEXTS", &select("", "text", "a")),
        );
        let doc = load(&src).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        (text(&doc, "p"), errors)
    };
    for (body, shown) in [
        ("<list>$s</list>", "5, 5"),
        ("<list>1 $s 7</list>", "1, 5, 5, 7"),
        ("<list>INLINE 3</list>", "5, 5, 3"),
        (r#"<list type="text">b TEXTS c</list>"#, "b, a, a, c"),
        ("<list>$t c</list>", "a, a, c"),
        ("<list>$g.q 1</list>", "7, 7, 1"),
        (
            "<sum>$s</sum>|<sum>INLINE</sum>|<sum>$g.q 1</sum>",
            "10|10|15",
        ),
        ("<count>$s</count>|<sort>$s 1</sort>", "2|1, 5, 5"),
        (
            "<number>sum($s)</number>|<number>count($s)</number>",
            "10|2",
        ),
        (
            r#"<list name="l">$s 7</list>|$l[2]|$l[3]|$l.numItems"#,
            "5, 5, 7|5|7|3",
        ),
    ] {
        for n in ["2", "$n"] {
            assert_eq!(of(n, body), (shown.to_string(), vec![]), "{body} of {n}");
        }
    }
    let lists = of("2", "<list>$z</list>");
    assert_eq!(lists.1.len(), 1);
    assert_eq!(of("$n", "<list>$z</list>"), lists);
}

/// An index past the most a computed count can be is an error at the
/// reference, and so is a count past the options (DIAGNOSTICS-2.7,
/// CHOICES-2.1).
#[test]
fn an_index_past_the_most_a_select_picks_is_an_error() {
    let n = r#"<selectFromSequence name="n" from="1" to="3" hide/>"#;
    for (made, index) in [
        (
            r#"<select name="v" type="text" numToSelect="$n">a b c d</select>"#,
            4,
        ),
        (
            r#"<selectFromSequence name="v" from="1" to="9" numToSelect="$n"/>"#,
            4,
        ),
        (
            r#"<selectPrimeNumbers name="v" to="30" numToSelect="$n"/>"#,
            4,
        ),
        (r#"<selectRandomNumbers name="v" numToSelect="$n"/>"#, 4),
    ] {
        let code = |k: usize| {
            let doc = load(&format!("{n}<p>{made}</p><p>$v[{k}]</p>")).unwrap();
            (doc.diagnostics().iter())
                .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                .map(|d| d.code)
                .collect::<Vec<_>>()
        };
        assert_eq!(code(index), ["cells-no-entry"], "{made}");
        assert!(code(index - 1).is_empty(), "{made}");
    }
    let doc = load(&format!(
        r#"{n}<p><select type="text" numToSelect="$n">a b</select></p>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0073"));
}

/// `body` as what case 1 names `x`, beside a longer list in the else, read
/// whole and by index with each case shown.
fn beside_a_list(before: &str, body: &str, list: &str) -> [String; 2] {
    let mut doc = load(&format!(
        r#"<booleanInput name="b" prefill="true"><label>b</label></booleanInput>{before}
<conditionalContent name="cc"><case condition="$b">{body}</case><else>{list}</else></conditionalContent>
<p name="p">$cc.x|$cc.x[1]|$cc.x[2]|$cc.x.numItems</p>"#,
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let shown = text(&doc, "p");
    set(&mut doc, "b", "value", 0.0);
    [shown, text(&doc, "p")]
}

/// A name that is a sort, or a group of a list, in one case and a list in
/// another is the list of what the case shown names, with its display
/// settings (ADR 0143, #3840).
#[test]
fn a_sort_or_a_group_of_a_list_beside_a_list_is_the_list_shown() {
    let of = |ty: &str| format!(r#"<list name="ml"{ty} displayDigits="2">2.3456 1</list>"#);
    let list = |ty: &str| format!(r#"<list name="x"{ty}>3 5.678 7</list>"#);
    let other = "3, 5.68, 7|3|5.68|3";
    for ty in ["", r#" type="number""#] {
        for sort in [
            r#"<sort name="x">$ml</sort>"#,
            r#"<sort name="x" displayDigits="2">$ml</sort>"#,
        ] {
            assert_eq!(
                beside_a_list(&of(ty), sort, &list(ty)),
                ["1, 2.3|1|2.3|2", other],
                "{sort} {ty}"
            );
        }
        // A group is read whole as it is, by index as its list.
        let mut doc = load(&format!(
            r#"<booleanInput name="b" prefill="true"/>{}<conditionalContent name="cc"><case condition="$b"><group name="x">$ml</group></case><else>{}</else></conditionalContent><p name="p">$cc.x|$cc.x[1]|$cc.x[2]</p>"#,
            of(ty),
            list(ty)
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "2.3, 1|2.3|1");
        set(&mut doc, "b", "value", 0.0);
        assert_eq!(text(&doc, "p"), "3, 5.68, 7|3|5.68");
    }
}

/// An index of a list as long as a value says beside a list of a written
/// length is an item of the one shown, not a blank.
#[test]
fn an_index_of_a_list_of_live_length_beside_another_is_its_item() {
    for (ty, items, shown) in [
        ("number", "2 1", "1, 2|1|2|2"),
        ("math", "2 1", "1, 2|1|2|2"),
        ("text", "b a", "a, b|a|b|2"),
    ] {
        assert_eq!(
            beside_a_list(
                &format!(r#"<sort name="s" type="{ty}">{items}</sort>"#),
                &format!(r#"<list name="x" type="{ty}">$s</list>"#),
                &format!(r#"<list name="x" type="{ty}">7 8 9</list>"#),
            ),
            [shown, "7, 8, 9|7|8|3"],
            "{ty}"
        );
    }
}

/// An index past every case of a name that is a group of a sort in one and a
/// list in another is refused, no panic.
#[test]
fn an_index_past_a_group_of_a_sort_and_a_list_does_not_panic() {
    let doc = load(
        r#"<booleanInput name="b" prefill="true"/><conditionalContent name="cc"><case condition="$b"><group name="x"><sort>2 1</sort></group></case><else><list name="x">3 5</list></else></conditionalContent><p name="p">$cc.x[4]</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0094"));
}

/// An index that reads the value holding the reference is a cycle reported at
/// the index, though the reference is in error for what it indexes (#3075).
#[test]
fn an_index_reading_its_own_value_is_a_cycle_beside_the_reference_s_error() {
    let cycles = |body: &str| {
        load(&format!(
            r#"<setup><group name="g"><number>1</number><number>2</number></group></setup><number name="k">1</number>{body}"#
        ))
        .unwrap()
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .collect::<Vec<_>>()
    };
    for (body, n) in [
        (r#"<number name="j">$g[$j]</number>"#, 1),
        (r#"<math name="j">1+$g[$j+1]</math>"#, 1),
        (r#"<number name="j">$g[$k]</number>"#, 0),
        (r#"<p name="j">$g[$j]</p>"#, 0),
    ] {
        let codes = cycles(body);
        let is = |code: &str| codes.iter().filter(|c| **c == code).count();
        assert_eq!((is("doenet-w0188"), is("doenet-e0005")), (1, n), "{body}");
    }
}

/// A `<text>` reads a reference to a conditional as the text of the case
/// shown, alone or among other content, and follows it: the empty text
/// while no case is (CHOICES-1.3).
#[test]
fn a_text_reads_a_conditional_named_as_the_case_shown() {
    for (cases, off, on) in [
        (
            r#"<case condition="$b">yes $n</case><else>no</else>"#,
            "no|is no.",
            "yes 3|is yes 3.",
        ),
        (r#"<case condition="$b">yes</case>"#, "|is .", "yes|is yes."),
        (
            r#"<case condition="$b"><text>yes</text></case><else><text>no</text></else>"#,
            "no|is no.",
            "yes|is yes.",
        ),
        (
            r#"<case condition="$b"><number>3</number></case><else><number>4</number></else>"#,
            "4|is 4.",
            "3|is 3.",
        ),
    ] {
        for (within, name) in [("", "$cc"), ("section", "$s.cc")] {
            let (open, close) = match within {
                "" => (String::new(), String::new()),
                tag => (format!(r#"<{tag} name="s">"#), format!("</{tag}>")),
            };
            let mut doc = load(&format!(
                r#"<booleanInput name="b"/><number name="n">3</number>{open}<conditionalContent name="cc">{cases}</conditionalContent>{close}<p name="p"><text>{name}</text>|<text>is {name}.</text></p>"#
            ))
            .unwrap();
            assert_eq!(told(&doc), Vec::<String>::new(), "{cases}");
            assert_eq!(text(&doc, "p"), off, "{name} {cases}");
            set(&mut doc, "b", "value", 1.0);
            assert_eq!(text(&doc, "p"), on, "{name} {cases}");
            assert_eq!(reference::check(&doc), None);
        }
    }
}

/// A list extending or copying a conditional whole has as many items as the
/// case shown, whatever each case's list holds; a copy keeps those it had.
#[test]
fn a_list_of_a_conditional_whole_has_the_items_of_the_case_shown() {
    for (first, second, shown) in [
        (
            "1 2",
            "3 4 5",
            ["1, 2|1, 2|1, 2|3", "3, 4, 5|3, 4, 5|1, 2|12"],
        ),
        (
            "3 4 5",
            "1 2",
            ["3, 4, 5|3, 4, 5|3, 4, 5|12", "1, 2|1, 2|3, 4, 5|3"],
        ),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b" prefill="true"><label>b</label></booleanInput>
<conditionalContent name="cc"><case condition="$b"><list type="math">{first}</list></case><else><list type="math">{second}</list></else></conditionalContent>
<p name="p">$cc|<list name="l" extend="$cc"/>|<list copy="$cc"/>|<sum>$l</sum></p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(text(&doc, "p"), shown[0]);
        set(&mut doc, "b", "value", 0.0);
        assert_eq!(text(&doc, "p"), shown[1]);
    }
}

/// A name that is a group of a reference to a choice of lists in one case is
/// the list that choice shows, beside a list in another: whole, by index and
/// as a list's items (ADR 0143, #3840).
#[test]
fn a_group_of_a_choice_of_lists_beside_a_list_is_the_list_shown() {
    let group = r#"<group name="x">$c</group>"#;
    let list = r#"<list name="x" type="math">7 8 9</list>"#;
    for choice in [
        r#"<select name="c"><option><list type="math">1 2</list></option></select>"#,
        r#"<conditionalContent name="c"><case condition="true"><list type="math">1 2</list></case></conditionalContent>"#,
        r#"<conditionalContent name="c"><case condition="true"><list type="math">1 2</list></case><else><list type="math">4</list></else></conditionalContent>"#,
    ] {
        assert_eq!(
            beside_a_list(choice, group, list),
            ["1, 2|1|2|2", "7, 8, 9|7|8|3"],
            "{choice}"
        );
        let mut doc = load(&format!(
            r#"<booleanInput name="b" prefill="true"><label>b</label></booleanInput>{choice}
<conditionalContent name="cc"><case condition="$b">{group}</case><else>{list}</else></conditionalContent>
<p name="p"><list extend="$cc.x"/>|<sum>$cc.x</sum>|<text>$cc.x</text></p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(text(&doc, "p"), "1, 2|3|1, 2", "{choice}");
        set(&mut doc, "b", "value", 0.0);
        assert_eq!(text(&doc, "p"), "7, 8, 9|24|7, 8, 9", "{choice}");
    }
}

/// A name that is a group of a reference to a value in one case stands for
/// that value beside one in another; beside another type it is the
/// every-branch error (LISTS-2.4, #3840).
#[test]
fn a_group_of_a_reference_to_a_value_beside_a_value_is_the_value_shown() {
    let doc = |case: &str| {
        load(&format!(
            r#"<booleanInput name="b" prefill="true"><label>b</label></booleanInput><math name="m">5</math><group name="g"><math>4</math></group>
<conditionalContent name="cc"><case condition="$b"><group name="x">{case}</group></case><else><math name="x">3</math></else></conditionalContent>
<p name="p">$cc.x|<number>$cc.x+1</number>|<math extend="$cc.x"/></p>"#
        ))
        .unwrap()
    };
    for (case, shown) in [("$m", "5|6|5"), ("$g", "4|5|4")] {
        let mut doc = doc(case);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(text(&doc, "p"), shown);
        set(&mut doc, "b", "value", 0.0);
        assert_eq!(text(&doc, "p"), "3|4|3");
    }
    let doc = load(
        r#"<math name="m">5</math><conditionalContent name="cc"><case condition="true"><group name="x">$m</group></case><else><text name="x">3</text></else></conditionalContent><p>$cc.x</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0094"));
}

/// A select whose `numToSelect` is written other than `1` is a collection,
/// though it picks one (CHOICES-1.8, #3860).
#[test]
fn a_count_written_other_than_1_makes_a_collection() {
    let codes = |count: &str| {
        let doc = load(&format!(
            r#"<select name="s" numToSelect="{count}"><option><math>1</math></option><option><math>1</math></option></select><math extend="$s"/>"#
        ))
        .unwrap();
        (doc.diagnostics().iter())
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| d.code)
            .collect::<Vec<_>>()
    };
    assert_eq!(codes("1"), Vec::<&str>::new());
    assert_eq!(codes("01"), ["doenet-e0064"]);
}

/// A math made from a conditional whose `<else>` holds nothing is missing,
/// with an info at it, while no other case is shown, as with no `<else>`
/// (VALUES-1.2, #4457).
#[test]
fn an_empty_else_is_no_else() {
    for other in ["<else/>", "<else> </else>", ""] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math></case>{other}</conditionalContent><p name="p">|<math extend="$cc"/>|$cc|</p>"#
        ))
        .unwrap();
        assert_eq!(codes_of(&doc), ["doenet-i0055"], "{other}");
        assert_eq!(text(&doc, "p"), "|\u{ff3f}||", "{other}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "|1|1|", "{other}");
    }
}

/// A select of more picks than the core holds is refused where it is
/// written, a list of it too, whether its count is a literal, a value or
/// drawn in a repeat: it ran out of memory or stopped the core.
#[test]
fn a_select_of_too_many_picks_is_refused() {
    for src in [
        r#"<select name="s" numToSelect="4294967295" withReplacement type="number">1</select>"#,
        r#"<list><select numToSelect="4294967295" withReplacement><option>1</option><option>2</option></select></list>"#,
        r#"<number name="n">65536</number><select name="s" numToSelect="$n" withReplacement type="number">1</select>"#,
    ] {
        let doc = load(&format!(r#"{src}<p name="q">a</p>"#)).unwrap();
        assert!(codes_of(&doc).contains(&"cells-too-large"), "{src}");
        assert_eq!(
            doc.rendered_text(doc.resolve_path("q").unwrap()),
            "a",
            "{src}"
        );
    }
    let doc = load(
        r#"<select name="s" numToSelect="65535" withReplacement type="number">1</select><p name="q">$s[65535]</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("q").unwrap()), "1");
}

/// A select or a selection a module's copy asks too much of fails that
/// copy, not the document.
#[test]
fn a_select_that_fails_in_a_module_copy_fails_the_copy() {
    for (select, code) in [
        (
            r#"<select name="s" numToSelect="$k" type="number">1 1</select>"#,
            "doenet-e0035",
        ),
        (
            r#"<selectFromSequence name="s" numToSelect="$k" from="1" to="1"/>"#,
            "doenet-e0036",
        ),
    ] {
        let doc = load(&format!(
            r#"<module name="m"><moduleAttributes><number name="k">1</number></moduleAttributes>{select}</module>
               <module copy="$m" k="5" name="w"/><p name="q">$m.s[1]</p>"#
        ))
        .unwrap();
        assert!(codes_of(&doc).contains(&code), "{select}");
        assert_eq!(
            doc.rendered_text(doc.resolve_path("q").unwrap()),
            "1",
            "{select}"
        );
    }
}

/// A conditional a case of it shows again, alone or through another, is an
/// error at the reference: its text was planned without end.
#[test]
fn a_conditional_that_shows_itself_is_an_error() {
    for (src, shown) in [
        (
            r#"<p name="q">y<conditionalContent name="cc">$cc<text><m/></text></conditionalContent></p>"#,
            "y\u{ff3f}",
        ),
        (
            r#"<p name="q">y $cc</p><conditionalContent name="cc"><case condition="true">a $dd</case></conditionalContent><conditionalContent name="dd"><case condition="true">b $cc</case></conditionalContent>"#,
            "y a b ",
        ),
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.kind == cells_core::DiagnosticKind::Error),
            "{src}"
        );
        assert_eq!(text(&doc, "q"), shown, "{src}");
    }
}

/// The type of an answer's one response, asked through the response itself
/// (an award that reads its own answer, two answers that read each other),
/// is none: it was asked without end (ANSWERS-2.1, #3682).
#[test]
fn an_answer_whose_response_is_itself_loads() {
    for (src, code) in [
        (
            r#"<answer name="a"><award><when>$a</when></award></answer>"#,
            "cells-banned",
        ),
        (
            r#"<answer name="a"><award><when>$a=3</when></award></answer>"#,
            "cells-banned",
        ),
        (
            r#"<answer name="a"><award><when>$b</when></award></answer><answer name="b"><award><when>$a</when></award></answer>"#,
            "doenet-w0203",
        ),
    ] {
        let doc = load(&format!(r#"{src}<p name="q">$a|$a.creditAchieved</p>"#)).unwrap();
        assert!(
            codes_of(&doc).contains(&code),
            "{src}: {:?}",
            codes_of(&doc)
        );
        assert_eq!(text(&doc, "q"), "\u{ff3f}|0", "{src}");
    }
}

/// A `<collect>` rebuilt in an extended container in a case is written
/// nowhere: it shows as its source does (found by the everyday sweep).
#[test]
fn a_collect_in_an_extended_container_in_a_case_shows_as_its_source() {
    let mut doc = load(
        r#"<booleanInput name="b"/><group name="g"><math>1.23456789</math><math>y</math></group>
<p name="p"><conditionalContent condition="$b"><group name="s"><collect componentType="math" from="$g" name="c" displayDigits="4"/></group>|<group extend="$s" name="s2"/>|$s2.c[1]</conditionalContent></p>"#,
    )
    .unwrap();
    assert_eq!(told(&doc), Vec::<String>::new());
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1.235, y|1.235, y|1.235");
    assert_eq!(reference::check(&doc), None);
}

/// A collect that gathers what shows it, through a reference, is a cycle:
/// the compile walked the copies of its copies without end. An error at
/// each reference on it (DIAGNOSTICS-2.5, #5130).
#[test]
fn a_collect_of_what_shows_it_is_a_cycle() {
    for src in [
        r#"<section name="g"><p>a</p><p>$y</p></section><collect name="y" from="$g" componentType="p"/>"#,
        r#"<section name="g"><p>a</p><p>$h</p></section><group name="h">$y</group><collect name="y" from="$g" componentType="p"/>"#,
        r#"<p name="x">b $y</p><group name="g">$x</group><collect name="y" from="$g" componentType="p"/>"#,
    ] {
        let doc = load(&format!(r#"{src}<p name="q">a</p>"#)).unwrap();
        let codes = codes_of(&doc);
        assert!(!codes.is_empty(), "{src}");
        assert!(
            codes.iter().all(|c| *c == "doenet-e0005"),
            "{src}: {codes:?}"
        );
        assert_eq!(text(&doc, "q"), "a", "{src}");
    }
}

/// How many items a repeat has, asked through an entry of what it repeats
/// over, is a cycle: it was asked without end.
#[test]
fn a_repeat_over_a_list_of_its_own_items_is_a_cycle() {
    let doc = load(
        r#"<list name="x">$y[2]</list><repeat name="y" for="$x" valueName="v">$v</repeat><p name="q">a</p>"#,
    )
    .unwrap();
    assert_eq!(codes_of(&doc), ["doenet-e0005"]);
    assert_eq!(text(&doc, "q"), "a");
}

/// A copy of an answer on a tag that is no answer is refused at the tag, as
/// an extend is: its awards were cloned without an answer around them. An
/// award that reads an extend of its own answer loads.
#[test]
fn a_tag_made_from_an_answer_and_an_award_that_reads_its_extend() {
    for link in ["copy", "extend"] {
        for tag in ["group", "section"] {
            let doc = load(&format!(
                r#"<answer name="x"><mathInput name="i"/><award><when>$i=1</when></award></answer><{tag} name="y" {link}="$x"/><p name="q">$x.creditAchieved</p>"#
            ))
            .unwrap();
            assert!(codes_of(&doc).contains(&"doenet-e0065"), "{tag} {link}");
            assert_eq!(text(&doc, "q"), "0", "{tag} {link}");
        }
    }
    let doc = load(
        r#"<answer name="x"><award><when><math extend="$y"/>=1</when></award></answer><answer name="y" extend="$x"/><p name="q">$x|$y</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), "\u{ff3f}|\u{ff3f}");
}

/// A tag made from a component of another type, and what names that tag in
/// turn, is refused at the tag alone: a reference to it pairs the two types'
/// props.
#[test]
fn a_reference_to_a_tag_made_from_another_type_loads() {
    for (x, y) in [
        (
            r#"<label name="x">a</label>"#,
            r#"<graph name="y" extend="$x"/>"#,
        ),
        (
            r#"<repeatForSequence name="x" length="2" valueName="v">$v</repeatForSequence>"#,
            r#"<split name="y" extend="$x"/>"#,
        ),
        (
            r#"<selectFromSequence name="x" length="3"/>"#,
            r#"<answer name="y" copy="$x"/>"#,
        ),
    ] {
        let doc = load(&format!(r#"{x}{y}<p name="q">a $y</p>"#)).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.kind == cells_core::DiagnosticKind::Error),
            "{y}"
        );
        assert_eq!(text(&doc, "q"), "a \u{ff3f}", "{y}");
    }
}

/// A select whose option is a group of the select itself loads, its loop an
/// error at the reference: asking what the select lists goes round no more.
#[test]
fn a_select_holding_a_group_of_itself_loads() {
    for src in [
        r#"<select name="s"><option><group name="g">$s</group></option></select>"#,
        r#"<select name="s"><option><group>$t</group></option></select>
           <select name="t"><option><group>$s</group></option></select>"#,
        r#"<conditionalContent name="s"><case condition="true"><group>$s</group></case></conditionalContent>"#,
    ] {
        let doc = load(&format!("{src}<p name=\"p\">a</p>")).unwrap();
        assert!(!codes_of(&doc).is_empty(), "{src}");
        assert_eq!(text(&doc, "p"), "a", "{src}");
    }
}

/// A pick whose options hold a number and a math is a math, read whole, in
/// a list, by its place and by a tag made from it (CHOICES-1.5, #3856).
#[test]
fn a_pick_of_a_number_or_a_math_is_read_as_a_math() {
    let picks = r#"<select name="s" numToSelect="2"><option><number name="x">1</number></option><option><math name="x">z</math></option></select>"#;
    for (reader, either) in [
        ("<list>$s[1] $s[2]</list>", ["1, z", "z, 1"]),
        ("<list>$s</list>", ["1, z", "z, 1"]),
        ("<sum>$s[1] $s[2]</sum>", ["1 + z", "z + 1"]),
        ("<math>$s[1]+1</math>", ["1 + 1", "z + 1"]),
        (
            r#"<math extend="$s[1]"/> <math copy="$s[2]"/>"#,
            ["1 z", "z 1"],
        ),
        (
            r#"<math extend="$s[1].x"/> <math extend="$s[2].x"/>"#,
            ["1 z", "z 1"],
        ),
        (r#"<group extend="$s[1]"/>"#, ["1", "z"]),
    ] {
        let source = format!(r#"{picks}<p name="p">{reader}</p>"#);
        let doc = load(&source).unwrap();
        assert!(
            doc.diagnostics().is_empty(),
            "{reader}: {:?}",
            doc.diagnostics()
        );
        let shows = doc.rendered_text(doc.resolve_path("p").unwrap());
        assert!(either.contains(&shows.as_str()), "{reader}: {shows}");
    }
}

/// A pick of a text or a math is of no one type: an error at the reference
/// that reads it, the group made from it aside (#3875).
#[test]
fn a_pick_of_a_text_or_a_math_is_an_error_where_it_is_read() {
    let picks = r#"<select name="s" numToSelect="2"><option><text>a</text></option><option><math>z</math></option></select>"#;
    let doc = load(&format!(r#"{picks}<p name="p"><list>$s[1]</list></p>"#)).unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-w0213"]);
    let doc = load(&format!(
        r#"{picks}<p name="p"><group extend="$s[1]"/></p>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

/// An index into a pick whose options hold a math and a point reads what
/// the option picked has there, and what is typed goes to it (#3894).
#[test]
fn an_index_into_a_pick_of_a_math_or_a_point_is_its_entry() {
    let doc = load(
        r#"<select name="s" numToSelect="2"><option><math>(1,2,3)</math></option><option><point>(7,8)</point></option></select><p name="p"><number>$s[1][1]+$s[2][1]</number>; <number>$s[1][2]+$s[2][2]</number></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "8; 10");
}

/// A sequence, a sort or a shuffle the cases name is the shown case's, of
/// however many items: by an index, whole, and as what a list is made from
/// (CHOICES-1.5, LISTS-1.8).
#[test]
fn a_sequence_or_a_sort_named_in_cases_has_the_shown_ones_items() {
    for (one, other, shown, then) in [
        (
            r#"<sequence name="z" to="3"/>"#,
            r#"<sequence name="z" to="5"/>"#,
            "1, 2, 3, 4, 5",
            "1, 2, 3",
        ),
        (
            r#"<sequence name="z" to="3"/>"#,
            r#"<sequence name="z" to="$k"/>"#,
            "1, 2, 3, 4",
            "1, 2, 3",
        ),
        (
            r#"<sequence name="z" length="3" type="letters"/>"#,
            r#"<sequence name="z" length="4" type="letters"/>"#,
            "a, b, c, d",
            "a, b, c",
        ),
        (
            r#"<sort name="z">3 1 2</sort>"#,
            r#"<sort name="z">7 6 5 4</sort>"#,
            "4, 5, 6, 7",
            "1, 2, 3",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><number name="k">4</number><conditionalContent name="cc"><case condition="$b">{one}</case><else>{other}</else></conditionalContent><p name="p">$cc.z|<list name="l" extend="$cc.z"/>|$l.numItems|<list>$cc.z</list></p><p name="q">$cc.z[2]|$cc.z[4]|$l[2]</p>"#
        ))
        .unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.kind == cells_core::DiagnosticKind::Error),
            "{one}: {:?}",
            doc.diagnostics()
        );
        let all = |items: &str| {
            let n = items.split(", ").count();
            format!("{items}|{items}|{n}|{items}")
        };
        let of = |items: &str, k: usize| items.split(", ").nth(k).unwrap_or("\u{ff3f}").to_string();
        let some = |items: &str| format!("{}|{}|{}", of(items, 1), of(items, 3), of(items, 1));
        assert_eq!(text(&doc, "p"), all(shown), "{one}");
        assert_eq!(text(&doc, "q"), some(shown), "{one}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), all(then), "{one}");
        assert_eq!(text(&doc, "q"), some(then), "{one}");
    }
}

/// A list made from one named in cases, with items or a `maxNumber` of its
/// own, adds to the shown one's entries or cuts them (LISTS-1.8). One with
/// both, of a `<list>` in each case, never finished compiling.
#[test]
fn a_list_of_one_named_in_cases_adds_to_it_and_cuts_it() {
    for (one, other) in [
        (
            r#"<list name="z">1 2 3</list>"#,
            r#"<list name="z">4 5 6 7</list>"#,
        ),
        (
            r#"<sequence name="z" to="3"/>"#,
            r#"<sequence name="z" from="4" to="7"/>"#,
        ),
        (
            r#"<sequence name="z" to="$k"/>"#,
            r#"<sequence name="z" from="4" to="7"/>"#,
        ),
        (
            r#"<sort name="z">3 1 2</sort>"#,
            r#"<sort name="z">6 5 7 4</sort>"#,
        ),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><number name="k">3</number><conditionalContent name="cc"><case condition="$b">{one}</case><else>{other}</else></conditionalContent><select name="s"><option>{one}</option></select><p name="p"><list name="l" extend="$cc.z" maxNumber="2"/>|<list extend="$cc.z">9</list>|<list extend="$cc.z" maxNumber="$k+1">8 9</list>|$l[2]|$l.numItems|<list extend="$s.z" maxNumber="2"/></p>"#
        ))
        .unwrap();
        assert_eq!(
            text(&doc, "p"),
            "4, 5|4, 5, 6, 7, 9|4, 5, 6, 7|5|2|1, 2",
            "{one}: {:?}",
            doc.diagnostics()
        );
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(
            text(&doc, "p"),
            "1, 2|1, 2, 3, 9|1, 2, 3, 8|2|2|1, 2",
            "{one}"
        );
    }
}
