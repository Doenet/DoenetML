//! A graph's panel of controls (`addControls`, CORE-REQUESTS row 198): the
//! graph sends its mode, where the panel sits, and a payload for each
//! object under it a reader may move, as the current core's
//! `graphicalDescendantsForControls` (`utils/graphControls.js`).

use std::collections::HashMap;

use cells_core::Document;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::{Value, json};

/// The props the view sends for the graph `path` names.
fn graph_props(doc: &Document, path: &str) -> serde_json::Map<String, Value> {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(doc);
    let id = view.id_of(doc.resolve_path(path).unwrap()).unwrap();
    match root.elements.get(&id) {
        Some(Element::Component {
            properties: data_props,
            ..
        }) => data_props.clone().into_iter().collect(),
        _ => panic!("no element for {path}"),
    }
}

/// Each payload without its element id, which only this view knows.
fn payloads(props: &serde_json::Map<String, Value>) -> Vec<Value> {
    props["graphicalDescendantsForControls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let mut p = p.clone();
            assert!(p["componentIdx"].is_u64(), "{p}");
            p.as_object_mut().unwrap().remove("componentIdx");
            p
        })
        .collect()
}

#[test]
fn a_graph_with_controls_sends_a_payload_for_each_object_a_reader_may_move() {
    let doc = load(
        r#"<graph name="g" addControls controlsPosition="Bottom"><shortDescription>G</shortDescription>
      <point addControls="xOnly" controlOrder="2"><label>P</label>(1,2)</point>
      <point fixed>(3,3)</point>
      <circle center="(0,0)" radius="2"/>
      <rectangle vertices="(0,0) (2,1)" verticesDraggable="false"/>
      <regularPolygon center="(1,1)" numVertices="6"/>
      <triangle/>
      <lineSegment endpoints="(0,0) (1,1)"/>
      <vector tail="(1,1)" head="(2,3)" addControls="headAndTail" tailDraggable="false"/>
      </graph>
      <graph name="n"><shortDescription>H</shortDescription><point>(1,1)</point></graph>"#,
    )
    .unwrap();
    let diagnostics: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .collect();
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let g = graph_props(&doc, "g");
    assert_eq!(g["addControls"], "all");
    assert_eq!(g["controlsPosition"], "bottom");
    let display = json!({
        "displayDigits": 3.0, "displayDecimals": 2.0, "displaySmallAsZero": 1e-14,
        "padZeros": false, "avoidScientificNotation": false,
    });
    let with = |p: Value| {
        let mut p = p;
        let o = p.as_object_mut().unwrap();
        o.extend(display.as_object().unwrap().clone());
        o.entry("label").or_insert("".into());
        o.entry("labelHasLatex").or_insert(false.into());
        o.entry("controlOrder").or_insert(0.0.into());
        p
    };
    // As the current core sends them for this document: the fixed point
    // counted but sent no controls; the rectangle's center alone, as its
    // vertices may not be dragged; the vector's head alone, as its tail
    // may not be; no regular polygon's vertices.
    assert_eq!(
        payloads(&g),
        vec![
            with(
                json!({"controlType": "point", "pointNumber": 1, "x": 1.0, "y": 2.0,
                "addControls": "xonly", "label": "P", "controlOrder": 2.0})
            ),
            with(
                json!({"controlType": "circle", "circleNumber": 1, "center": {"x": 0.0, "y": 0.0},
                "radius": 2.0, "addControls": "centerandradius"})
            ),
            with(
                json!({"controlType": "rectangle", "rectangleNumber": 1, "center": {"x": 1.0, "y": 0.5},
                "width": 2.0, "height": 1.0, "addControls": "center"})
            ),
            with(
                json!({"controlType": "regularPolygon", "regularPolygonNumber": 1,
                "center": {"x": 1.0, "y": 1.0}, "radius": 1.0, "addControls": "centerandradius"})
            ),
            with(json!({"controlType": "triangle", "triangleNumber": 1,
                "center": {"x": 1.0 / 3.0, "y": 1.0 / 3.0}, "addControls": "center"})),
            with(json!({"controlType": "lineSegment", "lineSegmentNumber": 1,
                "endpoint1": {"x": 0.0, "y": 0.0}, "endpoint2": {"x": 1.0, "y": 1.0},
                "addControls": "endpoints"})),
            with(
                json!({"controlType": "vector", "vectorNumber": 1, "head": {"x": 2.0, "y": 3.0},
                "tail": {"x": 1.0, "y": 1.0}, "displacement": {"x": 1.0, "y": 2.0},
                "addControls": "headonly"})
            ),
        ]
    );
    // No controls without `addControls`.
    let n = graph_props(&doc, "n");
    assert_eq!(n["addControls"], "none");
    assert_eq!(n["controlsPosition"], "left");
    assert_eq!(n["graphicalDescendantsForControls"], json!([]));
}
