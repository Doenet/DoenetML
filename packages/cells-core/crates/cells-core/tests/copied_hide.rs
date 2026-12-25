//! A copy's own `hide`: of an entry of a list or a collect, the one the
//! entry had when the copy was made (COPIES-1.2, #4444, #4498); of a
//! component whole, what its source writes, a reference staying live
//! (COPIES-1.6), and with state what the reader made of it (COPIES-1.2).

mod common;

use cells_core::testing::test_utils::load_unpruned;
use common::*;

const SOURCES: &str = r#"<booleanInput name="b"/><booleanInput name="bm" bindValueTo="$m2.hide"/>
<graph><list name="pl" type="point"><point hide="$b">(1,2)</point><point>(3,4)</point><point hide>(5,6)</point></list></graph>
<p><list name="ml" type="math"><math hide="$b">x</math><math name="m2">y</math><math hide>z</math></list></p>
<section name="s"><number hide="$b">1</number><number>2</number><number hide>3</number></section>
<collect name="c" from="$s" componentType="number"/>
<math name="h" hide>w</math><list name="refs" type="math">$m2 $h</list>
"#;

/// A copy of an entry, with state or without, holds the `hide` the entry
/// had; a later change of it leaves the copy.
#[test]
fn a_copy_of_an_entry_keeps_the_hide_it_was_made_with() {
    for copy in ["copy", "copyWithState"] {
        let mut doc = load_unpruned(&format!(
            r#"{SOURCES}<graph><point {copy}="$pl[1]" name="p1"/><point {copy}="$pl[3]" name="p3"/></graph>
<p name="q"><math {copy}="$ml[1]" name="a1"/>|<math {copy}="$ml[2]" name="a2"/>|<math {copy}="$ml[3]" name="a3"/>|<number {copy}="$c[1]" name="c1"/>|<number {copy}="$c[3]" name="c3"/>|<math {copy}="$refs[2]" name="r2"/></p>
<p name="o">$p1.hide $p3.hide|$a1.hide $a2.hide $a3.hide|$c1.hide $c3.hide|$r2.hide</p>"#
        ))
        .unwrap();
        let made = "false true|false false true|false true|true";
        assert_eq!(text(&doc, "o"), made, "{copy}");
        assert_eq!(text(&doc, "q"), "x|y||1||", "{copy}");
        set(&mut doc, "b", "value", 1.0);
        set(&mut doc, "bm", "value", 1.0);
        assert_eq!(v(&doc, "m2", "hide"), 1.0);
        assert_eq!(text(&doc, "o"), made, "{copy}");
        assert_eq!(text(&doc, "q"), "x|y||1||", "{copy}");
    }
}

/// A copy of a component whole takes the `hide` its source writes: a
/// reference stays live, a literal is the copy's own, and a change of the
/// source's is the source's alone.
#[test]
fn a_copy_of_a_component_takes_the_hide_its_source_writes() {
    for copy in ["copy", "copyWithState"] {
        let mut doc = load_unpruned(&format!(
            r#"{SOURCES}<math name="n" hide="$b">n</math><p name="q"><math {copy}="$n" name="a"/>|<math {copy}="$m2" name="a2"/>|<math {copy}="$h" name="hh"/>|<math {copy}="$h" hide="false" name="hs"/></p>
<p name="o">$a.hide $a2.hide $hh.hide $hs.hide</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "o"), "false false true false", "{copy}");
        assert_eq!(text(&doc, "q"), "n|y||w", "{copy}");
        set(&mut doc, "b", "value", 1.0);
        set(&mut doc, "bm", "value", 1.0);
        assert_eq!(text(&doc, "o"), "true false true false", "{copy}");
        assert_eq!(text(&doc, "q"), "|y||w", "{copy}");
    }
}

/// A math copied from a collect holds the math and the `hide` it had
/// (COPIES-1.5).
#[test]
fn a_math_copied_from_a_collect_is_its_own() {
    for copy in ["copy", "copyWithState"] {
        let mut doc = load_unpruned(&format!(
            r#"<booleanInput name="b"/><section name="s"><math name="m" hide="$b">x+1</math></section><collect name="c" componentType="math" from="$s"/><mathInput name="i" bindValueTo="$m"/>
<p name="q"><math {copy}="$c[1]" name="z"/>|<math extend="$c[1]"/></p><p name="h">$z.hide</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "q"), "x + 1|x + 1", "{copy}");
        type_into(&mut doc, "i", "y");
        assert_eq!(text(&doc, "q"), "x + 1|y", "{copy}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "q"), "x + 1|", "{copy}");
        assert_eq!(text(&doc, "h"), "false", "{copy}");
    }
}

/// The anchor of a value outside a graph is as written, or the origin.
#[test]
fn an_anchor_outside_a_graph_is_read() {
    let doc = load_unpruned(
        r#"<math name="m" anchor="(1,2)">x</math><text name="t">a</text><math name="e" extend="$m"/><p name="p">$m.anchor $t.anchor $e.anchor</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p").replace(' ', ""), "(1,2)(0,0)(1,2)");
}

/// An extend of an entry of a sort, or of a list of references, is hidden
/// with it and says so; a copy of what a repeat's iteration holds has the
/// reference its source writes.
#[test]
fn an_extend_of_an_entry_and_a_copy_from_a_repeat_follow() {
    let mut doc = load_unpruned(
        r#"<booleanInput name="b"/><sort name="o"><math hide="$b">1</math></sort><math name="m" hide="$b">e</math><list name="l" type="math">$m</list>
<repeat name="r" for="1"><math name="k" hide="$b">k</math></repeat>
<p name="q"><math extend="$o[1]" name="x"/>|<math extend="$l[1]" name="y"/>|<math copy="$r[1].k" name="z"/>|<math copyWithState="$r[1].k" name="w"/>|<math copy="$o[1]" name="u"/></p>
<p name="h">$x.hide $y.hide $z.hide $w.hide $u.hide</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "h"), "false false false false false");
    assert_eq!(text(&doc, "q"), "1|e|k|k|1");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "h"), "true true true true false");
    assert_eq!(text(&doc, "q"), "||||1");
}

/// A `styleNumber` on a collect is for its entries: `$c.styleNumber` names
/// nothing (LISTS-2.3, #3850).
#[test]
fn a_collect_has_no_style_number() {
    let doc = load_unpruned(
        r#"<section name="s"><math styleNumber="2">x</math></section><collect name="c" componentType="math" from="$s"/><p name="p">$c[1].styleNumber</p><p>$c.styleNumber</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2");
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unknown-prop"),
        "{:?}",
        doc.diagnostics()
    );
}
