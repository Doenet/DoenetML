//! A `<function>` made of a conditional is the function of the case shown
//! (`function.formula`, VALUES-1.2, #5205), however a case gives it: as text,
//! by a reference to a function or a math, or as a function written there.

mod common;
use common::*;

use cells_core::testing::test_utils::load;

/// What `$$k(…)` shows while `b` is false, then true.
fn shown(setup: &str, k: &str, calls: &str) -> [String; 2] {
    let mut doc = load(&format!(
        r#"<booleanInput name="b"><label>b</label></booleanInput>
           <setup>{setup}<function name="k">{k}</function></setup><p name="p">{calls}</p>"#
    ))
    .unwrap();
    let codes: Vec<String> = (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .collect();
    assert!(codes.is_empty(), "{k}: {codes:?}");
    let off = text(&doc, "p");
    set(&mut doc, "b", "value", 1.0);
    let on = text(&doc, "p");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(text(&doc, "p"), off, "{k}: and back");
    [off, on]
}

fn cases(yes: &str, no: &str) -> String {
    format!(
        r#"<conditionalContent><case condition="$b">{yes}</case><else>{no}</else></conditionalContent>"#
    )
}

#[test]
fn each_case_gives_it_its_own_way() {
    let setup = r#"<function name="f">2x</function><function name="g">x^2</function>
        <math name="mf">2x</math><math name="mg">x^2</math>"#;
    for (yes, no) in [
        ("2x", "x^2"),
        ("$f", "$g"),
        ("$mf", "$mg"),
        ("$f", "x^2"),
        ("$f", "<function>x^2</function>"),
        ("<math>2x</math>", "x^2"),
    ] {
        assert_eq!(
            shown(setup, &cases(yes, no), "$$k(6)"),
            ["36", "12"],
            "{yes} {no}"
        );
    }
    assert_eq!(
        shown(setup, &format!("{}+3", cases("2x", "x^2")), "$$k(6)"),
        ["39", "15"]
    );
    // Cases of conditions of their own, and one with nothing shown.
    let two = r#"<conditionalContent><case condition="$b">$f</case><case condition="not $b">$g</case></conditionalContent>"#;
    assert_eq!(shown(setup, two, "$$k(6)"), ["36", "12"]);
    let one = r#"<conditionalContent condition="$b">$f</conditionalContent>"#;
    assert_eq!(shown(setup, one, "$$k(6)"), ["0", "12"]);
}

/// The function a case names is taken whole: its domain, the points it goes
/// through and its variables.
#[test]
fn a_function_named_in_a_case_is_taken_whole() {
    assert_eq!(
        shown(
            r#"<function name="f" through="(0,1) (5,6)"/><function name="g" domain="(0,2)">x^2</function>"#,
            &cases("$f", "$g"),
            "$$k(1) $$k(3)"
        ),
        ["1 ＿", "2 4"]
    );
    let two = r#"<function name="f" variables="s t">s+2t</function><function name="g" variables="s t">s t</function>"#;
    assert_eq!(shown(two, &cases("$f", "$g"), "$$k(3,4)"), ["12", "11"]);
    assert_eq!(
        shown(
            two,
            r#"<conditionalContent condition="$b">$f</conditionalContent>"#,
            "$$k(3,4)"
        ),
        ["0", "11"]
    );
}

/// Beside other text of the formula, the case shown is text of it, and
/// nothing while none is, as in a `<math>` (conditionalContent.in-math).
#[test]
fn a_conditional_beside_other_text_is_the_case_shown() {
    let one =
        |held: &str| format!(r#"<conditionalContent condition="$b">{held}</conditionalContent>"#);
    for (k, shows) in [
        (format!("{}+3", one("2x")), ["3", "15"]),
        (format!("x{}", one("+3")), ["6", "9"]),
        (format!("x^{}", one("2")), ["6^＿", "36"]),
        (format!("{}+x", one("<math>2x</math>")), ["6", "18"]),
        (format!("{}{}", one("2x"), cases("", "x^2")), ["36", "12"]),
        (format!("3+{}", cases("2x", "x^2")), ["39", "15"]),
    ] {
        assert_eq!(shown("", &k, "$$k(6)"), shows, "{k}");
    }
}
