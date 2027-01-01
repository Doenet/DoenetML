//! A function made from a function, and each piece of a piecewise one, seek
//! their extrema as far as the inner function's `xScale` says, which no
//! reference reads; an `xScale` of the outer one's own goes first (#5349).

mod common;
use cells_core::testing::test_utils::load;
use common::text;

fn shown(functions: &str, reads: &str) -> String {
    let doc = load(&format!(
        r#"<setup>{functions}</setup><p name="p">{reads}</p>"#
    ))
    .unwrap();
    text(&doc, "p")
}

#[test]
fn a_function_in_a_function_gives_its_scale() {
    let f = r#"<function name="h" xScale="10">(x-500)^2</function><function name="r">$h</function>
        <function name="f"><function xScale="10">(x-500)^2</function></function>
        <function name="own" xScale="1"><function xScale="10">(x-500)^2</function></function>"#;
    assert_eq!(
        shown(f, "$f.minima|$r.minima|$own.minima"),
        "(500, 0)|(500, 0)|"
    );
}

#[test]
fn a_piece_is_sought_to_its_own_scale() {
    let piece = r#"<function domain="[0,infinity)" xScale="10">(x-500)^2</function>"#;
    let f = format!(
        r#"<piecewiseFunction name="f"><function domain="(-infinity,0)">x^2+1</function>{piece}</piecewiseFunction>
        <piecewiseFunction name="n"><piecewiseFunction xScale="10" domain="[0,infinity)">{piece}</piecewiseFunction></piecewiseFunction>"#
    );
    assert_eq!(shown(&f, "$f.minima|$n.minima"), "(500, 0)|(500, 0)");
}

/// Pieces within pieces: each leaf to its own, a written one of a function
/// over it first.
#[test]
fn a_piece_of_a_piece_is_sought_to_its_own_scale() {
    let piece = r#"<function domain="[0,infinity)" xScale="10">(x-500)^2</function>"#;
    let near = r#"<function domain="(-infinity,0)">(x+5)^2-1</function>"#;
    let f = format!(
        r#"<piecewiseFunction name="f"><piecewiseFunction>{near}{piece}</piecewiseFunction></piecewiseFunction>
        <piecewiseFunction name="g"><piecewiseFunction><piecewiseFunction>{near}{piece}</piecewiseFunction></piecewiseFunction></piecewiseFunction>
        <piecewiseFunction name="of">$f</piecewiseFunction>
        <piecewiseFunction name="mid"><piecewiseFunction xScale="1">{near}<piecewiseFunction>{piece}</piecewiseFunction></piecewiseFunction></piecewiseFunction>
        <piecewiseFunction name="top" xScale="1"><piecewiseFunction>{near}{piece}</piecewiseFunction></piecewiseFunction>"#
    );
    let both = "(-5, -1), (500, 0)";
    assert_eq!(
        shown(&f, "$f.minima|$g.minima|$of.minima|$mid.minima|$top.minima"),
        format!("{both}|{both}|{both}|(-5, -1)|(-5, -1)")
    );
    assert_eq!(shown(&f, "$$f(501) $$g(-5) $$mid(502)"), "1 -1 4");
}
