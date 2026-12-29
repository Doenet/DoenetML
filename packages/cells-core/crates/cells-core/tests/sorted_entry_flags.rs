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

/// An entry of a list an author writes that is a reference written there
/// is fixed, and fixed in place, as what the reference names: a point's
/// coordinate, a sequence's entry, an entry of a fixed list, through a list
/// named whole too; a sort of a fixed list of numbers has its fixed
/// (INHERITANCE-1.6, #3844).
#[test]
fn an_entry_that_is_a_reference_is_held_as_what_it_names() {
    let doc = load(
        r#"<setup><graph><point name="P" fixed>(1,2)</point><point name="Q" fixLocation>(3,4)</point></graph><sequence name="seq" from="1" to="3"/><list type="math" name="ml" fixed>a b</list><list type="number" name="nl" fixed>1 2</list><list type="math" name="l">$P.x $Q.y $seq[1] $ml[2] $P.y</list><sort name="s">$nl</sort><list type="math" name="m">x $ml</list></setup>
<p><math name="e1" extend="$l[1]"/> <math name="e2" extend="$l[2]"/> <math name="e3" extend="$l[3]"/> <math name="e4" extend="$l[4]"/> <math name="e5" extend="$l[5]"/> <math name="e6" extend="$s[1]"/> <math name="e7" extend="$s[2]"/> <math name="e8" extend="$m[1]"/> <math name="e9" extend="$m[2]"/> <math name="e10" extend="$m[3]"/></p>
<p name="p">$e1.fixed $e2.fixed $e3.fixed $e4.fixed $e5.fixed $e6.fixed $e7.fixed $e8.fixed $e9.fixed $e10.fixed</p><p name="q">$e1.fixLocation $e2.fixLocation $e3.fixLocation $e4.fixLocation $e5.fixLocation $e6.fixLocation $e7.fixLocation $e8.fixLocation $e9.fixLocation $e10.fixLocation</p>"#,
    )
    .unwrap();
    let shown = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(
        shown("p"),
        "true false true true true true true false true true"
    );
    assert_eq!(
        shown("q"),
        "false true false false false false false false false false"
    );
}
