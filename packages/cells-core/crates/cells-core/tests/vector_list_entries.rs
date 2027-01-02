//! An entry of a list of vectors over a value of its own (one of other
//! than two coordinates, written in it or of vector tags) is drawn from the
//! origin, and its head drags, writing the entry, each keeping its own
//! dimension (#4856, #2989).

mod common;
use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};
use common::*;

fn click(doc: &mut Document, name: &str) {
    let uv = doc.resolve_path(name).unwrap();
    let _ = doc.trigger(uv);
}

fn drag_head(doc: &mut Document, name: &str, to: [f64; 2]) -> usize {
    let cells = [cells(doc, name, "headX")[0], cells(doc, name, "headY")[0]];
    doc.request_points(&[PointRequest { cells, values: to }])
        .dropped
        .len()
}

#[test]
fn the_head_of_an_entry_drags_keeping_its_dimension() {
    let mut doc = load(
        r#"<graph>
          <list type="vector" name="l3">(7,8,9) (1,1) (2)</list>
          <list name="l4"><vector>(7,8,9)</vector><vector>(1,1)</vector><vector>2</vector></list>
        </graph>
        <p name="p">$l3 | $l4</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(7, 8, 9), (1, 1), 2 | (7, 8, 9), (1, 1), 2"
    );
    assert_eq!(drag_head(&mut doc, "l3[2]", [4.0, 5.0]), 0);
    assert_eq!(
        text(&doc, "p"),
        "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (1, 1), 2"
    );
    assert_eq!(drag_head(&mut doc, "l4[2]", [4.0, 5.0]), 0);
    assert_eq!(
        text(&doc, "p"),
        "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (4, 5), 2"
    );
    // A third coordinate is kept; one of one coordinate takes only its x.
    assert_eq!(drag_head(&mut doc, "l3[1]", [4.0, 5.0]), 0);
    assert_eq!(drag_head(&mut doc, "l4[3]", [4.0, 5.0]), 1);
    assert_eq!(
        text(&doc, "p"),
        "(4, 5, 9), (4, 5), 2 | (7, 8, 9), (4, 5), 4"
    );
}

/// The tail of an entry is its own, at the origin: it takes a change from
/// an action or an input, once the list is set as a whole too, and the
/// entry, its displacement, keeps its value (#4850).
#[test]
fn the_tail_of_an_entry_takes_a_change() {
    let mut doc = load(
        r#"<p name="p"><list name="l" type="vector">(1,2) (3,4)</list> | $l[1].tail</p>
        <mathInput name="mi">$l[1].tail</mathInput>
        <updateValue name="t" target="$l[1].tail" newValue="(1,1)"/>
        <updateValue name="u" target="$l" newValue="(5,6) (7,8)"/>"#,
    )
    .unwrap();
    let told: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code)
        .collect();
    assert!(told.is_empty(), "{told:?}");
    assert_eq!(text(&doc, "p"), "(1, 2), (3, 4) | (0, 0)");
    click(&mut doc, "u");
    assert_eq!(text(&doc, "p"), "(5, 6), (7, 8) | (0, 0)");
    click(&mut doc, "t");
    assert_eq!(text(&doc, "p"), "(5, 6), (7, 8) | (1, 1)");
    type_into(&mut doc, "mi", "(2,2)");
    assert_eq!(text(&doc, "p"), "(5, 6), (7, 8) | (2, 2)");
}

/// An extend of an entry that is a vector written in the list extends that
/// vector: its third coordinate's symbol is kept, and it is dragged whole
/// (INTERACTION-1.4, #5415). One after an entry written as text, and one
/// through a list of that list, too.
#[test]
fn an_extend_of_a_written_entry_is_dragged_whole() {
    let t = r#"<vector name="t" tail="(0,0,a)" head="(1,2,pi)"/>"#;
    for (lists, of) in [
        (
            format!(r#"<list name="vl" type="vector">{t}</list>"#),
            "$vl[1]",
        ),
        (
            format!(r#"<list name="vl" type="vector">(3,4,5) {t} (1,1)</list>"#),
            "$vl[2]",
        ),
        (
            format!(
                r#"<list name="vl" type="vector">{t}</list><list name="vm" type="vector">$vl</list>"#
            ),
            "$vm[1]",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<graph>{lists}</graph><graph><vector name="T" extend="{of}"/></graph><p name="p">$t.tail $t.head | $T.tail $T.head</p>"#
        ))
        .unwrap();
        assert_eq!(
            text(&doc, "p"),
            "(0, 0, a) (1, 2, π) | (0, 0, a) (1, 2, π)",
            "{lists}"
        );
        let ends = [("tailX", "tailY"), ("headX", "headY")];
        move_points(&mut doc, "T", &ends, &[(2.0, 2.0), (3.0, 4.0)]);
        assert_eq!(
            text(&doc, "p"),
            "(2, 2, a) (3, 4, π) | (2, 2, a) (3, 4, π)",
            "{lists}"
        );
    }
}

/// The label of an entry written after one of text is its own, as that of
/// an extend of it is (LISTS-1.4, #5312).
#[test]
fn the_label_of_an_entry_after_a_text_one() {
    let doc = load(
        r#"<list name="pl" type="point">(9,9) <point>(1,2)<label>me</label></point> (4,5)</list>
        <graph><point name="A" extend="$pl[2]"/><point name="B" extend="$pl[3]"/></graph>
        <p name="p">$pl[2].label|$pl[3].label|$A.label|$B.label|</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "me||me||");
}

/// A repeat's value over a list of vectors is a vector: it has the entry's
/// tail, head and magnitude, and a change to one goes to the entry
/// (LISTS-2.3, #5307).
#[test]
fn a_repeats_value_is_a_vector() {
    let mut doc = load(
        r#"<list name="vl" type="vector">(3,4) <vector name="v" tail="(1,1)" head="(4,5)"/> (a,b)</list>
        <repeat name="r" for="$vl" valueName="w"><mathInput name="mt" bindValueTo="$w.tail"/><mathInput name="mh" bindValueTo="$w.head"/></repeat>
        <p name="p"><repeat for="$vl" valueName="w">$w.tail $w.head $w.magnitude</repeat></p><p name="q">$vl[1].tail $vl[1].head | $v.tail $v.head</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(0, 0) (3, 4) 5, (1, 1) (4, 5) 5, (0, 0) (a, b) sqrt(a² + b²)"
    );
    assert!(type_into(&mut doc, "r[2].mt", "(4,2)").dropped.is_empty());
    assert_eq!(text(&doc, "q"), "(0, 0) (3, 4) | (4, 2) (4, 5)");
    assert!(type_into(&mut doc, "r[2].mh", "(4,8)").dropped.is_empty());
    assert_eq!(text(&doc, "q"), "(0, 0) (3, 4) | (4, 2) (4, 8)");
    assert_eq!(
        text(&doc, "p"),
        "(0, 0) (3, 4) 5, (4, 2) (4, 8) 6, (0, 0) (a, b) sqrt(a² + b²)"
    );
}

/// A list's constraint puts a point written in it elsewhere: its entry, by
/// an index or extended, is there, and the point keeps its own coordinates
/// (point.constraints, #5332). A list's style is its entries' (LISTS-1.5).
#[test]
fn an_entry_is_where_the_lists_constraint_puts_it() {
    let mut doc = load(
        r#"<graph><list name="pl" type="point"><constrainToGrid/><point name="A">(4.6,2.1)</point> (1.2,3.3)</list></graph>
        <graph><point name="E" extend="$pl[1]"/></graph><p name="p">$pl | $pl[1] $pl[1].x | $E | $A</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(5, 2), (1, 3) | (5, 2) 5 | (5, 2) | (4.6, 2.1)"
    );
    move_point(&mut doc, "E", 6.9, -0.6);
    assert_eq!(
        text(&doc, "p"),
        "(7, -1), (1, 3) | (7, -1) 7 | (7, -1) | (7, -1)"
    );
    let doc = load(
        r#"<list name="l" type="point" styleNumber="2"><point>(3,4)</point></list>
        <graph><point name="E" extend="$l[1]"/></graph><p name="p">$E.styleNumber</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2");
}

/// The end of a vector computed from the other and a displacement with a
/// symbol keeps both as math, as does its displacement and its length
/// (#5322).
#[test]
fn an_end_computed_with_a_symbol_is_math() {
    let doc = load(
        r#"<graph><vector name="v" head="(1,2,pi)" displacement="(1,1,a)"/><vector name="w" tail="(0,a)" head="(1,pi)"/></graph>
        <p name="p">$v.tail | $w.displacement $w.magnitude</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(0, 1, -a + π) | (1, -a + π) sqrt(1 + (-a + π)²)"
    );
}

/// A vector written transposed has its coordinates, which a change writes,
/// still transposed (LISTS-1.3, #5155).
#[test]
fn a_transposed_vector_has_coordinates() {
    let mut doc = load(
        r#"<mathInput name="i" prefill="(1,2)^T"/><mathInput name="x">$i.x</mathInput>
        <p name="p">$i $i.x $i.y $i.numDimensions | $i.list</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(1, 2)^T 1 2 2 | 1, 2");
    type_into(&mut doc, "x", "7");
    assert_eq!(text(&doc, "p"), "(7, 2)^T 7 2 2 | 7, 2");
}

/// `constraintUsed` of a list's entry says whether the list's constraint,
/// or its point's own, applied to it, through a reference, an extend and a
/// list the list is written in (point.constraints, #5309).
#[test]
fn an_entry_says_whether_a_constraint_applied_to_it() {
    let doc = load(
        r#"<graph><circle name="k"/><list name="near" type="point">(1.2,0) (5,5)<attractTo threshold="0.5">$k</attractTo></list></graph>
        <list name="own" type="point">(1,2) <point>(1.2,3.7)<constrainToGrid/></point></list>
        <list name="all" type="point">(1.2,2.7) <point>(8.1,4)</point><constrainToGrid/></list>
        <point name="Q">(1.3,2)<constrainToGrid/></point><list name="r" type="point">$Q</list>
        <list name="e" extend="$all"/><list name="n" type="point">$all</list>
        <p name="p">$near[1].constraintUsed $near[2].constraintUsed | $own[1].constraintUsed $own[2].constraintUsed | $all[1].constraintUsed $all[2].constraintUsed | $r[1].constraintUsed $e[1].constraintUsed $n[1].constraintUsed</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "true false | false true | true true | true true true"
    );
}

/// References to functions in a curve are its functions, not their product
/// (#5417): two make a parametrized curve, beside a `<function>` too.
#[test]
fn two_references_to_functions_are_a_parametrized_curve() {
    let doc = load(
        r#"<setup><function name="f">x^2-3</function><function name="g">x+1</function></setup>
        <graph><curve name="a">$f $g</curve><curve name="b">$f<function>x+1</function></curve><curve name="c">$f</curve>
        <curve name="d"><function>$f $g</function></curve>
        <point name="P">(1,3.1)<constrainTo>$a</constrainTo></point></graph>
        <p name="p">$a.curveType $b.curveType $c.curveType $d.curveType</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "parameterization parameterization function function"
    );
}

/// A control vector of a curve is written as any vector of a list is: a
/// sum, a multiple, a formula in a coordinate, a list of them (#5260). A
/// change to one follows what it is of.
#[test]
fn a_control_vector_is_written_as_any_vector() {
    let mut doc = load(
        r#"<graph><point name="P">(2,1)</point>
          <curve name="a" through="(1,2) (3,4)"><bezierControls>2(2,-3)+(3,4) 3$P</bezierControls></curve>
          <curve name="b" through="(1,2) (3,4)"><bezierControls><controlVectors>(1+1,3)</controlVectors><controlVectors>(-$P.x,1)</controlVectors></bezierControls></curve>
          <list name="l" type="point">(7,8) (9,1)</list><curve name="c" through="(1,2) (3,4)"><bezierControls>$l</bezierControls></curve>
        </graph>
        <p name="p">$a.controlVectors[1][1] $a.controlVectors[2][1] | $b.controlVectors[1][1] $b.controlVectors[2][1] | $c.controlVectors</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(7, -2) (6, 3) | (2, 3) (-2, 1) | (7, 8), (-7, -8), (9, 1), (-9, -1)"
    );
    move_point(&mut doc, "P", 5.0, 5.0);
    assert_eq!(
        text(&doc, "p"),
        "(7, -2) (15, 15) | (2, 3) (-5, 1) | (7, 8), (-7, -8), (9, 1), (-9, -1)"
    );
}

/// A copy of a pair is one in a sum of vectors, as the pair is, and brackets
/// that don't balance leave the vectors that do (LISTS-1.6).
#[test]
fn a_control_vector_of_a_copy_or_beside_an_open_bracket() {
    let doc = load(
        r#"<math name="m">(-3,2)</math><math name="k" copy="$m" fixed/><graph><point name="P">(2,1)</point>
          <curve name="a" through="(1,2) (3,4)"><bezierControls>$P+2$k $m</bezierControls></curve>
          <polygon name="g" vertices="$P+2$k $m $P"/>
          <curve name="b" through="(1,2) (3,4)"><bezierControls>(1,1) (2, 2</bezierControls></curve>
        </graph>
        <p name="p">$a.controlVectors | $g.vertices | $b.controlVectors[1][1]</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(-4, 5), (4, -5), (-3, 2), (3, -2) | (-4, 5), (-3, 2), (2, 1) | (1, 1)"
    );
}

/// What a constraint of a list of points holds is the constraint's, and no
/// entry of the list (#5314): it is a component of its own, which moves.
#[test]
fn a_list_of_points_attracts_to_a_point_written_in_it() {
    let mut doc = load(
        r#"<graph><list name="pl" type="point"><attractTo threshold="2"><point name="A">(5,5)</point></attractTo>(5.5,5) (1,1)</list>
          <list name="pc" type="point">(5.5,4) (1,1)<constrainTo><line through="(0,0) (1,1)"/></constrainTo></list></graph>
        <p name="p">$pl | $pl.numItems | $A | $pc</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(5, 5), (1, 1) | 2 | (5, 5) | (4.75, 4.75), (1, 1)"
    );
    move_point(&mut doc, "A", 5.2, 5.1);
    assert_eq!(
        text(&doc, "p"),
        "(5.2, 5.1), (1, 1) | 2 | (5.2, 5.1) | (4.75, 4.75), (1, 1)"
    );
}

/// A literal index past the coordinates a point-valued property has, where
/// the DoenetML fixes how many, is an error at it (DIAGNOSTICS-2.7, #5333);
/// where a reader may give a third, or it is there, it isn't.
#[test]
fn an_index_past_a_heads_or_a_centers_coordinates_is_an_error() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="(1,2)"/><setup><vector name="v" head="(1,2)"/><vector name="s" head="(1,2,3)"/><vector name="w" head="$mi"/></setup><graph><circle name="c"/><ray name="r" through="(1,2)" endpoint="(3,4)"/><ray name="far" through="(1,2,5)" endpoint="(3,4,6)"/></graph>
        <p name="p">$v.head[3] $v.tail[3] $v.head.z $c.center[3] $r.endpoint[3] $s.head[4]</p><p name="q">$s.head[3] $far.endpoint[3] $w.head[3]</p>"#,
    )
    .unwrap();
    let past: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-no-entry")
        .map(|d| d.message.split('\'').nth(1).unwrap_or_default().to_string())
        .collect();
    assert_eq!(
        past,
        [
            "$v.head[3]",
            "$v.tail[3]",
            "$c.center[3]",
            "$r.endpoint[3]",
            "$s.head[4]"
        ]
    );
    assert_eq!(text(&doc, "q"), "3 6 ＿");
    type_into(&mut doc, "mi", "(1,2,8)");
    assert_eq!(text(&doc, "q"), "3 6 8");
}

/// A point or a vector of a math, or of coords, that is one number has one
/// dimension (#2989).
#[test]
fn a_point_of_coords_of_one_value_has_one_dimension() {
    let doc = load(
        r#"<setup><coords name="c">5</coords><math name="m">2*3</math><point name="P">$c</point><point name="Q" coords="$m"/></setup>
        <p name="p">$P $P.numDimensions $P.x $P.xs | $Q $Q.numDimensions | <vector>$c</vector></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "5 1 5 5 | 6 1 | 5");
}

/// An iterate of a function of two variables is the tuple it holds, wherever
/// a math is: a point or a vector at its entries (#4287).
#[test]
fn a_point_or_a_vector_is_made_from_an_iterate() {
    let doc = load(
        r#"<setup><function name="f" variables="u v">(v, u+v)</function><functionIterates name="fi" function="$f" initialValue="(1,1)" numIterates="2"/><function name="g">x+1</function><functionIterates name="gi" function="$g" initialValue="1" numIterates="2"/></setup>
        <graph><point name="P">$fi[2]</point><point name="Q" extend="$fi[1]"/><point name="C" copy="$fi[1]"/><vector name="V" extend="$fi[2]"/></graph>
        <p name="p">$P $Q $Q.numDimensions $C $V | <math extend="$fi[1]"/> <text extend="$fi[1]"/> <number extend="$gi[1]"/></p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(2, 3) (1, 2) 2 (1, 2) (2, 3) | (1, 2) (1, 2) 2"
    );
    assert!(doc.diagnostics().iter().all(|d| d.code == "doenet-a0001"));
}
