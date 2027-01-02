//! What a copied container holds is drawn as its original is, though none of
//! it has an element of its own: what the view reads from the element, it
//! reads from the one it was made from (COPIES-1.1).

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

/// `props` of every element of type `ty` that `src` draws, in order.
fn drawn(src: &str, ty: &str, props: &[&str]) -> Vec<Vec<Value>> {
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
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
    let tree = serde_json::to_value(view.tree(&doc)).unwrap();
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
