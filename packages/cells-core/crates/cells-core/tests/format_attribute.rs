//! `format` on the math types that are numbers or matrices (#2866): a
//! `<clampNumber>` and a `<wrapNumberPeriodic>` read their own text as
//! LaTeX where it says `latex`, as a `<math>` does; an `<evaluate>` and a
//! `<matrix>` have no text of their own, so it changes nothing there, as
//! in the current core. Each reads it back. And what a `<periodicSet>`
//! does to its value, as a `<math>`: `simplify`, `expand`,
//! `createVectors` and `createIntervals`. And the other math attributes
//! of these types the current core takes: an `<argMax>`'s
//! `functionSymbols`, a `<piecewiseFunction>`'s `throughSlopes`.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn shows(source: &str, expected: &str) {
    shows_after("", source, expected);
}

/// What `source` shows after `before`, written outside its paragraph.
fn shows_after(before: &str, source: &str, expected: &str) {
    let doc = load(&format!(r#"{before}<p name="q">{source}</p>"#)).unwrap();
    assert_eq!(text(&doc, "q"), expected, "{source}");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn a_clamped_or_wrapped_number_reads_its_text_as_latex() {
    shows(
        r#"<clampNumber format="latex" name="c">\frac{1}{4}</clampNumber> $c.format"#,
        "0.25 latex",
    );
    shows(r#"<clampNumber format="text">1/4</clampNumber>"#, "0.25");
    shows(
        r#"<wrapNumberPeriodic format="latex" upperValue="2">\frac{5}{2}</wrapNumberPeriodic>"#,
        "0.5",
    );
    // With `parseScientificNotation` too.
    shows(
        r#"<clampNumber format="latex" parseScientificNotation upperValue="1E5">2E3</clampNumber>"#,
        "2000",
    );
}

#[test]
fn format_changes_nothing_on_an_evaluate_or_a_matrix() {
    shows(
        r#"<function name="f">2x</function><evaluate function="$f" input="3" format="latex"/>"#,
        "6",
    );
    shows(
        r#"<matrix format="latex" name="m"><row>1 2</row></matrix> $m.format"#,
        "[[1, 2]] latex",
    );
}

#[test]
fn a_periodic_set_simplifies_its_value() {
    let set = |attr: &str| {
        format!(r#"<periodicSet name="p" offsets="pi/4+pi  x(x+1)" period="2pi+pi" {attr}/>"#)
    };
    shows_after(
        &set("simplify"),
        "$p | $p.offsets | $p.period | $p.simplify",
        "periodic_set((5 π/4, 3 π, -∞, ∞), (x (x + 1), 3 π, -∞, ∞)) | π/4 + π, x (x + 1) | 2 π + π | full",
    );
    shows_after(
        &set("expand"),
        "$p",
        "periodic_set((5 π/4, 3 π, -∞, ∞), (x² + x, 3 π, -∞, ∞))",
    );
    shows_after(
        &set("createVectors createIntervals"),
        "$p",
        "periodic_set((π/4 + π, 2 π + π, -∞, ∞), (x (x + 1), 2 π + π, -∞, ∞))",
    );
    shows_after(
        r#"<periodicSet name="p" offsets="pi/4+pi" period="pi" simplify/><periodicSet name="r" offsets="pi/4" period="pi"/>"#,
        "<boolean>$p = $r</boolean>",
        "true",
    );
}

/// An `<argMax>` and an `<argMin>` read their operands' text by their
/// `functionSymbols` too, as a `<math>` does; of numbers, it changes no
/// position.
#[test]
fn an_arg_max_takes_function_symbols() {
    shows(r#"<argMax functionSymbols="h">1 3 2</argMax>"#, "2");
    shows(r#"<argMin functionSymbols="h, g">3 1 2</argMin>"#, "2");
}

/// A `<piecewiseFunction>` takes `throughSlopes`, as the current core's,
/// which has no through points for them: its values are its pieces'.
#[test]
fn a_piecewise_function_takes_through_slopes() {
    shows_after(
        r#"<piecewiseFunction name="f" throughSlopes="1 2"><function domain="(-inf,0]">x</function><function domain="(0,inf)">2x</function></piecewiseFunction>"#,
        "$$f(-1) $$f(1)",
        "-1 2",
    );
}
