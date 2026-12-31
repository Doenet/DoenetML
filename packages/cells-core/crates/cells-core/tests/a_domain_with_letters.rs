//! A piece whose domain has a letter for an end is among the cases a
//! `<piecewiseFunction>` shows, its domain as written, and holds no number
//! (piecewiseFunction.shown, #5272).

use cells_core::testing::test_utils::load;

/// The lines of the cases `pieces` show, after `before`.
fn cases(before: &str, pieces: &str) -> Vec<String> {
    let doc = load(&format!(
        r#"<setup>{before}<piecewiseFunction name="f">{pieces}</piecewiseFunction></setup><m name="m">$f</m><text name="t">$m.latex</text>"#
    ))
    .unwrap();
    let latex = doc.rendered_text(doc.resolve_path("t").unwrap());
    let body = latex
        .trim_start_matches("\\begin{cases}")
        .trim_end_matches("\\end{cases}");
    body.split("\\\\").map(|l| l.trim().to_string()).collect()
}

#[test]
fn a_piece_with_a_letter_has_its_line() {
    assert_eq!(
        cases(
            "",
            r#"<function domain="(s,t)">x</function><function domain="(0,1)">x^2</function><function>5</function>"#
        ),
        [
            r"x & \text{if } s < x < t",
            r"x^{2} & \text{if } 0 < x < 1",
            r"5 & \text{otherwise}"
        ]
    );
}

#[test]
fn one_end_a_point_and_a_line_shared() {
    assert_eq!(
        cases(
            "",
            r#"<function domain="[2,2b)">x</function><function domain="(0,1)">x</function><function domain="[c,c]">7</function><function domain="(5,6)">x</function><function domain="[0,pi)">8</function><function domain="(q,infinity)">9</function><function domain="[-infinity,a]">y</function>"#
        ),
        [
            r"x & \text{if } 2 \le x < 2 b \text{ or }0 < x < 1",
            r"7 & \text{if } x = c",
            r"x & \text{if } 5 < x < 6",
            r"8 & \text{if } x = 0 \text{ or }1 \le x < 3.14",
            r"9 & \text{if } x > q",
            r"y & \text{if } x \le a"
        ]
    );
}

/// An end that is a number, though written with words, is one.
#[test]
fn a_number_in_words_is_a_number() {
    assert_eq!(
        cases("", r#"<function domain="[0,sqrt(4))">x</function>"#),
        [r"x & \text{if } 0 \le x < 2"]
    );
}

#[test]
fn an_extend_has_the_domain_of_its_source() {
    let pieces = r#"<function extend="$k"/><function>2</function>"#;
    assert_eq!(
        cases(
            r#"<function name="k" extend="$k2"/><function name="k2" domain="[1,a]">x</function>"#,
            pieces
        ),
        [r"x & \text{if } 1 \le x \le a", r"2 & \text{otherwise}"]
    );
    // One that extends itself ends, in error.
    let doc = load(&format!(
        r#"<function name="k" extend="$k">x</function><piecewiseFunction>{pieces}</piecewiseFunction>"#
    ))
    .unwrap();
    assert!(!doc.diagnostics().is_empty());
}

/// Every way the domain itself reads an infinite end is one here too, alone
/// or beside a letter.
#[test]
fn an_infinite_end_is_no_letter() {
    for inf in ["inf", "Inf", "infinity", "Infinity", "oo", "\u{221e}"] {
        assert_eq!(
            cases(
                "",
                &format!(
                    r#"<function domain="(-{inf},0]">x</function><function domain="(0,+{inf})">7</function>"#
                )
            ),
            [r"x & \text{if } x \le 0", r"7 & \text{if } x > 0"],
            "{inf}"
        );
        assert_eq!(
            cases(
                "",
                &format!(
                    r#"<function domain="(-{inf},a]">x</function><function domain="(b,{inf})">7</function>"#
                )
            ),
            [r"x & \text{if } x \le a", r"7 & \text{if } x > b"],
            "{inf}"
        );
    }
}

/// So are the words that are numbers; a letter is one end's alone.
#[test]
fn a_word_that_is_a_number_is_one() {
    for (end, shown) in [("pi", "3.14"), ("e", "2.72"), ("2pi", "6.28")] {
        assert_eq!(
            cases("", &format!(r#"<function domain="[0,{end})">x</function>"#)),
            [format!(r"x & \text{{if }} 0 \le x < {shown}")],
            "{end}"
        );
    }
}

/// LaTeX is not how a domain is written, a piece's or any function's: an
/// error at it.
#[test]
fn an_end_in_latex_is_no_domain() {
    for source in [
        r#"<function domain="[0,\infty)">x</function>"#,
        r#"<piecewiseFunction><function domain="[0,\infty)">x</function></piecewiseFunction>"#,
    ] {
        let doc = load(source).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["cells-bad-math"], "{source}");
    }
}
