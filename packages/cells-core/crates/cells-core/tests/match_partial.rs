//! How an award compares values with entries (ADR 0041, decision 7):
//! `matchPartial` gives the fraction of entries that match,
//! `unorderedCompare` matches them in any order, `matchByExactPositions`
//! only where they stand, and a math written `unordered` alone on a side
//! makes its comparison unordered. The flags are the comparison's, never
//! the value's (`matchPartial.test.ts`). The values here are tuples: a
//! `<math>` is one value (D81), and a list answer is a `<mathInput list>`
//! beside a `<list>`, which this core does not make yet.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::type_into;

const DOC: &str = r#"
  <setup>
    <math name="ordered">(1,2,3)</math>
    <math name="unordered" unordered>(1,2,3)</math>
  </setup>
  <mathInput name="resp" />
  <answer name="ansP"><award matchPartial><when>$resp=$ordered</when></award></answer>
  <answer name="ansPEP"><award matchPartial matchByExactPositions><when>$resp=$ordered</when></award></answer>
  <answer name="ansPU"><award matchPartial><when>$resp=$unordered</when></award></answer>
  <answer name="ansS"><award><when>$resp=$ordered</when></award></answer>
  <answer name="ansU"><award><when>$resp=$unordered</when></award></answer>
  <answer name="ansUA" unorderedCompare><award matchPartial><when>$resp=(1,2,3)</when></award></answer>"#;

const ANSWERS: [&str; 6] = ["ansP", "ansPEP", "ansPU", "ansS", "ansU", "ansUA"];

fn credits(doc: &mut Document, response: &str) -> Vec<f64> {
    type_into(doc, "resp", response);
    ANSWERS
        .iter()
        .map(|a| {
            let c = doc.resolve_path(a).unwrap();
            doc.submit(c);
            doc.value(a, "credit").unwrap()
        })
        .collect()
}

#[test]
fn entries_match_partly_in_order_or_in_any_order() {
    let mut doc = load(DOC).unwrap();
    assert_eq!(credits(&mut doc, "(1,2,3)"), [1.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
    assert_eq!(
        credits(&mut doc, "(3,2,1)"),
        [1.0 / 3.0, 1.0 / 3.0, 1.0, 0.0, 1.0, 1.0]
    );
    assert_eq!(
        credits(&mut doc, "(1,2)"),
        [2.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0, 0.0, 0.0, 2.0 / 3.0]
    );
    // The best common subsequence, unless only positions count.
    assert_eq!(
        credits(&mut doc, "(2,3)"),
        [2.0 / 3.0, 0.0, 2.0 / 3.0, 0.0, 0.0, 2.0 / 3.0]
    );
    assert_eq!(credits(&mut doc, "(4,5,6)"), [0.0; 6]);
}

#[test]
fn a_set_matches_partly() {
    let mut doc = load(
        r#"<mathInput name="resp" />
           <answer name="ansP"><award matchPartial><when>$resp={1,2,3}</when></award></answer>"#,
    )
    .unwrap();
    let mut credit = |r: &str| {
        type_into(&mut doc, "resp", r);
        let c = doc.resolve_path("ansP").unwrap();
        doc.submit(c);
        doc.value("ansP", "credit").unwrap()
    };
    assert_eq!(credit("{3,a,2,1}"), 0.75);
    assert_eq!(credit("{3,2,3,1,1}"), 1.0);
    assert_eq!(credit("3"), 1.0 / 3.0);
}

/// With `matchPartial`, `and` holds as far as its operands do on average,
/// as the current core's `evaluateLogic`; without it, only when all do.
#[test]
fn and_holds_partly_with_match_partial() {
    let mut doc = load(
        r#"<mathInput name="m1"/><mathInput name="m2"/><mathInput name="m3"/>
  <answer name="partial"><award matchPartial><when>$m1 = x and $m2 = y and $m3 = z</when></award></answer>
  <answer name="whole"><award><when>$m1 = x and $m2 = y and $m3 = z</when></award></answer>"#,
    )
    .unwrap();
    for (typed, want) in [
        (["x", "y", "z"], 1.0),
        (["x", "b", "z"], 2.0 / 3.0),
        (["a", "b", "c"], 0.0),
    ] {
        for (input, v) in ["m1", "m2", "m3"].iter().zip(typed) {
            type_into(&mut doc, input, v);
        }
        for a in ["partial", "whole"] {
            let c = doc.resolve_path(a).unwrap();
            doc.submit(c);
        }
        let got = doc.value("partial", "credit").unwrap();
        assert!((got - want).abs() < 1e-12, "{typed:?}: {got}");
        let whole = doc.value("whole", "credit").unwrap();
        assert_eq!(whole, if want == 1.0 { 1.0 } else { 0.0 }, "{typed:?}");
    }
}

#[test]
fn a_math_holding_one_reference_to_an_unordered_math_is_unordered() {
    // ADR 0104: `value_references.test.ts`, "unordered follows the
    // referent into a comparison and into the holder".
    let doc = load(
        r#"<math name="u" unordered>(1,2)</math>
           <boolean name="b1">$u = (2,1)</boolean>
           <boolean name="b2">(1,2) = (2,1)</boolean>
           <math name="m">$u</math>
           <boolean name="b3">$m = (2,1)</boolean>
           <math name="m3">$m</math>
           <math name="o" unordered="false">$u</math>
           <boolean name="b4">$o = (2,1)</boolean>
           <math name="plain">(1,2)</math>"#,
    )
    .unwrap();
    let get = |name: &str, prop: &str| doc.value(name, prop).unwrap();
    assert_eq!(get("b1", "value"), 1.0);
    assert_eq!(get("b2", "value"), 0.0);
    assert_eq!(get("b3", "value"), 1.0);
    assert_eq!(get("b4", "value"), 0.0);
    assert_eq!(get("u", "unordered"), 1.0);
    assert_eq!(get("m", "unordered"), 1.0);
    assert_eq!(get("m3", "unordered"), 1.0);
    assert_eq!(get("o", "unordered"), 0.0);
    assert!(get("plain", "unordered").is_nan());
}
