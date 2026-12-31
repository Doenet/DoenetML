//! The vertices of a shape through points a build counts, read whole
//! (`$g.vertices`), are its points' values (ADR 0075, amended, #4852), as a
//! written shape's are; read by index they are each a point.

use cells_core::testing::test_utils::load;

mod common;

#[test]
fn whole_vertices_of_a_shape_over_iterations_are_their_values() {
    let doc = load(
        r#"<number name="n">3</number><sequence name="s" to="$n"/><list type="point" name="pl"><repeat for="$s" valueName="i"><point>($i, $i^2)</point></repeat></list>
        <graph><polygon name="g" vertices="$pl"/></graph><p name="p">$g.vertices[2] $g.numVertices</p><p name="w">$g.vertices</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "(2, 4) 3");
    assert_eq!(common::text(&doc, "w"), "(1, 1), (2, 4), (3, 9)");
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}
