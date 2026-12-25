//! `<matrixInput>`: the grid of boxes it owns (ADR 0045), each a
//! component of its own whose expression is state. Typing into them,
//! resizing, and the matrix they make are in its spec
//! (`src/components/inputs/matrix_input.spec.rs`).

mod common;

use cells_core::components::ComponentType;
use cells_core::testing::test_utils::load_unpruned;
use cells_core::{Child, CompIdx, Document};

/// The components among `c`'s children.
fn kids(doc: &Document, c: CompIdx) -> Vec<CompIdx> {
    doc.children(c)
        .filter_map(|k| match k {
            Child::Component(k) => Some(k),
            Child::Text(_) => None,
        })
        .collect()
}

#[test]
fn its_boxes_are_components_it_owns_holding_state() {
    let doc = load_unpruned(r#"<matrixInput name="mi" numRows="2" numColumns="2"/>"#).unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    let rows = kids(&doc, mi);
    assert_eq!(rows.len(), 2);
    for r in rows {
        let row = kids(&doc, r);
        assert_eq!(row.len(), 2);
        for b in row {
            assert_eq!(doc.component_type(b), ComponentType::MatrixInputCell);
            assert!(doc.is_essential(doc.prop_cells(b, "expr").unwrap()[0]));
        }
    }
}

/// A matrix's rows and columns (CORE-REQUESTS row 73): one index a row or
/// column as a matrix, two an entry, a dynamic index as a literal one.
#[test]
fn a_matrix_has_rows_and_columns() {
    let doc = cells_core::testing::test_utils::load(
        r#"<matrix name="A"><row>1 2</row><row>3 4</row></matrix>
<number name="n">2</number>
<math name="r1">$A.rows[1]</math><math name="c2">$A.columns[2]</math>
<math name="c22">$A.columns[2][1]</math><math name="r21">$A.rows[2][1]</math>
<math name="cn">$A.columns[$n]</math><math name="c3">$A.columns[3]</math>"#,
    )
    .unwrap();
    let text = |n: &str| {
        let c = doc.resolve_path(n).unwrap();
        doc.rendered_text(c)
    };
    assert_eq!(text("r1"), "[[1, 2]]");
    assert_eq!(text("c2"), "[[2], [4]]");
    assert_eq!(text("c22"), "2");
    assert_eq!(text("r21"), "3");
    assert_eq!(text("cn"), "[[2], [4]]");
    assert_eq!(text("c3"), "＿");
}

/// A label's notation is no box: an `<m>`, whose default prop is its math
/// (#4267), in a matrix input's label leaves its grid as its boxes make it
/// (a build once took the `<m>` for a box of a row and found no cell).
#[test]
fn a_label_holding_notation_is_no_box() {
    let doc = cells_core::testing::test_utils::load(
        r#"<matrixInput name="A" prefill="(a,b)^T" numColumns="2" defaultEntry="0"><label>Matrix <m>A</m></label></matrixInput>
        <p name="p"><m>A = $A</m> $A.numRows</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "A = [[a, b]] 1");
}

/// What was typed into a source's boxes, through its extend too, and into a
/// copy's is kept by a reload, each its own.
#[test]
fn what_is_typed_into_an_extend_and_a_copy_is_kept() {
    let src = r#"<section name="s"><matrixInput name="mi" numColumns="2"/></section><section name="e" extend="$s"/><section name="c" copy="$s"/><matrixInput name="d" extend="$s.mi"/>"#;
    let mut doc = load_unpruned(src).unwrap();
    let mut type_in = |path: &str, text: &str| {
        common::type_into(&mut doc, path, text);
    };
    type_in("e.mi[1][1][1]", "p");
    type_in("d[1][1][2]", "q");
    type_in("c.mi[1][1][1]", "z");
    let mut fresh = load_unpruned(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    for doc in [&doc, &fresh] {
        for (path, shows) in [
            ("s.mi", "[[p, q]]"),
            ("e.mi", "[[p, q]]"),
            ("d", "[[p, q]]"),
            ("c.mi", "[[z, ＿]]"),
        ] {
            assert_eq!(
                doc.rendered_text(doc.resolve_path(path).unwrap()),
                shows,
                "{path}"
            );
        }
    }
}
