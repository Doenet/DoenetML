//! Props and tags the current core has that fit the cells core's
//! machinery as it stands (ADR 0092): what a paragraph shows of them and
//! the values a renderer or a reference reads.

mod common;
use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn a_boolean_input_shows_its_value_not_its_label() {
    let doc = load(
        r#"<p name="p"><booleanInput name="bi" prefill="true"><label>green</label></booleanInput></p>
           <p name="q"><booleanInput name="bj"><label>red</label></booleanInput></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "true");
    assert_eq!(text(&doc, "q"), "false");
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_curve_is_drawn_by_its_functions_in_its_childrens_variable() {
    let mut doc = load(
        r#"<graph>
             <curve name="f" variable="t">t^3 - t</curve>
             <curve name="p">(5x^3, 3x^2)</curve>
             <curve name="q"><function variables="q" domain="[0, 1]">2q</function><function>x + 1</function></curve>
             <curve name="s" through="(1, 2) (3, 4)"/>
           </graph>"#,
    )
    .unwrap();
    let at = |doc: &mut Document, name: &str, k: usize, x: f64| {
        let c = doc.resolve_path(name).unwrap();
        doc.curve_function_value(c, k, x)
    };
    assert_eq!(at(&mut doc, "f", 0, 2.0), Some(6.0));
    assert_eq!(at(&mut doc, "f", 1, 2.0), None);
    assert_eq!(at(&mut doc, "p", 0, 2.0), Some(40.0));
    assert_eq!(at(&mut doc, "p", 1, 2.0), Some(12.0));
    assert_eq!(at(&mut doc, "q", 0, 0.5), Some(1.0));
    assert!(at(&mut doc, "q", 0, 2.0).unwrap().is_nan());
    assert_eq!(at(&mut doc, "q", 1, 2.0), Some(3.0));
    assert_eq!(at(&mut doc, "s", 0, 2.0), None);
    let f = doc.resolve_path("f").unwrap();
    let variable = doc.prop_cells(f, "variableForChild").unwrap()[0];
    assert_eq!(doc.math_text(variable), "t");
    assert_eq!(reference::check(&doc), None);
}

/// A text an `<updateValue>` waits on a click of is a click target, for a
/// renderer; one it waits on with `triggerWhen` given is not. What a
/// click presses is the update value's spec.
#[test]
fn a_text_waited_on_for_a_click_is_a_click_target() {
    let doc = load(
        r#"<p><text name="t">here</text> <text name="u">there</text> <text name="v">other</text></p>
           <number name="n">0</number>
           <updateValue name="uv" target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t" />
           <updateValue name="uw" target="$n" newValue="$n+10" triggerWhen="false" triggerWhenObjectsClicked="$u" />"#,
    )
    .unwrap();
    let c = |doc: &Document, name: &str| doc.resolve_path(name).unwrap();
    assert!(doc.click_target(c(&doc, "t")));
    assert!(!doc.click_target(c(&doc, "u")));
    assert!(!doc.click_target(c(&doc, "v")));
}

/// A text only an action in content not shown waits on a click of is no
/// click target until that content shows, and none again once it is
/// hidden (ACTIONS-1.1, #5809).
#[test]
fn a_text_an_action_not_shown_waits_on_is_no_click_target() {
    let mut doc = load(
        r#"<booleanInput name="on"/><p><text name="t">a</text></p><number name="n">0</number>
           <conditionalContent condition="$on"><updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t"/></conditionalContent>"#,
    )
    .unwrap();
    let t = doc.resolve_path("t").unwrap();
    assert!(!doc.click_target(t));
    common::set(&mut doc, "on", "value", 1.0);
    assert!(doc.click_target(t));
    common::set(&mut doc, "on", "value", 0.0);
    assert!(!doc.click_target(t));
}

/// A list entry an index from a value names waits on a click of the entry
/// the index names when the click comes (LISTS-2.6, NAMES-1.3, #5801).
#[test]
fn an_entry_an_index_from_a_value_names_is_clicked() {
    let mut doc = load(
        r#"<graph name="g"><list name="l" type="point"><point>(1,2)</point> (3,4)</list></graph>
           <mathInput name="i" prefill="2"/><number name="n">0</number>
           <updateValue triggerWhenObjectsClicked="$l[$i]" target="$n" newValue="$n+1"/>"#,
    )
    .unwrap();
    let entry = |doc: &Document, k: usize| doc.resolve_path(&format!("l[{k}]")).unwrap();
    let (first, second) = (entry(&doc, 1), entry(&doc, 2));
    assert!(doc.click_target(second) && !doc.click_target(first));
    doc.act(first, "pointClicked", &[]);
    assert_eq!(text(&doc, "n"), "0");
    doc.act(second, "pointClicked", &[]);
    assert_eq!(text(&doc, "n"), "1");
    common::type_into(&mut doc, "i", "1");
    assert!(doc.click_target(first) && !doc.click_target(second));
    doc.act(second, "pointClicked", &[]);
    assert_eq!(text(&doc, "n"), "1");
    doc.act(first, "pointClicked", &[]);
    assert_eq!(text(&doc, "n"), "2");
}

/// What waits on an action every case declares waits on each case's: it was
/// refused (#3163, #3840).
#[test]
fn a_trigger_naming_an_action_of_every_case_follows_the_one_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"/><number name="k">0</number><p name="p"><number name="n">0</number> <number name="m">0</number></p>
           <conditionalContent name="cc"><case condition="$b"><updateValue name="x" target="$k" newValue="7"/></case><else><updateValue name="x" target="$k" newValue="5"/></else></conditionalContent>
           <updateValue triggerWith="$cc.x" target="$n" newValue="$n+1"/><triggerSet triggerWith="$cc.x"><updateValue target="$m" newValue="$k"/></triggerSet>"#,
    )
    .unwrap();
    let act = |doc: &mut Document| {
        let x = doc.resolve_path("cc.x").unwrap();
        doc.act(x, "updateValue", &[]);
    };
    act(&mut doc);
    assert_eq!(text(&doc, "p"), "1 5");
    common::set(&mut doc, "b", "value", 1.0);
    act(&mut doc);
    assert_eq!(text(&doc, "p"), "2 7");
}

/// A trigger naming what every case declares waits on a click of each
/// case's, one an index from a value chooses too
/// (ACTIONS-1.1, CHOICES-1.5, #5909).
#[test]
fn a_name_every_case_declares_is_clicked() {
    let mut doc = load(
        r#"<booleanInput name="b"/><mathInput name="i" prefill="2"/><number name="n">0</number><number name="m">0</number>
           <repeatForSequence name="r" from="1" to="2"><conditionalContent name="cc">
             <case condition="$b"><text name="x">B</text></case>
             <else><text name="x">A</text></else></conditionalContent></repeatForSequence>
           <updateValue triggerWhenObjectsClicked="$r[1].cc.x" target="$n" newValue="$n+1"/>
           <updateValue triggerWhenObjectsClicked="$r[$i].cc.x" target="$m" newValue="$m+1"/>"#,
    )
    .unwrap();
    let click = |doc: &mut Document, k: usize| {
        let x = doc.resolve_path(&format!("r[{k}].cc.x")).unwrap();
        assert!(doc.click_target(x));
        doc.act(x, "textClicked", &[]);
        format!("{} {}", text(doc, "n"), text(doc, "m"))
    };
    assert_eq!(click(&mut doc, 1), "1 0");
    assert_eq!(click(&mut doc, 2), "1 1");
    common::set(&mut doc, "b", "value", 1.0);
    assert_eq!(click(&mut doc, 1), "2 1");
    assert_eq!(click(&mut doc, 2), "2 2");
    common::type_into(&mut doc, "i", "1");
    assert_eq!(click(&mut doc, 1), "3 3");
}

/// So is a text entry of a list, which its list holds as a value (#5801).
#[test]
fn a_text_entry_an_index_from_a_value_names_is_clicked() {
    let mut doc = load(
        r#"<graph name="g"><list name="l" type="text"><text>a</text> <text>b</text></list></graph>
           <mathInput name="i" prefill="2"/><number name="n">0</number>
           <updateValue triggerWhenObjectsClicked="$l[$i]" target="$n" newValue="$n+1"/>"#,
    )
    .unwrap();
    let entry = |doc: &Document, k: usize| doc.resolve_path(&format!("l[{k}]")).unwrap();
    let (first, second) = (entry(&doc, 1), entry(&doc, 2));
    assert!(doc.click_target(second) && !doc.click_target(first));
    doc.act(second, "textClicked", &[]);
    assert_eq!(text(&doc, "n"), "1");
    common::type_into(&mut doc, "i", "1");
    assert!(doc.click_target(first) && !doc.click_target(second));
    doc.act(second, "textClicked", &[]);
    assert_eq!(text(&doc, "n"), "1");
    doc.act(first, "textClicked", &[]);
    assert_eq!(text(&doc, "n"), "2");
}
