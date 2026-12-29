//! A `<collect>` gathers what is shown, not what a `<setup>` defines
//! (row 170, #3873).

use cells_core::testing::test_utils::load;

#[test]
fn a_collect_leaves_out_what_a_setup_holds() {
    let doc = load(
        r#"<div name="d"><setup><point>(1,2)</point></setup><point>(3,4)</point></div><p name="o"><collect name="c" from="$d" componentType="point"/></p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("o").unwrap()), "(3, 4)");
}

#[test]
fn a_collect_inside_a_setup_still_gathers_what_is_shown() {
    let doc = load(
        r#"<div name="d"><point>(3,4)</point><point>(5,6)</point></div><setup><collect name="c" from="$d" componentType="point"/></setup><p name="o">$c</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("o").unwrap()),
        "(3, 4), (5, 6)"
    );
}
