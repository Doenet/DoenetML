//! What a comparison says of infinities, by the signs written, a zero's
//! included (boolean.compare, #6002), and how many sign errors
//! `numSignErrorsMatched` forgives: at most that many, so a right answer is
//! right (boolean.sign-errors).

use cells_core::testing::test_utils::load;

/// The credit of an award with `attrs` and `content`, answered `latex`.
fn credit(attrs: &str, content: &str, latex: &str) -> f64 {
    let mut doc = load(&format!(
        r#"<answer name="a"><mathInput name="i"/><award {attrs}>{content}</award></answer>"#
    ))
    .unwrap();
    let i = doc.resolve_path("i").unwrap();
    let typed = doc.parse_math_latex_for(i, latex).unwrap();
    doc.act(i, "updateImmediateValue", &[typed]);
    doc.act(i, "updateValue", &[]);
    doc.act(doc.resolve_path("a").unwrap(), "submitAnswer", &[]);
    doc.value("a", "creditAchieved").unwrap()
}

#[test]
fn an_infinity_is_not_the_opposite_one() {
    for attrs in [
        "",
        "symbolicEquality",
        r#"allowedErrorInNumbers="0.1""#,
        r#"allowedErrorInNumbers="0""#,
    ] {
        for (award, typed, earned) in [
            ("<math>3/-0</math>", r"\frac{3}{0}", 0.0),
            ("<math>3/0</math>", r"\frac{3}{-0}", 0.0),
            ("<math>3/-0</math>", r"\frac{3}{-0}", 1.0),
            ("<math>3/0</math>", r"\frac{3}{0}", 1.0),
            ("-infinity", r"\infty ", 0.0),
            ("-infinity", r"-\infty ", 1.0),
            ("(1,<math>3/-0</math>)", r"(1,\frac{3}{0})", 0.0),
        ] {
            assert_eq!(
                credit(attrs, award, typed),
                earned,
                "{attrs} {award} {typed}"
            );
        }
    }
}

#[test]
fn a_right_answer_has_no_more_sign_errors_than_forgiven() {
    for (count, award, typed, earned) in [
        (1, "x", "x", 1.0),
        (1, "5", "5", 1.0),
        (1, "infinity", r"\infty ", 1.0),
        (1, "(1,x)", "(1,x)", 1.0),
        (1, "x+y", "x-y", 1.0),
        (1, "x+y+z", "x-y-z", 0.0),
        (2, "x+y+z", "x-y-z", 1.0),
        (2, "x+y+z", "x-y+z", 1.0),
        (2, "x+y+z", "x+y+z", 1.0),
        (2, "x+y", "x+2y", 0.0),
        (0, "x+y", "x-y", 0.0),
    ] {
        let attrs = format!(r#"numSignErrorsMatched="{count}""#);
        assert_eq!(
            credit(&attrs, award, typed),
            earned,
            "{count} {award} {typed}"
        );
    }
}
