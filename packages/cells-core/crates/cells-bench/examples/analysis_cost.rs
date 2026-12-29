//! What analysis for the language server would cost (ADR 0120, migration
//! step 2): of a load, the stages a name resolution needs against the
//! rest. Each document is loaded `CELLS_ROUNDS` times (default 9) and the
//! median of each stage's span is printed, in ms, as a Markdown table:
//!
//! - `read`: the wire-format bytes into a DAST (`deserialize`);
//! - `lint`: the source checks that need no compile;
//! - `outline`: elements, templates and names (where the compile settles
//!   every name: a reference's path is walked from here);
//! - `compile`: the whole compile (outline, parse, plan, link, seal,
//!   share, the check over the template graph, diagnostics);
//! - `load`: the whole load, the build and first compute included.
//!
//! Arguments are source files, or `shape:<name>:<n>` for a generated shape
//! of the performance gate (`cells-gate`), for example `shape:depth:10000`.
//!
//!   cargo run --release -p cells-bench --example analysis_cost -- \
//!       shape:depth:10000 fixtures/sir.doenet

use std::time::Duration;

use cells_core::testing::dast::{Node, build, el};
use cells_core::testing::test_utils::dast_binary;
use cells_core::{Document, LoadOptions, LoadTimings};

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// The summed duration of every span named `name`, in ms.
fn span(t: &LoadTimings, name: &str) -> f64 {
    t.spans
        .iter()
        .filter(|s| s.name == name)
        .map(|s| s.duration)
        .sum::<Duration>()
        .as_secs_f64()
        * 1e3
}

fn main() {
    let rounds: usize = std::env::var("CELLS_ROUNDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(9);
    println!("| document | read | lint | outline | compile | load | outline / load |");
    println!("|---|---:|---:|---:|---:|---:|---:|");
    for arg in std::env::args().skip(1) {
        let load: Box<dyn Fn() -> LoadTimings> = if let Some(spec) = arg.strip_prefix("shape:") {
            let (name, n) = spec.split_once(':').expect("shape:<name>:<n>");
            let n: usize = n.parse().expect("a count");
            let name = name.to_string();
            Box::new(move || {
                let shape = cells_gate::shapes::shape(&name, n).expect("a shape");
                let doc = shape
                    .elements
                    .into_iter()
                    .fold(el("document"), |d, e| d.child(e));
                let dast = build([Node::from(doc)]);
                Document::load_dast(dast, LoadOptions::default()).unwrap().1
            })
        } else {
            let bytes = dast_binary(&std::fs::read_to_string(&arg).unwrap());
            Box::new(move || {
                Document::load_owned(bytes.clone(), LoadOptions::default())
                    .unwrap()
                    .1
            })
        };
        let runs: Vec<LoadTimings> = (0..rounds).map(|_| load()).collect();
        let m = |name: &str| median(runs.iter().map(|t| span(t, name)).collect());
        let (outline, load) = (m("outline"), m("load"));
        let name = arg.rsplit('/').next().unwrap();
        println!(
            "| {name} | {:.2} | {:.2} | {outline:.2} | {:.2} | {load:.2} | {:.0}% |",
            m("deserialize"),
            m("lint"),
            m("compile"),
            100.0 * outline / load
        );
    }
}
