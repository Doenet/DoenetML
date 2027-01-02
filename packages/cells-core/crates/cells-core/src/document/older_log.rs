//! What an earlier alpha saved of added children, as this core saves it
//! (ADR 0138, as amended for #6021 and #6016; ADR 0148).
//!
//! It saved which adder made each addition as a number in base the number
//! of adders, the first addition in the lowest place. A target with one
//! adder had no log and no gates, and may have gates now: a copy of that
//! adder is one more.

use serde_json::{Value, json};

use crate::compile::keys::Keys;
use crate::components::structure::added_children::log_char;

/// An entry's scope and element, and its prop.
fn of<'a>(entry: &'a Value, prop: &str) -> Option<(&'a Value, &'a str)> {
    (entry.get(2)?.as_str()? == prop).then_some((entry.get(0)?, entry.get(1)?.as_str()?))
}

/// `saved` with a log for each target that has one now and was saved
/// without it, or with a number; None where there is none such.
pub(super) fn with_logs(keys: &Keys, saved: &Value) -> Option<Value> {
    let logged = |state: &[Value], at: (&Value, &str)| {
        (state.iter()).position(|e| of(e, "addedLog") == Some(at))
    };
    let is_text = |e: &Value| e.get(3).and_then(Value::as_str) == Some("t");
    let state = saved.get("state")?.as_array()?;
    let older = state.iter().any(|e| {
        of(e, "numAdded").is_some_and(|at| {
            keys.earlier_adders(at.1).is_some()
                && !logged(state, at).is_some_and(|k| is_text(&state[k]))
        })
    });
    if !older {
        return None;
    }
    let mut out = saved.clone();
    for element in keys.gated_since() {
        for list in ["state", "made"] {
            for e in (out.get_mut(list).and_then(Value::as_array_mut))
                .into_iter()
                .flatten()
            {
                under_gate(e, element);
            }
        }
    }
    let state = out.get_mut("state")?.as_array_mut()?;
    for i in 0..state.len() {
        let Some((path, element)) = of(&state[i], "numAdded") else {
            continue;
        };
        let (Some(adders), Some(n)) = (
            keys.earlier_adders(element),
            state[i].get(4).and_then(Value::as_f64),
        ) else {
            continue;
        };
        let at = logged(state, (path, element));
        // Below 2^53: no more were added than that holds.
        let mut left = (at.and_then(|at| state[at].get(4)?.as_f64())).unwrap_or(0.0) as u64;
        let base = adders.len() as u64;
        let text: String = (0..n.min(1e6) as usize)
            .map(|_| {
                let digit = adders[(left % base) as usize];
                left /= base;
                log_char(digit)
            })
            .collect();
        let entry = json!([path, element, "addedLog", "t", text]);
        match at {
            Some(at) => state[at] = entry,
            None => state.push(entry),
        }
    }
    Some(out)
}

/// Entry `e`, where it is in an addition of target `element`, as in the
/// first gate of that addition.
fn under_gate(e: &mut Value, element: &str) {
    let inside = format!("{element}[*]");
    let gate = format!("{inside}+1");
    let move_key = |key: &mut Value| {
        if let Some(rest) = key.as_str().and_then(|k| k.strip_prefix(&inside)) {
            *key = json!(format!("{gate}[*]{rest}"));
        }
    };
    if let Some(key) = e.get_mut(1) {
        move_key(key);
    }
    let Some(path) = e.get_mut(0).and_then(Value::as_array_mut) else {
        return;
    };
    for level in path.iter_mut() {
        if let Some(key) = level.get_mut(0) {
            move_key(key);
        }
    }
    let at = (path.iter()).position(|l| l.get(0).and_then(Value::as_str) == Some(element));
    if let Some(at) = at {
        path.insert(at + 1, json!([gate, 1]));
    }
}
