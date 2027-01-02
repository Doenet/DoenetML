//! A math simplified under its `assumptions`, or as a reference says, is
//! the math it was written as, simplified (REFERENCES-2.3): an extend that
//! simplifies shares its source's content under the source's assumptions,
//! a number is a number, and a value written to it is taken, as with a
//! `simplify` written alone. Each was lost with no diagnostic: the extend
//! showed `sqrt(x²)`, the number a blank, and what was typed went nowhere.

mod common;
use cells_core::testing::test_utils::load;

/// Loads `source` with `<p name="p">{shown}</p>` and inputs bound to what
/// `steps` type into, and checks what shows at first and after each.
fn check(source: &str, shown: &str, first: &str, steps: &[(&str, &str, &str)]) {
    let mut inputs = String::new();
    for &(to, ..) in steps {
        let input = format!(r#"<mathInput name="i{to}" bindValueTo="${to}"/>"#);
        if !inputs.contains(&input) {
            inputs.push_str(&input);
        }
    }
    let mut doc = load(&format!(r#"{source}{inputs}<p name="p">{shown}</p>"#)).unwrap();
    let text = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(text(&doc), first, "{source}");
    for (to, typed, after) in steps {
        common::type_into(&mut doc, &format!("i{to}"), typed);
        assert_eq!(text(&doc), *after, "{source}: {typed} into {to}");
    }
}

#[test]
fn an_extend_that_simplifies_keeps_the_assumptions() {
    check(
        r#"<math name="m" assumptions="x>0">sqrt(x^2)</math><math name="e" extend="$m" simplify="full"/>"#,
        "$m|$e",
        "sqrt(x²)|x",
        &[
            ("e", "sqrt(x^4)", "sqrt(x⁴)|x²"),
            ("m", "sqrt(x^6)+1", "sqrt(x⁶) + 1|x³ + 1"),
        ],
    );
    check(
        r#"<math name="m" assumptions="x>0">4</math><math name="e" extend="$m" simplify="full"/>"#,
        "$m|$e",
        "4|4",
        &[("e", "5", "5|5"), ("e", "sqrt(x^2)", "sqrt(x²)|x")],
    );
    check(
        r#"<math name="m" simplify="full" assumptions="x>0">sqrt(x^2)</math><math name="e" extend="$m" simplify="none"/>"#,
        "$m|$e",
        "x|sqrt(x²)",
        &[("e", "y+y", "2 y|y + y"), ("m", "z+z", "2 z|z + z")],
    );
    check(
        r#"<interval name="m" assumptions="x>0">(0, sqrt(x^2))</interval><interval name="e" extend="$m" simplify="full"/>"#,
        "$e",
        "(0, x)",
        &[],
    );
}

#[test]
fn a_number_or_a_math_takes_what_is_written() {
    for setting in [
        r#"simplify="full""#,
        r#"simplify="full" assumptions="x>0""#,
        r#"simplify="$t""#,
        r#"simplify="$t" assumptions="x>0""#,
    ] {
        let t = r#"<setup><text name="t">full</text></setup>"#;
        for written in ["4", "2+2"] {
            check(
                &format!(r#"{t}<math name="m" {setting}>{written}</math>"#),
                "$m",
                "4",
                &[("m", "y+y", "2 y"), ("m", "5", "5")],
            );
        }
        for a in ["math", "number"] {
            check(
                &format!(r#"{t}<{a} name="a">4</{a}><math name="m" {setting}>$a</math>"#),
                "$a|$m",
                "4|4",
                &[("m", "9", "9|9")],
            );
        }
        check(
            &format!(r#"{t}<math name="m" {setting}>(1,2)</math>"#),
            "$m",
            "(1, 2)",
            &[("m", "(5,y+y)", "(5, 2 y)")],
        );
    }
}

#[test]
fn a_number_that_becomes_a_sum_is_simplified() {
    let mut doc = load(
        r#"<math name="a">4</math><math name="m" simplify>$a</math><mathInput name="i" bindValueTo="$a"/><p name="p">$a|$m</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    for (typed, shown) in [("y+y", "y + y|2 y"), ("5", "5|5"), ("z+z", "z + z|2 z")] {
        common::type_into(&mut doc, "i", typed);
        assert_eq!(doc.rendered_text(p), shown, "{typed}");
    }
}
