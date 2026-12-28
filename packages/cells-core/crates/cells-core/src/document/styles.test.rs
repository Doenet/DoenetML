//! Styles settled at load (ADR 0084), as a reader reads them.

use crate::document::{Child, CompIdx};
use crate::testing::test_utils::{load, load_unpruned};

fn find(doc: &crate::Document, name: &str) -> CompIdx {
    doc.resolve_path(name)
        .unwrap_or_else(|| panic!("no {name}"))
}

fn style(src: &str, name: &str) -> serde_json::Value {
    let doc = load(src).unwrap();
    serde_json::from_str(&doc.selected_style(find(&doc, name)).0).unwrap()
}

fn number(src: &str, name: &str) -> f64 {
    let doc = load(src).unwrap();
    doc.style_number(find(&doc, name)).0
}

#[test]
fn a_component_takes_the_default_table_s_style() {
    let s = style(r#"<graph><point name="P" styleNumber="2" /></graph>"#, "P");
    assert_eq!(s["markerColor"], "#D4042D");
    assert_eq!(s["markerStyle"], "square");
    assert_eq!(s["markerColorWord"], "red");
    assert_eq!(s["backgroundColor"], "");
    // A number no table names is the default style.
    let s = style(r#"<graph><point name="P" styleNumber="9" /></graph>"#, "P");
    assert_eq!(s["markerColor"], "#1f5dff");
    assert_eq!(s["markerFilled"], true);
}

#[test]
fn a_definition_applies_over_its_scope_s_table() {
    let src = r#"<setup><styleDefinition styleNumber="2" markerColor="Green" /></setup>
<section><styleDefinition styleNumber="2" markerStyle="diamond" />
  <graph><point name="Q" styleNumber="2" /></graph>
</section>
<graph><point name="P" styleNumber="2" /></graph>"#;
    let p = style(src, "P");
    assert_eq!(p["markerColor"], "green");
    assert_eq!(p["markerColorWord"], "green");
    assert_eq!(p["markerStyle"], "square");
    let q = style(src, "Q");
    assert_eq!(q["markerColor"], "green");
    assert_eq!(q["markerStyle"], "diamond");
    assert_eq!(q["markerStyleWord"], "diamond");
}

#[test]
fn a_component_s_override_attributes_apply_over_its_style() {
    let s = style(
        r#"<graph><point name="P" markerStyle="triangleUp" markerFilled="false" /></graph>"#,
        "P",
    );
    assert_eq!(s["markerStyle"], "triangleup");
    assert_eq!(s["markerStyleWord"], "triangle");
    assert_eq!(s["markerFilled"], false);
    let s = style(r#"<graph><line name="l" lineWidth="1" /></graph>"#, "l");
    assert_eq!(s["lineWidth"], 1.0);
    assert_eq!(s["lineWidthWord"], "thin");
}

#[test]
fn the_style_number_is_the_nearest_written() {
    let src = r#"<graph styleNumber="2">
  <group styleNumber="4"><point name="P" /><point name="R" styleNumber="3" /></group>
  <point name="Q" />
</graph>
<graph extend="$g0" name="g1" styleNumber="5" />
<graph name="g0"><point name="S" /></graph>"#;
    assert_eq!(number(src, "P"), 4.0);
    assert_eq!(number(src, "R"), 3.0);
    assert_eq!(number(src, "Q"), 2.0);
    assert_eq!(number(src, "S"), 1.0);
    assert_eq!(number(src, "g1.S"), 5.0);
}

#[test]
fn a_palette_restarts_the_table_and_cycles() {
    let src = r#"<styleDefinition styleNumber="1" markerColor="green" />
<section><stylePalette palette="OkabeIto" />
  <graph><point name="P" /><point name="Q" styleNumber="9" /></graph>
</section>"#;
    let p = style(src, "P");
    let q = style(src, "Q");
    assert_ne!(p["markerColor"], "green");
    assert_eq!(p["markerColor"], q["markerColor"].clone());
}

#[test]
fn a_definition_with_too_little_contrast_is_reported_at_the_latest_writer() {
    let doc = load(
        r##"<styleDefinition styleNumber="9" lineColor="#000000" />
<styleDefinition styleNumber="9" lineOpacity="0.2" />"##,
    )
    .unwrap();
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-a0007")
        .collect();
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].message.starts_with(
        "Style definition 9 has insufficient contrast for line color against the canvas"
    ));
    assert!(found[1].message.contains("(dark mode)"));
}

#[test]
fn style_0_is_the_page_s_text_and_the_default_of_what_is_not_graphical() {
    // INHERITANCE-1.5: a text, a paragraph and a section default to style 0; a
    // graphical object, and its label, to style 1; the nearest written
    // number wins over either.
    let src = r#"<section name="s"><p name="p">Hi <text name="t">x</text></p>
  <graph><point name="P"><label name="L">A</label></point><text name="gt">y</text></graph>
  <p styleNumber="2" name="q"><text name="u">z</text></p>
  <text name="z" styleNumber="0">w</text>
</section>"#;
    for name in ["s", "p", "t", "gt", "z"] {
        assert_eq!(number(src, name), 0.0, "{name}");
    }
    assert_eq!(number(src, "P"), 1.0);
    assert_eq!(number(src, "L"), 1.0);
    assert_eq!(number(src, "u"), 2.0);
    let t = style(src, "t");
    assert_eq!(t["textColor"], "black");
    assert_eq!(t["textColorDarkMode"], "white");
}

#[test]
fn style_1_has_a_text_color_matching_its_graphics() {
    let src = r#"<text name="t" styleNumber="1">x</text>
<section><stylePalette palette="OkabeIto" /><text name="o" styleNumber="1">y</text>
  <text name="o0">z</text></section>"#;
    let t = style(src, "t");
    assert_eq!(t["textColor"], t["highContrastColor"]);
    assert_ne!(t["textColor"], "black");
    let o = style(src, "o");
    assert_eq!(o["textColor"], o["highContrastColor"]);
    assert_ne!(o["textColor"], t["textColor"]);
    // A palette restyles 1 and up, never 0.
    assert_eq!(style(src, "o0")["textColor"], "black");
}

#[test]
fn a_style_that_states_no_text_color_writes_the_page_s_text() {
    // The base values carry the page's text colors: a style number no
    // table names, and one a definition adds, show ordinary text; the
    // default palette's style 1 states its own.
    let src = r#"<styleDefinition styleNumber="20" lineColor="red" />
<text name="t" styleNumber="20">x</text>
<text name="u" styleNumber="9">y</text>
<text name="v" styleNumber="1">z</text>"#;
    for name in ["t", "u"] {
        let s = style(src, name);
        assert_eq!(s["textColor"], "black", "{name}");
        assert_eq!(s["textColorDarkMode"], "white", "{name}");
    }
    assert_eq!(style(src, "t")["lineColor"], "red");
    let v = style(src, "v");
    assert_eq!(v["textColor"], "#2963FF");
    assert_eq!(v["textColorDarkMode"], "#92B4FF");
}

/// A reference takes the style its source writes, and with none written
/// that of what it is in, not what its source is drawn in (INHERITANCE-1.5):
/// the same whether or not the load keeps the source's own style number,
/// which a read of it (`$n.styleNumber`) does in a pruned load too (#5166).
#[test]
fn a_reference_in_a_styled_container_is_in_its_style_whatever_is_read() {
    let src = r#"<p name="p" styleNumber="3">$n<number name="e" extend="$n"/></p>
<p name="q" styleNumber="3">$t</p>
<p name="s" styleNumber="2"><select extend="$c"/></p>
<setup><number name="n">3</number><text name="t" styleNumber="4">a</text>
<select name="c"><option><text name="o">b</text></option></select></setup>"#;
    let read = r#"<p>$n.styleNumber $t.styleNumber $o.styleNumber</p>"#;
    let numbers = |doc: &crate::Document| -> Vec<(String, f64)> {
        let mut out = Vec::new();
        for name in ["p", "q", "s"] {
            let mut stack = vec![find(doc, name)];
            while let Some(c) = stack.pop() {
                let tag = doc.component_type(c).tag();
                if matches!(tag, "number" | "text") {
                    out.push((format!("{name} {tag}"), doc.style_number(c).0));
                }
                stack.extend(doc.children(c).filter_map(|k| match k {
                    Child::Component(k) => Some(k),
                    Child::Text(_) => None,
                }));
            }
        }
        out
    };
    let expected = [
        ("p number", 3.0),
        ("p number", 3.0),
        ("q text", 4.0),
        ("s text", 2.0),
    ]
    .map(|(k, v)| (k.to_string(), v));
    let both = format!("{src}{read}");
    assert_eq!(numbers(&load(src).unwrap()), expected);
    assert_eq!(numbers(&load(&both).unwrap()), expected);
    assert_eq!(numbers(&load_unpruned(src).unwrap()), expected);
}

/// What a source without a node of its own writes counts: a clone's in a
/// copy, with what was copied beside it (INHERITANCE-1.7), and a list
/// row's, what it names; an attribute that is read as not written doesn't.
#[test]
fn a_reference_to_a_clone_or_a_row_takes_the_style_its_source_writes() {
    let page = |src: &str, at: &str| {
        for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
            let c = doc
                .children(find(&doc, "at"))
                .find_map(|k| match k {
                    Child::Component(k) => Some(k),
                    Child::Text(_) => None,
                })
                .unwrap();
            assert_eq!(doc.style_number(c).0.to_string(), at, "{src}");
        }
    };
    let module = r#"<module name="b"><moduleAttributes><number name="color">2</number></moduleAttributes>
<p><text name="c" styleNumber="$color">hi</text></p></module><module name="m" copy="$b" color="4"/>
<p name="at" styleNumber="3">$m.c</p>"#;
    page(module, "4");
    let copy = r#"<section name="s"><mathInput name="q" prefill="4"/><text name="c" styleNumber="$q">z</text></section>
<section copy="$s" name="s2"/><p name="at">$s2.c</p>"#;
    page(copy, "4");
    let list = r#"<graph><point name="Q" styleNumber="4">(1,3)</point></graph>
<graph><list name="l" type="point">$Q (3,4)</list></graph><graph name="at">$l[1]</graph>"#;
    page(list, "4");
    page(&format!("{list}<p>$l[1].styleNumber</p>"), "4");
    let no_number = r#"<p name="at" styleNumber="3">$t</p>
<section styleNumber="2"><text name="t" styleNumber="abc">a</text></section>"#;
    page(no_number, "3");
    let zero = r#"<graph name="at" styleNumber="3">$P</graph>
<graph styleNumber="5"><point name="P" styleNumber="0">(1,2)</point></graph>"#;
    page(zero, "3");
}

/// The styles of `names` in `src` under the reader's overrides `json`.
fn reader_styles(src: &str, json: &str, names: &[&str]) -> Vec<serde_json::Value> {
    let mut doc = load(src).unwrap();
    doc.set_style_overrides(Some(json)).unwrap();
    names
        .iter()
        .map(|n| serde_json::from_str(&doc.selected_style(find(&doc, n)).0).unwrap())
        .collect()
}

#[test]
fn a_reader_s_values_win_over_the_author_s_in_every_scope() {
    let src = r#"<setup><styleDefinition styleNumber="1" markerColor="green"/></setup>
<graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph>
<section name="s"><setup><styleDefinition styleNumber="1" markerColor="orange"/></setup>
  <graph><point name="R">(1,2)</point></graph></section>"#;
    let s = reader_styles(
        src,
        r#"{"styles":{"1":{"markerColor":"Purple","markerColorWord":"green"}}}"#,
        &["P", "Q", "s.R"],
    );
    assert_eq!(s[0]["markerColor"], "purple");
    assert_eq!(s[0]["markerColorWord"], "purple");
    assert_eq!(s[1]["markerColor"], "#D4042D");
    assert_eq!(s[2]["markerColor"], "purple");
}

#[test]
fn a_reader_s_palette_sets_the_author_s_aside_and_cycles() {
    let src = r#"<setup><stylePalette palette="okabeIto"/><styleDefinition styleNumber="1" lineColor="orange"/></setup>
<graph><line name="l" through="(0,0) (1,1)"/><line name="m" styleNumber="6" through="(0,1) (1,2)"/>
<point name="P" markerStyle="diamond">(1,2)</point><point name="Z">(1,2)<label name="A" styleNumber="0">A</label></point></graph>"#;
    let s = reader_styles(
        src,
        r#"{"palette":"Grayscale","styles":{"0":{"textColor":"red"},"1":{"markerStyle":"triangle"}}}"#,
        &["l", "m", "P", "Z"],
    );
    assert_eq!(s[0]["lineColor"], "#000000");
    assert_eq!(s[1]["lineColor"], "#323232");
    // What an object writes wins over the reader's value.
    assert_eq!(s[2]["markerStyle"], "diamond");
    assert_eq!(s[3]["markerStyle"], "triangle");
    // Clearing them draws the author's again.
    let mut doc = load(src).unwrap();
    doc.set_style_overrides(Some(r#"{"palette":"grayscale"}"#))
        .unwrap();
    doc.set_style_overrides(None).unwrap();
    let l: serde_json::Value =
        serde_json::from_str(&doc.selected_style(find(&doc, "l")).0).unwrap();
    assert_eq!(l["lineColor"], "orange");
}

// A style's words read through a reference (ADR 0126, decision 2) follow
// a reader's styles, given after the load, and a styleNumber that changes.
#[test]
fn a_style_s_words_follow_the_reader_s_styles() {
    let src = r#"<graph><point name="P" markerStyle="square">(1,2)</point></graph>
<p name="d">$P.styleDescriptionWithNoun</p><text name="t" styleNumber="2">x</text><p name="c">$t.textColor</p>"#;
    let mut doc = load(src).unwrap();
    let shown = |doc: &crate::Document, n: &str| doc.rendered_text(find(doc, n));
    assert_eq!(shown(&doc, "d"), "blue square");
    assert_eq!(shown(&doc, "c"), "red");
    doc.set_style_overrides(Some(
        r#"{"styles":{"1":{"markerColor":"purple"},"2":{"textColor":"green"}}}"#,
    ))
    .unwrap();
    assert_eq!(shown(&doc, "d"), "purple square");
    assert_eq!(shown(&doc, "c"), "green");
    doc.set_style_overrides(None).unwrap();
    assert_eq!(shown(&doc, "d"), "blue square");
}

// A type the current core makes as another's (a `<bestFitLine>` is a
// `<line>`, an `<endpoint>` a `<point>`) describes its style with that
// one's noun.
#[test]
fn a_type_made_as_another_describes_its_style_with_its_noun() {
    let src = r#"<function name="f">x^2</function><graph><bestFitLine name="b" data="(1,2) (2,3)"/><endpoint name="e">(1,2)</endpoint><equilibriumPoint name="q">(1,1)</equilibriumPoint><equilibriumLine name="l">y=2</equilibriumLine><equilibriumCurve name="c" through="(1,2) (3,4)"/><cobwebPolyline name="w" function="$f" initialPoint="(0.5,0)" nIterationsRequired="2"/></graph>
<p name="p">$b.styleDescriptionWithNoun|$e.styleDescriptionWithNoun|$q.styleDescriptionWithNoun|$l.styleDescriptionWithNoun|$c.styleDescriptionWithNoun|$w.styleDescriptionWithNoun|$b.styleDescription</p>"#;
    let doc = load(src).unwrap();
    assert_eq!(
        doc.rendered_text(find(&doc, "p")),
        "thick blue line|blue point|blue point|thick blue line|thick blue curve|thick blue polyline|thick blue"
    );
}

/// An override written as a reference follows it, read as not written
/// while it is no value the key takes (ATTRIBUTES-1.3, DIAGNOSTICS-2.8,
/// #3010), with an info at each attribute read from an input.
#[test]
fn an_override_from_an_input_follows_it() {
    use crate::Request;
    let mut doc = load(
        r#"<mathInput name="s" prefill="8"/><textInput name="k" prefill="diamond"/>
<graph><point name="P" markerSize="$s" markerStyle="$k">(1,2)</point></graph>"#,
    )
    .unwrap();
    let p = find(&doc, "P");
    let read = |doc: &crate::Document| -> serde_json::Value {
        serde_json::from_str(&doc.selected_style(p).0).unwrap()
    };
    let s = read(&doc);
    assert_eq!(
        (s["markerSize"].as_f64(), s["markerStyle"].as_str()),
        (Some(8.0), Some("diamond"))
    );
    let infos: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-setting-default")
        .filter_map(|d| d.attribute.clone())
        .collect();
    assert_eq!(infos, ["markerSize", "markerStyle"]);
    let mi = doc.cell("s", "expr").unwrap();
    let v = doc.parse_math("-3").unwrap();
    doc.request(&[Request { cell: mi, value: v }]);
    let s = read(&doc);
    assert_eq!(
        (s["markerSize"].as_f64(), s["markerStyle"].as_str()),
        (Some(5.0), Some("diamond"))
    );
    let ti = doc.cell("k", "value").unwrap();
    let v = doc.intern("blob");
    doc.request(&[Request { cell: ti, value: v }]);
    assert_eq!(read(&doc)["markerStyle"], "circle");
    let v = doc.parse_math("4").unwrap();
    doc.request(&[Request { cell: mi, value: v }]);
    assert_eq!(read(&doc)["markerSize"].as_f64(), Some(4.0));
}
