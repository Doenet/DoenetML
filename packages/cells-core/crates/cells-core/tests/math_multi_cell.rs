//! A reference inside symbolic math that names a value of several cells
//! (ADR 0089): a point's or a vector's coordinates are a tuple in the
//! expression, a list's entries a list, as the current core reads them.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use common::{move_point, set};

/// The text `name` shows, the document loaded without a diagnostic and
/// checked against the reference evaluator.
fn shows(doc: &Document, name: &str) -> String {
    assert_eq!(reference::check(doc), None);
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn loaded(src: &str) -> Document {
    let doc = load(src).unwrap();
    let errors: Vec<_> = doc.diagnostics().iter().map(|d| &d.message).collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
    doc
}

#[test]
fn a_point_is_a_tuple_that_follows_the_point() {
    let mut doc = loaded(
        r#"<point name="P">(1,2)</point>
        <math name="m">$P</math>
        <math name="m2">$P + x</math>
        <math name="m3" simplify>2$P</math>
        <math name="m4">$P.x + $P</math>"#,
    );
    assert_eq!(shows(&doc, "m"), "(1, 2)");
    assert_eq!(shows(&doc, "m2"), "(1, 2) + x");
    assert_eq!(shows(&doc, "m3"), "(2, 4)");
    assert_eq!(shows(&doc, "m4"), "1 + (1, 2)");
    move_point(&mut doc, "P", 3.0, -4.0);
    assert_eq!(shows(&doc, "m"), "(3, -4)");
    assert_eq!(shows(&doc, "m3"), "(6, -8)");
}

#[test]
fn a_vector_and_a_tuple_are_tuples() {
    let doc = loaded(
        r#"<vector name="v">(1,2)</vector><math name="m">2$v</math>
        <math name="t">(1,2,3)</math><math name="mt">$t</math>"#,
    );
    assert_eq!(shows(&doc, "m"), "2 (1, 2)");
    // A tuple's entries, not the cells past them.
    assert_eq!(shows(&doc, "mt"), "(1, 2, 3)");
}

#[test]
fn a_list_is_a_list_of_its_entries() {
    let mut doc = loaded(
        r#"<numberInput name="a" value="1"><label>a</label></numberInput>
        <list type="number" name="nl">$a 2.5 3</list>
        <math name="m">$nl</math>
        <math name="m2">$nl + 1</math>
        <list name="ml">x y+1 (a,b)</list>
        <math name="mm">$ml + 1</math>
        <sequence name="s" to="4"/>
        <math name="ms">$s</math>
        <list type="point" name="pl">(1,2) (3,4)</list>
        <math name="mp">$pl</math>
        <math name="mp2">$pl[2]</math>"#,
    );
    assert_eq!(shows(&doc, "m"), "1, 2.5, 3");
    assert_eq!(shows(&doc, "m2"), "(1, 2.5, 3) + 1");
    assert_eq!(shows(&doc, "mm"), "(x, y + 1, (a, b)) + 1");
    assert_eq!(shows(&doc, "ms"), "1, 2, 3, 4");
    // A point list's entries are tuples, and an entry is one.
    assert_eq!(shows(&doc, "mp"), "(1, 2), (3, 4)");
    assert_eq!(shows(&doc, "mp2"), "(3, 4)");
    set(&mut doc, "a", "value", 7.0);
    assert_eq!(shows(&doc, "m"), "7, 2.5, 3");
}

#[test]
fn a_list_of_one_is_its_value_and_a_list_of_none_the_blank() {
    let doc = loaded(
        r#"<list type="number" name="one">7</list><math name="m">2 $one</math>
        <list type="number" name="none"/><math name="m0">$none</math>
        <math name="m1">$none + 1</math>
        <list name="noneM"/><math name="m2">$noneM + 1</math>"#,
    );
    assert_eq!(shows(&doc, "m"), "14");
    assert_eq!(shows(&doc, "m0"), "＿");
    assert_eq!(shows(&doc, "m1"), "＿ + 1");
    assert_eq!(shows(&doc, "m2"), "＿ + 1");
}

#[test]
fn a_copy_whose_count_only_a_build_knows_is_settled_by_the_build() {
    let doc = loaded(
        r#"<list type="number" name="nl">1 2 3</list><list type="number" name="c" extend="$nl"/>
        <math name="m">$c</math>
        <list type="number" name="one">1</list><list type="number" name="c1" extend="$one"/>
        <math name="m1">$c1 + 1</math>
        <list type="point" name="pl">(1,2)</list><list type="point" name="cp" extend="$pl"/>
        <math name="mp">$cp + 1</math>"#,
    );
    assert_eq!(shows(&doc, "m"), "1, 2, 3");
    // A `<list>` copy's entries are planned from its referent's, so a
    // list of one is its value, a number.
    assert_eq!(shows(&doc, "m1"), "2");
    assert_eq!(shows(&doc, "mp"), "(1, 2) + 1");
}

#[test]
fn a_point_in_each_iteration_and_a_collected_point() {
    let doc = loaded(
        r#"<repeatForSequence name="r" length="2" valueName="v"><point name="P">($v, 1)</point><math name="m">$P + x</math></repeatForSequence>
        <group name="g"><point>(1,2)</point><point>(3,4)</point></group>
        <collect name="c" from="$g" componentType="point"/>
        <math name="mc">$c[2] + x</math>"#,
    );
    assert_eq!(shows(&doc, "r[2].m"), "(2, 1) + x");
    assert_eq!(shows(&doc, "mc"), "(3, 4) + x");
}

#[test]
fn numeric_math_and_text_still_refuse_it() {
    for (src, code) in [
        (
            r#"<point name="P">(1,2)</point><number name="n">$P + 1</number>"#,
            "cells-bad-math",
        ),
        (
            r#"<point name="P">(1,2)</point><point name="Q">($P, 1)</point>"#,
            "cells-arity-mismatch",
        ),
        (
            r#"<list type="text" name="tl">a b</list><math name="m">$tl</math>"#,
            "cells-unsupported",
        ),
    ] {
        assert_eq!(load_error(src).0, code, "{src}");
    }
}
