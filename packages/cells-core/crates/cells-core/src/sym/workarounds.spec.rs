//! The workarounds give the values DoenetML wants, against fixed answers
//! rather than the lowering (which shares `Func` with `evaluate_f64`).

use super::*;
use crate::fmath;
use crate::sym::Engine;

/// `text`'s value, parsed and evaluated by the engine with its
/// workarounds.
fn value(text: &str) -> f64 {
    let mut engine = Engine::new();
    let h = engine.parse(text).unwrap();
    engine.evaluate(h, None)
}

/// `text`'s value at `x`.
fn value_at(text: &str, x: f64) -> f64 {
    let mut engine = Engine::new();
    let h = engine.parse(text).unwrap();
    engine.evaluate(h, Some(("x", x)))
}

#[test]
fn a_signed_exponent_is_grouped() {
    assert_eq!(regroup_powers("2^-1"), "2^((-1))");
    assert_eq!(value("2^-1"), 0.5);
    assert_eq!(value("2^ - 2 + 1"), 1.25);
    assert!((value_at("e^-x^2", 2.0) - fmath::exp(-4f64)).abs() < 1e-15);
    assert_eq!(value("2^(-1)"), 0.5);
}

#[test]
fn a_chain_of_powers_is_right_associative() {
    assert_eq!(value("2^3^2"), 512.0);
    assert_eq!(value("2^3^2^0"), 8.0);
    assert_eq!(value("(2^3)^2"), 64.0);
    assert_eq!(value("2^(1^2)^3"), 2.0);
    assert_eq!(value("(2^3^2)"), 512.0);
    assert_eq!(value_at("x^2^3", 2.0), 256.0);
}

#[test]
fn what_cannot_be_delimited_is_left_to_the_engine() {
    // A call in an exponent, or a word that is several symbols.
    assert_eq!(regroup_powers("2^-sin(x)"), "2^-sin(x)");
    assert_eq!(regroup_powers("2^-ab"), "2^-ab");
    assert_eq!(regroup_powers("x^2 + y^3"), "x^2 + y^3");
    // A cell leaf is one operand.
    assert_eq!(regroup_powers("2^-cellN12"), "2^((-cellN12))");
}

#[test]
fn infinities_and_poles_have_values() {
    let inf = f64::INFINITY;
    // The logarithm at 0 has none, as the current core's (CORE-REQUESTS
    // row 195).
    assert!(value("log(0)").is_nan());
    assert_eq!(value("exp(-infinity)"), 0.0);
    assert_eq!(value("sqrt(infinity)"), inf);
    assert_eq!(value("atan(infinity)"), std::f64::consts::FRAC_PI_2);
    assert_eq!(value("min(-infinity, 5)"), -inf);
    assert_eq!(value("max(-infinity, 5)"), 5.0);
    assert_eq!(value_at("log(x)", 0.0), -inf);
    // Still no value: a free symbol, and outside a domain.
    assert!(value("log(y)").is_nan());
    assert!(value("log(-1)").is_nan());
    assert!(value("0^0").is_nan());
}

// The rewrite recurses once per exponent of a chain and per bracket in an
// exponent: past the depth math is read at it leaves the rest as written,
// on a 1 MB stack, wasm32's.
#[test]
fn a_chain_of_powers_too_deep_is_left_as_written() {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(|| {
            for text in [
                vec!["2"; 100_000].join("^"),
                format!("{}2{}", "2^(".repeat(100_000), ")".repeat(100_000)),
                format!("2^{}1", "-".repeat(100_000)),
            ] {
                let out = regroup_powers(&text);
                assert!(out.len() >= text.len());
            }
            // Within the depth, a chain is regrouped as before.
            assert_eq!(regroup_powers("2^3^2"), "2^(3^(2))");
        })
        .unwrap()
        .join()
        .unwrap();
}

// A bracket in an exponent is rewritten once, not once more per bracket
// around it: 2^(2^(...)) sixty deep took time doubling with each.
#[test]
fn nested_exponents_are_rewritten_in_linear_time() {
    let text = format!("{}x{}", "2^(".repeat(60), ")".repeat(60));
    let start = std::time::Instant::now();
    assert_eq!(regroup_powers(&text), text);
    assert!(start.elapsed().as_secs() < 5);
    assert_eq!(regroup_powers("2^(3^-1)"), "2^(3^((-1)))");
    assert_eq!(regroup_powers("2^ (x)"), "2^ (x)");
}
