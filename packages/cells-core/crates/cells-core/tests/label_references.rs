//! `$P.label` (ADR 0075): a reference to a component's `<label>` child,
//! which ADR 0024 makes a component of it, read as any reference to that
//! label is: in text, its text. A `<title>`, a `<caption>` and a
//! `<shortDescription>` child are read the same way (#2866).

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::text;
use common::*;

#[test]
fn a_label_reference_reads_the_label_child() {
    let mut doc = load(
        r#"<numberInput name="n" value="3"><label>count</label></numberInput>
           <graph><shortDescription>points</shortDescription>
             <point name="P1"><label>P</label>(5,6)</point>
             <point name="P2">(1,3)<label>$P1.label'</label></point>
             <point name="Q"><label>Q is $n</label>(1,1)</point>
           </graph>
           <p name="p1">Label: $P1.label</p>
           <p name="p2">Label: $P2.label</p>
           <p name="q">$Q.label</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p1"), "Label: P");
    assert_eq!(text(&doc, "p2"), "Label: P'");
    assert_eq!(text(&doc, "q"), "Q is 3");
    doc.request(&[req(&doc, "n", "value", 4.0)]);
    assert_eq!(text(&doc, "q"), "Q is 4");
}

fn plain(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

/// An object's label where it has no `<label>` child (INHERITANCE-1.9):
/// an extend's is its source's, `labelIsName` makes its name the label, a
/// copy shows what its source showed, and one with none is empty.
#[test]
fn a_label_without_a_child_follows_its_source_or_its_name() {
    let doc = load(
        r#"<graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"/>
             <point name="Pt" labelIsName/><point name="R" copy="$Pt" labelIsName="false"/>
             <point name="myPoint" labelIsName/><point name="N"/></graph>
           <p name="q">$Q.label</p><p name="pt">$Pt.label</p><p name="r">$R.label</p>
           <p name="mp">$myPoint.label</p><p name="n">[$N.label]</p>"#,
    )
    .unwrap();
    let unknown = doc.diagnostics().iter().any(|d| d.code == "doenet-e0106");
    assert!(!unknown, "{:?}", doc.diagnostics());
    assert_eq!(plain(&doc, "q"), "A");
    assert_eq!(plain(&doc, "pt"), "Pt");
    assert_eq!(plain(&doc, "r"), "Pt");
    assert_eq!(plain(&doc, "mp"), "my Point");
    assert_eq!(plain(&doc, "n"), "[]");
}

/// A label made from the name is a value a reader may change: an input
/// bound to it sets it (INHERITANCE-1.9, "a label the reader writes").
#[test]
fn a_label_from_the_name_takes_a_change() {
    let mut doc = load(
        r#"<graph><point name="P" labelIsName/></graph>
           <textInput name="ti">$P.label</textInput><p name="p">$P.label</p>"#,
    )
    .unwrap();
    assert_eq!(plain(&doc, "p"), "P");
    let cell = doc.cell("ti", "value").unwrap();
    let typed = doc.typed_text("Q");
    let out = doc.request(&[cells_core::Request { cell, value: typed }]);
    assert!(out.dropped.is_empty(), "{:?}", out.dropped);
    assert_eq!(plain(&doc, "p"), "Q");
}

/// `$s.title`, `$f.caption` and `$g.shortDescription` read the child of
/// that tag, the last of two, as `$P.label` reads a label (#2866).
#[test]
fn a_title_caption_or_short_description_reads_the_child() {
    let doc = load(
        r#"<section name="s"><title>A</title><title>B</title><p>x</p></section>
           <figure name="f"><caption>first</caption><caption>last</caption><p>y</p></figure>
           <graph name="g"><shortDescription>points</shortDescription></graph>
           <p name="t">$s.title</p>
           <p name="c">$f.caption</p>
           <p name="d">$g.shortDescription</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics().iter().any(|d| d.code == "doenet-e0106"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "t"), "B");
    assert_eq!(text(&doc, "c"), "last");
    assert_eq!(text(&doc, "d"), "points");
}

/// A point, a boolean or a number referenced in a label's or a short
/// description's text reads as a `<text>` shows it: a point as its
/// coordinates, not two cells a join of one refused (#2866: a docs graph's
/// `<shortDescription>A graph of the point $p</shortDescription>`).
#[test]
fn a_point_in_a_label_or_short_description_reads_as_text_shows_it() {
    let doc = load(
        r#"<graph name="g"><shortDescription>A graph of the point $p</shortDescription>
             <point name="p" x="1" y="2"/>
             <point name="q"><label>$p and $b and $n</label></point>
           </graph>
           <boolean name="b">true</boolean><number name="n">3</number>
           <p name="d">$g.shortDescription</p>
           <p name="l">$q.label</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "d"), "A graph of the point (1, 2)");
    assert_eq!(text(&doc, "l"), "(1, 2) and true and 3");
}

/// A hint's title is read as any title is, the last one (REFERENCES-1.7,
/// #3307). Under exam flags the view withholds the reference with the
/// hint (`tests/view.rs`), so reading it reveals nothing.
#[test]
fn a_hint_title_is_read() {
    let doc = load(
        r#"<hint name="h"><title>A</title><title>B</title><p>x</p></hint><p name="p">$h.title</p>"#,
    )
    .unwrap();
    // The one replaced is an info at it, and nothing else (#5444).
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        ["cells-replaced-by-a-later-one"],
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "p"), "B");
}

/// A title written inside an extend is copied as a label is: `$t2.title`
/// is no error (#2866, REFERENCES-1.7), and a reference to a title shows
/// its text, as one to a label does.
#[test]
fn a_title_inside_an_extend_is_no_error() {
    let doc = load(
        r#"<table name="t"><title>Old</title><tabular><row><cell>1</cell></row></tabular></table>
           <table name="t2" extend="$t"><title>New</title></table>
           <p name="p">$t.title $t2.title</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "Old New");
}

/// A label written as one literal text takes a change written through a
/// reference to it (INHERITANCE-2.1): an input bound to `$P.label` sets
/// it, as one bound to a `<text>` does.
#[test]
fn a_literal_label_takes_a_change_through_a_reference() {
    let mut doc = load(
        r#"<graph><point name="P"><label>A</label>(1,2)</point></graph>
           <textInput name="ti">$P.label</textInput><p name="q">$P.label</p>"#,
    )
    .unwrap();
    let cell = doc.cell("ti", "value").unwrap();
    let typed = doc.typed_text("B");
    let out = doc.request(&[cells_core::Request { cell, value: typed }]);
    assert!(out.dropped.is_empty(), "{:?}", out.dropped);
    assert_eq!(text(&doc, "q"), "B");
}

/// An input's `label`, `focused` and `shortDescription` (#2866): a matrix,
/// a fraction input and a slider have a label as every input does; an
/// input never has focus; and its short description with none written is
/// the empty text, refused where the current core gives it another (an
/// extend's, its source's; an input in an `<m>` with no label, the
/// expression it is a gap in).
#[test]
fn an_inputs_label_focus_and_short_description_are_props() {
    let doc = load(
        r#"<matrixInput name="mx" label="M"/><fractionInput name="fi" labelIsName/>
           <slider name="s"><label>S</label></slider><mathInput name="mi"><label>x</label></mathInput>
           <textInput name="ti"><label>t</label></textInput>
           <p name="p">$mx.label|$fi.label|$s.label|$mi.focused|$ti.focused|[$mi.shortDescription]</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(plain(&doc, "p"), "M|fi|S|false|false|[]");

    for (inputs, read) in [
        (
            r#"<textInput name="t"><shortDescription>A</shortDescription></textInput><textInput name="n" extend="$t"/>"#,
            "$n",
        ),
        (r#"<m>x + <mathInput name="n"/></m>"#, "$n"),
    ] {
        let doc = load(&format!("{inputs}<p>{read}.shortDescription</p>")).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-unsupported"),
            "{inputs}: {:?}",
            doc.diagnostics()
        );
    }
    let doc =
        load(r#"<m>x + <mathInput name="n" label="y"/></m><p name="p">[$n.shortDescription]</p>"#)
            .unwrap();
    assert_eq!(plain(&doc, "p"), "[]");
}

/// An input's `focused` follows the reader's focus (`focusChanged`), as the
/// current core's does, and is not saved: a reload starts unfocused. A
/// focus is no act, so nothing waiting on the input is pressed.
#[test]
fn an_inputs_focus_follows_the_reader_and_is_not_saved() {
    let src = r#"<textInput name="ti"><label>t</label></textInput><mathInput name="mi"><label>m</label></mathInput>
        <number name="n">0</number><updateValue name="uv" target="$n" newValue="$n+1" triggerWith="$ti"/>
        <answer name="a">x</answer><answer name="b"><p><mathInput name="bi"><label>b</label></mathInput></p><award><when>$bi = 1</when></award></answer>
        <p name="p">$ti.focused $mi.focused $n</p><p name="q">$a.focused $b.focused</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(plain(&doc, "p"), "false false 0");
    let ti = doc.resolve_path("ti").unwrap();
    doc.act(ti, "focusChanged", &[1.0]);
    assert_eq!(plain(&doc, "p"), "true false 0");
    let state = doc.save_state();
    assert!(!state.contains("focused"), "{state}");
    doc.act(ti, "focusChanged", &[0.0]);
    let mi = doc.resolve_path("mi").unwrap();
    doc.act(mi, "focusChanged", &[1.0]);
    assert_eq!(plain(&doc, "p"), "false true 0");
    assert_eq!(plain(&doc, "q"), "false false");
    let bi = doc.resolve_path("bi").unwrap();
    doc.act(bi, "focusChanged", &[1.0]);
    assert_eq!(plain(&doc, "q"), "false true");
    let a = doc.resolve_path("a").unwrap();
    let made = doc
        .children(a)
        .find_map(|k| match k {
            cells_core::Child::Component(k) => Some(k),
            _ => None,
        })
        .unwrap();
    doc.act(made, "focusChanged", &[1.0]);
    assert_eq!(plain(&doc, "q"), "true true");
    let mut reloaded = load(src).unwrap();
    reloaded.restore_state(&doc.save_state()).unwrap();
    assert_eq!(plain(&reloaded, "p"), "false false 0");
    assert_eq!(plain(&reloaded, "q"), "false false");
}

/// A button's label with none written is a property an `updateValue` can
/// change, and a reload keeps the change (INHERITANCE-1.9, #2984).
#[test]
fn a_buttons_unwritten_label_takes_an_update_and_keeps_it() {
    let src = r#"<updateValue name="uv" target="$uv.label" newValue="Hello!"/><p name="p">[$uv.label]</p>"#;
    let mut doc = load(src).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(plain(&doc, "p"), "[]");
    let uv = doc.resolve_path("uv").unwrap();
    let _ = doc.trigger(uv);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(plain(&doc, "p"), "[Hello!]");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(plain(&fresh, "p"), "[Hello!]");
}

/// A label of one `<text>` is that text: a change written to the input's
/// label sets it (INHERITANCE-1.9, #2984).
#[test]
fn a_label_holding_a_text_takes_a_change_in_that_text() {
    let mut doc = load(
        r#"<textInput name="ti"><label><text name="t">Hello</text></label></textInput><updateValue name="uv" target="$ti.label" newValue="Bye" type="text"/><p name="p">$ti.label|$t</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(plain(&doc, "p"), "Hello|Hello");
    let uv = doc.resolve_path("uv").unwrap();
    let _ = doc.trigger(uv);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(plain(&doc, "p"), "Bye|Bye");
}

/// The reader types `s` into text input `name` and enters it.
fn type_text(doc: &mut Document, name: &str, s: &str) {
    let c = doc.resolve_path(name).unwrap();
    let id = doc.typed_text(s);
    doc.act(c, "updateImmediateValue", &[id]);
    doc.act(c, "updateValue", &[]);
}

/// An extend's label is its source's `<label>`, which an input bound to
/// it changes; one that writes `labelIsName` or a label of its own
/// changes alone (INHERITANCE-1.9, INTERACTION-1.2, #2984).
#[test]
fn an_input_bound_to_an_extends_label_changes_the_sources() {
    let mut doc = load(
        r#"<graph><point name="A"><label>A</label></point><point name="B" extend="$A"/><point name="C" extend="$A" labelIsName/><point name="D" extend="$A"><label>D</label></point><point name="H" extend="$C"/></graph>
           <textInput name="tb">$B.label</textInput><textInput name="th">$H.label</textInput><textInput name="td">$D.label</textInput><p name="p">$A.label $B.label $C.label $D.label $H.label</p>"#,
    )
    .unwrap();
    assert_eq!(plain(&doc, "p"), "A A C D C");
    type_text(&mut doc, "tb", "N");
    assert_eq!(plain(&doc, "p"), "N N C D C");
    type_text(&mut doc, "th", "P");
    assert_eq!(plain(&doc, "p"), "N N P D P");
    type_text(&mut doc, "td", "Q");
    assert_eq!(plain(&doc, "p"), "N N P Q P");
}

/// An extend of a property has no label of its source's object.
#[test]
fn an_extend_of_a_property_has_no_label() {
    let doc = load(
        r#"<graph><vector name="v" head="(3,4)"><label>V</label></vector><point extend="$v.head" name="H"/></graph><p name="p">[$H.label]</p>"#,
    )
    .unwrap();
    assert_eq!(plain(&doc, "p"), "[]");
}

/// A label of one `<math>` is its LaTeX in `\(` and `\)`, its text and
/// LaTeX the math's; a change to any of them, typed or from an
/// `<updateValue>`, with its delimiters or not, sets the math (#4375).
#[test]
fn a_label_of_one_math_takes_a_change_in_the_math() {
    let mut doc = load(
        r#"<textInput><label name="l"><math name="m">x^2</math></label></textInput><textInput name="v" bindValueTo="$l.value"/><textInput name="t" bindValueTo="$l.text"/><textInput name="x" bindValueTo="$l.latex"/>
           <graph><point name="P">(1,2)<label><math name="n">P/3</math></label></point></graph><updateValue name="uv" target="$P.label" newValue="\frac{R}{3}" type="text"/>
           <p name="p">$m|$l.value|$l.text|$l.latex|$n|$P.label</p>"#,
    )
    .unwrap();
    assert_eq!(
        plain(&doc, "p"),
        "x²|\\(x^{2}\\)|x²|x^{2}|P/3|\\(\\frac{P}{3}\\)"
    );
    type_text(&mut doc, "v", "y+1");
    assert!(plain(&doc, "p").starts_with("y + 1|"));
    type_text(&mut doc, "t", "z^2");
    assert!(plain(&doc, "p").starts_with("z²|"));
    type_text(&mut doc, "x", "\\frac{a}{b}");
    assert!(plain(&doc, "p").starts_with("a/b|"));
    type_text(&mut doc, "v", "\\(c^3\\)");
    assert!(plain(&doc, "p").starts_with("c³|\\(c^{3}\\)|"));
    let uv = doc.resolve_path("uv").unwrap();
    let _ = doc.trigger(uv);
    assert!(plain(&doc, "p").ends_with("|R/3|\\(\\frac{R}{3}\\)"));
}

/// A label of one `<m>` is its LaTeX in `\(` and `\)`; a change to it,
/// typed or from an `<updateValue>`, with its delimiters or not, sets the
/// `<m>`'s LaTeX, which it and a reference to it draw (#4375).
#[test]
fn a_label_of_one_m_takes_a_change_in_the_m() {
    let mut doc = load(
        r#"<textInput><label name="l"><m name="m">x^2</m></label></textInput><textInput name="v" bindValueTo="$l.value"/>
           <graph><point name="Q">(3,4)<label><m name="k">\frac{P}{4}</m></label></point></graph><updateValue name="uw" target="$Q.label" newValue="\frac{R}{4}" type="text"/>
           <p name="p">$m.latex|$l.value|$k.latex|$Q.label</p>"#,
    )
    .unwrap();
    assert_eq!(
        plain(&doc, "p"),
        "x^2|\\(x^2\\)|\\frac{P}{4}|\\(\\frac{P}{4}\\)"
    );
    type_text(&mut doc, "v", "y+1");
    assert!(plain(&doc, "p").starts_with("y+1|\\(y+1\\)|"));
    let uw = doc.resolve_path("uw").unwrap();
    let _ = doc.trigger(uw);
    assert!(plain(&doc, "p").ends_with("|\\frac{R}{4}|\\(\\frac{R}{4}\\)"));
    type_text(&mut doc, "v", "\\(z\\)");
    assert!(plain(&doc, "p").starts_with("z|\\(z\\)|"));
}

/// A point in an `<m>` is its coordinates, a tuple, in a paragraph and in
/// a point's own label, as the current core typesets it (CORE-REQUESTS
/// row 205, #3320).
#[test]
fn a_point_in_an_m_is_its_coordinates() {
    for (src, latex) in [
        (
            r#"<p><m>$P.coords</m></p><graph><point name="P" x="-2" y="4"/></graph>"#,
            r#""latex":"\\left( -2, 4 \\right)""#,
        ),
        (
            r#"<setup><point name="P">(1,2)</point><function name="f">x^2+1</function></setup><m>A = $P, f = $f</m>"#,
            r#""latex":"A = \\left( 1, 2 \\right), f = x^{2} + 1""#,
        ),
        (
            r#"<graph><point name="P">(-2,4)<label><m>$P</m></label></point></graph>"#,
            r#""labelForGraph":"\\(\\left( -2, 4 \\right)\\)""#,
        ),
        // A line, in its own label or another's, is its equation (#5187).
        (
            r#"<graph><line name="l" through="(0,0) (1,1)"><label>$l</label></line></graph>"#,
            r#""labelForGraph":"\\(0 = -x + y\\)""#,
        ),
        (
            r#"<setup><line name="l" through="(0,0) (1,1)"/></setup><graph><point name="P"><label>a $l</label></point></graph>"#,
            r#""labelForGraph":"a \\(0 = -x + y\\)""#,
        ),
        // An endpoint in its own label, as a point is.
        (
            r#"<graph><endpoint name="E" x="-2" y="4"><label><m>E = $E.coords</m></label></endpoint></graph>"#,
            r#""labelForGraph":"\\(E = \\left( -2, 4 \\right)\\)""#,
        ),
    ] {
        let doc = cells_core::testing::test_utils::load(src).unwrap();
        let view =
            cells_core::view::View::new(&doc, Default::default(), Default::default()).tree(&doc);
        let json = serde_json::to_string(&view).unwrap();
        assert!(json.contains(latex), "{src}: {json}");
    }
}
