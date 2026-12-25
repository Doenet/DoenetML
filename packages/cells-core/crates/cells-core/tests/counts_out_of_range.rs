//! Counts a document can't have (`numRows="1e308"`, `maxNumber="NaN"`):
//! every attribute of every tag, given one, loads or is refused with a
//! diagnostic, and never stops the core (CORE-REQUESTS rows 241 and 242);
//! nor does one given by an input that comes to such a value.
//!
//! Why it earns CI time: a capacity overflow or an allocation trap ends the
//! wasm instance, and with it the page. Each attribute is a load of a one-tag
//! document, a few seconds for them all.

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use cells_core::components::schema;
use cells_core::testing::dast::{document, el, load, mac};
use cells_core::testing::par_map;
use cells_core::testing::test_utils;

mod common;
use common::*;

/// The attributes of each tag, less those nearly every tag takes (`name`,
/// `hide`), which are read one way for all of them.
fn attributes() -> Vec<(String, String)> {
    let schema = schema();
    let mut tags: HashMap<String, usize> = HashMap::new();
    let mut pairs = Vec::new();
    for e in schema["elements"].as_array().unwrap() {
        for a in e["attributes"].as_array().unwrap() {
            let a = a["name"].as_str().unwrap().to_string();
            *tags.entry(a.clone()).or_default() += 1;
            pairs.push((e["name"].as_str().unwrap().to_string(), a));
        }
    }
    pairs.retain(|(_, a)| tags[a] < 60);
    assert!(pairs.len() > 1000, "{} attributes", pairs.len());
    pairs
}

/// Which of the attributes `run` panics on.
fn panics(run: impl Fn(&str, &str) + Sync) -> Vec<String> {
    par_map(&attributes(), |(tag, attr)| {
        catch_unwind(AssertUnwindSafe(|| run(tag, attr)))
            .is_err()
            .then(|| format!("<{tag} {attr}>"))
    })
    .into_iter()
    .flatten()
    .collect()
}

#[test]
fn no_count_written_stops_the_core() {
    let bad = panics(|tag, attr| {
        for v in ["1e308", "1e10", "300", "-1", "NaN", "Infinity"] {
            let _ = load(document([el(tag).attr(attr, v)]));
        }
    });
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn no_count_an_input_comes_to_stops_the_core() {
    let bad = panics(|tag, attr| {
        let input = el("mathInput").name("n").attr("prefill", "1");
        let Ok(mut doc) = load(document([input, el(tag).attr(attr, mac("n"))])) else {
            return;
        };
        if doc.resolve_path("n").is_none() {
            return;
        }
        for v in ["10^308", "300", "-1", "0/0", "1.5", "x"] {
            type_into(&mut doc, "n", v);
        }
    });
    assert!(bad.is_empty(), "{bad:?}");
}

/// The errors of `src`, each its code, and what `t` shows.
fn shown(src: &str) -> (Vec<String>, String) {
    let doc = test_utils::load(src).unwrap();
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code.to_string())
        .collect();
    (errors, text(&doc, "t"))
}

/// A count a tag can't have is an error at it, and the tag is made as if
/// it were not written (DIAGNOSTICS-2.8).
#[test]
fn a_count_a_tag_cannot_have_is_an_error_at_it() {
    let value = "cells-bad-attribute-value";
    for (src, code, shows) in [
        (
            r#"<p name="t"><matrix numRows="1e308">1</matrix></p>"#,
            value,
            "[[1]]",
        ),
        (
            r#"<p name="t"><matrix numRows="-1">1</matrix></p>"#,
            value,
            "[[1]]",
        ),
        (
            r#"<p name="t"><list maxNumber="NaN">1 2</list></p>"#,
            "cells-bad-number",
            "1, 2",
        ),
        (
            r#"<function name="f" numInputs="1e308">2x</function><p name="t">$$f(3)</p>"#,
            value,
            "6",
        ),
        (
            r#"<p name="t"><sequence length="Infinity" to="3"/></p>"#,
            "cells-bad-number",
            "1, 2, 3",
        ),
    ] {
        assert_eq!(
            shown(src),
            (vec![code.to_string()], shows.to_string()),
            "{src}"
        );
    }
}

/// A size past what the core builds boxes its tag alone.
#[test]
fn a_size_too_large_boxes_its_tag_alone() {
    let many = (0..64)
        .map(|i| format!("a{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    for tag in [
        r#"<matrix numRows="1000" numColumns="1000">1</matrix>"#.to_string(),
        r#"<matrixInput numRows="20" numColumns="20"><label>M</label></matrixInput>"#.to_string(),
        format!(r#"<function variables="{many}">a1</function>"#),
    ] {
        let (errors, shows) = shown(&format!(r#"{tag}<p name="t">rest</p>"#));
        assert_eq!(errors, ["cells-too-large"], "{tag}");
        assert_eq!(shows, "rest");
    }
}
