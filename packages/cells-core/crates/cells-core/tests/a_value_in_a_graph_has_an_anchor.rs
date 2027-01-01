//! A value a reference's property makes in a graph (`$m.value`) is drawn at
//! an anchor of its own, the origin until a drag moves it (graph.anchor,
//! #2934): the graph keeps it, through a rebuild and a reload.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::{Child, CompIdx, Document, PointRequest};

/// What graph `name` draws, in order.
fn drawn(doc: &Document, name: &str) -> Vec<CompIdx> {
    (doc.children(doc.resolve_path(name).unwrap()))
        .filter_map(|k| match k {
            Child::Component(k) => Some(k),
            _ => None,
        })
        .collect()
}

fn anchors(doc: &Document, name: &str) -> Vec<[f64; 2]> {
    let at = |k, prop| doc.cells[doc.prop_cells(k, prop).unwrap()[0].index()];
    (drawn(doc, name).into_iter())
        .map(|k| [at(k, "anchorX"), at(k, "anchorY")])
        .collect()
}

fn drag(doc: &mut Document, name: &str, k: usize, to: [f64; 2]) {
    let c = drawn(doc, name)[k];
    let cells = ["anchorX", "anchorY"].map(|prop| doc.prop_cells(c, prop).unwrap()[0]);
    let outcome = doc.request_points(&[PointRequest { cells, values: to }]);
    assert!(outcome.dropped.is_empty(), "{:?}", outcome.dropped);
}

const VALUES: &str = r#"<setup><math name="m" anchor="(3,4)">x^2</math><text name="t">One</text><number name="n">2</number></setup>
<number name="k">1</number><updateValue name="u" target="$k" newValue="3"><label>more</label></updateValue>
<repeatForSequence length="$k"><math>1</math></repeatForSequence>
<graph name="g">$m.value $t.value $n.value $m</graph>
<collect componentType="text" from="$g" name="c"/><p name="p">$c[1].anchor</p>"#;

#[test]
fn each_is_at_the_origin_until_it_is_dragged_and_stays_there() {
    let mut doc = load(VALUES).unwrap();
    let at = |doc: &Document| anchors(doc, "g");
    assert_eq!(at(&doc), [[0.0, 0.0], [0.0, 0.0], [0.0, 0.0], [3.0, 4.0]]);
    assert_eq!(common::text(&doc, "p"), "(0, 0)");
    drag(&mut doc, "g", 0, [-5.0, -4.0]);
    drag(&mut doc, "g", 1, [5.0, 7.0]);
    let moved = [[-5.0, -4.0], [5.0, 7.0], [0.0, 0.0], [3.0, 4.0]];
    assert_eq!(at(&doc), moved);
    assert_eq!(common::text(&doc, "p"), "(5, 7)");
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(at(&doc), moved);
    let state = doc.save_state();
    let mut reloaded = load(VALUES).unwrap();
    reloaded.restore_state(&state).unwrap();
    assert_eq!(at(&reloaded), moved);
    assert_eq!(common::text(&reloaded, "p"), "(5, 7)");
}

/// An extend of the graph shares where they are, one it adds has its own,
/// and a copy's are its own (REFERENCES-1.5, COPIES-1.1).
#[test]
fn an_extend_of_the_graph_shares_them_and_a_copy_does_not() {
    let mut doc = load(
        r#"<setup><math name="m">x^2</math><text name="t">One</text></setup>
<graph name="g">$m.value</graph><graph extend="$g" name="e">$t.value</graph><graph copy="$g" name="c"/>
<repeat name="r" for="1 2"><graph name="g">$m.value</graph></repeat>"#,
    )
    .unwrap();
    drag(&mut doc, "e", 0, [1.0, 2.0]);
    drag(&mut doc, "e", 1, [3.0, 4.0]);
    drag(&mut doc, "r[2].g", 0, [5.0, 6.0]);
    assert_eq!(anchors(&doc, "g"), [[1.0, 2.0]]);
    assert_eq!(anchors(&doc, "e"), [[1.0, 2.0], [3.0, 4.0]]);
    assert_eq!(anchors(&doc, "c"), [[0.0, 0.0]]);
    assert_eq!(anchors(&doc, "r[1].g"), [[0.0, 0.0]]);
    assert_eq!(anchors(&doc, "r[2].g"), [[5.0, 6.0]]);
}

/// A math a collect gathers is where the graph draws its value, before a
/// drag and after one, through a reload too.
#[test]
fn a_collected_math_follows_its_value() {
    let source = r#"<setup><math name="m">x^2</math></setup><graph name="g">$m.value</graph>
<collect componentType="math" from="$g" name="c"/><p name="p">$c[1].anchor</p><graph name="h">$c</graph>"#;
    for load in [load, load_unpruned] {
        let mut doc = load(source).unwrap();
        assert_eq!(common::text(&doc, "p"), "(0, 0)");
        drag(&mut doc, "g", 0, [3.0, 4.0]);
        assert_eq!(common::text(&doc, "p"), "(3, 4)");
        let state = doc.save_state();
        let mut reloaded = load(source).unwrap();
        reloaded.restore_state(&state).unwrap();
        assert_eq!(common::text(&reloaded, "p"), "(3, 4)");
    }
}
