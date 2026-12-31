//! An entry of a `<collect>` of points or vectors, none in a repeat or a
//! case, is the point it gathers at that place: an `<updateValue>` of
//! another dimension on it is an error at load, and a math input bound to
//! it takes its value, whatever the other entries' dimensions (#4120,
//! #4850, INTERACTION-1.6).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

fn never_acts(doc: &cells_core::Document) -> usize {
    (doc.diagnostics().iter())
        .filter(|d| d.code == "cells-action-never-acts")
        .count()
}

#[test]
fn an_entry_of_a_collect_of_a_graphs_points_keeps_its_dimension() {
    let src = r#"<graph name="g"><point name="P">(1,2)</point><point name="Q">(3,4,5)</point></graph>
        <setup><collect name="l" componentType="point" from="$g"/></setup>
        <mathInput name="i1">$l[1]</mathInput>
        <updateValue name="u1" target="$l[1]" newValue="(9,9)"/>
        <updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>
        <updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>
        <p name="v">$P $Q</p>"#;
    let mut doc = load(src).unwrap();
    // No refusal of `$l[1]` as values of different shapes: the two errors
    // are the two updateValues of another dimension.
    assert!(
        (doc.diagnostics().iter()).all(|d| d.code != "cells-bad-math"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(never_acts(&doc), 2);
    type_into(&mut doc, "i1", "(7,8)");
    assert_eq!(text(&doc, "v"), "(7, 8) (3, 4, 5)");
}

#[test]
fn an_entry_of_a_collect_of_a_list_of_vectors_keeps_its_dimension() {
    let src = r#"<p name="v"><list name="vl" type="vector">(1,2) (3,4,5)</list></p>
        <setup><collect componentType="vector" name="c" from="$vl"/></setup>
        <mathInput name="i1">$c[1]</mathInput>
        <updateValue name="u1" target="$c[1]" newValue="(6,6)"/>
        <updateValue name="u1Three" target="$c[1]" newValue="(6,6,6)"/>
        <updateValue name="u2Two" target="$c[2]" newValue="(6,6)"/>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(never_acts(&doc), 2);
    type_into(&mut doc, "i1", "(1,3)");
    assert_eq!(text(&doc, "v"), "(1, 3), (3, 4, 5)");
}

/// A collected point read as math, and an input bound to it, has every
/// coordinate of the point it copies, not two (#4850).
#[test]
fn a_collected_point_of_three_coordinates_reads_all_three() {
    let src = r#"<graph name="g"><point name="P">(1,2)</point><point name="Q">(3,4,5)</point></graph>
    <setup><collect name="l" componentType="point" from="$g"/></setup>
    <p name="e"><math>$l[1]</math> | <math>$l[2]</math> | <math>2$l[2]</math></p>
    <mathInput name="i2">$l[2]</mathInput><p name="v">$Q</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(text(&doc, "e"), "(1, 2) | (3, 4, 5) | 2 (3, 4, 5)");
    assert_eq!(text(&doc, "i2"), "(3, 4, 5)");
    type_into(&mut doc, "i2", "(6,6,6)");
    assert_eq!(text(&doc, "v"), "(6, 6, 6)");
}
