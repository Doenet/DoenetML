//! What a comparison allows numbers to be apart (`boolean.allowed-error`,
//! #5963): roundoff where `allowedErrorInNumbers` isn't written, and what is
//! written, no more, where it is.

use cells_core::testing::test_utils::load;

/// Whether `comparison` holds in a boolean with `attribute`.
fn holds(comparison: &str, attribute: &str) -> bool {
    let doc = load(&format!(
        r#"<boolean name="b" {attribute}>{comparison}</boolean>"#
    ))
    .unwrap();
    doc.value("b", "value").unwrap() == 1.0
}

const EXACT: &str = r#"allowedErrorInNumbers="0""#;
const WRITTEN_DEFAULT: &str = r#"allowedErrorInNumbers="0.000000000001""#;
const STRICTER: &str = r#"allowedErrorInNumbers="0.00000000000001""#;

#[test]
fn roundoff_is_allowed_by_default_and_no_more() {
    for attribute in ["", WRITTEN_DEFAULT] {
        for c in [
            "1/3 = 0.3333333333333333",
            "x/3 = 0.3333333333333333x",
            "(1/3, 2) = (0.3333333333333333, 2)",
            "0.1+0.2 = 0.3",
            "sqrt(2) = 1.4142135623730951",
            "4^(2x) = 2^(4x)",
        ] {
            assert!(holds(c, attribute), "{c} {attribute}");
        }
        for c in [
            "1/3 = 0.3333333333",
            "x/3 = 0.3333333333x",
            "x^2+1 = x^2+1.0000001",
        ] {
            assert!(!holds(c, attribute), "{c} {attribute}");
        }
    }
    // Two whole numbers have none, and a term is none however small.
    for c in [
        "10^20+1 = 10^20+2",
        "1000000000000001 = 1000000000000002",
        "(1, 1000000000000001) = (1, 1000000000000002)",
        "e^(10x) = e^(10x)+5",
    ] {
        assert!(!holds(c, ""), "{c}");
    }
    assert!(!holds("e^(10x) = e^(10x)+5", WRITTEN_DEFAULT));
}

#[test]
fn an_error_written_smaller_is_stricter() {
    for c in [
        "1/3 = 0.333333333333",
        "x/3 = 0.333333333333x",
        "sqrt(2) = 1.414213562373",
    ] {
        assert!(!holds(c, STRICTER), "{c}");
    }
    assert!(holds("1/3 = 0.3333333333333333", STRICTER));
    for c in [
        "1/3 = 0.3333333333333333",
        "0.3 = 0.30000000000000004",
        "x/3 = 0.3333333333333333x",
        "sqrt(2) = 1.4142135623730951",
        "pi = 3.141592653589793",
    ] {
        assert!(!holds(c, EXACT), "{c}");
    }
    for c in [
        "1/2 = 0.5",
        "pi = pi",
        "x/3+x/6 = x/2",
        "sin(2x) = 2sin(x)cos(x)",
        "sqrt(2)+sqrt(3) = sqrt(5+2sqrt(6))",
    ] {
        assert!(holds(c, EXACT), "{c}");
    }
}

/// An expression with no variable is one number, and takes the error once.
#[test]
fn a_constant_takes_the_error_by_its_value() {
    let within = r#"allowedErrorInNumbers="0.01""#;
    assert!(holds("e^3 = 20.2", within));
    assert!(!holds("e^3 = 20.5", within));
}

/// A value computed in decimals has its roundoff, also compared exactly.
#[test]
fn a_computed_value_has_its_roundoff() {
    let doc = load(&format!(
        r#"<number name="n">0.1+0.2</number><boolean name="b" {EXACT}>$n = 0.3</boolean>"#
    ))
    .unwrap();
    assert_eq!(doc.value("b", "value").unwrap(), 1.0);
}
