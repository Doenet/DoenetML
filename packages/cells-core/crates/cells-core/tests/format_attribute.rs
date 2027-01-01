//! `format` on the math types that are numbers or matrices (#2866): a
//! `<clampNumber>` reads its own text as LaTeX where it says `latex`, as
//! a `<math>` does; an `<evaluate>` and a `<matrix>` have no text of
//! their own, so it changes nothing there, as in the current core. Each
//! reads it back. And an `<argMax>`'s `functionSymbols`, which the
//! current core takes.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn shows(source: &str, expected: &str) {
    let doc = load(&format!(r#"<p name="q">{source}</p>"#)).unwrap();
    assert_eq!(text(&doc, "q"), expected, "{source}");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn a_clamped_number_reads_its_text_as_latex() {
    shows(
        r#"<clampNumber format="latex" name="c">\frac{1}{4}</clampNumber> $c.format"#,
        "0.25 latex",
    );
    shows(r#"<clampNumber format="text">1/4</clampNumber>"#, "0.25");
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

/// An `<argMax>` and an `<argMin>` read their operands' text by their
/// `functionSymbols` too, as a `<math>` does; of numbers, it changes no
/// position.
#[test]
fn an_arg_max_takes_function_symbols() {
    shows(r#"<argMax functionSymbols="h">1 3 2</argMax>"#, "2");
    shows(r#"<argMin functionSymbols="h, g">3 1 2</argMin>"#, "2");
}
