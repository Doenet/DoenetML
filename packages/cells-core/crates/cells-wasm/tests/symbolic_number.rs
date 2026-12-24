//! A symbolic number never survives arithmetic (ADR 0139). A coordinate
//! that is no number, `a` of `(a, 2)`, is a NaN whose payload is the
//! handle of its math. Arithmetic on a NaN may keep an operand's payload
//! (x86 does) or give any other (wasm32 may), so a value computed from a
//! symbolic number could read as one, `a + 1` shown as `a`. The program
//! clears it from what every operator computes, forward and inverse; this
//! checks that on each target. Like `tests/determinism.rs`, it runs
//! natively in the ordinary suite and on wasm32 under
//! `wasm-bindgen-test-runner` in the Cells core workflow, and builds its
//! document in Rust (the wasm32 run cannot reach the parser).

use cells_core::program::{OpSpec, Operands, symbolic, symbolic_handle};
use cells_core::testing::dast::{Node, build, el, mac};
use cells_core::{CellIdx, Document, LoadOptions, Request};

fn load() -> Document {
    let x = || mac("P.x");
    let num = |name: &str, before: &str, after: &str| {
        el("number").name(name).text(before).child(x()).text(after)
    };
    let doc = el("document")
        .child(
            el("graph")
                .child(el("point").name("P").text("(a, 2)"))
                .child(el("vector").name("V").attr("tail", "(1, 1)").text("(a, 2)"))
                .child(el("vector").name("W").attr("tail", "(a, 1)").text("(1, 2)"))
                .child(
                    el("lineSegment")
                        .name("S")
                        .attr("endpoints", "(a, 2) (3, 4)"),
                ),
        )
        .child(el("number").name("echo").child(x()))
        .child(num("plus", "", " + 1"))
        .child(num("times", "2 ", ""))
        .child(num("neg", "-", ""))
        .child(num("pow", "", "^2"))
        .child(num("sin", "sin(", ")"))
        .child(num("diff", "", " - 3"));
    let (doc, _) = Document::load_dast(build([Node::from(doc)]), LoadOptions::default()).unwrap();
    doc
}

fn values(doc: &Document, comp: &str, prop: &str) -> Vec<f64> {
    let c = doc
        .resolve_path(comp)
        .unwrap_or_else(|| panic!("no {comp}"));
    let cells = doc
        .prop_cells(c, prop)
        .unwrap_or_else(|| panic!("no {comp}.{prop}"));
    cells.iter().map(|c| doc.built.cells[c.index()]).collect()
}

/// Each value is NaN, and none a symbolic number.
fn plain_nan(doc: &Document, comp: &str, prop: &str) {
    for v in values(doc, comp, prop) {
        assert!(v.is_nan(), "{comp}.{prop} is {v}, not NaN");
        assert_eq!(
            symbolic_handle(v),
            None,
            "{comp}.{prop} is a symbolic number on {}",
            std::env::consts::ARCH
        );
    }
}

#[cfg_attr(not(target_arch = "wasm32"), test)]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
fn a_symbolic_number_never_survives_arithmetic() {
    let mut doc = load();
    // The coordinate and its echoes hold it, so the rest is a real check.
    let h = symbolic_handle(values(&doc, "P", "x")[0]).expect("P.x is symbolic");
    assert_eq!(symbolic_handle(values(&doc, "echo", "value")[0]), Some(h));
    // Scalar operators.
    for name in ["plus", "times", "neg", "pow", "sin", "diff"] {
        plain_nan(&doc, name, "value");
    }
    // A vector's head is its tail plus its displacement: made as math, a
    // new expression, not `a`'s bits passed on; its tail passed on as it
    // is.
    let head = |doc: &Document, v: &str| {
        let x = values(doc, v, "headX")[0];
        symbolic_handle(x).map(|k| doc.math.engine.text(cells_core::sym::Handle::new(k)))
    };
    assert_eq!(head(&doc, "V").as_deref(), Some("a + 1"));
    assert!(symbolic_handle(values(&doc, "W", "tailX")[0]).is_some());
    assert_eq!(head(&doc, "W").as_deref(), Some("a + 1"));
    // A segment's measures are a vector operator with no math form.
    plain_nan(&doc, "S", "length");
    plain_nan(&doc, "S", "slope");
    // A point moved keeps no symbolic number.
    let p = doc.resolve_path("P").unwrap();
    let cell = doc.prop_cells(p, "y").unwrap()[0];
    doc.request(&[Request { cell, value: 4.0 }]);
    assert_eq!(symbolic_handle(values(&doc, "P", "x")[0]), Some(h));
    assert_eq!(values(&doc, "P", "y")[0], 4.0);
}

// Every scalar operator, with a symbolic number at each input in turn and
// at all of them: its value and its inverse's are none, but for those
// that give an input back as it is.
#[cfg_attr(not(target_arch = "wasm32"), test)]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
fn no_scalar_operator_computes_a_symbolic_number() {
    let s = symbolic(7);
    let mut checked = 0;
    for spec in OpSpec::scalars() {
        let n = match spec.arity() {
            usize::MAX => 3,
            n => n,
        };
        let inputs: Vec<CellIdx> = (0..n).map(CellIdx::from_index).collect();
        let op = spec.bind(&inputs, &mut Operands::default());
        let plain: Vec<f64> = (0..n).map(|i| 1.0 + i as f64).collect();
        let mut cases: Vec<Vec<f64>> = (0..n)
            .map(|k| {
                let mut c = plain.clone();
                c[k] = s;
                c
            })
            .collect();
        cases.push(vec![s; n]);
        for cells in cases {
            let v = op.eval(&cells);
            if op.keeps_symbolic() {
                continue;
            }
            assert_eq!(
                symbolic_handle(v),
                None,
                "{spec:?} over {cells:?} is a symbolic number on {}",
                std::env::consts::ARCH
            );
            for desired in [1.5, f64::NAN] {
                if let Some((_, x)) = op.invert(&cells, desired) {
                    assert_eq!(
                        symbolic_handle(x),
                        None,
                        "{spec:?}'s inverse over {cells:?} writes a symbolic number on {}",
                        std::env::consts::ARCH
                    );
                }
            }
            checked += 1;
        }
    }
    assert!(checked > 100, "only {checked} cases");
}
