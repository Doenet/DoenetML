//! A slider's `from`, `to` and `step` read from what a reader enters are
//! each an info at load, read as not written while they are no value they
//! take; and where a reader can put `from` above `to`, an info at the
//! slider (slider.md, DIAGNOSTICS-2.9, #4270, #4261).

use cells_core::testing::test_utils::load;

/// (code, attribute) of each info, sorted.
fn infos(src: &str) -> Vec<(String, Option<String>)> {
    let doc = load(src).unwrap();
    let mut v: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Info)
        .map(|d| {
            (
                d.code.to_string(),
                d.attribute.clone().map(|a| a.to_string()),
            )
        })
        .collect();
    v.sort();
    v
}

const SET: &str = "cells-setting-default";
const EMPTY: &str = "cells-slider-reader-can-empty";

fn at(code: &str, attr: Option<&str>) -> (String, Option<String>) {
    (code.to_string(), attr.map(str::to_string))
}

#[test]
fn each_reader_given_bound_and_the_slider() {
    let src = r#"<mathInput name="a" prefill="0"/><mathInput name="b" prefill="10"/><mathInput name="st" prefill="1"/>
        <slider name="s" from="$a" to="$b" step="$st" initialValue="8"/>"#;
    let mut want = vec![
        at(SET, Some("from")),
        at(SET, Some("to")),
        at(SET, Some("step")),
        at(EMPTY, None),
    ];
    want.sort();
    assert_eq!(infos(src), want);
}

#[test]
fn a_step_alone_says_nothing_of_the_range() {
    let src = r#"<mathInput name="st" prefill="x"/><slider name="u" step="$st" initialValue="4"/>"#;
    assert_eq!(infos(src), vec![at(SET, Some("step"))]);
}

#[test]
fn written_numbers_and_a_slider_that_cant_pass_say_nothing() {
    assert!(infos(r#"<slider name="s" from="1" to="5" step="2"/>"#).is_empty());
    let src = r#"<slider name="t" from="0" to="3"/><slider name="s" from="$t" to="10"/>"#;
    assert!(infos(src).is_empty(), "{:?}", infos(src));
    let src = r#"<slider name="t" from="0" to="12"/><slider name="s" from="$t" to="10"/>"#;
    assert_eq!(infos(src), vec![at(EMPTY, None)]);
}
