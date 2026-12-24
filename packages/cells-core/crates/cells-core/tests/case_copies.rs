//! A copy of a name every case of a conditional writes (`<p
//! copy="$cc.p"/>`, #3840): each case's element is made as the one
//! written is, so a copy's input is its own; a collect through a case's
//! container is refused at its reference, not at the conditional.

use cells_core::Document;
use cells_core::testing::test_utils::load;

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

#[test]
fn a_collect_through_a_case_s_container_is_refused_at_its_reference() {
    let cc = r#"<booleanInput name="bi"/><conditionalContent name="c" condition="$bi"><graph name="g"><point>(1,2)</point></graph></conditionalContent>"#;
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

/// A copy of such a name written in a case of another conditional is made,
/// in the current core, when that case is shown, from the case the named
/// one shows then; made at load here, it would hold the wrong case once
/// both switch: refused at the copy. Written outside any case, it holds
/// the case shown at load, as there.
#[test]
fn a_copy_of_a_name_in_a_case_written_in_a_case_of_another_is_refused() {
    let doc = load(
        r#"<booleanInput name="b" prefill="true" /><conditionalContent name="cc"><case condition="$b"><p name="p">m: <mathInput name="a" prefill="1" /></p></case><else><p name="p">t: <textInput name="a" prefill="hi" /></p></else></conditionalContent><conditionalContent name="cc2"><case condition="$b"><p copy="$cc.p" name="cp" /></case><else><p copy="$cc.p" name="cp" /></else></conditionalContent><p copy="$cc.p" name="out" />"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-"))
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(codes, ["cells-unsupported", "cells-unsupported"]);
    assert_eq!(shown(&doc, "cc2"), "");
    assert_eq!(shown(&doc, "out"), "m: 1");
}
