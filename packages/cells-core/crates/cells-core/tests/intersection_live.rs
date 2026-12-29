//! An intersection with a regular polygon follows its count of vertices
//! (CORE-REQUESTS row 231, ADR 0091).

mod common;

use cells_core::testing::test_utils::load;
use common::type_into;

#[test]
fn a_regular_polygons_count_changes_its_intersections() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="4"/>
           <graph><shortDescription>g</shortDescription><line name="l">y=0</line><circle name="c" radius="0.999"/>
             <regularPolygon name="p" numSides="$n"/>
             <intersection name="i">$l $p</intersection>
             <intersection name="j">$c $p</intersection></graph>
           <p name="q">$i.numPoints $i[1] $i[2] $j.numPoints</p>"#,
    )
    .unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("q").unwrap());
    assert_eq!(shown(&doc), "2 (1, 0) (-1, 0) 8");
    type_into(&mut doc, "n", "3");
    assert_eq!(shown(&doc), "2 (1, 0) (-0.5, 0) 6");
    type_into(&mut doc, "n", "6");
    assert_eq!(shown(&doc), "2 (1, 0) (-1, 0) 12");
    // More meetings with the circle than there is room for: no answer,
    // not some of them.
    type_into(&mut doc, "n", "40");
    assert_eq!(shown(&doc), "2 (1, 0) (-1, 0) \u{ff3f}");
}

/// `$i[k]` is an intersection's `k`th point, as an index into the current
/// core's is, for any two figures.
#[test]
fn an_index_into_an_intersection_is_its_point() {
    let doc = load(
        r#"<graph><shortDescription>g</shortDescription><line name="l">y=0</line><circle name="c"/>
             <intersection name="i">$l $c</intersection>
             <point name="P" extend="$i[2]"/><line name="k" through="$i[1] (0,1)"/></graph>
           <p name="q">$i[1]|$i[2]|$i[1][1]|$i[2].x|$i[3]|$P|$k.slope</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("q").unwrap()),
        "(1, 0)|(-1, 0)|1|-1|\u{ff3f}|(-1, 0)|-1"
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

/// An index past the points an intersection holds now names no point: a
/// blank, not a point of blank coordinates, and not nothing.
#[test]
fn an_index_past_the_points_there_are_is_a_blank() {
    let mut doc = load(
        r#"<mathInput name="r" prefill="3"><label>r</label></mathInput>
           <graph decorative><line name="l">y = x - 5</line><circle name="c" radius="$r"/>
             <intersection name="i">$l $c</intersection></graph>
           <p name="q">$i[2]|$i[2].x|<math>$i[2]</math>|$i|</p>"#,
    )
    .unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("q").unwrap());
    assert_eq!(shown(&doc), "\u{ff3f}|\u{ff3f}|\u{ff3f}||");
    type_into(&mut doc, "r", "5");
    assert!(
        shown(&doc).starts_with("(0, -5)|0|(0, -5)|"),
        "{}",
        shown(&doc)
    );
}
