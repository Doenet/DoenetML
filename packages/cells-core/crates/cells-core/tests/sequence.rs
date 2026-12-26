//! Sequences (ADR 0041): one index rule on every ordered collection. An
//! index names an entry when it is an integer from 1 to the count, and
//! otherwise the missing value; a cell may be the index wherever a
//! literal may. A literal past the entries an element is written with is
//! an error at load: the reference can never give anything (DIAGNOSTICS-2.7, ADR 0105
//! §3).

mod common;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::text;
use common::*;

fn nan(doc: &cells_core::Document, name: &str) -> bool {
    v(doc, name, "value").is_nan()
}

/// Step 1's document: `$P[$k]` on a two-dimensional point reads the
/// chosen coordinate, or the missing value past them; `$P[3]`, `$P[0]`,
/// `$P[-1]` and `$P[2.5]`, which can never name one, are errors at load
/// (DIAGNOSTICS-2.7).
#[test]
fn a_point_is_a_sequence_of_its_coordinates() {
    let mut doc = load(
        r#"<numberInput name="k" value="1"/>
           <point name="P" x="3" y="4"/>
           <number name="one">$P[1]</number>
           <number name="three">$P[3]</number>
           <number name="zero">$P[0]</number>
           <number name="neg">$P[-1]</number>
           <number name="half">$P[2.5]</number>
           <number name="byk">$P[$k]</number>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "one", "value"), 3.0);
    let never = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-no-entry")
        .count();
    // `$P[3]` is its `z`, the blank for a point of two (#2989).
    assert_eq!(never, 3);
    assert!(nan(&doc, "three") && nan(&doc, "half"));
    assert_eq!(v(&doc, "byk", "value"), 3.0);
    for (k, want) in [(2.0, Some(4.0)), (2.5, None), (3.0, None), (0.0, None)] {
        doc.request(&[req(&doc, "k", "value", k)]);
        match want {
            Some(want) => assert_eq!(v(&doc, "byk", "value"), want, "k = {k}"),
            None => assert!(nan(&doc, "byk"), "k = {k}"),
        }
    }
    doc.request(&[req(&doc, "k", "value", 1.0)]);
    assert_eq!(v(&doc, "byk", "value"), 3.0);
    assert_eq!(reference::check(&doc), None);
}

/// An index that reads a cell selects among the coordinates, and so does
/// one that is an iteration's index name.
#[test]
fn an_iteration_index_picks_a_coordinate() {
    let doc = load(
        r#"<point name="P" x="3" y="4"/>
           <repeatForSequence name="r" length="3" indexName="i">
             <number name="c">$P[$i]</number>
           </repeatForSequence>"#,
    )
    .unwrap();
    let c = |k: usize| {
        let comp = doc.resolve_path(&format!("r[{k}].c")).unwrap();
        doc.cells[doc.prop_cells(comp, "value").unwrap()[0].index()]
    };
    assert_eq!(c(1), 3.0);
    assert_eq!(c(2), 4.0);
    assert!(c(3).is_nan());
}

/// A list's points are a sequence of points, and each point one of its
/// coordinates: `$pg.vertices[$k]`, `$pg.vertices[$k].y`,
/// `$pg.vertices[2][$j]`, and an index past the points or below them
/// reads the missing value, as one written between them does.
#[test]
fn a_list_of_points_is_a_sequence_of_points() {
    let mut doc = load_unpruned(
        r#"<numberInput name="k" value="2"/><numberInput name="j" value="1"/>
           <graph><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/></graph>
           <number name="ky">$pg.vertices[$k].y</number>
           <number name="kx">$pg.vertices[$k][1]</number>
           <number name="jth">$pg.vertices[2][$j]</number>
           <number name="past">$pg.vertices[9][1]</number>
           <number name="below">$pg.vertices[0].x</number>
           <number name="between">$pg.vertices[1.5].x</number>
           <number name="third">$pg.vertices[2][3]</number>
           <point name="Q" coords="$pg.vertices[$k]"/>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "ky", "value"), 4.0);
    assert_eq!(v(&doc, "kx", "value"), 3.0);
    assert_eq!(v(&doc, "jth", "value"), 3.0);
    for name in ["past", "below", "between", "third"] {
        assert!(nan(&doc, name), "{name}");
    }
    assert_eq!(v(&doc, "Q", "x"), 3.0);
    assert_eq!(v(&doc, "Q", "y"), 4.0);
    doc.request(&[req(&doc, "k", "value", 3.0), req(&doc, "j", "value", 2.0)]);
    assert_eq!(v(&doc, "ky", "value"), 6.0);
    assert_eq!(v(&doc, "jth", "value"), 4.0);
    assert_eq!(v(&doc, "Q", "x"), 5.0);
    doc.request(&[req(&doc, "k", "value", 4.0)]);
    assert!(nan(&doc, "ky"));
    assert!(v(&doc, "Q", "x").is_nan());
    assert_eq!(reference::check(&doc), None);
}

/// A table's points (a line's two) and a combined prop (a circle's
/// center) are sequences too.
#[test]
fn a_table_list_and_a_combined_prop_take_any_index() {
    let mut doc = load_unpruned(
        r#"<numberInput name="k" value="2"/>
           <graph>
             <line name="l" through="(1,2) (3,4)"/>
             <circle name="c" center="(7,8)" radius="1"/>
           </graph>
           <number name="lk">$l.points[$k].x</number>
           <number name="l3">$l.points[3].x</number>
           <number name="ck">$c.center[$k]</number>
           <number name="c3">$c.center[3]</number>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "lk", "value"), 3.0);
    assert_eq!(v(&doc, "ck", "value"), 8.0);
    assert!(nan(&doc, "l3"));
    assert!(nan(&doc, "c3"));
    doc.request(&[req(&doc, "k", "value", 1.0)]);
    assert_eq!(v(&doc, "lk", "value"), 1.0);
    assert_eq!(v(&doc, "ck", "value"), 7.0);
    assert_eq!(reference::check(&doc), None);
}

/// A cell's index into a repeat is rounded (NAMES-1.3): 1.4 is iteration 1,
/// and one rounding below 1 names nothing, as `$r[2.5]`, written so, does.
#[test]
fn an_index_between_iterations_is_rounded() {
    let mut doc = load(
        r#"<numberInput name="k" value="2"/>
           <repeatForSequence name="r" length="3" valueName="v">
             <number name="x">$v</number>
           </repeatForSequence>
           <number name="half">$r[2.5].x</number>
           <number name="byk">$r[$k].x</number>"#,
    )
    .unwrap();
    assert!(nan(&doc, "half"));
    assert_eq!(v(&doc, "byk", "value"), 2.0);
    doc.request(&[req(&doc, "k", "value", 1.4)]);
    assert_eq!(v(&doc, "byk", "value"), 1.0);
    doc.request(&[req(&doc, "k", "value", 0.4)]);
    assert!(nan(&doc, "byk"));
    doc.request(&[req(&doc, "k", "value", 3.0)]);
    assert_eq!(v(&doc, "byk", "value"), 3.0);
    doc.request(&[req(&doc, "k", "value", 1.4)]);
    assert_eq!(v(&doc, "byk", "value"), 1.0);
    doc.request(&[req(&doc, "k", "value", 3.6)]);
    assert!(nan(&doc, "byk"));
}

/// Entries inside a repeat whose iterations a cell index also chooses
/// among: `load_check_is_sound.rs` holds every build of this document to the
/// template graph.
#[test]
fn entries_inside_a_repeat_follow_the_count() {
    let mut doc = load(
        r#"<numberInput name="k" value="1"/>
        <graph>
          <point name="p">(1,2)</point>
          <polygon name="pg" vertices="(1,2) (3,4) (5,6)"/>
          <point name="q" coords="$pg.vertices[$k]"/>
        </graph>
        <number name="past">3</number>
        <number name="a">$p[$k] + $p[$past]</number>
        <repeatForSequence name="r" length="$k" indexName="i">
          <point name="s" x="$i" y="$pg.vertices[$i].y"/>
          <number name="b">$p[$i] + $s[$k]</number>
        </repeatForSequence>
        <number name="c">$r[$k].s[$k] + $pg.vertices[$k][2]</number>"#,
    )
    .unwrap();
    // A sum with a missing term is missing.
    assert!(nan(&doc, "a"));
    assert_eq!(v(&doc, "c", "value"), 1.0 + 2.0);
    doc.request(&[req(&doc, "k", "value", 2.0)]);
    let b = |doc: &cells_core::Document, k: usize| {
        let comp = doc.resolve_path(&format!("r[{k}].b")).unwrap();
        doc.cells[doc.prop_cells(comp, "value").unwrap()[0].index()]
    };
    // Iteration 2's point is (2, 4): `$p[2] + $s[2]`.
    assert_eq!(b(&doc, 2), 2.0 + 4.0);
    assert_eq!(b(&doc, 1), 1.0 + 2.0);
    assert_eq!(v(&doc, "c", "value"), 4.0 + 4.0);
    assert_eq!(v(&doc, "q", "x"), 3.0);
    assert_eq!(reference::check(&doc), None);
}

/// Step 2's value lists: a paragraph shows a list's entries separated by
/// commas, each as its kind reads; an index reads one, as a number, a
/// text or a boolean.
#[test]
fn a_value_list_shows_its_entries() {
    let mut doc = load(
        r#"<numberInput name="k" value="2"/>
           <list type="number" name="nl">1 2.5 3</list>
           <list type="text" name="tl">a b c</list>
           <list type="boolean" name="bl">true false true</list>
           <p name="pnl">$nl</p>
           <p name="ptl">$tl</p>
           <p name="pbl">$bl</p>
           <p name="index">$nl[2] $tl[1] $bl[2]</p>
           <p name="byK">$tl[$k] $bl[$k]</p>
           <list type="number" name="nl2">$nl[3] 4</list>
           <p name="pnl2">$nl2</p>
           <p name="empty">[$nl[4]]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "pnl"), "1, 2.5, 3");
    assert_eq!(text(&doc, "ptl"), "a, b, c");
    assert_eq!(text(&doc, "pbl"), "true, false, true");
    assert_eq!(text(&doc, "index"), "2.5 a false");
    assert_eq!(text(&doc, "byK"), "b false");
    assert_eq!(text(&doc, "pnl2"), "3, 4");
    // Past the end is missing, a blank (VALUES-1.2, ADR 0046).
    assert_eq!(text(&doc, "empty"), "[＿]");
    doc.request(&[req(&doc, "k", "value", 3.0)]);
    assert_eq!(text(&doc, "byK"), "c true");
    assert_eq!(reference::check(&doc), None);
}

/// A choose holds what its branches hold: a text read through a cell index
/// into a repeat shows as text.
#[test]
fn a_text_chosen_by_a_cell_is_text() {
    let doc = load(
        r#"<numberInput name="k" value="2"/>
           <list type="text" name="l">a b c</list>
           <repeatForSequence name="r" length="3" indexName="i">
             <text name="t">$l[$i]</text>
           </repeatForSequence>
           <p name="p">$r[$k].t.value</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "b");
}

/// A sequence written in literals has the values they give, however many,
/// as one whose count follows a value does (#4348): one of 254 stopped the
/// core, and one of more than 1000 was refused.
#[test]
fn a_long_sequence_loads() {
    for (sequence, shown, expected) in [
        (r#"from="1" to="300""#, "$s.numItems $s[300]", "300 300"),
        (
            r#"from="1" to="10+0.5" step="0.5""#,
            "$s.numItems $s[20]",
            "20 10.5",
        ),
        (
            r#"length="1200""#,
            "$s.numItems $s[1100] <sum>$s</sum> <max>$s</max>",
            "1200 1100 720600 1200",
        ),
        (
            r#"to="1000+0.3" step="0.1""#,
            "$s.numItems $s[9994]",
            "9994 1000.3",
        ),
        (
            r#"to="1200" exclude="2 3""#,
            "$s.numItems $s[2] $s[1198]",
            "1198 4 1200",
        ),
        (
            r#"type="letters" length="1200""#,
            "$s.numItems $s[1200]",
            "1200 atd",
        ),
        (
            r#"type="math" from="x" step="y" length="1200""#,
            "$s.numItems $s[1200]",
            "1200 x + 1199 y",
        ),
    ] {
        let doc = load(&format!(
            r#"<setup><sequence name="s" {sequence}/></setup><p name="p">{shown}</p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(text(&doc, "p"), expected, "{sequence}");
    }
    // More than a document holds is refused.
    let doc = load(r#"<sequence to="1000000000"/>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-too-large"),
        "{:?}",
        doc.diagnostics()
    );
}

/// Every sequence counts its values one way (CHOICES-2.5, #3799): a count
/// floating point leaves just below a whole number is that number, one
/// not near a whole number is rounded down, and a count rounded up ends
/// at `to` exactly; a run of whole numbers stays whole.
#[test]
fn a_count_rounded_up_ends_at_to_and_one_not_near_a_whole_number_is_rounded_down() {
    let doc = load(
        r#"<sequence name="e" from="0" to="0.3" step="0.1" hide/>
           <sequence name="k" to="2.9999999999" hide/>
           <p name="t"><sequence from="1000" to="1000.3" step="0.1"/></p>
           <p name="w"><sequence from="1" to="(0.1+0.7)*10"/></p>
           <p name="p"><number>10^17($e[4]-0.3)</number> <number>$k.numComponents</number> <number>10^10($k[1]-1.9999999999)</number></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "t"), "1000, 1000.1, 1000.2, 1000.3");
    assert_eq!(text(&doc, "w"), "1, 2, 3, 4, 5, 6, 7, 8");
    assert_eq!(text(&doc, "p"), "0 2 0");
}

/// A sequence with `fixed="false"` written on it takes a write to an
/// entry, a drag of a point read from it, kept through a reload (#3799);
/// one without holds its entries, as a generated sequence does.
#[test]
fn a_sequence_with_fixed_false_takes_a_drag_kept_through_a_reload() {
    const SRC: &str = r#"<sequence name="s" from="1" to="2" fixed="false"/><graph><point name="P">($s[1], 0)</point></graph><p name="p">$P</p>
<sequence name="t" from="1" to="2"/><graph><point name="Q">($t[1], 0)</point></graph>"#;
    let mut doc = load_unpruned(SRC).unwrap();
    move_point(&mut doc, "P", 3.0, 4.0);
    assert_eq!(text(&doc, "s"), "3, 2");
    assert_eq!(text(&doc, "p"), "(3, 4)");
    let t = doc.request(&[req(&doc, "Q", "x", 3.0)]);
    assert!(!t.dropped.is_empty(), "a fixed sequence takes no write");
    assert_eq!(text(&doc, "t"), "1, 2");
    let saved = doc.save_state();
    let mut fresh = load_unpruned(SRC).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(text(&fresh, "s"), "3, 2");
}

/// Set entry `name`'s bound value, as typing into a math input bound to
/// a number does.
fn write(doc: &mut cells_core::Document, name: &str, v: f64) {
    doc.request(&[req(doc, name, "value", v)]);
}

/// The text a sequence `s` shows, its entries.
fn entries(doc: &cells_core::Document) -> String {
    text(doc, "s")
}

/// A sequence whose count follows a value, with `fixed="false"`, takes a
/// write to an entry, kept through a reload while its `from` and `step`
/// stay, and gone once they change (#3799).
#[test]
fn a_structural_sequence_with_fixed_false_keeps_a_write_until_its_values_move() {
    const SRC: &str = r#"<mathInput name="from" prefill="1"/>
<p><sequence name="s" from="$from" to="5" fixed="false"/></p>
<mathInput name="a" bindValueTo="$s[2]"/>"#;
    let mut doc = load_unpruned(SRC).unwrap();
    write(&mut doc, "a", 9.0);
    assert_eq!(entries(&doc), "1, 9, 3, 4, 5");
    let saved = doc.save_state();
    let mut doc = load_unpruned(SRC).unwrap();
    doc.restore_state(&saved).unwrap();
    assert_eq!(entries(&doc), "1, 9, 3, 4, 5");
    type_into(&mut doc, "from", "2");
    assert_eq!(entries(&doc), "2, 3, 4, 5");
}

/// A change of the length alone keeps the written entries that remain;
/// one dropped and brought back is the sequence's again (#3799).
#[test]
fn a_structural_sequence_entry_brought_back_is_its_own() {
    const SRC: &str = r#"<mathInput name="n" prefill="2"/>
<p><sequence name="s" from="1" length="$n" fixed="false"/></p>
<mathInput name="a" bindValueTo="$s[1]"/><mathInput name="c" bindValueTo="$s[3]"/>"#;
    let mut doc = load_unpruned(SRC).unwrap();
    write(&mut doc, "a", 7.0);
    type_into(&mut doc, "n", "3");
    assert_eq!(entries(&doc), "7, 2, 3");
    write(&mut doc, "c", 10.0);
    assert_eq!(entries(&doc), "7, 2, 10");
    type_into(&mut doc, "n", "2");
    type_into(&mut doc, "n", "3");
    assert_eq!(entries(&doc), "7, 2, 3");
}

/// `fixed` read from an input holds the entries while it is true; a
/// sequence that writes no `fixed` holds them always (#3799).
#[test]
fn a_structural_sequence_is_held_by_its_fixed() {
    const SRC: &str = r#"<booleanInput name="fx"/><mathInput name="step" prefill="2"/>
<p><sequence name="s" from="1" step="$step" to="7" fixed="$fx"/></p>
<mathInput name="a" bindValueTo="$s[1]"/>
<mathInput name="n" prefill="2"/><p><sequence name="t" length="$n"/></p>
<mathInput name="b" bindValueTo="$t[1]"/>"#;
    let mut doc = load_unpruned(SRC).unwrap();
    write(&mut doc, "a", 21.0);
    assert_eq!(entries(&doc), "21, 3, 5, 7");
    set(&mut doc, "fx", "value", 1.0);
    type_into(&mut doc, "step", "3");
    write(&mut doc, "a", 9.0);
    assert_eq!(entries(&doc), "1, 4, 7");
    set(&mut doc, "fx", "value", 0.0);
    write(&mut doc, "a", 9.0);
    assert_eq!(entries(&doc), "9, 4, 7");
    write(&mut doc, "b", 5.0);
    assert_eq!(text(&doc, "t"), "1, 2");
}

/// A math sequence leaves out a term equal to an exclude that reads a
/// value, by its value, and counts the rest (#3799).
#[test]
fn a_math_sequence_leaves_out_a_term_equal_to_an_exclude_read_from_a_value() {
    let mut doc = load_unpruned(
        r#"<mathInput name="e" prefill="x+x+x"/><p><sequence name="s" type="math" from="x" step="x" length="6" exclude="2x $e 6x"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "s"), "x, 4 x, 5 x");
    type_into(&mut doc, "e", "5x");
    assert_eq!(text(&doc, "s"), "x, 3 x, 4 x");
    type_into(&mut doc, "e", "12x");
    assert_eq!(text(&doc, "s"), "x, 3 x, 4 x, 5 x");
}

/// A count past 1000 that follows a value is made whole, at load and in a
/// change: it was cut at 1000 numbers, in silence, a sum of 500500.
#[test]
fn a_count_past_1000_that_follows_a_value_is_made_whole() {
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    let mut doc = cells_core::testing::test_utils::load(
        r#"<mathInput name="n" prefill="1010"/>
           <setup><sequence name="s" length="$n"/><sequence name="x" to="$n" exclude="3 1009"/></setup>
           <p name="p">$s.numItems <sum>$s</sum> $x.numItems <sum>$x</sum></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "1010 510555 1008 509543");
    for (n, shows) in [(4.0, "4 10 3 7"), (2000.0, "2000 2001000 1998 1999988")] {
        let cell = doc.cell("n", "value").unwrap();
        doc.request(&[cells_core::Request { cell, value: n }]);
        assert_eq!(shown(&doc), shows);
    }
}
