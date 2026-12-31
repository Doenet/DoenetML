//! A list holding a list input (`<list type="math">$i</list>`) is that
//! input's list of points as a shape's vertices, a vertex for each, with
//! an info at load that a reader decides them, as the input itself is
//! (LISTS-2.2, DIAGNOSTICS-2.9, #5779). It gave no vertices.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

const SRC: &str = r#"<mathInput name="i" list prefill="(0,0),(2,2),(-1,5)"/><setup><list name="k" type="math">$i</list></setup>
<graph><polyline name="q" vertices="$i"/><polyline name="t" vertices="$k"/></graph>
<p name="p">$t.numVertices: $t.vertices[1] $t.vertices[3]</p>"#;

#[test]
fn its_points_are_the_vertices_with_an_info() {
    let doc = load(SRC).unwrap();
    assert_eq!(shown(&doc, "p"), "3: (0, 0) (-1, 5)");
    let infos = (doc.diagnostics().iter())
        .filter(|d| d.code == "cells-position-from-input")
        .count();
    assert_eq!(infos, 2);
}
