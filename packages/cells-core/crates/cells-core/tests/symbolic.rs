//! Symbolic instructions in the tick: mathInputs as essential math cells,
//! a submit's one check, function curves resampled, gating, and equal
//! handles for equal expressions: the cutoff, and an engine that does not
//! grow with expressions made again. What a math, an evaluation or an
//! answer holds is in its spec (`src/components/values/`).

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::{req, set, type_into};

fn text(doc: &Document, name: &str) -> String {
    doc.math_text(doc.cell(name, "expr").unwrap())
}

/// How many symbolic instructions have called the engine.
fn runs(doc: &Document) -> u64 {
    doc.sym.runs
}

/// What a student types in an unbound math input is state; what it holds
/// is in the math input's spec.
#[test]
fn unbound_math_input_is_an_essential_math_cell() {
    let doc = load(r#"<mathInput name="mi" prefill="x+1"/>"#).unwrap();
    assert!(doc.is_essential(doc.cell("mi", "expr").unwrap()));
}

/// A submit runs the one check it asks for, and nothing else reruns. That
/// typing does not check, and what a check credits, is in the answer's
/// spec.
#[test]
fn a_submit_runs_one_check() {
    let mut doc = load(
        r#"<mathInput name="mi"/><answer name="a" response="$mi">x^2+1</answer>
           <mathInput name="mi2"/><answer name="b" response="$mi2" symbolicEquality>x^2+1</answer>"#,
    )
    .unwrap();
    type_into(&mut doc, "mi", "1+x^2");
    type_into(&mut doc, "mi2", "1+x^2");
    let before = runs(&doc);
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(doc.value("a", "credit"), Some(1.0));
    assert_eq!(runs(&doc) - before, 1, "one check, nothing else reruns");
}

#[test]
fn function_and_derivative_curves_resample_on_a_drag() {
    let mut doc = load_unpruned(
        r#"<numberInput name="a" value="3"/>
           <graph xMin="-2" xMax="2"><function name="f">$a x^2</function><derivative name="df">$f</derivative></graph>"#,
    )
    .unwrap();
    let ys = |doc: &Document, name: &str| {
        let c = doc.cell(name, "samples").unwrap().index();
        doc.cells[c..c + cells_core::program::SAMPLES].to_vec()
    };
    let (f, df) = (ys(&doc, "f"), ys(&doc, "df"));
    // Over [-2, 2] and a tenth of it past each side (CORE-REQUESTS row 29).
    let x = 2.4;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(near(f[0], 3.0 * x * x) && near(*f.last().unwrap(), 3.0 * x * x));
    assert!(near(df[0], -6.0 * x) && near(*df.last().unwrap(), 6.0 * x));
    doc.request(&[req(&doc, "a", "value", 1.0)]);
    assert!(near(ys(&doc, "f")[0], x * x));
    assert!(near(ys(&doc, "df")[0], -2.0 * x));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn symbolic_instructions_are_gated_on_their_inputs() {
    let mut doc = load(r#"<numberInput name="a" value="1"/><numberInput name="b" value="1"/><math name="m" simplify>$a x + x</math>"#).unwrap();
    let before = runs(&doc);
    doc.request(&[req(&doc, "b", "value", 2.0)]);
    assert_eq!(
        runs(&doc),
        before,
        "an unrelated drag runs no symbolic work"
    );
    doc.request(&[req(&doc, "a", "value", 2.0)]);
    assert_eq!(runs(&doc) - before, 2, "instantiate and evaluate");
}

#[test]
fn an_expression_that_does_not_change_cuts_off() {
    // `0 $n` vanishes under simplify, so m's expression does not change:
    // the engine finds the recomputed expression's handle, the old one
    // (`sym::engine`), so m2 and both evaluates do not rerun.
    let mut doc = load(r#"<numberInput name="n" value="2"/><math name="m" simplify>0 $n + x</math><math name="m2" simplify>$m + 1</math>"#).unwrap();
    let before = runs(&doc);
    doc.request(&[req(&doc, "n", "value", 3.0)]);
    assert_eq!(runs(&doc) - before, 1);
    assert_eq!(text(&doc, "m"), "x");
    assert_eq!(text(&doc, "m2"), "x + 1");
}

#[test]
fn a_copy_of_a_symbolic_math_shares_its_cell() {
    let doc = load(
        r#"<numberInput name="n" value="2"/><math name="m">$n x</math><math name="c">$m</math>"#,
    )
    .unwrap();
    assert_eq!(doc.cell("c", "expr"), doc.cell("m", "expr"));
}

fn engine_len(doc: &Document) -> usize {
    doc.math.engine.len()
}

// The `Evaluate` inverse (`tick/invert.rs`) makes the requested number's
// expression, which is the current one's handle when the value is the
// same: a drag to where the point already is changes nothing.
#[test]
fn a_drag_to_the_same_place_changes_nothing() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="3"/><math name="mm" simplify>$mi x</math>
<graph><point name="p" x="$mi" y="0"/></graph>"#,
    )
    .unwrap();
    set(&mut doc, "p", "x", 5.0);
    let len = engine_len(&doc);
    let t = set(&mut doc, "p", "x", 5.0);
    assert!(t.changed.is_empty(), "changed {:?}", t.changed);
    assert_eq!(engine_len(&doc), len);
}

// A rebuild imports every math template again; each finds the handle it
// had, so toggling a count back and forth does not grow the engine.
#[test]
fn rebuilding_back_and_forth_does_not_grow_the_engine() {
    let mut doc = load(
        r#"<numberInput name="n" value="1"/>
<repeatForSequence name="r" length="$n"><math name="m" simplify>x + x</math></repeatForSequence>"#,
    )
    .unwrap();
    set(&mut doc, "n", "value", 2.0);
    set(&mut doc, "n", "value", 1.0);
    let len = engine_len(&doc);
    for _ in 0..10 {
        set(&mut doc, "n", "value", 2.0);
        set(&mut doc, "n", "value", 1.0);
    }
    assert_eq!(engine_len(&doc), len);
}

/// A lookahead (`realize`) writes no cell, and the tick after it answers
/// as a fresh document does, whether the lookahead was at the same values
/// or others.
#[test]
fn a_lookahead_writes_no_cell_and_the_tick_after_it_agrees() {
    use cells_core::program::SymRun;
    use cells_core::tick::invert::realize;
    let src = r#"<graph>
             <point name="p">(1,2)</point>
             <math name="m" simplify>$p.x x + 1</math>
             <evaluate name="e" function="$m" input="3"/>
             <point name="q">($e, 0)</point>
           </graph>"#;
    let cell = |doc: &Document, n: &str, p: &str| doc.cell(n, p).unwrap();
    let bits = |doc: &Document| doc.cells.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    let look = |doc: &mut Document, x: f64| {
        let asked = [
            (cell(doc, "p", "x"), x),
            (cell(doc, "p", "y"), 2.0),
            (cell(doc, "q", "x"), 3.0 * x + 1.0),
            (cell(doc, "q", "y"), 0.0),
        ];
        let mut realized = Vec::new();
        let essentials = doc.essentials();
        realize(
            &doc.built.program,
            &mut SymRun {
                state: &mut doc.built.sym,
                engine: &mut doc.math.engine,
                texts: None,
            },
            &doc.built.cells,
            essentials,
            &asked,
            &mut realized,
        );
        realized
    };
    let mut doc = load(src).unwrap();
    assert_eq!(doc.cells[cell(&doc, "q", "x").index()], 4.0);
    let (len, cells) = (engine_len(&doc), bits(&doc));
    assert_eq!(look(&mut doc, 5.0), [5.0, 2.0, 16.0, 0.0]);
    assert_eq!(bits(&doc), cells, "a lookahead writes no cell");
    let stored = engine_len(&doc);
    assert!(stored > len, "the lookahead stores what it computes");
    // The tick computes what the lookahead saw, and finds it stored.
    doc.request(&[req(&doc, "p", "x", 5.0)]);
    assert_eq!(doc.cells[cell(&doc, "q", "x").index()], 16.0);
    assert_eq!(
        engine_len(&doc),
        stored,
        "the tick finds the lookahead's expressions"
    );
    assert_eq!(reference::check(&doc), None);

    // A lookahead at another value than the tick's: the memo it leaves
    // is keyed by that value, so the tick reruns, and answers as a fresh
    // document does, in as many runs.
    let mut doc = load(src).unwrap();
    let ran = runs(&doc);
    assert_eq!(look(&mut doc, 7.0), [7.0, 2.0, 22.0, 0.0]);
    let looked = runs(&doc) - ran;
    doc.request(&[req(&doc, "p", "x", 5.0)]);
    assert_eq!(doc.cells[cell(&doc, "q", "x").index()], 16.0);
    let mut fresh = load(src).unwrap();
    let ran_fresh = runs(&fresh);
    fresh.request(&[req(&fresh, "p", "x", 5.0)]);
    assert_eq!(runs(&doc) - ran - looked, runs(&fresh) - ran_fresh);
    assert_eq!(reference::check(&doc), None);
}

/// A comparison with an integer power past what the engine folds exactly
/// (`(71930001+71930002)^71930003`, an author's exponent, or a viewer's
/// marked text) is compared by value, and returns: the engine's exact
/// equality would multiply it out, one ever larger rational at a time,
/// and hang the tick (exit criterion 5). A value past a float equals no
/// number, only the same infinity.
#[test]
fn a_huge_integer_power_compares_without_hanging() {
    for (src, want) in [
        (
            r#"<boolean name="b">(71930001+71930002)^71930003 = 71930004</boolean>"#,
            0.0,
        ),
        (
            r#"<boolean name="b">(2+3)^5000 = (2+3)^5000</boolean>"#,
            1.0,
        ),
        (r#"<boolean name="b">(1+1)^5000 = 1</boolean>"#, 0.0),
        (r#"<boolean name="b">(1/2+1/2)^5000 = 1</boolean>"#, 1.0),
    ] {
        let doc = cells_core::testing::test_utils::load(src).unwrap();
        assert_eq!(doc.value("b", "value"), Some(want), "{src}");
    }
    let mut doc = cells_core::testing::test_utils::load(
        r#"<mathInput name="mi1"/><mathInput name="mi2"/>
        <answer name="o" matchPartial allowedErrorInNumbers="0.001"><award><when><list>$mi1 $mi2</list> = <list>(71930001+71930002)^71930003 71930004</list></when></award></answer>"#,
    )
    .unwrap();
    for (name, typed) in [("mi1", "(32x+c)^3"), ("mi2", "42")] {
        let input = doc.resolve_path(name).unwrap();
        let cell = doc.prop_cells(input, "expr").unwrap()[0];
        let value = doc.parse_math_for(input, typed).unwrap();
        doc.request(&[cells_core::Request { cell, value }]);
    }
    doc.submit(doc.resolve_path("o").unwrap());
    assert_eq!(doc.value("o", "creditAchieved"), Some(0.0));
}

/// Compared as written (`symbolicEquality`), a math lowered to numbers is
/// its text as written, `-$n` with n = -5 the math -(-5), not 5; and two
/// numbers are compared as written too (#3471).
#[test]
fn a_comparison_as_written_reads_a_lowered_math_as_written() {
    let src = r#"<math name="n5">-5</math><math name="nn5">-$n5</math><math name="p5">5</math>
        <p name="p"><boolean symbolicEquality>$nn5 = 5</boolean>|<boolean symbolicEquality>$nn5 = -(-5)</boolean>|<boolean symbolicEquality>$p5 = 5</boolean>|<boolean symbolicEquality>2+3 = 5</boolean>|<boolean>$nn5 = 5</boolean></p>"#;
    let doc = load(src).unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "false|true|true|false|true"
    );
}

/// Two empty inputs compared as written match where blanks match
/// (`matchBlanks`), as they do compared by value.
#[test]
fn empty_inputs_compared_as_written_match_where_blanks_match() {
    let src = r#"<mathInput name="mi"/><mathInput name="mj"/><p name="p"><boolean>$mi = $mj</boolean>|<boolean matchBlanks>$mi = $mj</boolean>|<boolean matchBlanks symbolicEquality>$mi = $mj</boolean></p>"#;
    let doc = load(src).unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "false|true|true"
    );
}
