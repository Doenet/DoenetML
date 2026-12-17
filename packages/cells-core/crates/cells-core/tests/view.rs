//! The flat DAST a viewer is sent (ADR 0120, step 5): what the host's
//! flags withhold, the props that name other elements, and what a tick
//! changes. Its parity with the TypeScript bridge is checked over the
//! principle cases (`doenetml-worker-javascript/src/test/principles/
//! viewParity.test.ts`).

use std::collections::HashMap;

use cells_core::api::{FlatDastContent, FlatDastElement, FlatDastRoot, SolutionDisplayMode};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use cells_core::{Document, Request};
use serde_json::Value;

fn view(doc: &Document, flags: DisplayFlags) -> (View, FlatDastRoot) {
    let mut view = View::new(doc, flags, HashMap::new());
    let root = view.flat_dast(doc);
    (view, root)
}

/// The names of the elements a walk from the root reaches.
fn shown(root: &FlatDastRoot) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack: Vec<u32> = root
        .children
        .iter()
        .filter_map(|c| match c {
            FlatDastContent::Element(e) => Some(e.id),
            FlatDastContent::Text(_) => None,
        })
        .collect();
    while let Some(id) = stack.pop() {
        let (name, children) = match &root.elements[&id] {
            FlatDastElement::Element { name, children, .. } => (name.clone(), children),
            FlatDastElement::Error { children, .. } => ("error".into(), children),
        };
        out.push(name);
        for c in children.iter().rev() {
            if let FlatDastContent::Element(e) = c {
                stack.push(e.id);
            }
        }
    }
    out
}

fn element<'a>(
    root: &'a FlatDastRoot,
    view: &View,
    doc: &Document,
    name: &str,
) -> &'a FlatDastElement {
    let c = doc.resolve_path(name).unwrap();
    &root.elements[&view.id_of(c).unwrap()]
}

fn props(e: &FlatDastElement) -> &std::collections::BTreeMap<String, Value> {
    match e {
        FlatDastElement::Element { data, .. } => &data.props,
        FlatDastElement::Error { .. } => panic!("an error box"),
    }
}

const HIDDEN: &str = r#"<p>Before</p>
<hint name="h"><p>A hint</p></hint>
<solution name="s"><p>A solution</p></solution>"#;

#[test]
fn the_flags_withhold_hints_and_solutions() {
    let doc = load(HIDDEN).unwrap();
    let (_, all) = view(&doc, DisplayFlags::default());
    assert_eq!(shown(&all), ["document", "p", "hint", "p", "solution"]);
    let exam = DisplayFlags {
        show_hints: false,
        solution_display_mode: SolutionDisplayMode::None,
        ..DisplayFlags::default()
    };
    let (_, withheld) = view(&doc, exam);
    assert_eq!(shown(&withheld), ["document", "p"]);
}

#[test]
fn a_solution_sends_what_it_holds_once_open() {
    let mut doc = load(HIDDEN).unwrap();
    let (mut v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &v, &doc, "s"))["open"],
        Value::Bool(false)
    );
    let s = doc.resolve_path("s").unwrap();
    let open = doc.prop_cells(s, "open").unwrap()[0];
    let tick = doc.request(&[Request {
        cell: open,
        value: 1.0,
    }]);
    let diff = v.after_tick(&doc, &tick);
    let id = v.id_of(s).unwrap();
    let update = &diff.elements[&id];
    assert_eq!(
        update.changed_state.as_ref().unwrap()["open"],
        Value::Bool(true)
    );
    // What it holds is new to the viewer, and sent whole.
    let FlatDastContent::Element(p) = &update.new_children.as_ref().unwrap()[0] else {
        panic!("the solution's paragraph");
    };
    assert!(diff.elements[&p.id].new_flat_dast_element.is_some());
}

#[test]
fn a_displayed_solution_is_open_for_good() {
    let doc = load(HIDDEN).unwrap();
    let flags = DisplayFlags {
        solution_display_mode: SolutionDisplayMode::Displayed,
        ..DisplayFlags::default()
    };
    let (v, root) = view(&doc, flags);
    let s = props(element(&root, &v, &doc, "s"));
    assert_eq!(s["open"], Value::Bool(true));
    assert_eq!(s["canBeClosed"], Value::Bool(false));
    assert_eq!(
        shown(&root),
        ["document", "p", "hint", "p", "solution", "p"]
    );
}

#[test]
fn a_division_names_its_title_and_does_not_show_it_as_a_child() {
    let doc =
        load(r#"<section name="sec"><title name="t">Intro</title><p>Text</p></section>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let sec = element(&root, &v, &doc, "sec");
    let t = v.id_of(doc.resolve_path("t").unwrap()).unwrap();
    assert_eq!(props(sec)["title"], Value::from(t));
    assert_eq!(props(sec)["codeNumber"], Value::from("1"));
    let FlatDastElement::Element { name, children, .. } = sec else {
        panic!("a division");
    };
    assert_eq!(name, "division");
    assert!(
        !children
            .iter()
            .any(|c| matches!(c, FlatDastContent::Element(e) if e.id == t))
    );
    // The title is sent all the same: the division names it.
    assert!(root.elements.contains_key(&t));
}

#[test]
fn a_list_is_separated_by_commas() {
    let doc =
        load(r#"<p name="p"><group displayWithCommas><em>a</em><em>b</em><em>c</em></group></p>"#)
            .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let FlatDastElement::Element { children, .. } = element(&root, &v, &doc, "p") else {
        panic!("a paragraph");
    };
    let texts: Vec<&str> = children
        .iter()
        .filter_map(|c| match c {
            FlatDastContent::Text(t) => Some(t.as_str()),
            FlatDastContent::Element(_) => None,
        })
        .collect();
    assert_eq!(texts, [", ", ", "]);
}

#[test]
fn ids_stay_the_same_across_a_rebuild() {
    let mut doc = load(
        r#"<booleanInput name="b"/>
<conditionalContent><case condition="$b"><p name="yes">Yes</p></case><else><p name="no">No</p></else></conditionalContent>
<p name="after">After</p>"#,
    )
    .unwrap();
    let (mut v, root) = view(&doc, DisplayFlags::default());
    let after = v.id_of(doc.resolve_path("after").unwrap()).unwrap();
    assert!(shown(&root).contains(&"p".to_string()));
    let b = doc.resolve_path("b").unwrap();
    let cell = doc.prop_cells(b, "value").unwrap()[0];
    let tick = doc.request(&[Request { cell, value: 1.0 }]);
    let diff = v.after_tick(&doc, &tick);
    assert_eq!(v.id_of(doc.resolve_path("after").unwrap()), Some(after));
    assert!(!diff.elements.is_empty());
}

#[test]
fn a_given_answer_is_withheld_as_a_solution_is() {
    let doc = load(r#"<p>Question</p><givenAnswer name="g"><p>42</p></givenAnswer>"#).unwrap();
    let none = DisplayFlags {
        solution_display_mode: SolutionDisplayMode::None,
        ..DisplayFlags::default()
    };
    let (_, withheld) = view(&doc, none);
    assert_eq!(shown(&withheld), ["document", "p"]);
    // Closed, it holds nothing yet.
    let (v, closed) = view(&doc, DisplayFlags::default());
    let g = v.id_of(doc.resolve_path("g").unwrap()).unwrap();
    let FlatDastElement::Element { children, .. } = &closed.elements[&g] else {
        panic!("a given answer");
    };
    assert!(
        !children
            .iter()
            .any(|c| matches!(c, FlatDastContent::Element(_)))
    );
}

#[test]
fn an_inputs_label_is_its_label_child_with_math_as_latex() {
    let doc = load(r#"<textInput name="t"><label>Speed <m>v</m></label></textInput>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let t = props(element(&root, &v, &doc, "t"));
    assert_eq!(t["label"], Value::from("Speed \\(v\\)"));
    assert_eq!(t["labelHasLatex"], Value::Bool(true));
}

#[test]
fn an_inputs_credit_is_withheld_without_show_correctness() {
    let doc = load(
        r#"<answer name="a"><textInput name="t"/><award><when>$t = hi</when></award></answer>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert!(props(element(&root, &v, &doc, "t")).contains_key("creditAchieved"));
    let flags = DisplayFlags {
        show_correctness: false,
        ..DisplayFlags::default()
    };
    let (v, root) = view(&doc, flags);
    let t = props(element(&root, &v, &doc, "t"));
    assert!(!t.contains_key("creditAchieved"));
    assert_eq!(t["showCorrectness"], Value::Bool(false));
}

#[test]
fn shuffled_choices_are_sent_and_numbered_as_shown() {
    let doc = load(
        r#"<choiceInput name="ci" shuffleOrder><choice name="c1">one</choice><choice name="c2">two</choice><choice name="c3">three</choice><choice name="c4">four</choice></choiceInput>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let FlatDastElement::Element { children, .. } = element(&root, &v, &doc, "ci") else {
        panic!("a choice input");
    };
    let sent: Vec<u32> = children
        .iter()
        .filter_map(|c| match c {
            FlatDastContent::Element(e) => Some(e.id),
            FlatDastContent::Text(_) => None,
        })
        .collect();
    assert_eq!(sent.len(), 4);
    // The ids rise in the order the choices are sent, whatever order they
    // were written in.
    let mut sorted = sent.clone();
    sorted.sort_unstable();
    assert_eq!(sent, sorted);
}

/// The layout containers' attributes are sent as written, and the viewer
/// resolves them (ADR 0089): a side-by-side names the `<sbsGroup>` it sits
/// in, whose element carries the group's own, and a tabular carries its
/// `<column>`s'.
#[test]
fn layout_attributes_are_sent_as_written() {
    let doc = load(
        r#"<sbsGroup name="g" widths="30% 70%">
<sideBySide name="sbs" margins="2%"><p>a</p><p>b</p></sideBySide>
</sbsGroup>
<sideBySide name="alone"><p>c</p></sideBySide>
<tabular name="t" width="80%" topBorder="Minor">
<column width="25%"/><column halign="center"/>
<row name="r" header><cell name="c" colSpan="2">A</cell></row>
</tabular>
<section name="s" boxed="false"/>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let group = element(&root, &view, &doc, "g");
    let FlatDastElement::Element { name, data, .. } = group else {
        panic!("an error box");
    };
    assert_eq!(name, "stack");
    assert_eq!(data.props["widths"], "30% 70%");
    assert_eq!(data.props["margins"], Value::Null);
    let sbs = props(element(&root, &view, &doc, "sbs"));
    assert_eq!(sbs["margins"], "2%");
    assert_eq!(sbs["widths"], Value::Null);
    assert_eq!(sbs["sbsGroup"], data.id);
    assert_eq!(
        props(element(&root, &view, &doc, "alone"))["sbsGroup"],
        Value::Null
    );
    let t = props(element(&root, &view, &doc, "t"));
    assert_eq!(t["width"], "80%");
    assert_eq!(t["topBorder"], "Minor");
    assert_eq!(t["height"], Value::Null);
    assert_eq!(
        t["columns"],
        serde_json::json!([
            { "width": "25%", "halign": null, "topBorder": null, "endBorder": null },
            { "width": null, "halign": "center", "topBorder": null, "endBorder": null },
        ])
    );
    assert_eq!(props(element(&root, &view, &doc, "r"))["header"], "");
    assert_eq!(props(element(&root, &view, &doc, "c"))["colSpan"], "2");
    let s = props(element(&root, &view, &doc, "s"));
    assert_eq!(s["boxed"], "false");
    assert_eq!(s["cascadeBoxAll"], Value::Null);
}

/// With `show_correctness` false the credit is withheld but
/// `justSubmitted` is not, so a submission still shows as saved, as on the
/// current core; nothing is colored, the credit being gone. A section-wide
/// check work is where the view sends both.
#[test]
fn without_correctness_a_submission_still_shows_as_saved() {
    let mut doc = load(
        r#"<section name="s" sectionWideCheckWork>
             <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>
           </section>"#,
    )
    .unwrap();
    let mi = doc.cell("mi", "expr").unwrap();
    let x = doc.parse_math("x").unwrap();
    doc.request(&[Request { cell: mi, value: x }]);
    let s = doc.resolve_path("s").unwrap();
    doc.act(s, "submitAllAnswers", &[]);
    let flags = DisplayFlags {
        show_correctness: false,
        ..DisplayFlags::default()
    };
    let (v, root) = view(&doc, flags);
    let section = props(element(&root, &v, &doc, "s"));
    assert!(!section.contains_key("creditAchieved"), "{section:?}");
    assert_eq!(
        section.get("justSubmitted"),
        Some(&Value::from(true)),
        "{section:?}"
    );
}
