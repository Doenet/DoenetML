//! A snapshot restores under every patch of its minor release (ADR 0148).
//! Its contract is checked against the release before, recorded in
//! `tests/release-baseline.json`: every corpus document's source, its input
//! signature, and the snapshots of sessions generated on it.
//!
//! - Keys (step 5, first check): every key the recorded release could store
//!   exists in this one, an input of the same tag that has each of its
//!   props with its value type, and a domain at least as wide. (A patch may
//!   add props: step 1.)
//! - Values (step 5, second check): every recorded snapshot restores, no
//!   request on an input fails, and every input that took a change restored
//!   under the recorded release takes one restored under this one. (What a
//!   student's state itself rules out, an iteration they removed, a graph
//!   they collapsed, is no more changeable under either.)
//!
//! The baseline is the release a patch follows. `RELEASE_BASELINE=1` records
//! it anew from this build, once each release is out (`docs/RELEASING.md`).
//! A baseline of an earlier minor release, whose snapshots this one never
//! restores, checks nothing. That is right until the new minor release is
//! out (`0.8.0` and its prereleases follow nothing); a patch refuses it.

use std::collections::{BTreeMap, BTreeSet};

use cells_core::dast::Dast;
use cells_core::testing::test_utils::{dast_json, repo_root};
use cells_core::testing::{compile, input_cells, par_map};
use cells_core::{
    Document, Domain, LoadOptions, RELEASE, Request, Signature, ValueType, input_signature,
    release_minor,
};
use serde_json::{Value, json};

#[path = "common/sessions.rs"]
mod sessions;
use sessions::{Rng, corpus, session};

/// The seeds of the sessions recorded for each document.
const SEEDS: [u64; 3] = [0, 1, 2];

fn baseline_path() -> std::path::PathBuf {
    repo_root().join("crates/cells-core/tests/release-baseline.json")
}

fn load(src: &str, seed: u64) -> Option<Document> {
    let options = LoadOptions {
        seed,
        ..Default::default()
    };
    Some(Document::load(dast_json(src).as_bytes(), options).ok()?.0)
}

fn signature(src: &str) -> Option<Signature> {
    input_signature(&Dast::from_json(&dast_json(src)).ok()?).ok()
}

fn hex(h: u64) -> Value {
    Value::String(format!("{h:016x}"))
}

fn domain_json(d: &Domain) -> Value {
    match d {
        Domain::Any => json!("any"),
        Domain::Bounds(b) => json!({ "bounds": b }),
        Domain::BoundsBy(h) => json!({ "boundsBy": hex(*h) }),
        Domain::Choices(cs) => json!({
            "choices": cs.iter().map(|(k, h)| json!([k, hex(*h)])).collect::<Vec<_>>()
        }),
        Domain::Options {
            keys,
            weights,
            num_to_select,
            with_replacement,
        } => json!({ "options": {
            "keys": keys,
            "weights": weights.iter().map(|w| hex(*w)).collect::<Vec<_>>(),
            "numToSelect": num_to_select,
            "withReplacement": with_replacement,
        }}),
    }
}

fn unhex(v: &Value) -> u64 {
    u64::from_str_radix(v.as_str().unwrap(), 16).unwrap()
}

fn domain_of(v: &Value) -> Domain {
    if v == "any" {
        return Domain::Any;
    }
    if let Some(b) = v.get("bounds") {
        let b: Vec<f64> = serde_json::from_value(b.clone()).unwrap();
        return Domain::Bounds([b[0], b[1], b[2], b[3]]);
    }
    if let Some(h) = v.get("boundsBy") {
        return Domain::BoundsBy(unhex(h));
    }
    if let Some(cs) = v.get("choices") {
        return Domain::Choices(
            cs.as_array()
                .unwrap()
                .iter()
                .map(|c| (c[0].as_str().unwrap().to_string(), unhex(&c[1])))
                .collect(),
        );
    }
    let o = &v["options"];
    Domain::Options {
        keys: serde_json::from_value(o["keys"].clone()).unwrap(),
        weights: o["weights"].as_array().unwrap().iter().map(unhex).collect(),
        num_to_select: o["numToSelect"].as_u64().unwrap() as u32,
        with_replacement: o["withReplacement"].as_bool().unwrap(),
    }
}

fn signature_json(s: &Signature) -> Value {
    let inputs: serde_json::Map<String, Value> = s
        .inputs
        .iter()
        .map(|(key, i)| {
            let props: Vec<Value> = i
                .props
                .iter()
                .map(|(n, t)| json!([n, format!("{t:?}")]))
                .collect();
            (
                key.clone(),
                json!({ "tag": i.tag, "props": props, "domain": domain_json(&i.domain) }),
            )
        })
        .collect();
    Value::Object(inputs)
}

/// The snapshots of the sessions recorded for `src`, by seed.
fn snapshots(name: &str, src: &str) -> Vec<Value> {
    SEEDS
        .iter()
        .filter_map(|&seed| {
            let mut doc = load(src, seed)?;
            let mut rng = Rng(name.bytes().map(u64::from).sum::<u64>() + seed);
            session(&mut doc, &mut rng, 8);
            let state = doc.save_state();
            // What the restored session lets a student change, under this
            // release: what a patch must keep changeable.
            let mut restored = load(src, seed)?;
            restored.restore_state(&state).ok()?;
            let takes: Vec<Value> = changeable(&restored, src)
                .ok()?
                .into_iter()
                .map(|(k, p)| json!([k, p]))
                .collect();
            Some(json!({ "seed": seed, "state": state, "changeable": takes }))
        })
        .collect()
}

fn record() -> Value {
    let docs = corpus();
    let entries = par_map(&docs, |(name, src)| {
        let sig = signature(src)?;
        Some(json!({
            "name": name,
            "source": src,
            "signature": signature_json(&sig),
            "snapshots": snapshots(name, src),
        }))
    });
    json!({
        "release": RELEASE,
        "docs": entries.into_iter().flatten().collect::<Vec<_>>(),
    })
}

/// What requests do to an input's prop: `None` when one fails, else
/// whether one of a few values, each tried on its own, makes it show
/// another (one may be what it holds, or a constraint may keep it).
fn takes_a_change(doc: &Document, src: &str, key: &(String, String)) -> Option<bool> {
    let compiled = compile(&Dast::from_json(&dast_json(src)).ok()?).ok()?;
    let shown = |doc: &Document, cell: cells_core::CellIdx| match doc.value_types[cell.index()] {
        ValueType::Number => format!("{:?}", doc.cells[cell.index()]),
        ValueType::Text => doc.text_value(cell),
        ValueType::Math => doc.math_text(cell),
    };
    let mut changed = false;
    for k in 0..4 {
        let mut doc = doc.clone();
        let cell = *input_cells(&doc, &compiled).get(key)?;
        let before = shown(&doc, cell);
        let value = match doc.value_types[cell.index()] {
            ValueType::Number => {
                let v = doc.cells[cell.index()];
                let v = if v.is_finite() { v } else { 0.0 };
                [v + 1.0, v - 1.0, 1.0, 2.0][k]
            }
            ValueType::Text => doc.intern(&format!("{before}!{k}")),
            ValueType::Math => doc.parse_math(&format!("x+{}", 7 + k)).ok()?,
        };
        let out = doc.request(&[Request { cell, value }]);
        if out.failure.is_some() {
            return None;
        }
        let cell = *input_cells(&doc, &compiled).get(key)?;
        changed |= shown(&doc, cell) != before;
    }
    Some(changed)
}

/// The (input, prop) pairs of `doc` that take a change.
fn changeable(doc: &Document, src: &str) -> Result<BTreeSet<(String, String)>, String> {
    let compiled = compile(&Dast::from_json(&dast_json(src)).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let mut out = BTreeSet::new();
    for key in input_cells(doc, &compiled).into_keys() {
        match takes_a_change(doc, src, &key) {
            None => return Err(format!("a request on {}.{} fails", key.0, key.1)),
            Some(true) => {
                out.insert(key);
            }
            Some(false) => {}
        }
    }
    Ok(out)
}

/// Whether an input with the props `now` still has every prop of `was`
/// (`[name, value type]` each) with its type. It may have more: a patch may
/// add state keys, which old snapshots simply lack.
fn keeps_props(was: &Value, now: &[Value]) -> bool {
    was.as_array().unwrap().iter().all(|p| now.contains(p))
}

/// What fails ADR 0148's contract for one recorded document.
fn check(doc: &Value) -> Vec<String> {
    let name = doc["name"].as_str().unwrap();
    let src = doc["source"].as_str().unwrap();
    let mut failures = Vec::new();
    let mut fail = |what: String| failures.push(format!("{name}: {what}"));
    // Keys: every recorded input is here, as it was or wider.
    match signature(src) {
        None => fail("no longer compiles".into()),
        Some(sig) => {
            for (key, was) in doc["signature"].as_object().unwrap() {
                let Some(now) = sig.inputs.get(key) else {
                    fail(format!("input {key} is gone"));
                    continue;
                };
                let props: Vec<Value> = now
                    .props
                    .iter()
                    .map(|(n, t)| json!([n, format!("{t:?}")]))
                    .collect();
                if was["tag"] != now.tag || !keeps_props(&was["props"], &props) {
                    fail(format!(
                        "input {key} changed its tag, or lost a prop or changed its type"
                    ));
                } else if !domain_of(&was["domain"]).within(&now.domain) {
                    fail(format!("input {key} takes fewer values"));
                }
            }
        }
    }
    // Values: every snapshot loads into a session whose inputs take what a
    // fresh one takes.
    for snap in doc["snapshots"].as_array().unwrap() {
        let seed = snap["seed"].as_u64().unwrap();
        let Some(fresh) = load(src, seed) else {
            fail(format!("seed {seed}: no longer loads"));
            continue;
        };
        let mut restored = fresh;
        if let Err(e) = restored.restore_state(snap["state"].as_str().unwrap()) {
            fail(format!("seed {seed}: the snapshot doesn't restore: {e}"));
            continue;
        }
        match changeable(&restored, src) {
            Err(e) => fail(format!("seed {seed}, restored: {e}")),
            Ok(now) => {
                for kp in snap["changeable"].as_array().unwrap() {
                    let key = (
                        kp[0].as_str().unwrap().to_string(),
                        kp[1].as_str().unwrap().to_string(),
                    );
                    if !now.contains(&key) {
                        fail(format!(
                            "seed {seed}: {}.{} took a change restored under the recorded release, and none now",
                            key.0, key.1
                        ));
                    }
                }
            }
        }
    }
    failures
}

/// Whether release id `release` is a patch (`0.8.1`), which follows a
/// release of its own minor version, as `0.8.0-alpha.1` and `0.8.0` don't.
fn is_patch(release: &str) -> bool {
    let version = release.split(['+', '-']).next().unwrap();
    version.split('.').nth(2) != Some("0")
}

#[test]
fn only_a_patch_follows_a_release() {
    assert!(is_patch("0.8.1+abc") && is_patch("0.8.10-alpha.1"));
    assert!(!is_patch("0.8.0+abc") && !is_patch("0.8.0-alpha.1.dev.5+abc"));
}

#[test]
fn a_patch_may_add_a_prop_but_not_remove_rename_or_retype_one() {
    let was = json!([["value", "Number"], ["open", "Text"]]);
    let keeps = |now: Value| keeps_props(&was, now.as_array().unwrap());
    assert!(keeps(was.clone()));
    assert!(keeps(json!([
        ["new", "Number"],
        ["value", "Number"],
        ["open", "Text"]
    ])));
    // Removed, renamed, of another type.
    assert!(!keeps(json!([["value", "Number"]])));
    assert!(!keeps(json!([["value", "Number"], ["opened", "Text"]])));
    assert!(!keeps(json!([["value", "Math"], ["open", "Text"]])));
}

#[test]
fn a_snapshot_restores_under_every_patch_of_its_minor_release() {
    if std::env::var_os("RELEASE_BASELINE").is_some() {
        let text = serde_json::to_string_pretty(&record()).unwrap();
        std::fs::write(baseline_path(), text + "\n").unwrap();
    }
    let baseline: Value =
        serde_json::from_str(&std::fs::read_to_string(baseline_path()).unwrap()).unwrap();
    let recorded = baseline["release"].as_str().unwrap();
    if release_minor(recorded) != release_minor(RELEASE) {
        assert!(
            release_minor(recorded) < release_minor(RELEASE) && !is_patch(RELEASE),
            "the baseline is of release {recorded}, another minor release than {RELEASE}: record it anew with RELEASE_BASELINE=1"
        );
        return;
    }
    let docs = baseline["docs"].as_array().unwrap();
    assert!(!docs.is_empty());
    let failures: Vec<String> = par_map(docs, check).into_iter().flatten().collect();
    let by_doc: BTreeMap<&str, usize> = docs
        .iter()
        .map(|d| {
            (
                d["name"].as_str().unwrap(),
                d["snapshots"].as_array().unwrap().len(),
            )
        })
        .collect();
    assert!(
        failures.is_empty(),
        "ADR 0148's contract against release {recorded} ({by_doc:?} snapshots):\n{}",
        failures.join("\n")
    );
}
