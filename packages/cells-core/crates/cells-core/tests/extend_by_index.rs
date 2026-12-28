//! An `extend` of whichever component an index from a value names
//! (`<point extend="$r[$i].A"/>`, #3163, #3794) is an extend of that one:
//! its value, each of its attributes, what a renderer draws it by, and
//! what a change through it reaches, all following the index
//! (REFERENCES-1.5).

mod common;

use std::collections::{BTreeMap, HashMap};

use cells_core::Document;
use cells_core::api::{FlatDastContent, FlatDastElement};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::*;
use serde_json::Value;

const POINTS: &str = r#"<setup><mathInput name="i" prefill="1"/>
    <group name="g"><point name="A">(1,2)</point>
    <point name="B" styleNumber="2" layer="3" fixed displayDigits="2" labelPosition="left" draggable="false"><label>Q</label>(3.4567,4)</point>
    <point name="C" hide showCoordsWhenDragging="false" styleNumber="3" fixLocation><label>R</label>(5,6)</point></group>
    <collect name="c" componentType="point" from="$g"/>
    <repeat name="r" for="1 2 3" valueName="k"><point name="P" styleNumber="$k" layer="$k"><label>P$k</label>($k+0.123456,0)</point></repeat></setup>"#;

/// `src` loaded, with no error.
fn loaded(src: &str) -> Document {
    let doc = load(src).unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    doc
}

/// What a renderer is sent of `name`, but for what names the element itself;
/// nothing where it is hidden.
fn sent(doc: &Document, name: &str) -> Option<BTreeMap<String, Value>> {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = view.flat_dast(doc);
    let id = view.id_of(doc.resolve_path(name).unwrap()).unwrap();
    let FlatDastElement::Element { data, .. } = root.elements.get(&id)? else {
        panic!("an error box")
    };
    let mut props = data.props.clone();
    // Sent, though the default, where an index chooses it.
    if props.get("labelPosition") == Some(&Value::from("upperright")) {
        props.remove("labelPosition");
    }
    Some(props)
}

#[test]
fn each_attribute_follows_the_index() {
    let read = "$z.styleNumber $z.layer $z.fixed $z.hidden $z.displayDigits $z.labelPosition $z.draggable $z.fixLocation $z.label $z.x";
    let mut doc = loaded(&format!(
        r#"{POINTS}<graph><point name="z" extend="$c[$i]"/></graph><p name="p">{read}</p>
        <graph><point name="w" extend="$r[$i].P"/></graph><p name="q">{}</p>"#,
        read.replace('z', "w")
            .replace("$w.draggable $w.fixLocation ", "")
    ));
    let one = "1 0 false false 3 upperright true false  1";
    for (i, c, r) in [
        ("1", one, "1 1 false false 3 upperright P1 1.12"),
        (
            "2",
            "2 3 true false 2 left false false Q 3.5",
            "2 2 false false 3 upperright P2 2.12",
        ),
        (
            "3",
            "3 0 false true 3 upperright true true R 5",
            "3 3 false false 3 upperright P3 3.12",
        ),
        ("1", one, "1 1 false false 3 upperright P1 1.12"),
    ] {
        type_into(&mut doc, "i", i);
        assert_eq!(text(&doc, "p"), c, "{i}");
        assert_eq!(text(&doc, "q"), r, "{i}");
    }
}

#[test]
fn it_is_drawn_as_an_extend_of_the_one_named_is() {
    let mut doc = loaded(&format!(
        r#"{POINTS}<graph><point name="z" extend="$c[$i]"/><point name="w" extend="$r[$i].P"/><point name="v" extend="$z"/>
        <point name="z1" extend="$c[1]"/><point name="z2" extend="$c[2]"/><point name="z3" extend="$c[3]"/>
        <point name="w1" extend="$r[1].P"/><point name="w2" extend="$r[2].P"/><point name="w3" extend="$r[3].P"/></graph>"#
    ));
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    view.flat_dast(&doc);
    for i in ["1", "2", "3", "2", "1"] {
        let tick = type_into(&mut doc, "i", i);
        for z in ["z", "w", "v"] {
            let of = format!("{}{i}", z.replace('v', "z"));
            assert_eq!(sent(&doc, z), sent(&doc, &of), "{z} at {i}");
        }
        // What the tick sends is what has changed.
        let _ = view.after_tick(&doc, &tick);
    }
}

#[test]
fn a_change_reaches_the_one_named() {
    let mut doc = loaded(
        r#"<setup><mathInput name="i" prefill="1"/><repeat name="r" for="1 2"><point name="P">(1,0)</point><math name="m">x</math></repeat></setup>
        <graph><point name="z" extend="$r[$i].P"/></graph><math name="zm" extend="$r[$i].m"/>
        <mathInput name="mi" bindValueTo="$zm"/><p name="p">$r[1].P $r[2].P|$r[1].m $r[2].m</p>"#,
    );
    type_into(&mut doc, "i", "2");
    move_point(&mut doc, "z", 7.0, 8.0);
    type_into(&mut doc, "mi", "y");
    assert_eq!(text(&doc, "p"), "(1, 0) (7, 8)|x y");
    type_into(&mut doc, "i", "1");
    move_point(&mut doc, "z", 3.0, 4.0);
    assert_eq!(text(&doc, "p"), "(3, 4) (7, 8)|x y");
}

/// An extend by a number, of what a collect gathers or an iteration holds,
/// takes its attributes too.
#[test]
fn one_named_by_a_number_gives_its_attributes() {
    let doc = loaded(&format!(
        r#"{POINTS}<repeat name="s" for="1 2"><point styleNumber="3">(3,4)</point></repeat>
        <group name="h"><text>a</text><text fixed>b</text></group><collect name="t" componentType="text" from="$h"/>
        <point name="z" extend="$c[2]"/><point name="w" extend="$s[2]"/><point name="v" extend="$r[2].P"/><text name="u" extend="$t[2]"/>
        <repeat name="m" for="1 2"><math name="x">1</math></repeat><math name="y" extend="$m[1].x"/>
        <p name="p">$z.styleNumber $z.layer $z.label|$w.styleNumber|$v.label $v.styleNumber|$u.fixed|$y.styleNumber|$c[1].styleNumber</p>"#
    ));
    assert_eq!(text(&doc, "p"), "2 3 Q|3|P2 2|true|0|1");
}

/// What `$r[$i]`'s `q` holds or is worked by: as an extend of `$r[2].q`.
#[test]
fn what_it_holds_and_how_it_is_worked_follow_the_index() {
    const R: &str = r#"<setup><mathInput name="i" prefill="1"/></setup><repeat name="r" for="x y z" valueName="k" indexName="j">
        <p name="q">a$k <em>$j</em> <mathInput name="mi" prefill="$k"/></p><answer name="a">$k</answer>
        <section name="s"><title>T$k</title><p>$k</p><answer name="b">$k</answer></section>
        <choiceInput name="c" inline><choice>a</choice><choice>$k</choice></choiceInput>
        <number name="n">5</number><updateValue name="u" target="$n" newValue="$n+10"><label>U$k</label></updateValue>
        <me name="d">$k+1</me><matrixInput name="m" numRows="$j" numColumns="1" prefill="$k"/><graph name="g"><point>($j,1)</point></graph></repeat>"#;
    let mut shown = Vec::new();
    for ix in ["2", "$i"] {
        let mut doc = loaded(&format!(
            r#"{R}<section name="z"><p name="zp" extend="$r[{ix}].q"/><answer name="za" extend="$r[{ix}].a"/><section name="zs" extend="$r[{ix}].s"/>
            <choiceInput name="zc" extend="$r[{ix}].c"/><updateValue name="zu" extend="$r[{ix}].u"/><me extend="$r[{ix}].d"/>
            <matrixInput extend="$r[{ix}].m"/><graph extend="$r[{ix}].g"/></section>
            <p name="p">$r[1].mi $r[2].mi|$r[1].a.creditAchieved $r[2].a.creditAchieved|$r[1].s.creditAchieved $r[2].s.creditAchieved|$r[1].c $r[2].c|$r[1].n $r[2].n</p>"#
        ));
        assert!(!doc.diagnostics().iter().any(|d| d.code == "doenet-w0223"));
        type_into(&mut doc, "i", "2");
        let mut seen = vec![text(&doc, "z")];
        type_into(&mut doc, "zp.mi", "q");
        for answer in ["za", "zs.b"] {
            let answer = doc.resolve_path(answer).unwrap();
            let input = doc.answer_inputs(answer)[0];
            let value = doc.parse_math("y").unwrap();
            let cell = doc.comp_cells(input)[cells_core::components::prop::math_input::EXPR];
            doc.request(&[cells_core::Request { cell, value }]);
            doc.submit(answer);
        }
        let choice = doc.resolve_path("zc").unwrap();
        doc.act(choice, "updateSelectedIndices", &[2.0]);
        let button = doc.resolve_path("zu").unwrap();
        doc.act(button, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), "x q|0 1|0 1|＿ y|5 15", "{ix}");
        seen.push(text(&doc, "z"));
        shown.push(seen);
    }
    assert_eq!(shown[0], shown[1]);
}

/// While the index names nothing, content and an input are missing, a blank
/// where they stand and nothing in a graph, whatever they add
/// (REFERENCES-1.1).
#[test]
fn one_that_names_nothing_now_is_a_blank() {
    let mut doc = loaded(
        r#"<setup><mathInput name="i" prefill="1"/><repeat name="r" for="1 2" valueName="v"><p name="q">$v</p><mathInput name="mi" prefill="$v"/></repeat></setup>
        <section name="s"><p extend="$r[$i].q">note</p>|<mathInput extend="$r[$i].mi"/></section><graph name="g"><mathInput extend="$r[$i].mi"/></graph>"#,
    );
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    view.flat_dast(&doc);
    let shown = |doc: &Document, view: &mut View, name: &str| -> Vec<String> {
        let id = view.id_of(doc.resolve_path(name).unwrap()).unwrap();
        let root = view.flat_dast(doc);
        let FlatDastElement::Element { children, .. } = &root.elements[&id] else {
            panic!("an error box")
        };
        (children.iter())
            .map(|c| match c {
                FlatDastContent::Text(t) => t.clone(),
                FlatDastContent::Element(_) => "[]".into(),
            })
            .collect()
    };
    for (i, s, content, drawn) in [
        ("2", "2note|2", ["[]", "|", "[]"], 1),
        ("3", "＿|＿", ["＿", "|", "＿"], 0),
        ("1", "1note|1", ["[]", "|", "[]"], 1),
    ] {
        let tick = type_into(&mut doc, "i", i);
        let diff = view.after_tick(&doc, &tick);
        assert!(!diff.elements.is_empty(), "{i}");
        assert_eq!(text(&doc, "s"), s, "{i}");
        assert_eq!(shown(&doc, &mut view, "s"), content, "{i}");
        assert_eq!(shown(&doc, &mut view, "g").len(), drawn, "{i}");
    }
}

/// A repeat, by itself or in what is extended: as many iterations as the
/// one named has, each holding what that one's does, an input's typing
/// reaching its source (REFERENCES-1.9).
#[test]
fn a_repeat_follows_the_index() {
    let mut doc = loaded(
        r#"<setup><mathInput name="i" prefill="1"/>
        <repeat name="r" for="1 2 3" valueName="k"><section name="s">
        <repeatForSequence name="q" length="$k" valueName="v"><mathInput name="mi" prefill="$v"/><text>$v/$k</text></repeatForSequence>
        <conditionalContent><case condition="$k=2">two$k</case><else>not$k</else></conditionalContent></section></repeat></setup>
        <p name="p"><repeatForSequence name="z" extend="$r[$i].q"/></p>
        <p name="a">$z[1].mi</p><p name="b">$r[2].q[1].mi</p><section name="w" extend="$r[$i].s"/>"#,
    );
    let of_w = |doc: &Document| text(doc, "w").split_whitespace().collect::<String>();
    assert_eq!(text(&doc, "p"), "11/1");
    assert_eq!(of_w(&doc), "11/1not1");
    type_into(&mut doc, "i", "2");
    assert_eq!(text(&doc, "p"), "11/2, 22/2");
    assert_eq!(of_w(&doc), "11/2,22/2two2");
    type_into(&mut doc, "z[1].mi", "9");
    assert_eq!(text(&doc, "p"), "91/2, 22/2");
    assert_eq!(text(&doc, "b"), "9");
    assert_eq!(of_w(&doc), "91/2,22/2two2");
    type_into(&mut doc, "i", "1");
    assert_eq!(text(&doc, "a"), "1");
    type_into(&mut doc, "i", "3");
    assert_eq!(text(&doc, "p"), "11/3, 22/3, 33/3");
    type_into(&mut doc, "i", "4");
    assert_eq!(text(&doc, "p"), "＿");
}

/// What a container so extended holds is of its own kinds: a list, a sort,
/// a list of points, a cascade.
#[test]
fn a_container_holds_what_the_one_named_does() {
    let mut doc = loaded(
        r#"<setup><mathInput name="i" prefill="1"/>
        <repeat name="r" for="1 2" valueName="k"><section name="s"><p><list type="math">$k 7</list></p>
        <p><sort type="number">3 $k</sort></p><p><list type="point">($k,1) (2,3)</list></p>
        <cascade><p>in$k</p></cascade></section></repeat></setup><section name="w" extend="$r[$i].s"/>"#,
    );
    let of_w = |doc: &Document| {
        text(doc, "w")
            .split_whitespace()
            .collect::<Vec<_>>()
            .concat()
    };
    assert_eq!(of_w(&doc), "1,71,3(1,1),(2,3)in1");
    type_into(&mut doc, "i", "2");
    assert_eq!(of_w(&doc), "2,72,3(2,1),(2,3)in2");
}

/// A select picks as the document loads: extended by an index that
/// changes, or in what is, it is an error where it stands, and the rest of
/// the document loads.
#[test]
fn a_select_is_refused_where_it_stands() {
    for held in [
        "<select><option>1</option><option>2</option></select>",
        "<repeat for=\"1 2\"><select><option>1</option><option>2</option></select></repeat>",
        "<conditionalContent><case condition=\"$k=2\"><select><option>1</option></select></case></conditionalContent>",
    ] {
        let doc = load(&format!(
            r#"<mathInput name="i" prefill="1"/><repeat name="r" for="1 2" valueName="k"><p name="q">{held}</p></repeat>
            <p extend="$r[$i].q"/><p name="p">rest</p>"#
        ))
        .unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .collect();
        assert_eq!(errors.len(), 1, "{held}");
        assert!(errors[0].message.contains("<select>"), "{held}");
        assert_eq!(text(&doc, "p"), "rest");
    }
}
