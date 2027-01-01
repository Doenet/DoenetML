//! `<list>`, the one tag for a list of values (LISTS-1.8, the list plan,
//! step 1): the typed list it settles as at load, from a literal `type`,
//! else from its items, else math; what a typed list's retired tag says
//! to write; the warning a whole write of another count gives; and a
//! shuffle of components. What a list holds is in its spec
//! (`src/components/values/list.spec.rs`, and the typed lists' and
//! `over_value.spec.rs` beside it).

mod common;
use cells_core::components::ComponentType;
use cells_core::testing::test_utils::load;
use common::text;
use common::*;

fn ty(src: &str) -> ComponentType {
    let doc = load(src).unwrap();
    doc.component_type(doc.resolve_path("l").unwrap())
}

#[test]
fn its_type_is_written_else_its_items_else_math() {
    assert_eq!(
        ty(r#"<list name="l">1, 2, 3</list>"#),
        ComponentType::MathList
    );
    assert_eq!(ty(r#"<list name="l"/>"#), ComponentType::MathList);
    assert_eq!(
        ty(r#"<list name="l" type="number">1 2</list>"#),
        ComponentType::NumberList
    );
    assert_eq!(
        ty(r#"<list name="l" type="boolean">true</list>"#),
        ComponentType::BooleanList
    );
    assert_eq!(
        ty(r#"<list name="l" type="interval">(1,2)</list>"#),
        ComponentType::IntervalList
    );
    assert_eq!(
        ty(r#"<list name="l"><text>a</text><text>b</text></list>"#),
        ComponentType::TextList
    );
    assert_eq!(
        ty(r#"<point name="P">(1,2)</point><list name="l">$P (3,4)</list>"#),
        ComponentType::PointList
    );
    // A number beside a math is a math.
    assert_eq!(
        ty(r#"<list name="l"><number>1</number><math>x</math></list>"#),
        ComponentType::MathList
    );
    // What a reference names decides, also another `<list>` written
    // after it.
    assert_eq!(
        ty(r#"<list name="l">$a z</list><list name="a" type="text">x y</list>"#),
        ComponentType::TextList
    );
    // A list of tuples is a math list (LISTS-2.8).
    assert_eq!(
        ty(r#"<list name="l">(1,2)</list>"#),
        ComponentType::MathList
    );
}

/// A type in another letter case is applied; one naming no list is
/// ignored. Their diagnostics are in the spec.
#[test]
fn a_type_is_a_tag_name() {
    assert_eq!(
        ty(r#"<list name="l" type="Text">a, b</list>"#),
        ComponentType::TextList
    );
    assert_eq!(
        ty(r#"<list name="l" type="foo">1 2</list>"#),
        ComponentType::MathList
    );
}

/// The typed lists' tags are deprecated (LISTS-1.8): the parser reads
/// each as the `<list>` of its type, with `doenet-w0267` naming the
/// `<list>` to write instead.
#[test]
fn a_typed_lists_tag_names_the_list_to_write() {
    for (tag, written) in [
        ("mathList", r#"<list type="math">"#),
        ("numberList", r#"<list type="number">"#),
        ("pointList", r#"<list type="point">"#),
        ("tupleList", r#"<list type="math">"#),
    ] {
        let doc = load(&format!("<{tag}>1 2</{tag}>")).unwrap();
        let d = doc
            .diagnostics()
            .iter()
            .find(|d| d.code == "doenet-w0267")
            .unwrap_or_else(|| panic!("{tag}: {:?}", doc.diagnostics()));
        assert!(d.message.contains(written), "{tag}: {}", d.message);
    }
}

/// A press that would set a list whose entries come from elsewhere to
/// another count, or one with `maxNumber` past it (ACTIONS-1.4), where a
/// value decides the count, changes nothing and warns `doenet-w0223`, a
/// tick's warning rather than a diagnostic. What the lists hold is in `over_value.spec.rs`.
#[test]
fn a_whole_write_of_another_count_warns() {
    let mut doc = load(
        r#"<number name="a">1</number><list name="fromA" type="number">$a 2</list>
           <list name="own" type="number">7 8 9</list>
           <updateValue name="ua" target="$fromA" newValue="$own"/>
           <list name="l" type="number" maxNumber="3">1 2 3 4</list>
           <updateValue name="four" target="$l" newValue="$l 9"/>"#,
    )
    .unwrap();
    for name in ["ua", "four"] {
        let u = doc.resolve_path(name).unwrap();
        let out = doc.trigger(u);
        assert!(
            out.refusals.iter().any(|w| w.code == "doenet-w0223"),
            "{name}: {:?}",
            out.refusals
        );
    }
    assert_eq!(v(&doc, "a", "value"), 1.0);
}

/// An `<updateValue>` whose target is an error at load (a property
/// after a repeat names nothing) was said at load: a click adds no
/// `doenet-w0223` (ADR 0013, #3854).
#[test]
fn a_click_of_an_update_value_whose_target_is_an_error_adds_nothing() {
    let mut doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat>
           <number name="n">1</number>
           <updateValue name="uv" target="$r.value" newValue="7"/>
           <updateValue name="un" target="$n.invalid" newValue="5"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == cells_core::DiagnosticKind::Error)
    );
    for name in ["uv", "un"] {
        let u = doc.resolve_path(name).unwrap();
        let out = doc.trigger(u);
        assert!(
            !out.refusals.iter().any(|w| w.code == "doenet-w0223"),
            "{name}: {:?}",
            out.refusals
        );
    }
    assert_eq!(v(&doc, "n", "value"), 1.0);
}

/// A `<mathInput list>` is a list of maths a `<list>` takes the items of
/// (LISTS-1.7), and bound to a list writes it as a whole, or bound to one
/// math sees a list of one (INTERACTION-1.7, ACTIONS-1.4). Typing a list
/// is parsed for the input, which a spec's request is not, so it stays
/// here.
#[test]
fn a_list_input_writes_a_list_as_a_whole() {
    let mut doc = load(
        r#"<p name="q"><list name="m">x y</list></p><mathInput name="mi" list bindValueTo="$m"/>
           <math name="one">x</math><mathInput name="mo" list bindValueTo="$one"/>
           <p name="p"><list name="l" type="number" maxNumber="3">1 2 3 4</list></p>
           <updateValue name="two" target="$l" newValue="5 6"/>
           <mathInput name="ml" list bindValueTo="$l"/>"#,
    )
    .unwrap();
    type_into(&mut doc, "mi", "a, b, c");
    assert_eq!(text(&doc, "q"), "a, b, c");
    type_into(&mut doc, "mo", "y");
    assert_eq!(text(&doc, "one"), "y");
    type_into(&mut doc, "mo", "a, b");
    assert_eq!(text(&doc, "one"), "y");
    let u = doc.resolve_path("two").unwrap();
    doc.trigger(u);
    assert_eq!(text(&doc, "p"), "5, 6");
    type_into(&mut doc, "ml", "1, 2, 3");
    assert_eq!(text(&doc, "p"), "1, 2, 3");
    type_into(&mut doc, "ml", "1, 2, 3, 4");
    assert_eq!(text(&doc, "p"), "1, 2, 3");
}

/// A `<shuffle>` of components (LISTS-2.5), written in it or given by
/// reference as a list of them (LISTS-2.5), shows each once, in the order it
/// drew at load. A sort of components is in `sort.spec.rs`.
#[test]
fn a_shuffle_of_components_shows_each_once() {
    let doc = load(
        r#"<shuffle name="sh"><p>a</p><p>b</p><p>c</p></shuffle>
           <list name="ps"><p>a</p><p>b</p><p>c</p></list><shuffle name="byRef">$ps</shuffle>"#,
    )
    .unwrap();
    for name in ["sh", "byRef"] {
        let mut shown: Vec<char> = text(&doc, name).chars().collect();
        shown.sort();
        assert_eq!(shown, ['a', 'b', 'c'], "{name}");
    }
}

/// A point list extending another element's list of points (a line's
/// `points`) makes its points itself: every prop of a point's table is
/// defined on them, not only the coordinates, the made-point constants
/// and the presentation settings, so a prop a point gains loads.
#[test]
fn a_point_list_over_a_lines_points_defines_every_prop_of_its_points() {
    load(
        r#"<graph><line name="l" through="(1,2) (4,7)"/><list type="point" extend="$l.points" name="Ps"/></graph>"#,
    )
    .unwrap();
}

#[test]
fn a_list_emptied_as_a_whole_loads_and_empties() {
    // An `<updateValue>` whose new value is nothing makes an operation that
    // reads nothing: the build reads no first input for it (#3163).
    let mut doc =
        load(r#"<list name="l">1 2 3</list><updateValue name="uv" target="$l" newValue=""/>"#)
            .unwrap();
    assert_eq!(text(&doc, "l"), "1, 2, 3");
    let uv = doc.resolve_path("uv").unwrap();
    doc.act(uv, "trigger", &[]);
    assert_eq!(text(&doc, "l"), "");
}

/// LISTS-1.7 (CORE-REQUESTS rows 12 and 147): a `<mathInput list>`'s value
/// is a list, which a math, one value, reads as the blank, with a warning
/// at the reference; so does a math attribute; an extend of it as a math
/// is the blank too, and a coordinate is as not written (VALUES-1.4,
/// #3311). A spec case would compare the blank's display handle
/// across a pruned and an unpruned build, which number it differently.
#[test]
fn a_list_input_where_one_value_is_read_is_the_blank() {
    let doc = load(
        r#"<mathInput name="i" list prefill="1, 2"><label>i</label></mathInput>
           <math name="m">$i</math><math name="m1">$i + 1</math><math name="e" extend="$i"/>
           <point name="P" x="$i" y="3"/>
           <p name="t">$m, $m1, $e, $P</p>"#,
    )
    .unwrap();
    let warned = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0203")
        .count();
    assert_eq!(warned, 3, "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "t"), "＿, ＿ + 1, ＿, (0, 3)");
}

/// A sampler or a selection of numbers drawing one number, with no count
/// written or a count of one, is that number where one value is read, as
/// on the current core; drawing more, it is a list, the blank there
/// (LISTS-1.7). A selection bounded by one is refused as reading what a
/// reader changes (doenet-e0070), not as unbounded.
#[test]
fn a_draw_of_one_is_one_value() {
    let doc = load(
        r#"<sampleRandomNumbers name="r" from="3" to="3" type="discreteUniform"/>
           <selectRandomNumbers name="s" from="4" to="4" type="discreteUniform"/>
           <sampleRandomNumbers name="r2" numSamples="2" from="3" to="3" type="discreteUniform"/>
           <point name="P" x="$r" y="$s"/><math name="m">$r + $s</math><math name="m2">$r2</math>
           <p name="t">$P, $m, $m2</p>"#,
    )
    .unwrap();
    let warned: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0203")
        .collect();
    assert_eq!(warned.len(), 1, "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "t"), "(3, 4), 3 + 4, ＿");
    let (code, _) = cells_core::testing::test_utils::load_error(
        r#"<sampleRandomNumbers name="r" from="1" to="5" type="discreteUniform"/><selectFromSequence from="1" to="$r"/>"#,
    );
    assert_eq!(code, "doenet-e0070");
}

/// An index after a `<solveEquations>` names nothing, a warning naming
/// `solutions` (LISTS-1.3, `doenet-w0182`); the solutions are reached by
/// that name.
#[test]
fn an_index_after_a_solve_equations_names_nothing() {
    let doc = load(
        r#"<solveEquations name="s">x^2=1</solveEquations><p name="t">$s[1] $s.solutions[2]</p>"#,
    )
    .unwrap();
    let warned: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0182")
        .collect();
    assert_eq!(warned.len(), 1, "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "t"), "＿ 1");
}

/// What is typed into an item of a math's `list` goes to the math, its
/// shape kept: a tuple's entry, an entry of a list's math (LISTS-1.2,
/// #2987); an index past its entries takes nothing.
#[test]
fn a_value_typed_into_an_item_of_a_maths_list_goes_to_the_math() {
    for (src, shows) in [
        (
            r#"<math name="g">(3,4)</math><p name="p">$g</p><mathInput name="mi" bindValueTo="$g.list[1]"><label>i</label></mathInput>"#,
            "(9, 4)",
        ),
        (
            r#"<p name="p"><list name="g"><math>(1,2)</math><math>(3,4)</math></list></p><mathInput name="mi" bindValueTo="$g[2].list[1]"><label>i</label></mathInput>"#,
            "(1, 2), (9, 4)",
        ),
        (
            r#"<math name="g">(3,4)</math><p name="p">$g</p><mathInput name="mi" bindValueTo="$g.list[3]"><label>i</label></mathInput>"#,
            "(3, 4)",
        ),
        // An item past the first, as the template graph takes it.
        (
            r#"<math name="g">(3,4)</math><p name="p">$g</p><mathInput name="mi" bindValueTo="$g.list[2]"><label>i</label></mathInput>"#,
            "(3, 9)",
        ),
        (
            r#"<math name="g">(a,b)</math><p name="p">$g</p><mathInput name="mi" bindValueTo="$g.list[2]"><label>i</label></mathInput>"#,
            "(a, 9)",
        ),
    ] {
        let mut doc = load(src).unwrap();
        type_into(&mut doc, "mi", "9");
        assert_eq!(text(&doc, "p"), shows, "{src}");
    }
}

/// What is typed into a math's `vector`, or an entry of it, goes to the
/// math, its shape kept, as into its `list` (#2987).
#[test]
fn a_value_typed_into_a_maths_vector_goes_to_the_math() {
    for (bind, typed, shows) in [
        ("$g.vector", "(9,8)", "(9, 8)"),
        ("$g.vector[1]", "9", "(9, 4)"),
    ] {
        let src = format!(
            r#"<math name="g">(3,4)</math><p name="p">$g</p><mathInput name="mi" bindValueTo="{bind}"><label>i</label></mathInput>"#
        );
        let mut doc = load(&src).unwrap();
        type_into(&mut doc, "mi", typed);
        assert_eq!(text(&doc, "p"), shows, "{src}");
    }
}

/// A reference to a list property of a sample with no categories (written
/// empty: none written is an error, #5284) is an empty list, and the
/// document loads (#3913): it stopped the core.
#[test]
fn an_empty_list_property_loads_as_nothing() {
    for prop in ["means", "variances"] {
        let src = format!(
            r#"<p>a<sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories=""/>b</p><p name="p">$s.{prop}</p>"#
        );
        let doc = load(&src).unwrap();
        assert_eq!(text(&doc, "p"), "", "{prop}");
    }
}

#[test]
fn a_list_of_points_keeps_each_entry_s_own_dimension() {
    // #2989, ADR 0137 amended: a list of points holds each entry's own
    // dimension, written, set as a whole, from a list input or sorted;
    // a point of two shows no third coordinate.
    let mut doc = cells_core::testing::test_utils::load(
        r#"<p name="a"><list type="point">(1,2,3) (4,5,6)</list></p>
        <p name="b"><list type="point">(1,2) 2</list></p>
        <p name="c"><sort><point>(1,2)</point><point>(3,4,5)</point><point>(0,1)</point></sort></p>
        <p name="d"><list name="pl" type="point"/></p><mathInput list name="mi" bindValueTo="$pl"/>
        <p name="e"><list name="ql" type="point">(1,2) (3,4)</list></p><updateValue name="uv" target="$ql" newValue="(1,2,3) (4,5,6)"/>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "a"), "(1, 2, 3), (4, 5, 6)");
    assert_eq!(common::text(&doc, "b"), "(1, 2), 2");
    assert_eq!(common::text(&doc, "c"), "(0, 1), (1, 2), (3, 4, 5)");
    assert_eq!(common::text(&doc, "e"), "(1, 2), (3, 4)");
    common::type_into(&mut doc, "mi", "(1,2), (3,4,5)");
    assert_eq!(common::text(&doc, "d"), "(1, 2), (3, 4, 5)");
    let uv = doc.resolve_path("uv").unwrap();
    doc.act(uv, "updateValue", &[]);
    assert_eq!(common::text(&doc, "e"), "(1, 2, 3), (4, 5, 6)");
}

#[test]
fn a_list_of_vectors_keeps_each_entry_s_own_dimension() {
    // #2989, ADR 0137 amended: a list of vectors written with an entry of
    // other than two coordinates is a list over a value of its own pieces.
    let mut doc = cells_core::testing::test_utils::load(
        r#"<p name="v"><list type="vector">(1,2) (3,4,5)</list> | <list name="vl" type="vector">(1,2) 2</list> | <list type="vector">(1,2) (3,4)</list></p>
        <updateValue name="u" target="$vl" newValue="(1,2)"/>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "v"),
        "(1, 2), (3, 4, 5) | (1, 2), 2 | (1, 2), (3, 4)"
    );
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(
        common::text(&doc, "v"),
        "(1, 2), (3, 4, 5) | (1, 2) | (1, 2), (3, 4)"
    );
}

#[test]
fn a_write_that_would_change_an_entry_s_dimension_is_an_error_at_load() {
    // ACTIONS-1.3, #2989: an entry of a list written as its own pieces has
    // the dimension its piece writes; a newValue of another is an error at
    // load, one of the same is none.
    let doc = cells_core::testing::test_utils::load(
        r#"<list name="vl" type="vector">(1,2) (3,4,5)</list><list name="pl" type="point">(1,2) (3,4,5)</list>
        <updateValue name="u1" target="$vl[1].displacement" newValue="(5,6,7)"/>
        <updateValue name="u2" target="$vl[2].displacement" newValue="(5,6)"/>
        <updateValue name="u3" target="$pl[1].coords" newValue="(5,6,7)"/>
        <updateValue name="u4" target="$vl[1].displacement" newValue="(5,6)"/>"#,
    )
    .unwrap();
    let never: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-action-never-acts")
        .collect();
    assert_eq!(never.len(), 3, "{:?}", doc.diagnostics());
}

#[test]
fn an_entry_of_a_list_of_vectors_over_a_value_has_its_value() {
    // LISTS-2.3, #4378, #2989: `value` after an entry of a list of vectors
    // is the entry, its displacement, with an index after it or none, in a
    // list of its own pairs and in one over a value.
    let doc = cells_core::testing::test_utils::load(
        r#"<list name="vl" type="vector">(1) (2)</list><list name="ml" type="vector">(1,2) (3,4,5)</list><list name="pl" type="vector">(1,2) (3,4)</list>
        <p name="p">$vl[2][1]|$vl[2].value[1]|$ml[2].value|$ml[2].value[3]|$ml[1].displacement[2]|$pl[2].value|$pl[2].value[1]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "2|2|(3, 4, 5)|5|2|(3, 4)|3");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn a_point_whose_dimension_a_value_gives_is_read_and_written_whole() {
    // #2989: the coordinates of a point whose dimension follows a value (an
    // entry of a list over one, a math input's) read in math are as many as
    // it has, not the first two, and a write of as many lands on each.
    let mut doc = cells_core::testing::test_utils::load(
        r#"<list name="pl" type="point">(1,2) (3,4,5)</list><list name="vl" type="vector">(1,2) (3,4,5)</list>
        <number name="n">2</number><mathInput name="mi" prefill="(1,2,3)"/><point name="B">$mi</point>
        <p name="p"><math>$pl[2].coords</math>|<math>$pl[2]</math>|<math>$pl[$n]</math>|<math>$pl[1]</math>|<math>$vl[2]</math></p>
        <p name="b"><math>$B</math>|$mi</p>
        <updateValue name="u1" target="$pl[2]" newValue="(5,6,7)"/>
        <updateValue name="u2" target="$vl[2].displacement" newValue="(5,6,7)"/>
        <updateValue name="u3" target="$B" newValue="(4,5,6)"/>
        <updateValue name="u4" target="$B" newValue="(7,8)"/>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "(3, 4, 5)|(3, 4, 5)|(3, 4, 5)|(1, 2)|(3, 4, 5)"
    );
    assert_eq!(common::text(&doc, "b"), "(1, 2, 3)|(1, 2, 3)");
    // `u4` would change the dimension: it changes nothing (ACTIONS-1.3).
    for u in ["u1", "u2", "u3", "u4"] {
        let c = doc.resolve_path(u).unwrap();
        doc.act(c, "updateValue", &[]);
    }
    assert_eq!(
        common::text(&doc, "p"),
        "(5, 6, 7)|(5, 6, 7)|(5, 6, 7)|(1, 2)|(5, 6, 7)"
    );
    assert_eq!(common::text(&doc, "b"), "(4, 5, 6)|(4, 5, 6)");
}

#[test]
fn an_extend_of_an_entry_of_any_dimension_is_that_entry() {
    // #2989: a list with an entry of three coordinates is a list over a
    // value, settled after the extends are planned. An extend of an entry
    // past the first reads it whole, drags and writes as it does, and is
    // fixed where the list is.
    let mut doc = load(
        r#"<list name="pl" type="point">(1,2) (3,4,5)</list><list name="vl" type="vector">(1,2) (3,4,5)</list>
        <point name="A" extend="$pl[2]"/><vector name="V" extend="$vl[2]"/><number name="z" extend="$pl[2].z"/>
        <p name="p">$A|$A.numDimensions|$z|$V|<point extend="$pl[1]"/>|<point extend="$pl[7]"/></p>
        <p name="l">$pl|$vl</p>
        <updateValue name="u1" target="$A.x" type="number" newValue="9"/>
        <updateValue name="u2" target="$V.y" type="number" newValue="8"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(3, 4, 5)|3|5|(3, 4, 5)|(1, 2)|\u{ff3f}");
    for u in ["u1", "u2"] {
        let c = doc.resolve_path(u).unwrap();
        doc.act(c, "updateValue", &[]);
    }
    assert_eq!(text(&doc, "l"), "(1, 2), (9, 4, 5)|(1, 2), (3, 8, 5)");
    assert_eq!(text(&doc, "p"), "(9, 4, 5)|3|5|(3, 8, 5)|(1, 2)|\u{ff3f}");

    let doc = load(
        r#"<mathInput name="mi" prefill="((1,2),(3,4))"/><list name="pl" type="point" fixed>$mi</list>
        <point name="A" extend="$pl[1]"/><p name="p">$A.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "true");
}

#[test]
fn what_reads_a_point_whose_dimension_a_value_gives_reads_every_coordinate() {
    // #2989: its `xs`, its LaTeX, and a point or a vector made of it, in
    // any order, by any index, have as many coordinates as it has.
    let setup = r#"<list name="pl" type="point">(1,2) (3,4,5)</list><number name="n">2</number>
        <mathInput name="mi" prefill="(1,2,3)"/><point name="B">$mi</point><point name="F">(6,7,8)</point>"#;
    for (read, shown) in [
        (
            "$pl[2].xs|$pl[1].xs|$pl[$n].xs|$B.xs",
            "3, 4, 5|1, 2|3, 4, 5|1, 2, 3",
        ),
        (
            "$pl[2].coords.latex|$pl[1].coords.latex",
            r"\left( 3, 4, 5 \right)|\left( 1, 2 \right)",
        ),
        (
            "<point>$pl[2]</point>|<point>$pl[1]</point>|<point>$pl[$n]</point>|<point z='9'>$pl[1]</point>",
            "(3, 4, 5)|(1, 2)|(3, 4, 5)|(1, 2, 9)",
        ),
        // Read before it is written, and through an extend.
        (
            "<point>$Y</point>|<point name='Y' extend='$Z'/>|<point name='Z'>$B</point>",
            "(1, 2, 3)|(1, 2, 3)|(1, 2, 3)",
        ),
        (
            "<vector name='A'>$pl[2]</vector>|$A.head|$A.tail|<vector extend='$A'/>|<vector>$pl[1]</vector>",
            "(3, 4, 5)|(3, 4, 5)|(0, 0, 0)|(3, 4, 5)|(1, 2)",
        ),
        (
            "<vector>$F</vector>|<vector tail='(1,2,3)' head='$F'/>",
            "(6, 7, 8)|(5, 5, 5)",
        ),
        // Pieces of other dimensions: no value.
        (
            "<vector tail='(1,1)' head='$pl[1]'/>|<vector tail='(1,1)' head='$pl[2]'/>|<vector tail='$pl[1]' head='$pl[2]'/>|<vector tail='$pl[1]' head='$pl[1]'/>",
            "(0, 1)|\u{ff3f}|\u{ff3f}|(0, 0)",
        ),
    ] {
        let doc = load(&format!(r#"{setup}<p name="p">{read}</p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{read}");
    }

    // A write through one reaches the value.
    for (target, value) in [("P", "(7,7,7)"), ("P.z", "9"), ("V.head", "(8,8,8)")] {
        let mut doc = load(&format!(
            r#"{setup}<point name="P">$pl[2]</point><vector name="V">$pl[2]</vector><p name="p">$pl</p>
            <updateValue name="u" target="${target}" newValue="{value}"/>"#
        ))
        .unwrap();
        let c = doc.resolve_path("u").unwrap();
        doc.act(c, "updateValue", &[]);
        let shown = match target {
            "P" => "(1, 2), (7, 7, 7)",
            "P.z" => "(1, 2), (3, 4, 9)",
            _ => "(1, 2), (8, 8, 8)",
        };
        assert_eq!(text(&doc, "p"), shown, "{target}");
    }
}

#[test]
fn a_list_of_points_keeps_every_coordinate_of_a_point_named_in_it() {
    // #2989: a reference to a point of three coordinates, fixed or by a
    // value, is an entry of three, as a piece of text is.
    let setup = r#"<list name="pl" type="point">(1,2) (3,4,5)</list><mathInput name="mi" prefill="(1,2,3)"/>
        <point name="B">$mi</point><point name="F">(6,7,8)</point><vector name="G">(6,7,8)</vector><point name="Q">(1,2)</point>"#;
    for (read, shown) in [
        ("<list type='point'>$F (1,2)</list>", "(6, 7, 8), (1, 2)"),
        ("<list>$F $B</list>", "(6, 7, 8), (1, 2, 3)"),
        ("<list type='vector'>$G (1,2)</list>", "(6, 7, 8), (1, 2)"),
        ("<list type='point'>$B</list>", "(1, 2, 3)"),
        (
            "<list type='point' name='l'>$pl[2] (1,2) $F</list>|$l[1].z|$l[3].xs|$l.numItems",
            "(3, 4, 5), (1, 2), (6, 7, 8)|5|6, 7, 8|3",
        ),
        // Read before what it names is, through an extend, and by a list
        // of the same kind.
        (
            "<list type='point'>$b[1] (1,2)</list>|<list name='b' type='point'>$C (3,4)</list>|<point name='C' extend='$F'/>",
            "(6, 7, 8), (1, 2)|(6, 7, 8), (3, 4)|(6, 7, 8)",
        ),
        ("<list type='point'>$Q (3,4)</list>", "(1, 2), (3, 4)"),
        (
            "<list type='point' maxNumber='1'>$F (1,2)</list>",
            "(6, 7, 8)",
        ),
    ] {
        let doc = load(&format!(r#"{setup}<p name="p">{read}</p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{read}");
        // The input's missing label aside, and a position read from it
        // (DIAGNOSTICS-2.9).
        let others = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code != "doenet-a0003" && d.code != "cells-position-from-input");
        assert_eq!(others.count(), 0, "{read}: {:?}", doc.diagnostics());
    }

    // A write of an entry, or of the whole, reaches what each is.
    for (list, target, value, shown) in [
        ("$F (1,2)", "l[1]", "(7,7,7)", "(7, 7, 7), (1, 2)|(7, 7, 7)"),
        ("$F (1,2)", "l[2].x", "9", "(6, 7, 8), (9, 2)|(6, 7, 8)"),
        (
            "$F (1,2)",
            "l",
            "(9,9,9),(8,8)",
            "(9, 9, 9), (8, 8)|(9, 9, 9)",
        ),
        // Of another count: refused, its entries from elsewhere.
        ("$F (1,2)", "l", "(9,9,9)", "(6, 7, 8), (1, 2)|(6, 7, 8)"),
        ("$B (1,2)", "l[1].x", "9", "(9, 2, 3), (1, 2)|(9, 2, 3)"),
        ("$pl[2] (1,2)", "l[1].z", "9", "(3, 4, 9), (1, 2)|(3, 4, 9)"),
    ] {
        let source = list.split(' ').next().unwrap();
        let mut doc = load(&format!(
            r#"{setup}<p name="p"><list name="l" type="point">{list}</list>|{source}</p>
            <updateValue name="u" target="${target}" newValue="{value}"/>"#
        ))
        .unwrap();
        let c = doc.resolve_path("u").unwrap();
        doc.act(c, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), shown, "{list}: {target}");
    }
}

#[test]
fn a_blank_point_is_nothing_to_a_vector_that_does_not_use_it() {
    // VALUES-2.6: a head beside a tail and a displacement isn't used, so a
    // blank one, of no count yet, leaves the vector its value.
    let setup = r#"<mathInput name="mi"/><list name="l">$mi 2</list><point name="M">$l[1]</point>"#;
    for (vector, shown) in [
        (
            r#"<vector head="$M" tail="(0,0)" displacement="(1,1)"/>"#,
            "(1, 1)",
        ),
        (r#"<vector x="3" y="4">$M</vector>"#, "(3, 4)"),
        (r#"<vector head="$M"/>"#, "\u{ff3f}"),
        (r#"<vector tail="$M" head="(5,5)"/>"#, "\u{ff3f}"),
    ] {
        let doc = load(&format!(r#"{setup}<p name="p">{vector}</p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{vector}");
    }
}

/// A shape whose points are references to points of three coordinates is in
/// space as if they were written in it (#2989, ADR 0137).
#[test]
fn a_shape_keeps_every_coordinate_of_a_point_named_in_it() {
    let points = r#"<point name="F">(5,6,7)</point><point name="E" extend="$F"/>
<point name="C">$F</point><point name="Z" x="1" y="2" z="3"/><point name="T">(1,1)</point>
<list name="l" type="point">(1,2) (4,5,6) $F</list>"#;
    let shown = |attrs: &str, read: &str| {
        let src = format!("{points}<graph>{attrs}</graph><p name=\"p\">{read}</p>");
        common::text(&load(&src).unwrap(), "p")
    };
    let read = "$g.numDimensions $g.vertices[1][3] $g.vertices[2][3]";
    for (vertices, expected) in [
        ("$F (1,2,3)", "3 7 3"),
        ("$E $C", "3 7 7"),
        ("$Z $T", "3 3 0"),
        ("$l[2] $l[3]", "3 6 7"),
        ("$T (1,2)", "2 ＿ ＿"),
    ] {
        for tag in ["polyline", "polygon", "triangle"] {
            let shape = format!(r#"<{tag} name="g" vertices="{vertices}"/>"#);
            assert_eq!(shown(&shape, read), expected, "{tag} {vertices}");
        }
    }
    let read = "$g.numDimensions $g.endpoints[1][3] $g.endpoints[2][3]";
    for (attrs, expected) in [
        (r#"endpoints="$F $Z""#, "3 7 3"),
        (r#"endpoints="$F" midpoint="$Z""#, "3 7 -1"),
        (r#"endpoints="$T" midpoint="$Z""#, "3 0 6"),
    ] {
        let shape = format!(r#"<lineSegment name="g" {attrs}/>"#);
        assert_eq!(shown(&shape, read), expected, "{attrs}");
    }
}

/// A shape in the plane reads the first two coordinates of a point of
/// three, written or named by a reference, with a warning at the attribute
/// that names the point (#2989, #4072): never silently.
#[test]
fn a_shape_in_the_plane_warns_of_a_third_coordinate_it_drops() {
    for (tag, attr, before, read, expected) in [
        ("circle", "through", "(1,2)", "center", "(3, 4)"),
        ("circle", "center", "", "center", "(5, 6)"),
        ("regularPolygon", "center", "", "center", "(5, 6)"),
        (
            "regularPolygon",
            "vertices",
            "(1,2)",
            "vertices[2]",
            "(5, 6)",
        ),
        ("rectangle", "vertices", "(1,2)", "vertices[3]", "(5, 6)"),
        ("rectangle", "center", "", "center", "(5, 6)"),
        ("parabola", "through", "(1,2)", "throughPoints[2]", "(5, 6)"),
        ("parabola", "vertex", "", "vertex", "(5, 6)"),
        ("angle", "through", "(1,2)", "vertex", "(5, 6)"),
        ("curve", "through", "(1,2)", "throughPoints[2]", "(5, 6)"),
    ] {
        for point in ["(5,6,7)", "$F", "$E"] {
            let src = format!(
                r#"<point name="F">(5,6,7)</point><point name="E" extend="$F"/>
<graph><{tag} name="s" {attr}="{before} {point}"/></graph><p name="p">$s.{read}</p>"#
            );
            let doc = load(&src).unwrap();
            let dropped = doc
                .diagnostics()
                .iter()
                .filter(|d| d.code == "cells-dropped-coordinate")
                .count();
            assert_eq!(dropped, 1, "{src}");
            if tag != "angle" {
                assert_eq!(common::text(&doc, "p"), expected, "{src}");
            }
        }
    }
}

/// A list of points that can't keep a point of three coordinates beside
/// the others (beside a pair holding a reference) warns that it drops the
/// third; one written as a component keeps it, as a reference does
/// (#2989, INTERACTION-1.6).
#[test]
fn a_list_of_pairs_warns_of_a_third_coordinate_it_drops() {
    let points = r#"<point name="F">(5,6,7)</point><number name="n">2</number>"#;
    for (list, expected, warns) in [
        (
            r#"<list type="point"><point>(1,2,3)</point> (3,4)</list>"#,
            "(1, 2, 3), (3, 4)",
            0,
        ),
        (
            r#"<list type="point">$F ($n,2)</list>"#,
            "(5, 6), (2, 2)",
            1,
        ),
        (
            r#"<list type="vector"><vector>(1,2,3)</vector></list>"#,
            "(1, 2, 3)",
            0,
        ),
        (
            r#"<list type="point"><point>(1,2)</point> (3,4)</list>"#,
            "(1, 2), (3, 4)",
            0,
        ),
        (
            r#"<list type="point">$F (3,4)</list>"#,
            "(5, 6, 7), (3, 4)",
            0,
        ),
    ] {
        let doc = load(&format!("{points}<p name=\"p\">{list}</p>")).unwrap();
        assert_eq!(common::text(&doc, "p"), expected, "{list}");
        let dropped = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code == "cells-dropped-coordinate")
            .count();
        assert_eq!(dropped, warns, "{list}");
    }
}

/// A `<regularPolygon>`'s vertices are points in a list, by content or by
/// `extend`, typed or not (CORE-REQUESTS row 230); beside another point
/// in a polygon's vertices, vertices before it; read whole as a list's one
/// point, reported.
#[test]
fn a_regular_polygons_vertices_are_points_of_a_list() {
    let polygon = r#"<graph decorative><regularPolygon name="s" numSides="4" vertices="(0,0) (3,1)"/></graph>"#;
    for list in [
        r#"<list name="l" type="point">$s.vertices</list>"#,
        r#"<list name="l" type="point" extend="$s.vertices"/>"#,
        r#"<list name="l" extend="$s.vertices"/>"#,
        r#"<list name="l">$s.vertices</list>"#,
    ] {
        let doc = load(&format!(
            "{polygon}<p name=\"p\">{list}</p><p name=\"q\">$l[2] $l.numItems</p>"
        ))
        .unwrap();
        assert_eq!(
            common::text(&doc, "p"),
            "(0, 0), (3, 1), (2, 4), (-1, 3)",
            "{list}"
        );
        assert_eq!(common::text(&doc, "q"), "(3, 1) 4", "{list}");
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    }
    let reported = |ml: &str| {
        !load(&format!("{polygon}{ml}"))
            .unwrap()
            .diagnostics()
            .is_empty()
    };
    // Beside another point in a polygon's vertices, they are vertices
    // before it, as many as it has (#4852, ADR 0075).
    let doc = load(&format!(
        r#"{polygon}<graph decorative><polygon name="pg" vertices="$s.vertices (9,9)"/></graph><p name="p">$pg.numVertices: $pg.vertices[1] $pg.vertices[4] $pg.vertices[5]</p>"#
    ))
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "5: (0, 0) (-1, 3) (9, 9)");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert!(reported(r#"<list type="point">$s</list>"#));
}

/// A `<bestFitLine>`'s `data` is a list of its points (CORE-REQUESTS row
/// 229), a blank with no data: the tag is in error.
#[test]
fn a_best_fit_lines_data_is_a_list_of_points() {
    let mut doc = load(
        r#"<graph name="g" decorative><point name="A">(1,2)</point>
            <bestFitLine name="l" data="$A (3,4)"/><list extend="$l.data"/></graph>
        <bestFitLine name="none"/>
        <p name="p"><list name="k" extend="$l.data"/>|$k.numItems|$l.data[2]|$l.data|$none.data</p>"#,
    )
    .unwrap();
    // With none written it is an error at the tag (bestFitLine.no-data).
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        ["cells-missing-attribute"],
        "{:?}",
        doc.diagnostics()
    );
    let shown = |first: &str| format!("{first}, (3, 4)|2|(3, 4)|{first}, (3, 4)|\u{ff3f}");
    assert_eq!(common::text(&doc, "p"), shown("(1, 2)"));
    common::set(&mut doc, "A", "x", 0.0);
    common::set(&mut doc, "A", "y", 5.0);
    assert_eq!(common::text(&doc, "p"), shown("(0, 5)"));
}

/// A `<controlVectors>` reads `<vector>` elements, by any of what gives a
/// displacement, and has its attributes as props where it is named
/// (CORE-REQUESTS row 233); out of its place it is still reported.
#[test]
fn control_vectors_read_vectors_and_have_props_where_named() {
    let curve = |inside: &str| {
        format!(
            r#"<number name="n">5</number><text name="way">None</text><graph decorative>
            <curve name="c" through="(7,1) (1,7) (0,0)">{inside}</curve></graph>"#
        )
    };
    let given = curve(
        r#"<bezierControls>
            <controlVectors name="a"><vector xs="$n 0"/></controlVectors>
            <controlVectors name="b" direction="Both">
              <vector displacement="(4,-2)"/><vector x="1" y="3"/></controlVectors>
            <controlVectors name="d" direction="$way" pointNumber="3"/>
        </bezierControls>"#,
    );
    let doc = load(&format!(
        r#"{given}<p name="p">$c.controlVectors[1][1]|$c.controlVectors[2][1]|$c.controlVectors[2][2]</p>
        <p name="q">$a.direction, $b.direction, $d.direction|$d.pointNumber</p>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(common::text(&doc, "p"), "(5, 0)|(4, -2)|(1, 3)");
    assert_eq!(common::text(&doc, "q"), "symmetric, both, none|3");
    for bad in [
        r#"<controlVectors name="v">(4,1)</controlVectors>"#,
        r#"<bezierControls><controlVectors><vector xs="1 2 3"/></controlVectors></bezierControls>"#,
        r#"<bezierControls><controlVectors><vector head="(1,2)"/></controlVectors></bezierControls>"#,
    ] {
        let doc = load(&curve(bad)).unwrap();
        assert!(!doc.diagnostics().is_empty(), "{bad}");
    }
}

/// #2989: a shape's dimension follows a list input's points, one of two
/// padded with a 0 beside one of three; a line's and a segment's slope is
/// only in the plane.
#[test]
fn a_shape_of_a_list_inputs_points_has_their_dimension() {
    let mut doc = load(
        r#"<mathInput list name="li" prefill="(1,2), (4,5), (7,0)"><label>Points</label></mathInput>
        <list name="pl" type="point">$li</list>
        <graph name="g" decorative><polygon name="s" vertices="$pl[1] $pl[2] $pl[3]"/>
            <line name="l" through="$pl[1] $pl[2]"/>
            <lineSegment name="e" endpoints="$pl[1] $pl[2]"/></graph>
        <p name="p">$s.vertices|$s.vertices[2]|$s.numDimensions</p>
        <p name="q">$s.center|$l.points|$l.slope|$l.numDimensions</p>
        <p name="r">$e.endpoints|$e.midpoint|$e.slope|$e.numDimensions</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let plane = [
        "(1, 2), (4, 5), (7, 0)|(4, 5)|2",
        "(4, 2.33)|(1, 2), (4, 5)|1|2",
        "(1, 2), (4, 5)|(2.5, 3.5)|1|2",
    ];
    let shown = |doc: &_| ["p", "q", "r"].map(|n| common::text(doc, n));
    assert_eq!(shown(&doc), plane);
    common::type_into(&mut doc, "li", "(1,2), (4,5,6), (7,0)");
    assert_eq!(
        shown(&doc),
        [
            "(1, 2, 0), (4, 5, 6), (7, 0, 0)|(4, 5, 6)|3",
            "(4, 2.33, 2)|(1, 2, 0), (4, 5, 6)|＿|3",
            "(1, 2, 0), (4, 5, 6)|(2.5, 3.5, 3)|＿|3",
        ]
    );
    common::type_into(&mut doc, "li", "(1,2), (4,5), (7,0)");
    assert_eq!(shown(&doc), plane);
}

/// #4803: a point, the points and the center of a shape written in space
/// have three coordinates in text and math; elsewhere one is refused.
#[test]
fn a_shape_in_space_shows_its_points_whole() {
    let doc = load(
        r#"<graph name="g" decorative><polygon name="s" vertices="(1,2,3) (4,5,6) (7,2,0)"/>
            <line name="l" through="(1,2,3) (4,5,6)"/></graph>
        <p name="p">$s.vertices|$s.vertices[2]|$s.center|<math>$s.center</math>|$l.slope|$l.equation</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        common::text(&doc, "p"),
        "(1, 2, 3), (4, 5, 6), (7, 2, 0)|(4, 5, 6)|(4, 3, 3)|(4, 3, 3)|＿|＿"
    );
    let doc = load(
        r#"<graph name="g" decorative><polygon name="s" vertices="(1,2,3) (4,5,6) (7,2,0)"/></graph>
        <circle center="$s.vertices[2]"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("three dimensions whole")),
        "{:?}",
        doc.diagnostics()
    );
}

/// A ray given points of three coordinates keeps them (ADR 0137), and two
/// of different numbers of coordinates give it no value, with a warning.
#[test]
fn a_ray_in_space_keeps_its_third_coordinates() {
    for (attrs, shows) in [
        (
            r#"endpoint="(1,2,3)" through="(4,5,7)""#,
            "(1, 2, 3)|(4, 5, 7)|(3, 3, 4)|3|3",
        ),
        (
            r#"endpoint="$A" direction="$v""#,
            "(1, 2, 3)|(2, 3, 5)|(1, 1, 2)|3|3",
        ),
        (
            r#"through="(1,2,3)" direction="(1,1,2)""#,
            "(0, 1, 1)|(1, 2, 3)|(1, 1, 2)|3|1",
        ),
        (
            r#"endpoint="(1,2)" through="(4,5)""#,
            "(1, 2)|(4, 5)|(3, 3)|2|",
        ),
    ] {
        let third = if shows.ends_with('|') {
            ""
        } else {
            "$s.endpoint[3]"
        };
        let doc = load(&format!(
            r#"<graph name="g" decorative><point name="A">(1,2,3)</point><vector name="v" displacement="(1,1,2)"/><ray name="s" {attrs}/></graph>
            <p name="p">$s.endpoint|$s.through|$s.direction|$s.numDimensions|{third}</p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(common::text(&doc, "p"), shows, "{attrs}");
    }
    let doc = load(
        r#"<graph name="g" decorative><ray name="s" endpoint="(1,2)" through="(4,5,7)"/></graph><p name="p">$s.numDimensions</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-w0006"));
}

/// A ray given a list input's points has their dimension, and no value
/// while they disagree (ADR 0137).
#[test]
fn a_ray_of_a_list_inputs_points_has_their_dimension() {
    let mut doc = load(
        r#"<mathInput list name="n" prefill="(1,2), (4,5)"><label>Points</label></mathInput>
        <list name="l" type="point">$n</list>
        <graph name="g" decorative><ray name="s" endpoint="$l[1]" through="$l[2]"/></graph>
        <p name="p">$s.endpoint|$s.through|$s.direction|$s.numDimensions</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let plane = "(1, 2)|(4, 5)|(3, 3)|2";
    assert_eq!(common::text(&doc, "p"), plane);
    for (typed, shows) in [
        ("(1,2,3), (4,5,7)", "(1, 2, 3)|(4, 5, 7)|(3, 3, 4)|3"),
        ("(1,2,3), (4,5)", "＿|＿|＿|＿"),
        ("(1,2), (4,5)", plane),
    ] {
        common::type_into(&mut doc, "n", typed);
        assert_eq!(common::text(&doc, "p"), shows, "{typed}");
    }
}

/// What is given a point of a shape whose dimension is a list input's has
/// that point's third coordinate (ADR 0137), and warns of nothing.
#[test]
fn a_point_of_a_shape_of_a_list_inputs_points_has_its_dimension() {
    let mut doc = load(
        r#"<mathInput list name="n" prefill="(1,2), (4,5), (7,0)"><label>Points</label></mathInput>
        <list name="l" type="point">$n</list>
        <graph name="g" decorative><polygon name="s" vertices="$l[1] $l[2] $l[3]"/>
            <polygon name="t" vertices="$s.vertices[1] $s.vertices[2] (1,1)"/>
            <point name="Q">$s.vertices[2]</point><point name="E" extend="$s.center"/>
            <vector name="v">$s.vertices[2]</vector>
            <ray name="y" endpoint="$s.vertices[1]" through="$t.vertices[2]"/></graph>
        <p name="p">$t.vertices|$Q|$Q.numDimensions|$E|$v.head|$y.direction</p>
        <p name="q"><number>$Q.z+1</number></p>
        <mathInput name="x" bindValueTo="$Q.x"><label>x</label></mathInput>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let plane = "(1, 2), (4, 5), (1, 1)|(4, 5)|2|(4, 2.33)|(4, 5)|(3, 3)";
    assert_eq!(common::text(&doc, "p"), plane);
    common::type_into(&mut doc, "n", "(1,2), (4,5,6), (7,0)");
    assert_eq!(
        common::text(&doc, "p"),
        "(1, 2, 0), (4, 5, 6), (1, 1, 0)|(4, 5, 6)|3|(4, 2.33, 2)|(4, 5, 6)|(3, 3, 6)"
    );
    assert_eq!(common::text(&doc, "q"), "7");
    common::type_into(&mut doc, "n", "(1,2), (4,5), (7,0)");
    assert_eq!(common::text(&doc, "p"), plane);
    // A change of the point still reaches the list.
    common::set(&mut doc, "x", "value", 9.0);
    assert_eq!(common::text(&doc, "l"), "(1, 2), (9, 5), (7, 0)");
}

/// A repeat, a select or a collect written in a list of components is its
/// items: `numItems` counts them, an index finds each (LISTS-2.5), and
/// commas separate them (LISTS-1.1).
#[test]
fn a_collection_in_a_list_of_components_is_its_items() {
    let atoms = r#"<repeat name="r" for="1 2" valueName="v"><atom atomicNumber="$v"/></repeat>"#;
    let carbon = r#"<atom symbol="C"/>"#;
    for (content, expected) in [
        (atoms.to_string(), "2|Hydrogen|Helium"),
        (format!("{carbon}{atoms}{carbon}"), "4|Carbon|Hydrogen"),
        (
            format!(
                r#"<select numToSelect="2"><option>{carbon}</option><option>{carbon}</option></select>"#
            ),
            "2|Carbon|Carbon",
        ),
        (
            r#"<collect componentType="atom" from="$s"/>"#.into(),
            "2|Carbon|Oxygen",
        ),
    ] {
        let src = format!(
            r#"<section name="s">{carbon}<atom symbol="O"/></section><list name="l">{content}</list><p name="p">$l.numItems|$l[1].name|$l[2].name</p>"#
        );
        let doc = load(&src).unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(text(&doc, "p"), expected, "{src}");
    }
    let doc = load(&format!(
        r#"{atoms}<list name="l" extend="$r"/><p name="p">$l.numItems|$l[2].name</p><p name="q"><list>{carbon}{carbon}</list></p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "2|Helium");
    assert_eq!(text(&doc, "q"), r"\text{C}, \text{C}");
}

/// A list made from a repeat or a select of texts or booleans is a list of
/// those, not of maths (LISTS-1.8).
#[test]
fn a_list_of_a_repeat_of_texts_is_of_texts() {
    let doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><text>a b$v</text></repeat><list name="l" extend="$r"/>
<repeat name="s" for="1 2" valueName="v"><boolean>$v=1</boolean></repeat><list name="k">$s</list>
<p name="p">$l|$l[2]|$k|$k[2]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "a b1, a b2|a b2|true, false|false");
}

/// A list of the points of a shape whose dimension is a value's, and what
/// is given a plain input's value, show every coordinate it has; a change
/// through them reaches the input once (#2989, ADR 0137, ADR 0026).
#[test]
fn a_list_of_a_shapes_points_or_of_an_input_keeps_every_coordinate() {
    let mut doc = load(
        r#"<mathInput list name="n" prefill="(1,2), (4,5), (7,0)"><label>Points</label></mathInput>
        <mathInput name="m" prefill="(4,5)"><label>Point</label></mathInput>
        <list name="l" type="point">$n</list>
        <graph decorative><polygon name="s" vertices="$l[1] $l[2] $l[3]"/>
            <polygon name="t" vertices="$s.vertices[2] (1,1)"/>
            <polygon name="u" vertices="$m (1,2) (0,0)"/></graph>
        <list name="k" extend="$s.vertices"/><list name="kt" type="point">$t.vertices (3,3)</list>
        <list name="j" type="point">$m (7,8)</list>
        <p name="p">$k[2]|$kt|$kt.numItems|$u.vertices|$j</p>
        <mathInput name="x" bindValueTo="$k[2].x"><label>x</label></mathInput>
        <mathInput name="y" bindValueTo="$kt[1].y"><label>y</label></mathInput>
        <mathInput name="z" bindValueTo="$j[1].x"><label>z</label></mathInput>"#,
    )
    .unwrap();
    // The polygon whose vertex is read from an input is an info at load
    // (DIAGNOSTICS-2.9), and nothing else is told.
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(
        codes.iter().all(|&c| c == "cells-position-from-input"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(
        common::text(&doc, "p"),
        "(4, 5)|(4, 5), (1, 1), (3, 3)|3|(4, 5), (1, 2), (0, 0)|(4, 5), (7, 8)"
    );
    common::type_into(&mut doc, "n", "(1,2), (4,5,6), (7,0)");
    common::type_into(&mut doc, "m", "(4,5,6)");
    assert_eq!(
        common::text(&doc, "p"),
        "(4, 5, 6)|(4, 5, 6), (1, 1, 0), (3, 3)|3|(4, 5, 6), (1, 2, 0), (0, 0, 0)|(4, 5, 6), (7, 8)"
    );
    for (input, to) in [("x", 9.0), ("y", 8.0), ("z", 7.0)] {
        common::set(&mut doc, input, "value", to);
    }
    assert_eq!(common::text(&doc, "l"), "(1, 2), (9, 8, 6), (7, 0)");
    assert_eq!(
        common::text(&doc, "p"),
        "(9, 8, 6)|(9, 8, 6), (1, 1, 0), (3, 3)|3|(7, 5, 6), (1, 2, 0), (0, 0, 0)|(7, 5, 6), (7, 8)"
    );
}

/// A repeat over a shape's points has an item for each, a point with the
/// shape's coordinates, which writes back; a shape made from an item, or
/// from a point of an iteration, has them too (#2989).
#[test]
fn a_repeat_over_a_shapes_points_keeps_every_coordinate() {
    let mut doc = load(
        r#"<mathInput list name="n" prefill="(1,2), (4,5), (7,0)"><label>Points</label></mathInput>
        <list name="l" type="point">$n</list>
        <graph decorative><polygon name="s" vertices="$l[1] $l[2] $l[3]"/>
            <polygon name="f" vertices="(3,4,1) (1,2) (5,0)"/>
            <lineSegment name="g" endpoints="(3,4) (1,2)"/>
            <repeat name="r" for="$s.vertices" valueName="v">
                <polygon name="t" vertices="$v (0,0)"/></repeat>
            <repeat name="c" for="1 2" valueName="i"><point name="A">($i,2,3)</point></repeat>
            <polygon name="u" vertices="$c[1].A $c[2].A"/></graph>
        <p name="p"><repeat for="$s.vertices" valueName="v">$v</repeat></p>
        <p name="q"><repeat for="$f.vertices" valueName="v">$v</repeat></p>
        <p name="e"><repeat for="$g.endpoints" valueName="v">$v</repeat></p>
        <p name="w">$r[2].t.vertices|$u.vertices</p>
        <repeat name="b" for="$g.endpoints" valueName="v"><point name="P">$v</point></repeat>
        <mathInput name="x" bindValueTo="$b[2].P.x"><label>x</label></mathInput>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "(1, 2), (4, 5), (7, 0)");
    assert_eq!(common::text(&doc, "q"), "(3, 4, 1), (1, 2, 0), (5, 0, 0)");
    assert_eq!(common::text(&doc, "e"), "(3, 4), (1, 2)");
    assert_eq!(
        common::text(&doc, "w"),
        "(4, 5), (0, 0)|(1, 2, 3), (2, 2, 3)"
    );
    common::type_into(&mut doc, "n", "(1,2), (4,5,6), (7,0)");
    assert_eq!(common::text(&doc, "p"), "(1, 2, 0), (4, 5, 6), (7, 0, 0)");
    assert_eq!(
        common::text(&doc, "w"),
        "(4, 5, 6), (0, 0, 0)|(1, 2, 3), (2, 2, 3)"
    );
    common::set(&mut doc, "x", "value", 9.0);
    assert_eq!(common::text(&doc, "e"), "(3, 4), (9, 2)");
}

/// A shape over a list of points whose length a value gives (a cobweb's
/// vertices) has a vertex for each, which writes back; one over a
/// repeat's points has as many coordinates as they do (#2989).
#[test]
fn a_shape_over_points_a_value_counts_has_a_vertex_for_each() {
    let mut doc = load(
        r#"<function name="f">x/2+1</function>
        <mathInput name="n" prefill="3"><label>n</label></mathInput>
        <graph decorative>
            <cobwebPolyline name="cw" function="$f" initialPoint="(1,0)" numPoints="$n"/>
            <polyline name="L" vertices="$cw.vertices"/>
            <repeat name="r" for="1 2 3" valueName="i"><point name="P">($i,2,3)</point></repeat>
            <polygon name="g" vertices="$r"/></graph>
        <mathInput name="b" bindValueTo="$L.vertices[2].x"><label>b</label></mathInput>
        <p name="p">$L.numVertices|$L.vertices[2]|$g.vertices[2]</p><p name="q">$cw.vertices</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "3|(0, 0)|(2, 2, 3)");
    common::type_into(&mut doc, "n", "4");
    common::set(&mut doc, "b", "value", 7.0);
    assert_eq!(common::text(&doc, "p"), "4|(7, 0)|(2, 2, 3)");
    assert_eq!(common::text(&doc, "q"), "(1, 0), (7, 0), (0, 0), (0, 0)");
}

/// A shape over one math that is a list of points, a function's `extrema` or
/// a list input, has a vertex for each it holds, of its dimension (#2989).
#[test]
fn a_shape_over_a_math_that_lists_points_has_a_vertex_for_each() {
    let mut doc = load(
        r#"<function name="f" domain="(-8,8)">sin(x)</function><function name="h">x</function>
        <mathInput name="n" list prefill="(1,2), (4,5)"><label>n</label></mathInput>
        <graph decorative><polyline name="s" vertices="$f.maxima"/><polygon name="g" vertices="$f.extrema"/>
        <polyline name="none" vertices="$h.maxima"/><polyline name="l" vertices="$n"/></graph>
        <mathInput name="b" bindValueTo="$l.vertices[2].x"><label>b</label></mathInput>
        <p name="p">$s.numVertices|$s.vertices[2]|$g.numVertices|$none.numVertices</p>
        <p name="q">$l.numVertices|$l.vertices[1]|$l.vertices[2]|$n</p>"#,
    )
    .unwrap();
    // The list input's vertices are what a reader enters: an info at load
    // at them (polyline.md, DIAGNOSTICS-2.9, #5180); no other.
    let found: Vec<_> = (doc.diagnostics().iter())
        .map(|d| (d.code, d.attribute.as_deref()))
        .collect();
    assert_eq!(
        found,
        [("cells-position-from-input", Some("vertices"))],
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "3|(1.57, 1)|6|0");
    common::set(&mut doc, "b", "value", 9.0);
    assert_eq!(common::text(&doc, "q"), "2|(1, 2)|(9, 5)|(1, 2), (9, 5)");
    common::type_into(&mut doc, "n", "(1,2,3), (4,5), (6,7)");
    assert_eq!(
        common::text(&doc, "q"),
        "3|(1, 2, 3)|(4, 5)|(1, 2, 3), (4, 5), (6, 7)"
    );
}

/// A list of maths written as pairs is a point from each where points are
/// read; one that isn't, or whose count a value gives, is refused, never
/// one point or a third coordinate dropped (#2989).
#[test]
fn a_list_of_maths_read_as_points_is_a_point_from_each_or_an_error() {
    let mut doc = load(
        r#"<list name="a">(1,2) (3,4)</list><list name="y">$a (5,5)</list>
        <graph decorative><polygon name="s" vertices="$y"/></graph>
        <list name="k" type="point">$y</list>
        <mathInput name="b" bindValueTo="$s.vertices[2].x"><label>b</label></mathInput>
        <p name="p">$s.vertices|$k|$k[2]|$k.numItems|$a</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        common::text(&doc, "p"),
        "(1, 2), (3, 4), (5, 5)|(1, 2), (3, 4), (5, 5)|(3, 4)|3|(1, 2), (3, 4)"
    );
    common::set(&mut doc, "b", "value", 9.0);
    assert_eq!(
        common::text(&doc, "p"),
        "(1, 2), (9, 4), (5, 5)|(1, 2), (9, 4), (5, 5)|(9, 4)|3|(1, 2), (9, 4)"
    );
    for given in ["$t", "$n (0,0)", "$f.maxima (0,0)"] {
        let doc = load(&format!(
            r#"<list name="t">(1,2) (3,4,5)</list><function name="f">sin(x)</function>
            <mathInput list name="n" prefill="(1,2), (4,5)"><label>n</label></mathInput>
            <graph decorative><polyline name="s" vertices="{given}"/></graph>"#
        ))
        .unwrap();
        let said = format!("{:?}", doc.diagnostics());
        assert!(
            said.contains("a list of maths read as points"),
            "{given}: {said}"
        );
    }
}

/// A reference that is a coordinate of a written point is no point: a
/// shape with one keeps two dimensions.
#[test]
fn a_reference_inside_a_written_point_gives_no_dimension() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="7"><label>n</label></mathInput>
        <graph decorative><polygon name="t" vertices="($n,2) (0,0)"/></graph>
        <p name="p">$t.vertices</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "(7, 2), (0, 0)");
    common::type_into(&mut doc, "n", "9");
    assert_eq!(common::text(&doc, "p"), "(9, 2), (0, 0)");
}

/// A change of one entry of a list reaches the input several entries read
/// along that entry's path alone (ADR 0026, amended); a change that would
/// reach it along two through one entry is refused.
#[test]
fn a_change_of_one_entry_counts_the_paths_of_that_entry() {
    let mut doc = load(
        r#"<mathInput list name="n" prefill="(1,2), (4,5)"><label>n</label></mathInput>
        <mathInput name="a" prefill="1"><label>a</label></mathInput>
        <list name="l" type="point">$n</list><math name="m">$a*$a</math>
        <point name="A">$l[1]</point><point name="P">($m,$a)</point>
        <list name="k">$A $l[2]</list><list name="q">$P $l[2]</list>
        <mathInput name="x" bindValueTo="$k[2].x"><label>x</label></mathInput>
        <mathInput name="y" bindValueTo="$q[1].x"><label>y</label></mathInput>"#,
    )
    .unwrap();
    common::set(&mut doc, "x", "value", 9.0);
    assert_eq!(common::text(&doc, "l"), "(1, 2), (9, 5)");
    common::set_unchecked(&mut doc, "y", "value", 9.0);
    assert_eq!(common::text(&doc, "a"), "1");
}

/// A list extending a whole repeat whose iterations hold lists loads, its
/// props not aliased to the repeat's by position, which panicked a debug
/// build in the seal's type check: the document of references.md that
/// indexes into what each reads. It holds the iterations' entries
/// (LISTS-2.5, #3853).
#[test]
fn a_list_extending_a_repeat_of_lists_loads() {
    for src in [
        r#"<list name="x">1 2 3</list><repeat name="rr" for="1 2" valueName="v">$x</repeat><p><list name="e" extend="$rr"/> $e.numItems</p>"#,
        r##"<booleanInput name="b"/>
<setup>
    <list name="x">1 2 3</list>
    <repeat name="r" for="1" valueName="v">$x</repeat>
    <repeat name="r2" for="1" valueName="v"><list>1 2</list></repeat>
    <conditionalContent name="cc"><case condition="$b"><list name="y">1 2 3</list></case><else><list name="y">4 5</list></else></conditionalContent>
    <repeat name="r3" for="1" valueName="v">$cc.y</repeat>
    <group name="h">$x</group>
    <conditionalContent name="cc3"><case condition="true"><list>1 2</list></case></conditionalContent>
    <group name="g"><list>1 2 3</list><math>4</math></group>
    <repeat name="r6" for="1" valueName="v"><list>1 2</list><math>3</math></repeat>
    <group name="g1"><list>1</list><math>2</math></group>
    <conditionalContent name="cc2"><case condition="$b">$x</case><else><math>5</math></else></conditionalContent>
    <select name="s"><option>$x</option><option><math>5</math></option></select>
    <repeat name="rr" for="1 2" valueName="v">$x</repeat>
</setup>
<p name="q"><math extend="$r[1]"/>|<math extend="$r2[1]"/>|<math extend="$r3[1]"/>|<math extend="$h"/>|<math extend="$h[1]"/>|<math extend="$r2[1][2]"/>|<math extend="$cc3"/>|<math extend="$cc3[1]"/>|<math extend="$g"/>|<math extend="$r6[1]"/>|<math extend="$g1"/>|<math extend="$cc2"/>|<math extend="$s"/>|<math extend="$s[1]"/>|<list name="e" extend="$rr"/>|$e.numItems|<conditionalContent><case condition="$b"><repeat name="r4" for="1" valueName="v">$x</repeat><math extend="$r4[1]"/></case></conditionalContent>|after</p>"##,
    ] {
        let doc = load(src).unwrap();
        let refused = doc
            .diagnostics()
            .iter()
            .filter(|d| d.message.contains("$rr"))
            .count();
        assert_eq!(refused, 0, "{src}: {:?}", doc.diagnostics());
        assert_eq!(common::text(&doc, "e"), "1, 2, 3, 1, 2, 3", "{src}");
    }
}

/// An index into an item of a list, a sort or a shuffle past the entries it
/// is written with is an error; of a sort, only where no item has that many
/// (#4584).
#[test]
fn an_index_into_an_item_past_the_entries_it_is_written_with_is_an_error() {
    let refused = |doc: &str| {
        let doc = load(doc).unwrap();
        doc.diagnostics()
            .iter()
            .filter(|d| d.code == "cells-no-entry")
            .count()
    };
    for (written, index, n) in [
        (
            "<list name='l'><math>a</math><math>(b,c)</math></list>",
            "$l[1][1]",
            1,
        ),
        (
            "<list name='l'><math>a</math><math>(b,c)</math></list>",
            "$l[2][2]",
            0,
        ),
        (
            "<list name='l'><math>a</math><math>(b,c)</math></list>",
            "$l[2][3]",
            1,
        ),
        (
            "<sort name='l'><math>a</math><math>b</math></sort>",
            "$l[1][2]",
            1,
        ),
        (
            "<sort name='l'><number>1</number><number>2</number></sort>",
            "$l[1][1]",
            1,
        ),
        (
            "<sort name='l'><group><math>a</math></group><group><math>b</math></group></sort>",
            "$l[1][2]",
            1,
        ),
        (
            "<shuffle name='l'><math>a</math><math>(b,c)</math></shuffle>",
            "$l[1][2]",
            0,
        ),
        (
            "<shuffle name='l'><math>a</math><math>(b,c)</math></shuffle>",
            "$l[1][3]",
            1,
        ),
        (
            "<math name='m'>(4,5,6)</math><sort name='l'><math>a</math>$m</sort>",
            "$l[1][3]",
            0,
        ),
        ("<sort name='l'>c (1,2)</sort>", "$l[1][1]", 0),
    ] {
        assert_eq!(
            refused(&format!("{written}<p>{index}</p>")),
            n,
            "{index} of {written}"
        );
    }
}

/// Nothing entered in a `<mathInput list>` is a list of no items, at the
/// load as after an entry of nothing (mathInput.list, LISTS-2.9): it was
/// one blank entry until something was entered.
#[test]
fn an_untouched_list_input_is_a_list_of_no_items() {
    for attrs in ["", r#"prefill="""#] {
        let mut doc = load(&format!(
            r#"<mathInput name="mi" list {attrs}/><p name="p">$mi|$mi.numItems|$mi[1]|<sum>$mi</sum>|<count>$mi</count>|<list>1 $mi</list></p>"#
        ))
        .unwrap();
        let none = "|0|＿|0|0|1";
        assert_eq!(common::text(&doc, "p"), none, "{attrs}");
        common::type_into(&mut doc, "mi", "3, 4");
        assert_eq!(common::text(&doc, "p"), "3, 4|2|3|7|2|1, 3, 4", "{attrs}");
        common::type_into(&mut doc, "mi", "");
        assert_eq!(common::text(&doc, "p"), none, "{attrs}");
    }
}

/// A list input bound to a repeat or to a sequence of a live length shows
/// the list of its items, not one tuple of them, and an entry of as many
/// writes each that can change; one bound to a list of a collect, or of
/// either, does as one bound to it (#4273, #3847).
#[test]
fn a_list_input_bound_to_a_collection_is_a_list_of_its_items() {
    let inputs = r#"<repeat name="c" for="1 2" valueName="v"><mathInput prefill="$v"/></repeat>"#;
    let live = r#"<number name="k">2</number><sequence name="c" length="$k"/>"#;
    let collect = r#"<group name="g"><math>1</math><math>2</math></group><collect name="c" componentType="math" from="$g"/>"#;
    for (made, bound, typed) in [
        (inputs, "$c", "8, 9"),
        (inputs, "$w", "8, 9"),
        (inputs, "$ww", "8, 9"),
        (live, "$c", "1, 2"),
        (live, "$w", "1, 2"),
        (collect, "$w", "1, 2"),
        (collect, "$ww", "1, 2"),
    ] {
        let mut doc = load(&format!(
            r#"{made}<list name="w">$c</list><list name="ww"><list>$c</list></list><mathInput list name="i">{bound}</mathInput><p name="p">$i</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), "1, 2", "{made} {bound}");
        common::type_into(&mut doc, "i", "8, 9");
        assert_eq!(common::text(&doc, "p"), typed, "{made} {bound}");
        common::type_into(&mut doc, "i", "4, 5, 6");
        common::type_into(&mut doc, "i", "7");
        assert_eq!(common::text(&doc, "p"), typed, "{made} {bound}");
    }
    // Items that are lists join, and take no entry.
    let mut doc = load(
        r#"<repeat name="c" for="1 2" valueName="v"><mathInput list prefill="$v, 4"/></repeat><mathInput list name="i">$c</mathInput><p name="p">$i</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "1, 4, 2, 4");
    common::type_into(&mut doc, "i", "8, 9");
    assert_eq!(common::text(&doc, "p"), "1, 4, 2, 4");
}

/// A list input bound to a list whose length a value gives holds its live
/// entries, and one of as many writes each (INTERACTION-1.7).
#[test]
fn a_list_input_bound_to_a_list_of_a_live_length_writes_each_entry() {
    let n = r#"<mathInput name="n" prefill="2"/>"#;
    let r = r#"<setup><repeatForSequence name="r" to="$n" valueName="v"><math>x+$v</math></repeatForSequence></setup>"#;
    let mj = r#"<mathInput list name="mj" prefill="1, 2"/>"#;
    let i = r#"<mathInput list name="i">$w</mathInput>"#;
    for (list, before, after) in [
        (
            "<list name=\"w\" type=\"math\">1 $mj</list>",
            "1, 1, 2|1, 1, 2|1, 2",
            "4, 5, 6|4, 5, 6|5, 6",
        ),
        (
            "<list name=\"w\">$mj 1</list>",
            "1, 2, 1|1, 2, 1|1, 2",
            "4, 5, 6|4, 5, 6|4, 5",
        ),
        (
            "<list name=\"w\">y $r</list>",
            "y, x + 1, x + 2|y, x + 1, x + 2|1, 2",
            "4, x + 1, x + 2|4, x + 1, x + 2|1, 2",
        ),
    ] {
        let mut doc = load(&format!(r#"{n}{r}{mj}{list}{i}<p name="p">$w|$i|$mj</p>"#)).unwrap();
        assert_eq!(common::text(&doc, "p"), before, "{list}");
        // Of another count, it is refused.
        common::type_into(&mut doc, "i", "7, 8");
        assert_eq!(common::text(&doc, "p"), before, "{list}");
        common::type_into(&mut doc, "i", "4, 5, 6");
        assert_eq!(common::text(&doc, "p"), after, "{list}");
    }
}

/// A group that holds nothing is no item, and a list input bound to a list
/// of them holds none, not a number that is none (LISTS-2.4, ACTIONS-1.4).
#[test]
fn a_list_input_bound_to_a_list_of_empty_groups_is_empty() {
    for list in [
        r#"<list name="g" type="math"><group/></list>"#,
        r#"<list name="g" type="number"><group/><group/></list>"#,
    ] {
        let mut doc = load(&format!(
            r#"{list}<mathInput list name="i">$g</mathInput><p name="p">$g|$i|$g.numItems|$i.numDimensions</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), "||0|0", "{list}");
        common::type_into(&mut doc, "i", "7, 8");
        assert_eq!(common::text(&doc, "p"), "||0|0", "{list}");
    }
}

/// One bound to a list as long as what a conditional shows writes an entry
/// of as many to it (#4273).
#[test]
fn a_list_input_bound_to_a_list_with_a_conditional_writes_what_it_shows() {
    let mut doc = load(
        r#"<booleanInput name="b"/><list name="l" type="number"><conditionalContent><case condition="$b"><number>1</number></case></conditionalContent><number>5</number></list><mathInput list name="i">$l</mathInput><p name="p">$l|$i</p>"#,
    )
    .unwrap();
    let mut seen = vec![common::text(&doc, "p")];
    common::type_into(&mut doc, "i", "8, 9");
    seen.push(common::text(&doc, "p"));
    common::type_into(&mut doc, "i", "7");
    seen.push(common::text(&doc, "p"));
    common::set(&mut doc, "b", "value", 1.0);
    seen.push(common::text(&doc, "p"));
    assert_eq!(seen, ["5|5", "5|5", "7|7", "1, 7|1, 7"]);
}

/// A comparison with no reference in it is a condition among booleans, as
/// one with a reference is (LISTS-1.6, #4726).
#[test]
fn a_comparison_of_literals_among_booleans() {
    let doc = load(r#"<p name="p"><list type="boolean">1 < 2, 3 < 2, !false</list></p>"#).unwrap();
    assert_eq!(text(&doc, "p"), "true, false, true");
}
/// A product of no items is 1 (#4235).
#[test]
fn a_product_of_nothing() {
    let doc = load(r#"<p name="p"><product/> <product forceSymbolic/> <sum/></p>"#).unwrap();
    assert_eq!(text(&doc, "p"), "1 1 0");
}

/// An index into a sort or a shuffle of a list of points is the point
/// there, and a name after it its coordinate (LISTS-2.3, #4717): of a list
/// named whole, written in it, of a repeat's points, and of another sort.
#[test]
fn a_sort_of_a_list_of_points_is_indexed_by_its_points() {
    let list = r#"<list type="point" name="l"><point>(3,2)</point><point>(1,4)</point></list>"#;
    for (sorted, from) in [
        ("$l", list.to_string()),
        ("$l", r#"<list type="point" name="l">(3,2) (1,4)</list>"#.into()),
        ("$k", format!(r#"{list}<list name="k" type="point">$l[1] $l[2]</list>"#)),
        ("$k", format!(r#"{list}<sort name="k">$l</sort>"#)),
        (
            "$k",
            r#"<repeat name="r" for="3 1" valueName="v"><point>($v,5-$v)</point></repeat><list name="k" type="point">$r</list>"#.into(),
        ),
        (r#"<list type="point">(3,2) (1,4)</list>"#, String::new()),
    ] {
        let doc = load(&format!(
            r#"<setup>{from}</setup><sort name="s">{sorted}</sort>
               <p name="p">$s[1]|$s[2]|$s[2].x|$s.numItems</p><p name="q"><point extend="$s[2]"/></p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{sorted} of {from}: {:?}", doc.diagnostics());
        assert_eq!(common::text(&doc, "p"), "(1, 4)|(3, 2)|3|2", "{sorted} of {from}");
        assert_eq!(common::text(&doc, "q"), "(3, 2)", "{sorted} of {from}");
    }
}

/// Points of three coordinates named by an index into their list keep all
/// three when sorted; such a list whole is refused, not cut to two (#2989).
#[test]
fn a_sort_of_a_lists_points_in_space() {
    let doc = load(
        r#"<list type="point" name="l"><point>(3,2,1)</point><point>(1,4,2)</point></list>
           <list type="point" name="t">(3,2,1) (1,4,2)</list>
           <sort name="a">$l[1] $l[2]</sort><sort name="b">$t[1] $t[2]</sort>
           <p name="p">$a|$a[2].z|$b|$b[1]</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        common::text(&doc, "p"),
        "(1, 4, 2), (3, 2, 1)|1|(1, 4, 2), (3, 2, 1)|(1, 4, 2)"
    );
    let doc = load(
        r#"<list type="point" name="l"><point>(3,2,1)</point><point>(1,4,2)</point></list><sort name="s">$l</sort>"#,
    )
    .unwrap();
    assert_eq!(
        doc.diagnostics().iter().map(|d| d.code).collect::<Vec<_>>(),
        ["cells-unsupported"]
    );
}

/// A group holding one list made from another stands for it: a component
/// the list it is made from names is named through the group (LISTS-2.4,
/// NAMES-1.3, #3853).
#[test]
fn a_name_through_a_group_of_a_list_made_from_another() {
    let doc = load(
        r#"<setup><list name="l" type="point"><point name="P">(1,2)</point><point>(3,4)</point></list>
           <group name="g"><list extend="$l"/></group><group name="h"><list name="k" extend="$l"/></group>
           <group name="o"><group><list extend="$l"/></group></group></setup>
           <p name="p">$g.P $h.P $h.P.x $o.P.y $g.numItems</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(common::text(&doc, "p"), "(1, 2) (1, 2) 1 2 2");
}

/// A list made from a name in a choice's branches that is a sequence there,
/// of a count the DoenetML fixes, holds its entries (REFERENCES-2.2), as
/// `<list>$cc.z</list>` does: before its own, and cut by its `maxNumber`.
#[test]
fn a_list_made_from_a_sequence_named_in_a_choices_branch_holds_its_entries() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><sequence name="z" length="3"/></case><else><sequence name="z" from="4" to="6"/></else></conditionalContent>
<select name="s"><option><sequence name="z" type="letters" length="3"/></option></select>
<p name="p"><list name="w" extend="$cc.z"/>|$w[2]|$w.numItems</p>
<p name="q"><list name="v" extend="$cc.z">7</list>|$v.numItems|<list extend="$cc.z" maxNumber="2"/></p>
<p name="r"><list name="u" extend="$s.z"/>|$u[2]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "4, 5, 6|5|3");
    assert_eq!(text(&doc, "q"), "4, 5, 6, 7|4|4, 5");
    assert_eq!(text(&doc, "r"), "a, b, c|b");
    set_unchecked(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1, 2, 3|2|3");
    assert_eq!(text(&doc, "q"), "1, 2, 3, 7|4|1, 2");
}
