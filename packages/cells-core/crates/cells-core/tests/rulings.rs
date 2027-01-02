//! What a formula is worth, wherever the core works one out: the agreed
//! cases of the math crate (`eval_numeric::rulings`), run as an author would
//! meet them. The cases a place answers otherwise today are listed by name;
//! a list only gets shorter, and a case that comes to pass has to leave it.

use cells_core::testing::test_utils::dast_json;
use cells_core::{Document, LoadOptions};
use math_expressions::eval_numeric::rulings::{RULINGS, Ruling, Worth};

/// The value of `name.prop`'s first cell in `source`.
fn value(source: &str, name: &str, prop: &str) -> f64 {
    let doc = load(source);
    let cell = doc
        .cell(name, prop)
        .unwrap_or_else(|| panic!("no {name}.{prop} in {source}"));
    doc.cells[cell.index()]
}

/// `source`, in which everything is computed, needed by a renderer or not.
fn load(source: &str) -> Document {
    Document::load(
        dast_json(source).as_bytes(),
        LoadOptions {
            prune: false,
            ..Default::default()
        },
    )
    .unwrap_or_else(|e| panic!("{source}: {e:?}"))
    .0
}

/// `worth` is asked of each case; `otherwise` names those it answers
/// otherwise.
fn check(worth: impl Fn(&Ruling) -> f64, otherwise: &[&str]) {
    let mut wrong = Vec::new();
    let mut said = String::new();
    for r in RULINGS {
        let got = worth(r);
        if !r.worth.is(got) {
            said += &format!("    {:?}, // {got}, not {:?}\n", r.name(), r.worth);
            wrong.push(r.name());
        }
    }
    assert!(wrong == otherwise, "these are answered otherwise:\n{said}");
    assert!(RULINGS.iter().any(|r| r.worth == Worth::None));
}

/// The formula with a reference to the input in place of its `x`.
fn of_input(r: &Ruling) -> String {
    r.formula.replace('x', "($x)")
}

fn input(r: &Ruling) -> String {
    format!(r#"<numberInput name="x" value="{}"/>"#, r.at)
}

#[test]
fn a_number() {
    check(
        |r| {
            let source = format!(r#"{}<number name="n">{}</number>"#, input(r), of_input(r));
            value(&source, "n", "value")
        },
        &[
            "round(100x) at 1.005",  // 100
            "round(100*1.005) at 0", // 100
            "x^(1/17) at -3",        // NaN
            "x^200-x^200 at 100",    // NaN
        ],
    );
}

#[test]
fn a_function_evaluated() {
    check(
        |r| {
            let source = format!(
                r#"{}<function name="f">{}</function><number name="n">$$f($x)</number>"#,
                input(r),
                r.formula
            );
            value(&source, "n", "value")
        },
        &[
            "round(100x) at 1.005",  // 100
            "round(100*1.005) at 0", // 100
            "x^(1/17) at -3",        // NaN
            "x^200-x^200 at 100",    // NaN
        ],
    );
}

/// The curve `f` at the case's `x`, the first of its samples. A graph is
/// sampled a tenth past its edges, so its edges are tried until a curve
/// `y = x` beside `f` begins there exactly.
fn first_sample(r: &Ruling, function: &str) -> f64 {
    for width in 1..200 {
        let width = f64::from(width);
        let left = r.at + width / 10.0;
        let doc = load(&format!(
            r#"<mathInput name="m" prefill="{}"/><graph xMin="{left}" xMax="{}">{function}<function name="same">x</function></graph>"#,
            r.formula,
            left + width
        ));
        let first = |name| doc.cells[doc.cell(name, "samples").unwrap().index()];
        if first("same") == r.at {
            return first("f");
        }
    }
    panic!("no graph is sampled at {} exactly", r.at);
}

#[test]
fn a_curve() {
    check(
        |r| {
            first_sample(
                r,
                &format!(r#"<function name="f">{}</function>"#, r.formula),
            )
        },
        &[
            "sin(arcsin(x)) at 2",   // 1.9999999999999998
            "i^2*x at 1",            // NaN
            "x^0 at 0",              // 1
            "e^(log(x)) at 0",       // 0
            "floor(100x) at 0.29",   // 28
            "ceil(100x) at 0.07",    // 8
            "mod(x,0.1) at 0.3",     // 0.09999999999999998
            "round(100x) at 1.005",  // 100
            "round(100*1.005) at 0", // 100
            "x^(1/17) at -3",        // NaN
            "log(x) at 0",           // -inf
            "csc(x) at 0",           // NaN
            "cot(x) at 0",           // NaN
            "arccot(x) at 0",        // NaN
            "log_2(x) at 8",         // 2.9999999999999996
            "x! at 5",               // 120.0000000000003
            "x^200-x^200 at 100",    // NaN
        ],
    );
}

/// A curve whose formula is typed, so that it is compiled on each change.
#[test]
fn a_curve_of_a_typed_formula() {
    check(
        |r| first_sample(r, r#"<function name="f">$m</function>"#),
        &[
            "abs(sqrt(x)) at -4",           // 2
            "abs(sqrt(-4)) at 0",           // 2
            "sqrt(x)^2 at -2",              // -2.0000000000000004
            "sin(arcsin(x)) at 2",          // 1.9999999999999998
            "1/x-1/x at 0",                 // 0
            "0*x^(-1) at 0",                // 0
            "x/x at 0",                     // 1
            "x^0 at 0",                     // 1
            "e^(log(x)) at -2",             // -2
            "e^(log(x)) at 0",              // 0
            "floor(100x) at 0.29",          // 28
            "ceil(100x) at 0.07",           // 8
            "mod(x,0.1) at 0.3",            // 0.09999999999999998
            "round(100x) at 1.005",         // 100
            "round(100*1.005) at 0",        // 100
            "(-8)^x at 0.3333333333333333", // NaN
            "log(x) at 0",                  // -inf
            "csc(x) at 0",                  // NaN
            "cot(x) at 0",                  // NaN
            "arccot(x) at 0",               // NaN
            "log_2(x) at 8",                // 2.9999999999999996
            "x! at 5",                      // 120.0000000000003
        ],
    );
}

/// A point held to a curve, put on it where the curve has a value, stays.
#[test]
fn a_point_on_a_curve_stays_there() {
    for r in RULINGS {
        let (Worth::Exactly(y) | Worth::Nearly(y)) = r.worth else {
            continue;
        };
        // No curve is at an infinity, and a jump's point is the nearer side's.
        if y.is_infinite() || r.rule == 3 || r.rule == 4 && r.formula.starts_with('(') {
            continue;
        }
        let source = format!(
            r#"<graph xMin="-200" xMax="200"><function name="f">{}</function><point name="P" x="{}" y="{y}"><constrainTo>$f</constrainTo></point></graph>"#,
            r.formula, r.at
        );
        let got = value(&source, "P", "y");
        assert!((got - y).abs() < 1e-6, "{}: {got}, not {y}", r.name());
    }
}
