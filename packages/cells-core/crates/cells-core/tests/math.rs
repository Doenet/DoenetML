//! `<math>`: numeric expressions lower to operators at build time; symbolic
//! ones are math cells holding engine handles, instantiated and evaluated by
//! symbolic instructions.

mod common;

use cells_core::Document;
use cells_core::program::Op;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use common::{req, set_unchecked};

/// Whether the program runs the engine, other than for a lowered math's
/// expression, which it makes only while the value is missing (ADR 0046).
fn has_symbolic(doc: &Document) -> bool {
    doc.program.instrs.iter().any(|i| {
        matches!(i.op, Op::Sym(..))
            && !matches!(
                doc.program.sym_kind(&i.op),
                Some(cells_core::program::SymKind::InstantiateBlank { .. })
            )
    })
}

#[test]
fn numeric_math_lowers_to_operators_and_inverts_through_them() {
    let mut doc =
        load(r#"<numberInput name="a" value="2"/><math name="m">3$a + 2</math>"#).unwrap();
    assert_eq!(doc.value("m", "value"), Some(8.0));
    assert!(!has_symbolic(&doc), "a numeric math is plain operators");
    // Mul then Add: two instructions, reading the literals' constants;
    // and the expression shown while the value is missing (ADR 0046).
    assert_eq!(doc.program.len(), 3);
    assert_eq!(
        doc.n_const, 8,
        "the document's two credit cells, 3 and 2, the anchor a math has outside a graph, \
         and the document's check work's `justSubmitted`, 0 and infinity (ADR 0097)"
    );
    let expr = doc.cell("m", "expr").unwrap();
    assert!(
        doc.cells[expr.index()].is_nan(),
        "no expression while the value is there"
    );
    // Dragging the math's value inverts through the lowered chain.
    set_unchecked(&mut doc, "m", "value", 14.0);
    assert_eq!(doc.value("a", "value"), Some(4.0));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_literal_operand_is_one_cell_for_every_iteration() {
    // A literal is a constant, and the build keeps one per value, not
    // one per iteration.
    let body = |n: &str| {
        format!(
            r#"<repeatForSequence name="r" length="5" valueName="v"><number name="n">{n}</number></repeatForSequence>"#
        )
    };
    // Unfolded: every iteration's `$v` is computed from its index, so the
    // operators run; folded, they read only constants (ADR 0028).
    let unfolded = |src: &str| {
        let options = cells_core::LoadOptions {
            fold: false,
            ..Default::default()
        };
        let json = cells_core::testing::test_utils::dast_json(src);
        cells_core::Document::load(json.as_bytes(), options)
            .unwrap()
            .0
    };
    let doc = unfolded(&body("$v^2 + max($v, 3)"));
    let plain = unfolded(&body("$v"));
    assert_eq!(doc.n_const, plain.n_const + 2, "one cell for 2, one for 3");
    let value = |doc: &cells_core::Document| {
        let n = doc.resolve_path("r[4].n").unwrap();
        doc.cells[doc.prop_cells(n, "value").unwrap()[0].index()]
    };
    assert_eq!(value(&doc), 20.0);
    assert_eq!(reference::check(&doc), None);
    let folded = load(&body("$v^2 + max($v, 3)")).unwrap();
    assert_eq!(value(&folded), 20.0);
    assert!(folded.program.is_empty(), "every operator folds");
}

#[test]
fn number_children_accept_math_text() {
    let doc = load(r#"<numberInput name="a" value="3"/><number name="n">2$a^2 - (1 + $a)/2</number><number name="k">4 * pi</number>"#).unwrap();
    assert_eq!(doc.value("n", "value"), Some(16.0));
    assert!((doc.value("k", "value").unwrap() - 4.0 * std::f64::consts::PI).abs() < 1e-12);
    assert!(!has_symbolic(&doc));
}

#[test]
fn symbolic_math_is_a_handle_and_evaluates_to_nan() {
    let doc = load(r#"<numberInput name="a" value="2"/><math name="f">x^2 + $a</math><number name="n">$f</number>"#).unwrap();
    assert!(doc.value("f", "value").unwrap().is_nan());
    assert!(doc.value("n", "value").unwrap().is_nan());
    assert!(has_symbolic(&doc));
    let handle = doc.value("f", "expr").unwrap();
    assert!(handle.fract() == 0.0 && handle >= 0.0);
    // The handle is derived from the template and `a`: no inverse.
    let mut doc = doc;
    let tick = doc.request(&[req(&doc, "f", "expr", 0.0)]);
    assert_eq!(tick.dropped.len(), 1);
    assert_eq!(doc.math_text(doc.cell("f", "expr").unwrap()), "x^2 + 2");
    doc.request(&[req(&doc, "a", "value", 5.0)]);
    assert_eq!(doc.math_text(doc.cell("f", "expr").unwrap()), "x^2 + 5");
}

#[test]
fn evaluate_at_feeds_a_symbolic_math_into_a_numeric_cell() {
    let mut doc = load(
        r#"<numberInput name="a" value="2"/><numberInput name="t" value="3"/>
           <math name="f">x^2 + $a</math>
           <evaluate name="e" function="$f" input="$t"/>
           <graph><point name="p" x="$t" y="$e"/></graph>"#,
    )
    .unwrap();
    // The evaluation of a symbolic math is symbolic (ADR 0081), and its
    // value the expression's.
    assert_eq!(doc.value("e", "value"), Some(11.0));
    // Both the symbolic expression's cell leaf and the input are live.
    doc.request(&[req(&doc, "t", "value", 4.0)]);
    assert_eq!(doc.value("e", "value"), Some(18.0));
    doc.request(&[req(&doc, "a", "value", 1.0)]);
    assert_eq!(doc.value("e", "value"), Some(17.0));
    // No symbolic inverse: dragging the point's y is dropped, x still moves.
    let tick = doc.request(&[req(&doc, "p", "y", 5.0), req(&doc, "p", "x", 2.0)]);
    assert_eq!(tick.dropped.len(), 1);
    assert_eq!(doc.value("t", "value"), Some(2.0));
    assert_eq!(doc.value("e", "value"), Some(5.0));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn math_of_math_lowers_through_and_a_symbolic_leaf_stays_symbolic() {
    let doc = load(r#"<numberInput name="a" value="2"/><math name="m">$a + 1</math><math name="n">2$m</math><math name="g">$m + y</math>"#).unwrap();
    assert_eq!(doc.value("n", "value"), Some(6.0));
    assert!(doc.value("g", "value").unwrap().is_nan());
    // `$m` inside g is a numeric leaf: the lowered m's value, not its tree.
    assert_eq!(doc.math_text(doc.cell("g", "expr").unwrap()), "3 + y");
    assert!(
        doc.value("m", "expr").unwrap().is_nan(),
        "a numeric math is not a math cell"
    );
}

/// Math text the engine does not read is an error; text it reads with a
/// missing operand is the blank there, as the current core shows it (ADR
/// 0083).
#[test]
fn math_parse_errors_are_reported() {
    let (code, m) = load_error(r#"<math name="m">(1 + 2</math>"#);
    assert_eq!(code, "cells-bad-math", "{m}");
    let doc = load(r#"<math name="m">3 +</math>"#).unwrap();
    assert_eq!(doc.math_text(doc.cell("m", "expr").unwrap()), "3+");
}

#[test]
fn function_calls_lower_to_their_operators() {
    let mut doc = load(
        r#"<numberInput name="a" value="2.6"/><numberInput name="b" value="-4"/>
<number name="r">round($a)</number>
<number name="f">floor($a) + 1</number>
<number name="lo">min($a, $b, 0)</number>
<number name="hi">max($a, 2$b)</number>
<number name="c">clamp(3$a, -2*3, 6)</number>
<number name="k">max(1, round(2.5)) + floor(-0.5)</number>"#,
    )
    .unwrap();
    assert_eq!(doc.value("r", "value"), Some(3.0));
    assert_eq!(doc.value("f", "value"), Some(3.0));
    assert_eq!(doc.value("lo", "value"), Some(-4.0));
    assert_eq!(doc.value("hi", "value"), Some(2.6));
    assert_eq!(doc.value("c", "value"), Some(6.0));
    assert_eq!(doc.value("k", "value"), Some(2.0), "constant calls fold");
    assert!(!has_symbolic(&doc));
    // A clamp inverts by projection: asking for 9 asks for 6, so a = 2.
    set_unchecked(&mut doc, "c", "value", 9.0);
    assert_eq!(doc.value("a", "value"), Some(2.0));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_nested_call_builds_the_same_operators_as_a_chain_of_numbers() {
    let ops = |src: &str| {
        let doc = load(src).unwrap();
        doc.program
            .instrs
            .iter()
            .map(|i| match (i.op, doc.program.vec_op(&i.op)) {
                (_, Some(v)) => format!("{v:?}"),
                (Op::Min(..), _) => "Min".to_string(),
                (other, _) => format!("{other:?}"),
            })
            .collect::<Vec<_>>()
    };
    let a = r#"<numberInput name="a" value="2"/><numberInput name="b" value="1"/>"#;
    assert_eq!(
        ops(&format!(
            "{a}<number name='c'>clamp(min($a, $b), -9, 9)</number>"
        )),
        ops(&format!(
            r#"{a}<number name="m">min($a, $b)</number><number name="c">clamp($m, -9, 9)</number>"#
        )),
    );
}

/// A call the compile cannot lower is an error where the engine does not
/// read the function (`clamp`) or the text; a `<math>` calling one the
/// engine reads with other arguments is the engine's (`min($a)`, ADR
/// 0083), as the current core reads it.
#[test]
fn function_call_errors_are_reported() {
    let doc = load(
        r#"<numberInput name="a" value="2"/><math name="m">min($a)</math>
           <math name="r">round($a, 1)</math>"#,
    )
    .unwrap();
    assert_eq!(doc.value("m", "value"), Some(2.0));
    assert_eq!(doc.math_text(doc.cell("r", "expr").unwrap()), "round(2, 1)");
    for text in [
        "clamp($a, 0)",
        "clamp($a, $a, 1)",
        "clamp($a, 2, 1)",
        "max($a, 1",
        "round(x)",
    ] {
        let (code, m) = load_error(&format!(
            r#"<numberInput name="a" value="2"/><math name="m">{text}</math>"#
        ));
        assert_eq!(code, "cells-bad-math", "{text}: {m}");
    }
}

#[test]
fn a_math_is_written_in_latex_rounded_as_the_current_core_writes_it() {
    // math.test.ts, "display digits and decimals": 3 digits and at least 2
    // decimals by default, the display's only.
    use cells_core::sym::Display;
    let doc = load(r#"<math name="m">31.3835205397397634 x + 4pi</math>"#).unwrap();
    let expr = doc.cell("m", "expr").unwrap();
    let latex = |d: &Display| doc.display_latex(expr, d).replace(' ', "");
    assert_eq!(latex(&Display::default()), "31.38x+4\\pi");
    let five = Display {
        digits: 5.0,
        decimals: f64::NEG_INFINITY,
        ..Display::default()
    };
    assert_eq!(latex(&five), "31.384x+4\\pi");
    assert!(
        doc.math_text(expr).contains("31.38352"),
        "the value keeps its digits"
    );
}
