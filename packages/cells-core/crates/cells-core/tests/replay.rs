//! A session replays (#3044): what a document computes is a function of its
//! source, its seed and what the student did, nothing else. Two sessions
//! that do the same thing end with the same cells, and a session saved and
//! restored into a fresh document ends where it left off.
//!
//! The core keeps much of its state in `HashMap`s and `HashSet`s, whose
//! iteration order differs from one instance to the next; an output that
//! depended on it would differ between two sessions in one process, which
//! this test runs side by side. And saved state is how a student's work
//! comes back after a reload, so a restore that differed would lose it.
//!
//! Why it earns CI time: a nondeterministic output is a different grade or
//! a different picture for the same work, which no other test would catch,
//! since each checks one session. It runs the golden documents at three
//! seeds in a few seconds.

use std::path::PathBuf;

use cells_core::testing::test_utils::{dast_json, repo_root};
use cells_core::{CellIdx, CompIdx, Document, LoadOptions, Request, ValueType};

/// The golden documents and `sir.doenet`: (name, DAST JSON).
fn documents() -> Vec<(String, String)> {
    let root = repo_root();
    let mut paths: Vec<PathBuf> = std::fs::read_dir(root.join("crates/cells-bench/golden"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "doenet"))
        .collect();
    paths.sort();
    paths.push(root.join("fixtures/sir.doenet"));
    paths
        .iter()
        .map(|p| {
            let name = p.file_stem().unwrap().to_string_lossy().into_owned();
            (name, dast_json(&std::fs::read_to_string(p).unwrap()))
        })
        .collect()
}

fn load(json: &str, seed: u64) -> Document {
    let options = LoadOptions {
        seed,
        ..Default::default()
    };
    Document::load(json.as_bytes(), options).unwrap().0
}

/// What a student does, the same every time: each of the first interactive
/// cells asked for a value of its kind, then every answer submitted.
fn act(doc: &mut Document) {
    let cells: Vec<CellIdx> = doc.interactive_cells().into_iter().take(24).collect();
    for (k, cell) in cells.into_iter().enumerate() {
        // A rebuild renumbers the cells: stop at the first.
        let Some(&ty) = doc.value_types.get(cell.index()) else {
            break;
        };
        let value = match ty {
            ValueType::Number => [1.0, 2.5, -1.0, 0.0][k % 4],
            ValueType::Text => doc.intern(["a", "two words", ""][k % 3]),
            ValueType::Math => match doc.parse_math(["x+1", "2y", "1/3"][k % 3]) {
                Ok(v) => v,
                Err(_) => continue,
            },
        };
        if doc.request(&[Request { cell, value }]).rebuilt {
            break;
        }
    }
    let answers: Vec<CompIdx> = CompIdx::below(doc.n_components())
        .filter(|&c| doc.component_type(c).tag() == "answer")
        .collect();
    for answer in answers {
        if answer.index() < doc.n_components() {
            doc.submit(answer);
        }
    }
}

/// Every cell as a reader sees it: a number bit for bit, a string by its
/// text, an expression by its text (a handle is an index into the
/// session's engine, which two sessions may number differently). A NaN is
/// a NaN whatever its sign bit: arithmetic gives either sign depending on
/// the path (an incremental tick or a full recompute), saved state writes
/// both as null, and no reader can tell them apart.
fn cells(doc: &Document) -> Vec<String> {
    (0..doc.built.cells.len())
        .map(|i| {
            let cell = CellIdx::from_index(i);
            match doc.value_types[i] {
                ValueType::Number => match doc.built.cells[i] {
                    v if v.is_nan() => "NaN".to_string(),
                    v => format!("{:016x}", v.to_bits()),
                },
                ValueType::Text => format!("t:{}", doc.text_value(cell)),
                ValueType::Math => format!("m:{}", doc.math_text(cell)),
            }
        })
        .collect()
}

/// The first cell where two lists differ, for the message.
fn first_difference(a: &[String], b: &[String]) -> String {
    match a.iter().zip(b).position(|(x, y)| x != y) {
        Some(i) => format!("cell {i}: {} vs {}", a[i], b[i]),
        None => format!("{} cells vs {}", a.len(), b.len()),
    }
}

#[test]
fn two_sessions_that_do_the_same_end_the_same() {
    for (name, json) in documents() {
        for seed in 0..3 {
            let (mut a, mut b) = (load(&json, seed), load(&json, seed));
            assert_eq!(cells(&a), cells(&b), "{name} at seed {seed}: at load");
            act(&mut a);
            act(&mut b);
            let (ca, cb) = (cells(&a), cells(&b));
            assert!(
                ca == cb,
                "{name} at seed {seed}: {}",
                first_difference(&ca, &cb)
            );
            assert_eq!(a.diagnostics(), b.diagnostics(), "{name} at seed {seed}");
        }
    }
}

#[test]
fn a_session_saved_and_restored_ends_where_it_left_off() {
    let docs = documents();
    let mut changed = 0;
    for (name, json) in &docs {
        for seed in 0..3 {
            let mut doc = load(json, seed);
            act(&mut doc);
            let saved = doc.save_state();
            let state: serde_json::Value = serde_json::from_str(&saved).unwrap();
            if seed == 0 && state["state"].as_array().is_some_and(|s| !s.is_empty()) {
                changed += 1;
            }
            let mut fresh = load(json, seed);
            fresh
                .restore_state(&saved)
                .unwrap_or_else(|e| panic!("{name} at seed {seed}: {e}"));
            let (before, after) = (cells(&doc), cells(&fresh));
            assert!(
                before == after,
                "{name} at seed {seed}: {}",
                first_difference(&before, &after)
            );
            // And it saves the same state again.
            assert_eq!(fresh.save_state(), saved, "{name} at seed {seed}");
        }
    }
    // The acts change something to save in most documents, or the test
    // compares nothing.
    assert!(
        changed * 2 >= docs.len(),
        "only {changed} of {} documents saved anything",
        docs.len()
    );
}
