//! `and` inside an award with `matchPartial` (ADR 0077, Migration
//! 2026-12-03): it holds as far as its operands do on average, as the
//! current core's `evaluateLogic` has it; without `matchPartial`, only when
//! all do.

mod common;

use cells_core::testing::test_utils::load;
use common::type_into;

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
