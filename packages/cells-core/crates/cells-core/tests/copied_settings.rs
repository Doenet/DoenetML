//! A setting the view reads as the author wrote it (`boxed`,
//! `includeAutoNumber`, a legend's `position`) is on every copy of what
//! writes it (REFERENCES-1.5, ADR 0024): a reference to it, an extend, a
//! copy, and one inside a reference to a group. Each value here is the
//! current core's for the same document.

use std::collections::HashMap;

use cells_core::api::FlatDastElement;
use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::view::{DisplayFlags, View};
use serde_json::{Value, json};

/// Prop `prop` of each element a viewer is sent that has it, by its id.
fn sent(source: &str, prop: &str) -> Vec<Value> {
    let pruned = sent_by(&load(source).unwrap(), prop);
    let whole = sent_by(&load_unpruned(source).unwrap(), prop);
    assert_eq!(pruned, whole, "{prop} of {source}");
    pruned
}

fn sent_by(doc: &cells_core::Document, prop: &str) -> Vec<Value> {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = view.flat_dast(doc);
    let mut found: Vec<(u32, Value)> = root
        .elements
        .iter()
        .filter_map(|(&id, element)| match element {
            FlatDastElement::Element { data, .. } => {
                let data = serde_json::to_value(data).unwrap();
                data["props"].get(prop).map(|v| (id, v.clone()))
            }
            FlatDastElement::Error { .. } => None,
        })
        .collect();
    found.sort_by_key(|&(id, _)| id);
    found.into_iter().map(|(_, v)| v).collect()
}

/// `prop` as sent for `<tag settings>inside</tag>` and for its copy, made
/// each way a copy is.
fn of_each_copy(tag: &str, settings: &str, inside: &str, prop: &str, want: [Value; 2]) {
    let written = format!("<{tag} name=\"a\" {settings}>{inside}</{tag}>");
    for source in [
        format!("{written}$a"),
        format!("{written}<{tag} extend=\"$a\"/>"),
        format!("{written}<{tag} copy=\"$a\"/>"),
        format!("<group name=\"g\">{written}</group>$g"),
    ] {
        assert_eq!(sent(&source, prop), want, "{prop} of {source}");
    }
}

#[test]
fn a_copy_of_a_section_has_its_settings() {
    let title = "<title>T</title>";
    let [on, none] = [json!(true), json!("")];
    of_each_copy("section", "boxed", title, "boxed", [on.clone(), on.clone()]);
    let numbered = [json!("1. "), json!("2. ")];
    of_each_copy(
        "section",
        "includeAutoNumber",
        title,
        "titlePrefix",
        numbered,
    );
    let named = [json!("Section: "), json!("Section: ")];
    of_each_copy("section", "includeAutoName", title, "titlePrefix", named);
    let blank = [none.clone(), none.clone()];
    of_each_copy(
        "section",
        "noAutoTitle",
        "<p>a</p>",
        "codeNumber",
        blank.clone(),
    );
    of_each_copy(
        "table",
        "suppressTableNameInTitle",
        title,
        "titlePrefix",
        blank,
    );
    of_each_copy(
        "figure",
        "suppressFigureNameInCaption",
        "<caption>c</caption>",
        "suppressFigureNameInCaption",
        [on.clone(), on],
    );
}

/// What a copy writes itself is its own.
#[test]
fn a_copy_says_otherwise() {
    let boxed = |source| sent(source, "boxed");
    assert_eq!(
        boxed(r#"<section name="s" boxed><p>a</p></section><section extend="$s" boxed="false"/>"#),
        [json!(true), json!(false)]
    );
    assert_eq!(
        boxed(r#"<section name="s"><p>a</p></section><section extend="$s" boxed/>"#),
        [json!(false), json!(true)]
    );
}

/// What a graph draws, in a reference to the graph.
#[test]
fn a_copied_graphs_objects_have_their_settings() {
    let graph = |inside: &str| format!("<graph name=\"g\">{inside}</graph>$g");
    let legend = graph(r#"<legend position="lowerLeft"><label>a</label></legend>"#);
    assert_eq!(sent(&legend, "position"), ["lowerleft", "lowerleft"]);
    let point = graph("<point applyStyleToLabel maskLabel><label>P</label></point>");
    for prop in ["applyStyleToLabel", "maskLabel"] {
        assert_eq!(sent(&point, prop), [true, true], "{prop}");
    }
}

/// An input that extends another is described to a screen reader as it is.
#[test]
fn an_extended_input_has_its_description() {
    let input = r#"<mathInput name="m"><shortDescription>D</shortDescription></mathInput>"#;
    let described = |copy: &str| sent(&format!("{input}{copy}"), "shortDescription");
    assert_eq!(described(r#"<mathInput extend="$m"/>"#), ["D", "D"]);
    assert_eq!(described(r#"<mathInput copy="$m"/>"#), ["D", "D"]);
    assert_eq!(
        described(r#"<mathInput extend="$m"><shortDescription>E</shortDescription></mathInput>"#),
        ["D", "E"]
    );
}

/// An answer's short description names the input it makes, and an extend's
/// or a copy's own comes before the source's (COPIES-1.11).
#[test]
fn a_copy_of_an_answer_is_named_by_its_own_short_description() {
    let d = |t: &str| format!("<shortDescription>{t}</shortDescription>");
    let source = format!(
        r#"<answer name="a">{}x</answer><answer extend="$a">{}</answer>
           <answer copy="$a">{}</answer><answer extend="$a"/>"#,
        d("A"),
        d("B"),
        d("C"),
    );
    assert_eq!(
        sent(&source, "shortDescription"),
        ["A", "A", "B", "B", "C", "C", "A", "A"].map(|t| json!(t))
    );
}
