//! One gesture of the reader's on several objects (#3346): a viewer sends
//! the click, or the focus, of each object under the pointer, with the
//! gesture's id, and what waits on several of them is pressed once.

use cells_core::testing::test_utils::load;
use cells_core::{CompIdx, Document};

fn comp(doc: &Document, name: &str) -> CompIdx {
    doc.resolve_path(name)
        .unwrap_or_else(|| panic!("no {name}"))
}

fn act(doc: &mut Document, name: &str, action: &str, args: &[f64]) {
    let c = comp(doc, name);
    doc.act(c, action, args);
}

const LABEL_OVER_A_RECTANGLE: &str = r#"<graph>
      <rectangle name="r" vertices="(0,0) (4,2)" filled/>
      <text name="t" anchor="(2,1)">label</text>
    </graph>
    <number name="n">0</number><number name="m">0</number><number name="f">0</number><number name="k">0</number>
    <updateValue name="u" triggerWhenObjectsClicked="$r $t" target="$n" newValue="$n+1"/>
    <triggerSet triggerWhenObjectsClicked="$t $r"><updateValue target="$m" newValue="$m+1"/></triggerSet>
    <updateValue triggerWhenObjectsFocused="$r $t" target="$f" newValue="$f+1"/>
    <updateValue triggerWith="$u" target="$k" newValue="$k+1"/>"#;

fn counts(doc: &Document) -> [f64; 4] {
    ["n", "m", "f", "k"].map(|name| doc.value(name, "value").unwrap())
}

#[test]
fn one_click_on_overlapping_objects_presses_what_waits_on_them_once() {
    let mut doc = load(LABEL_OVER_A_RECTANGLE).unwrap();
    let click = |doc: &mut Document, args: &[f64]| {
        act(doc, "t", "textClicked", args);
        act(doc, "r", "polygonClicked", args);
    };
    click(&mut doc, &[100.0]);
    assert_eq!(counts(&doc), [1.0, 1.0, 0.0, 1.0]);
    // Another gesture, then the same again.
    click(&mut doc, &[200.5]);
    click(&mut doc, &[200.5]);
    assert_eq!(counts(&doc), [2.0, 2.0, 0.0, 2.0]);
    // Of no gesture (a key's), each click is one.
    click(&mut doc, &[]);
    assert_eq!(counts(&doc), [4.0, 4.0, 0.0, 4.0]);
    // A focus and a click of one gesture are not the same event.
    act(&mut doc, "t", "textFocused", &[300.0]);
    act(&mut doc, "r", "polygonFocused", &[300.0]);
    act(&mut doc, "r", "polygonClicked", &[300.0]);
    assert_eq!(counts(&doc), [5.0, 5.0, 1.0, 5.0]);
}

/// Each kind of curve a graph draws, and a reference to one, is an object a
/// button may wait on.
#[test]
fn a_function_in_a_graph_is_clicked_and_focused() {
    for (curve, clicked) in [
        (r#"<function name="g">x^2</function>"#, "g"),
        (
            r#"<piecewiseFunction name="g"><function domain="[0,3)">2</function></piecewiseFunction>"#,
            "g",
        ),
        (
            r#"<function name="h">x^2</function><derivative name="g">$h</derivative>"#,
            "g",
        ),
        (r#"<clampFunction name="g">x</clampFunction>"#, "g"),
        (r#"<parabola name="g"/>"#, "g"),
    ] {
        let mut doc = load(&format!(
            r#"<graph>{curve}</graph><number name="n">0</number><number name="f">0</number>
            <updateValue triggerWhenObjectsClicked="$g" target="$n" newValue="$n+1"/>
            <updateValue triggerWhenObjectsFocused="$g" target="$f" newValue="$f+1"/>"#
        ))
        .unwrap();
        act(&mut doc, clicked, "curveClicked", &[]);
        assert_eq!(doc.value("n", "value"), Some(1.0), "{curve}");
        assert_eq!(doc.value("f", "value"), Some(0.0), "{curve}");
        act(&mut doc, clicked, "curveFocused", &[]);
        assert_eq!(doc.value("f", "value"), Some(1.0), "{curve}");
    }
}
