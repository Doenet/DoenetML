//! What a copied container holds is drawn as its original is, though none of
//! it has an element of its own: what the view reads from the element, it
//! reads from the one it was made from (COPIES-1.1).

use cells_core::Document;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;
mod common;
use common::type_into;

/// What [`drawn`] gives of what `id` holds.
fn walk(tree: &Value, id: &str, ty: &str, props: &[&str], out: &mut Vec<Vec<Value>>) {
    let e = &tree["elements"][id];
    if e["type"] == ty {
        out.push(
            (props.iter())
                .map(|p| e["properties"].pointer(p).cloned().unwrap_or_default())
                .collect(),
        );
    }
    for c in e["children"].as_array().into_iter().flatten() {
        if c.is_number() {
            walk(tree, &c.to_string(), ty, props, out);
        }
    }
}

/// `props` of every element of type `ty` that `src` draws, in order.
fn drawn(src: &str, ty: &str, props: &[&str]) -> Vec<Vec<Value>> {
    drawn_in(&load(src).unwrap(), ty, props)
}

/// [`drawn`], of `doc` as it is.
fn drawn_in(doc: &Document, ty: &str, props: &[&str]) -> Vec<Vec<Value>> {
    let mut view = View::new(doc, DisplayFlags::default(), Default::default());
    let tree = serde_json::to_value(view.tree(doc)).unwrap();
    let mut out = Vec::new();
    walk(&tree, "0", ty, props, &mut out);
    out
}

/// `body` in a group, and a copy of the group: each is drawn alike. What the
/// original draws.
fn original_and_copy(body: &str, ty: &str, props: &[&str]) -> Vec<Vec<Value>> {
    let src = format!(r#"<group name="g">{body}</group><group copy="$g"/>"#);
    let mut all = drawn(&src, ty, props);
    let copied = all.split_off(all.len() / 2);
    assert_eq!(all, copied, "{src}");
    all
}

#[test]
fn a_graph_keeps_its_axis_labels() {
    let labels = original_and_copy(
        "<graph><xLabel>r</xLabel><yLabel>s</yLabel></graph>",
        "graph",
        &["/xLabel", "/yLabel"],
    );
    assert_eq!(labels, [["r", "s"]]);
}

#[test]
fn an_extend_keeps_the_settings_it_writes() {
    let shown = original_and_copy(
        r#"<angle name="a">1.39372582</angle><angle extend="$a" displayDigits="5"/>
        <angle extend="$a" inDegrees/>"#,
        "angle",
        &["/latex"],
    );
    assert_eq!(shown, [["1.39"], ["1.3937"], ["79.85^\\circ"]]);
}

#[test]
fn a_section_keeps_the_styles_it_defines() {
    let colors = original_and_copy(
        r#"<section><setup><styleDefinition markerColor="green"/></setup>
        <graph><point>(1,2)</point></graph></section>"#,
        "point",
        &["/selectedStyle/markerColor"],
    );
    assert_eq!(colors, [["green"]]);
}

/// A section that defines none has those of where its copy is.
#[test]
fn a_section_that_defines_no_style_has_those_around_its_copy() {
    let colors = drawn(
        r#"<section><setup><styleDefinition markerColor="red"/></setup>
        <group name="g"><section><graph><point>(1,2)</point></graph></section></group></section>
        <group copy="$g"/>"#,
        "point",
        &["/selectedStyle/markerColorWord"],
    );
    assert_eq!(colors, [["red"], ["blue"]]);
}

#[test]
fn a_math_input_keeps_the_strings_its_prefill_is_shown_with() {
    let latex = original_and_copy(
        r#"<mathInput removeStrings="$" prefill="$100"/>"#,
        "mathInput",
        &["/latex"],
    );
    assert_eq!(latex, [["\\$ 100"]]);
}

/// Types `latex` in the math input `name`.
fn type_in(doc: &mut Document, name: &str, latex: &str) {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("no {name}"));
    let value = doc.parse_math_for(c, latex).ok().unwrap();
    let cell = doc.prop_cells(c, "expr").unwrap()[0];
    doc.request(&[cells_core::Request { cell, value }]);
}

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(
        doc.resolve_path(name)
            .unwrap_or_else(|| panic!("no {name}")),
    )
}

/// In a copied container, what extends a section is that section again, as
/// in the source: what a reader changes in either is changed in both
/// (COPIES-1.4), also where the section is not copied (COPIES-1.6), in a
/// repeat or a select in it, and in a copy of the copy.
#[test]
fn an_extend_in_a_copied_container_follows_its_source() {
    let input = r#"<mathInput name="mi" prefill="1"/>"#;
    let repeat = format!(r#"<repeat name="r" for="1">{input}</repeat>"#);
    let select = format!(r#"<select name="k"><option>{input}</option></select>"#);
    for (held, path) in [
        (input.to_string(), "mi"),
        (repeat, "r[1].mi"),
        (select, "k.mi"),
    ] {
        for copy in ["copy", "copyWithState"] {
            let mut doc = load(&format!(
                r#"<group name="g"><section name="s">{held}</section><section name="t" extend="$s"/>
                <p name="p">$s.{path} $t.{path}</p></group>
                <group name="h" {copy}="$g"/><group name="i" {copy}="$h"/>"#
            ))
            .unwrap();
            type_in(&mut doc, &format!("h.t.{path}"), "x");
            type_in(&mut doc, &format!("i.s.{path}"), "y");
            let all = ["g.p", "h.p", "i.p"].map(|p| shown(&doc, p));
            assert_eq!(all, ["1 1", "x x", "y y"], "{copy} {path}");
        }
    }
    let mut doc = load(&format!(
        r#"<section name="s">{input}</section><group name="g"><section name="t" extend="$s"/></group>
        <group name="h" copy="$g"/><section name="c" copy="$g.t"/><p name="p">$s.mi $h.t.mi $c.mi</p>"#
    ))
    .unwrap();
    type_in(&mut doc, "h.t.mi", "x");
    assert_eq!(shown(&doc, "p"), "x x 1");
}

/// Each of these crashed the core: a name a case declares, read in an
/// iteration; an iteration in error read by index; a style number each
/// iteration gives; and a cobweb's label beside a function.
#[test]
fn a_copy_of_each_of_these_is_made() {
    let case = r#"<repeat name="r" for="1 2" valueName="v"><conditionalContent><case condition="true">
        <number name="n">$v+3</number></case></conditionalContent></repeat><p name="p">$r[2].n</p>"#;
    let bad = r#"<sequence name="s" length="$m"/><repeat name="r" for="1">$s</repeat><p name="p">a$r[1][2]</p>"#;
    let styled = r#"<graph><repeat name="r" for="1 2" valueName="v"><line name="l" styleNumber="$v"/></repeat></graph>
        <p name="p">$r[2].l.styleNumber</p>"#;
    let cobweb = r#"<graph><function name="f">x/2</function><cobwebPolyline name="c" function="$f"><label>w</label>
        </cobwebPolyline></graph><p name="p">$c.label</p>"#;
    for (held, shows) in [(case, "5"), (bad, "a＿"), (styled, "2"), (cobweb, "w")] {
        for copy in ["copy", "extend"] {
            let doc = load(&format!(
                r#"<mathInput name="m" prefill="2"/><group name="g">{held}</group><group name="h" {copy}="$g"/>"#
            ))
            .unwrap();
            assert_eq!(shown(&doc, "h.p"), shows, "{copy} {held}");
        }
    }
}

/// A copy, in a case shown later, of what a copied container holds starts
/// as it is written, whatever the reader did to either (COPIES-1.1); a
/// reference in it stays live (COPIES-1.6); one with state starts there
/// (COPIES-1.2).
#[test]
fn a_copy_made_later_of_a_copied_part_starts_as_written() {
    let mut doc = load(
        r#"<section name="s"><mathInput name="mi" prefill="1"/><math name="m">$mi+2</math></section>
        <section name="c" copy="$s"/><booleanInput name="b"/>
        <conditionalContent name="cc"><case condition="$b"><mathInput name="x" copy="$c.mi"/>
        <mathInput name="y" copyWithState="$c.mi"/><p name="p">$x $y <math copy="$c.m"/></p></case></conditionalContent>"#,
    )
    .unwrap();
    type_in(&mut doc, "c.mi", "7");
    let cell = doc
        .prop_cells(doc.resolve_path("b").unwrap(), "value")
        .unwrap()[0];
    let value = 1.0;
    doc.request(&[cells_core::Request { cell, value }]);
    assert_eq!(shown(&doc, "p"), "1 7 7 + 2");
}

/// What an attribute or an index written in a copied container computes
/// reads what is copied with it (COPIES-1.4), in a copy of the copy too.
#[test]
fn a_copy_computes_its_own_indices_and_calls() {
    let mut doc = load(
        r#"<module name="g"><setup><list name="l" type="number">10 20 30</list><function name="f">(2x,x)</function>
        <function name="h" variables="u v">(v, u+v)</function>
        <functionIterates name="fi" function="$h" initialValue="(1,1)" numIterates="2"/></setup>
        <mathInput name="mi" prefill="1"/><number name="n">$mi</number><point name="P" coords="$$f($n)"/>
        <group name="r"><number name="k">$n+4</number><number>2</number></group><list name="w">$r</list>
        <p name="p">$l[$n+1] $P $w $fi.finalIterate</p></module>
        <module name="c" copy="$g"/><module name="d" copy="$c"/><module name="e" extend="$g"/>"#,
    )
    .unwrap();
    let all = |doc: &Document| ["g.p", "c.p", "d.p", "e.p"].map(|p| shown(doc, p));
    let (one, two) = ("20 (2, 1) 52 (2, 3)", "30 (4, 2) 62 (2, 3)");
    assert_eq!(all(&doc), [one, one, one, one]);
    type_in(&mut doc, "c.mi", "2");
    assert_eq!(all(&doc), [one, two, one, one]);
}

/// A copy, or an extend, of a graph that extends another, each copied
/// together, keeps the style the one between writes (INHERITANCE-1.7).
#[test]
fn a_copied_copy_keeps_the_style_its_source_was_given() {
    let doc = load(
        r#"<module name="g"><graph name="a"><point name="B"/></graph><graph name="s" extend="$a" styleNumber="3"/>
        <graph name="t" copy="$s"/><graph name="u" extend="$s"/>
        <p name="p">$a.B.styleNumber $s.B.styleNumber $t.B.styleNumber $u.B.styleNumber</p></module>
        <module name="c" copy="$g"/>"#,
    )
    .unwrap();
    assert_eq!([shown(&doc, "g.p"), shown(&doc, "c.p")], ["1 3 3 3"; 2]);
}

/// A link's address and the text a blank cell is prefilled with.
#[test]
fn a_link_and_a_cell_keep_what_their_element_writes() {
    let link = r#"<p><ref to="https://doenet.org">a</ref></p>"#;
    let url = original_and_copy(link, "ref", &["/url"]);
    assert_eq!(url, [["https://doenet.org"]]);
    let cell = r#"<tabular><row><cell prefill="A"/></row></tabular>"#;
    assert_eq!(original_and_copy(cell, "cell", &["/text"]), [["A"]]);
}

/// An entry of a sort of components, in a list in a case, is found by the
/// sort's order: a path that named itself overflowed the stack.
#[test]
fn a_list_in_a_case_holds_an_entry_of_a_sort_of_components() {
    let doc = load(
        r#"<conditionalContent condition="true"><sort name="s" sortByProp="atomicNumber"><atom symbol="O"/><atom symbol="N"/></sort>
        <p name="p"><list name="l">$s[1]</list> $l[1].name</p></conditionalContent>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "\\text{N} Nitrogen");
}

/// What an element writes is read back from its copy, though its owner plans
/// it (an award), or it is made of another (COPIES-1.1).
#[test]
fn what_it_writes_is_read_back() {
    for (body, want) in [
        (
            r#"<answer><award name="a" symbolicEquality matchPartial>x</award></answer>
            <p>$a.symbolicEquality $a.matchPartial $a.matchBlanks</p>"#,
            vec![true, true, false],
        ),
        (
            r#"<answer name="a">x</answer><answer name="b" extend="$a" disabled/>
            <p>$a.disabled $b.disabled</p>"#,
            vec![false, true],
        ),
        (
            r#"<graph name="a" fixAxes/><graph name="b" copy="$a" fixAxes="false"/>
            <p>$a.fixAxes $b.fixAxes</p>"#,
            vec![true, false],
        ),
        (
            r#"<p><tally name="a"><boolean>true</boolean><boolean>false</boolean></tally>
            $a.categories[1] $a.categories[2]</p>"#,
            vec![false, true],
        ),
    ] {
        let shown = original_and_copy(body, "boolean", &["/value"]);
        let want: Vec<_> = want.into_iter().map(|v| vec![Value::from(v)]).collect();
        assert_eq!(shown, want, "{body}");
    }
    let words = original_and_copy(
        r#"<graph><lineSegment name="a" lineWidth="1" lineStyle="dashed"/></graph>
        <p>$a.styleDescription</p>"#,
        "text",
        &["/value"],
    );
    assert_eq!(words, [["thin dashed blue"]]);
}

/// A setting read from a value follows the one copied with it.
#[test]
fn a_setting_read_from_a_value_is_each_one_s_own() {
    let src = r#"<group name="g"><mathInput name="n" prefill="3"/><graph>
        <line lineWidth="$n"/><text draggable="$n > 2">a</text></graph></group><group copy="$g"/>"#;
    let mut d = load(src).unwrap();
    type_into(&mut d, "n", "1");
    let widths = drawn_in(&d, "line", &["/selectedStyle/lineWidth"]);
    assert_eq!(widths, [[1.0], [3.0]]);
    let drags = drawn_in(&d, "text", &["/draggable"]);
    assert_eq!(drags, [[false], [true]]);
}

/// A repeat or a choice made by `extend` of another copied with it is one
/// with the copy's own (COPIES-1.4), as a group so made is: what was typed
/// in either was in one alone.
#[test]
fn an_extend_in_it_is_one_with_what_was_copied_with_it() {
    for (made, at) in [
        (
            r#"<repeat for="1 2" name="a"><mathInput name="m"/></repeat><repeat name="b" extend="$a"/>"#,
            "[1]",
        ),
        (
            r#"<select name="a"><option><mathInput name="m"/></option></select><select name="b" extend="$a"/>"#,
            "",
        ),
        (
            r#"<conditionalContent name="a"><case condition="true"><mathInput name="m"/></case></conditionalContent>
            <conditionalContent name="b" extend="$a"/>"#,
            "",
        ),
    ] {
        for copy in ["copy", "copyWithState"] {
            let src = format!(
                r#"<group name="g">{made}<p name="p">$a{at}.m,$b{at}.m</p><p name="q">$a</p></group><group name="c" {copy}="$g"/>"#
            );
            let mut d = load(&src).unwrap();
            type_into(&mut d, &format!("c.b{at}.m"), "x");
            let now = ["g.p", "c.p"].map(|p| d.rendered_text(d.resolve_path(p).unwrap()));
            assert_eq!(now, ["＿,＿", "x,x"], "{src}");
            // So is one shown by its name alone.
            let shown = d.rendered_text(d.resolve_path("c.q").unwrap());
            assert!(shown.starts_with('x'), "{shown}: {src}");
        }
    }
}

/// A flag set by its reader in the copy is set as in the original: on the
/// copy of a math alone, and on what a collect gathers but where that writes
/// its own (INHERITANCE-1.5, 1.7).
#[test]
fn a_flag_set_in_it_reaches_what_it_does_in_the_original() {
    for (body, want) in [
        (
            r#"<math name="m">1</math><math name="r" copy="$m"/><booleanInput name="b" bindValueTo="$r.fixed"/>
            <p name="p">$m.fixed,$r.fixed</p>"#,
            "false,true",
        ),
        (
            r#"<booleanInput name="b"/><graph name="s"><point/><point fixed="false"/></graph>
            <graph><collect name="c" componentType="point" from="$s" fixed="$b"/></graph>
            <p name="p">$c[1].fixed,$c[2].fixed</p>"#,
            "true,false",
        ),
    ] {
        let src = format!(r#"<group name="g">{body}</group><group name="k" copy="$g"/>"#);
        let mut d = load(&src).unwrap();
        for half in ["g", "k"] {
            common::set(&mut d, &format!("{half}.b"), "value", 1.0);
            let p = d.resolve_path(&format!("{half}.p")).unwrap();
            assert_eq!(d.rendered_text(p), want, "{half} of {src}");
        }
    }
}

/// What is read from a text's pieces is no repeat of the text's own, and a
/// copy with state of a conditional keeps its own state (COPIES-1.3).
#[test]
fn what_is_not_an_extend_in_it_is_left_so() {
    let doc = load(
        r#"<module name="g"><text name="a">a,,b</text><p name="p">$a.list</p></module><module copy="$g" name="h"/>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "h.p"), "a, b");
    let mut doc = load(
        r#"<group name="g"><conditionalContent name="c" condition="1=1"><mathInput name="a" prefill="1"/></conditionalContent>
        <group copyWithState="$c" name="d"/><group copy="$c" name="e"/><group extend="$c" name="f"/><p name="p">$c $d $e $f</p></group>
        <group copy="$g" name="h"/>"#,
    )
    .unwrap();
    type_into(&mut doc, "h.c.a", "5");
    assert_eq!(shown(&doc, "h.p"), "5 1 1 5");
    assert_eq!(shown(&doc, "g.p"), "1 1 1 1");
}

/// An extend of a point its graph fixes is fixed with it (INHERITANCE-1.6).
#[test]
fn an_extend_in_it_of_what_its_graph_fixes_is_fixed() {
    let doc = load(
        r#"<module name="g"><graph fixed><point name="P">(1,2)</point></graph><graph><point name="Q" extend="$P"/></graph>
        <p name="p">$P.fixed $Q.fixed</p></module><module copy="$g" name="h"/>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "h.p"), "true true");
}

/// A copy with state starts with its source's `fixed` and keeps its own
/// from then on (COPIES-1.3).
#[test]
fn a_copy_with_state_in_it_keeps_its_own_flag() {
    let mut doc = load(
        r#"<module name="g"><math name="m">1</math><booleanInput name="f" bindValueTo="$m.fixed"/><booleanInput name="b"/>
        <conditionalContent name="c" condition="$b"><math name="k" copyWithState="$m"/><p name="p">$m.fixed $k.fixed</p></conditionalContent></module>
        <module copy="$g" name="h"/>"#,
    )
    .unwrap();
    for g in ["g", "h"] {
        for (input, on) in [("f", 1.0), ("b", 1.0), ("f", 0.0)] {
            common::set(&mut doc, &format!("{g}.{input}"), "value", on);
        }
        assert_eq!(shown(&doc, &format!("{g}.c.p")), "false true", "{g}");
    }
}

/// An extend of an input that only its container disables takes what the
/// reader enters, in a copied container as out of one, and one from outside
/// it too (INHERITANCE-2.4); a `disabled` written on the input holds.
#[test]
fn an_extend_in_it_of_an_input_its_container_disables_takes_entries() {
    let of = |written: &str| {
        load(&format!(
            r#"<module name="g"><section disabled><mathInput name="mi"{written}/></section><mathInput name="e" extend="$mi"/><p name="p">$mi.disabled $e.disabled $mi</p></module>
            <module copy="$g" name="h"/><mathInput name="z" extend="$h.mi"/><p name="q">$z.disabled</p>"#
        ))
        .unwrap()
    };
    let mut doc = of("");
    type_into(&mut doc, "h.e", "3");
    assert_eq!(shown(&doc, "h.p"), "true false 3");
    assert_eq!(shown(&doc, "q"), "false");
    let doc = of(" disabled");
    assert_eq!(
        (shown(&doc, "h.p"), shown(&doc, "q")),
        ("true true ＿".into(), "true".into())
    );
}
