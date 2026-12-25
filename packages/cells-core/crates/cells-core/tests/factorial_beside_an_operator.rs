//! A factorial ends its term: what follows it has something on its left,
//! so no operator is missing one (#3509, DIAGNOSTICS-2.2).

use cells_core::testing::test_utils::load;

#[test]
fn a_factorial_beside_an_operator_is_no_warning() {
    for (math, warns) in [
        ("5!/3!", false),
        ("n!+1", false),
        ("x!!", false),
        ("n!*(n+1)!", false),
        ("n!/(k!(n-k)!)", false),
        ("2^n!", false),
        ("x! = 2", false),
        ("x != y", false),
        ("n!-1", false),
        ("n!*-1", false),
        ("n!+", true),
        ("n!/", true),
        ("n!+*2", true),
        ("+*2", true),
    ] {
        let doc = load(&format!("<p><math>{math}</math></p>")).unwrap();
        let said = doc.diagnostics();
        let warned = said.iter().any(|d| d.code == "cells-missing-operand");
        assert_eq!(warned, warns, "{math}: {said:?}");
    }
}
