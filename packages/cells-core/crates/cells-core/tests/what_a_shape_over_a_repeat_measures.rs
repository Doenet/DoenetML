//! What is read of a `<polygon>` or `<polyline>` over a repeat's points
//! (#4852, ADR 0075): its center, length, perimeter, area and its vertices,
//! whole and by index, as a shape of as many vertices written out has them.

mod common;

use cells_core::testing::test_utils::load;
use common::{move_point, text, type_into};

const ONE: &str = r#"<repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,$v^2)</point></repeatForSequence>"#;
const TWO: &str = r#"<repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point><point>($v,1)</point></repeatForSequence>"#;
const FREE: &str = r#"<repeatForSequence name="r" from="1" to="$n" valueName="v"><point>(1,2)</point></repeatForSequence>"#;

/// Press button `name`.
fn click(d: &mut cells_core::Document, name: &str) {
    let button = d.resolve_path(name).unwrap();
    d.act(button, "updateValue", &[]);
}

/// A document of `graph`, its count 2, and what `p` shows.
fn doc(graph: &str, p: &str) -> cells_core::Document {
    let doc = load(&format!(
        r#"<math name="n">2</math><graph><shortDescription>g</shortDescription>{graph}</graph><p name="p">{p}</p><updateValue name="three" target="$n" newValue="3"/><updateValue name="none" target="$n" newValue="0"/>"#
    ))
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    doc
}

#[test]
fn its_measures_follow_the_count() {
    let mut d = doc(
        &format!(r#"{ONE}<polyline name="s" vertices="(0,3) $r"/>"#),
        "$s.length|$s.center|$s.vertices",
    );
    assert_eq!(text(&d, "p"), "5.4|(1, 2.67)|(0, 3), (1, 1), (2, 4)");
    click(&mut d, "three");
    assert_eq!(
        text(&d, "p"),
        "10.5|(1.5, 4.25)|(0, 3), (1, 1), (2, 4), (3, 9)"
    );
    // Several points an iteration.
    let mut d = doc(
        &format!(r#"{TWO}<polygon name="s" vertices="(0,3) $r"/>"#),
        "$s.perimeter|$s.area|$s.numSides",
    );
    assert_eq!(text(&d, "p"), "9.4|2|5");
    click(&mut d, "three");
    assert_eq!(text(&d, "p"), "12.6|3.5|7");
}

#[test]
fn with_no_vertex_it_measures_nothing_and_has_no_center() {
    let shown = |shape: &str| {
        let mut d = doc(shape, "$s.perimeter|$s.area|$s.center|$s.vertices");
        if shape.contains("$r") {
            click(&mut d, "none");
        }
        text(&d, "p")
    };
    assert_eq!(
        shown(&format!(r#"{ONE}<polygon name="s" vertices="$r"/>"#)),
        // A list empty for now: `vertices=""` is an error (polygon.vertices).
        shown(r#"<list name="e" type="point"/><polygon name="s" vertices="$e"/>"#),
    );
}

#[test]
fn a_change_to_its_center_moves_every_vertex() {
    let shape = format!(
        r#"{FREE}<polygon name="s" vertices="(0,3) $r"/></graph><updateValue name="go" target="$s.center" newValue="(5,5)"/><graph><shortDescription>h</shortDescription>"#
    );
    let mut d = doc(&shape, "$s.center|$s.vertices");
    click(&mut d, "go");
    assert_eq!(
        text(&d, "p"),
        "(5, 5)|(4.33, 5.67), (5.33, 4.67), (5.33, 4.67)"
    );
}

#[test]
fn a_vertex_is_extended_by_index_and_dragged() {
    for shape in [
        format!(r#"{FREE}<polygon name="s" vertices="(0,3) $r"/>"#),
        r#"<regularPolygon name="s" numVertices="$n+1"/>"#.to_string(),
    ] {
        let mut d = doc(
            &format!(r#"{shape}<point name="z" extend="$s.vertices[2]"/>"#),
            "$z|$s.vertices[2]",
        );
        move_point(&mut d, "z", 7.0, 8.0);
        assert_eq!(text(&d, "p"), "(7, 8)|(7, 8)", "{shape}");
    }
}

#[test]
fn its_vertices_are_another_shapes_and_a_lists() {
    let shape = format!(
        r#"<polygon name="q" vertices="$s.vertices"/>{FREE}<polygon name="s" vertices="(0,3) $r"/>"#
    );
    let mut d = doc(
        &shape,
        r#"$q.vertices|<list extend="$s.vertices"/>|<list type="point">$s.vertices</list>|<math>$s.vertices</math>"#,
    );
    let all = |points: &str| [points; 4].join("|");
    assert_eq!(text(&d, "p"), all("(0, 3), (1, 2), (1, 2)"));
    click(&mut d, "three");
    assert_eq!(text(&d, "p"), all("(0, 3), (1, 2), (1, 2), (1, 2)"));
}

/// A change of a vertex of a `fixed` shape is refused where it is written,
/// as one of a shape written out is.
#[test]
fn a_fixed_shape_holds_its_vertices() {
    for shape in [
        format!(r#"{FREE}<polygon name="s" vertices="$r" fixed/>"#),
        r#"<polygon name="s" vertices="(1,2) (1,2)" fixed/>"#.to_string(),
    ] {
        let d = load(&format!(
            r#"<math name="n">2</math><graph><shortDescription>g</shortDescription>{shape}</graph><updateValue target="$s.vertices[2]" newValue="(5,5)"/>"#
        ))
        .unwrap();
        let codes: Vec<_> = d.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["cells-action-never-acts"], "{shape}");
    }
}

/// Its vertices are its points', read whole or not: a consumer that finds no
/// cells of the shape's own (the cells bridge) moves the points.
#[test]
fn its_vertices_have_no_cells_of_the_shapes_own() {
    for shown in ["$s.vertices", "$s"] {
        let d = doc(
            &format!(r#"{FREE}<polygon name="s" vertices="(0,3) $r"/>"#),
            shown,
        );
        let s = d.resolve_path("s").unwrap();
        assert_eq!(d.prop_cells(s, "vertices"), None, "{shown}");
    }
}

/// Points in space keep their third coordinate in what reads them whole,
/// and nothing is measured of them as if they were in the plane (ADR 0137):
/// a blank, never the measure of their first two coordinates.
#[test]
fn points_in_space_keep_their_third_coordinate() {
    const SPACE: &str = r#"<mathInput name="z" prefill="(1,2,3)"/><repeatForSequence name="r" from="1" to="$n" valueName="v"><point>$z</point></repeatForSequence>"#;
    let mut d = load(&format!(
        r#"<math name="n">2</math><graph><shortDescription>g</shortDescription>{SPACE}<polygon name="s" vertices="$r"/><polyline name="l" vertices="$r"/></graph><p name="p">$s.vertices|<list type="point">$r</list>|$s.center $s.perimeter $s.area $l.length</p>"#
    ))
    .unwrap();
    assert_eq!(
        text(&d, "p"),
        "(1, 2, 3), (1, 2, 3)|(1, 2, 3), (1, 2, 3)|(＿, ＿) ＿ ＿ ＿"
    );
    type_into(&mut d, "z", "(4,5)");
    assert_eq!(text(&d, "p"), "(4, 5), (4, 5)|(4, 5), (4, 5)|(4, 5) 0 0 0");
}
