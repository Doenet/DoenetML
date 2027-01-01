//! An attribute a reader decides, read from an input by any chain of
//! references, is an info at load, there for good (DIAGNOSTICS-2.9,
//! #5180): a function's `domain`, a `<round>`'s `numDecimals`, an
//! `<extractMath>`'s `operandNumber` and `argumentNumber`, a
//! `<functionIterates>`' `numIterates`, and its `function` where its
//! function or initial value is from an input.

mod common;

use cells_core::testing::test_utils::load;

/// The attributes the infos of `src` are at, in order.
fn infos_at(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| format!("{:?}", d.kind) == "Info" && !d.code.starts_with("doenet-a"))
        .filter_map(|d| d.attribute.clone())
        .collect()
}

#[test]
fn an_attribute_from_an_input_is_an_info_at_load() {
    let cases: [(&str, &[&str]); 7] = [
        (
            r#"<mathInput name="b" prefill="1"/><setup><function name="f" domain="[0,$b]">x^2</function></setup><p>$$f(2)</p>"#,
            &["domain"],
        ),
        (
            r#"<mathInput name="d" prefill="[0,1]"/><setup><interval name="i">$d</interval><function name="f" domain="$i">x^2</function></setup><p>$$f(5)</p>"#,
            &["domain"],
        ),
        (
            r#"<mathInput name="n" prefill="2"/><p><round numDecimals="$n">3.14159</round></p>"#,
            &["numDecimals"],
        ),
        (
            r#"<math name="e">f(x)+g(y)</math><mathInput name="k" prefill="1"/><p><extractMath type="operand" operandNumber="$k">$e</extractMath><extractMath type="functionArgument" argumentNumber="$k">f(x,y)</extractMath></p>"#,
            &["operandNumber", "argumentNumber"],
        ),
        (
            r#"<mathInput name="n" prefill="2"/><setup><function name="f">2x</function><functionIterates name="fi" function="$f" initialValue="1" numIterates="$n"/></setup><p>$fi.iterates</p>"#,
            &["numIterates"],
        ),
        (
            r#"<mathInput name="u" prefill="(1,1)"/><setup><function name="f" variables="u v">(v, u+v)</function><functionIterates name="fi" function="$f" initialValue="$u" numIterates="2"/></setup><p>$fi.iterates</p>"#,
            &["function"],
        ),
        // A function's formula a reader changes leaves its sizes as they
        // load: only the count is the reader's (saving.md).
        (
            r#"<mathInput name="a" prefill="1"/><mathInput name="n" prefill="2"/><setup><function name="f">$a x</function><functionIterates name="fi" function="$f" initialValue="1" numIterates="$n"/></setup><p>$fi.iterates</p>"#,
            &["numIterates"],
        ),
    ];
    for (src, want) in cases {
        assert_eq!(infos_at(src), want, "{src}");
    }
    // Written, or from what no reader changes: none.
    assert!(infos_at(r#"<math name="n">1</math><p><round numDecimals="$n">3.14159</round><round numDecimals="2">3.14159</round></p>"#).is_empty());
}

/// A segment's `midpointOffset` a reader can make no number, and a
/// parabola's points a reader can stand above one another, are infos at
/// load, as are dragged points that stand so at the load; a slider of
/// numbers gives none (lineSegment.md, parabola.no-parabola,
/// DIAGNOSTICS-2.9, #5180).
#[test]
fn a_shape_a_reader_can_leave_blank_is_an_info_at_load() {
    let cases: [(&str, &[&str]); 4] = [
        (
            r#"<graph><point name="P">(0,0)</point><lineSegment midpoint="$P" slope="0" length="4" midpointOffset="$o"/></graph><mathInput name="o" prefill="0"/>"#,
            &["midpointOffset"],
        ),
        (
            r#"<graph><point name="P">(0,0)</point><lineSegment midpoint="$P" slope="0" length="4" midpointOffset="$o"/></graph><slider name="o" from="-1" to="1" step="0.5"/>"#,
            &[],
        ),
        (
            r#"<mathInput name="mi"/><graph><point name="V" x="$mi" y="1"/><parabola vertex="$V"/><parabola through="$V (3,4)"/></graph>"#,
            // The point's `x` and the vertex are positions read from the
            // input (DIAGNOSTICS-2.9); the through points may stand above
            // one another.
            &["x", "vertex", "through"],
        ),
        (
            r#"<graph><point name="A">(1,2)</point><point name="B">(1,3)</point><parabola through="$A $B"/></graph>"#,
            // Above one another at the load (#3949).
            &["through"],
        ),
    ];
    for (src, want) in cases {
        assert_eq!(infos_at(src), want, "{src}");
    }
}

/// A circle's `radius` and a line's `slope` a reader can clear, and a
/// point's grid settings, are infos at load, at the attribute that reads
/// them, the grid's on its constraint; a slider of valid values gives
/// none (circle.md, line.md, point.md, DIAGNOSTICS-2.9, #5180).
#[test]
fn a_setting_a_reader_can_clear_is_an_info_at_load() {
    let cases: [(&str, &[&str]); 5] = [
        (
            r#"<mathInput name="r"/><graph><circle radius="$r"/></graph>"#,
            &["radius"],
        ),
        (
            r#"<slider name="r" from="1" to="3"/><graph><circle radius="$r"/></graph>"#,
            &[],
        ),
        (
            r#"<mathInput name="m"/><graph><line through="(1,2)" slope="$m"/></graph>"#,
            &["slope"],
        ),
        (
            r#"<mathInput name="d" prefill="0"/><graph><point>(1.2,2.9)<constrainToGrid dx="$d" dy="2"/></point></graph>"#,
            &["dx"],
        ),
        (
            r#"<mathInput name="t" prefill="0.2"/><graph><point>(1.5,3.9)<attractToGrid xThreshold="$t"/></point></graph>"#,
            &["xThreshold"],
        ),
    ];
    for (src, want) in cases {
        assert_eq!(infos_at(src), want, "{src}");
    }
}

/// A number an input's `bindValueTo` names is what a reader sets: a count
/// read from it is an info at load, as one read from the input is
/// (attributes.md, DIAGNOSTICS-2.9, #5180).
#[test]
fn a_count_from_a_number_an_input_sets_is_an_info_at_load() {
    assert_eq!(
        infos_at(
            r#"<number name="n">2</number><mathInput name="mi" bindValueTo="$n"/><setup><function name="f">2x</function><functionIterates name="it" function="$f" initialValue="1" numIterates="$n"/></setup><p>$it.iterates</p>"#
        ),
        ["numIterates"]
    );
    // A number no input sets is no reader's.
    assert_eq!(
        infos_at(
            r#"<number name="n">2</number><setup><function name="f">2x</function><functionIterates name="it" function="$f" initialValue="1" numIterates="$n"/></setup><p>$it.iterates</p>"#
        ),
        [""; 0]
    );
}

/// An index found by an `<indexOf>` among values, or of a target, a
/// reader enters may be 0, which names nothing: an info at load at the
/// reference; one among values written is none (DIAGNOSTICS-2.9, #5180).
#[test]
fn an_index_an_index_of_finds_among_what_a_reader_enters_is_an_info_at_load() {
    let codes = |src: &str| -> Vec<&'static str> {
        let doc = load(src).unwrap();
        doc.diagnostics()
            .iter()
            .map(|d| d.code)
            .filter(|c| !c.starts_with("doenet-a"))
            .collect()
    };
    for src in [
        r#"<mathInput name="a" prefill="1"/><mathInput name="b" prefill="2"/><list name="l">5 6 7</list><indexOf name="i" target="2">$a $b</indexOf><p name="p">$l[$i]</p>"#,
        r#"<mathInput name="a" prefill="2"/><list name="l">5 6 7</list><indexOf name="i" target="$a">1 2 3</indexOf><p name="p">$l[$i]</p>"#,
    ] {
        assert_eq!(codes(src), ["doenet-i0054"], "{src}");
        let doc = load(src).unwrap();
        assert_eq!(common::text(&doc, "p"), "6", "{src}");
    }
    assert_eq!(
        codes(
            r#"<list name="l">5 6 7</list><indexOf name="i" target="2">1 2 3</indexOf><p name="p">$l[$i]</p>"#
        ),
        [""; 0]
    );
}
