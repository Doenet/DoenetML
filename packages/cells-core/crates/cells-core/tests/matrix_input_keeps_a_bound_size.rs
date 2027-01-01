//! A matrix input bound to a `<vector>` or a `<matrix>` keeps their size:
//! its size controls aren't drawn, and an action on its size is an error
//! at load (matrixInput.bound-fixed-size, #5249). One whose
//! `showSizeControls` is false takes no matrix of another size written in
//! an `<updateValue>` (#4939).

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

fn codes(doc: &cells_core::Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn bound_to_a_vector_or_a_matrix_has_no_size_controls() {
    let doc = load(
        r#"<vector name="v">(1,2)</vector><matrix name="M"><row>1 2</row></matrix><math name="m">(1,2)</math><matrixInput name="a">$v</matrixInput><matrixInput name="b" bindValueTo="$M"/><matrixInput name="c">$m</matrixInput><matrixInput name="d" bindValueTo="$v" showSizeControls="false"/>"#,
    )
    .unwrap();
    // One for each bound to a vector or a matrix but the last, which says it.
    assert_eq!(codes(&doc), ["cells-matrix-size-controls"; 2]);
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    for (n, shown) in [("a", false), ("b", false), ("c", true), ("d", false)] {
        let c = doc.resolve_path(n).unwrap();
        let Element::Component { properties, .. } = &root.elements[&view.id_of(c).unwrap()] else {
            panic!("an error box at {n}");
        };
        assert_eq!(properties["showSizeControls"], shown, "{n}");
    }
}

#[test]
fn an_action_on_its_size_is_an_error_at_load() {
    let doc = load(
        r#"<vector name="v">(5,6)</vector><matrixInput name="mv" bindValueTo="$v" showSizeControls="false"/><matrixInput name="free" prefill="1"/><updateValue name="u" target="$mv.numRows" newValue="3"/><updateValue name="w" target="$free.numRows" newValue="3"/>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), ["cells-action-never-acts"]);
}

#[test]
fn a_matrix_of_another_size_written_is_an_error_at_load() {
    let doc = load(
        r#"<matrixInput name="m" prefill="(1,2)" showSizeControls="false"/><updateValue name="u" target="$m" newValue="(9,9,9)"/><updateValue name="same" target="$m" newValue="(3,4)"/>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), ["cells-action-never-acts"]);
}
