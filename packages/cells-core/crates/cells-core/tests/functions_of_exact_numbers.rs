//! What a math's functions give of numbers the math engine leaves
//! (math.functions): `round` to decimal places (#4832), a function of an
//! exact number whose value is exact (#4835), `count` of a tuple beside
//! another argument (#4837), and `E`, a letter with no value (#4833).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn shows(source: &str, want: &str) {
    let doc = load(&format!(r#"<p name="p">{source}</p>"#)).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), want, "{source}");
}

fn simplified(cases: &[(&str, &str)]) {
    for (math, want) in cases {
        shows(&format!("<math simplify>{math}</math>"), want);
    }
}

#[test]
fn an_exact_function_of_an_exact_number_is_worked_out() {
    simplified(&[
        ("floor(pi)", "3"),
        ("ceil(-sqrt(2))", "-1"),
        ("round(-pi)", "-3"),
        ("max(pi,3)", "π"),
        ("min(pi,e,3)", "e"),
        ("abs(1-sqrt(2))", "-1 + sqrt(2)"),
        ("sign(-pi)", "-1"),
        // What roundoff would decide, or a letter does, is left.
        ("sign(sqrt(2)+x)", "sign(x + sqrt(2))"),
        ("max(pi,x)", "max(π, x)"),
        ("std(1,2)", "std(1, 2)"),
    ]);
}

#[test]
fn round_to_decimal_places_is_computed_everywhere() {
    simplified(&[
        ("round(1.005,2)", "1.01"),
        ("round(1234,-2)", "1200"),
        ("round(x,1)", "round(x, 1)"),
    ]);
    shows(
        "<number>round(3.14159,1)</number>|<number>round(3.14159,1)+1</number>",
        "3.1|4.1",
    );
    shows(
        "<boolean>round(2.71828,2)=2.72</boolean>|<boolean>round(2.71828,2)=2.71</boolean>",
        "true|false",
    );
}

#[test]
fn a_capital_e_has_no_value() {
    shows(
        "<number>E</number>|<number>E+1</number>|<isNumber>E</isNumber>|<number>1E-300</number>|<number>e^0</number>",
        "NaN|NaN|false|NaN|1",
    );
    shows(
        r#"<function name="f" variable="E">E^2</function>$$f(3)|<boolean>E=e</boolean>"#,
        "9|false",
    );
}

#[test]
fn a_tuple_is_one_argument_of_count() {
    simplified(&[
        ("count((1,2),3)", "2"),
        ("count([3,17,4])", "1"),
        ("count(3,17,4)", "3"),
    ]);
}
