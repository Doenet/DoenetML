//! A point, a vector or a sort's row has as many coordinates as what gives
//! them (#3444): a math's `vector`, a tuple something types a longer one
//! in, a point written in a `<sort>` with one, three or four.

use cells_core::testing::test_utils::load;
mod common;
use common::{text, type_into};

fn errors(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .filter(|d| d.code.starts_with("cells-arity"))
        .map(|d| d.code)
        .collect()
}

#[test]
fn a_maths_vector_is_coordinates() {
    let doc = load(
        r#"<setup><math name="v">(1,2)</math><math name="t">(1,2,3)</math></setup>
        <p name="p"><vector extend="$v.vector"/>|<vector>$v.vector</vector>|<point coords="$v.vector"/>|<point extend="$t.vector"/>|<vector displacement="$v.vector"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(1, 2)|(1, 2)|(1, 2)|(1, 2, 3)|(1, 2)");
    assert!(errors(&doc).is_empty());
}

#[test]
fn a_point_follows_a_written_tuple_to_another_size() {
    let mut doc = load(
        r#"<mathInput name="i">$m</mathInput><mathInput name="j">$P</mathInput>
        <p name="p"><math name="m">(1,2)</math>|<point name="P" coords="$m"/>|$P.numDimensions</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(1, 2)|(1, 2)|2");
    type_into(&mut doc, "i", "(4,5,6)");
    assert_eq!(text(&doc, "p"), "(4, 5, 6)|(4, 5, 6)|3");
    type_into(&mut doc, "j", "(7,8,9)");
    assert_eq!(text(&doc, "p"), "(7, 8, 9)|(7, 8, 9)|3");
    // An edit of another dimension than the point's is refused.
    type_into(&mut doc, "j", "(1,2)");
    assert_eq!(text(&doc, "p"), "(7, 8, 9)|(7, 8, 9)|3");
    type_into(&mut doc, "i", "(1,2)");
    assert_eq!(text(&doc, "p"), "(1, 2)|(1, 2)|2");
}

#[test]
fn a_sort_keeps_every_coordinate_of_its_points() {
    let doc = load(
        r#"<p name="a"><sort><point x="x" y="y" z="z"/><point>(1,2)</point></sort></p>
        <p name="b"><sort><point xs="s t u v"/><point>(1,2)</point></sort></p>
        <p name="c"><sort><point>w</point><point>(1,2)</point></sort></p>
        <p name="d"><sort><point>(4,5)</point><point>(1,2)</point></sort></p>"#,
    )
    .unwrap();
    assert!(errors(&doc).is_empty());
    assert_eq!(text(&doc, "a"), "(1, 2), (x, y, z)");
    assert_eq!(text(&doc, "b"), "(1, 2), (s, t, u, v)");
    assert_eq!(text(&doc, "c"), "(1, 2), w");
    assert_eq!(text(&doc, "d"), "(1, 2), (4, 5)");
}

#[test]
fn a_sort_by_dimension_sorts_again() {
    let mut doc = load(
        r#"<mathInput name="i"/><p name="p"><sort sortByProp="numDimensions"><point>(a,b)</point><point>w</point><point x="x" y="y" z="z"/><point coords="$i"/></sort></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "w, \u{ff3f}, (a, b), (x, y, z)");
    type_into(&mut doc, "i", "(3,4,5)");
    assert_eq!(text(&doc, "p"), "w, (a, b), (x, y, z), (3, 4, 5)");
    type_into(&mut doc, "i", "(3,4)");
    assert_eq!(text(&doc, "p"), "w, (a, b), (3, 4), (x, y, z)");
}
