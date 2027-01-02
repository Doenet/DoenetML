//! An `<m>` is drawn as what it names shows: the case of a conditional that is
//! chosen and no other (CHOICES-1.3), an iteration or a pick as one item
//! (LISTS-1.1), a boolean input as true or false (#4030).

mod common;

use std::collections::HashMap;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::text;

/// The LaTeX each element of type `ty` is drawn by, in order.
fn drawn(doc: &Document, ty: &str) -> Vec<String> {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.tree(doc)).unwrap();
    let mut found: Vec<(u64, String)> = (root["elements"].as_object().unwrap().iter())
        .filter(|(_, e)| e["type"] == ty)
        .map(|(id, e)| {
            let latex = e["properties"]["latex"].as_str().unwrap();
            (id.parse().unwrap(), latex.to_string())
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, latex)| latex).collect()
}

#[test]
fn of_a_conditional_the_case_chosen() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="d"><case condition="$b"><math>x</math></case><else>7</else></conditionalContent>
        <conditionalContent name="w" condition="$b">1+<number>2</number></conditionalContent>
        <p><m>a=$d</m><m>b=$w</m><m>c=<conditionalContent condition="$b">4</conditionalContent></m><me>d=$d</me></p><md><mrow>$d+1</mrow><mrow>$w</mrow></md>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(drawn(&doc, "m"), ["a=7", "b=", "c="]);
    assert_eq!(drawn(&doc, "me"), ["d=7"]);
    assert_eq!(drawn(&doc, "md"), [r"\notag 7+1\\\notag "]);
    common::set(&mut doc, "b", "value", 1.0);
    assert_eq!(drawn(&doc, "m"), ["a=x", "b=1+2", "c=4"]);
    assert_eq!(drawn(&doc, "me"), ["d=x"]);
    assert_eq!(drawn(&doc, "md"), [r"\notag x+1\\\notag 1+2"]);
}

/// Its `latex`, and the math made from it, are of that case too.
#[test]
fn its_latex_is_of_the_case_chosen() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="d"><case condition="$b"><math>x/2</math></case><else><math>y</math></else></conditionalContent>
        <m name="k">a=$d</m><p name="p">$k.latex|<math><m>$d+1</m></math></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "a=y|y + 1");
    common::set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), r"a=\frac{x}{2}|x/2 + 1");
}

#[test]
fn of_a_repeat_or_a_select_an_item_each() {
    let doc = load(
        r#"<repeat name="r" for="1 2 3" valueName="v">a$v</repeat><select name="s"><option>1+<number>2</number></option></select><select name="t" numToSelect="2" withReplacement><option>a<number>1</number></option></select><repeat name="n" for="1 2" valueName="v">$v</repeat>
        <p><m>$r</m><m>x=$s</m><m>$t</m><m>$n</m></p>"#,
    )
    .unwrap();
    assert_eq!(drawn(&doc, "m"), ["a1, a2, a3", "x=1+2", "a1, a1", "1, 2"]);
}

#[test]
fn nothing_of_a_setup() {
    let doc = load(
        r#"<group name="g"><setup><number>8</number></setup><math>x</math></group><p><m>$g</m></p>"#,
    )
    .unwrap();
    assert_eq!(drawn(&doc, "m"), ["x"]);
}

#[test]
fn of_an_input_what_it_holds() {
    let doc = load(
        r#"<p name="p"><m>y = <booleanInput><label>c</label></booleanInput></m>|<m><booleanInput prefill="true"><label>c</label></booleanInput></m>|<m><mathInput prefill="x"><label>c</label></mathInput> + 1</m></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "y = false|true|x + 1");
    assert_eq!(drawn(&doc, "m"), ["y = false", "true", "x + 1"]);
}
