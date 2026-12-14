//! Math text too deep to read is refused at load with `cells-bad-math`,
//! not parsed until the stack runs out (#3035). The engine parses math
//! text (ADR 0115) and bounds its own nesting; a long chain of terms, which
//! it and every walk of the parse arena recurse through, is refused before
//! it is read. So text past the limits loads on a 1 MB stack, wasm32's,
//! which is smaller than a test thread's. Text at the limits does too in a
//! release build, what wasm runs; a debug build's frames are several times
//! larger, so there it is given more.

mod common;
use common::v;

use cells_core::testing::dast::{Element, Node, build, el};
use cells_core::{Diagnostic, Document, LoadOptions};

/// A 1 MB stack, wasm32's.
const SMALL: usize = 1 << 20;

/// The stack the deepest math the core reads fits: 1 MB in a release
/// build; a debug build's frames are several times larger.
const AT_LIMIT: usize = if cfg!(debug_assertions) {
    8 << 20
} else {
    SMALL
};

/// What `read` reads of the document of `elements`, loaded on a stack of
/// `stack` bytes, and its diagnostics.
fn on_stack<T: Send + 'static>(
    stack: usize,
    elements: Vec<Element>,
    read: impl FnOnce(&Document) -> T + Send + 'static,
) -> (T, Vec<Diagnostic>) {
    std::thread::Builder::new()
        .stack_size(stack)
        .spawn(move || {
            let mut doc = el("document");
            for e in elements {
                doc = doc.child(e);
            }
            let dast = build([Node::from(doc)]);
            let (doc, _) = Document::load_dast(dast, LoadOptions::default()).unwrap();
            (read(&doc), doc.diagnostics().to_vec())
        })
        .unwrap()
        .join()
        .expect("loads on the stack given")
}

/// The diagnostics of the document of `elements`, loaded on a 1 MB stack.
fn load_small_stack(elements: Vec<Element>) -> Vec<Diagnostic> {
    on_stack(SMALL, elements, |_| ()).1
}

/// The codes of `diagnostics`.
fn codes(diagnostics: &[Diagnostic]) -> Vec<&'static str> {
    diagnostics.iter().map(|d| d.code).collect()
}

/// Text that nests `n` deep, or chains `n` terms, in each way math can.
fn deep(n: usize) -> Vec<(&'static str, String)> {
    vec![
        ("brackets", format!("{}x{}", "(".repeat(n), ")".repeat(n))),
        ("signs", format!("{}x", "-".repeat(n))),
        ("a chain of powers", vec!["x"; n].join("^")),
        (
            "powers in brackets",
            format!("{}x{}", "2^(".repeat(n), ")".repeat(n)),
        ),
        ("calls", format!("{}x{}", "sin(".repeat(n), ")".repeat(n))),
        ("a sum", vec!["x"; n].join("+")),
        ("a sum of numbers", vec!["1"; n].join("+")),
        ("a product", vec!["x"; n].join(" ")),
    ]
}

#[test]
fn math_a_hundred_thousand_deep_is_refused_on_a_small_stack() {
    for (what, text) in deep(100_000) {
        for tag in ["math", "number"] {
            let diagnostics = load_small_stack(vec![el(tag).name("m").text(&text)]);
            assert_eq!(
                codes(&diagnostics),
                ["cells-bad-math"],
                "<{tag}> of {what}: {diagnostics:?}"
            );
            let message = &diagnostics[0].message;
            assert!(message.contains("deep"), "{what}: {message}");
            // The message quotes the text's start, not all of it.
            assert!(message.len() < 400, "{what}: {} bytes", message.len());
        }
    }
}

#[test]
fn a_refused_math_is_located_and_the_rest_of_the_document_loads() {
    let text = format!("{}1{}", "(".repeat(3000), ")".repeat(3000));
    let ((a, c), diagnostics) = on_stack(
        SMALL,
        vec![
            el("number").name("a").text("2"),
            el("number").name("b").text(&text),
            el("number").name("c").text("3"),
        ],
        |doc| (v(doc, "a", "value"), v(doc, "c", "value")),
    );
    assert_eq!(codes(&diagnostics), ["cells-bad-math"]);
    // Located at the element whose text it is.
    assert!(diagnostics[0].node.is_some());
    assert_eq!((a, c), (2.0, 3.0));
}

// A chain is read to 512 terms, constants as much as symbols: the engine
// reads the text as written. Nesting is read as deep as the engine reads
// it: 11 brackets or calls (`docs/math-expressions-requests.md`, item 5).
#[test]
fn the_limits_are_512_terms_and_the_engines_nesting() {
    let sum = |n: usize| vec!["1"; n].join("+");
    let (n, diagnostics) = on_stack(
        AT_LIMIT,
        vec![el("number").name("n").text(&sum(512))],
        |doc| v(doc, "n", "value"),
    );
    assert_eq!(codes(&diagnostics), Vec::<&str>::new());
    assert_eq!(n, 512.0);
    let diagnostics = load_small_stack(vec![el("number").name("n").text(&sum(513))]);
    assert_eq!(codes(&diagnostics), ["cells-bad-math"]);
    assert!(diagnostics[0].message.contains("more than 512 terms"));
    let nested = |n: usize| format!("{}1{}", "(".repeat(n), ")".repeat(n));
    let calls = |n: usize| format!("{}0{}", "sin(".repeat(n), ")".repeat(n));
    for (what, text) in [("brackets", nested(11)), ("calls", calls(11))] {
        let (n, diagnostics) =
            on_stack(AT_LIMIT, vec![el("number").name("n").text(&text)], |doc| {
                v(doc, "n", "value")
            });
        assert_eq!(codes(&diagnostics), Vec::<&str>::new(), "{what}");
        assert!(n.abs() <= 1.0, "{what}: {n}");
    }
    for (what, text) in [("brackets", nested(12)), ("calls", calls(12))] {
        let diagnostics = load_small_stack(vec![el("number").name("n").text(&text)]);
        assert_eq!(codes(&diagnostics), ["cells-bad-math"], "{what}");
        assert!(
            diagnostics[0].message.contains("too deeply nested"),
            "{what}: {}",
            diagnostics[0].message
        );
    }
}

// Each kind of depth near the limits loads: what the engine reads and the
// walks of what it parses must fit.
#[test]
fn math_just_under_the_limits_fits_the_stack() {
    let nested = deep(120).into_iter().take(5);
    let chains = deep(500).into_iter().skip(5);
    for (what, text) in nested.chain(chains) {
        for tag in ["math", "number"] {
            let ((), diagnostics) = on_stack(AT_LIMIT, vec![el(tag).name("m").text(&text)], |_| ());
            // The engine refuses some of these itself (its nesting
            // limit); what matters is that the load returns.
            assert!(
                diagnostics.iter().all(|d| d.code == "cells-bad-math"),
                "<{tag}> of {what}: {diagnostics:?}"
            );
        }
    }
}
