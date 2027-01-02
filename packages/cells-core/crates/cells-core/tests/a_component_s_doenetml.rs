//! `$x.doenetML` is the tag x is written as (PROPERTIES-2.3, #2982): the
//! host's source of it, else the tag written back from the DAST, with the
//! indentation its lines share dropped, whatever x shows now.

use cells_core::testing::test_utils::{dast_json, load};
use cells_core::{Document, HostSource, LoadOptions, Request};
use std::sync::Arc;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_tag_is_written_back_where_the_host_has_no_source() {
    let mut doc = load(
        r#"<p name="p">Hi <math>1+1</math> <mathInput name="mi" prefill="1"/></p><p name="q" extend="$p"/><p name="d">$p.doenetML|$q.doenetML</p>"#,
    )
    .unwrap();
    let written = r#"<p name="p">Hi <math>1+1</math> <mathInput name="mi" prefill="1" /></p>|<p name="q" extend="$p" />"#;
    assert_eq!(shown(&doc, "d"), written);
    let cell = doc.cell("mi", "value").unwrap();
    doc.request(&[Request { cell, value: 2.0 }]);
    assert_eq!(shown(&doc, "d"), written);
}

#[test]
fn it_is_the_host_s_source_less_the_indentation_its_lines_share() {
    let src = r#"<p name="p">x</p><p name="d">$p.doenetML</p>"#;
    let options = LoadOptions {
        written: Some(HostSource(Arc::new(|_| {
            Some("<p\n      name=\"p\">\n        x\n\n    </p>".into())
        }))),
        ..LoadOptions::default()
    };
    let (doc, _) = Document::load(dast_json(src).as_bytes(), options).unwrap();
    assert_eq!(shown(&doc, "d"), "<p\n  name=\"p\">\n    x\n\n</p>");
}

// A clone, in a copy or an extend of what holds it, is written as its
// original is (NAMES-1.4, COPIES-1.1); an item of a sequence as nothing.
#[test]
fn a_clone_has_its_original_s_and_what_no_one_wrote_has_none() {
    let doc = load(
        r#"<section name="s"><title>S</title><p name="p">a</p></section><section name="t" extend="$s"/><section name="u" copy="$s"/><sequence name="q" length="2"/><p name="d">$t.p.doenetML|$u.p.doenetML|$q[1].doenetML|</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "d"), r#"<p name="p">a</p>|<p name="p">a</p>||"#);
}

// Nothing can be written to it (INTERACTION-2.2).
#[test]
fn an_input_bound_to_it_is_told_and_changes_nothing() {
    let doc = load(r#"<p name="p">a</p><textInput name="ti" bindValueTo="$p.doenetML"/>"#).unwrap();
    let landing = "cells-request-lands-nowhere";
    let told = |d: &&cells_core::Diagnostic| d.code == landing;
    assert_eq!(doc.diagnostics().iter().filter(told).count(), 1);
}

// A saved state is known by the document's version, which the host's source
// of it is no part of: else work saved without one would not come back.
#[test]
fn the_host_s_source_leaves_a_saved_state_s_document_as_it_was() {
    let src = r#"<mathInput name="mi"/><p name="p">$mi</p>"#;
    let sourced = || LoadOptions {
        written: Some(HostSource(Arc::new(|_| Some("<p>x</p>".into())))),
        ..LoadOptions::default()
    };
    let (mut without, _) =
        Document::load(dast_json(src).as_bytes(), LoadOptions::default()).unwrap();
    let (mut with, _) = Document::load(dast_json(src).as_bytes(), sourced()).unwrap();
    assert_eq!(with.save_state(), without.save_state());
    let cell = without.cell("mi", "value").unwrap();
    without.request(&[Request { cell, value: 2.0 }]);
    with.restore_state(&without.save_state()).unwrap();
    assert_eq!(shown(&with, "p"), "2");
}

// A pretzel's `<answer>`s come from the parser as `<givenAnswer>`s: the
// host's source says which the author wrote, and that one is deprecated
// (pretzel.arrangement, #5984).
#[test]
fn a_given_answer_written_in_a_pretzel_s_problem_is_deprecated() {
    let src = r#"<pretzel><problem><statement>P</statement><answer>A</answer></problem><problem><statement>Q</statement><answer>B</answer></problem></pretzel>"#;
    let count = |written: &'static str| {
        let options = LoadOptions {
            written: Some(HostSource(Arc::new(move |_| Some(written.into())))),
            ..LoadOptions::default()
        };
        let (doc, _) = Document::load(dast_json(src).as_bytes(), options).unwrap();
        let code = "cells-pretzel-given-answer";
        doc.diagnostics().iter().filter(|d| d.code == code).count()
    };
    assert_eq!(count("<givenAnswer>A</givenAnswer>"), 2);
    assert_eq!(count("<answer>A</answer>"), 0);
}
