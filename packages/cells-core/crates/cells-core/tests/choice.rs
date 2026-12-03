//! `<select>` picks across seeds and rebuilds, and paths through a choice's
//! interface names; what a choice shows at one seed is in the specs of
//! `<conditionalContent>` and `<select>`.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{dast_json, load, load_error};
use common::{set, v};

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
