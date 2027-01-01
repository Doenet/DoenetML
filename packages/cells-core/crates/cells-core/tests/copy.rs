//! Unlinked copies (ADR 0056): `<T copy="$x"/>` is x's DoenetML written
//! again, sharing nothing with x; `<T copyWithState="$x"/>` is the same,
//! starting from x's state.

mod common;
use common::{move_point, set, text, type_into, v};

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::{load, load_with_seed};

fn no_errors(doc: &cells_core::Document) {
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
}

/// A copy of a point starts where the point is written and is moved on
/// its own; an extend beside it stays linked.
#[test]
fn a_copy_of_a_point_shares_nothing() {
    let mut doc = load(
        r#"<graph>
  <point name="P" x="1" y="2"/>
  <point name="Q" copy="$P"/>
  <point name="R" extend="$P"/>
</graph>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!((v(&doc, "Q", "x"), v(&doc, "Q", "y")), (1.0, 2.0));
    move_point(&mut doc, "Q", 5.0, 6.0);
    assert_eq!((v(&doc, "P", "x"), v(&doc, "P", "y")), (1.0, 2.0));
    assert_eq!((v(&doc, "R", "x"), v(&doc, "R", "y")), (1.0, 2.0));
    move_point(&mut doc, "P", -1.0, -2.0);
    assert_eq!((v(&doc, "Q", "x"), v(&doc, "Q", "y")), (5.0, 6.0));
    assert_eq!((v(&doc, "R", "x"), v(&doc, "R", "y")), (-1.0, -2.0));
}

/// An attribute written on the copy overrides the referent's; the rest
/// are the referent's, written again.
#[test]
fn an_attribute_on_a_copy_overrides() {
    let mut doc = load(
        r#"<graph>
  <point name="P" x="1" y="2"/>
  <point name="Q" copy="$P" y="7"/>
</graph>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!((v(&doc, "Q", "x"), v(&doc, "Q", "y")), (1.0, 7.0));
    move_point(&mut doc, "Q", 3.0, 4.0);
    assert_eq!((v(&doc, "P", "x"), v(&doc, "P", "y")), (1.0, 2.0));
}

/// A reference in the referent to something outside it stays live in
/// the copy (COPIES-1.6).
#[test]
fn a_reference_outside_stays_live() {
    let mut doc = load(
        r#"<graph>
  <point name="K" x="3" y="0"/>
  <point name="P" x="$K.x" y="1"/>
  <point name="Q" copy="$P"/>
</graph>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(v(&doc, "Q", "x"), 3.0);
    move_point(&mut doc, "K", 8.0, 0.0);
    assert_eq!((v(&doc, "P", "x"), v(&doc, "Q", "x")), (8.0, 8.0));
}

/// A copy of an input has a value of its own, starting where the
/// referent's starts.
#[test]
fn a_copy_of_an_input_has_its_own_value() {
    let mut doc = load(
        r#"<booleanInput name="a" prefill="true"><label>a</label></booleanInput>
<booleanInput name="b" copy="$a"/>
<booleanInput name="c" extend="$a"/>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(v(&doc, "b", "value"), 1.0);
    set(&mut doc, "a", "value", 0.0);
    assert_eq!(
        (
            v(&doc, "a", "value"),
            v(&doc, "b", "value"),
            v(&doc, "c", "value")
        ),
        (0.0, 1.0, 0.0)
    );
    set(&mut doc, "b", "value", 0.0);
    set(&mut doc, "a", "value", 1.0);
    assert_eq!((v(&doc, "a", "value"), v(&doc, "b", "value")), (1.0, 0.0));
}

/// A copy draws its own values; an extend shares its referent's (COPIES-1.1,
/// ADR 0059).
#[test]
fn a_copy_draws_its_own() {
    let src = r#"<selectFromSequence name="s" from="1" to="1000000"/>
<selectFromSequence name="e" extend="$s"/>
<selectFromSequence name="c" copy="$s"/>"#;
    let mut differ = false;
    for seed in 1..6 {
        let doc = load_with_seed(src, seed).unwrap();
        no_errors(&doc);
        assert_eq!(v(&doc, "e", "value"), v(&doc, "s", "value"));
        differ |= v(&doc, "c", "value") != v(&doc, "s", "value");
        // Fixed for a variant.
        let again = load_with_seed(src, seed).unwrap();
        assert_eq!(v(&again, "c", "value"), v(&doc, "c", "value"));
    }
    assert!(differ);
}

/// An element is made from one referent, one way.
#[test]
fn two_spellings_of_extend_are_refused() {
    let doc = load(
        r#"<point name="P" x="1" y="2"/>
<point name="Q" copy="$P" extend="$P"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
}

/// A copy of a group: its points are its own, and a reference inside the
/// copied part names the copy's counterpart (COPIES-1.4).
#[test]
fn a_copy_of_a_group_names_its_own_parts() {
    let mut doc = load(
        r#"<graph>
  <group name="g">
    <point name="A" x="1" y="2"/>
    <point name="B" x="$A.x" y="5"/>
  </group>
  <group name="h" copy="$g"/>
  <group name="k" extend="$g"/>
</graph>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!((v(&doc, "h.A", "x"), v(&doc, "h.B", "x")), (1.0, 1.0));
    move_point(&mut doc, "h.A", 3.0, 4.0);
    assert_eq!((v(&doc, "h.A", "x"), v(&doc, "h.B", "x")), (3.0, 3.0));
    assert_eq!((v(&doc, "g.A", "x"), v(&doc, "g.B", "x")), (1.0, 1.0));
    move_point(&mut doc, "g.A", -3.0, 4.0);
    assert_eq!((v(&doc, "h.A", "x"), v(&doc, "h.B", "x")), (3.0, 3.0));
    // The extend beside it stays linked.
    assert_eq!((v(&doc, "k.A", "x"), v(&doc, "k.B", "x")), (-3.0, -3.0));
}

/// A reference inside a copied group to something outside it keeps its
/// referent and stays live (COPIES-1.6), whatever the copy's place names.
#[test]
fn a_reference_out_of_a_copied_group_keeps_its_referent() {
    let mut doc = load(
        r#"<section name="s1">
  <graph>
    <point name="K" x="2" y="0"/>
    <group name="g">
      <point name="A" x="$K.x" y="1"/>
    </group>
  </graph>
</section>
<section name="s2">
  <graph>
    <point name="K" x="7" y="0"/>
    <group name="h" copy="$s1.g"/>
  </graph>
</section>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(v(&doc, "s2.h.A", "x"), 2.0);
    move_point(&mut doc, "s1.K", 5.0, 0.0);
    assert_eq!(v(&doc, "s2.h.A", "x"), 5.0);
}

/// A `$ref` child inside a copied part names the copy's counterpart.
#[test]
fn a_ref_child_in_a_copy_names_its_counterpart() {
    let mut doc = load(
        r#"<graph>
  <point name="P" x="1" y="2"/>
</graph>
<group name="g">
  <booleanInput name="b"><label>b</label></booleanInput>
  <p name="p">$b</p>
  <boolean name="c">$b</boolean>
</group>
<group name="h" copy="$g"/>"#,
    )
    .unwrap();
    no_errors(&doc);
    set(&mut doc, "h.b", "value", 1.0);
    assert_eq!(
        (v(&doc, "h.c", "value"), v(&doc, "g.c", "value")),
        (1.0, 0.0)
    );
}

/// A copy of a copy is its referent's referent written again twice; each
/// names its own parts.
#[test]
fn a_copy_of_a_copy() {
    let mut doc = load(
        r#"<graph>
  <group name="g">
    <point name="A" x="1" y="2"/>
    <point name="B" x="$A.x" y="5"/>
  </group>
  <group name="h" copy="$g"/>
  <group name="i" copy="$h"/>
</graph>"#,
    )
    .unwrap();
    no_errors(&doc);
    move_point(&mut doc, "h.A", 3.0, 4.0);
    assert_eq!((v(&doc, "i.A", "x"), v(&doc, "i.B", "x")), (1.0, 1.0));
    move_point(&mut doc, "i.A", 6.0, 4.0);
    assert_eq!((v(&doc, "i.A", "x"), v(&doc, "i.B", "x")), (6.0, 6.0));
    assert_eq!((v(&doc, "h.A", "x"), v(&doc, "h.B", "x")), (3.0, 3.0));
    assert_eq!((v(&doc, "g.A", "x"), v(&doc, "g.B", "x")), (1.0, 1.0));
}

/// An extend inside a copied part, of something inside it, is an extend
/// of the counterpart: linked within the copy, not to the original.
#[test]
fn an_extend_inside_a_copy_extends_the_counterpart() {
    let mut doc = load(
        r#"<graph>
  <group name="g">
    <point name="A" x="1" y="2"/>
    <point name="B" extend="$A"/>
  </group>
  <group name="h" copy="$g"/>
</graph>"#,
    )
    .unwrap();
    no_errors(&doc);
    move_point(&mut doc, "h.B", 3.0, 4.0);
    assert_eq!((v(&doc, "h.A", "x"), v(&doc, "h.B", "x")), (3.0, 3.0));
    assert_eq!((v(&doc, "g.A", "x"), v(&doc, "g.B", "x")), (1.0, 1.0));
    move_point(&mut doc, "g.A", 0.0, 0.0);
    assert_eq!((v(&doc, "h.A", "x"), v(&doc, "g.B", "x")), (3.0, 0.0));
}

/// A copy of a math is its text written again, with its own attributes
/// over the referent's.
#[test]
fn a_copy_of_a_math_is_its_text_again() {
    let doc = load(
        r#"<math name="m" simplify="full">x + x</math>
<math name="m2" copy="$m" simplify="none"/>
<math name="m3" copy="$m"/>"#,
    )
    .unwrap();
    no_errors(&doc);
    let shown = |n: &str| doc.math_text(doc.cell(n, "expr").unwrap());
    assert_eq!(shown("m"), "2 x");
    assert_eq!(shown("m2"), "x + x");
    assert_eq!(shown("m3"), "2 x");
}

/// A copy inside a repeat of an element outside it: one copy per
/// iteration, each its own.
#[test]
fn copies_in_a_repeat_are_each_their_own() {
    let mut doc = load(
        r#"<graph>
  <point name="P" x="1" y="2"/>
  <repeatForSequence name="r" from="1" to="2">
    <point name="Q" copy="$P"/>
  </repeatForSequence>
</graph>"#,
    )
    .unwrap();
    no_errors(&doc);
    move_point(&mut doc, "r[1].Q", 4.0, 4.0);
    assert_eq!((v(&doc, "r[2].Q", "x"), v(&doc, "P", "x")), (1.0, 1.0));
}

/// A copy of an element in a repeat's iteration, through a path.
#[test]
fn a_copy_through_a_path() {
    let mut doc = load(
        r#"<graph>
  <repeatForSequence name="r" from="1" to="2" valueName="v">
    <point name="P" x="$v" y="0"/>
  </repeatForSequence>
  <point name="Q" copy="$r[2].P" y="3"/>
</graph>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!((v(&doc, "Q", "x"), v(&doc, "Q", "y")), (2.0, 3.0));
    assert!(set(&mut doc, "Q", "y", 5.0).dropped.is_empty());
    assert_eq!((v(&doc, "Q", "y"), v(&doc, "r[2].P", "y")), (5.0, 0.0));
}

/// A copy with state keeps its referent's random choices (COPIES-1.3).
#[test]
fn a_copy_with_state_keeps_the_draw() {
    let src = r#"<selectFromSequence name="s" from="1" to="1000000"/>
<selectFromSequence name="c" copyWithState="$s"/>
<group name="g"><selectFromSequence name="t" from="1" to="1000000"/></group>
<group name="h" copyWithState="$g"/>
<group name="k" copy="$g"/>"#;
    let mut differ = false;
    for seed in 1..6 {
        let doc = load_with_seed(src, seed).unwrap();
        no_errors(&doc);
        assert_eq!(v(&doc, "c", "value"), v(&doc, "s", "value"));
        assert_eq!(v(&doc, "h.t", "value"), v(&doc, "g.t", "value"));
        differ |= v(&doc, "k.t", "value") != v(&doc, "g.t", "value");
    }
    assert!(differ);
}

/// A copy with state cannot draw again: an attribute that decides the
/// draw is an error (COPIES-1.3).
#[test]
fn a_copy_with_state_that_would_draw_again_is_refused() {
    let doc = load(
        r#"<selectFromSequence name="s" from="1" to="10"/>
<selectFromSequence name="c" copyWithState="$s" from="5"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-e0068"),
        "{:?}",
        doc.diagnostics()
    );
    // A copy may.
    let doc = load(
        r#"<selectFromSequence name="s" from="1" to="10"/>
<selectFromSequence name="c" copy="$s" from="5"/>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert!(v(&doc, "c", "value") >= 5.0);
}

const GROWING: &str = r#"<numberInput name="n" value="1"/>
<graph>
  <point name="P" x="1" y="2"/>
  <repeatForSequence name="r" length="$n">
    <point name="Q" COPY="$P"/>
  </repeatForSequence>
</graph>"#;

/// A copy with state built after the reader moved its referent starts
/// where the referent is then (COPIES-1.2); one built before keeps its own
/// state. A copy starts where the referent is written.
#[test]
fn a_copy_with_state_built_later_starts_from_the_state_then() {
    for (kind, expect) in [("copyWithState", 5.0), ("copy", 1.0)] {
        let mut doc = load(&GROWING.replace("COPY", kind)).unwrap();
        no_errors(&doc);
        move_point(&mut doc, "r[1].Q", 3.0, 3.0);
        move_point(&mut doc, "P", 5.0, 5.0);
        let tick = set(&mut doc, "n", "value", 2.0);
        assert!(tick.rebuilt);
        assert_eq!(v(&doc, "r[1].Q", "x"), 3.0, "{kind}");
        assert_eq!(v(&doc, "r[2].Q", "x"), expect, "{kind}");
        move_point(&mut doc, "r[2].Q", -1.0, -1.0);
        assert_eq!(v(&doc, "P", "x"), 5.0, "{kind}");
    }
}

/// A copy with state of a group: its inputs start where the group's are,
/// and go their own way.
#[test]
fn a_copy_with_state_of_a_group_starts_from_its_inputs() {
    let src = r#"<group name="g">
  <booleanInput name="b" prefill="true"><label>b</label></booleanInput>
</group>
<group name="h" copyWithState="$g"/>"#;
    let mut doc = load(src).unwrap();
    no_errors(&doc);
    assert_eq!(v(&doc, "h.b", "value"), 1.0);
    set(&mut doc, "h.b", "value", 0.0);
    assert_eq!(
        (v(&doc, "g.b", "value"), v(&doc, "h.b", "value")),
        (1.0, 0.0)
    );
    set(&mut doc, "g.b", "value", 0.0);
    set(&mut doc, "h.b", "value", 1.0);
    assert_eq!(
        (v(&doc, "g.b", "value"), v(&doc, "h.b", "value")),
        (0.0, 1.0)
    );
}

/// A copy of a prop holds the value the prop has when the copy is made
/// (COPIES-1.5); an extend of it follows it.
#[test]
fn a_copy_of_a_prop_holds_its_value() {
    let src = r#"<numberInput name="n" value="1"/>
<graph><point name="P" x="1" y="2"/></graph>
<repeatForSequence name="r" length="$n">
  <number name="c" copy="$P.x"/>
  <number name="e" extend="$P.x"/>
</repeatForSequence>"#;
    let mut doc = load(src).unwrap();
    no_errors(&doc);
    assert_eq!(v(&doc, "r[1].c", "value"), 1.0);
    move_point(&mut doc, "P", 4.0, 2.0);
    assert_eq!(
        (v(&doc, "r[1].c", "value"), v(&doc, "r[1].e", "value")),
        (1.0, 4.0)
    );
    set(&mut doc, "n", "value", 2.0);
    assert_eq!(
        (v(&doc, "r[1].c", "value"), v(&doc, "r[2].c", "value")),
        (1.0, 4.0)
    );
}

const SNAPSHOT: &str = r#"<booleanInput name="show"><label>show</label></booleanInput>
<graph>
  <point name="P" x="1" y="2"/>
</graph>
<conditionalContent name="cc">
  <case condition="$show">
    <graph><point name="Q" COPY="$P"/></graph>
  </case>
  <else><graph><point name="Q" x="0" y="0"/></graph></else>
</conditionalContent>
<number name="qx">$cc.Q.x</number>"#;

/// A copy with state revealed after the reader moved its referent shows
/// where the referent was when it was revealed, and keeps it (COPIES-1.2);
/// closing and reopening the case does not take it again. A copy shows
/// where the referent is written.
#[test]
fn a_copy_with_state_is_made_when_first_shown() {
    for (kind, expect) in [("copyWithState", 5.0), ("copy", 1.0)] {
        let mut doc = load(&SNAPSHOT.replace("COPY", kind)).unwrap();
        no_errors(&doc);
        move_point(&mut doc, "P", 5.0, 5.0);
        set(&mut doc, "show", "value", 1.0);
        assert_eq!(v(&doc, "qx", "value"), expect, "{kind}");
        move_point(&mut doc, "P", 7.0, 7.0);
        assert_eq!(v(&doc, "qx", "value"), expect, "{kind}");
        set(&mut doc, "show", "value", 0.0);
        set(&mut doc, "show", "value", 1.0);
        assert_eq!(v(&doc, "qx", "value"), expect, "{kind}: reopened");
    }
}

/// Reload: a copy with state keeps its snapshot through a reload, even
/// when its referent changed after it was made, and is not made again
/// when its case next opens (ADR 0056, decision 6).
#[test]
fn a_copy_with_state_keeps_its_snapshot_through_a_reload() {
    let src = SNAPSHOT.replace("COPY", "copyWithState");
    let mut doc = load(&src).unwrap();
    move_point(&mut doc, "P", 5.0, 5.0);
    set(&mut doc, "show", "value", 1.0);
    move_point(&mut doc, "P", 7.0, 7.0);
    assert_eq!(v(&doc, "qx", "value"), 5.0);
    let saved = doc.save_state();
    let mut again = load(&src).unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!((v(&again, "P", "x"), v(&again, "qx", "value")), (7.0, 5.0));
    set(&mut again, "show", "value", 0.0);
    set(&mut again, "show", "value", 1.0);
    assert_eq!(v(&again, "qx", "value"), 5.0);
}

/// A copy with state made at load whose referent nobody changed after
/// saves nothing of its own, and a copy never shown saves nothing: each
/// takes its referent's state as restored.
#[test]
fn a_copy_with_state_saves_only_a_snapshot_that_differs() {
    let src = r#"<graph>
  <point name="P" x="1" y="2"/>
  <point name="Q" copyWithState="$P"/>
</graph>"#;
    let doc = load(src).unwrap();
    let saved = doc.save_state();
    assert!(saved.contains("\"state\":[]"), "{saved}");
    let mut doc = load(src).unwrap();
    move_point(&mut doc, "P", 3.0, 3.0);
    let saved = doc.save_state();
    let mut again = load(src).unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!((v(&again, "P", "x"), v(&again, "Q", "x")), (3.0, 1.0));

    // Never shown: restored and then shown, it takes the referent's
    // state then.
    let src = SNAPSHOT.replace("COPY", "copyWithState");
    let mut doc = load(&src).unwrap();
    move_point(&mut doc, "P", 5.0, 5.0);
    let saved = doc.save_state();
    let mut again = load(&src).unwrap();
    again.restore_state(&saved).unwrap();
    set(&mut again, "show", "value", 1.0);
    assert_eq!(v(&again, "qx", "value"), 5.0);
}

/// A copy of a computed prop holds the value it has when the copy is made
/// (COPIES-1.5, ADR 0056 decision 4).
#[test]
fn a_copy_of_a_computed_prop_holds_its_value() {
    let src = r#"<numberInput name="n" value="1"/>
<graph><point name="P" x="1" y="2"/></graph>
<number name="s">$P.x + $P.y</number>
<repeatForSequence name="r" length="$n">
  <number name="c" copy="$s.value"/>
</repeatForSequence>
<number name="d">2 $r[1].c</number>"#;
    let mut doc = load(src).unwrap();
    no_errors(&doc);
    assert_eq!(
        (v(&doc, "r[1].c", "value"), v(&doc, "d", "value")),
        (3.0, 6.0)
    );
    move_point(&mut doc, "P", 4.0, 2.0);
    assert_eq!(v(&doc, "r[1].c", "value"), 3.0);
    set(&mut doc, "n", "value", 2.0);
    assert_eq!(
        (v(&doc, "r[1].c", "value"), v(&doc, "r[2].c", "value")),
        (3.0, 6.0)
    );
}

/// A copy of an iteration's value, which holds no state of its own, reads
/// it as an extend does.
#[test]
fn a_copy_of_an_iteration_value_reads_it() {
    for kind in ["copy", "copyWithState"] {
        let doc = load(&format!(
            r#"<repeatForSequence name="r" from="3" to="4" valueName="i"><number name="n" {kind}="$i"/></repeatForSequence>"#
        ))
        .unwrap();
        no_errors(&doc);
        assert_eq!(
            (v(&doc, "r[1].n", "value"), v(&doc, "r[2].n", "value")),
            (3.0, 4.0),
            "{kind}"
        );
    }
}

const GROUP_SNAPSHOT: &str = r#"<booleanInput name="show"><label>show</label></booleanInput>
<graph name="g1">
  <group name="gr">
    <point name="P" x="1" y="2"/>
    <point name="Q" x="$P.x" y="5"/>
  </group>
</graph>
<graph name="g2">
  <conditionalContent name="cc">
    <case condition="$show"><group name="h" COPY="$gr"/></case>
    <else><group name="h"><point name="P" x="0" y="0"/><point name="Q" x="0" y="0"/></group></else>
  </conditionalContent>
</graph>
<number name="px">$cc.h.P.x</number>
<number name="qx">$cc.h.Q.x</number>"#;

/// A group copied into a case, from outside it (COPIES-1.2's snapshot idiom):
/// a copy with state shows the group as the reader left it when the case
/// first opens, and keeps it; a reference inside the copied part names the
/// copy's counterpart. A copy shows the group as written; an extend stays
/// linked.
#[test]
fn a_group_copied_into_a_case_is_a_snapshot() {
    for (kind, at_open, after_move) in [
        ("copyWithState", 5.0, 5.0),
        ("copy", 1.0, 1.0),
        ("extend", 5.0, 7.0),
    ] {
        let mut doc = load(&GROUP_SNAPSHOT.replace("COPY", kind)).unwrap();
        no_errors(&doc);
        move_point(&mut doc, "gr.P", 5.0, 5.0);
        set(&mut doc, "show", "value", 1.0);
        assert_eq!(v(&doc, "px", "value"), at_open, "{kind}");
        assert_eq!(v(&doc, "qx", "value"), at_open, "{kind}: Q reads its P");
        move_point(&mut doc, "gr.P", 7.0, 7.0);
        assert_eq!(v(&doc, "px", "value"), after_move, "{kind}");
        assert_eq!(v(&doc, "qx", "value"), after_move, "{kind}");
        if kind != "extend" {
            // The copy's P moves its own Q, not the group's.
            move_point(&mut doc, "cc.h.P", -1.0, -1.0);
            assert_eq!(v(&doc, "qx", "value"), -1.0, "{kind}");
            assert_eq!(
                (v(&doc, "gr.P", "x"), v(&doc, "gr.Q", "x")),
                (7.0, 7.0),
                "{kind}"
            );
        }
    }
}

/// The snapshot survives a reload.
#[test]
fn a_group_snapshot_survives_a_reload() {
    let src = GROUP_SNAPSHOT.replace("COPY", "copyWithState");
    let mut doc = load(&src).unwrap();
    move_point(&mut doc, "gr.P", 5.0, 5.0);
    set(&mut doc, "show", "value", 1.0);
    move_point(&mut doc, "gr.P", 7.0, 7.0);
    let saved = doc.save_state();
    let mut again = load(&src).unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!(
        (v(&again, "gr.P", "x"), v(&again, "px", "value")),
        (7.0, 5.0)
    );
}

/// A group copied into a case from another template: its `$ref` children
/// name its own parts, a reference out of it keeps its referent, and a
/// group in a repeat's iteration copies through the path that names it.
#[test]
fn a_group_copied_across_templates_reads_through_its_path() {
    let src = r#"<booleanInput name="show" prefill="true"><label>show</label></booleanInput>
<graph><point name="K" x="2" y="0"/></graph>
<group name="gr">
  <booleanInput name="b"><label>b</label></booleanInput>
  <boolean name="c">$b</boolean>
  <number name="k">$K.x</number>
</group>
<repeatForSequence name="r" from="1" to="2" valueName="v">
  <group name="it"><number name="n">10 $v</number></group>
</repeatForSequence>
<conditionalContent name="cc">
  <case condition="$show">
    <group name="h" copy="$gr"/>
    <group name="j" copy="$r[2].it"/>
  </case>
  <else>
    <group name="h"><booleanInput name="b"><label>b</label></booleanInput><boolean name="c">false</boolean><number name="k">0</number></group>
    <group name="j"><number name="n">0</number></group>
  </else>
</conditionalContent>"#;
    let mut doc = load(src).unwrap();
    no_errors(&doc);
    set(&mut doc, "cc.h.b", "value", 1.0);
    assert_eq!(
        (v(&doc, "cc.h.c", "value"), v(&doc, "gr.c", "value")),
        (1.0, 0.0)
    );
    assert_eq!(v(&doc, "cc.h.k", "value"), 2.0);
    move_point(&mut doc, "K", 6.0, 0.0);
    assert_eq!(v(&doc, "cc.h.k", "value"), 6.0);
    assert_eq!(v(&doc, "cc.j.n", "value"), 20.0);
}

/// A copy of an extend of a container takes what the whole chain writes:
/// the extend's referent's attributes too (ADR 0056).
#[test]
fn a_copy_of_an_extended_container_takes_the_chains_attributes() {
    for kind in ["copy", "copyWithState"] {
        let doc = load(&format!(
            r#"<graph name="g" xMax="5"><point name="A">(1,2)</point></graph>
<graph extend="$g" name="g2" xMin="-3"/>
<graph {kind}="$g2" name="g3"/>"#
        ))
        .unwrap();
        no_errors(&doc);
        assert_eq!(
            (
                v(&doc, "g3", "xMin"),
                v(&doc, "g3", "xMax"),
                v(&doc, "g3.A", "x")
            ),
            (-3.0, 5.0, 1.0),
            "{kind}"
        );
    }
}

/// A copy reached through a path (it sits in a case or an iteration, its
/// referent outside) takes the referent's math text when it is text
/// alone, `(1, 2)`, which reads the same from any template; and a copy
/// with state shown later starts where the reader left the referent
/// (COPIES-1.2).
#[test]
fn a_copy_through_a_path_takes_text_children() {
    for (kind, expect) in [
        ("copy", (1.0, 2.0)),
        ("copyWithState", (7.0, 8.0)),
        ("extend", (7.0, 8.0)),
    ] {
        let mut doc = load(&format!(
            r#"<graph><point name="P">(1,2)</point></graph>
<booleanInput name="b"><label>b</label></booleanInput>
<conditionalContent condition="$b"><graph><point name="Q" {kind}="$P"/></graph></conditionalContent>
<repeatForSequence name="r" length="1"><graph><point name="R" copy="$P"/></graph></repeatForSequence>"#
        ))
        .unwrap();
        no_errors(&doc);
        assert_eq!((v(&doc, "Q", "x"), v(&doc, "Q", "y")), (1.0, 2.0), "{kind}");
        assert_eq!((v(&doc, "r[1].R", "x"), v(&doc, "r[1].R", "y")), (1.0, 2.0));
        move_point(&mut doc, "P", 7.0, 8.0);
        set(&mut doc, "b", "value", 1.0);
        assert_eq!((v(&doc, "Q", "x"), v(&doc, "Q", "y")), expect, "{kind}");
    }
}

/// A copy with state of a math input, shown after the reader typed in
/// its referent, starts from what was typed (COPIES-1.2): the typed
/// expression is state a copy seeds, as a number input's value is.
#[test]
fn a_copy_with_state_of_a_math_input_takes_what_was_typed() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="1"><label>mi</label></mathInput>
<booleanInput name="b"><label>b</label></booleanInput>
<conditionalContent condition="$b"><mathInput name="m2" copyWithState="$mi"><label>m2</label></mathInput></conditionalContent>"#,
    )
    .unwrap();
    no_errors(&doc);
    type_into(&mut doc, "mi", "5");
    assert_eq!(v(&doc, "m2", "value"), 1.0);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(v(&doc, "m2", "value"), 5.0);
    type_into(&mut doc, "mi", "6");
    assert_eq!(v(&doc, "m2", "value"), 5.0);
}

/// A list input bound by its content to one math sees a list of one
/// entry (INTERACTION-1.7): typing two entries snaps back.
#[test]
fn a_list_input_bound_by_its_content_to_one_math_sees_one_entry() {
    let mut doc = load(
        r#"<math name="m">x</math><mathInput name="mi" list><label>l</label>$m</mathInput>
<p>$m</p>"#,
    )
    .unwrap();
    type_into(&mut doc, "mi", "y");
    let y = doc.value("m", "expr").unwrap();
    type_into(&mut doc, "mi", "y,z");
    assert_eq!(doc.value("m", "expr").unwrap(), y);
}

/// The text a path shows.
fn shows(doc: &cells_core::Document, path: &str) -> String {
    doc.rendered_text(doc.resolve_path(path).unwrap())
}

/// A copy of a repeat is the repeat rebuilt from its DoenetML
/// (COPIES-1.10): a bare `$r` shows its iterations again (#3425).
#[test]
fn a_bare_reference_to_a_repeat_rebuilds_it() {
    let doc = load(
        r#"<repeatForSequence name="rs" from="1" to="3" valueName="v"><number>$v</number></repeatForSequence>
<p name="p">$rs</p>
<p name="q"><repeat name="r" for="1 2" valueName="v">$v</repeat></p><p name="q2">$r</p>
<p name="l"><repeatForSequence name="ls" type="letters" from="a" to="c" valueName="v">$v</repeatForSequence></p><p name="l2">$ls</p>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(shows(&doc, "p"), "1, 2, 3");
    assert_eq!(shows(&doc, "q2"), "1, 2");
    assert_eq!(shows(&doc, "l2"), "a, b, c");
}

/// `copy="$r"` takes the attributes it writes, the referent's for the
/// rest, and adds its children to every iteration (COPIES-1.10).
#[test]
fn a_copy_of_a_repeat_writes_its_own_attributes_and_children() {
    let doc = load(
        r#"<p name="a"><repeatForSequence name="r" from="1" to="2" valueName="v"><number>$v</number></repeatForSequence></p>
<p name="b"><repeatForSequence copy="$r"><text>x</text></repeatForSequence></p>
<p name="c"><repeatForSequence copy="$r" to="3"/></p>
<p name="d"><repeat name="s" for="1 2" valueName="v">$v</repeat></p><p name="e"><repeat copy="$s"/></p>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(shows(&doc, "a"), "1, 2");
    assert_eq!(shows(&doc, "b"), "1x, 2x");
    assert_eq!(shows(&doc, "c"), "1, 2, 3");
    assert_eq!(shows(&doc, "e"), "1, 2");
}

/// A rebuilt repeat counts its own iterations: its count follows the
/// value the referent's does, and a copy's attribute replaces it; nothing
/// is shared with the referent's iterations.
#[test]
fn a_rebuilt_repeat_counts_its_own_iterations() {
    let mut doc = load(
        r#"<numberInput name="n" value="2"/>
<p name="a"><repeatForSequence name="r" length="$n" valueName="v" indexName="i">($v,$i)</repeatForSequence></p>
<p name="b">$r</p>
<p name="c"><repeatForSequence copy="$r" from="5"/></p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc, "b"), "(1,1), (2,2)");
    assert_eq!(shows(&doc, "c"), "(5,1), (6,2)");
    set(&mut doc, "n", "value", 3.0);
    assert_eq!(shows(&doc, "a"), "(1,1), (2,2), (3,3)");
    assert_eq!(shows(&doc, "b"), "(1,1), (2,2), (3,3)");
    assert_eq!(shows(&doc, "c"), "(5,1), (6,2), (7,3)");
}

/// A copy of a repeat inside that repeat would rebuild itself without
/// end: an error. An extend of a repeat is the repeat rebuilt where it
/// stands (REFERENCES-1.9).
#[test]
fn a_repeat_copy_inside_itself_is_refused_and_an_extend_is_made() {
    let doc = load(r#"<repeatForSequence name="r" from="1" to="2"><p>$r</p></repeatForSequence>"#)
        .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-e0005"),
        "{:?}",
        doc.diagnostics()
    );
    let doc = load(
        r#"<repeatForSequence name="r" from="1" to="2" valueName="v">$v</repeatForSequence><repeatForSequence name="e" extend="$r"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(shows(&doc, "e"), "1, 2");
}

/// A copy of a container holding a repeat whose items follow its table
/// (ADR 0091: a `<sequence>` whose count follows a value, a `<lorem>`)
/// wires its own items: it stopped the compile ("never defined") before
/// (CORE-REQUESTS row 13). A module copy's own attribute sets its count.
#[test]
fn a_copy_holding_a_structural_sequence_counts_its_own() {
    for src in [
        r#"<section name="a"><number name="n">2</number><sequence name="s" from="1" to="$n"/></section><section copy="$a" name="b"/>"#,
        r#"<section name="a"><number name="n">2</number><lorem name="s" generateWords="$n"/></section><section copy="$a" name="b"/>"#,
    ] {
        let doc = load(src).unwrap();
        no_errors(&doc);
    }
    let doc = load(
        r#"<module name="mod"><moduleAttributes><number name="n">3</number></moduleAttributes><sequence name="s" from="1" to="$n"/></module><module copy="$mod" name="m2" n="4"/>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(v(&doc, "mod.s", "numComponents"), 3.0);
    assert_eq!(v(&doc, "m2.s", "numComponents"), 4.0);
}

/// A bare `$s` of a sequence whose count follows a value shows its
/// entries, following its count (#3015, CORE-REQUESTS row 13).
#[test]
fn a_bare_reference_to_a_structural_sequence_shows_it() {
    let mut doc = load(
        r#"<numberInput name="n" value="2"/><sequence name="s" from="1" to="$n"/><p name="p">$s</p>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1, 2");
    set(&mut doc, "n", "value", 3.0);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1, 2, 3");
}

/// An extend of a hint or of a collapsible section opens and closes on its
/// own (hint.extend, section.extend, #4133, CORE-REQUESTS row 49): its
/// open state starts as its source's DoenetML starts it, and is its own.
#[test]
fn an_extended_hint_or_section_opens_on_its_own() {
    let mut doc = load(
        r#"<hint name="h"><p>x</p></hint><hint name="g" extend="$h"/>
           <section name="s" collapsible><p>y</p></section><section name="t" extend="$s"/>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!((v(&doc, "h", "open"), v(&doc, "g", "open")), (0.0, 0.0));
    set(&mut doc, "g", "open", 1.0);
    assert_eq!((v(&doc, "h", "open"), v(&doc, "g", "open")), (0.0, 1.0));
    assert_eq!(
        (v(&doc, "s", "openState"), v(&doc, "t", "openState")),
        (1.0, 1.0)
    );
    set(&mut doc, "t", "openState", 0.0);
    assert_eq!(
        (v(&doc, "s", "openState"), v(&doc, "t", "openState")),
        (1.0, 0.0)
    );
}

/// A bare `$c` of a collect shows copies of what it gathers, as the
/// collect itself does (CORE-REQUESTS row 97): `Again: y, z.`.
#[test]
fn a_bare_reference_to_a_collect_shows_what_it_gathers() {
    let doc = cells_core::testing::test_utils::load(
        r#"<section name="s"><math>y</math><math>z</math></section><p name="a">Collected: <collect componentType="math" from="$s" name="c"/>.</p><p name="b">Again: $c.</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells")),
        "{:?}",
        doc.diagnostics()
    );
    let text = |p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert_eq!(text("a"), "Collected: y, z.");
    assert_eq!(text("b"), "Again: y, z.");
}

/// A copy of an answer whose content is a bare `<when>` loads, in a
/// copied group too (#4591): its clone of the `<when>` has a plan.
#[test]
fn a_copy_of_an_answer_holding_a_bare_when_loads() {
    for src in [
        r#"<answer name="ans"><when>true</when></answer><answer name="c" copy="$ans"/>"#,
        r#"<mathInput name="x"/><answer name="ans"><when>$x = 1</when></answer><answer name="c" copy="$ans"/>"#,
        r#"<group name="g"><answer name="ans"><when>true</when></answer></group><group copy="$g"/>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind != DiagnosticKind::Error),
            "{src}: {:?}",
            doc.diagnostics()
        );
    }
}

/// A copy of a section holding a repeat whose count is read through a
/// reference follows its own count (#4645, COPIES-1.10): typing into the
/// copy's input grows the copy's repeat alone, and the source's own input
/// grows the source's alone.
#[test]
fn a_copy_of_a_section_holding_a_repeat_follows_its_own_count() {
    let src = r#"<section name="sec1"><mathInput name="n" prefill="1"/><repeatForSequence valueName="v" length="$n" name="r"><math>$v</math></repeatForSequence></section><section name="sec3" copy="$sec1"/>"#;
    let mut doc = load(src).unwrap();
    no_errors(&doc);
    assert_eq!(v(&doc, "sec1.r", "count"), 1.0);
    assert_eq!(v(&doc, "sec3.r", "count"), 1.0);
    type_into(&mut doc, "sec3.n", "2");
    assert_eq!(v(&doc, "sec1.r", "count"), 1.0);
    assert_eq!(v(&doc, "sec3.r", "count"), 2.0);
    assert_eq!(v(&doc, "sec3.r[2].v", "value"), 2.0);
    type_into(&mut doc, "sec1.n", "3");
    assert_eq!(v(&doc, "sec1.r", "count"), 3.0);
    assert_eq!(v(&doc, "sec3.r", "count"), 2.0);
}

/// A copy with state of an input made while the reader types in its
/// source starts with the edit entered; the source keeps its edit
/// (ADR 0056, amended; #4433). A source disabled by what its copy enters
/// enters its edit too, and a reload keeps all of it.
#[test]
fn a_copy_with_state_made_as_the_reader_types_starts_with_the_edit_entered() {
    let text_src = r#"<textInput name="ti" prefill="a"/><conditionalContent name="cc"><case condition="$ti.immediateValue = b"><textInput name="c" copyWithState="$ti"/><p name="pc">$c</p></case></conditionalContent><p name="p">$ti</p>"#;
    let mut doc = cells_core::testing::test_utils::load(text_src).unwrap();
    let ti = doc.resolve_path("ti").unwrap();
    let id = doc.typed_text("b");
    doc.act(ti, "updateImmediateValue", &[id]);
    assert_eq!(common::text(&doc, "pc"), "b");
    assert_eq!(common::text(&doc, "p"), "a");

    let math_src = r#"<mathInput name="mi" prefill="1" disabled="$cc.c.value > 3"/><graph><point name="P">(0,0)</point></graph><conditionalContent name="cc"><case condition="$P.x > 1"><mathInput name="c" copyWithState="$mi"/></case></conditionalContent><p name="p">$mi</p>"#;
    let mut doc = cells_core::testing::test_utils::load(math_src).unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    let h = doc.parse_math_latex_for(mi, "4").unwrap();
    let id = doc.typed_text("4");
    doc.act(mi, "updateImmediateValue", &[h, id]);
    common::move_point(&mut doc, "P", 2.0, 0.0);
    assert_eq!(common::text(&doc, "cc.c"), "4");
    assert_eq!(common::text(&doc, "p"), "4");
    assert_eq!(common::v(&doc, "mi", "disabled"), 1.0);
    let saved = doc.save_state();
    let mut fresh = cells_core::testing::test_utils::load(math_src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(common::text(&fresh, "p"), "4");
    assert_eq!(common::v(&fresh, "mi", "disabled"), 1.0);
    assert_eq!(fresh.save_state(), saved);
}

/// A list of a repeat over a collect of inputs reads each input's value
/// as the math it is, not its handle, and an extend of the group holding
/// it shows the same values, the repeat's item standing for the input it
/// names (#3868, lists.md).
#[test]
fn a_list_of_a_repeat_over_collected_inputs_reads_their_maths_and_extends() {
    let src = r#"<p name="src"><mathInput name="a" prefill="x"/><mathInput name="b" prefill="y"/></p><collect name="col" componentType="mathInput" from="$src"/><group name="al1"><p name="p1"><list type="math"><repeat for="$col" valueName="v">$v.value</repeat></list></p></group><group name="al1b" extend="$al1"/>"#;
    let mut doc = load(src).unwrap();
    no_errors(&doc);
    assert_eq!(common::text(&doc, "p1"), "x, y");
    assert_eq!(common::text(&doc, "al1b"), "x, y");
    type_into(&mut doc, "a", "u");
    assert_eq!(common::text(&doc, "p1"), "u, y");
    assert_eq!(common::text(&doc, "al1b"), "u, y");
}

/// A bare reference to a group from inside a repeat's iteration, or into
/// an iteration by a literal index, copies the group as one in its own
/// template does (REFERENCES-1.3), not refused as uncopyable.
#[test]
fn a_bare_group_reference_across_a_repeat_shows_the_group() {
    for (src, shown) in [
        (
            r#"<group name="outer"><text>o</text></group><p name="p"><repeat for="1 2" valueName="v">[$outer]</repeat></p>"#,
            "[o], [o]",
        ),
        (
            r#"<p name="p"><repeat for="1 2" valueName="v" name="r"><group name="g"><text>a$v</text></group></repeat>[$r[2].g]</p>"#,
            "a1, a2[a2]",
        ),
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| !d.code.starts_with("cells-")),
            "{src}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            shown,
            "{src}"
        );
    }
}

/// A name every case declares as a collection of one item type, read
/// whole, is copied case by case (ADR 0143, decision 3, #3840): a repeat
/// beside a select of several shows the shown case's items, and two
/// repeats each case's iterations.
#[test]
fn a_collection_every_case_declares_is_shown_case_by_case() {
    let mut doc = load(
        r#"<booleanInput name="bi" prefill="true"/><conditionalContent name="cc"><case condition="$bi"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><math>3</math></option><option><math>3</math></option></select></else></conditionalContent><p name="p">$cc.x</p><p name="q"><group copy="$cc.x"/></p>"#,
    )
    .unwrap();
    no_errors(&doc);
    let text =
        |doc: &cells_core::Document, p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert_eq!(text(&doc, "p"), "1, 2");
    assert_eq!(text(&doc, "q"), "1, 2");
    set(&mut doc, "bi", "value", 0.0);
    // A select's picks join with no separator in this text (the page
    // shows them as a list).
    assert_eq!(text(&doc, "p").replace(", ", ""), "33");
}

/// A prop of a name every case declares as a collection is the shown
/// case's (`$cc.x.numItems`), and collections of item types that join at
/// nothing are the every-branch error, naming the item types (ADR 0143,
/// decision 2, #3840).
#[test]
fn a_collection_every_case_declares_is_compared_by_its_items() {
    let mut doc = load(
        r#"<booleanInput name="bi" prefill="true"/><conditionalContent name="cc"><case condition="$bi"><repeat name="x" for="1 2 3" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><math>3</math></option><option><math>3</math></option></select></else></conditionalContent><number name="n">$cc.x.numItems</number>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(v(&doc, "n", "value"), 3.0);
    set(&mut doc, "bi", "value", 0.0);
    assert_eq!(v(&doc, "n", "value"), 2.0);
    let doc = load(
        r#"<conditionalContent name="cc"><case condition="true"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><text>a</text></option><option><text>b</text></option></select></else></conditionalContent><p>$cc.x</p>"#,
    )
    .unwrap();
    let d = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "doenet-e0094")
        .expect("the every-branch error");
    assert!(
        d.message.contains("`<math>`") && d.message.contains("`<text>`"),
        "{}",
        d.message
    );
}

/// Collections of item types that join at nothing, read by index, are the
/// every-branch error at the reference, as read whole (ADR 0143,
/// decision 2, #3840); their numItems is still read in the shown case.
#[test]
fn an_index_into_collections_whose_items_differ_is_the_every_branch_error() {
    let doc = load(
        r#"<conditionalContent name="cc"><case condition="false"><select name="x" numToSelect="2"><option><math>a</math></option><option><math>b</math></option></select></case><else><select name="x" numToSelect="2"><option><text>a</text></option><option><text>b</text></option></select></else></conditionalContent><p name="p">$cc.x[1]</p><number name="n">$cc.x.numItems</number>"#,
    )
    .unwrap();
    let d = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "doenet-e0094")
        .expect("the every-branch error");
    assert!(d.message.starts_with("`$cc.x[1]`"), "{}", d.message);
    assert_eq!(v(&doc, "n", "value"), 2.0);
}

/// A copy of a math in error, and a copy of that copy, is missing: it
/// shows the blank, and the error is reported once, at its cause
/// (DIAGNOSTICS-2.5, VALUES-1.2, #3668).
#[test]
fn a_copy_of_a_math_in_error_is_missing() {
    let doc =
        load(r#"<math name="m">1, 2</math><math copy="$m" name="c"/><math copy="$c" name="c2"/>"#)
            .unwrap();
    for name in ["c", "c2"] {
        let c = doc.resolve_path(name).unwrap();
        assert_eq!(
            doc.component_type(c),
            cells_core::components::ComponentType::Math,
            "{name}"
        );
        assert_eq!(shows(&doc, name), "＿", "{name}");
    }
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0098"]);
}

/// An index into a name every case declares as a collection of one item
/// type is read in the shown case: an iteration of its repeat, a pick of
/// its select (ADR 0143, decision 3, #3840).
#[test]
fn an_index_into_a_collection_every_case_declares_is_read_in_the_shown_case() {
    let mut doc = load(
        r#"<booleanInput name="bi" prefill="true"/><conditionalContent name="cc"><case condition="$bi"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><math>3</math></option><option><math>3</math></option></select></else></conditionalContent><p name="p">$cc.x[2]</p>"#,
    )
    .unwrap();
    no_errors(&doc);
    let text = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(text(&doc), "2");
    set(&mut doc, "bi", "value", 0.0);
    assert_eq!(text(&doc), "3");
}

/// A name every case declares as a typed list of one type is read
/// through its stand-in, not copied case by case: an extend of an
/// iteration holding it loads (#3840, a panic cloning a case copy).
#[test]
fn an_extend_of_an_iteration_holding_a_typed_list_every_case_declares_loads() {
    let doc = load(
        r#"<boolean name="b"/><conditionalContent name="cc"><case condition="$b"><list name="x" type="math">1 2 3</list></case><else><list name="x" type="math">4 5</list></else></conditionalContent><repeat name="r" for="1" valueName="v">$cc.x</repeat><group name="e" extend="$r[1]"/>"#,
    );
    assert!(doc.is_ok());
}

#[test]
fn a_point_s_xs_is_a_list_of_as_many_coordinates_as_it_has() {
    // #2989: `$P.xs` of a point of two is two entries, in a list's
    // content, an extend and a copy of it, and to a count and a sum.
    let mut doc = cells_core::testing::test_utils::load(
        r#"<graph><point name="P">(1,2)</point></graph>
        <p name="b"><list name="ex" extend="$P.xs"/></p>
        <p name="c"><list name="cx" copy="$P.xs"/></p>
        <p name="d"><count>$P.xs</count> <sum>$P.xs</sum></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "b"), "1, 2");
    assert_eq!(common::text(&doc, "c"), "1, 2");
    assert_eq!(common::text(&doc, "d"), "2 3");
    common::move_point(&mut doc, "P", 5.0, 6.0);
    assert_eq!(common::text(&doc, "b"), "5, 6");
    // The copy holds the values it was made with (COPIES-1.5).
    assert_eq!(common::text(&doc, "c"), "1, 2");
}

/// An index after a conditional each case of which shows a repeat or a
/// select of several is read in the shown case, and a repeat made from
/// what a choice shows is `doenet-e0071` (ADR 0143, #4584, #3840).
#[test]
fn an_index_after_a_conditional_of_collections_is_read_in_the_shown_case() {
    let mut doc = load(
        r#"<booleanInput name="bi" prefill="true"/><conditionalContent name="cc"><case condition="$bi"><repeat for="5 6" valueName="v"><math>$v</math></repeat></case><else><select numToSelect="2"><option><math>7</math></option><option><math>7</math></option></select></else></conditionalContent><p name="p">$cc[2]</p><repeat extend="$cc[1]"/>"#,
    )
    .unwrap();
    let text = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(text(&doc), "6");
    set(&mut doc, "bi", "value", 0.0);
    assert_eq!(text(&doc), "7");
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert_eq!(codes, ["doenet-e0071"]);
}

/// An index after a conditional is checked against every case's entries:
/// a literal one case has is no error though another case's math has no
/// entries, and reads the shown case's (#4584, DIAGNOSTICS-2.7).
#[test]
fn an_index_after_a_conditional_is_checked_against_every_case() {
    let doc = load(
        r#"<conditionalContent name="c1"><case condition="false"><math>1</math></case><else name="e2"><math>(5,6)</math></else></conditionalContent><conditionalContent name="cc2"><case condition="false"><math>3</math></case><else copy="$e2"/></conditionalContent><p name="q">$cc2[1]</p><conditionalContent name="cc3"><case condition="false"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent><p name="r">$cc3[3]</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("q").unwrap()), "5");
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert_eq!(codes, ["cells-no-entry"], "{:?}", doc.diagnostics());
}

#[test]
fn a_value_typed_into_an_entry_of_a_list_extending_xs_reaches_the_point() {
    // #2989: an entry of a math list reading a point's coordinate is its
    // number as math, which a write through the list lands on.
    let mut doc = cells_core::testing::test_utils::load(
        r#"<point name="P">(1, 2)</point><p name="a"><list name="l" extend="$P.xs"/></p>
        <mathInput name="mi" bindValueTo="$l[2]"/>"#,
    )
    .unwrap();
    common::type_into(&mut doc, "mi", "7");
    assert_eq!(common::v(&doc, "P", "y"), 7.0);
    assert_eq!(common::text(&doc, "a"), "1, 7");
}

/// An attribute a copy takes from its source and that names what was copied
/// with it names the copy's (COPIES-1.4, COPIES-1.9), a setting and a pair
/// of spacings too; an extend's is the source's.
#[test]
fn an_attribute_a_copy_takes_names_what_was_copied_with_it() {
    let mut doc = load(
        r#"<graph name="g" xMin="-$n" grid="$m $m"><number name="m">$n</number><text name="u">a</text><mathInput name="n" prefill="2"/></graph>
<graph name="j" copy="$g" yMin="-3"/><graph name="k" copy="$g"/><graph name="c" copy="$k" yMin="-3"/><graph name="h" extend="$g" yMin="-3"/>"#,
    )
    .unwrap();
    let all = |doc: &cells_core::Document| {
        ["g", "j", "k", "c", "h"].map(|n| (v(doc, n, "xMin"), v(doc, n, "xGridSpacing")))
    };
    let (two, five, three) = ((-2.0, 2.0), (-5.0, 5.0), (-3.0, 3.0));
    assert_eq!(all(&doc), [two; 5]);
    type_into(&mut doc, "g.n", "5");
    assert_eq!(all(&doc), [five, two, two, two, five]);
    type_into(&mut doc, "j.n", "3");
    assert_eq!(all(&doc), [five, three, two, two, five]);
}

/// A graph's settings it doesn't write are its referent's, for an extend and
/// a copy that write another attribute (REFERENCES-1.5, COPIES-1.9).
#[test]
fn a_setting_not_written_is_the_referents() {
    let doc = load(
        r#"<graph name="g" grid="1 2" xLabelPosition="left" displayMode="inline"><point/></graph><graph name="h" extend="$g" identicalAxisScales/><graph name="i" extend="$h" yMin="-3"/><graph name="j" copy="$h" xLabelPosition="right"/><graph name="d" extend="$g" grid="dense"/>
<p name="p">$g.xLabelPosition $h.xLabelPosition $i.xLabelPosition $j.xLabelPosition $j.displayMode $i.displayMode</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "left left left right inline inline");
    for n in ["g", "h", "i", "j"] {
        assert_eq!(
            (v(&doc, n, "xGridSpacing"), v(&doc, n, "yGridSpacing")),
            (1.0, 2.0),
            "{n}"
        );
    }
    assert!(v(&doc, "d", "xGridSpacing").is_nan());
}

/// A `styleNumber` that names a module's attribute is the copy's, given or
/// typed, and an expression of it too (COPIES-1.4).
#[test]
fn a_style_number_in_a_module_copy_reads_the_copys_attribute() {
    let doc = load(
        r#"<module name="b"><moduleAttributes><number name="color">2</number></moduleAttributes><graph><circle name="c" styleNumber="$color"/><circle name="e" styleNumber="$color+2"/></graph></module><module name="m" copy="$b" color="1"/><module name="d" copy="$b"/>"#,
    )
    .unwrap();
    let style = |n: &str| doc.style_number(doc.resolve_path(n).unwrap()).0;
    assert_eq!(
        ["b.c", "b.e", "m.c", "m.e", "d.c", "d.e"].map(style),
        [2.0, 4.0, 1.0, 3.0, 2.0, 4.0]
    );
}

/// SAVING-2.1 (#3800): what a reader wrote to a `copyWithState` in an
/// iteration made after the load is kept through a reload, and an
/// iteration's snapshot not written is kept too.
#[test]
fn a_write_to_a_copy_in_an_iteration_added_later_survives_a_reload() {
    let source = r#"<mathInput name="n" prefill="1"><label>n</label></mathInput>
        <repeatForSequence valueName="v" length="$n" name="r"><graph decorative><point name="P">(<number copyWithState="$n"/>, <number copyWithState="$v"/>)</point></graph></repeatForSequence>
        <p name="p">$r[1].P $r[2].P $r[3].P</p>"#;
    let mut doc = load(source).unwrap();
    common::type_into(&mut doc, "n", "3");
    assert_eq!(common::text(&doc, "p"), "(1, 1) (3, 2) (3, 3)");
    common::set(&mut doc, "r[3].P", "x", 7.0);
    assert_eq!(common::text(&doc, "p"), "(1, 1) (3, 2) (7, 3)");
    let saved = doc.save_state();
    let mut again = load(source).unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!(common::text(&again, "p"), "(1, 1) (3, 2) (7, 3)");
    assert_eq!(again.save_state(), saved);
}

/// COPIES-1.5, INHERITANCE-2.3 (#3803): a copy of a value a tag generates
/// holds the value it had when it was made, isn't fixed, takes a change,
/// and keeps it through a reload.
#[test]
fn a_copy_of_a_generated_value_holds_its_own() {
    let source = r#"<mathInput name="n" prefill="1"><label>n</label></mathInput>
        <sequence name="s" from="$n" length="3"/><number name="c" copy="$s[1]"/>
        <repeatForSequence name="r" from="$n" length="2" valueName="v"><number name="d" copyWithState="$v"/></repeatForSequence>
        <mathInput name="ic" bindValueTo="$c"><label>c</label></mathInput>
        <mathInput name="id" bindValueTo="$r[2].d"><label>d</label></mathInput>
        <number name="held" copy="$s[1]" fixed/><number name="linked" extend="$s[1]"/>
        <p name="p">$c|$r[1].d|$r[2].d|$held|$linked|$c.fixed|$held.fixed</p>"#;
    let mut doc = load(source).unwrap();
    assert_eq!(common::text(&doc, "p"), "1|1|2|1|1|false|true");
    common::type_into(&mut doc, "n", "4");
    assert_eq!(common::text(&doc, "p"), "1|1|2|1|4|false|true");
    common::set(&mut doc, "ic", "value", 9.0);
    common::set(&mut doc, "id", "value", 8.0);
    assert_eq!(common::text(&doc, "p"), "9|1|8|1|4|false|true");
    let saved = doc.save_state();
    let mut again = load(source).unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!(common::text(&again, "p"), "9|1|8|1|4|false|true");
}

/// A number copied from a math is the number the math is, never the handle
/// its cell holds.
#[test]
fn a_number_copied_from_a_math_is_its_number() {
    let doc = load(
        r#"<number name="q">4</number><math name="m">$q+1</math>
        <repeat name="r" for="1 $q" valueName="v"><number name="c" copy="$v"/></repeat>
        <number name="d" copy="$m.value"/><p name="p">$r[1].c|$r[2].c|$d</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "1|4|5");
}

/// What is typed into a copy of a repeat's value is kept through a reload,
/// in an iteration added after the load too (#3803, #3800).
#[test]
fn a_copy_typed_into_in_an_iteration_added_later_survives_a_reload() {
    for copy in ["copy", "copyWithState"] {
        let source = format!(
            r#"<mathInput name="n" prefill="1"><label>n</label></mathInput>
            <repeatForSequence name="r" length="$n" valueName="v"><number name="d" {copy}="$v"/><mathInput name="a" bindValueTo="$d"><label>a</label></mathInput></repeatForSequence>
            <p name="q">$r[1].d|$r[2].d|$r[3].d</p>"#
        );
        let mut doc = load(&source).unwrap();
        common::type_into(&mut doc, "n", "3");
        assert_eq!(common::text(&doc, "q"), "1|2|3", "{copy}");
        common::set(&mut doc, "r[3].a", "value", 7.0);
        assert_eq!(common::text(&doc, "q"), "1|2|7", "{copy}");
        let saved = doc.save_state();
        let mut again = load(&source).unwrap();
        again.restore_state(&saved).unwrap();
        assert_eq!(common::text(&again, "q"), "1|2|7", "{copy}");
        common::type_into(&mut again, "n", "1");
        common::type_into(&mut again, "n", "3");
        assert_eq!(common::text(&again, "q"), "1|2|7", "{copy}");
    }
}

/// The other props of a copy or an extend of one value (a sequence's entry,
/// a value prop) are read from that value, loaded as the viewer loads,
/// pruned to what is shown.
#[test]
fn the_props_of_a_copied_value_are_its_own() {
    for link in ["copy", "copyWithState", "extend"] {
        for (source, tag, of, reads, shows) in [
            (
                r#"<sequence name="s" type="letters" from="a" to="c"/>"#,
                "text",
                "$s[2]",
                "$c.text|$c.numCharacters|$c.numWords|$c.numListItems|$c.math",
                "b|1|1|1|b",
            ),
            (
                r#"<text name="t">4 5</text>"#,
                "text",
                "$t.value",
                "$c|$c.numCharacters|$c.numWords|$c.number",
                "4 5|3|2|20",
            ),
            (
                r#"<sequence name="s" from="3" length="2"/>"#,
                "number",
                "$s[1]",
                "$c.value|$c.text|$c.latex|$c.math",
                "3|3|3|3",
            ),
            (
                r#"<sequence name="s" from="3" length="2"/>"#,
                "math",
                "$s[1]",
                "$c.value|$c.text|$c.latex|$c.number|$c.isNumber|$c.numDimensions",
                "3|3|3|3|true|1",
            ),
            (
                r#"<boolean name="b">true</boolean>"#,
                "boolean",
                "$b.value",
                "$c|$c.text",
                "true|true",
            ),
        ] {
            // Each read alone too, so that nothing else keeps its cells.
            let alone = reads.split('|').zip(shows.split('|'));
            for (read, show) in alone.chain([(reads, shows)]) {
                let src =
                    format!(r#"{source}<p name="p">{read}</p><{tag} name="c" {link}="{of}"/>"#);
                let doc = load(&src).unwrap();
                assert_eq!(common::text(&doc, "p"), show, "{src}");
            }
        }
    }
}

/// A copy of a math's value (COPIES-1.5, #3477) keeps the math it was made
/// with, and one written to what was written, through a reload.
#[test]
fn a_copy_of_a_maths_value_is_kept_through_a_reload() {
    let src = r#"<math name="m" simplify>x+x</math><mathInput name="mi" bindValueTo="$m"/>
<math name="c" copy="$m.value"/><math name="d" copy="$m.value"/><mathInput name="di" bindValueTo="$d"/>
<text name="t">$m|$c|$d|$c.simplify</text>"#;
    let mut doc = load(src).unwrap();
    no_errors(&doc);
    assert_eq!(text(&doc, "t"), "2 x|2 x|2 x|full");
    type_into(&mut doc, "mi", "z");
    type_into(&mut doc, "di", "w+1");
    assert_eq!(text(&doc, "t"), "z|2 x|w + 1|full");
    let saved = doc.save_state();
    let mut again = load(src).unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!(text(&again, "t"), "z|2 x|w + 1|full");
}

/// A copy that can't be made (by an index that changes, of what holds a
/// `<select>`) is an error at it, and what it is of shows whole: the clones
/// of a bare `$h` in that, made first, died with the copy, and the load
/// panicked.
#[test]
fn a_copy_that_fails_leaves_what_it_copies_whole() {
    for how in ["extend", "copy", "copyWithState"] {
        for tag in ["group", "module"] {
            let doc = cells_core::testing::test_utils::load(&format!(
                r#"<mathInput name="n" prefill="1"><label>n</label></mathInput>
                   <repeat name="r" for="1 2"><{tag} name="g"><group name="h"><p name="x">x</p></group>$h<select numToSelect="2">a b c</select></{tag}></repeat>
                   <{tag} {how}="$r[$n].g"/>"#
            ))
            .unwrap();
            let codes: Vec<&str> = (doc.diagnostics().iter())
                .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                .map(|d| d.code)
                .collect();
            assert_eq!(codes, ["cells-unsupported"], "{tag} {how}");
            for g in ["r[1].g", "r[2].g"] {
                let shown = doc.rendered_text(doc.resolve_path(g).unwrap());
                assert!(shown.starts_with("xx"), "{tag} {how}: {shown}");
            }
        }
    }
}

/// A math in a copied paragraph is read as the original is: a list in
/// brackets as its items there (LISTS-2.9), a text as LaTeX.
#[test]
fn a_copied_maths_references_are_read_as_the_originals_are() {
    for list in [
        r#"<list name="l">1 2 3</list>"#,
        r#"<sequence name="l" to="$n"/>"#,
        r#"<repeatForSequence name="l" to="$n" valueName="v"><number>$v</number></repeatForSequence>"#,
    ] {
        let doc = load(&format!(
            r#"<number name="n">3</number><mathInput name="mi" bindValueTo="$n"/>
               <p name="p">{list} <math>($l)</math> <math>{{$l}}</math> <math>f($l)</math> <math>max($l)</math> <number>max($l)</number></p>
               <p name="c" copy="$p"/><p name="e" extend="$p"/>"#
        ))
        .unwrap();
        no_errors(&doc);
        let shows = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
        assert_eq!(shows("c"), shows("p"), "{list}");
        assert_eq!(shows("e"), shows("p"), "{list}");
        assert!(
            shows("p").contains("(1, 2, 3) {1, 2, 3} f(1, 2, 3)"),
            "{}",
            shows("p")
        );
    }
    let doc = load(
        r#"<p name="p"><math name="m">x^2</math> <math>$m.latex</math> <text name="t">\frac{x}{2}</text> <math format="latex">$t+1</math></p><p name="c" copy="$p"/>"#,
    )
    .unwrap();
    let shows = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(shows("c"), shows("p"));
}

/// An extend or a copy of a math in a repeat, whose text a group's content
/// or an evaluation is written into, reads what that text names: it named
/// the references as planned in the repeat, and the load panicked.
#[test]
fn a_math_in_a_repeat_with_content_written_in_is_extended() {
    let doc = load(
        r#"<group name="g"><number>3</number> + <number>4</number></group>
           <repeat name="r" for="5" valueName="v"><function name="f">x$v</function><math name="m">$$f(y)+$g$v</math></repeat>
           <p><math name="e" extend="$r[1].m"/> <math name="c" copy="$r[1].m"/></p>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(text(&doc, "r[1].m"), "5 y + 3 + 4 * 5");
    assert_eq!(text(&doc, "e"), text(&doc, "r[1].m"));
    assert_eq!(text(&doc, "c"), text(&doc, "r[1].m"));
}

/// A repeat made from an entry of a `<list>` is an error at the repeat that
/// names both, as one made from a property is, not an error at the index
/// that says the list has no entries (COPIES-2.4, #4992).
#[test]
fn a_repeat_made_from_a_lists_entry_is_an_error_at_the_repeat() {
    let doc = load(
        r#"<list name="l" type="number">1 2</list><p name="p"><repeat extend="$l[2]"/>|after</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains("`<repeat>`") && errors[0].contains("$l[2]"),
        "{errors:?}"
    );
}

/// A copy of an extend of an entry by a literal index, of a collect or of
/// a list of components, takes what is written on the component at that
/// entry, as a copy of the entry itself does (COPIES-1.9,
/// INHERITANCE-1.6, #3844).
#[test]
fn a_copy_of_an_extend_of_an_entry_takes_what_the_entrys_source_writes() {
    let doc = load(
        r#"<graph name="g"><vector name="v" headDraggable="false">(1,2)</vector></graph>
<collect name="cv" componentType="vector" from="$g" />
<list name="lv"><vector headDraggable="false" tailDraggable="false">(3,4)</vector></list>
<graph><vector name="EV" extend="$cv[1]" /><vector name="UV" copy="$EV" />
<vector name="L" extend="$lv[1]"/><vector name="M" copy="$L"/></graph>
<p name="p">$EV.headDraggable $UV.headDraggable $UV.tailDraggable|$M.headDraggable $M.tailDraggable|$UV $M</p>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "false false true|false false|(1, 2) (3, 4)"
    );
}

/// A copy of an entry of a list of components is fixed as that component
/// writes it, not as a group around the list sets it; an extend is fixed
/// as the component is (INHERITANCE-1.7, #4995).
#[test]
fn a_copy_of_an_entry_is_not_fixed_by_the_group_around_its_list() {
    let doc = load(
        r#"<setup><group fixed><list type="boolean" name="gl"><boolean>true</boolean></list><list type="math" name="gm"><math>1</math></list></group><list name="wl" type="boolean"><boolean fixed>true</boolean></list></setup>
<p><boolean name="e5" extend="$gl[1]"/> <boolean name="e6" copy="$gl[1]"/> <math name="m5" extend="$gm[1]"/> <math name="m6" copy="$gm[1]"/> <boolean name="w" copy="$wl[1]"/></p>
<p name="p">$e5.fixed $e6.fixed $m5.fixed $m6.fixed $w.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "true false true false true"
    );
}
