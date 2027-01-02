//! A copy of what holds a module's copy keeps what that one was given, in
//! an iteration or a case as beside it (COPIES-1.1, ADR 0117).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::type_into;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

const MODULE: &str = r#"<module name="m"><moduleAttributes><math name="a">1</math><text name="t">no</text><point name="P">(1,2)</point></moduleAttributes>
    <p name="p">$a $t $P <math>$a+1</math></p></module>"#;

#[test]
fn in_an_iteration_or_a_case_it_keeps_what_it_was_given() {
    let doc = load(&format!(
        r#"{MODULE}<group name="w"><point name="Q">(5,6)</point><module copy="$m" a="7" t="yes" P="$Q" name="n"/></group>
        <repeat name="r" for="1 2"><group copy="$w" name="x"/></repeat>
        <conditionalContent name="c" condition="1=1"><group copy="$w" name="x"/></conditionalContent>"#
    ))
    .unwrap();
    for p in ["w.n.p", "r[2].x.n.p", "c.x.n.p"] {
        assert_eq!(shown(&doc, p), "7 yes (5, 6) 7 + 1", "{p}");
    }
}

/// Given from an input copied with it, by that copy's input; through a
/// module in a module, by what each was given.
#[test]
fn what_it_was_given_is_read_in_the_copy() {
    let mut doc = load(&format!(
        r#"{MODULE}<group name="w"><mathInput name="i" prefill="4"/><module copy="$m" a="$i" name="n"/></group>
        <repeat name="r" for="1"><group copy="$w" name="x"/></repeat>
        <module name="o"><moduleAttributes><math name="b">2</math></moduleAttributes><module copy="$m" a="$b+1" name="n"/></module>
        <repeat name="s" for="3 4" valueName="v"><module copy="$o" b="$v" name="x"/></repeat>"#
    ))
    .unwrap();
    assert_eq!(shown(&doc, "s[2].x.n.p"), "4 + 1 no (1, 2) 4 + 1 + 1");
    type_into(&mut doc, "r[1].x.i", "9");
    assert_eq!(shown(&doc, "r[1].x.n.p"), "9 no (1, 2) 9 + 1");
    assert_eq!(shown(&doc, "w.n.p"), "4 no (1, 2) 4 + 1");
}
