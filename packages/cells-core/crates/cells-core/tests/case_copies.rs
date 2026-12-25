//! A copy of a name every case of a conditional writes (`<p
//! copy="$cc.p"/>`, #3840): each case's element is made as the one
//! written is, so a copy's input is its own; a collect through a
//! container several cases name is refused at its reference, not at the
//! conditional.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::set;

fn enter(doc: &mut Document, name: &str, s: &str) {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("{name} resolves"));
    let h = doc.parse_math_for(c, s).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_copy_of_a_name_in_a_case_has_inputs_of_its_own() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true" /><conditionalContent name="cc"><case condition="$b"><p name="p">m: <mathInput name="a" prefill="1" /></p></case><else><p name="p">t: <textInput name="a" prefill="hi" /></p></else></conditionalContent><p copy="$cc.p" name="cp" />"#,
    )
    .unwrap();
    enter(&mut doc, "cp.a", "7");
    assert_eq!(shown(&doc, "p"), "m: 1");
    assert_eq!(shown(&doc, "cp"), "m: 7");
}

/// A collect through the container of a conditional's only case follows it
/// (tests/choice.rs); of one every case names it is refused, at its
/// reference.
#[test]
fn a_collect_through_a_container_of_several_cases_is_refused_at_its_reference() {
    let cc = r#"<booleanInput name="bi"/><conditionalContent name="c"><case condition="$bi"><graph name="g"><point>(1,2)</point></graph></case><else><graph name="g"><point>(3,4)</point></graph></else></conditionalContent>"#;
    let refused = |doc: &Document| {
        doc.diagnostics()
            .iter()
            .filter(|d| d.code == "cells-unsupported")
            .count()
    };
    // The conditional alone is no refusal; the collect's reference is one.
    assert_eq!(refused(&load(cc).unwrap()), 0);
    let doc = load(&format!(
        r#"{cc}<p name="o"><collect from="$c.g" componentType="point"/></p>"#
    ))
    .unwrap();
    assert_eq!(refused(&doc), 1);
    assert_eq!(shown(&doc, "o"), "");
}

/// A copy of such a name written in a case of another conditional is made
/// when that case is first shown, from the case the named one shows then,
/// and holds it, one that copies such a copy too. Written outside any case,
/// it holds the case shown at load.
#[test]
fn a_copy_of_a_name_in_a_case_written_in_a_case_of_another_is_made_when_shown() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true" /><conditionalContent name="cc"><case condition="$b"><p name="p">m: <mathInput name="a" prefill="1" /></p></case><else><p name="p">t: <textInput name="a" prefill="hi" /></p></else></conditionalContent><conditionalContent name="cc2"><case condition="$b"><p copy="$cc.p" name="cp" /></case><else><p copy="$cc.p" name="cp" /></else></conditionalContent><p copy="$cc.p" name="out" /><booleanInput name="d" /><conditionalContent name="c3" condition="$d"><p copy="$cc.p" name="q" /></conditionalContent><conditionalContent name="c4" condition="$d"><p copy="$c3.q" /></conditionalContent>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-"))
    );
    assert_eq!(shown(&doc, "cc2"), "m: 1");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(shown(&doc, "cc2"), "t: hi");
    assert_eq!(shown(&doc, "out"), "m: 1");
    set(&mut doc, "d", "value", 1.0);
    assert_eq!(
        (shown(&doc, "c3"), shown(&doc, "c4")),
        ("t: hi".into(), "t: hi".into())
    );
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(
        (shown(&doc, "c3"), shown(&doc, "c4")),
        ("t: hi".into(), "t: hi".into())
    );
}
