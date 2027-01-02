//! Values with entries inside a math (ADR 0041, decision 8): a list,
//! tuple, vector, interval, set or matrix is one math cell, its head kept,
//! and two compare by the JavaScript core's lattice.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::text;
use common::{set, type_into};

fn truth(doc: &Document, name: &str) -> bool {
    doc.value(name, "value") == Some(1.0)
}

fn loads(src: &str) -> Document {
    let doc = load(src).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            // A position read from an input is an info at load
            // (DIAGNOSTICS-2.9).
            .all(|d| d.code.starts_with("doenet-a") || d.code == "cells-position-from-input"),
        "{:?}",
        doc.diagnostics()
    );
    doc
}

#[test]
fn a_math_keeps_its_head() {
    let doc = loads(
        r#"<math name="s">{1, 2}</math>
           <math name="i">[1, 2)</math>
           <math name="j">(x, 3]</math>
           <math name="v">⟨1, 2⟩</math>
           <math name="a">[x, y]</math>"#,
    );
    assert_eq!(text(&doc, "s"), "{1, 2}");
    assert_eq!(text(&doc, "i"), "[1, 2)");
    assert_eq!(text(&doc, "j"), "(x, 3]");
    assert_eq!(text(&doc, "v"), "⟨1, 2⟩");
    assert_eq!(text(&doc, "a"), "[x, y]");
}

/// A value with entries over references is a template: it follows them.
#[test]
fn entries_follow_their_references() {
    let mut doc = loads(
        r#"<numberInput name="a" value="3"/><mathInput name="mi" prefill="y"/>
           <math name="s">{x, $a}</math>
           <math name="i">[$a, $mi)</math>
           <math name="t">$mi + (1, 2)</math>"#,
    );
    assert_eq!(text(&doc, "s"), "{x, 3}");
    assert_eq!(text(&doc, "i"), "[3, y)");
    set(&mut doc, "a", "value", 5.0);
    type_into(&mut doc, "mi", "(a, b)");
    assert_eq!(text(&doc, "s"), "{x, 5}");
    assert_eq!(text(&doc, "i"), "[5, (a, b))");
    assert_eq!(text(&doc, "t"), "(a, b) + (1, 2)");
    assert_eq!(reference::check(&doc), None);
}

/// The lattice: a vector equals a tuple of the same entries; a list does
/// not equal a tuple; an interval compares by its ends and closedness; a
/// set is unordered and counts each entry once, and is no lone value; a
/// tuple is no array.
#[test]
fn values_with_entries_compare_by_the_lattice() {
    let cases = [
        ("{1, 2} = {2, 1, 1}", true),
        ("{1, 2} = {1, 3}", false),
        ("(1, 2) = (1, 2)", true),
        ("(1, 2) = (2, 1)", false),
        ("(1, 2) = [1, 2]", false),
        ("⟨1, 2⟩ = (1, 2)", true),
        ("⟨1, 2⟩ = [1, 2]", false),
        ("(1, 2] = (1, 2]", true),
        ("(1, 2] = [1, 2]", false),
        ("[1, 2) = [1, 2)", true),
        ("[x, 2) = [x, 2)", true),
        ("(x+x, y) = (2x, y)", true),
        ("{x, y} = {y, x}", true),
        // A lone value never matches a set (ANSWERS-1.6).
        ("{1} = 1", false),
        ("{1} = {1}", true),
        ("(1) = 1", true),
        ("(1, 2) + (3, 4) = (4, 6)", true),
    ];
    for (k, (cond, want)) in cases.iter().enumerate() {
        let doc = loads(&format!(r#"<boolean name="b{k}">{cond}</boolean>"#));
        assert_eq!(truth(&doc, &format!("b{k}")), *want, "{cond}");
    }
}

/// A math is one value (LISTS-1.7): one written as several, separated by commas
/// outside brackets, is `doenet-e0098`, not a list told apart from a tuple.
#[test]
fn a_math_is_no_list() {
    for src in [
        r#"<math name="l">1, 2</math>"#,
        r#"<math name="w">x, 2</math>"#,
    ] {
        let (code, _) = cells_core::testing::test_utils::load_error(src);
        assert_eq!(code, "doenet-e0098", "{src}");
    }
    let doc = loads(r#"<math name="t">(1, 2, 3)</math><boolean name="b">$t = (1, 2, 3)</boolean>"#);
    assert!(truth(&doc, "b"));
}

/// An answer compares a response with entries by the lattice: a set in
/// any order, an interval only with its closedness.
#[test]
fn an_answer_compares_by_the_lattice() {
    let mut doc = loads(
        r#"<answer name="s"><mathInput name="ms"/><award><math>{1, x}</math></award></answer>
           <answer name="i"><mathInput name="mi"/><award><math>(0, 1]</math></award></answer>"#,
    );
    let submit = |doc: &mut Document, a: &str| {
        let a = doc.resolve_path(a).unwrap();
        doc.submit(a);
    };
    type_into(&mut doc, "ms", "{x, 1}");
    submit(&mut doc, "s");
    assert_eq!(doc.value("s", "credit"), Some(1.0));
    type_into(&mut doc, "ms", "(x, 1)");
    submit(&mut doc, "s");
    assert_eq!(doc.value("s", "credit"), Some(0.0));
    type_into(&mut doc, "mi", "(0, 1]");
    submit(&mut doc, "i");
    assert_eq!(doc.value("i", "credit"), Some(1.0));
    type_into(&mut doc, "mi", "[0, 1]");
    submit(&mut doc, "i");
    assert_eq!(doc.value("i", "credit"), Some(0.0));
}

/// The expression a component's first cell holds, as the JavaScript math
/// tree.
fn ast(doc: &Document, name: &str) -> String {
    doc.math_ast(doc.comp_cells(doc.resolve_path(name).unwrap())[0])
}

/// `createVectors` and `createIntervals` normalize what the math holds,
/// written or referenced, before the rest of its post (JavaScript's
/// `normalizeMathExpression`).
#[test]
fn create_vectors_and_intervals_normalize_the_value() {
    // One value, a set, holding each kind of tuple (LISTS-1.7: a math is one
    // value, so the shapes are in braces, not a list).
    let src = "{(1,2,3),(4,5),[6,7],(8,9],[10,11)}";
    let mut doc = loads(&format!(
        r#"<math name="m1">{src}</math>
           <math name="m2" createVectors>{src}</math>
           <math name="m3" createIntervals>{src}</math>
           <math name="m4" createVectors createIntervals>{src}</math>
           <mathInput name="mi" prefill="(a,b)"/>
           <math name="v" createVectors>$mi</math>
           <math name="i" createIntervals>$mi</math>"#
    ));
    assert_eq!(
        ast(&doc, "m1"),
        r#"["set",["tuple",1,2,3],["tuple",4,5],["array",6,7],["interval",["tuple",8,9],["tuple",false,true]],["interval",["tuple",10,11],["tuple",true,false]]]"#
    );
    assert_eq!(
        ast(&doc, "m2"),
        r#"["set",["vector",1,2,3],["vector",4,5],["array",6,7],["interval",["tuple",8,9],["tuple",false,true]],["interval",["tuple",10,11],["tuple",true,false]]]"#
    );
    assert_eq!(
        ast(&doc, "m3"),
        r#"["set",["tuple",1,2,3],["interval",["tuple",4,5],["tuple",false,false]],["interval",["tuple",6,7],["tuple",true,true]],["interval",["tuple",8,9],["tuple",false,true]],["interval",["tuple",10,11],["tuple",true,false]]]"#
    );
    assert_eq!(
        ast(&doc, "m4"),
        r#"["set",["vector",1,2,3],["vector",4,5],["interval",["tuple",6,7],["tuple",true,true]],["interval",["tuple",8,9],["tuple",false,true]],["interval",["tuple",10,11],["tuple",true,false]]]"#
    );
    assert_eq!(ast(&doc, "v"), r#"["vector","a","b"]"#);
    assert_eq!(
        ast(&doc, "i"),
        r#"["interval",["tuple","a","b"],["tuple",false,false]]"#
    );
    type_into(&mut doc, "mi", "[c,d]");
    assert_eq!(ast(&doc, "v"), r#"["array","c","d"]"#);
    assert_eq!(
        ast(&doc, "i"),
        r#"["interval",["tuple","c","d"],["tuple",true,true]]"#
    );
}

/// `<interval>` is a math with `createIntervals` on, its text one
/// expression even when it is `(a, b)`.
#[test]
fn an_interval_is_a_math_of_intervals() {
    let mut doc = loads(
        r#"<interval name="o">(1, 2)</interval>
           <interval name="c">[1, 2]</interval>
           <numberInput name="a" value="0"/>
           <interval name="r">($a, 3]</interval>
           <boolean name="b1">$o = (1, 2)</boolean>
           <boolean name="b2">$c = [1, 2]</boolean>
           <boolean name="b3">$o = $c</boolean>
           <interval name="m" extend="$r"/>"#,
    );
    assert_eq!(
        ast(&doc, "o"),
        r#"["interval",["tuple",1,2],["tuple",false,false]]"#
    );
    assert_eq!(
        ast(&doc, "c"),
        r#"["interval",["tuple",1,2],["tuple",true,true]]"#
    );
    assert_eq!(text(&doc, "r"), "(0, 3]");
    assert!(truth(&doc, "b1"));
    assert!(truth(&doc, "b2"));
    assert!(!truth(&doc, "b3"));
    set(&mut doc, "a", "value", -1.0);
    assert_eq!(text(&doc, "r"), "(-1, 3]");
    assert_eq!(text(&doc, "m"), "(-1, 3]");
    assert_eq!(reference::check(&doc), None);
}

/// `<list type="interval">` (ADR 0041, step 2): a math list whose pairs are
/// intervals, written in text, by reference or as children.
#[test]
fn an_interval_list_holds_intervals() {
    let doc = loads(
        r#"<interval name="i">[0, 1)</interval>
           <p name="p"><list type="interval" name="l">(1, 2) [3, 4] $i <interval>(5, 6]</interval></list></p>"#,
    );
    assert_eq!(text(&doc, "p"), "(1, 2), [3, 4], [0, 1), (5, 6]");
    assert_eq!(doc.value("l", "numComponents"), Some(4.0));
    let l = doc.resolve_path("l").unwrap();
    // The list's entries follow its table's props.
    let n_table = doc.component_type(l).prop_defs().len();
    let entry = |k: usize| doc.math_ast(doc.comp_cells(l)[n_table + k - 1]);
    assert_eq!(
        entry(1),
        r#"["interval",["tuple",1,2],["tuple",false,false]]"#
    );
    assert_eq!(
        entry(2),
        r#"["interval",["tuple",3,4],["tuple",true,true]]"#
    );
}

/// `unordered` written as a value (`unordered="$b"`) follows it: the math's
/// `unordered` prop, an extend's own, and a comparison with the math alone
/// on a side, or a math that holds one reference to it, which is planned
/// both ways and chooses by the value where it runs (ADR 0041, decision 7,
/// amended).
#[test]
fn unordered_written_as_a_value_follows_it() {
    let mut doc = loads(
        r#"<booleanInput name="b1" prefill="true"/><booleanInput name="b2"/>
           <math name="m1" unordered="$b1">(2,3)</math><math name="m2" extend="$m1" unordered="$b2"/>
           <booleanInput name="b"/><math name="d" unordered="$b">(2,3)</math><math name="e">$d</math>
           <boolean name="eq">$d = (3,2)</boolean><boolean name="ne">$d != (3,2)</boolean>
           <boolean name="through">$e = (3,2)</boolean>"#,
    );
    let flags = |doc: &Document| (doc.value("m1", "unordered"), doc.value("m2", "unordered"));
    assert_eq!(flags(&doc), (Some(1.0), Some(0.0)));
    assert!(!truth(&doc, "eq") && truth(&doc, "ne") && !truth(&doc, "through"));
    set(&mut doc, "b", "value", 1.0);
    assert!(truth(&doc, "eq") && !truth(&doc, "ne") && truth(&doc, "through"));
    set(&mut doc, "b1", "value", 0.0);
    set(&mut doc, "b2", "value", 1.0);
    assert_eq!(flags(&doc), (Some(0.0), Some(1.0)));
    set(&mut doc, "b", "value", 0.0);
    assert!(!truth(&doc, "eq") && truth(&doc, "ne"));
}

/// A point whose content is one math known only as it runs (a math
/// input's) takes its coordinates from the math's entries, and a drag
/// writes both into it (#3444).
#[test]
fn a_point_over_a_math_input_drags_into_it() {
    let mut doc = loads(
        r#"<mathInput name="mi" prefill="(1,2)"><label>m</label></mathInput>
           <graph><point name="Q">$mi</point></graph><p name="p">$mi</p>"#,
    );
    assert_eq!(
        (doc.value("Q", "x"), doc.value("Q", "y")),
        (Some(1.0), Some(2.0))
    );
    let cells = [doc.cell("Q", "x").unwrap(), doc.cell("Q", "y").unwrap()];
    let out = doc.request_points(&[cells_core::PointRequest {
        cells,
        values: [3.0, 4.0],
    }]);
    assert!(out.dropped.is_empty(), "{:?}", out.dropped);
    assert_eq!(
        (doc.value("Q", "x"), doc.value("Q", "y")),
        (Some(3.0), Some(4.0))
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "(3, 4)");
}

/// A point over a list entry an input chooses (`$ml[$i]`) is dragged by
/// both coordinates into that entry: the math is resolved once for both
/// (#3444).
#[test]
fn a_point_over_a_chosen_list_entry_drags_into_it() {
    let mut doc = load(
        r#"<list name="ml" type="math">(1,2) (4,5)</list><mathInput name="i" prefill="2"><label>i</label></mathInput>
           <graph><point name="R">$ml[$i]</point></graph><p name="q">$ml</p>"#,
    )
    .unwrap();
    assert_eq!(
        (doc.value("R", "x"), doc.value("R", "y")),
        (Some(4.0), Some(5.0))
    );
    let cells = [doc.cell("R", "x").unwrap(), doc.cell("R", "y").unwrap()];
    let out = doc.request_points(&[cells_core::PointRequest {
        cells,
        values: [3.0, 4.0],
    }]);
    assert!(out.dropped.is_empty(), "{:?}", out.dropped);
    assert_eq!(
        doc.rendered_text(doc.resolve_path("q").unwrap()),
        "(1, 2), (3, 4)"
    );
}

/// A point or a vector made from a vertex of a shape in space has its third
/// coordinate, whether three is written or a value's; a vector whose ends
/// have different counts has no value while they do (#2989, ADR 0137).
#[test]
fn a_point_or_a_vector_of_a_vertex_in_space_has_its_third_coordinate() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="(1,2,3)"><label>n</label></mathInput>
        <math name="m">$n</math>
        <graph decorative><polygon name="s" vertices="(1,2,3) (4,6,3) (7,8,9)"/>
        <polygon name="w" vertices="$m (4,6)"/>
        <point name="P">$s.vertices[2]</point><point name="Q" extend="$s.vertices[2]"/>
        <point name="C" copy="$s.vertices[2]"/><point name="D" copy="$w.vertices[1]"/>
        <vector name="u" head="$s.vertices[2]"/>
        <vector name="v" tail="$s.vertices[1]" head="$s.vertices[2]"/>
        <vector name="x" tail="(1,1)" head="$w.vertices[1]"/></graph>
        <p name="p">$P|$P.z|$Q|$C|$C.numDimensions</p><p name="q">$u|$v|$v.tail|$v.magnitude</p>
        <p name="r">$D|$x|$x.numDimensions</p>"#,
    )
    .unwrap();
    // Positions read from the input are infos at load (DIAGNOSTICS-2.9).
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code == "cells-position-from-input"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "(4, 6, 3)|3|(4, 6, 3)|(4, 6, 3)|3");
    assert_eq!(common::text(&doc, "q"), "(4, 6, 3)|(3, 4, 0)|(1, 2, 3)|5");
    assert_eq!(common::text(&doc, "r"), "(1, 2, 3)|＿|＿");
    common::type_into(&mut doc, "n", "(5,6)");
    assert_eq!(common::text(&doc, "r"), "(1, 2, 3)|(4, 5)|2");
}

/// A point, a vector or a circle made from a math that is a triple, written
/// so or a value's, has its coordinates, and writes them back (#2989).
#[test]
fn a_point_a_vector_or_a_circle_of_a_triple_has_its_coordinates() {
    let mut doc = load(
        r#"<math name="m">(1,2,3)</math><mathInput name="i" prefill="(1,2,3)"><label>i</label></mathInput>
        <math name="k">$i</math>
        <graph decorative><point name="P" extend="$m"/><vector name="v">$m</vector>
        <vector name="w" displacement="$m"/><vector name="u" extend="$m"/><circle name="c" center="$m"/>
        <vector name="x">$k</vector><vector name="y" displacement="$k"/><point name="Q" extend="$k"/></graph>
        <mathInput name="b" bindValueTo="$v.x"><label>b</label></mathInput>
        <p name="p">$P|$v|$w|$u|$c.center</p><p name="q">$x|$y|$Q</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            // A position read from the input is an info at load
            // (DIAGNOSTICS-2.9).
            .all(|d| d.code == "cells-dropped-coordinate" || d.code == "cells-position-from-input"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(
        common::text(&doc, "p"),
        "(1, 2, 3)|(1, 2, 3)|(1, 2, 3)|(1, 2, 3)|(1, 2)"
    );
    assert_eq!(common::text(&doc, "q"), "(1, 2, 3)|(1, 2, 3)|(1, 2, 3)");
    common::set(&mut doc, "b", "value", 8.0);
    assert_eq!(
        common::text(&doc, "p"),
        "(8, 2, 3)|(8, 2, 3)|(8, 2, 3)|(8, 2, 3)|(8, 2)"
    );
    common::type_into(&mut doc, "i", "(5,6)");
    assert_eq!(common::text(&doc, "q"), "(5, 6)|(5, 6)|(5, 6)");
}

/// A copy of a math as a point or a vector has its coordinates, two or three,
/// and is moved on its own (#2989), where the math's content holds no
/// reference; one that holds one follows it, and writes to it, as written
/// content does (COPIES-1.1, COPIES-1.6, #4957).
#[test]
fn a_copy_of_a_math_as_a_point_or_a_vector_has_its_coordinates() {
    let ml = r#"<math name="m">(1,2,3)</math><math name="t">(1,2)</math>
        <mathInput name="i" prefill="(1,2,3)"><label>i</label></mathInput><math name="k">$i</math>
        <graph decorative><point name="A" copy="$m"/><point name="B" copy="$t"/><point name="C" copy="$k"/>
        <vector name="D" copy="$m"/><vector name="E" copy="$t"/><point name="F" copy="$t" x="9"/>
        <point name="G" copy="$i"/><point name="H" copy="$m" z="7"/></graph>
        <p name="p">$A|$B|$C|$D|$E|$F|$G|$H</p><p name="q">$m|$t|$k</p>"#;
    let mut doc = load(ml).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let made = "(1, 2, 3)|(1, 2)|(1, 2, 3)|(1, 2, 3)|(1, 2)|(9, 2)|(1, 2, 3)|(1, 2, 7)";
    assert_eq!(common::text(&doc, "p"), made);
    common::type_into(&mut doc, "i", "(5,6)");
    let typed = "(1, 2, 3)|(1, 2)|(5, 6)|(1, 2, 3)|(1, 2)|(9, 2)|(1, 2, 3)|(1, 2, 7)";
    assert_eq!(common::text(&doc, "p"), typed);
    common::move_point(&mut doc, "C", 8.0, 9.0);
    common::move_points(&mut doc, "D", &[("headX", "headY")], &[(4.0, 4.0)]);
    let moved = "(1, 2, 3)|(1, 2)|(8, 9)|(4, 4, 3)|(1, 2)|(9, 2)|(1, 2, 3)|(1, 2, 7)";
    assert_eq!(common::text(&doc, "p"), moved);
    assert_eq!(common::text(&doc, "q"), "(1, 2, 3)|(1, 2)|(8, 9)");
    let saved = doc.save_state();
    let mut doc = load(ml).unwrap();
    doc.restore_state(&saved).unwrap();
    assert_eq!(common::text(&doc, "p"), moved);
}

/// A point, a vector or a circle's center of a math a value gives shows the
/// symbols and the exact numbers it holds, as one of a written tuple does,
/// and a drag replaces them.
#[test]
fn a_coordinate_of_a_live_math_shows_its_symbols() {
    let mut doc = load(
        r#"<math name="mx">x+1</math><mathInput name="i" prefill="(1/3,2)"><label>i</label></mathInput>
        <math name="k">$i</math><graph decorative><point name="A">$k</point><point name="E" extend="$k"/>
        <vector name="v">$k</vector><circle name="c" center="$k"/><point name="B">$mx</point></graph>
        <p name="p">$A|$E|$v|$A.x|$B|$B.x</p><p name="q">$c.center</p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "(1/3, 2)|(1/3, 2)|(1/3, 2)|1/3|x + 1|x + 1"
    );
    common::type_into(&mut doc, "i", "(a,2)");
    assert_eq!(
        common::text(&doc, "p"),
        "(a, 2)|(a, 2)|(a, 2)|a|x + 1|x + 1"
    );
    assert_eq!(common::text(&doc, "q"), "(a, 2)");
    common::type_into(&mut doc, "i", "(a,b,c)");
    assert_eq!(
        common::text(&doc, "p"),
        "(a, b, c)|(a, b, c)|(a, b, c)|a|x + 1|x + 1"
    );
    common::type_into(&mut doc, "i", "(a,2)");
    common::move_point(&mut doc, "A", 5.0, 6.0);
    assert_eq!(
        common::text(&doc, "p"),
        "(5, 6)|(5, 6)|(5, 6)|5|x + 1|x + 1"
    );
}

/// A point is attracted or constrained to the nearest point an
/// `<intersection>` holds now, to none while it holds none, and to one point
/// of a list or of a shape (`$i[2]`, `$s.vertices[2]`).
#[test]
fn a_point_is_held_to_the_points_of_an_intersection() {
    let mut doc = load(
        r#"<graph decorative><line name="l" through="(0,0) (1,1)"/><circle name="c" center="(1,1)" radius="1"/>
        <intersection name="i">$l $c</intersection><polygon name="s" vertices="(1,2) (4,6) (7,1)"/>
        <point name="P" x="0.3" y="0.25"><attractTo>$i</attractTo></point>
        <point name="Q" x="2" y="3"><constrainTo>$i</constrainTo></point>
        <point name="R" x="2" y="3"><constrainTo>$i[1]</constrainTo></point>
        <point name="S" x="4" y="5.9"><attractTo>$s.vertices[2]</attractTo></point></graph>
        <mathInput name="r" bindValueTo="$c.radius"><label>r</label></mathInput>
        <p name="p">$P|$Q|$S</p><p name="q">$Q.constraintUsed</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        common::text(&doc, "p"),
        "(0.293, 0.293)|(1.71, 1.71)|(4, 6)"
    );
    common::move_points(&mut doc, "Q", &[("x", "y")], &[(0.0, 0.2)]);
    common::move_points(&mut doc, "P", &[("x", "y")], &[(3.0, 5.0)]);
    assert_eq!(common::text(&doc, "p"), "(3, 5)|(0.293, 0.293)|(4, 6)");
    assert_eq!(common::text(&doc, "q"), "true");
}

/// A math of a repeat's value, as a point, a vector or a circle's center:
/// the value has no node, which the load read (a panic).
#[test]
fn a_point_of_a_math_of_a_repeats_value_loads() {
    let doc = load(
        r#"<repeat for="1 2" valueName="v" name="r"><math name="m">($v,2,3)</math><graph decorative>
        <point name="A" extend="$m"/><point name="B" copy="$m"/><vector name="V">$m</vector>
        <circle name="c" center="$m"/></graph></repeat>
        <p name="p">$r[2].A|$r[2].B|$r[2].V|$r[2].c.center</p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "(2, 2, 3)|(2, 2, 3)|(2, 2, 3)|(2, 2)"
    );
}

/// So has a shape or a vector of a repeat's iteration, named whole or by
/// the point in it (#2989).
#[test]
fn a_shape_or_a_vector_of_an_iterations_point_has_its_third_coordinate() {
    let doc = load(
        r#"<graph decorative><repeat name="r" for="1 2" valueName="i"><point name="P">($i,2,3)</point></repeat>
        <polygon name="g" vertices="$r[1] $r[2].P (0,0,0)"/>
        <vector name="u" head="$r[2]"/><vector name="v" tail="$r[1].P" head="(4,4,4)"/></graph>
        <p name="p">$g.vertices|$u|$v</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        common::text(&doc, "p"),
        "(1, 2, 3), (2, 2, 3), (0, 0, 0)|(2, 2, 3)|(3, 2, 1)"
    );
}

/// A vector between two vertices writes them, and a copy of a vertex is a
/// point of its own (COPIES-1.5).
#[test]
fn a_vector_between_two_vertices_writes_them() {
    let mut doc = load(
        r#"<graph decorative><polygon name="s" vertices="(1,2) (4,6) (7,8)"/>
        <vector name="v" tail="$s.vertices[1]" head="$s.vertices[2]"/>
        <point name="C" copy="$s.vertices[2]"/></graph>
        <mathInput name="b" bindValueTo="$v.head.x"><label>b</label></mathInput>
        <p name="p">$v|$s.vertices|$C</p>"#,
    )
    .unwrap();
    common::set(&mut doc, "b", "value", 9.0);
    assert_eq!(
        common::text(&doc, "p"),
        "(8, 4)|(1, 2), (9, 6), (7, 8)|(4, 6)"
    );
}

/// Coordinates written in a copy of a point's prop are the copy's
/// (COPIES-1.5), one beside the others it copied too.
#[test]
fn coordinates_written_in_a_copy_of_a_prop_replace_its() {
    let doc = load(
        r#"<graph decorative><polygon name="s" vertices="(1,2) (4,6) (7,8)"/>
        <point name="A" copy="$s.vertices[2]">(7,8)</point>
        <point name="B" copy="$s.vertices[2]" x="9">(7,8)</point>
        <point name="C" copy="$s.vertices[2]"><label>L</label></point></graph>
        <p name="p">$A|$B|$C</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(common::text(&doc, "p"), "(7, 8)|(9, 8)|(4, 6)");
    let mut doc = load(
        r#"<graph decorative><polygon name="s" vertices="(1,2,3) (4,6,3) (7,8,9)"/>
        <polygon name="w" vertices="(1,2) (4,6) (7,8)"/>
        <point name="A" copy="$s.vertices[2]" x="9"/><point name="B" copy="$w.vertices[2]" y="9"/>
        <point name="C" copy="$w.vertices[2]" z="9"/></graph>
        <mathInput name="b" bindValueTo="$w.vertices[2].x"><label>b</label></mathInput>
        <mathInput name="d" bindValueTo="$B.x"><label>d</label></mathInput>
        <p name="p">$A|$B|$C|$w.vertices[2]</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    common::set(&mut doc, "b", "value", 5.0);
    common::set(&mut doc, "d", "value", 3.0);
    assert_eq!(common::text(&doc, "p"), "(9, 6, 3)|(3, 9)|(4, 6, 9)|(5, 6)");
}

/// A line and a segment read two points: a list last among them whose
/// length a value gives gives its first ones, and a vertex of a shape in
/// space gives all three coordinates.
#[test]
fn a_line_goes_through_the_first_points_of_a_live_list() {
    let mut doc = load(
        r#"<graph decorative><line name="d" through="(0,0) (1,1)"/><circle name="c" center="(0,0)" radius="5"/><line name="v">x = 3</line>
        <intersection name="i">$v $c</intersection><function name="f" domain="(-8,8)">sin(x)</function><point name="P" x="3" y="3"/>
        <line name="a" through="$P $f.maxima"/><lineSegment name="s" endpoints="$i"/><lineSegment name="e" endpoints="(5,5) $f.extrema"/>
        <polygon name="g" vertices="(1,2,3) (4,5,6) (7,8,10)"/><line name="l3" through="$g.vertices[1] $g.vertices[2]"/>
        <lineSegment name="s3" endpoints="$g.vertices[1] $g.vertices[3]"/><ray name="r3" endpoint="$g.vertices[1]" through="$g.vertices[2]"/></graph>
        <p name="p">$a.slope|$s.length|$e.endpoints[1]|$l3.points[2]|$s3.length|$r3.through</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        common::text(&doc, "p"),
        "0.259|8|(5, 5)|(4, 5, 6)|11|(4, 5, 6)"
    );
    common::move_points(&mut doc, "P", &[("x", "y")], &[(3.0, 1.0)]);
    assert!(
        common::text(&doc, "p").starts_with("0|8|"),
        "{}",
        common::text(&doc, "p")
    );
}

/// A line in space given by a point and a direction: its second point is
/// one unit along it, level with the first unless the direction rises, and
/// no coordinate of a direction is dropped (#2989).
#[test]
fn a_line_in_space_follows_its_direction() {
    let doc = load(
        r#"<graph decorative><line name="l" through="(0,0,0) (1,2,2)"/><lineSegment name="s" endpoints="(0,0,0) (1,2,2)"/>
        <vector name="v" displacement="(1,2,2)"/><point name="P">(1,2,2)</point>
        <line name="a" parallelTo="$l" through="(1,0,0)"/><line name="b" parallelTo="$s" through="(1,0,0)"/>
        <line name="c" parallelTo="$v" through="(1,0,0)"/><line name="d" parallelTo="$P" through="(1,0,0)"/>
        <line name="e" parallelTo="(0,0,1)" through="(1,2,3)"/><line name="f" parallelTo="(3,4)" through="(1,2,3)"/>
        <line name="g" slope="0" through="(1,2,3)"/></graph>
        <p name="p">$a.points[2]|$b.points[2]|$c.points[2]|$d.points[2]|$e.points[2]|$f.points[2]|$g.points[2]</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        [
            &["(1.33, 0.667, 0.667)"; 4][..],
            &["(1, 2, 4)", "(1.6, 2.8, 3)", "(2, 2, 3)"]
        ]
        .concat()
        .join("|")
    );
    // Refused where the line is not in space by its point, or has no one
    // perpendicular.
    for line in [
        r#"parallelTo="$v" through="(1,0)""#,
        r#"parallelTo="$v""#,
        r#"perpendicularTo="$v" through="(1,1,1)""#,
    ] {
        let doc = load(&format!(
            r#"<graph><vector name="v" displacement="(1,2,2)"/><line name="n" {line}/></graph>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported"),
            "{line}: {:?}",
            doc.diagnostics()
        );
    }
}
