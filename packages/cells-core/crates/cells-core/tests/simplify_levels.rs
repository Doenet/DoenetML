//! A math's `simplify` and a comparison's `simplifyOnCompare` take the
//! current core's levels short of full (ADR 0095): `numbers`,
//! `numbersPreserveOrder` and `normalizeOrder`.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use common::type_into;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_math_simplifies_to_its_level() {
    let doc = load(
        r#"<math name="none" simplify="none">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math>
           <math name="full" simplify="full">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math>
           <math name="numbers" simplify="numbers">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math>
           <math name="ordered" simplify="numbersPreserveOrder">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math>
           <math name="normal" simplify="normalizeorder">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "none"),
        "1 x^2 - 3 + 0 x^2 + 4 - 2 x^2 - 3 + 5 x^2"
    );
    assert_eq!(text(&doc, "full"), "4 x^2 - 2");
    assert_eq!(text(&doc, "numbers"), "-2 x^2 + x^2 + 5 x^2 - 2");
    // As the current core shows them (math.test.ts, "simplify math").
    assert_eq!(text(&doc, "ordered"), "x^2 + 1 - 2 x^2 - 3 + 5 x^2");
    assert_eq!(
        text(&doc, "normal"),
        "-2 x^2 + 0 x^2 + 1 x^2 + 5 x^2 - 3 - 3 + 4"
    );
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_simplify_the_current_core_does_not_name_is_refused() {
    load_error(r#"<math simplify="some">x+x</math>"#);
    load_error(
        r#"<mathInput name="mi"/><answer><award symbolicEquality simplifyOnCompare="lots"><when>$mi = x</when></award></answer>"#,
    );
}

#[test]
fn a_comparison_simplifies_each_side_to_its_level() {
    let mut doc = load(
        r#"<mathInput name="resp"/>
           <math name="m">1x^2+2-0x^2+3+x^2+3x^2+7+4</math>
           <answer name="a"><award symbolicEquality simplifyOnCompare="numbersPreserveOrder"><when>$resp=$m</when></award></answer>
           <answer name="f"><award symbolicEquality simplifyOnCompare><when>$resp=$m</when></award></answer>"#,
    )
    .unwrap();
    let credit = |doc: &mut Document, name: &str| {
        let a = doc.resolve_path(name).unwrap();
        doc.submit(a);
        doc.value(name, "credit").unwrap()
    };
    type_into(&mut doc, "resp", "x^2+5+x^2+3x^2+11");
    assert_eq!(credit(&mut doc, "a"), 1.0);
    assert_eq!(credit(&mut doc, "f"), 1.0);
    // Reordered: the same by a full simplify, not by numbers in place.
    type_into(&mut doc, "resp", "x^2+x^2+3x^2+16");
    assert_eq!(credit(&mut doc, "a"), 0.0);
    assert_eq!(credit(&mut doc, "f"), 1.0);
}
