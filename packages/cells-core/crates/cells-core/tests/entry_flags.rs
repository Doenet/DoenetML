//! `fixed` and `fixLocation` of what is made from an entry of a list or a
//! collect: held as the entry's source is, not as the list or the collect
//! is (INHERITANCE-1.6, #3844), as a pruned load and an unpruned one.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::text;

#[test]
fn what_is_made_from_an_entry_is_held_as_its_source() {
    for (doenetml, shows) in [
        // A component written in a list, by a literal index: an extend or a
        // copy of it, of its own type or another.
        (
            r#"<list type="math" name="ml"><math fixed>a</math><math>b</math></list><text extend="$ml[1]" name="t1"/><math extend="$ml[1]" name="m1"/><math copy="$ml[1]" name="m2"/><math extend="$ml[2]" name="m3"/><p name="p">$t1.fixed $m1.fixed $m2.fixed $m3.fixed</p>"#,
            "true true true false",
        ),
        // A component a collect gathers, a text made from it too.
        (
            r#"<group name="g"><math fixed>c</math><math>d</math></group><collect from="$g" componentType="math" name="c"/><math extend="$c[1]" name="m1"/><text extend="$c[1]" name="t1"/><text extend="$c[2]" name="t2"/><p name="p">$m1.fixed $t1.fixed $t2.fixed</p>"#,
            "true true false",
        ),
        // A point of a list of points, and a math or a text made from it
        // or its coordinate.
        (
            r#"<list type="point" name="pl"><point fixLocation>(1,2)</point><point>(3,4)</point></list><point extend="$pl[1]" name="p1"/><math extend="$pl[1]" name="m1"/><text extend="$pl[1].x" name="x1"/><text extend="$pl[2].x" name="x2"/><p name="p">$p1.fixLocation $m1.fixLocation $x1.fixLocation $x2.fixLocation $x1.fixed</p>"#,
            "true true true false false",
        ),
        // A list of values written as text: its own flag, as before.
        (
            r#"<list type="math" name="ml" fixed>a b</list><math extend="$ml[1]" name="m1"/><p name="p">$m1.fixed</p>"#,
            "true",
        ),
    ] {
        for load in [load, load_unpruned] {
            let doc = load(doenetml).unwrap();
            assert_eq!(text(&doc, "p"), shows, "{doenetml}");
        }
    }
}

/// A chain of props after an entry an input picks keeps its value: the
/// flag is the entry's, not one of its last prop.
#[test]
fn a_chain_after_an_entry_is_still_built() {
    let doc = load(
        r#"<list name="pl" type="point">(1,2) (3,4)</list><mathInput name="n" prefill="1"/><p name="p"><text extend="$pl[$n].x.latex" name="t"/> $t.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1 false");
    assert!(
        !(doc.diagnostics().iter()).any(|d| d.kind == cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
}

/// An entry of a list whose content is another list's entries, read
/// inside a repeat: held as the component it is, which is planned outside
/// the repeat (it was read in the repeat's own body, a panic).
#[test]
fn an_entry_of_a_list_of_entries_read_in_a_repeat_is_held_as_its_source() {
    for (doenetml, p, q) in [
        (
            r#"<list type="math" name="ml"><math fixed>a</math><math>b</math></list><list type="math" name="l2">$ml</list><repeat for="1" valueName="v" name="r"><math extend="$l2[1]" name="m"/><math extend="$l2[2]" name="n"/></repeat><p name="p">$r[1].m.fixed $r[1].n.fixed</p><math extend="$l2[1]" name="o"/><p name="q">$o.fixed</p>"#,
            "true false",
            "true",
        ),
        (
            r#"<list type="math" name="ml"><math fixed>a</math><math>b</math></list><list type="math" name="l2">$ml[2] $ml[1]</list><repeat for="1" valueName="v" name="r"><math extend="$l2[1]" name="m"/><math extend="$l2[2]" name="n"/></repeat><p name="p">$r[1].m.fixed $r[1].n.fixed</p><math extend="$l2[2]" name="o"/><p name="q">$o.fixed</p>"#,
            "false true",
            "true",
        ),
    ] {
        for load in [load, load_unpruned] {
            let doc = load(doenetml).unwrap();
            assert_eq!(
                (text(&doc, "p").as_str(), text(&doc, "q").as_str()),
                (p, q),
                "{doenetml}"
            );
        }
    }
}
