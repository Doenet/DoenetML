//! A `<polygon>` in a `<considerAsResponses>` is a response (#3680): the
//! empty text, as the current core records a component with no value, and
//! the blank while a vertex is missing (TYPES-2.2).

mod common;

use cells_core::testing::test_utils::load;

fn submitted(vertices: &str) -> String {
    let mut doc = load(&format!(
        r#"<list type="point" name="pl">(1,2)</list><answer name="a"><award><when>true</when></award><considerAsResponses><polygon vertices="{vertices}"/></considerAsResponses></answer>
<p name="p">$a.submittedResponses</p>"#
    ))
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    common::text(&doc, "p")
}

#[test]
fn a_whole_polygon_is_the_empty_text() {
    assert_eq!(submitted("(0,0) (2,0) (1,1)"), "");
}

#[test]
fn a_polygon_missing_a_vertex_is_the_blank() {
    assert_eq!(submitted("(0,0) $pl[3] (1,1)"), "＿");
}

#[test]
fn a_vertex_missing_as_the_document_runs_is_the_blank_then() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><list type="point" name="pl">(1,2)</list><answer name="a"><award><when>true</when></award><considerAsResponses><polygon vertices="(0,0) $pl[$n] (1,1)"/></considerAsResponses></answer>
<p name="p">$a.currentResponse</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "");
    let n = doc.resolve_path("n").unwrap();
    let h = doc.parse_math_latex_for(n, "2").unwrap();
    doc.act(n, "updateImmediateValue", &[h]);
    doc.act(n, "updateValue", &[]);
    assert_eq!(common::text(&doc, "p"), "＿");
}
