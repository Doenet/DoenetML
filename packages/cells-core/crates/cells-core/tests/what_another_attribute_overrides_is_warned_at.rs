//! An `xs` that a point's `coords`, a vector's `displacement`, or `x`, `y`
//! and `z` written for each coordinate it lists override isn't used: a
//! warning at it (DIAGNOSTICS-2.8, point.attribute-order, #4071).

use cells_core::testing::test_utils::load;

fn warned_at_xs(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "cells-attribute-ignored" && d.attribute.as_deref() == Some("xs"))
        .map(|d| d.message.clone())
        .collect()
}

#[test]
fn coords_or_displacement_beside_xs() {
    let src = r#"<graph><point name="a" coords="(1,2)" xs="3 4"/><point name="b" xs="5 6" coords="(1,2)"/>
        <vector name="v" displacement="(1,2)" xs="3 4"/></graph><p name="p">$a $b $v</p>"#;
    let w = warned_at_xs(src);
    assert_eq!(w.len(), 3, "{w:?}");
    assert!(w[0].contains("`coords` takes its place"), "{w:?}");
    assert!(w[2].contains("`displacement` takes its place"), "{w:?}");
    let doc = load(src).unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(
        doc.rendered_text(p),
        "(1, 2) (1, 2) ⟨1, 2⟩".replace('⟨', "(").replace('⟩', ")")
    );
}

#[test]
fn x_and_y_for_every_entry_of_xs() {
    let w = warned_at_xs(r#"<vector x="9" y="10" xs="-4 2"/><point x="1" y="2" xs="3 4"/>"#);
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(w[0].contains("`x` and `y` give every coordinate"), "{w:?}");
}

#[test]
fn an_xs_that_gives_a_coordinate_is_used() {
    let w = warned_at_xs(
        r#"<point xs="5 6" x="7"/><point xs="5" y="3"/><point xs="5 6" z="3"/><point xs="1 2 3" x="1" y="2"/>"#,
    );
    assert!(w.is_empty(), "{w:?}");
}

/// The attributes a regular polygon's placement doesn't use, each warned
/// at (regularPolygon.overspecified, #4071).
fn ignored_at(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    let mut out: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-attribute-ignored")
        .map(|d| d.attribute.clone().unwrap_or_default())
        .collect();
    out.sort();
    out
}

#[test]
fn a_regular_polygon_warns_at_what_it_does_not_use() {
    assert_eq!(
        ignored_at(r#"<graph><regularPolygon numVertices="4" numSides="6"/></graph>"#),
        ["numSides"]
    );
    assert_eq!(
        ignored_at(
            r#"<graph><regularPolygon numVertices="4" vertices="(2,-5) (10,12)" center="(-1,-3)"/>
            <regularPolygon numVertices="4" vertices="(2,-5)" center="(-1,-3)" circumRadius="11" area="99"/>
            <regularPolygon numVertices="4" vertices="(2,-5) (5,1)" sideLength="5"/>
            <regularPolygon numVertices="4" vertices="(0,0) (1,0) (3,3)"/></graph>"#
        ),
        ["area", "circumRadius", "sideLength", "vertices", "vertices"]
    );
    assert_eq!(
        ignored_at(
            r#"<graph><regularPolygon numVertices="4" area="99" perimeter="10" sideLength="5" apothem="4" inRadius="3" radius="6" circumRadius="2"/>
            <regularPolygon numVertices="4" center="(-1,-3)" inRadius="3" radius="2"/>
            <regularPolygon numVertices="4" vertices="(1,1)" apothem="4"/></graph>"#
        ),
        [
            "apothem",
            "area",
            "inRadius",
            "inRadius",
            "perimeter",
            "radius",
            "sideLength"
        ]
    );
}

#[test]
fn coords_that_x_and_y_override_entirely() {
    let doc = load(
        r#"<point coords="(1,2)" x="3" y="4"/> <point xs="1 2" x="3" y="4"/> <point coords="(1,2,5)" x="3" y="4"/> <point coords="(1,2)" x="3"/>"#,
    )
    .unwrap();
    let mut at: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-attribute-ignored")
        .map(|d| d.attribute.clone().unwrap_or_default())
        .collect();
    at.sort();
    assert_eq!(at, ["coords", "xs"]);
}

#[test]
fn an_empty_measure_is_not_written() {
    assert!(
        ignored_at(r#"<graph><regularPolygon numVertices="4" radius="" area="8"/></graph>"#)
            .is_empty()
    );
}

#[test]
fn a_displacement_a_reader_decides_that_x_and_y_override_is_an_info() {
    let doc = load(
        r#"<mathInput name="mi"/><setup><list name="l">$mi 2</list></setup><graph><vector name="D" x="3" y="4" displacement="$l[1]"/><vector name="E" x="3" displacement="$mi"/></graph>"#,
    )
    .unwrap();
    let overridden: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-coords-overridden-now")
        .map(|d| d.attribute.clone().unwrap_or_default())
        .collect();
    assert_eq!(overridden, ["displacement"]);
}

#[test]
fn a_reflex_choice_beside_a_measure_written_is_a_warning() {
    let doc = load(
        r#"<graph><angle name="d" degrees="60" chooseReflexAngle="always"/><angle name="e" chooseReflexAngle="always">1</angle><angle name="f" through="(1,0) (0,0) (0,1)" chooseReflexAngle="always"/></graph>"#,
    )
    .unwrap();
    let n = doc
        .diagnostics()
        .iter()
        .filter(|d| d.attribute.as_deref() == Some("chooseReflexAngle"))
        .count();
    assert_eq!(n, 2);
    assert_eq!(doc.value("d", "degrees"), Some(60.0));
    assert_eq!(doc.value("f", "degrees"), Some(270.0));
}
