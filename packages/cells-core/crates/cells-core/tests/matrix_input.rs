//! `<matrixInput>`: the grid of boxes it owns (ADR 0045), each a
//! component of its own whose expression is state. Typing into them,
//! resizing, and the matrix they make are in its spec
//! (`src/components/inputs/matrix_input.spec.rs`).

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
