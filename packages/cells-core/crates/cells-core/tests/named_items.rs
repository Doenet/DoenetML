//! Every item a component makes, named on it (`$h.vertices` of a
//! `<regularPolygon>`), written alone: the points it names, not another
//! copy of the component.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::type_into;

const SQUARE: &str = r#"<graph><regularPolygon name="h" center="(0,0)" numSides="$n"/></graph><mathInput name="n" prefill="4"/>"#;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_shapes_vertices_written_alone_are_its_points() {
    let mut doc = load(&format!(
        r#"{SQUARE}<p name="p">$h.vertices</p><section name="s">$h.vertices</section>
        <group name="g"><p name="q">$h.vertices</p></group><p name="r">$g.q</p>"#
    ))
    .unwrap();
    let square = "(1, 0), (0, 1), (-1, 0), (0, -1)";
    for name in ["p", "s", "q", "r"] {
        assert_eq!(text(&doc, name).trim(), square, "{name}");
    }
    type_into(&mut doc, "n", "2");
    for name in ["p", "s", "q", "r"] {
        assert_eq!(text(&doc, name).trim(), "(1, 0), (-1, 0)", "{name}");
    }
}
