//! What a collect gathers of a reference to a property held as a number or
//! as a point that is a math to an author: a math, a number where its value
//! is one (VALUES-1.8, #5975), and no point.

mod common;

use cells_core::testing::test_utils::load;
use common::{move_point, text, type_into};

const OBJECTS: &str = r#"<graph><point name="P">(1,2)</point><point name="Q">(1,2,3)</point><line name="L">y=2x+1</line><vector name="v">(3,4)</vector><circle name="C" radius="2"/><lineSegment name="g" endpoints="(1,2) (3,6)"/><polygon name="t" vertices="(1,2) (3,4) (5,0)"/></graph><number name="k">7</number><mathInput name="i" prefill="2"/>"#;

/// The document that shows `reads` in `s`, and in `p` the maths, the
/// numbers and the points a collect gathers there.
fn document(reads: &str) -> String {
    format!(
        r#"<setup>{OBJECTS}</setup><p name="s">{reads}</p><p name="p"><collect componentType="math" from="$s"/>|<collect componentType="number" from="$s"/>|<collect componentType="point" from="$s"/></p>"#
    )
}

#[test]
fn a_measure_or_coordinates_are_maths() {
    for (reads, gathered) in [
        ("$L.slope $L.yIntercept $L.coeff0", "2, 1, -1|2, 1, -1|"),
        ("$v.magnitude", "5|5|"),
        ("$C.area", "12.57|12.57|"),
        ("$P.x $P.xs $t.vertices[2].y", "1, 1, 2, 4|1, 1, 2, 4|"),
        (
            "$P.coords $Q.coords $C.center.coords",
            "(1, 2), (1, 2, 3), (0, 0)||",
        ),
        ("$t.vertices[$i].coords", "(3, 4)||"),
        ("$v.displacement", "(3, 4)||"),
        // A segment's slope is a number, so a math, and a point is a point.
        ("$g.slope $k $k.value", "2, 7, 7|2, 7, 7|"),
        ("$P $C.center $t.vertices[1]", "||(1, 2), (0, 0), (1, 2)"),
    ] {
        let got = text(&load(&document(reads)).unwrap(), "p");
        assert_eq!(got, gathered, "{reads}");
    }
}

#[test]
fn coordinates_gathered_follow_their_point() {
    let mut doc = load(&document("$P.coords $t.vertices[$i].coords")).unwrap();
    assert_eq!(text(&doc, "p"), "(1, 2), (3, 4)||");
    move_point(&mut doc, "P", 5.0, 6.0);
    type_into(&mut doc, "i", "3");
    assert_eq!(text(&doc, "p"), "(5, 6), (5, 0)||");
}

#[test]
fn one_gathered_is_a_math_where_it_is_read() {
    let doc = load(&format!(
        r#"<setup>{OBJECTS}</setup><p name="s">$P.coords $L.slope</p><setup><collect name="c" componentType="math" from="$s"/></setup><p name="p">$c.numItems|<math>$c[1]</math>|<math simplify>$c[2]+1</math>|<math extend="$c[1]"/>|$c[2].latex</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "2|(1, 2)|3|(1, 2)|2");
}
