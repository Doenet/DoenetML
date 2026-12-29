//! A point's constraint whose object is in error of its own is left out,
//! the error reported once, at its cause (#5077); a cycle through a
//! constraint's object is marked at the reference in the constraint too
//! (#5137, DIAGNOSTICS-2.5).

use cells_core::testing::test_utils::load;

mod common;

fn errors(doc: &cells_core::Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn a_constraint_holding_an_unknown_tag_is_left_out() {
    let doc = load(
        r#"<graph><point name="R">(1.2,2)<attractTo><foo/></attractTo><constrainToGrid/></point></graph><p name="p">$R.x $R.y</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "1 2");
    assert_eq!(errors(&doc), ["doenet-e0002"]);
}

#[test]
fn a_cycle_through_a_constraint_is_marked_at_its_reference() {
    let doc = load(
        r#"<point name="P"><constrainTo>$l</constrainTo>(1,2)</point><line name="l" through="$P (3,4)"/>"#,
    )
    .unwrap();
    let marked: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-e0005")
        .map(|d| d.message.rsplit("(at ").next().unwrap().to_string())
        .collect();
    assert_eq!(marked.len(), 2, "{marked:?}");
    assert!(marked.iter().any(|m| m.contains("$l")), "{marked:?}");
    assert!(marked.iter().any(|m| m.contains("$P")), "{marked:?}");
}
