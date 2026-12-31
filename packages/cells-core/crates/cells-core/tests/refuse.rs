//! Refusal: a request whose inverse would write a value that reaches the
//! requested cell along more than one path is refused, and the build warns
//! of the prop.

use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest, Request};

fn codes(doc: &Document) -> Vec<&'static str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

fn drag(doc: &mut Document, name: &str, x: f64, y: f64) -> usize {
    let cells = [doc.cell(name, "x").unwrap(), doc.cell(name, "y").unwrap()];
    doc.request_points(&[PointRequest {
        cells,
        values: [x, y],
    }])
    .dropped
    .len()
}

#[test]
fn a_value_that_feeds_both_operands_is_refused_and_warned() {
    // `min(n, n + 1)`: the inverse would write `n` holding the other `n`
    // still.
    let mut doc = load(
        r#"<numberInput name="n" value="2"/><graph><point name="p" x="min($n, $n + 1)" y="0"/></graph>"#,
    )
    .unwrap();
    assert!(
        codes(&doc).contains(&"cells-request-reaches-its-source-twice"),
        "{:?}",
        doc.diagnostics()
    );
    let before = doc.cells.clone();
    assert_eq!(drag(&mut doc, "p", 9.0, 1.0), 1);
    assert_eq!(doc.value("n", "value"), Some(2.0));
    let bits = |c: &[f64]| c.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&doc.cells), bits(&before));
}

#[test]
fn a_value_reaching_its_cell_through_another_cell_is_refused() {
    // As the golden `ops` document: `i = a + n`, with `a` computed from `n`.
    let mut doc = load(
        r#"<numberInput name="n" value="1"/><number name="a">$n + 1</number>
           <graph><point name="p" x="$a + $n" y="0"/></graph>"#,
    )
    .unwrap();
    let cell = doc.cell("p", "x").unwrap();
    let tick = doc.request(&[Request { cell, value: 7.0 }]);
    assert_eq!(tick.dropped.len(), 1);
    assert_eq!(doc.value("n", "value"), Some(1.0));
}

#[test]
fn values_from_different_sources_are_not_refused() {
    // `min($k, $n)` writes `k`, and lands.
    let mut doc = load(
        r#"<number name="k">2</number><numberInput name="n" value="3"/><graph><point name="p" x="min($k, $n)" y="0"/></graph>"#,
    )
    .unwrap();
    assert!(
        !codes(&doc).contains(&"cells-request-reaches-its-source-twice"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(drag(&mut doc, "p", 1.0, 0.0), 0);
    assert_eq!(doc.value("k", "value"), Some(1.0));
}

#[test]
fn a_chain_through_one_path_is_not_refused() {
    let mut doc = load(
        r#"<numberInput name="n" value="1"/><number name="a">$n + 1</number>
           <graph><point name="p" x="2 * $a" y="0"/></graph>"#,
    )
    .unwrap();
    assert_eq!(drag(&mut doc, "p", 10.0, 0.0), 0);
    assert_eq!(doc.value("n", "value"), Some(4.0));
}

#[test]
fn a_point_is_refused_whole_when_one_coordinate_is() {
    // The point's y alone would land; a drag moves the point together, as
    // the current core fails the whole update when one coordinate fails.
    let mut doc = load(
        r#"<numberInput name="n" value="2"/><numberInput name="m" value="0"/>
           <graph><point name="p" x="min($n, $n + 1)" y="$m"/></graph>"#,
    )
    .unwrap();
    assert_eq!(drag(&mut doc, "p", 9.0, 5.0), 1);
    assert_eq!(doc.value("m", "value"), Some(0.0));
}

#[test]
fn an_operator_with_no_inverse_is_listed() {
    // ADR 0016's listing: a request reaching `pow` is dropped. A drag
    // through such a value is ordinary, so the load says nothing of the
    // point; an input bound to it can never write, a warning (#3178).
    let mut doc = load(
        r#"<numberInput name="n" value="2"/><graph><point name="p" x="$n^2" y="0"/></graph>
           <number name="sq">$n^2</number><mathInput name="mi">$sq</mathInput>"#,
    )
    .unwrap();
    let codes = codes(&doc);
    assert!(
        !codes.contains(&"cells-request-meets-no-inverse"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(
        codes
            .iter()
            .filter(|&&c| c == "cells-request-lands-nowhere")
            .count(),
        1,
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(drag(&mut doc, "p", 9.0, 0.0), 1);
}

/// A point at a line's intercepts (`docs/reference/line.mdx:445`,
/// CORE-REQUESTS row 35) loads with no warning, and a drag of it changes
/// nothing, as on the current core, where an intercept has no inverse.
#[test]
fn a_point_at_a_lines_intercept_loads_quietly_and_stays() {
    let mut doc = load(
        r#"<graph><line name="line1" through="(-8,-2) (4,4)"/><point name="p">($line1.xIntercept,0)</point><point name="q">(0,$line1.yIntercept)</point></graph>"#,
    )
    .unwrap();
    assert!(
        !codes(&doc).iter().any(|c| c.starts_with("cells")),
        "{:?}",
        codes(&doc)
    );
    drag(&mut doc, "p", -6.0, 0.0);
    drag(&mut doc, "q", 0.0, 5.0);
    assert_eq!(doc.value("line1", "xIntercept"), Some(-4.0));
    assert_eq!(doc.value("line1", "yIntercept"), Some(2.0));
    assert_eq!(doc.value("p", "x"), Some(-4.0));
}

/// Two inputs bound to one fixed math, one by its content and one by its
/// `bindValueTo`: a binding that can never write is warned at each (#3178).
#[test]
fn each_input_bound_to_a_fixed_math_is_warned() {
    let doc = cells_core::testing::test_utils::load(
        r#"<math name="f" fixed>1</math><mathInput name="mf">$f</mathInput><mathInput name="mg" bindValueTo="$f"/>"#,
    )
    .unwrap();
    let warned = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-request-lands-nowhere")
        .count();
    assert_eq!(warned, 2, "{:?}", doc.diagnostics());
}

#[test]
fn a_product_of_two_changeable_values_leaves_its_coordinate() {
    // INTERACTION-2.2: neither value is the one to write (#3608), so the
    // coordinate stays and the other one lands, with no diagnostic.
    for x in ["$a $b", "$a / $b", "3 / $a * $b", "$a * $a"] {
        let mut doc = load(&format!(
            r#"<numberInput name="a" value="2"/><numberInput name="b" value="4"/><numberInput name="m" value="0"/>
            <graph><point name="p" x="{x}" y="$m"/></graph>"#
        ))
        .unwrap();
        // The position read from the inputs is an info of its own
        // (DIAGNOSTICS-2.9).
        assert!(
            !codes(&doc)
                .iter()
                .any(|c| c.starts_with("cells-") && *c != "cells-position-from-input"),
            "{x}: {:?}",
            doc.diagnostics()
        );
        drag(&mut doc, "p", 12.0, 5.0);
        assert_eq!(doc.value("a", "value"), Some(2.0), "{x}");
        assert_eq!(doc.value("b", "value"), Some(4.0), "{x}");
        assert_eq!(doc.value("m", "value"), Some(5.0), "{x}");
    }
    // Past a fixed number, the one changeable value takes it.
    for x in ["$k $a", "$a $k", "$a / $k"] {
        let mut doc = load(&format!(
            r#"<number name="k" fixed>2</number><numberInput name="a" value="2"/>
            <graph><point name="p" x="{x}" y="0"/></graph>"#
        ))
        .unwrap();
        assert_eq!(drag(&mut doc, "p", 12.0, 0.0), 0, "{x}");
        assert_eq!(doc.value("p", "x"), Some(12.0), "{x}");
    }
}

#[test]
fn a_changeable_value_beside_a_formula_that_cant_be_undone_isnt_written() {
    // `$c` isn't the one changeable value of these (INTERACTION-2.2).
    for (s, x) in [
        ("", "$a + $b + $c"),
        ("", "$c + $a + $b"),
        ("", "$a $b $c"),
        ("", "$a^2 + $c"),
        ("", "sin($a) + $c"),
        ("", "$a $b + $c"),
        (r#"<number name="s">$a + $b</number>"#, "$s + $c"),
        (r#"<number name="s">$a^2</number>"#, "$c - $s"),
    ] {
        let mut doc = load(&format!(
            r#"<numberInput name="a" value="2"/><numberInput name="b" value="4"/><numberInput name="c" value="1"/>{s}
            <graph><point name="p" x="{x}" y="0"/></graph>"#
        ))
        .unwrap();
        drag(&mut doc, "p", 60.0, 0.0);
        for (name, value) in [("a", 2.0), ("b", 4.0), ("c", 1.0)] {
            assert_eq!(doc.value(name, "value"), Some(value), "{x}: {name}");
        }
    }
    // Held, the formula is a constant, and `$c` takes it.
    let mut doc = load(
        r#"<numberInput name="a" value="2"/><numberInput name="b" value="4"/><numberInput name="c" value="1"/>
        <number name="s" fixed>$a + $b</number><graph><point name="p" x="$s + $c" y="0"/></graph>"#,
    )
    .unwrap();
    assert_eq!(drag(&mut doc, "p", 60.0, 0.0), 0);
    assert_eq!(doc.value("c", "value"), Some(54.0));
}

/// A sum over a repeat is a changeable value beside another (#5926): a drag
/// that leaves the coordinate where it was asked doesn't write the other.
#[test]
fn a_changeable_value_beside_a_sum_over_a_repeat_isnt_written() {
    let repeat = r#"<setup><repeatForSequence name="r" from="1" to="5" valueName="d"><number>floor($p/(25$d))</number></repeatForSequence></setup>"#;
    let items = r#"<setup><list name="r">$p 3</list></setup>"#;
    for before in [repeat, items] {
        for s in [
            r#"<number name="s">sum($r)</number>"#,
            r#"<sum name="s">$r</sum>"#,
            r#"<mean name="s">$r</mean>"#,
            r#"<max name="s">$r</max>"#,
            r#"<count name="c">$r</count><number name="s">$p^2</number>"#,
        ] {
            for y in ["100$s/$n", "$s + $n", "$n - $s", "$n $s", "2 + 3$n $s"] {
                let mut doc = load(&format!(
                    r#"<number name="p">60</number><number name="n">5</number>{before}{s}
                    <number name="y">{y}</number><graph><point name="P" x="$p" y="$y"/></graph>"#
                ))
                .unwrap();
                let y0 = doc.value("P", "y").unwrap();
                drag(&mut doc, "P", 95.71, y0);
                assert_eq!(doc.value("p", "value"), Some(95.71), "{s} {y}");
                assert_eq!(doc.value("n", "value"), Some(5.0), "{s} {y}");
                drag(&mut doc, "P", 95.71, y0 + 7.0);
                assert_eq!(doc.value("n", "value"), Some(5.0), "{s} {y}");
            }
        }
    }
    // A sum over constants is a constant, and `$n` takes the change.
    let mut doc = load(
        r#"<number name="n">5</number><setup><repeatForSequence name="r" from="1" to="3" valueName="d"><number>2$d</number></repeatForSequence></setup>
        <number name="s">sum($r)</number><graph><point name="P" x="$s + $n" y="0"/></graph>"#,
    )
    .unwrap();
    drag(&mut doc, "P", 20.0, 0.0);
    assert_eq!(doc.value("n", "value"), Some(8.0));
}

/// Whether `$n`, beside `$s`, takes a drag of `$s + $n` by 1.
fn takes_beside(s: &str) -> bool {
    let mut doc = load(&format!(
        r#"<number name="p">5</number><number name="n">5</number>{s}
        <graph><point name="P" x="$s + $n" y="0"/></graph>"#
    ))
    .unwrap();
    let x = doc
        .value("P", "x")
        .unwrap_or_else(|| panic!("{s}: {:?}", doc.diagnostics()));
    drag(&mut doc, "P", x + 1.0, 0.0);
    assert_eq!(doc.value("p", "value"), Some(5.0), "{s}");
    match doc.value("n", "value") {
        Some(6.0) => true,
        Some(5.0) => false,
        n => panic!("{s}: {n:?}"),
    }
}

/// Beside a value computed from another, `$n` isn't the one changeable
/// value, whatever computes it (#5926); beside one drawn or selected, or
/// computed from literals alone, it is, and beside the entry of a fixed
/// list an index picks (INTERACTION-2.2).
#[test]
fn a_changeable_value_beside_a_computed_value() {
    for s in [
        r#"<list name="l">$p 3</list><sum name="s">$l</sum>"#,
        r#"<number name="s"><conditionalContent><case condition="$p > 3">1</case><else>2</else></conditionalContent></number>"#,
        r#"<boolean name="b">$p > 3</boolean><number convertBoolean name="s">$b</number>"#,
        r#"<function name="f">x^2</function><number name="s">$$f($p)</number>"#,
        r#"<polygon name="g" vertices="(0,0) ($p,0) (0,1)"/><number name="s">$g.area</number>"#,
        r#"<point name="Q" x="$p" y="0"/><line name="l" through="$Q (0,1)"/><number name="s">$l.slope</number>"#,
        r#"<clampNumber name="s" lowerValue="$p" upperValue="20">3</clampNumber>"#,
    ] {
        assert!(!takes_beside(s), "{s}");
    }
    for s in [
        r#"<selectFromSequence name="s" from="1" to="4"/>"#,
        r#"<selectRandomNumbers name="s" from="1" to="4"/>"#,
        r#"<sampleRandomNumbers name="s" from="1" to="4"/>"#,
        r#"<sum name="s">4 3</sum>"#,
        r#"<list name="l" fixed>1 2 3 4 5 6 7 8</list><number name="s">$l[$p]</number>"#,
        r#"<number name="s" fixed>4</number>"#,
        r#"<repeatForSequence name="r" from="1" to="3" valueName="d"><number>2$d</number></repeatForSequence><sum name="s">$r</sum>"#,
    ] {
        assert!(takes_beside(s), "{s}");
    }
}

/// A select shows one option, so a value every option reads reaches what
/// reads the select once (INTERACTION-1.1, CHOICES-1.5).
#[test]
fn a_value_every_option_reads_is_not_refused() {
    for made in [
        r#"<select name="s"><option><number name="g" extend="$a"/></option><option><number name="g" extend="$a"/></option></select><mathInput name="m" bindValueTo="$s.g"/>"#,
        r#"<select name="s"><option><graph name="g" xMin="$a"/></option><option><graph name="g" xMin="$a + 1"/></option></select><graph name="u" extend="$s.g"><point/></graph><mathInput name="m" bindValueTo="$u.xMin"/>"#,
    ] {
        let mut doc = load(&format!(r#"<number name="a">-3</number>{made}"#)).unwrap();
        assert!(
            !codes(&doc).contains(&"cells-request-reaches-its-source-twice"),
            "{:?}",
            doc.diagnostics()
        );
        let cell = doc.cell("m", "value").unwrap();
        assert_eq!(
            doc.request(&[Request { cell, value: 7.0 }]).dropped.len(),
            0
        );
        assert_eq!(doc.value("m", "value"), Some(7.0));
    }
    // One option that reads it twice still is.
    let doc = load(
        r#"<number name="a">2</number><select name="s"><option><number name="g">min($a, $a + 1)</number></option><option><number name="g">min($a, $a + 1)</number></option></select><graph><point x="$s.g" y="0"/></graph>"#,
    )
    .unwrap();
    assert!(codes(&doc).contains(&"cells-request-reaches-its-source-twice"));
}
