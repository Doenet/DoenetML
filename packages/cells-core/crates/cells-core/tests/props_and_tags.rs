//! Props and tags the current core has that fit the cells core's
//! machinery as it stands (ADR 0092): what a paragraph shows of them and
//! the values a renderer or a reference reads.

mod common;
use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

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

#[test]
fn a_click_on_a_text_presses_what_waits_on_it() {
    let mut doc = load(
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
    let (t, u, v) = (c(&doc, "t"), c(&doc, "u"), c(&doc, "v"));
    doc.act(t, "textClicked", &[]);
    assert_eq!(text(&doc, "n"), "1");
    doc.act(u, "textClicked", &[]);
    assert_eq!(text(&doc, "n"), "1");
    doc.act(v, "textClicked", &[]);
    assert_eq!(text(&doc, "n"), "1");
    doc.act(t, "textClicked", &[]);
    assert_eq!(text(&doc, "n"), "2");
}
