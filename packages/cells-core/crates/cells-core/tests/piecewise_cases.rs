//! A `<piecewiseFunction>`'s formula as LaTeX (ADR 0104): its pieces
//! combined into cases, as the current core's `latex` of one combines them
//! (`piecewisefunction.test.ts`). The formula as math, and math reading
//! it, are in `src/components/values/piecewise_function.spec.rs`.

use cells_core::sym::Display;
use cells_core::testing::test_utils::load_unpruned;

/// The LaTeX of `f`'s formula, as the bridge writes it.
fn latex(doenet: &str) -> String {
    let doc = load_unpruned(doenet).unwrap();
    let expr = doc.cell("f", "expr").unwrap();
    doc.display_latex(expr, &Display::default())
}

#[test]
fn a_step_is_two_cases_the_last_otherwise() {
    assert_eq!(
        latex(
            r#"<piecewiseFunction name="f">
                 <function domain="(0,Infinity)">1</function>
                 <function>0</function>
               </piecewiseFunction>"#
        ),
        "\\begin{cases}\n    1 & \\text{if } x > 0\\\\\n    0 & \\text{otherwise}\n\\end{cases}"
    );
}

#[test]
fn a_piece_takes_what_no_earlier_piece_took_and_pieces_of_one_formula_share_a_line() {
    // "global extrema, find single points from gaps".
    assert_eq!(
        latex(
            r#"<piecewiseFunction name="f" domain="(-5,5)">
                 <function domain="(-1,0.1)">3</function>
                 <function domain="(3,4)">1/x-1</function>
                 <function domain="(4,5)">1/x-1</function>
                 <function domain="(-6,Infinity)">-2-(x+4)^2</function>
               </piecewiseFunction>"#
        ),
        "\\begin{cases}\n    3 & \\text{if } -1 < x < 0.1\\\\\n    \
         \\frac{1}{x} - 1 & \\text{if } 3 < x < 4 \\text{ or }4 < x < 5\\\\\n    \
         -2 - \\left(x + 4\\right)^{2} & \\text{if } -6 < x \\le -1 \\text{ or }0.1 \\le x \\le 3 \
         \\text{ or }x = 4 \\text{ or }x \\ge 5\n\\end{cases}"
    );
}

#[test]
fn a_whole_line_piece_takes_over_an_earlier_line_of_its_formula() {
    assert_eq!(
        latex(
            r#"<piecewiseFunction name="f">
                 <function domain="(0,Infinity)">1</function>
                 <function domain="(-Infinity,0)">0</function>
                 <function>1</function>
                 <function>x^2</function>
               </piecewiseFunction>"#
        ),
        "\\begin{cases}\n    0 & \\text{if } x < 0\\\\\n    1 & \\text{otherwise}\n\\end{cases}"
    );
}

#[test]
fn a_first_piece_on_the_whole_line_is_the_formula_alone() {
    assert_eq!(
        latex(
            r#"<piecewiseFunction name="f">
                 <function>x^2</function>
                 <function domain="(0,1)">x</function>
               </piecewiseFunction>"#
        ),
        "x^{2}"
    );
}

#[test]
fn its_variable_is_written_or_its_first_pieces() {
    assert_eq!(
        latex(
            r#"<piecewiseFunction name="f" variables="t">
                 <function domain="(0,Infinity)">x</function>
                 <function domain="(-Infinity, 0]" variables="y">2-y</function>
               </piecewiseFunction>"#
        ),
        "\\begin{cases}\n    t & \\text{if } t > 0\\\\\n    2 - t & \\text{if } t \\le 0\n\\end{cases}"
    );
    assert_eq!(
        latex(
            r#"<piecewiseFunction name="f">
                 <function domain="(0,Infinity)" variables="q">q</function>
                 <function domain="(-Infinity, 0)" variables="y">2-y</function>
               </piecewiseFunction>"#
        ),
        "\\begin{cases}\n    q & \\text{if } q > 0\\\\\n    2 - q & \\text{if } q < 0\n\\end{cases}"
    );
}

/// A piece with no formula is a blank on its line where the function is
/// drawn; its formula read as a value is the blank (#4828).
#[test]
fn a_piece_with_no_formula_is_drawn_as_a_blank_on_its_line() {
    for piece in [
        r#"<function through="(0,0) (1,1) (2,0)"/>"#,
        r#"<clampFunction><function>x^2</function></clampFunction>"#,
    ] {
        let doc = load_unpruned(&format!(
            r#"<piecewiseFunction name="f"><function domain="[0,1]">x+5</function>{piece}</piecewiseFunction>
               <text name="t">$f.formula</text>"#
        ))
        .unwrap();
        let drawn = doc.cell("f", "drawn").unwrap();
        assert_eq!(
            doc.display_latex(drawn, &Display::default()),
            "\\begin{cases}\n    x + 5 & \\text{if } 0 \\le x \\le 1\\\\\n    ＿ & \\text{otherwise}\n\\end{cases}"
        );
        assert_eq!(doc.text_value(doc.cell("t", "value").unwrap()), "＿");
    }
}
