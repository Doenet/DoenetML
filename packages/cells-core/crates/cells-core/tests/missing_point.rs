//! A point that is missing (one a case not shown holds) is the blank, `＿`,
//! however it is read, and one written with blank coordinates is a point of
//! two (VALUES-1.3, LISTS-1.2, #4592).

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_missing_point_is_the_blank() {
    let src = r#"<setup><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point name="P">(3,4)</point></case></conditionalContent></setup><graph name="g"><list type="point" name="q">$cc.P <point name="Q">(5,6)</point> (7,1)</list></graph><graph><collect name="c" from="$g" componentType="point"/></graph><p name="p">$cc.P|<point>$cc.P</point>|<point extend="$cc.P"/>|<text>a $cc.P b</text>|$q|$q[1]|<point extend="$q[1]"/>|<text>$q[1]</text>|$q[2]|$c[1]</p>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(
            text(&doc, "p"),
            "＿|＿|＿|a ＿ b|＿, (5, 6), (7, 1)|＿|＿|＿|(5, 6)|＿"
        );
        common::set(&mut doc, "b", "value", 1.0);
        assert_eq!(
            text(&doc, "p"),
            "(3, 4)|(3, 4)|(3, 4)|a (3, 4) b|(3, 4), (5, 6), (7, 1)|(3, 4)|(3, 4)|(3, 4)|(5, 6)|(3, 4)"
        );
        common::set(&mut doc, "b", "value", 0.0);
        assert_eq!(
            text(&doc, "p"),
            "＿|＿|＿|a ＿ b|＿, (5, 6), (7, 1)|＿|＿|＿|(5, 6)|＿"
        );
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_point_written_with_blank_coordinates_shows_them() {
    let src = r#"<setup><mathInput name="m"/></setup><p name="p"><point name="P">($m,$m)</point>|$P|<text>$P</text></p><graph><circle name="k" center="($m,1)"/></graph><p name="q">$k.center</p>"#;
    let doc = load(src).unwrap();
    assert_eq!(text(&doc, "p"), "(＿, ＿)|(＿, ＿)|(＿, ＿)");
    assert_eq!(text(&doc, "q"), "(＿, 1)");
}

/// A reference in a graph to a point or a vector in error draws nothing,
/// also where nothing else of the document holds what its place would be
/// read from, which stopped the load (#5833).
#[test]
fn a_reference_in_a_graph_to_a_point_in_error_draws_nothing() {
    for src in [
        r#"<p><point name="P">1, 2</point></p><graph name="g">$P</graph>"#,
        r#"<graph name="g">$P $P</graph><p><vector name="P">1, 2</vector></p>"#,
        r#"<p><point name="P">1, 2</point></p><graph name="g"><group>$P</group><point name="Q">(3,4)</point></graph><p name="p">$Q</p>"#,
    ] {
        for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
            assert_eq!(reference::check(&doc), None, "{src}");
        }
    }
}
