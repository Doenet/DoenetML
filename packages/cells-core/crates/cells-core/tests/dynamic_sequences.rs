//! Dynamic sequences (ADR 0041, decision 2 and step 5): a capped list,
//! `cap` entries padded with the missing value and a live length, whose
//! rows hide past it, whose text and paths stop at it.

mod common;
use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::text;
use common::*;

#[test]
fn an_intersection_shows_its_points_up_to_its_live_length() {
    let mut doc = load(
        r#"<graph>
             <point name="P">(3,4)</point>
             <circle name="c" center="$P" radius="1"/>
             <line name="l" through="(4,1) (4,-4)"/>
             <intersection name="int">$l $c</intersection>
           </graph>
           <booleanInput name="h"/>
           <p name="p">At: <intersection name="int2" hide="$h">$l $c</intersection></p>
           <p name="q"><intersection displayWithCommas="false" extend="$int"/></p>"#,
    )
    .unwrap();
    // Tangent: one point; the path to the second names nothing.
    assert_eq!(text(&doc, "p"), "At: (4, 4)");
    assert!(doc.resolve_path("int[1]").is_some());
    assert!(doc.resolve_path("int[2]").is_none());
    move_point(&mut doc, "P", 4.0, 5.0);
    assert_eq!(text(&doc, "p"), "At: (4, 6), (4, 4)");
    assert_eq!(text(&doc, "q"), "(4, 6)(4, 4)");
    assert!(doc.resolve_path("int[2]").is_some());
    // Hidden by the author: no text, though it has its points.
    set(&mut doc, "h", "value", 1.0);
    assert_eq!(text(&doc, "p"), "At: ");
    assert!(doc.resolve_path("int2[2]").is_some());
    move_point(&mut doc, "P", 9.0, 5.0);
    assert!(doc.resolve_path("int[1]").is_none());
    assert_eq!(reference::check(&doc), None);
}

/// The `hide` of each row of capped list `name`, in order.
fn row_hides(doc: &Document, name: &str) -> Vec<f64> {
    doc.children(doc.resolve_path(name).unwrap())
        .filter_map(|c| match c {
            cells_core::Child::Component(k) => Some(k),
            cells_core::Child::Text(_) => None,
        })
        .map(|k| {
            let pi = doc.component_type(k).prop_index("hide").unwrap();
            doc.cells[doc.comp_cells(k)[pi].index()]
        })
        .collect()
}

#[test]
fn a_capped_lists_rows_hide_by_its_hide_sequence() {
    // The hide sequence is no prop of the list (ADR 0086): its rows read it.
    let mut doc = load(
        r#"<graph>
             <point name="P">(3,4)</point>
             <circle name="c" center="$P" radius="1"/>
             <line name="l" through="(4,1) (4,-4)"/>
             <intersection name="int" hide="$h">$l $c</intersection>
           </graph>
           <booleanInput name="h"/>"#,
    )
    .unwrap();
    let int = doc.resolve_path("int").unwrap();
    assert!(doc.prop_cells(int, "hidden").is_none());
    assert_eq!(row_hides(&doc, "int"), [0.0, 1.0]);
    move_point(&mut doc, "P", 4.0, 5.0);
    assert_eq!(row_hides(&doc, "int"), [0.0, 0.0]);
    set(&mut doc, "h", "value", 1.0);
    assert_eq!(row_hides(&doc, "int"), [1.0, 1.0]);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_tally_with_no_categories_is_a_capped_list_of_numbers() {
    // ADR 0086: capped at its operands, its live length the number of
    // distinct values, its rows past it hidden, its text stopping at it.
    let mut doc = load(
        r#"<numberInput name="a" value="0"><label>a</label></numberInput>
           <list type="text" name="w">apple fig apple pear fig apple</list>
           <p name="words"><tally type="text">$w</tally></p>
           <p name="p"><tally name="t">$a 1 1</tally></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "words"), "3, 2, 1");
    assert_eq!(text(&doc, "p"), "1, 2");
    assert_eq!(row_hides(&doc, "t"), [0.0, 0.0, 1.0]);
    assert!(doc.resolve_path("t[2]").is_some());
    set(&mut doc, "a", "value", 1.0);
    assert_eq!(text(&doc, "p"), "3");
    assert_eq!(row_hides(&doc, "t"), [0.0, 1.0, 1.0]);
    assert!(doc.resolve_path("t[2]").is_none());
    set(&mut doc, "a", "value", -2.0);
    assert_eq!(text(&doc, "p"), "1, 2");
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn an_index_into_a_capped_list_is_a_choose() {
    let mut doc = load(
        r#"<graph>
             <point name="P">(4,5)</point>
             <circle name="c" center="$P" radius="1"/>
             <line name="l" through="(4,1) (4,-4)"/>
             <intersection name="int">$l $c</intersection>
           </graph>
           <mathInput name="k" prefill="2"/>
           <number name="y" extend="$int[$k].y"/>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "y", "value"), 4.0);
    set(&mut doc, "k", "value", 1.0);
    assert_eq!(v(&doc, "y", "value"), 6.0);
    // An index is rounded (NAMES-1.3); past the live length, the
    // missing value.
    set(&mut doc, "k", "value", 1.4);
    assert_eq!(v(&doc, "y", "value"), 6.0);
    set(&mut doc, "k", "value", 9.0);
    assert!(v(&doc, "y", "value").is_nan());
    set(&mut doc, "k", "value", 2.0);
    move_point(&mut doc, "P", 3.0, 5.0);
    assert!(v(&doc, "y", "value").is_nan());
    assert_eq!(reference::check(&doc), None);
}

/// The expression `name.prop` holds, as the engine prints it.
fn expr(doc: &Document, name: &str, prop: &str) -> String {
    doc.math_text(doc.cell(name, prop).unwrap())
}

#[test]
fn a_math_inputs_entries_are_inside_its_handle() {
    let mut doc = load(
        r#"<mathInput name="m" prefill="(a,b,c)"/>
           <math name="m2">$m</math>
           <math name="x" extend="$m[1]"/>
           <math name="y" extend="$m2.y"/>
           <math name="x4" extend="$m.x4"/>
           <mathInput name="k" prefill="2"/>
           <math name="mk" extend="$m[$k]"/>
           <number name="n" extend="$m.numDimensions"/>
           <number name="n2" extend="$m2.numDimensions"/>
           <mathInput name="mx" bindValueTo="$x"/>
           <mathInput name="my" bindValueTo="$m2.y"/>"#,
    )
    .unwrap();
    assert_eq!(expr(&doc, "x", "expr"), "a");
    assert_eq!(expr(&doc, "y", "expr"), "b");
    assert_eq!(expr(&doc, "mk", "expr"), "b");
    assert_eq!(v(&doc, "n", "value"), 3.0);
    assert_eq!(v(&doc, "n2", "value"), 3.0);
    // Past the count: the missing value.
    assert!(v(&doc, "x4", "expr").is_nan());
    // A write through an entry lands on the input, its head kept.
    type_into(&mut doc, "mx", "d");
    assert_eq!(expr(&doc, "m", "expr"), "(d, b, c)");
    type_into(&mut doc, "my", "e");
    assert_eq!(expr(&doc, "m", "expr"), "(d, e, c)");
    // A longer list: four entries.
    type_into(&mut doc, "m", "(v, w, x, y)");
    assert_eq!(v(&doc, "n", "value"), 4.0);
    assert_eq!(expr(&doc, "x4", "expr"), "y");
    set(&mut doc, "k", "value", 4.0);
    assert_eq!(expr(&doc, "mk", "expr"), "y");
    // An index that is no integer is rounded (NAMES-1.3): 3.6 is 4.
    set(&mut doc, "k", "value", 3.6);
    assert_eq!(expr(&doc, "mk", "expr"), "y");
    // A scalar is counted as one, but has no entry an index names
    // (NAMES-1.3, #3816).
    type_into(&mut doc, "m", "q");
    assert!(v(&doc, "x", "expr").is_nan());
    assert_eq!(v(&doc, "n", "value"), 1.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn an_index_into_a_props_value_is_inside_its_handle() {
    let doc = load(
        r#"<subsetOfReals name="S">{1, 3} or (4, 5)</subsetOfReals>
           <math name="p2" extend="$S.points[2]"/>
           <math name="p9" extend="$S.points[9]"/>"#,
    )
    .unwrap();
    assert_eq!(expr(&doc, "p2", "expr"), "3");
    assert!(v(&doc, "p9", "expr").is_nan());
    assert_eq!(reference::check(&doc), None);
}

/// A math input in a list is one entry, whatever it holds (LISTS-1.7, which
/// retires ADR 0063's list over a math input's value), and a write
/// through the entry writes the input.
#[test]
fn a_math_input_in_a_list_is_one_entry() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="x + 1"/>
           <p name="p"><list name="l">$mi</list></p>
           <mathInput name="w" bindValueTo="$l[1]"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "x + 1");
    assert!(doc.resolve_path("l[2]").is_none());
    type_into(&mut doc, "w", "y");
    assert_eq!(expr(&doc, "mi", "expr"), "y");
    assert_eq!(text(&doc, "p"), "y");
    assert_eq!(reference::check(&doc), None);
}

/// A point list over a function's extrema has a point per extremum (ADR
/// 0063), and one blank for a global maximum there is not: a reference to
/// one thing that isn't there is a blank (VALUES-1.2, #5198).
#[test]
fn a_point_list_over_a_functions_extrema_has_a_point_each() {
    let doc = load(
        r#"<function name="f">x^4-8x^2+8</function>
           <p name="mn"><list type="point" name="l" extend="$f.minima"/></p>
           <p name="gmin"><list type="point" name="g" extend="$f.globalMinimum"/></p>
           <p name="gmax"><list type="point" name="h" extend="$f.globalMaximum"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "mn"), "(-2, -8), (2, -8)");
    assert_eq!(text(&doc, "gmin"), "(-2, -8)");
    assert_eq!(text(&doc, "gmax"), "＿");
    assert_eq!(v(&doc, "l[2]", "x"), 2.0);
    assert!(v(&doc, "h[1]", "x").is_nan());
    assert_eq!(reference::check(&doc), None);
}

/// A copied container's clone of a list over a math value is that list
/// where the clone stands: what its reference names there, by its own
/// display settings; a copy's follows the copy's input, an extend's the
/// one it shares.
#[test]
fn a_clone_of_a_list_over_a_value_is_a_list_of_its_own() {
    let mut doc = load(
        r#"<section name="s"><mathInput name="m" prefill="x^2=2"/><solveEquations name="q" hide>$m</solveEquations>
             <p name="p"><list name="l" extend="$q.solutions" displayDigits="3"/></p></section>
           <section name="c" copy="$s"/><section name="x" extend="$s"/><section name="cc" copy="$c"/>
           <p name="r">$c.l $c.l[2] $c.l.numItems</p>"#,
    )
    .unwrap();
    let shown = |doc: &Document| ["s.p", "c.p", "x.p", "cc.p"].map(|p| text(doc, p));
    assert_eq!(shown(&doc), ["-1.41, 1.41"; 4]);
    assert_eq!(text(&doc, "r"), "-1.41, 1.41 1.41 2");
    type_into(&mut doc, "c.m", "x=5");
    assert_eq!(
        shown(&doc),
        ["-1.41, 1.41", "5", "-1.41, 1.41", "-1.41, 1.41"]
    );
    type_into(&mut doc, "s.m", "x=7");
    assert_eq!(shown(&doc), ["7", "5", "7", "-1.41, 1.41"]);
    assert_eq!(reference::check(&doc), None);

    let doc = load(
        r#"<function name="f">x^4-8x^2+8</function>
           <section name="s"><p name="p"><list type="point" name="l" extend="$f.minima"/></p></section>
           <section name="s2" extend="$s"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "s2.p"), "(-2, -8), (2, -8)");
    assert_eq!(reference::check(&doc), None);
}

/// An extend's clone of a list something writes whole is that same list:
/// a write shows in both (#5602; refused until then).
#[test]
fn an_extends_clone_of_a_list_written_whole_is_the_same_list() {
    let mut doc = load(
        r#"<section name="s"><p name="p"><list type="math" name="l">1 2</list></p>
             </section><updateValue name="u" target="$l" newValue="3 4 5" type="math"/>
           <section name="s2" extend="$s"/>"#,
    )
    .unwrap();
    assert_eq!(["s.p", "s2.p"].map(|p| text(&doc, p)), ["1, 2"; 2]);
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(["s.p", "s2.p"].map(|p| text(&doc, p)), ["3, 4, 5"; 2]);
    assert_eq!(reference::check(&doc), None);
}

/// An operator reads a math input as one operand: a math is one value
/// (LISTS-1.7, which retires ADR 0063's reduction of its entries), several are a
/// list, and typing several values separated by commas is refused, as text
/// that does not parse is, so the input keeps its value.
#[test]
fn an_operator_reads_a_math_input_as_one_operand() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="2"/>
           <sum name="s">$mi 4</sum><mean name="m">$mi 4</mean><count name="c">$mi</count>
           <max name="mx">$mi 4</max>
           <list name="l">$mi 5</list><count name="cl">$l</count>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "s", "value"), 6.0);
    assert_eq!(v(&doc, "m", "value"), 3.0);
    assert_eq!(v(&doc, "c", "value"), 1.0);
    assert_eq!(v(&doc, "mx", "value"), 4.0);
    assert_eq!(v(&doc, "cl", "value"), 2.0);
    type_into(&mut doc, "mi", "x");
    assert_eq!(expr(&doc, "s", "expr"), "x + 4");
    type_into(&mut doc, "mi", "5");
    assert_eq!(v(&doc, "s", "value"), 9.0);
    assert!(doc.parse_math("1, 2").is_err());
    assert_eq!(v(&doc, "s", "value"), 9.0);
    assert_eq!(reference::check(&doc), None);
}

/// A math value read in math lowered to numbers is the number its
/// expression evaluates to, not its handle: an untyped list's entries as a
/// repeat's value (#3818).
#[test]
fn a_math_value_in_numeric_math_is_its_number() {
    let doc = load(
        r#"<list name="nl">1 2</list>
<repeat name="r" for="$nl" valueName="v"><number name="a">$v + 1</number><number name="b">2$v</number></repeat>"#,
    )
    .unwrap();
    assert_eq!(
        (v(&doc, "r[1].a", "value"), v(&doc, "r[2].a", "value")),
        (2.0, 3.0)
    );
    assert_eq!(
        (v(&doc, "r[1].b", "value"), v(&doc, "r[2].b", "value")),
        (2.0, 4.0)
    );
}

/// A `for` holding sequences whose lengths follow values, beside a
/// literal, iterates over each sequence's entries in its place, as many
/// as it has now (REPEATS-2.1, #3015).
#[test]
fn a_for_splices_sequences_whose_lengths_change() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><mathInput name="m" prefill="0"/>
        <setup><sequence name="s" length="$n"/><sequence name="s10" length="$m" from="10"/></setup>
        <p name="p"><repeat for="0 $s $s10" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
        <p name="q"><repeat for="$s 7" valueName="v"><number>2$v</number></repeat></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(1, 0), (2, 1), (3, 2)");
    assert_eq!(text(&doc, "q"), "2, 4, 14");
    type_into(&mut doc, "n", "0");
    assert_eq!(text(&doc, "p"), "(1, 0)");
    assert_eq!(text(&doc, "q"), "14");
    type_into(&mut doc, "m", "2");
    assert_eq!(text(&doc, "p"), "(1, 0), (2, 10), (3, 11)");
    type_into(&mut doc, "n", "1");
    assert_eq!(text(&doc, "p"), "(1, 0), (2, 1), (3, 10), (4, 11)");
    assert_eq!(text(&doc, "q"), "2, 14");
}
