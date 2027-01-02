//! What a collect of points gathers of a shape made of iterations
//! (`collect.component-type`, #5999): none of its vertices, as of a polygon
//! whose vertices are written, whether it gathers from around the shape or
//! from the shape. A list of them, or one, named is gathered.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_collect_gathers_no_vertex_of_a_shape_but_what_names_them() {
    let regular = r#"<regularPolygon name="g"/>"#;
    let over_a_repeat =
        r#"<repeat name="r" for="1 2 3"><point/></repeat><polygon name="g" vertices="$r"/>"#;
    for (inside, from, n) in [
        (regular, "$k", 0.0),
        (r#"<regularPolygon name="g" numSides="$n"/>"#, "$k", 0.0),
        // The repeat's points.
        (over_a_repeat, "$k", 3.0),
        (r#"<polygon name="g" vertices="(1,2) (3,4)"/>"#, "$g", 0.0),
        (regular, "$g.vertices", 3.0),
        (r#"<regularPolygon name="g"/>$g.vertices[1]"#, "$k", 1.0),
    ] {
        let doc = load(&format!(
            r#"<mathInput name="n" prefill="5"/><graph name="k">{inside}</graph>
               <setup><collect name="c" from="{from}" componentType="point"/></setup>
               <number name="o">$c.numItems</number><p>$c[1]</p>"#
        ))
        .unwrap();
        assert_eq!(doc.value("o", "value"), Some(n), "{inside} {from}");
        let told = (doc.diagnostics().iter()).any(|d| d.message.contains("has no items"));
        assert!(!told || n == 0.0, "{inside} {from}");
    }
}
