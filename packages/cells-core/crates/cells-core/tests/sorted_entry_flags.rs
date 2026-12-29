//! A sort's or a shuffle's entry is held as the operand its order puts
//! there is, as the document runs: `$s[1].fixed` and what extends `$s[1]`
//! (INHERITANCE-1.6, LISTS-1.4, #4430, #2982, #3844).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

fn shows(src: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path("t").unwrap())
}

#[test]
fn a_sorted_points_flag_is_its_operands() {
    assert_eq!(
        shows(
            r#"<p><sort name="s"><point fixed>(3,4)</point><point>(1,2)</point></sort> <shuffle name="h"><point fixed>(3,4)</point></shuffle></p>
            <p name="t">$s[1].fixed $s[2].fixed $h[1].fixed</p>"#
        ),
        "false true true"
    );
}

#[test]
fn a_sorted_entrys_flags_follow_its_operand_when_the_order_changes() {
    let mut doc = load(
        r#"<graph decorative><point name="A" fixed>(3,4)</point><point name="B" draggable="false">(1,2)</point></graph>
        <graph decorative><sort name="s">$A $B</sort></graph>
        <p name="t">$s[1].fixed $s[2].fixed $s[1].draggable $s[2].draggable</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "t"), "false true false true");
    set(&mut doc, "B", "x", 5.0);
    assert_eq!(text(&doc, "t"), "true false true false");
}

#[test]
fn a_value_made_from_a_sorted_entry_is_held_as_its_operand() {
    assert_eq!(
        shows(
            r#"<setup><list type="math" name="l"><math fixed fixLocation>1</math><math>2</math></list><sort name="s">$l[1] $l[2]</sort>
            <list type="boolean" name="bl"><boolean fixed>true</boolean><boolean>false</boolean></list><sort name="sb">$bl</sort>
            <math name="a" fixed>1</math><math name="b">0</math><sort name="sm">$a $b</sort></setup>
            <p><math name="e1" extend="$s[1]"/> <math name="e2" extend="$s[2]"/> <boolean name="e3" extend="$sb[2]"/> <boolean name="e4" extend="$sb[1]"/></p>
            <p name="t">$e1.fixed $e2.fixed $e1.fixLocation $e2.fixLocation $e3.fixed $e4.fixed $sm[1].fixed $sm[2].fixed</p>"#
        ),
        "true false true false true false false true"
    );
}

/// A hidden collect among a sort's operands keeps the rest shown.
#[test]
fn a_sort_with_a_collect_among_its_operands_shows() {
    assert_eq!(
        shows(
            r#"<setup><group name="g"><number>1</number></group></setup>
            <p name="t"><sort><collect componentType="number" from="$g"/> <number>3</number></sort></p>"#
        ),
        "1, 3"
    );
}

/// A sort of a list of references to another list's entries (`<sort>$l2
/// </sort>`) gives each entry the fixed of the entry its order puts there,
/// as an extend of it reads (INHERITANCE-1.6, #3844); so does a sort of
/// entries of a list of points.
#[test]
fn a_sort_of_a_list_of_references_has_their_sources_fixed() {
    let doc = load(
        r#"<setup><list type="math" name="l"><math fixed fixLocation>1</math><math>2</math></list><list type="math" name="l2">$l[1] $l[2]</list><sort name="s2">$l2</sort></setup>
        <p><math name="a" extend="$s2[1]"/><math name="b" extend="$s2[2]"/></p>
        <p name="p">$a.fixed $b.fixed $a.fixLocation $b.fixLocation $s2[1].fixed $s2[2].fixed</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "true false true false true false"
    );
    let doc = load(
        r#"<setup><list type="point" name="l"><point fixed>(1,2)</point><point>(3,4)</point></list><sort name="s">$l[1] $l[2]</sort></setup>
        <point name="e" extend="$s[1]"/><p name="p">$s[1].fixed $s[2].fixed $e.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "true false true"
    );
}
