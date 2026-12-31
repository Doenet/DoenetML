//! What a reference to a part of a shape gives: a vertex by an index that
//! names nothing, and a vector's displacement from its own end.
mod common;
use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_point_an_index_names_nothing_for_is_one_blank() {
    let mut doc = load(
        r#"<graph><polygon name="pg" vertices="(2,-3) (3,4) (-3,4)"/><polygon name="b" vertices="(2,-3) ( , ) (-3,4)"/></graph>
        <mathInput name="n"/><p name="t">$pg.vertices[$n]|$b.vertices[$n]|$pg.vertices[2][$n]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "t"), "＿|＿|＿");
    for (n, shows) in [
        ("1", "(2, -3)|(2, -3)|3"),
        ("2", "(3, 4)|(＿, ＿)|4"),
        ("4", "＿|＿|＿"),
    ] {
        type_into(&mut doc, "n", n);
        assert_eq!(text(&doc, "t"), shows, "{n}");
    }
}

#[test]
fn a_displacement_from_the_vectors_own_end_is_no_cycle() {
    for (ends, shows) in [
        (
            r#"displacement="$(v.head)" head="(3,4)""#,
            "(0, 0) (3, 4) (3, 4)",
        ),
        (
            r#"displacement="$(v.tail)" tail="(3,4)""#,
            "(3, 4) (6, 8) (3, 4)",
        ),
    ] {
        let src = format!(
            r#"<graph><vector name="v" {ends}/></graph><p name="t">$v.tail $v.head $v.displacement</p>"#
        );
        assert_eq!(text(&load(&src).unwrap(), "t"), shows, "{ends}");
    }
}

#[test]
fn a_symbol_goes_through_an_index_from_an_input() {
    let mut doc = load(
        r#"<graph><polygon name="pg" vertices="(2,-3) (a,4) (-3,4)"/></graph>
        <mathInput name="n" prefill="2"/><mathInput name="mi" bindValueTo="$pg.vertices[$n].x"/>
        <p name="t">$pg.vertices[$n]|$pg.vertices[$n].x|$pg.vertices[2]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "t"), "(a, 4)|a|(a, 4)");
    let to = req(&doc, "mi", "value", 5.0);
    assert!(doc.request(&[to]).dropped.is_empty());
    assert_eq!(text(&doc, "t"), "(5, 4)|5|(5, 4)");
}
