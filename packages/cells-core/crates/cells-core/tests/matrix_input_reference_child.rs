//! A `<matrixInput>` whose one child is a reference is bound by it, as by
//! `bindValueTo` (INTERACTION-1.1, #4937); any other child is refused,
//! not left out.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_reference_child_binds_it() {
    let mut doc = load(
        r#"<mathInput name="x" prefill="(a,b)"/><mathInput name="n" prefill="7"/>
<matrixInput name="m" numRows="$n"><label>M</label>$x</matrixInput><p name="p">$m|$m.numRows $m.numColumns</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported" || d.message.contains("`<matrixInput>`")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "[[a], [b]]|2 1");
    let x = doc.resolve_path("x").unwrap();
    let h = doc.parse_math_latex_for(x, "(e,f,g)").unwrap();
    doc.act(x, "updateImmediateValue", &[h]);
    doc.act(x, "updateValue", &[]);
    assert_eq!(common::text(&doc, "p"), "[[e], [f], [g]]|3 1");
}

#[test]
fn another_child_is_refused() {
    for child in ["<math>(c,d)^T</math>", "(1,2)"] {
        let doc = load(&format!(r#"<matrixInput name="k">{child}</matrixInput>"#)).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-unsupported"),
            "{child}"
        );
    }
}
