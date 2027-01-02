//! A copy of a name every case of a conditional writes (`<p
//! copy="$cc.p"/>`, #3840): each case's element is made as the one
//! written is, so a copy's input is its own; a collect through a
//! container several cases name gathers from the case shown.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::set;

fn enter(doc: &mut Document, name: &str, s: &str) {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("{name} resolves"));
    let h = doc.parse_math_for(c, s).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_copy_of_a_name_in_a_case_has_inputs_of_its_own() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true" /><conditionalContent name="cc"><case condition="$b"><p name="p">m: <mathInput name="a" prefill="1" /></p></case><else><p name="p">t: <textInput name="a" prefill="hi" /></p></else></conditionalContent><p copy="$cc.p" name="cp" />"#,
    )
    .unwrap();
    enter(&mut doc, "cp.a", "7");
    assert_eq!(shown(&doc, "p"), "m: 1");
    assert_eq!(shown(&doc, "cp"), "m: 7");
}

/// A collect from a container each case names gathers from the one shown
/// (#5295), reached through a graph here; `a_collect_from_a_name_in_a_branch.rs`
/// has the rest.
#[test]
fn a_collect_through_a_container_of_several_cases_follows_the_case_shown() {
    let mut doc = load(
        r#"<booleanInput name="bi"/><conditionalContent name="c"><case condition="$bi"><graph name="g"><point>(1,2)</point></graph></case><else><graph name="g"><point>(3,4)</point></graph></else></conditionalContent><p name="o"><collect from="$c.g" componentType="point"/></p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported")
    );
    assert_eq!(shown(&doc, "o"), "(3, 4)");
    set(&mut doc, "bi", "value", 1.0);
    assert_eq!(shown(&doc, "o"), "(1, 2)");
}

/// A copy of such a name written in a case of another conditional is made
/// when that case is first shown, from the case the named one shows then,
/// and holds it, one that copies such a copy too. Written outside any case,
/// it holds the case shown at load.
#[test]
fn a_copy_of_a_name_in_a_case_written_in_a_case_of_another_is_made_when_shown() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true" /><conditionalContent name="cc"><case condition="$b"><p name="p">m: <mathInput name="a" prefill="1" /></p></case><else><p name="p">t: <textInput name="a" prefill="hi" /></p></else></conditionalContent><conditionalContent name="cc2"><case condition="$b"><p copy="$cc.p" name="cp" /></case><else><p copy="$cc.p" name="cp" /></else></conditionalContent><p copy="$cc.p" name="out" /><booleanInput name="d" /><conditionalContent name="c3" condition="$d"><p copy="$cc.p" name="q" /></conditionalContent><conditionalContent name="c4" condition="$d"><p copy="$c3.q" /></conditionalContent>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-"))
    );
    assert_eq!(shown(&doc, "cc2"), "m: 1");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(shown(&doc, "cc2"), "t: hi");
    assert_eq!(shown(&doc, "out"), "m: 1");
    set(&mut doc, "d", "value", 1.0);
    assert_eq!(
        (shown(&doc, "c3"), shown(&doc, "c4")),
        ("t: hi".into(), "t: hi".into())
    );
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(
        (shown(&doc, "c3"), shown(&doc, "c4")),
        ("t: hi".into(), "t: hi".into())
    );
}

/// The codes of a document's diagnostics, but for accessibility's.
fn codes(doc: &Document) -> Vec<&str> {
    let all = doc.diagnostics().iter().map(|d| d.code);
    all.filter(|c| !c.starts_with("doenet-a")).collect()
}

/// The tags of the elements shown, each inside its container's braces, but
/// for the spans a conditional and a group are.
fn outline_of(doc: &Document) -> String {
    use cells_core::api::{Child, Element, Tree};
    use cells_core::view::{DisplayFlags, View};
    fn walk(root: &Tree, id: u32, out: &mut String) {
        let Some(Element::Component {
            component_type: name,
            children,
            ..
        }) = root.elements.get(&id)
        else {
            return;
        };
        let shown = name != "span" && name != "document";
        if shown {
            out.push_str(&format!("{name}{{"));
        }
        for c in children {
            if let Child::Element(c) = c {
                walk(root, *c, out);
            }
        }
        if shown {
            out.push('}');
        }
    }
    let root = View::new(doc, DisplayFlags::default(), Default::default()).tree(doc);
    let mut out = String::new();
    for c in &[Child::Element(root.root)] {
        if let Child::Element(c) = c {
            walk(&root, *c, &mut out);
        }
    }
    out
}

/// A tag made of what each case names is that component, in no second one
/// of its type: one section, numbered once, with its case's title.
#[test]
fn a_container_made_of_a_cases_is_that_container_alone() {
    for how in ["copy", "copyWithState", "extend"] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><conditionalContent name="c"><case condition="$b"><section name="x"><title>A</title></section></case><else><section name="x"><title>B</title></section></else></conditionalContent><section name="k" {how}="$c.x"/><section name="j"/><p name="p">$k.title $k.number $j.number</p>"#
        ))
        .unwrap();
        assert_eq!(codes(&doc), [""; 0], "{how}");
        assert_eq!(shown(&doc, "p"), "B 2 3", "{how}");
        for (ty, tag) in [("graph", "graph"), ("ol", "ol"), ("problem", "division")] {
            let doc = load(&format!(
                r#"<conditionalContent name="c"><else><{ty} name="x"/></else></conditionalContent><{ty} name="k" {how}="$c.x"/>"#
            ))
            .unwrap();
            assert_eq!(
                outline_of(&doc),
                format!("{tag}{{}}").repeat(2),
                "{how} {ty}"
            );
        }
    }
}

/// The attributes written on the tag are that component's.
#[test]
fn a_container_made_of_a_cases_has_the_attributes_written_on_it() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="c"><else><graph name="x" xMax="4"/></else></conditionalContent><graph name="k" extend="$c.x" xMin="-3" hide="$b"/><p name="p">$k.xMin $k.xMax $c.x.xMin</p><p name="q">$k.hide</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "-3 4 -10");
    assert_eq!(shown(&doc, "q"), "false");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(shown(&doc, "q"), "true");
}

/// With content of its own, it is still the one component, holding that
/// beside what its case's holds, so none is drawn in another (#5918).
#[test]
fn a_container_made_of_a_cases_holds_content_of_its_own_too() {
    let made = |ty: &str, more: &str| {
        load(&format!(
            r#"<conditionalContent name="c"><else><{ty} name="x"/></else></conditionalContent><{ty} name="k" extend="$c.x">{more}</{ty}>"#
        ))
        .unwrap()
    };
    for (ty, more, one, with) in [
        ("graph", "<point/>", "graph{}", "graph{}graph{point{}}"),
        (
            "section",
            "<p>m</p>",
            "division{}",
            "division{}division{p{}}",
        ),
    ] {
        let doc = made(ty, more);
        assert_eq!(codes(&doc), [""; 0], "{ty}");
        assert_eq!(outline_of(&made(ty, "")), one.repeat(2));
        assert_eq!(outline_of(&doc), with);
    }
    assert_eq!(codes(&made("p", "more")), [""; 0]);
}

/// Where the cases or options write different attributes, or read one from a
/// value, each it doesn't write is that of the one shown (#5918).
#[test]
fn one_with_content_of_its_own_reads_the_attributes_of_the_one_shown() {
    let more = r#"<graph name="k" extend="$c.g"><point/></graph><p name="p">$k.xMin $k.xMax</p>"#;
    // The case shown, as it changes.
    let mut doc = load(&format!(
        r#"<number name="a">-6</number><booleanInput name="b"/><conditionalContent name="c"><case condition="$b"><graph name="g" xMin="$a" xMax="7"/></case><else><graph name="g" xMin="-4"/></else></conditionalContent>{more}"#
    ))
    .unwrap();
    assert_eq!(codes(&doc), [""; 0]);
    assert_eq!(shown(&doc, "p"), "-4 10");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(shown(&doc, "p"), "-6 7");
    set(&mut doc, "a", "value", -8.0);
    assert_eq!(shown(&doc, "p"), "-8 7");
    // The option picked.
    let doc = load(&format!(
        r#"<setup><select name="c"><option><graph name="g" xMin="-3"/></option><option><graph name="g" xMax="7"/></option></select></setup>{more}"#
    ))
    .unwrap();
    assert_eq!(codes(&doc), [""; 0]);
    assert!(["-3 10", "-10 7"].contains(&shown(&doc, "p").as_str()));
}

/// So are `hide`, a section's `boxed` and whether a graph's axis is drawn.
#[test]
fn one_with_content_of_its_own_has_the_settings_of_the_one_shown() {
    let cases = |one: &str, other: &str, more: &str| {
        format!(
            r#"<booleanInput name="b"/><setup><conditionalContent name="c"><case condition="$b">{one}</case><else>{other}</else></conditionalContent></setup>{more}"#
        )
    };
    let graph = cases(
        r#"<graph name="g" displayXAxis="false"/>"#,
        r#"<graph name="g" displayYAxis="false"/>"#,
        r#"<graph name="k" extend="$c.g"><point/></graph><p name="p">$k.displayXAxis $k.displayYAxis</p>"#,
    );
    let mut doc = load(&graph).unwrap();
    assert_eq!(codes(&doc), [""; 0]);
    assert_eq!(shown(&doc, "p"), "true false");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(shown(&doc, "p"), "false true");

    let section = cases(
        r#"<section name="g" hide><p>one</p></section>"#,
        r#"<section name="g" boxed><p>two</p></section>"#,
        r#"<div name="d"><section name="k" extend="$c.g"><p>more</p></section></div>"#,
    );
    let read = r#"<p name="p">$k.hide $k.boxed</p>"#;
    let mut doc = load(&format!("{section}{read}")).unwrap();
    assert_eq!(codes(&doc), [""; 0]);
    assert_eq!(shown(&doc, "p"), "false true");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(shown(&doc, "p"), "true false");

    // Drawn so where nothing reads them.
    let mut doc = load(&section).unwrap();
    let k = doc.resolve_path("k").unwrap();
    assert_eq!(doc.attr_through(k, "boxed").as_deref(), Some("true"));
    assert!(shown(&doc, "d").contains("more"));
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(doc.attr_through(k, "boxed").as_deref(), Some("false"));
    assert!(!shown(&doc, "d").contains("more"));
}

/// A copy's own start at those of the option picked, and change alone.
#[test]
fn a_copy_with_content_of_its_own_starts_at_the_attributes_of_the_one_picked() {
    let mut doc = load(
        r#"<setup><select name="c"><option><graph name="g" xMin="-3" displayXAxis="false"/></option><option><graph name="g" xMin="-3" displayYAxis="false" xMax="10"/></option></select></setup><graph name="k" copy="$c.g"><point/></graph><p name="p">$k.xMin $k.xMax</p><p name="q">$c.g.xMin $c.g.xMax</p><p name="r">$k.displayXAxis $k.displayYAxis</p>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), [""; 0]);
    assert_eq!(shown(&doc, "p"), "-3 10");
    assert!(["true false", "false true"].contains(&shown(&doc, "r").as_str()));
    set(&mut doc, "k", "xMin", -5.0);
    assert_eq!(shown(&doc, "p"), "-5 10");
    assert_eq!(shown(&doc, "q"), "-3 10");
}

#[test]
fn a_copy_of_a_section_picked_has_its_settings() {
    let doc = load(
        r#"<setup><select name="c"><option><section name="g" boxed hide="false"><p>a</p></section></option><option><section name="g" boxed="true"><p>b</p></section></option></select></setup><section name="k" copy="$c.g"><p>more</p></section><p name="p">$k.boxed $k.hide</p>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), [""; 0]);
    assert_eq!(shown(&doc, "p"), "true false");
    assert!(shown(&doc, "k").contains("more"));
}

/// A copy holds the case shown at load (COPIES-1.1), and its attributes.
#[test]
fn a_copy_with_content_of_its_own_holds_the_case_shown_at_load() {
    let mut doc = load(
        r#"<booleanInput name="b"/><setup><conditionalContent name="c"><case condition="$b"><graph name="g" xMin="-7" hide><point name="a">(1,2)</point></graph></case><else><graph name="g" xMin="-4"><point name="a">(3,4)</point></graph></else></conditionalContent></setup><graph name="k" copy="$c.g"><point/></graph><p name="p">$k.xMin $k.hide</p><p name="q">$c.g.xMin</p><p name="r"><collect from="$k" componentType="point"/></p>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), [""; 0]);
    let held = "-4 false";
    let points = shown(&doc, "r");
    assert!(points.contains("3,") && !points.contains("1,"), "{points}");
    assert_eq!(shown(&doc, "p"), held);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(shown(&doc, "q"), "-7");
    assert_eq!(shown(&doc, "p"), held);
    assert_eq!(shown(&doc, "r"), points);
}

/// An attribute each option gives by a reference stays live in a copy
/// (COPIES-1.6).
#[test]
fn a_copy_of_one_picked_follows_the_values_its_attributes_read() {
    let mut doc = load(
        r#"<number name="n">-3</number><setup><select name="c"><option><graph name="g" xMin="$n" xMax="5"/></option><option><graph name="g" xMin="$n" xMax="6"/></option></select></setup><graph name="k" copy="$c.g"><point/></graph><p name="p">$k.xMin</p>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), [""; 0]);
    assert_eq!(shown(&doc, "p"), "-3");
    set(&mut doc, "n", "value", -6.0);
    assert_eq!(shown(&doc, "p"), "-6");
}

/// An axis given by a word, half of it drawn, is drawn so (#5918).
#[test]
fn a_graph_holding_what_a_case_does_draws_the_half_axis_the_case_says() {
    let portions =
        |doc: &Document| ["xAxisPortion", "yAxisPortion"].map(|p| common::v(doc, "k", p));
    let g = r#"<booleanInput name="b"/><text name="w">negativeOnly</text><setup><conditionalContent name="c"><case condition="$b"><graph name="g" displayXAxis="positiveOnly"/></case><else><graph name="g" displayYAxis="$w" displayXAxis="none"/></else></conditionalContent></setup><graph name="k" extend="$c.g"><point/></graph><p name="p">$k.displayXAxis $k.displayYAxis</p>"#;
    let mut doc = load(g).unwrap();
    assert_eq!(codes(&doc), [""; 0]);
    assert_eq!(portions(&doc), [0.0, 3.0]);
    assert_eq!(shown(&doc, "p"), "false true");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(portions(&doc), [2.0, 1.0]);
    assert_eq!(shown(&doc, "p"), "true true");
}
