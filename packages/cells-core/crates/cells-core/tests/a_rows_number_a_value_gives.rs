//! An `<mrow>` numbered by a value (`number="mod($i,2)=1"`) is counted
//! while it is on (me.number, ATTRIBUTES-1.3), and a `<ref>` to an equation
//! that has no number now, or to one past what there is, shows `???`
//! (ref.text, #2934).

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::{Document, Request};
use common::text;

fn set(doc: &mut Document, name: &str, value: f64) {
    let cell = doc
        .prop_cells(doc.resolve_path(name).unwrap(), "value")
        .unwrap()[0];
    doc.request(&[Request { cell, value }]);
}

#[test]
fn rows_of_a_repeat_are_numbered_by_a_condition() {
    let src = r#"<mathInput name="n" prefill="2"/><men name="x">x</men>
<mdn name="d"><repeatForSequence name="r" length="$n" indexName="i"><mrow name="eq" number="mod($i,2)=1">$i</mrow></repeatForSequence></mdn>
<men name="z">z</men>
<p name="p">$r[1].eq.equationTag <ref to="$r[1].eq"/> $r[2].eq.equationTag <ref to="$r[2].eq"/> $r[3].eq.equationTag <ref to="$r[3].eq"/> $z.equationTag</p>
<p name="q">$d.latex</p>"#;
    for load in [load, load_unpruned] {
        let mut doc = load(src).unwrap();
        assert_eq!(text(&doc, "p"), "2 (2) ＿ ??? ＿ ??? 3");
        assert_eq!(text(&doc, "q"), r"\tag{2}1\\\notag 2");
        set(&mut doc, "n", 3.0);
        assert_eq!(text(&doc, "p"), "2 (2) ＿ ??? 3 (3) 4");
        assert_eq!(text(&doc, "q"), r"\tag{2}1\\\notag 2\\\tag{3}3");
        set(&mut doc, "n", 0.0);
        assert_eq!(text(&doc, "p"), "＿ ??? ＿ ??? ＿ ??? 2");
    }
}

/// A copy counts by its source's condition, in its own place.
#[test]
fn a_copy_is_numbered_by_its_sources_condition() {
    let src = r#"<booleanInput name="b" prefill="true"/><md><mrow name="r" number="$b">x</mrow></md>
<md><mrow extend="$r" name="e"/><mrow copy="$r" name="c"/></md><men name="z">z</men>
<p name="p">$r.equationTag $e.equationTag $c.equationTag $z.equationTag</p>"#;
    for load in [load, load_unpruned] {
        let mut doc = load(src).unwrap();
        assert_eq!(text(&doc, "p"), "1 2 3 4");
        set(&mut doc, "b", 0.0);
        assert_eq!(text(&doc, "p"), "＿ ＿ ＿ 1");
    }
}

/// One whose target is never numbered is warned of, as any other target
/// that shows nothing a link could name.
#[test]
fn a_ref_to_a_row_never_numbered_is_warned_of() {
    for rows in [
        r#"<md><mrow name="r">x</mrow></md>"#,
        r#"<mdn><mrow name="r" number="false">x</mrow></mdn>"#,
    ] {
        let doc = load(&format!(r#"{rows}<p name="p"><ref to="$r"/></p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), "???");
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-ref-no-text")
        );
    }
}

/// A title or a figure's name past what there is, too.
#[test]
fn a_ref_past_the_end_of_a_repeat_shows_question_marks() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><repeatForSequence name="r" length="$n"><section name="s"><title>T</title></section><figure name="f"><image source="a"/></figure></repeatForSequence>
<p name="p"><ref to="$r[2].s"/> <ref to="$r[2].f"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "??? ???");
    set(&mut doc, "n", 2.0);
    assert_eq!(text(&doc, "p"), "T Figure 2");
}
