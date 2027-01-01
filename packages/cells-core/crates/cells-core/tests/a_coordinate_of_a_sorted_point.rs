//! A coordinate of an entry of a sort or a shuffle of points, of two
//! coordinates or of three (LISTS-2.3, #3444); and a list made from a
//! conditional that always shows one value (#4457).

mod common;

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

#[test]
fn a_coordinate_after_an_index_is_read_of_points_of_two_and_of_three() {
    let doc = load(
        r#"<setup><sort name="s"><point>(4,5,6)</point><point>(1,2,3)</point></sort>
        <shuffle name="t"><point>(4,5,6)</point><point>(4,5,6)</point></shuffle>
        <sort name="u"><point>(4,5)</point><point>(1,2)</point></sort></setup>
        <p name="p">$s[1].x|$s[2].z|$t[1].z|$u[1].x|$u[2].y|<number>$s[2].x+1</number></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1|6|6|1|5|5");
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error);
    assert_eq!(errors.count(), 0);
}

#[test]
fn a_list_made_from_a_conditional_holds_what_it_shows() {
    let mut doc = load(
        r#"<mathInput name="i" prefill="0"/><setup><conditionalContent name="c">
        <case condition="$i=1"><math>x</math></case><else><math>y</math></else></conditionalContent></setup>
        <p name="p">[<list name="l" extend="$c"/>] $l.numItems</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "[y] 1");
    common::type_into(&mut doc, "i", "1");
    assert_eq!(doc.rendered_text(p), "[x] 1");
}
