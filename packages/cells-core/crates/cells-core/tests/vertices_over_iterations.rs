//! The vertices of a shape through points a build counts, read whole
//! (`$g.vertices`), are refused with what to write instead (ADR 0075,
//! #3847), not called a collection; read by index they are each a point.

use cells_core::testing::test_utils::load;

mod common;

#[test]
fn whole_vertices_of_a_shape_over_iterations_are_refused_with_the_index_form() {
    let doc = load(
        r#"<number name="n">3</number><sequence name="s" to="$n"/><list type="point" name="pl"><repeat for="$s" valueName="i"><point>($i, $i^2)</point></repeat></list>
        <graph><polygon name="g" vertices="$pl"/></graph><p name="p">$g.vertices[2] $g.numVertices</p><p name="w">$g.vertices</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "(2, 4) 3");
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].code, "cells-unsupported");
    assert!(
        errors[0].message.contains("`$g.vertices[1]`"),
        "{}",
        errors[0].message
    );
}
