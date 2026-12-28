//! Settings of graphs and shapes the current core reads, as the view
//! sends them and a reference reads them (#2866).

use std::collections::HashMap;

use cells_core::api::FlatDastElement;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::{Value, json};

/// The props of each `tag` of `source`, in the document's order.
fn sent(source: &str, tag: &str) -> Vec<Value> {
    let doc = load(source).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.flat_dast(&doc);
    let mut found: Vec<(u32, Value)> = root
        .elements
        .iter()
        .filter_map(|(id, e)| match e {
            FlatDastElement::Element { name, .. } if name == tag => Some((
                *id,
                serde_json::to_value(e).unwrap()["data"]["props"].clone(),
            )),
            _ => None,
        })
        .collect();
    found.sort_by_key(|(id, _)| *id);
    found.into_iter().map(|(_, p)| p).collect()
}

fn shown(source: &str) -> String {
    let doc = load(source).unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{source}: {errors:?}");
    doc.rendered_text(doc.resolve_path("q").unwrap())
}

/// The vertices a reader may drag: every one, but of a rigid or similar
/// shape its handles, none at the vertex it turns about.
#[test]
fn a_shape_sends_which_vertices_can_be_dragged() {
    let v = r#"vertices="(0,0) (2,0) (2,2) (0,2)""#;
    for (shape, handles) in [
        (format!("<polygon {v}/>"), json!([0, 1, 2, 3])),
        (
            format!("<polygon {v} rotationHandleVertices=\"2\"/>"),
            json!([0, 1, 2, 3]),
        ),
        (format!("<polygon {v} rigid/>"), json!([0])),
        (
            format!("<polygon {v} rigid rotationHandleVertices=\"2 4\"/>"),
            json!([1, 3]),
        ),
        (
            format!("<polygon {v} preserveSimilarity rotationHandleVertices=\"3, 9, 1.5\"/>"),
            json!([2]),
        ),
        (
            format!("<polygon {v} rigid rotationHandleVertices=\"9\"/>"),
            json!([0, 1, 2, 3]),
        ),
        (
            format!("<polygon {v} rigid rotateAround=\"vertex\"/>"),
            json!([1, 2, 3]),
        ),
        (
            format!(
                "<polygon {v} rigid rotateAround=\"vertex\" rotationVertex=\"3\" rotationHandleVertices=\"3 4\"/>"
            ),
            json!([3]),
        ),
        (
            format!("<polygon {v} rigid verticesDraggable=\"false\"/>"),
            json!([]),
        ),
    ] {
        let p = &sent(&format!("<graph>{shape}</graph>"), "polygon")[0];
        assert_eq!(p["vertexIndicesDraggable"], handles, "{shape}");
    }
    for (tag, attrs, handles) in [
        ("polyline", v, json!([0, 1, 2, 3])),
        ("triangle", "rigid rotationHandleVertices=\"3\"", json!([2])),
        (
            "rectangle",
            "rigid rotationHandleVertices=\"1 3\"",
            json!([0, 2]),
        ),
        ("regularPolygon", "numVertices=\"5\"", json!([0])),
        (
            "regularPolygon",
            "numVertices=\"5\" rotationHandleVertices=\"2 5\"",
            json!([1, 4]),
        ),
    ] {
        let p = &sent(&format!("<graph><{tag} {attrs}/></graph>"), tag)[0];
        assert_eq!(p["vertexIndicesDraggable"], handles, "{tag} {attrs}");
    }
}

/// A graph's `hideOffGraphIndicators` is that of what it draws, unless it
/// writes its own.
#[test]
fn a_graph_hides_the_off_graph_indicators_in_it() {
    let source = r#"<graph name="g" hideOffGraphIndicators><point name="a">(20,0)</point>
        <group><point name="b" hideOffGraphIndicator="false">(20,1)</point></group><circle name="c" center="(30,0)"/></graph>
        <graph><point name="d">(20,0)</point></graph>
        <p name="q">$g.hideOffGraphIndicators $a.hideOffGraphIndicator $b.hideOffGraphIndicator $d.hideOffGraphIndicator</p>"#;
    let points = sent(source, "point");
    let hides: Vec<_> = points
        .iter()
        .map(|p| p.get("hideOffGraphIndicator").is_some())
        .collect();
    assert_eq!(hides, [true, false, false]);
    assert_eq!(
        sent(source, "circle")[0]["hideOffGraphIndicator"],
        json!(true)
    );
    assert_eq!(shown(source), "true true false false");
}

#[test]
fn labels_and_their_settings_read_back() {
    for (source, expect) in [
        (
            r#"<graph name="g"><xLabel name="x" anchor="(3,4)" draggable="false" positionFromAnchor="left">a</xLabel><yLabel name="y">b</yLabel></graph>
               <p name="q">$x.anchor|$x.draggable|$x.positionFromAnchor|$y.anchor|$y.draggable|$y.positionFromAnchor|$g.xLabel</p>"#,
            "(3, 4)|false|left|(0, 0)|true|center|a",
        ),
        (
            r#"<graph><stickyGroup name="s" applyStyleToLabel><label>hi</label><point/></stickyGroup>
               <stickyGroup name="n" labelIsName/><stickyGroup name="b"/>
               <regionHalfPlane name="h" applyStyleToLabel/><legend name="l" applyStyleToLabel/></graph>
               <p name="q">$s.label|$n.label|$b.label|$s.applyStyleToLabel|$b.applyStyleToLabel|$h.applyStyleToLabel|$l.applyStyleToLabel</p>"#,
            "hi|n||true|false|true|true",
        ),
        (
            r#"<bestFitLine name="b" data="(0,1) (1,2) (2,5)" variables="s t"/><bestFitLine name="c" data="(0,1) (1,3)"/>
               <p name="q">$b.equation|$b.variables|$c.equation|$c.variables</p>"#,
            "t = 2 s + 0.667|s, t|y = 2 x + 1|x, y",
        ),
        (
            r#"<graph><text name="t">k</text></graph><md><mrow name="r" draggable="false" positionFromAnchor="top">x</mrow></md>
               <p name="q">$r.draggable|$r.positionFromAnchor</p>"#,
            "false|top",
        ),
    ] {
        assert_eq!(shown(source), expect, "{source}");
    }
}

/// How a chart is drawn beside its values, as its drawing reads it.
#[test]
fn a_chart_sends_its_legend_its_markers_and_whether_it_displays_values() {
    let source = r#"<chart name="c" type="line" legend="false" legendPosition="upperLeft" displayValues markers="false">1 2</chart>
        <chart name="d" type="line">1 2</chart>
        <p name="q">$c.legend $c.legendPosition $c.displayValues $c.markers|$d.legend $d.legendPosition $d.displayValues $d.markers</p>"#;
    assert_eq!(
        shown(source),
        "false upperLeft true false|true outsideRight false true"
    );
    let c = &sent(source, "chart")[0];
    for (name, value) in [
        ("legend", json!(false)),
        ("legendPosition", json!("upperleft")),
        ("displayValues", json!(true)),
        ("markers", json!(false)),
    ] {
        assert_eq!(c[name], value, "{name}");
    }
}

/// Text, a paragraph and a division in a graph, through a group and a
/// repeat too, aren't drawn, with a warning at it (graph.children, #4061).
#[test]
fn a_graph_draws_no_text_paragraph_or_division() {
    let doc = load(
        r#"<graph name="g"><point name="P">(1,2)</point>hello<p>para</p><section>sec</section><group><p>in</p></group><repeat for="1 2"><problem>zed</problem></repeat></graph><p>out</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-w0107"));
    let mut view = cells_core::view::View::new(
        &doc,
        cells_core::view::DisplayFlags::default(),
        std::collections::HashMap::new(),
    );
    let json = serde_json::to_string(&view.flat_dast(&doc)).unwrap();
    for gone in ["hello", "para", "sec\"", "\"in\"", "zed"] {
        assert!(!json.contains(gone), "{gone} is drawn: {json}");
    }
    assert!(json.contains("\"name\":\"point\"") && json.contains("out"));
}
