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

/// Each value in graph `name`, what its groups and conditionals hold too.
fn values_in(doc: &Document, at: CompIdx) -> Vec<CompIdx> {
    (doc.children(at))
        .filter_map(|k| match k {
            Child::Component(k) => Some(k),
            _ => None,
        })
        .flat_map(|k| match doc.prop_cells(k, "anchorX") {
            Some(_) => vec![k],
            None => values_in(doc, k),
        })
        .collect()
}

/// The graph keeps where a value in a group or a conditional of it is drawn
/// too, each of a group's copies its own, through a case not shown and a
/// reload.
#[test]
fn a_value_in_a_group_or_a_conditional_of_the_graph_has_one_too() {
    let source = r#"<setup><math name="m">x^2</math><text name="t">One</text></setup>
<boolean name="b">true</boolean><updateValue name="flip" target="$b" newValue="not $b"><label>flip</label></updateValue>
<graph name="g"><group name="gg">$m.value<group>$t.value</group></group><group copy="$gg"/>
<conditionalContent><case condition="$b">$m.value</case><else>$t.value</else></conditionalContent></graph>"#;
    for load in [load, load_unpruned] {
        let mut doc = load(source).unwrap();
        let places = |doc: &Document| -> Vec<[f64; 2]> {
            (values_in(doc, doc.resolve_path("g").unwrap()).into_iter())
                .map(|k| {
                    ["anchorX", "anchorY"]
                        .map(|prop| doc.cells[doc.prop_cells(k, prop).unwrap()[0].index()])
                })
                .collect()
        };
        assert_eq!(places(&doc), [[0.0, 0.0]; 6]);
        let g = doc.resolve_path("g").unwrap();
        for (k, c) in values_in(&doc, g).into_iter().enumerate() {
            let cells = ["anchorX", "anchorY"].map(|prop| doc.prop_cells(c, prop).unwrap()[0]);
            let values = [k as f64 + 1.0, -1.0];
            let outcome = doc.request_points(&[PointRequest { cells, values }]);
            assert!(outcome.dropped.is_empty(), "{:?}", outcome.dropped);
        }
        let moved = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0].map(|x| [x, -1.0]);
        assert_eq!(places(&doc), moved);
        let flip = doc.resolve_path("flip").unwrap();
        doc.act(flip, "updateValue", &[]);
        assert_eq!(places(&doc), moved);
        let state = doc.save_state();
        let mut reloaded = load(source).unwrap();
        reloaded.restore_state(&state).unwrap();
        assert_eq!(places(&reloaded), moved);
    }
}

/// So is one in each iteration of a repeat of the graph, each its own,
/// through a change of how many there are, and of a copy of the graph.
#[test]
fn a_value_in_a_repeat_of_the_graph_has_one_in_each_iteration() {
    let source = r#"<setup><math name="m">x^2</math><text name="t">One</text></setup><number name="n">3</number>
<updateValue name="fewer" target="$n" newValue="2"><label>2</label></updateValue><updateValue name="more" target="$n" newValue="4"><label>4</label></updateValue>
<graph name="g">$m.value<repeatForSequence length="$n">$m.value<group>$t.value</group></repeatForSequence><repeat for="a b" valueName="v"><point name="P">(1,2)</point>$P.x</repeat></graph><graph name="h" copy="$g"/>"#;
    for load in [load, load_unpruned] {
        let mut doc = load(source).unwrap();
        let in_graph = |doc: &Document, name: &str| {
            let of = |k: &CompIdx| !doc.component_type(*k).is_graphical();
            let mut all = values_in(doc, doc.resolve_path(name).unwrap());
            all.retain(of);
            all
        };
        let places = |doc: &Document, name: &str| -> Vec<f64> {
            (in_graph(doc, name).into_iter())
                .map(|k| doc.cells[doc.prop_cells(k, "anchorX").unwrap()[0].index()])
                .collect()
        };
        assert_eq!(places(&doc, "g"), [0.0; 9]);
        for (name, by) in [("g", 1.0), ("h", 101.0)] {
            for (k, c) in in_graph(&doc, name).into_iter().enumerate() {
                let cells = ["anchorX", "anchorY"].map(|prop| doc.prop_cells(c, prop).unwrap()[0]);
                let values = [k as f64 + by, -1.0];
                let outcome = doc.request_points(&[PointRequest { cells, values }]);
                assert!(outcome.dropped.is_empty(), "{:?}", outcome.dropped);
            }
        }
        let moved: Vec<f64> = (1..=9).map(f64::from).collect();
        assert_eq!(places(&doc, "g"), moved);
        let copied: Vec<f64> = (101..=109).map(f64::from).collect();
        assert_eq!(places(&doc, "h"), copied);
        let mut press = |doc: &mut Document, name: &str| {
            let button = doc.resolve_path(name).unwrap();
            doc.act(button, "updateValue", &[]);
        };
        press(&mut doc, "fewer");
        assert_eq!(places(&doc, "g"), [1.0, 2.0, 3.0, 4.0, 5.0, 8.0, 9.0]);
        press(&mut doc, "more");
        let more = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 0.0, 0.0, 8.0, 9.0];
        assert_eq!(places(&doc, "g"), more);
        let state = doc.save_state();
        let mut reloaded = load(source).unwrap();
        reloaded.restore_state(&state).unwrap();
        assert_eq!(places(&reloaded, "g"), more);
    }
}

/// So is an iteration's own item or index drawn there, `$v` and `$i`; a math
/// that reads one keeps its own, as it did.
#[test]
fn an_item_drawn_in_a_repeat_of_the_graph_has_one_too() {
    let source = r#"<graph name="g"><repeat for="1 x/2" valueName="v" indexName="i">$v<group>$i</group><math>$v+1</math></repeat><repeatForSequence type="letters" from="a" to="b" valueName="l">$l</repeatForSequence></graph>"#;
    for load in [load, load_unpruned] {
        let mut doc = load(source).unwrap();
        let places = |doc: &Document| -> Vec<f64> {
            (values_in(doc, doc.resolve_path("g").unwrap()).into_iter())
                .map(|k| doc.cells[doc.prop_cells(k, "anchorX").unwrap()[0].index()])
                .collect()
        };
        assert_eq!(places(&doc), [0.0; 8]);
        let g = doc.resolve_path("g").unwrap();
        for (k, c) in values_in(&doc, g).into_iter().enumerate() {
            let cells = ["anchorX", "anchorY"].map(|prop| doc.prop_cells(c, prop).unwrap()[0]);
            let values = [k as f64 + 1.0, -1.0];
            let outcome = doc.request_points(&[PointRequest { cells, values }]);
            assert!(outcome.dropped.is_empty(), "{k}: {:?}", outcome.dropped);
        }
        let moved: Vec<f64> = (1..=8).map(f64::from).collect();
        assert_eq!(places(&doc), moved);
        let state = doc.save_state();
        let mut reloaded = load(source).unwrap();
        reloaded.restore_state(&state).unwrap();
        assert_eq!(places(&reloaded), moved);
    }
}

/// In a repeat in a repeat each has one of its own, which an iteration more
/// of either leaves where it is.
#[test]
fn a_value_in_a_repeat_in_a_repeat_has_one() {
    let source = r#"<setup><math name="m">x^2</math></setup><number name="n">2</number><number name="k">2</number>
<updateValue name="u" target="$n" newValue="3"/><updateValue name="w" target="$k" newValue="3"/>
<graph name="g"><repeatForSequence length="$n" valueName="v"><repeatForSequence length="$k" valueName="i">$m.value$i</repeatForSequence></repeatForSequence></graph>"#;
    for load in [load, load_unpruned] {
        let mut doc = load(source).unwrap();
        let places = |doc: &Document| -> Vec<f64> {
            (values_in(doc, doc.resolve_path("g").unwrap()).into_iter())
                .map(|c| doc.cells[doc.prop_cells(c, "anchorX").unwrap()[0].index()])
                .collect()
        };
        assert_eq!(places(&doc), [0.0; 8]);
        let g = doc.resolve_path("g").unwrap();
        for (k, c) in values_in(&doc, g).into_iter().enumerate() {
            let cells = ["anchorX", "anchorY"].map(|prop| doc.prop_cells(c, prop).unwrap()[0]);
            let values = [k as f64 + 1.0, -1.0];
            let outcome = doc.request_points(&[PointRequest { cells, values }]);
            assert!(outcome.dropped.is_empty(), "{:?}", outcome.dropped);
        }
        assert_eq!(places(&doc), [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let u = doc.resolve_path("u").unwrap();
        doc.act(u, "updateValue", &[]);
        let more = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 0.0, 0.0, 0.0, 0.0];
        assert_eq!(places(&doc), more);
        let w = doc.resolve_path("w").unwrap();
        doc.act(w, "updateValue", &[]);
        let all = [
            [1.0, 2.0, 3.0, 4.0, 0.0, 0.0],
            [5.0, 6.0, 7.0, 8.0, 0.0, 0.0],
            [0.0; 6],
        ];
        assert_eq!(places(&doc), all.concat());
        let state = doc.save_state();
        let mut reloaded = load(source).unwrap();
        reloaded.restore_state(&state).unwrap();
        assert_eq!(places(&reloaded), all.concat());
    }
}
