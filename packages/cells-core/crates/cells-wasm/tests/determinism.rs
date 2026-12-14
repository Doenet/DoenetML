//! The core computes the same bits on wasm32 as natively (#3044). Native
//! tests use the platform's libm for `sin`, `exp`, `powf` and the rest, and
//! wasm32 uses Rust's own, so a test run natively could pass on values a
//! browser never computes. This test runs on both: natively in the
//! ordinary suite, and on wasm32 under `wasm-bindgen-test-runner` in the
//! Cells core workflow. Each checks the same values, as bits, against its
//! committed snapshot (`tests/determinism.<target>.snapshot`), and the two
//! snapshots show where the targets differ.
//!
//! The documents are built in Rust (the wasm32 run cannot reach the
//! parser) and chosen to amplify a difference in the last bit: every
//! transcendental function the core lowers, a chaotic iteration that
//! magnifies an ulp sixty-fold, symbolic math evaluated by the engine, and
//! seeded draws from each kind of distribution.
//!
//! Why it earns CI time: what a student is graded on is computed in the
//! browser, on wasm32; a test that only runs natively checks a different
//! libm. The wasm32 run takes a few seconds after its build.
//!
//! After a change that means to change these values, regenerate the native
//! snapshot with `CELLS_UPDATE_SNAPSHOT=1`, and the wasm32 one from what the
//! failing wasm32 run prints ("All it computed").

use cells_core::testing::dast::{Element, Node, build, el, mac};
use cells_core::{Document, LoadOptions, ValueType};

/// A document: its name, its elements, and the (component, prop) pairs
/// whose values are compared.
type Case = (
    &'static str,
    Vec<Element>,
    Vec<(&'static str, &'static str)>,
);

/// The documents, each with the props whose values are compared.
fn documents() -> Vec<Case> {
    vec![
        (
            "transcendental",
            vec![
                el("number")
                    .name("a")
                    .text("sin(1.3) + cos(0.7) exp(2.1) + log(5)"),
                el("number")
                    .name("b")
                    .text("3^0.37 + sqrt(2) + atan(0.4) + tan(1.1)"),
                el("number")
                    .name("c")
                    .text("asin(0.3) + acos(0.6) + sinh(0.9) + cosh(1.7)"),
                el("number")
                    .name("d")
                    .text("e^(-2.5) + 10^0.123 + log(7)/log(3) + abs(-0.1)^1.5"),
            ],
            vec![
                ("a", "value"),
                ("b", "value"),
                ("c", "value"),
                ("d", "value"),
            ],
        ),
        (
            // The logistic map at r = 3.9 doubles a difference about every
            // step: sixty of them make an ulp a visible digit.
            "chaotic",
            chaotic(),
            vec![("x20", "value"), ("x40", "value"), ("x60", "value")],
        ),
        (
            "symbolic",
            vec![
                el("math")
                    .name("m")
                    .flag("simplify")
                    .text("2^0.5 pi + e^1.7 - sin(2)^2"),
                el("math").name("x").text("(x+1)^2 / 3"),
                el("number").name("n").child(mac("m")),
            ],
            vec![("m", "value"), ("x", "expr"), ("n", "value")],
        ),
        (
            "draws",
            vec![
                el("sampleRandomNumbers")
                    .name("g")
                    .attr("type", "gaussian")
                    .attr("numSamples", "4"),
                el("sampleRandomNumbers")
                    .name("u")
                    .attr("type", "uniform")
                    .attr("numSamples", "4"),
                el("sampleRandomNumbers")
                    .name("d")
                    .attr("type", "discreteUniform")
                    .attr("from", "1")
                    .attr("to", "100")
                    .attr("numSamples", "4"),
                el("selectFromSequence")
                    .name("s")
                    .attr("from", "1")
                    .attr("to", "1000")
                    .attr("numToSelect", "3"),
            ],
            vec![
                ("g", "values"),
                ("u", "values"),
                ("d", "values"),
                ("s", "values"),
            ],
        ),
    ]
}

/// `x0 = 0.3`, then `x<k> = 3.9 x<k-1> (1 - x<k-1>)` to `x60`.
fn chaotic() -> Vec<Element> {
    let mut out = vec![el("number").name("x0").text("0.3")];
    for k in 1..=60 {
        let prev = format!("x{}", k - 1);
        out.push(
            el("number")
                .name(&format!("x{k}"))
                .text("3.9 ")
                .child(mac(&prev))
                .text(" (1 - ")
                .child(mac(&prev))
                .text(")"),
        );
    }
    out
}

/// The snapshot as the current target computes it: per document and
/// seed, each prop's values, a number by its bits and an expression by its
/// text.
fn computed() -> String {
    let mut out = String::new();
    for (name, elements, props) in documents() {
        for seed in [0, 7] {
            let mut doc = el("document");
            for e in elements.clone() {
                doc = doc.child(e);
            }
            let dast = build([Node::from(doc)]);
            let options = LoadOptions {
                seed,
                ..Default::default()
            };
            let (doc, _) = Document::load_dast(dast, options).unwrap();
            for &(comp, prop) in &props {
                let c = doc
                    .resolve_path(comp)
                    .unwrap_or_else(|| panic!("{name}: no {comp}"));
                let cells = doc
                    .prop_cells(c, prop)
                    .unwrap_or_else(|| panic!("{name}: no {comp}.{prop}"));
                let values: Vec<String> = cells
                    .iter()
                    .map(|&cell| match doc.value_types[cell.index()] {
                        ValueType::Math => format!("m:{}", doc.math_text(cell)),
                        ValueType::Text => format!("t:{}", doc.text_value(cell)),
                        ValueType::Number => {
                            format!("{:016x}", doc.built.cells[cell.index()].to_bits())
                        }
                    })
                    .collect();
                out.push_str(&format!(
                    "{name} seed {seed} {comp}.{prop}: {}\n",
                    values.join(" ")
                ));
            }
        }
    }
    out
}

/// What each target computes. Native and wasm32 differ in the last bit of
/// some transcendental values (the platform's libm against Rust's): the
/// snapshots pin both, so a change to either is seen, and the wasm32 one
/// is what a browser computes.
#[cfg(not(target_arch = "wasm32"))]
const SNAPSHOT: &str = include_str!("determinism.native.snapshot");
#[cfg(target_arch = "wasm32")]
const SNAPSHOT: &str = include_str!("determinism.wasm32.snapshot");

#[cfg_attr(not(target_arch = "wasm32"), test)]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
fn the_values_match_the_snapshot_bit_for_bit() {
    let now = computed();
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var_os("CELLS_UPDATE_SNAPSHOT").is_some() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/determinism.snapshot");
        std::fs::write(path, &now).unwrap();
        return;
    }
    let differ: Vec<String> = SNAPSHOT
        .lines()
        .zip(now.lines())
        .filter(|(want, got)| want != got)
        .map(|(want, got)| format!("  want {want}\n  got  {got}"))
        .collect();
    assert!(
        differ.is_empty(),
        "{} of {} values differ from the snapshot on {}:\n{}\n\nAll it computed:\n{now}",
        differ.len(),
        SNAPSHOT.lines().count(),
        std::env::consts::ARCH,
        differ.join("\n")
    );
    assert_eq!(now.lines().count(), SNAPSHOT.lines().count());
}
