//! A list of points named by an index into a repeat, or a shape's points
//! so, is all of its points where a list, an operator or a sort reads it
//! (LISTS-2.4), never its first alone.

mod common;

use cells_core::testing::test_utils::load;

/// What `body` shows, split at `|`, once `$n` is each of `values`; with no
/// error.
fn shows(body: &str, values: &[&str]) -> Vec<Vec<String>> {
    let src = format!(
        r#"<setup><mathInput name="n" prefill="1"/>
        <repeat name="c" for="1 2" valueName="k"><list type="point">($k,2) (3,4) (0,$k)</list></repeat>
        <repeat name="r" for="1 2" valueName="k"><list name="l"><point>($k,2)</point><point>(3,4)</point></list>
        <polygon name="P" vertices="($k,0) (5,0) (0,1)"/></repeat></setup><p name="p">{body}</p>"#
    );
    let mut doc = load(&src).unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{body}: {errors:?}");
    values
        .iter()
        .map(|v| {
            common::type_into(&mut doc, "n", v);
            let text = doc.rendered_text(doc.resolve_path("p").unwrap());
            text.split('|').map(str::to_string).collect()
        })
        .collect()
}

#[test]
fn a_list_of_one_holds_its_points() {
    let got = shows(
        r#"<list>$c[$n]</list>|<list extend="$c[$n]"/>|<list>$r[$n].l (7,8)</list>|<list>(7,8) $c[$n]</list>|<list>$c[2] (7,8)</list>"#,
        &["2", "1", "5"],
    );
    let (two, one) = ("(2, 2), (3, 4), (0, 2)", "(1, 2), (3, 4), (0, 1)");
    let last = format!("{two}, (7, 8)");
    assert_eq!(
        got[0],
        [
            two,
            two,
            "(2, 2), (3, 4), (7, 8)",
            &format!("(7, 8), {two}"),
            &last
        ]
    );
    assert_eq!(
        got[1],
        [
            one,
            one,
            "(1, 2), (3, 4), (7, 8)",
            &format!("(7, 8), {one}"),
            &last
        ]
    );
    assert_eq!(got[2][0], "＿");
}

#[test]
fn a_list_of_a_shapes_points_holds_them() {
    let got = shows(
        r#"<list>$r[$n].P.vertices</list>|<list>$r[2].P.vertices</list>|<count>$r[$n].P.vertices</count>"#,
        &["2", "1"],
    );
    let two = "(2, 0), (5, 0), (0, 1)";
    assert_eq!(got[0], [two, two, "3"]);
    assert_eq!(got[1], ["(1, 0), (5, 0), (0, 1)", two, "3"]);
}

#[test]
fn a_sort_and_a_count_take_each_point() {
    let got = shows(
        r#"<sort sortByProp="x">$c[$n]</sort>|<sort sortByProp="y">$r[$n].P.vertices</sort>|<count>$c[$n]</count>|<count>$r[$n].l</count>"#,
        &["2"],
    );
    assert_eq!(
        got[0],
        ["(0, 2), (2, 2), (3, 4)", "(2, 0), (5, 0), (0, 1)", "3", "2"]
    );
}

#[test]
fn a_list_sorts_by_a_prop_of_its_entries() {
    let got = shows(
        r#"<sort sortByProp="x">$c[2]</sort>|<sort sortByProp="Y">$c[2]</sort>|<sort sortByProp="value"><list type="number">3 1 2</list></sort>|<sortIndices sortByProp="x">$c[2]</sortIndices>"#,
        &["1"],
    );
    assert_eq!(
        got[0],
        [
            "(0, 2), (2, 2), (3, 4)",
            "(2, 2), (0, 2), (3, 4)",
            "1, 2, 3",
            "3, 1, 2"
        ]
    );
}

#[test]
fn an_extend_adds_to_the_one_named() {
    let got = shows(
        r#"<list extend="$c[$n]"> (7,8)</list>|<list extend="$r[$n].l"/>|<list extend="$r[$n].l"><point>(7,8)</point></list>|<list extend="$r[$n].P.vertices"/>"#,
        &["2", "1"],
    );
    assert_eq!(
        got[0],
        [
            "(2, 2), (3, 4), (0, 2), (7, 8)",
            "(2, 2), (3, 4)",
            "(2, 2), (3, 4), (7, 8)",
            "(2, 0), (5, 0), (0, 1)"
        ]
    );
    assert_eq!(got[1][2], "(1, 2), (3, 4), (7, 8)");
}

#[test]
fn a_repeat_over_one_has_an_iteration_for_each_point() {
    let got = shows(
        r#"<repeat for="$c[$n]" valueName="v" indexName="j">$v.x:$j</repeat>|<repeat for="$r[$n].P.vertices" valueName="v">$v</repeat>|<repeat for="$c[2]" valueName="v">$v.y</repeat>"#,
        &["2", "1", "5"],
    );
    assert_eq!(
        got[0],
        ["2:1, 3:2, 0:3", "(2, 0), (5, 0), (0, 1)", "2, 4, 2"]
    );
    assert_eq!(
        got[1],
        ["1:1, 3:2, 0:3", "(1, 0), (5, 0), (0, 1)", "2, 4, 2"]
    );
    // One blank iteration while it names none.
    assert_eq!(got[2][0], "＿:1");
}

/// Lists of different lengths, gathered.
#[test]
fn a_gathered_one_is_as_long_as_it_is() {
    let got = shows(
        r#"<setup><group name="g"><list type="point">(1,2)</list><list type="point">(5,6) (7,8)</list></group><collect name="k" componentType="pointList" from="$g"/></setup><list>$k[$n]</list>|<repeat for="$k[$n]" valueName="v">$v</repeat>"#,
        &["1", "2"],
    );
    assert_eq!(got[0], ["(1, 2)", "(1, 2)"]);
    assert_eq!(got[1], ["(5, 6), (7, 8)", "(5, 6), (7, 8)"]);
}

#[test]
fn a_list_of_maths_sorts_by_value_and_by_number() {
    let got = shows(
        r#"<sort sortByProp="value"><list type="math" name="m">z 5 b 2</list></sort>|<sort sortByProp="number">$m</sort>|<sortIndices sortByProp="number">$m</sortIndices>"#,
        &["1"],
    );
    assert_eq!(got[0], ["2, 5, b, z", "2, 5, z, b", "4, 2, 1, 3"]);
}

/// Where a fixed number of points is read, one is refused, not read as its
/// first point.
#[test]
fn a_shape_made_from_one_is_refused() {
    let doc = load(
        r#"<mathInput name="n" prefill="1"/><repeat name="c" for="1 2" valueName="k"><list type="point">($k,2) (3,4) (0,$k)</list></repeat>
        <graph><polygon name="Q" vertices="$c[$n]"/></graph>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d
            .message
            .contains("a list of points whose length a value gives")),
        "{:?}",
        doc.diagnostics()
    );
}

/// A list by a name every case of a conditional declares is the shown
/// case's, as long as that is.
#[test]
fn a_list_every_case_declares_is_the_shown_ones() {
    let got = shows(
        r#"<setup><conditionalContent name="cc"><case condition="$n=1"><list type="point" name="x">(1,2)</list><list type="math" name="m">z</list><list type="math" name="q">5 6</list><polygon name="P" vertices="(1,2) (3,4) (5,6)"/></case><else><list type="point" name="x">(1,2) (3,4)</list><list type="math" name="m">a b</list><list type="math" name="q">7 8</list><polygon name="P" vertices="(0,0) (1,1)"/></else></conditionalContent></setup>$cc.x|<list>$cc.x (7,8)</list>|<list extend="$cc.x"/>|<repeat for="$cc.x" valueName="v">$v</repeat>|<count>$cc.x</count>|<count>$cc.P.vertices</count>|<repeat for="$cc.m" valueName="v">$v!</repeat>|<repeat for="$cc.m 7" valueName="v">$v!</repeat>|<repeat for="$cc.q" valueName="v">$v!</repeat>"#,
        &["1", "2"],
    );
    let one = "(1, 2)";
    assert_eq!(
        got[0],
        [
            one,
            "(1, 2), (7, 8)",
            one,
            one,
            "1",
            "3",
            "z!",
            "z!, 7!",
            "5!, 6!"
        ]
    );
    let two = "(1, 2), (3, 4)";
    let and = "(1, 2), (3, 4), (7, 8)";
    assert_eq!(
        got[1],
        [
            two,
            and,
            two,
            two,
            "2",
            "2",
            "a!, b!",
            "a!, b!, 7!",
            "7!, 8!"
        ]
    );
}

/// As a shape's vertices it is refused, not read as its first point.
#[test]
fn a_shape_of_one_every_case_declares_is_refused() {
    let doc = load(
        r#"<booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><list type="point" name="x">(1,2)</list></case><else><list type="point" name="x">(1,2) (3,4)</list></else></conditionalContent></setup><graph><polygon name="P" vertices="$cc.x (0,0)"/></graph>"#,
    )
    .unwrap();
    assert!(
        (doc.diagnostics().iter()).any(|d| d.kind == cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
}

/// A list by an index keeps its rounding, and an extend of it its `hide`
/// and `fixed` as well, whichever the index names (REFERENCES-1.5).
#[test]
fn it_keeps_the_settings_of_the_one_named() {
    let src = r#"<setup><mathInput name="i" prefill="1"/><repeatForSequence length="2" name="r" indexName="k"><list name="l" type="math" hide="$k=1" fixed="$k=1" displayDigits="$k+1">1.2345 2</list></repeatForSequence>
        <repeat name="s" for="1 2" valueName="k"><list type="math" displayDigits="$k+1">1.2345 2</list></repeat>
        <group name="g"><list type="math" hide>1 2</list><list type="math">3 4</list></group><collect name="c" componentType="mathList" from="$g"/></setup>
        <p name="p">[<list extend="$r[$i].l" name="e"/>] $e.hidden $e.fixed|[<list extend="$r[$i].l" name="o" hide="false" fixed="false" displayDigits="1"/>] $o.fixed|<list>$s[$i]</list>|[<list extend="$c[$i]"/>]</p>"#;
    let mut doc = load(src).unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(shown(&doc), "[] true true|[1, 2] false|1.2, 2|[]");
    common::type_into(&mut doc, "i", "2");
    assert_eq!(
        shown(&doc),
        "[1.23, 2] false false|[1, 2] false|1.23, 2|[3, 4]"
    );
}

/// So does it take the rest it writes, and one by a literal index does.
#[test]
fn it_is_unordered_and_styled_as_the_one_named() {
    let src = r#"<setup><mathInput name="i" prefill="1"/><repeat name="r" for="1 2"><list name="l" type="math" unordered styleNumber="2">1 2</list></repeat><list name="m" type="math">2 1</list></setup>
        <p name="p"><list extend="$r[$i].l" name="e"/>|$e.unordered $e.styleNumber|<list extend="$r[1].l" name="f"/>|$f.unordered $f.styleNumber|<boolean>$e = $m</boolean> <boolean>$(r[$i].l) = $m</boolean></p>"#;
    let doc = load(src).unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "1, 2|true 2|1, 2|true 2|true true"
    );
}

/// A sort of points whose number a value gives orders as many as there are,
/// a blank one before what is past the end, and a list or a count of that
/// sort has each of them.
#[test]
fn a_sort_of_a_live_number_of_points_has_each() {
    let got = shows(
        r#"<setup><mathInput name="w"/><conditionalContent name="cc"><case condition="$n=1"><list type="point" name="x">($w,2) (4,1)</list></case><case condition="$n=2"><list type="point" name="x">(3,9)</list></case><else><list type="point" name="x">(3,4) (5,0) (1,2)</list></else></conditionalContent><point name="A">(2,3)</point><sort name="s">$cc.x</sort><shuffle name="h">$cc.x</shuffle></setup>$s|<list>$s</list>|<count>$s</count>|<sort sortByComponent="2">$cc.x</sort>|<sort>$cc.x $A</sort>|<sortIndices>$cc.x</sortIndices>|<list extend="$s"/>|<sort sortByComponent="2">$s $A</sort>|<count>$h</count>"#,
        &["1", "2", "3"],
    );
    let s = "(4, 1), (＿, 2)";
    let up = "(4, 1), (＿, 2), (2, 3)";
    let with = "(2, 3), (4, 1), (＿, 2)";
    assert_eq!(got[0], [s, s, "2", s, with, "2, 1", s, up, "2"]);
    let s = "(3, 9)";
    let both = "(2, 3), (3, 9)";
    assert_eq!(got[1], [s, s, "1", s, both, "1", s, both, "1"]);
    let s = "(1, 2), (3, 4), (5, 0)";
    assert_eq!(
        got[2],
        [
            s,
            s,
            "3",
            "(5, 0), (1, 2), (3, 4)",
            "(1, 2), (2, 3), (3, 4), (5, 0)",
            "3, 1, 2",
            s,
            "(5, 0), (1, 2), (2, 3), (3, 4)",
            "3"
        ]
    );
}

/// So has one of as many points whichever the index names, or of a shape's.
#[test]
fn a_list_of_a_sort_has_each_of_its_points() {
    let got = shows(
        r#"<setup><sort name="s">$c[$n]</sort><sort name="u">$r[$n].P.vertices</sort><sort name="v">$r[1].P.vertices</sort></setup><list>$s</list>|<count>$s</count>|<list>$u</list>|<list>$v</list>"#,
        &["2"],
    );
    let v = "(0, 1), (1, 0), (5, 0)";
    let u = "(0, 1), (2, 0), (5, 0)";
    assert_eq!(got[0], ["(0, 2), (2, 2), (3, 4)", "3", u, v]);
}

/// An index into a choice whose cases each hold one list of points is the
/// list's item in the case shown, or a blank past its end (#4584).
#[test]
fn an_index_into_a_choice_of_lists_of_points_follows_the_case() {
    let mut doc = load(
        r#"<mathInput name="i" prefill="1"/><setup><conditionalContent name="de">
        <case condition="$i=1"><list name="l" type="point">(1,2) (3,4)</list></case>
        <else><list type="point">(5,6)</list></else></conditionalContent></setup>
        <p name="p">$de[2].x|$de[2]|$de[1].y|$de[1]</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "3|(3, 4)|2|(1, 2)");
    common::type_into(&mut doc, "i", "2");
    assert_eq!(doc.rendered_text(p), "＿|＿|6|(5, 6)");
}
