//! `hide` written as a condition (`hide="not $b"`, ATTRIBUTES-1.3) hides
//! every type, whether its own planner reads `hide` or not.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::*;

const AROUND: &str = r#"<booleanInput name="b"/><number name="k">0</number><function name="f">x^2</function>
<line name="l1" through="(0,0) (1,1)"/><section name="s"><number>7</number></section>"#;

/// `$A.hide`, `$A.hidden` and what `w` shows, before and after `b` is set.
fn check(tag: &str, shown: Option<&str>) {
    let doenetml = format!(r#"{AROUND}<p name="w">{tag}</p><p name="q">$A.hide $A.hidden</p>"#);
    for mut doc in [load(&doenetml).unwrap(), load_unpruned(&doenetml).unwrap()] {
        for (b, hidden) in [(0.0, true), (1.0, false), (0.0, true)] {
            set(&mut doc, "b", "value", b);
            assert_eq!(text(&doc, "q"), format!("{hidden} {hidden}"), "{tag}");
            if let Some(shown) = shown {
                let want = if hidden { "" } else { shown };
                assert_eq!(text(&doc, "w"), want, "{tag}");
            }
        }
    }
}

#[test]
fn a_condition_hides_what_shows_a_value() {
    for (tag, shown) in [
        (r#"<sequence name="A" hide="not $b" to="3"/>"#, "1, 2, 3"),
        (
            r#"<selectFromSequence name="A" hide="not $b" from="2" to="2"/>"#,
            "2",
        ),
        (
            r#"<select name="A" hide="not $b"><option>c</option></select>"#,
            "c",
        ),
        (
            r#"<repeat name="A" for="5 6" valueName="v" hide="not $b">$v</repeat>"#,
            "5, 6",
        ),
        (
            r#"<repeatForSequence name="A" to="$k+2" valueName="v" hide="not $b">$v</repeatForSequence>"#,
            "1, 2",
        ),
        (
            r#"<collect name="A" from="$s" componentType="number" hide="not $b"/>"#,
            "7",
        ),
        (
            r#"<conditionalContent name="A" hide="not $b"><else>c</else></conditionalContent>"#,
            "c",
        ),
    ] {
        check(tag, Some(shown));
    }
}

#[test]
fn a_condition_hides_a_button_and_a_shape() {
    for tag in [
        r#"<updateValue name="A" target="$k" newValue="1" hide="not $b"/>"#,
        r#"<triggerSet name="A" hide="not $b"><updateValue target="$k" newValue="1"/></triggerSet>"#,
        r#"<graph><point name="A" hide="not $b">(1,2)</point></graph>"#,
        r#"<graph><intersection name="A" hide="not $b">$l1 <line through="(0,1) (1,0)"/></intersection></graph>"#,
        r#"<graph><cobwebPolyline name="A" hide="not $b" function="$f"/></graph>"#,
    ] {
        check(tag, None);
    }
}

/// In a repeat, and in a copy or an extend of what holds it, each has its
/// own condition.
#[test]
fn a_condition_is_read_where_it_stands() {
    let mut doc = load(&format!(
        r#"{AROUND}<repeat name="r" for="1 2" valueName="v"><updateValue name="A" target="$k" newValue="1" hide="$b and $v = 2"/></repeat>
<group name="g"><p><select name="A" hide="not $b"><option>c</option></select></p></group><group copy="$g" name="c"/><group extend="$g" name="e"/>
<p name="q">$r[1].A.hide $r[2].A.hide $g.A.hide $c.A.hide $e.A.hide</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "q"), "false false true true true");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "q"), "false true false false false");
}

/// A flag that is no condition is still refused.
#[test]
fn two_references_are_no_condition() {
    let doc = load(&format!(
        r#"{AROUND}<updateValue name="A" target="$k" newValue="1" hide="$b $b"/>"#
    ))
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "cells-banned"),
        "{:?}",
        doc.diagnostics()
    );
}
