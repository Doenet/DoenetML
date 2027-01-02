//! The flat DAST a viewer is sent (ADR 0120, step 5): what the host's
//! flags withhold, the props that name other elements, and what a tick
//! changes. Its parity with the TypeScript bridge is checked over the
//! principle cases (`doenetml-worker-javascript/src/test/principles/
//! viewParity.test.ts`).

mod common;

use std::collections::HashMap;

use cells_core::api::{Child, Element, SolutionDisplayMode, Tree};
use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::view::{DisplayFlags, View};
use cells_core::{Document, Request};
use serde_json::Value;

fn view(doc: &Document, flags: DisplayFlags) -> (View, Tree) {
    let mut view = View::new(doc, flags, HashMap::new());
    let root = view.tree(doc);
    (view, root)
}

/// The names of the elements a walk from the root reaches.
fn shown(root: &Tree) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack: Vec<u32> = vec![root.root];
    while let Some(id) = stack.pop() {
        let (name, children) = match &root.elements[&id] {
            Element::Component {
                component_type: name,
                children,
                ..
            } => (name.clone(), children),
            Element::Error { children, .. } => ("error".into(), children),
        };
        out.push(name);
        for c in children.iter().rev() {
            if let Child::Element(e) = c {
                stack.push(*e);
            }
        }
    }
    out
}

fn element<'a>(root: &'a Tree, view: &View, doc: &Document, name: &str) -> &'a Element {
    let c = doc.resolve_path(name).unwrap();
    &root.elements[&view.id_of(c).unwrap()]
}

fn element_id(_root: &Tree, view: &View, doc: &Document, name: &str) -> u32 {
    view.id_of(doc.resolve_path(name).unwrap()).unwrap()
}

fn props(e: &Element) -> &std::collections::BTreeMap<String, Value> {
    match e {
        Element::Component {
            properties: data_props,
            ..
        } => data_props,
        Element::Error { .. } => panic!("an error box"),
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

/// A reference into withheld content is withheld with it (#3307): a
/// hint's title read as `$h.title`, a copy of the hint, and a reference to
/// what a solution holds are sent only when what they refer into is.
#[test]
fn a_document_names_its_title_as_its_heading_and_does_not_show_it_as_a_child() {
    let doc = load(
        r#"<document name="doc"><title name="t1">Draft</title><title name="t">Games of chance</title><p>Text</p></document>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let d = element(&root, &v, &doc, "doc");
    // Of two titles, the last one written (REFERENCES-1.7).
    let t = v.id_of(doc.resolve_path("t").unwrap()).unwrap();
    assert_eq!(props(d)["title"], Value::from(t));
    // Neither title is drawn in the body.
    assert_eq!(shown(&root), ["document", "p"]);
    assert!(root.elements.contains_key(&t));

    let untitled = load(r#"<p name="p">Text</p>"#).unwrap();
    let (_, root) = view(&untitled, DisplayFlags::default());
    let Child::Element(top) = &Child::Element(root.root) else {
        panic!("the document");
    };
    assert_eq!(props(&root.elements[top])["title"], Value::Null);
}

#[test]
fn a_feedback_is_a_box_with_a_heading_while_its_condition_holds() {
    let doc = load(
        r#"<feedback name="yes" condition="true"><p>Shown</p></feedback>
           <feedback name="no" condition="false"><p>Not shown</p></feedback>
           <conditionalContent condition="true"><p>Plain</p></conditionalContent>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    // A feedback that holds is its own element; one that does not is
    // nothing; a conditional content no author named stands as what it
    // shows (#4042).
    assert_eq!(shown(&root), ["document", "feedback", "p", "p"]);
    let yes = element(&root, &v, &doc, "yes");
    assert_eq!(props(yes)["heading"], Value::from("Feedback"));
}

/// A reference to feedbacks is a box for each one given, as a `<feedback>`
/// is, and none while none is (`docs/tags/feedback.md`,
/// feedback.answer-feedbacks, #5936). Read as a text it is their text.
#[test]
fn a_reference_to_feedbacks_is_a_box_for_each_given() {
    let mut doc = load(
        r#"<numberInput name="n"/>
           <answer name="a" numAwardsCredited="2">
             <award credit="0.4" feedbackText="A" name="w"><when>$n > 1</when></award>
             <award credit="0.6" feedbackText="B"><when>$n > 2</when></award>
           </answer>
           <p name="all">$a.feedbacks</p><p name="one">$w.feedback</p>
           <p name="first">$a.feedbacks[1]</p><p name="text"><text>$a.feedbacks</text></p>"#,
    )
    .unwrap();
    let boxes = |root: &Tree, v: &View, doc: &Document, name: &str| -> Vec<String> {
        let Element::Component { children, .. } = element(root, v, doc, name) else {
            panic!("a paragraph");
        };
        let mut out = Vec::new();
        for c in children {
            if let Child::Element(id) = c
                && let e @ Element::Component {
                    component_type,
                    children,
                    ..
                } = &root.elements[id]
                && component_type == "feedback"
            {
                assert_eq!(props(e)["heading"], Value::from("Feedback"));
                let [Child::Text(text)] = &children[..] else {
                    panic!("a feedback's text");
                };
                out.push(text.clone());
            }
        }
        out
    };
    let (mut v, root) = view(&doc, DisplayFlags::default());
    for p in ["all", "one", "first", "text"] {
        assert!(boxes(&root, &v, &doc, p).is_empty(), "{p} at load");
    }
    for (value, all, one) in [
        (3.0, &["A", "B"][..], &["A"][..]),
        (2.0, &["A"], &["A"]),
        (0.0, &[], &[]),
    ] {
        let tick = common::set(&mut doc, "n", "value", value);
        v.after_tick(&doc, &tick);
        let tick = doc.submit(doc.resolve_path("a").unwrap());
        // What the tick tells the viewer is what a fresh look shows.
        v.after_tick(&doc, &tick);
        let root = v.tree(&doc);
        assert_eq!(boxes(&root, &v, &doc, "all"), all, "{value}");
        assert_eq!(boxes(&root, &v, &doc, "one"), one, "{value}");
        assert_eq!(boxes(&root, &v, &doc, "first"), one, "{value}");
        assert!(boxes(&root, &v, &doc, "text").is_empty());
    }
}

#[test]
fn a_reference_into_withheld_content_is_withheld() {
    let doc = load(
        r#"<hint name="h"><title>A</title><title>B</title><p>x</p></hint>
           <p>$h.title</p><p>$h</p>
           <solution><p name="sp">A solution</p></solution><p>$sp</p>"#,
    )
    .unwrap();
    let (_, all) = view(&doc, DisplayFlags::default());
    let everything = shown(&all);
    assert_eq!(
        everything.iter().filter(|t| **t == "hint").count(),
        2,
        "{everything:?}"
    );
    assert!(everything.iter().any(|t| t == "title"), "{everything:?}");
    let exam = DisplayFlags {
        show_hints: false,
        solution_display_mode: SolutionDisplayMode::None,
        ..DisplayFlags::default()
    };
    let (_, withheld) = view(&doc, exam);
    assert_eq!(shown(&withheld), ["document", "p", "p", "p"]);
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
    assert_eq!(update.properties().unwrap()["open"], Value::Bool(true));
    // What it holds is new to the viewer, and sent whole.
    let Child::Element(p) = &update.children().unwrap()[0] else {
        panic!("the solution's paragraph");
    };
    assert!(diff.elements[p].element().is_some());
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
    let Element::Component {
        component_type: name,
        children,
        ..
    } = sec
    else {
        panic!("a division");
    };
    assert_eq!(name, "division");
    assert!(
        !children
            .iter()
            .any(|c| matches!(c, Child::Element(e) if *e == t))
    );
    // The title is sent all the same: the division names it.
    assert!(root.elements.contains_key(&t));
}

#[test]
fn a_division_names_the_element_doenetviewer_draws_it_in() {
    let doc = load(
        r#"<section name="s"><p>a</p></section><section name="t"><title>Hi</title><p>b</p></section><problem name="pr"><p>c</p></problem><part name="pt"><p>d</p></part><aside name="as"><p>e</p></aside>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = |name: &str| props(element(&root, &v, &doc, name)).clone();
    // As `DoenetViewer` draws each.
    assert_eq!(p("s")["containerTag"], "section");
    assert_eq!(p("pr")["containerTag"], "article");
    assert_eq!(p("pt")["containerTag"], "div");
    assert_eq!(p("as")["containerTag"], "aside");
}

#[test]
fn a_division_sends_the_heading_level_doenetviewer_draws_its_title_at() {
    let doc = load(
        r#"<section name="s"><section name="ss"><p>a</p></section><problem name="pr"><p>b</p></problem><aside name="inner"><p>c</p></aside></section><aside name="as"><p>d</p></aside><paragraphs name="ps"><p>e</p></paragraphs><problem name="top"><p>f</p></problem>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = |name: &str| props(element(&root, &v, &doc, name)).clone();
    // The current core's `level`; DoenetViewer draws `h{level + 1}`.
    assert_eq!(p("s")["divisionDepth"], 1);
    assert_eq!(p("ss")["divisionDepth"], 2);
    // Any sectioning ancestor counts, not only a section.
    assert_eq!(p("pr")["divisionDepth"], 2);
    assert_eq!(p("top")["divisionDepth"], 1);
    // Fixed by tag, wherever it is.
    // An aside or a paragraphs is one level below the division it is in,
    // as a section is (aside.depth, paragraphs.depth).
    assert_eq!(p("as")["divisionDepth"], 1);
    assert_eq!(p("inner")["divisionDepth"], 2);
    assert_eq!(p("ps")["divisionDepth"], 1);
}

#[test]
fn a_division_says_its_heading_level() {
    let doc = load(
        r#"<section name="s"><problem name="p"><aside name="a"><subsection name="u"/></aside></problem><proof name="pf"/><paragraphs name="ps"/></section><section name="w" level="5"><example name="e"/></section>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = |name: &str| props(element(&root, &v, &doc, name)).clone();
    // An aside, a proof or a paragraphs is one below the division it is
    // in, as a section is (aside.depth, #4149).
    // A written `level` sets it, and its children count from it
    // (section.depth).
    for (name, level) in [
        ("s", 1),
        ("p", 2),
        ("a", 3),
        ("u", 4),
        ("pf", 2),
        ("ps", 2),
        ("w", 5),
        ("e", 6),
    ] {
        assert_eq!(p(name)["divisionDepth"], level, "{name}");
    }
}

#[test]
fn a_division_sends_the_words_of_its_heading() {
    let doc = load(
        r#"<section name="a" includeAutoNumber><title>A</title></section><section name="b" includeAutoName includeAutoNumber><title>B</title></section><section name="c" includeAutoName><title>C</title></section><section name="d"><title>D</title></section><section name="e" includeAutoName includeAutoNumber/>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = |name: &str| props(element(&root, &v, &doc, name)).clone();
    // As section.heading draws a titled section's heading.
    assert_eq!(p("a")["titlePrefix"], "1. ");
    assert_eq!(p("b")["titlePrefix"], "Section 2: ");
    assert_eq!(p("c")["titlePrefix"], "Section: ");
    assert_eq!(p("d")["titlePrefix"], "");
    // An untitled one is headed by its automatic title alone.
    assert_eq!(p("e")["titlePrefix"], "");
}

#[test]
fn a_division_that_takes_no_rename_to_is_drawn_without_it() {
    // An error at the attribute, and the division made without it, its
    // heading too (CORE-REQUESTS row 207); a `<problems>` takes it.
    let doc = load(
        r#"<section name="s" renameTo="L"><p>a</p></section><problem name="p" renameTo="L"><p>b</p></problem><section name="t" renameTo="L" includeAutoName includeAutoNumber><title>T</title></section><problems name="ps" renameTo="Tasks"><problem><p>c</p></problem></problems>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = |name: &str| props(element(&root, &v, &doc, name)).clone();
    assert_eq!(p("s")["xrefLabel"]["label"], "Section");
    assert_eq!(p("s")["codeNumber"], "1");
    assert_eq!(p("p")["xrefLabel"]["label"], "Problem");
    assert_eq!(p("t")["titlePrefix"], "Section 2: ");
    assert_eq!(p("ps")["xrefLabel"]["label"], "Tasks");
}

#[test]
fn a_division_shown_as_a_list_item_says_so() {
    let doc = load(
        r#"<problems><problem name="a"><p>x</p></problem><problem name="b">Text</problem><problem name="c"><title>T</title><p>y</p></problem><problem name="d"><graph/></problem></problems><section name="s"><p>z</p></section>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = |name: &str| props(element(&root, &v, &doc, name)).clone();
    assert_eq!(p("a")["isListItem"], true);
    assert_eq!(p("a")["useListItemGridLayout"], true);
    assert_eq!(p("a")["firstVisibleChildAdjustedForListItem"], true);
    assert_eq!(p("a")["firstChildListItemAlignment"], "baseline");
    // Text leads it: a grid, but no component's margin to drop.
    assert_eq!(p("b")["useListItemGridLayout"], true);
    assert_eq!(p("b")["firstVisibleChildAdjustedForListItem"], false);
    // A titled item hangs its number beside its heading instead.
    assert_eq!(p("c")["isListItem"], true);
    assert_eq!(p("c")["useListItemGridLayout"], false);
    assert_eq!(p("d")["firstChildListItemAlignment"], "flex-start");
    assert_eq!(p("s")["isListItem"], false);
}

#[test]
fn a_paragraph_div_graph_or_choice_input_that_leads_a_list_item_says_so() {
    let doc = load(
        r#"<ol><li><p name="p1">a</p><p name="p2">b</p></li><li><choiceInput name="ci"><choice>x</choice></choiceInput></li><li><div name="d"><graph name="g"/></div></li></ol><p name="out">c</p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = |name: &str| props(element(&root, &v, &doc, name)).clone();
    for (name, leads, alignment) in [
        ("p1", true, "baseline"),
        ("p2", false, "none"),
        ("ci", true, "flex-start"),
        // A wrapper leads, and passes the lead to its first child.
        ("d", true, "flex-start"),
        ("g", true, "flex-start"),
        ("out", false, "none"),
    ] {
        assert_eq!(p(name)["renderInlineForListItem"], leads, "{name}");
        assert_eq!(p(name)["listItemInlineAlignment"], alignment, "{name}");
    }
}

/// A graph says which renderer draws it, as written (`doenet` when not),
/// a graph that extends another its own, and every graph `prefigure` when
/// the host's flags draw every graph with PreFigure (PreTeXt export).
#[test]
fn a_graph_says_which_renderer_draws_it() {
    let doc = load(
        r#"<graph name="g"><point>(0,0)</point></graph><graph name="pf" renderer="prefigure" extend="$g" /><graph name="d" renderer="doenet" /><graph name="own" renderer="prefigure" />"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let renderer = |name: &str| props(element(&root, &v, &doc, name))["renderer"].clone();
    assert_eq!(renderer("g"), "doenet");
    assert_eq!(renderer("own"), "prefigure");
    assert_eq!(renderer("pf"), "prefigure");
    assert_eq!(renderer("d"), "doenet");
}

/// Which child leads a list item turns on which of them hide: hiding the
/// lead hands the lead to the next, and its element says so again.
#[test]
fn hiding_a_list_items_lead_hands_the_lead_to_the_next() {
    let mut doc = load(
        r#"<booleanInput name="b"/><ol><li><p name="lead" hide="$b">x</p><choiceInput name="ci"><choice>A</choice></choiceInput></li></ol>"#,
    )
    .unwrap();
    let (mut v, root) = view(&doc, DisplayFlags::default());
    let ci = doc.resolve_path("ci").unwrap();
    let id = v.id_of(ci).unwrap();
    assert_eq!(props(&root.elements[&id])["renderInlineForListItem"], false);
    let b = doc.resolve_path("b").unwrap();
    let value = doc.prop_cells(b, "value").unwrap()[0];
    let tick = doc.request(&[Request {
        cell: value,
        value: 1.0,
    }]);
    let diff = v.after_tick(&doc, &tick);
    let changed = &diff.elements[&id];
    let leads = match (&changed.properties(), &changed.element()) {
        (Some(state), _) => state["renderInlineForListItem"].clone(),
        (None, Some(whole)) => props(whole)["renderInlineForListItem"].clone(),
        _ => panic!("the choice input changes"),
    };
    assert_eq!(leads, Value::Bool(true));
}

/// Check work turned off takes the section's button away: the view sends
/// no removal, so it sends `false` over the `true` it sent while check
/// work was on (#3973).
#[test]
fn check_work_turned_off_takes_the_sections_button_away() {
    let mut doc = load(
        r#"<booleanInput name="b"/><problem name="s" sectionWideCheckWork="$b"><answer name="a">x</answer></problem>"#,
    )
    .unwrap();
    let (mut v, _) = view(&doc, DisplayFlags::default());
    let s = doc.resolve_path("s").unwrap();
    let id = v.id_of(s).unwrap();
    let b = doc.resolve_path("b").unwrap();
    let value = doc.prop_cells(b, "value").unwrap()[0];
    let button_after = |doc: &mut Document, v: &mut View, on: f64| {
        let tick = doc.request(&[Request {
            cell: value,
            value: on,
        }]);
        let diff = v.after_tick(doc, &tick);
        let changed = &diff.elements[&id];
        match (&changed.properties(), &changed.element()) {
            (Some(state), _) => state["createSubmitAllButton"].clone(),
            (None, Some(whole)) => props(whole)["createSubmitAllButton"].clone(),
            _ => panic!("the section changes"),
        }
    };
    assert_eq!(button_after(&mut doc, &mut v, 1.0), Value::Bool(true));
    assert_eq!(button_after(&mut doc, &mut v, 0.0), Value::Bool(false));
}

/// A document that submits by itself (`autoSubmit`) shows no check-work
/// button, a container's no more than an answer's.
#[test]
fn a_container_has_no_button_where_answers_submit_themselves() {
    let source = r#"<section name="s" sectionWideCheckWork><answer>x</answer></section>"#;
    for (auto_submit, expected) in [(false, true), (true, false)] {
        let mut doc = load(source).unwrap();
        doc.set_auto_submit(auto_submit);
        let (v, root) = view(&doc, DisplayFlags::default());
        let sent = props(element(&root, &v, &doc, "s"));
        assert_eq!(sent["createSubmitAllButton"], Value::Bool(expected));
    }
}

/// Each container with a check-work button is sent whether it is disabled,
/// by its own attribute or a container's, as the answers in it are
/// (INHERITANCE-1.4): a press would be refused.
#[test]
fn a_containers_button_is_told_whether_it_is_disabled() {
    const A: &str = r#"<answer>x</answer>"#;
    let disabled = |source: &str| {
        let doc = load(source).unwrap();
        let (v, root) = view(&doc, DisplayFlags::default());
        props(element(&root, &v, &doc, "s"))["disabled"].clone()
    };
    for tag in [
        "section", "problem", "aside", "proof", "p", "div", "span", "ol", "ul",
    ] {
        for (around, written, expected) in [
            ("", "", false),
            ("", " disabled", true),
            (" disabled", "", true),
            (" disabled", r#" disabled="false""#, false),
        ] {
            let source = format!(
                r#"<section{around}><{tag} name="s" sectionWideCheckWork{written}>{A}</{tag}></section>"#
            );
            assert_eq!(disabled(&source), Value::Bool(expected), "{source}");
        }
    }
    let document = format!(r#"<document name="s" documentWideCheckWork disabled>{A}</document>"#);
    assert_eq!(disabled(&document), Value::Bool(true));
}

/// Each container with a check-work button is sent whether it shows
/// correctness, its own or the nearest around it, so the button of one that
/// doesn't says a response was saved, not how it did
/// (answer.show-correctness, #5846).
#[test]
fn a_containers_button_is_told_whether_correctness_is_shown() {
    const A: &str = r#"<answer>x</answer>"#;
    let shown = |source: &str, flags: DisplayFlags| {
        let doc = load(source).unwrap();
        let (v, root) = view(&doc, flags);
        let sent = props(element(&root, &v, &doc, "s"));
        assert!(sent.contains_key("showCorrectness"), "{source}: {sent:?}");
        sent["showCorrectness"].clone()
    };
    for tag in [
        "section", "problem", "aside", "proof", "p", "div", "span", "ol", "ul",
    ] {
        for (written, expected) in [
            ("", true),
            (r#" showCorrectness="false""#, false),
            (r#" showCorrectness="true""#, true),
        ] {
            let source = format!(r#"<{tag} name="s" sectionWideCheckWork{written}>{A}</{tag}>"#);
            assert_eq!(
                shown(&source, DisplayFlags::default()),
                Value::Bool(expected),
                "{source}"
            );
        }
        let around = format!(
            r#"<section showCorrectness="false"><{tag} name="s" sectionWideCheckWork>{A}</{tag}></section>"#
        );
        assert_eq!(
            shown(&around, DisplayFlags::default()),
            Value::Bool(false),
            "{around}"
        );
    }
    assert_eq!(
        shown(
            &format!(
                r#"<document name="s" documentWideCheckWork showCorrectness="false">{A}</document>"#
            ),
            DisplayFlags::default()
        ),
        Value::Bool(false)
    );
    // So does every answer in it hiding its own (#5964).
    for (second, expected) in [(r#"showCorrectness="false""#, false), ("", true)] {
        let source = format!(
            r#"<section name="s" sectionWideCheckWork><answer showCorrectness="false">x</answer><section><answer {second}>y</answer></section></section>"#
        );
        assert_eq!(
            shown(&source, DisplayFlags::default()),
            Value::Bool(expected),
            "{source}"
        );
    }
    // The host's flag hides it, whatever is written.
    let hidden = DisplayFlags {
        show_correctness: false,
        ..DisplayFlags::default()
    };
    assert_eq!(
        shown(
            &format!(
                r#"<section name="s" sectionWideCheckWork showCorrectness="true">{A}</section>"#
            ),
            hidden
        ),
        Value::Bool(false)
    );
}

/// A spreadsheet's row written `fixed` fixes its cells (INHERITANCE-1.1).
#[test]
fn a_spreadsheets_fixed_row_fixes_its_cells() {
    let doc = load(
        r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2">
  <row fixed><cell>a</cell><cell>b</cell></row>
  <row><cell>c</cell><cell fixed="false">d</cell></row>
</spreadsheet>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &v, &doc, "s"))["cellsFixed"],
        serde_json::json!([[true, true], [false, false]])
    );
    // A fixed spreadsheet fixes all its cells.
    let doc = load(
        r#"<spreadsheet name="t" minNumRows="2" minNumColumns="2" fixed><row><cell>given</cell></row></spreadsheet>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &v, &doc, "t"))["cellsFixed"],
        serde_json::json!([[true, true], [true, true]])
    );
}

/// A label outside a graph is a click target when an action waits on a
/// click on it, as the current core's label is (#4019).
#[test]
fn a_label_an_action_waits_on_is_a_click_target() {
    let doc = load(
        r#"<p><label name="lab">a label</label> <label name="other">other</label></p><number name="n">0</number><updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$lab" hide />"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "lab"))["clickTarget"], true);
    assert_eq!(
        props(element(&root, &v, &doc, "other"))["clickTarget"],
        false
    );
}

/// An image sends where it came from as written, as the current core
/// sends it to its renderer (#2920): text, null when not written; the
/// license codes it names, lower-cased; the license version, `4.0` unless
/// written; each license's name and URL, side by side, of its codes or
/// else of `licenseName` and `licenseUrl`. None of them is refused.
#[test]
fn an_image_sends_its_author_and_license() {
    let doc = load(
        r#"<image name="a" source="a.png" authorName="Ann" authorUrl="https://a.example" imageName="Sun" originalUrl="https://o.example" licenseCodes="CC-BY-SA mit" licenseVersion="3.0"/><image name="b" source="b.png"/><image name="c" source="c.png" licenseName="Custom License" licenseUrl="https://c.example"/>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported-attribute"),
        "{:?}",
        doc.diagnostics()
    );
    let (v, root) = view(&doc, DisplayFlags::default());
    let a = props(element(&root, &v, &doc, "a"));
    assert_eq!(a["authorName"], "Ann");
    assert_eq!(a["authorUrl"], "https://a.example");
    assert_eq!(a["imageName"], "Sun");
    assert_eq!(a["originalUrl"], "https://o.example");
    assert_eq!(a["licenseCodes"], serde_json::json!(["cc-by-sa", "mit"]));
    assert_eq!(a["licenseVersion"], "3.0");
    assert_eq!(
        a["licenseNames"],
        serde_json::json!(["Creative Commons Attribution-ShareAlike", "MIT License"])
    );
    assert_eq!(
        a["licenseUrls"],
        serde_json::json!([
            "https://creativecommons.org/licenses/by-sa/3.0/",
            "https://opensource.org/license/mit"
        ])
    );
    let b = props(element(&root, &v, &doc, "b"));
    assert_eq!(b["authorName"], Value::Null);
    assert_eq!(b["licenseCodes"], Value::Null);
    assert_eq!(b["licenseVersion"], "4.0");
    assert_eq!(b["licenseNames"], serde_json::json!([]));
    assert_eq!(b["licenseUrls"], serde_json::json!([]));
    let c = props(element(&root, &v, &doc, "c"));
    assert_eq!(c["licenseNames"], serde_json::json!(["Custom License"]));
    assert_eq!(c["licenseUrls"], serde_json::json!(["https://c.example"]));
}

/// A fraction input's boxes are described by the part each is, with no
/// credit appended (their fraction input says it), as the current core's
/// `_fractionInputComponent` is.
#[test]
fn a_fraction_inputs_boxes_say_which_part_they_are() {
    let doc = load(r#"<fractionInput name="f"/>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let boxes: Vec<_> = root
        .elements
        .values()
        .map(|e| serde_json::to_value(e).unwrap())
        .filter(|e| e["type"] == "mathInput")
        .map(|e| {
            let p = &e["properties"];
            assert_eq!(p["includeValidationStateInShortDescription"], false);
            p["shortDescription"].clone()
        })
        .collect();
    let _ = &v;
    assert_eq!(boxes, vec!["numerator", "denominator"]);
}

/// An answer written `inline` says so, as the current core's does, so
/// it flows with the sentence whatever input it holds.
/// With `colorInputsSeparately` each box of a fraction input shows the
/// credit of the awards that read it or the fraction, the answer's where
/// none does, and none with nothing entered (#5821).
#[test]
fn a_fraction_inputs_boxes_show_their_own_credit() {
    let credits = |awards: &str, typed: [&str; 2]| {
        let of = |pruned: bool| {
            let load = if pruned { load } else { load_unpruned };
            let mut doc = load(&format!(
                r#"<answer name="a" numAwardsCredited="2" colorInputsSeparately><fractionInput name="f"/>{awards}</answer>"#
            ))
            .unwrap();
            let boxes: Vec<_> = (0..doc.n_components())
                .map(|i| cells_core::CompIdx::new(i as u32))
                .filter(|&c| doc.component_type(c).tag() == "_fractionInputComponent")
                .collect();
            for (&c, text) in boxes.iter().zip(typed).filter(|(_, text)| !text.is_empty()) {
                let h = doc.parse_math_for(c, text).unwrap();
                doc.act(c, "updateImmediateValue", &[h]);
                doc.act(c, "updateValue", &[]);
            }
            doc.submit(doc.resolve_path("a").unwrap());
            let (v, root) = view(&doc, DisplayFlags::default());
            let credit = |c| {
                props(&root.elements[&v.id_of(c).unwrap()])["creditAchieved"]
                    .as_f64()
                    .unwrap()
            };
            [credit(boxes[0]), credit(boxes[1])]
        };
        let shown = of(true);
        assert_eq!(shown, of(false), "{awards}");
        shown
    };
    let num = r#"<award credit="0.5"><when>$f.numerator = 2</when></award>"#;
    let den = r#"<award credit="0.5"><when>$f.denominator = 3</when></award>"#;
    let whole = r#"<award credit="0.5"><when>$f = 2/3</when></award>"#;
    let not = r#"<award><when>$f.numerator != 5</when></award>"#;
    let both = format!("{num}{den}");
    assert_eq!(credits(&both, ["2", "5"]), [1.0, 0.0]);
    assert_eq!(credits(&both, ["4", "3"]), [0.0, 1.0]);
    assert_eq!(credits(num, ["2", "5"]), [1.0, 0.5]);
    assert_eq!(credits(&format!("{num}{whole}"), ["2", "5"]), [1.0, 0.0]);
    assert_eq!(credits(whole, ["2", "3"]), [1.0, 1.0]);
    assert_eq!(credits(not, ["", ""]), [0.0, 0.0]);
}

/// An input that is `fixed`, as written, by what holds it, or by a value a
/// reader sets, is drawn as disabled, its `disabled` still false
/// (INHERITANCE-1.4).
#[test]
fn a_fixed_input_is_drawn_as_disabled() {
    for load in [load, load_unpruned] {
        let mut doc = load(
            r#"<booleanInput name="b"/><mathInput name="m" fixed/><textInput name="t" fixed="$b"/>
<booleanInput name="u"/><section fixed><choiceInput name="c"><choice>a</choice></choiceInput><matrixInput name="x"/></section>
<fractionInput name="f" fixed/><subsetOfRealsInput name="s" fixed="$b"/><orbitalDiagramInput name="o" fixed="$b"/><slider name="l" fixed/>
<p>$m.disabled</p>"#,
        )
        .unwrap();
        let (mut v, root) = view(&doc, DisplayFlags::default());
        let sent = |doc: &Document, v: &View, root: &Tree, name: &str, prop: &str| {
            props(element(root, v, doc, name))[prop].as_bool().unwrap()
        };
        for (name, held) in [
            ("m", true),
            ("t", false),
            ("u", false),
            ("c", true),
            ("x", true),
            ("f", true),
            ("s", false),
            ("o", false),
            ("l", true),
        ] {
            assert_eq!(sent(&doc, &v, &root, name, "disabled"), held, "{name}");
        }
        assert_eq!(doc.value("m", "disabled"), Some(0.0));
        // The boxes of a fraction input and a matrix input too.
        let boxes: Vec<bool> = (0..doc.n_components())
            .map(|i| cells_core::CompIdx::new(i as u32))
            .filter(|&c| {
                ["_fractionInputComponent", "_matrixComponentInput"]
                    .contains(&doc.component_type(c).tag())
            })
            .filter_map(|c| v.id_of(c))
            .map(|id| props(&root.elements[&id])["disabled"] == true)
            .collect();
        assert_eq!(boxes, [true; 3], "the boxes");
        for name in ["s", "o"] {
            assert!(!sent(&doc, &v, &root, name, "fixed"), "{name}");
        }
        let cell = doc.cell("b", "value").unwrap();
        doc.request(&[Request { cell, value: 1.0 }]);
        assert_eq!(doc.value("b", "value"), Some(1.0));
        let root = v.tree(&doc);
        for name in ["t", "s", "o"] {
            assert!(sent(&doc, &v, &root, name, "disabled"), "{name}");
        }
        for name in ["s", "o"] {
            assert!(sent(&doc, &v, &root, name, "fixed"), "{name}");
        }
    }
}

/// An input with no response of its own (a subset of the reals input, an
/// orbital diagram input, a code editor) is told of a plain `fixed` too,
/// its own or that of what holds it, where nothing reads the prop
/// (INHERITANCE-1.4): the first two show no controls, and the last can't be
/// typed in.
#[test]
fn a_plain_fixed_is_told_of_an_input_with_no_response() {
    for load in [load, load_unpruned] {
        for (tag, prop) in [
            ("subsetOfRealsInput", "fixed"),
            ("orbitalDiagramInput", "fixed"),
            ("codeEditor", "readOnly"),
        ] {
            for (content, held) in [
                (format!(r#"<{tag} name="x"/>"#), false),
                (format!(r#"<{tag} name="x" fixed="false"/>"#), false),
                (format!(r#"<{tag} name="x" fixed/>"#), true),
                (format!(r#"<{tag} name="x" disabled/>"#), true),
                (
                    format!(r#"<section fixed><{tag} name="x"/></section>"#),
                    true,
                ),
                (
                    format!(r#"<{tag} name="y" fixed/><{tag} name="x" extend="$y"/>"#),
                    true,
                ),
            ] {
                let doc = load(&content).unwrap();
                let (v, root) = view(&doc, DisplayFlags::default());
                let sent = props(element(&root, &v, &doc, "x"))[prop].as_bool();
                assert_eq!(sent, Some(held), "{content}");
            }
        }
    }
}

#[test]
fn an_inline_answer_says_it_is_inline() {
    let doc = load(
        r#"<answer name="a" inline><choiceInput inline="false"><choice>m</choice><choice>n</choice></choiceInput></answer><answer name="b">x</answer>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "a"))["inline"], true);
    assert_eq!(props(element(&root, &v, &doc, "b"))["inline"], false);
}

/// The html ids and text of an element's content, an element as
/// `<name#htmlId>`, the way DoenetViewer's markup reads.
fn markup(root: &Tree, id: u32) -> String {
    let Element::Component {
        component_type: name,
        children,
        html_id: data_html_id,
        ..
    } = &root.elements[&id]
    else {
        return "error".into();
    };
    let inner: String = children
        .iter()
        .map(|c| match c {
            Child::Text(t) => t.clone(),
            Child::Element(e) => markup(root, *e),
        })
        .collect();
    format!(
        "<{name}#{}>{inner}</>",
        data_html_id.clone().unwrap_or_default()
    )
}

/// A list or a composite an author named is, in text, a span of its own
/// carrying its id, its items and their commas inside it, as DoenetViewer
/// draws it (`<span id="nl"><span id="nl:1">…</span>, …</span>`, #4042),
/// in a paragraph, an item and a cell alike; one no author named stands
/// as its items.
#[test]
fn a_list_or_a_composite_in_text_is_a_span_of_its_own() {
    let doc = load(
        r#"<p name="p1"><numberList name="nl">1 2</numberList></p>
           <p name="p2"><group name="g">a <text name="t">b</text></group></p>
           <p name="p3"><sequence length="2"/></p>
           <ul><li name="li"><textList name="tl">x y</textList></li></ul>
           <tabular><row><cell name="c"><group name="gc">a <text name="t2">b</text></group></cell></row></tabular>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let of = |name: &str| markup(&root, element_id(&root, &v, &doc, name));
    assert_eq!(
        of("p1"),
        "<p#p1><span#nl><number#nl:1></>, <number#nl:2></></></>"
    );
    assert_eq!(of("p2"), "<p#p2><span#g>a <text#t></></></>");
    // It says what it wraps, which an author's own `<span>` does not.
    assert_eq!(props(element(&root, &v, &doc, "nl"))["wraps"], "numberList");
    assert_eq!(props(element(&root, &v, &doc, "g"))["wraps"], "group");
    // One no author named stands as its items (the user's decision).
    assert_eq!(of("p3"), "<p#p3><number#p3:1:1></>, <number#p3:1:2></></>");
    assert_eq!(
        of("li"),
        "<li#li><span#tl><text#tl:1></>, <text#tl:2></></></>"
    );
    assert_eq!(of("c"), "<cell#c><span#gc>a <text#t2></></></>");
}

/// A label written apart in a composite, which labels nothing, is a label
/// element of its own, as it is where the composite stands (#4042).
#[test]
fn a_label_in_a_composite_is_drawn_where_it_is_written() {
    let doc = load(
        r#"<conditionalContent condition="true"><label name="l" for="$mi">L</label></conditionalContent><mathInput name="mi"/>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let Element::Component {
        component_type: name,
        ..
    } = element(&root, &v, &doc, "l")
    else {
        panic!("the label");
    };
    assert_eq!(name, "label");
    assert!(shown(&root).contains(&"label".to_string()));
}

/// A list that shows nothing is no item of the list it is in: its span
/// stays, with no comma of its own (LISTS-1.1), as DoenetViewer draws it.
#[test]
fn an_empty_list_in_a_list_takes_no_comma() {
    let doc = load(
        r#"<p name="m"><group asList><number>1</number><sequence length="0"/><number>2</number></group></p>
           <p name="s"><group asList><sequence length="0"/><number>1</number><number>2</number></group></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let commas = |name: &str| {
        markup(&root, element_id(&root, &v, &doc, name))
            .matches(", ")
            .count()
    };
    assert_eq!(commas("m"), 1);
    assert_eq!(commas("s"), 1);
}

/// In a graph a list is drawn as its items, each at its place; a table's
/// rows made by a repeat are its rows, with no span between: as
/// DoenetViewer draws them.
#[test]
fn a_list_in_a_graph_or_a_tables_rows_has_no_span() {
    let doc = load(
        r#"<graph name="gr"><group name="g"><point name="P">(1,2)</point></group></graph>
           <tabular name="tb"><repeat for="1 2" valueName="v"><row><cell>$v</cell></row></repeat></tabular>"#,
    )
    .unwrap();
    let (_v, root) = view(&doc, DisplayFlags::default());
    let names = shown(&root);
    assert!(!names.iter().any(|n| n == "span"), "{names:?}");
}

/// A problem its cascade holds back shows none of its children but its
/// cascade message, so in a `<problems>` it is a list item led by that
/// message, or by nothing (drawn without the grid that hangs a number
/// beside a lead) when it has none, as the current core draws it.
#[test]
fn a_held_step_in_problems_is_led_by_its_message_or_nothing() {
    let doc = load(
        r#"<problems><cascade><problem name="p1"><p><answer>1</answer></p></problem><problem name="p2"><p>Second</p></problem></cascade></problems>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p1 = props(element(&root, &v, &doc, "p1"));
    assert_eq!(p1["useListItemGridLayout"], true);
    let p2 = props(element(&root, &v, &doc, "p2"));
    assert_eq!(p2["isListItem"], true);
    assert_eq!(p2["useListItemGridLayout"], false);
    assert_eq!(p2["firstVisibleChildAdjustedForListItem"], false);
    assert_eq!(p2["firstChildListItemAlignment"], "none");

    // One that shows its cascade message is led by it.
    let doc = load(
        r#"<problems><cascade><problem name="p1"><answer>1</answer></problem><problem name="p2"><cascadeMessage name="m">Finish first</cascadeMessage><p>Later</p></problem></cascade></problems>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p2 = props(element(&root, &v, &doc, "p2"));
    assert_eq!(p2["useListItemGridLayout"], true);
    assert_eq!(p2["firstVisibleChildAdjustedForListItem"], true);
}

#[test]
fn a_list_is_separated_by_commas() {
    let doc =
        load(r#"<p name="p"><group displayWithCommas><em>a</em><em>b</em><em>c</em></group></p>"#)
            .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let Element::Component { children, .. } = element(&root, &v, &doc, "p") else {
        panic!("a paragraph");
    };
    let texts: Vec<&str> = children
        .iter()
        .filter_map(|c| match c {
            Child::Text(t) => Some(t.as_str()),
            Child::Element(_) => None,
        })
        .collect();
    assert_eq!(texts, [", ", ", "]);
}

/// What sits on a line of its own, or is drawn only in a graph, is in no
/// list: a repeat of it puts no commas between its items (LISTS-2.1).
#[test]
fn what_sits_in_no_list_takes_no_commas() {
    for (item, commas) in [
        ("<cascade>a</cascade>", false),
        (r#"<feedback condition="true">a</feedback>"#, false),
        (r#"<image source="a.png" decorative/>"#, false),
        ("<slider/>", false),
        ("<circle/>", false),
        ("<cardSort><card>a</card></cardSort>", false),
        (
            r#"<conditionalContent condition="true">a</conditionalContent>"#,
            true,
        ),
        ("<mathInput/>", true),
    ] {
        let doc = load(&format!(r#"<repeat for="1 2">{item}</repeat>"#)).unwrap();
        let (_, root) = view(&doc, DisplayFlags::default());
        let has_comma = |children: &[Child]| {
            (children.iter()).any(|c| matches!(c, Child::Text(t) if t.trim() == ","))
        };
        let found = has_comma(&[Child::Element(root.root)])
            || root.elements.values().any(|e| match e {
                Element::Component { children, .. } => has_comma(children),
                Element::Error { .. } => false,
            });
        assert_eq!(found, commas, "{item}");
    }
}

/// A `<label>` of a type drawn on a line of its own is drawn with it, not
/// sent as an element among its children, which an export would print.
#[test]
fn a_sliders_label_is_not_among_its_children() {
    let doc = load(r#"<p><slider name="s"><label>Slide</label></slider></p>"#).unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    assert_eq!(shown(&root), ["document", "p", "slider"]);
}

/// A title written in a group, a module or a case always shown is the title
/// of the section it is in (PLACEMENT-1.1), drawn in its heading and read by its
/// `title`; at the top of a document it shows where it is written.
#[test]
fn a_title_in_a_group_is_the_title_of_what_the_group_is_in() {
    for inside in [
        "<group><title>T</title></group>",
        r#"<group name="g"><title>T</title></group>"#,
        r#"<module name="m"><group><title>T</title></group></module>"#,
        "<title>Old</title><module><title>T</title></module>",
        r#"<conditionalContent condition="true"><title>T</title></conditionalContent>"#,
    ] {
        let doc = load(&format!(
            r#"<section name="s">{inside}<p>a</p></section><text name="t">$s.title</text>"#
        ))
        .unwrap();
        let t = doc.resolve_path("t").unwrap();
        assert_eq!(doc.rendered_text(t), "T", "{inside}");
        let (_, root) = view(&doc, DisplayFlags::default());
        assert!(!shown(&root).contains(&"title".to_string()), "{inside}");
    }
    let doc = load("<module><title>T</title><p>a</p></module>").unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    assert_eq!(shown(&root), ["document", "title", "p"]);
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
    let Element::Component { children, .. } = &closed.elements[&g] else {
        panic!("a given answer");
    };
    assert!(!children.iter().any(|c| matches!(c, Child::Element(_))));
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
    let Element::Component { children, .. } = element(&root, &v, &doc, "ci") else {
        panic!("a choice input");
    };
    let sent: Vec<u32> = children
        .iter()
        .filter_map(|c| match c {
            Child::Element(e) => Some(*e),
            Child::Text(_) => None,
        })
        .collect();
    assert_eq!(sent.len(), 4);
    // The ids rise in the order the choices are sent, whatever order they
    // were written in.
    let mut sorted = sent.clone();
    sorted.sort_unstable();
    assert_eq!(sent, sorted);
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

/// Values and math (step 5, PR 4): each value is sent as the text or the
/// LaTeX the renderer draws, a boolean as its value, an operator with no
/// children (its operands are never drawn).
#[test]
fn values_and_math_are_sent_as_drawn() {
    let doc = load(
        r#"<p><number name="n" displayDecimals="2">1.23456</number>
<integer name="i" displayDecimals="1">7</integer>
<intComma name="ic">1234567</intComma>
<boolean name="b">true</boolean>
<math name="mt">x+1</math>
<m name="m">\frac{1}{2} $n</m>
<sum name="s"><number>1</number><number>2</number></sum>
<and name="a"><boolean>true</boolean><boolean>false</boolean></and>
<latex name="lx">\alpha <text>beta</text></latex>
</p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name))[p].clone();
    assert_eq!(prop("n", "text"), "1.23");
    assert_eq!(prop("n", "clickTarget"), false);
    assert_eq!(prop("i", "text"), "7");
    assert_eq!(prop("ic", "text"), "1,234,567");
    assert_eq!(prop("b", "value"), true);
    assert_eq!(prop("mt", "latex"), "x + 1");
    assert_eq!(prop("mt", "renderMode"), "inline");
    assert_eq!(prop("m", "latex"), "\\frac{1}{2} 1.23");
    assert_eq!(prop("s", "latex"), "3");
    assert_eq!(prop("a", "value"), false);
    assert_eq!(prop("lx", "text"), "\\alpha beta");
    for name in ["s", "a", "m"] {
        let Element::Component { children, .. } = element(&root, &view, &doc, name) else {
            panic!("an error box");
        };
        assert!(children.is_empty(), "{name} draws no children");
    }
}

/// A math copying a numeric math input with no number draws NaN, as the
/// current core does (CORE-REQUESTS row 163); one copying an empty
/// input, or an empty cell's math, draws a blank.
#[test]
fn a_numeric_inputs_copy_draws_nan_and_a_blank_math_a_blank() {
    let doc = load(
        r#"<mathInput name="mi1"><number/></mathInput><math name="m1">$mi1</math>
<mathInput name="mi2"/><math name="m2">$mi2</math>
<tabular><row><cell name="d"></cell></row></tabular><math name="m3">$d.math</math>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let latex = |name: &str| props(element(&root, &view, &doc, name))["latex"].clone();
    assert_eq!(latex("m1"), "NaN");
    assert_eq!(latex("m2"), "＿");
    assert_eq!(latex("m3"), "＿");
}

/// A choice input written in an `<m>` is its selected choices in the
/// m's LaTeX, or a blank to fill while none is, as the current core
/// writes one: not its choices (CORE-REQUESTS row 162).
#[test]
fn a_choice_input_in_an_m_is_its_selection_or_a_blank() {
    let mut doc = load(
        r#"<p><m name="m">y = <choiceInput inline name="ci"><choice>2</choice><choice>-2</choice></choiceInput> x + 1</m></p>"#,
    )
    .unwrap();
    let latex = |doc: &Document| {
        let (view, root) = view(doc, DisplayFlags::default());
        props(element(&root, &view, doc, "m"))["latex"].clone()
    };
    assert_eq!(latex(&doc), "y = \\underline{\\hspace{2em}} x + 1");
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[2.0]);
    assert_eq!(latex(&doc), "y = -2 x + 1");
}

/// A math input's `rawRendererValue` is its `prefillLatex` as written
/// until a value is entered, as its box shows it: `<m>` of it writes
/// that LaTeX, not the value's (CORE-REQUESTS row 162).
#[test]
fn a_prefill_latex_is_the_raw_renderer_value_until_a_value_is_entered() {
    let mut doc = load(
        r#"<p><mathInput name="mi" prefillLatex="\binom{n}{ }"><shortDescription>d</shortDescription></mathInput></p>
<p><text name="t">$mi.rawRendererValue</text></p>"#,
    )
    .unwrap();
    let t = doc.resolve_path("t").unwrap();
    assert_eq!(doc.rendered_text(t), "\\binom{n}{ }");
    let mi = doc.resolve_path("mi").unwrap();
    let x = doc.parse_math("x").unwrap();
    doc.act(mi, "updateImmediateValue", &[x]);
    doc.act(mi, "updateValue", &[]);
    assert_eq!(doc.rendered_text(t), "x");
}

/// A choice that holds no one math has a blank `math`, which a
/// reference draws as a blank, not NaN, as the current core does (#2995).
#[test]
fn a_choice_with_no_math_has_a_blank_math() {
    let doc = load(
        r#"<choiceInput name="ci"><shortDescription>d</shortDescription><choice name="c1">cat <math>x^2</math></choice><choice name="c2"><math>y</math></choice></choiceInput>
<p><math name="m1">$c1.math</math> <math name="m2">$c2.math</math></p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let latex = |name: &str| props(element(&root, &view, &doc, name))["latex"].clone();
    assert_eq!(latex("m1"), "＿");
    assert_eq!(latex("m2"), "y");
}

/// A `<choice disabled>` is drawn disabled: its input's
/// `choicesDisabled` says so, in the order shown (#3693).
#[test]
fn a_disabled_choice_is_sent_disabled() {
    let doc = load(
        r#"<choiceInput name="ci"><shortDescription>d</shortDescription><choice>cat</choice><choice disabled>dog</choice></choiceInput>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &view, &doc, "ci"))["choicesDisabled"],
        serde_json::json!([false, true])
    );
}

/// While an edit is typed and not entered, a math input's box shows it,
/// as the current core's does (#3627): as typed, where the LaTeX typed is
/// sent with it (unrounded, even where it can't be read), else as read.
/// Entered, the box shows the value.
#[test]
fn a_math_inputs_box_shows_the_edit_being_typed() {
    let mut doc = load(r#"<mathInput name="mi" prefill="x+1"/>"#).unwrap();
    let text = |doc: &Document| {
        let (view, root) = view(doc, DisplayFlags::default());
        props(element(&root, &view, doc, "mi"))["text"].clone()
    };
    let mi = doc.resolve_path("mi").unwrap();
    let edit = doc.parse_math("x+12").unwrap();
    doc.act(mi, "updateImmediateValue", &[edit]);
    assert_eq!(text(&doc), "x + 12");
    let edit = doc.parse_math("345.15389319x").unwrap();
    let typed = doc.typed_text("345.15389319x");
    doc.act(mi, "updateImmediateValue", &[edit, typed]);
    assert_eq!(text(&doc), "345.15389319x");
    doc.act(mi, "updateValue", &[]);
    assert_eq!(text(&doc), "345.1538932 x");
}

/// Graphs (step 5, PR 5): a point sends its coordinates in a graph and
/// their LaTeX in text; a function in a graph is a polyline through its
/// samples; a value in a graph sends its anchor.
#[test]
fn a_graph_draws_what_is_in_it() {
    let doc = load(
        r#"<graph name="g">
<point name="p">(1, 2)</point>
<function name="f">x^2</function>
<number name="n" anchor="(3, 4)">5</number>
</graph>
<p><point name="q">(1, 2)</point></p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name)).get(p).cloned();
    assert_eq!(prop("g", "xMin"), Some(serde_json::json!(-10.0)));
    assert_eq!(
        prop("p", "x"),
        Some(serde_json::json!({ "math_object": "1" }))
    );
    assert_eq!(
        prop("q", "coordsLatex"),
        Some("\\left( 1, 2 \\right)".into())
    );
    assert_eq!(prop("q", "x"), None, "outside a graph a point is its LaTeX");
    let Element::Component {
        component_type: name,
        properties: data_props,
        ..
    } = element(&root, &view, &doc, "f")
    else {
        panic!("an error box");
    };
    assert_eq!(name, "polyline");
    assert!(
        data_props["numericalVertices"]
            .as_array()
            .is_some_and(|v| v.len() > 2)
    );
    assert_eq!(
        prop("n", "numericalAnchor"),
        Some(serde_json::json!([3.0, 4.0]))
    );
}

/// A graph leading a list item says so, through a `<sideBySide>` too, as
/// DoenetViewer's graph drops its top margin there (#3345).
#[test]
fn a_graph_leading_a_list_item_says_so() {
    let doc = load(
        r#"<ol><li><sideBySide><graph name="g1"/><graph name="g2"/></sideBySide></li></ol>
<graph name="h"/>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str| {
        props(element(&root, &view, &doc, name))
            .get("renderInlineForListItem")
            .cloned()
    };
    assert_eq!(prop("g1"), Some(true.into()));
    assert_eq!(prop("h"), Some(false.into()));
}

/// A `<setup>` or a `<moduleAttributes>` is drawn as nothing, so it is no
/// panel of a `<sideBySide>`: the widths it sends are for the panels drawn
/// (#5540).
#[test]
fn a_setup_or_module_attributes_is_no_panel() {
    let m = r#"<module><moduleAttributes><number name="k">1</number></moduleAttributes><setup><number>1</number></setup><graph/></module>"#;
    let rows = [
        "<group><graph/></group><group><graph/></group>".to_string(),
        "<group><setup><number>1</number></setup><graph/></group>".repeat(2),
        r#"<module><moduleAttributes><number name="k">1</number></moduleAttributes><graph/></module>"#.repeat(2),
        m.repeat(2),
        r#"<repeat for="1 2"><setup><number>1</number></setup><graph/></repeat>"#.to_string(),
        "<setup><number>1</number></setup><graph/><graph/>".to_string(),
    ];
    for (i, inside) in rows.iter().enumerate() {
        for wrap in [false, true] {
            let sbs = format!(r#"<sideBySide name="s">{inside}</sideBySide>"#);
            let src = if wrap {
                format!("<sbsGroup>{sbs}</sbsGroup>")
            } else {
                sbs
            };
            let doc = load(&src).unwrap();
            let (view, root) = view(&doc, DisplayFlags::default());
            let widths = props(element(&root, &view, &doc, "s"))
                .get("widths")
                .cloned();
            assert_eq!(
                widths,
                Some(serde_json::json!([50.0, 50.0])),
                "row {i}: {src}"
            );
        }
    }
}

/// A graph sends its short description, its accessible name (#3345).
#[test]
fn a_graph_sends_its_short_description() {
    let doc = load(
        r#"<graph name="g"><shortDescription>Two labels</shortDescription></graph>
<graph name="h"/>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str| {
        props(element(&root, &view, &doc, name))
            .get("shortDescription")
            .cloned()
    };
    assert_eq!(prop("g"), Some("Two labels".into()));
    assert_eq!(prop("h"), Some("".into()));
}

/// A short description holding math writes it as the current core does
/// (CORE-REQUESTS row 181): an `<m>`, a referenced math and a referenced
/// function as their text (`x²`), a blank as one.
#[test]
fn a_short_description_writes_its_math_as_text() {
    let doc = load(
        r#"<function name="f">1/4 x^2 - 4</function><math name="m">x^2</math>
<mathInput name="mi"><label>m</label></mathInput>
<graph name="g"><shortDescription>The graph of <m>y = x^2</m></shortDescription></graph>
<graph name="h"><shortDescription>the function $f, $m and a $mi</shortDescription></graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str| {
        props(element(&root, &view, &doc, name))
            .get("shortDescription")
            .cloned()
    };
    assert_eq!(prop("g"), Some("The graph of y = x²".into()));
    assert_eq!(
        prop("h"),
        Some("the function 1/4 x² - 4, x² and a ＿".into())
    );
}

/// What is drawn in a graph sends its style and what holds it in place
/// (#3292): a vector, a line, a circle and a polygon as a point does.
#[test]
fn a_graph_object_sends_its_style_and_what_holds_it() {
    let doc = load(
        r#"<graph>
<vector name="v" fixed lineWidth="4">(1,2)</vector>
<line name="l" fixLocation through="(0,0) (1,1)"><label>L</label></line>
<circle name="c" fixed />
<polygon name="pg" vertices="(0,0) (1,0) (0,1)" lineStyle="dotted" />
<point name="P" fixed>(1,1)</point>
</graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name)).get(p).cloned();
    assert_eq!(prop("v", "fixed"), Some(true.into()));
    assert_eq!(prop("v", "movable"), Some(false.into()));
    assert_eq!(prop("v", "selectedStyle").unwrap()["lineWidth"], 4.0);
    assert_eq!(prop("l", "fixLocation"), Some(true.into()));
    assert_eq!(prop("l", "fixed"), None, "only what holds it is sent");
    assert_eq!(prop("l", "movable"), Some(false.into()));
    assert!(
        prop("l", "labelTextStyle").is_some(),
        "a labeled line's text"
    );
    assert_eq!(prop("c", "movable"), Some(false.into()));
    assert!(prop("c", "selectedStyle").unwrap()["lineColor"].is_string());
    assert_eq!(prop("pg", "movable"), Some(true.into()));
    assert_eq!(
        prop("pg", "selectedStyle").unwrap()["lineStyle"],
        "dotted",
        "its own override over its style"
    );
    assert_eq!(prop("P", "movable"), Some(false.into()));
}

/// An input whose answer doesn't show or color its correctness is drawn
/// uncolored (`colorCorrectness` false), as DoenetViewer draws it; one
/// whose answer does, or that is in none, sends no such flag.
#[test]
fn an_input_sends_whether_it_colors_its_correctness() {
    let doc = load(
        r#"<answer handGraded><textInput name="hg" /></answer>
<answer colorCorrectness="false"><textInput name="nc" /><award><when>$nc = "a"</when></award></answer>
<answer><textInput name="ok" /><award><when>$ok = "a"</when></award></answer>
<textInput name="free" />"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name)).get(p).cloned();
    assert_eq!(
        prop("hg", "colorCorrectness"),
        Some(false.into()),
        "hand graded"
    );
    assert_eq!(prop("nc", "colorCorrectness"), Some(false.into()));
    assert_eq!(prop("nc", "creditAchieved"), None);
    assert_eq!(prop("ok", "colorCorrectness"), None);
    assert!(prop("ok", "creditAchieved").is_some());
    assert_eq!(prop("free", "colorCorrectness"), None);
}

/// An image's or a video's description is drawn under it (#2920); an
/// input's is its accessible description, not drawn.
#[test]
fn an_image_or_a_video_sends_its_description() {
    let doc = load(
        r#"<image name="i" source="a.png"><description><p>A palm.</p></description></image>
<video name="v" youtube="x"><description><p>A talk.</p></description></video>
<mathInput name="m"><description>Type x.</description></mathInput>"#,
    )
    .unwrap();
    let (_v, root) = view(&doc, DisplayFlags::default());
    let names = shown(&root);
    assert_eq!(
        names.iter().filter(|n| *n == "description").count(),
        2,
        "{names:?}"
    );
}

/// An equilibrium curve and line are named for their own types in a graph,
/// as DoenetViewer's renderers are; out of one, the line is a line's
/// equation.
#[test]
fn equilibrium_curves_and_lines_are_named_for_their_types() {
    let doc = load(
        r#"<graph>
<equilibriumCurve name="ec" through="(0,0) (1,1)" />
<equilibriumLine name="el">y=1</equilibriumLine>
<curve name="c" through="(0,0) (1,1)" />
</graph>
<p><equilibriumLine name="out">y=2</equilibriumLine></p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let name = |n: &str| {
        let Element::Component {
            component_type: name,
            ..
        } = element(&root, &view, &doc, n)
        else {
            panic!("an error box");
        };
        name.clone()
    };
    assert_eq!(name("ec"), "equilibriumCurve");
    assert_eq!(name("el"), "equilibriumLine");
    assert_eq!(name("c"), "polyline", "a curve is drawn as a polyline");
    assert_eq!(name("out"), "line");
}

/// A code editor sends the tab it opens on (#2923), as the core reads it:
/// lowercased, `first` when unwritten.
#[test]
fn a_code_editor_sends_the_tab_it_opens_on() {
    let doc = load(
        r#"<codeEditor name="a" initialOpenTab="Warnings"/>
<codeEditor name="c"/>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str| {
        props(element(&root, &view, &doc, name))
            .get("initialOpenTab")
            .cloned()
    };
    assert_eq!(prop("a"), Some("warnings".into()));
    assert_eq!(prop("c"), Some("first".into()));
}

/// A button sends the style `DoenetViewer` fills it with (#3348): its
/// `highContrastColor`, its style number's.
#[test]
fn a_button_sends_its_style() {
    let doc = load(
        r#"<number name="n">1</number>
<updateValue name="u" target="$n" newValue="2" styleNumber="2" />
<callAction name="a" target="$u" actionName="updateValue" />
<triggerSet name="t"><updateValue target="$n" newValue="3" /></triggerSet>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let style = |name: &str| {
        props(element(&root, &view, &doc, name))
            .get("selectedStyle")
            .cloned()
            .unwrap_or_else(|| panic!("{name} sends no style"))
    };
    for name in ["u", "a", "t"] {
        assert!(
            style(name)["highContrastColor"].is_string(),
            "{name}'s fill color"
        );
    }
    assert_ne!(
        style("u")["highContrastColor"],
        style("a")["highContrastColor"],
        "its style number's"
    );
}

/// The lines and curves that other tags make send their label and style in
/// a graph as a line and a curve do (#2921, #3344).
#[test]
fn derived_lines_and_curves_send_their_label_and_style() {
    let doc = load(
        r#"<setup><styleDefinition styleNumber="9" lineStyle="dashed"/></setup><graph>
<bestFitLine name="b" data="(0,0) (1,1) (2,1)" styleNumber="2"><label>b</label></bestFitLine>
<equilibriumLine name="el" fixed><label>e</label>y=1</equilibriumLine>
<equilibriumCurve name="ec" through="(0,0) (1,1)" styleNumber="9"><label>c</label></equilibriumCurve>
<function name="f">x^2</function>
<derivative name="d" styleNumber="3"><label>f'</label>$f</derivative>
<clampFunction name="cl" lineWidth="5">$f</clampFunction>
<wrapFunctionPeriodic name="w" styleNumber="2">$f</wrapFunctionPeriodic>
<parabola name="pa" styleNumber="4"><label>p</label></parabola>
<piecewiseFunction name="pw" styleNumber="2"><function domain="(-1,1)">x</function></piecewiseFunction>
</graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name)).get(p).cloned();
    for (name, label) in [
        ("b", "b"),
        ("el", "e"),
        ("ec", "c"),
        ("d", "f'"),
        ("pa", "p"),
    ] {
        assert_eq!(
            prop(name, "labelForGraph"),
            Some(label.into()),
            "{name}'s label"
        );
        assert!(
            prop(name, "labelTextStyle").is_some(),
            "{name}'s label text"
        );
    }
    for name in ["cl", "w", "pw"] {
        assert_eq!(
            prop(name, "labelForGraph"),
            Some("".into()),
            "{name} is unlabeled"
        );
    }
    let style = |name: &str| prop(name, "selectedStyle").unwrap();
    let second = style("b");
    assert_eq!(style("w")["lineColor"], second["lineColor"]);
    assert_eq!(style("pw")["lineColor"], second["lineColor"]);
    assert_ne!(style("d")["lineColor"], second["lineColor"]);
    assert_ne!(style("pa")["lineColor"], second["lineColor"]);
    assert_eq!(style("ec")["lineStyle"], "dashed");
    assert_eq!(style("cl")["lineWidth"], 5.0);
    assert_eq!(prop("el", "movable"), Some(false.into()));
}

/// What a list, a slider, a ref and a boxed section send of how they are
/// drawn (#3348, #3350).
#[test]
fn lists_sliders_refs_and_boxed_sections_send_how_they_are_drawn() {
    let doc = load(
        r#"<ol name="o" marker="a"><li><ul name="u"><li>x</li></ul></li></ol>
<ol name="o2" level="3"><li>y</li></ol>
<slider name="s" showTicks="false" showControls />
<slider name="s2" />
<ref name="r" to="https://doenet.org" createButton>go</ref>
<ref name="ra" to="doenet:abc?cid=def">there</ref>
<section name="sec" boxed><answer>1</answer></section>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name)).get(p).cloned();
    assert_eq!(prop("o", "marker"), Some("a".into()));
    assert_eq!(prop("o", "level"), Some(1.into()));
    assert_eq!(prop("u", "level"), Some(2.into()), "nested, one level down");
    assert_eq!(prop("u", "marker"), Some("".into()));
    assert_eq!(prop("o2", "level"), Some(3.into()), "as written");
    assert_eq!(prop("s", "showTicks"), Some(false.into()));
    assert_eq!(prop("s", "showControls"), Some(true.into()));
    assert_eq!(prop("s2", "showTicks"), Some(true.into()), "by default");
    assert_eq!(prop("s2", "showValue"), Some(true.into()));
    assert_eq!(prop("s2", "showControls"), Some(false.into()));
    assert_eq!(prop("r", "createButton"), Some(true.into()));
    assert_eq!(prop("r", "activityId"), None, "a web address");
    assert_eq!(prop("ra", "activityId"), Some("abc".into()));
    assert_eq!(prop("ra", "activityUrlPostfix"), Some("?cid=def".into()));
    assert_eq!(
        prop("sec", "titleColor"),
        Some("var(--mainGray)".into()),
        "not started"
    );
    assert_eq!(prop("sec", "titleColorDarkMode"), Some("#3a3a3a".into()));
}

/// An item's marker is of the style its list's `marker` picks, else of its
/// `level`, which a list in a `<part>` starts at 2, the same level the list
/// sends; a bullet no `<ul>` has is an error (#4123).
#[test]
fn an_items_marker_follows_its_lists_marker_and_level() {
    let doc = load(
        r#"<ol marker="a)"><li>x</li><li name="d">y</li></ol>
<ol marker="I"><li>x</li><li name="i">y<ol><li name="in">z</li></ol></li></ol>
<ol level="6"><li name="l6">x</li></ol>
<ul marker="SQUARE"><li name="s">x</li></ul>
<ul marker="lower-greek"><li name="g">x</li></ul>
<problem><part><ol name="p"><li name="pi">x</li></ol></part></problem>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name)).get(p).cloned();
    for (name, label) in [
        ("d", "b."),
        ("i", "II."),
        ("in", "a."),
        ("l6", "1."),
        ("s", "▪"),
        ("g", "•"),
        ("pi", "a."),
    ] {
        assert_eq!(prop(name, "label"), Some(label.into()), "{name}");
    }
    assert_eq!(prop("p", "level"), Some(2.into()));
    let said: Vec<_> = doc.diagnostics().iter().map(|d| &d.message).collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("lower-greek"), "{said:?}");
}

/// A `<label for>` in a `<setup>` is never drawn, so it names no input
/// (#4649).
#[test]
fn a_label_in_a_setup_names_no_input() {
    let doc =
        load(r#"<setup><label for="$t">Your name:</label></setup><textInput name="t"/>"#).unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-a0003"], "{:?}", doc.diagnostics());
    let (view, root) = view(&doc, DisplayFlags::default());
    let t = props(element(&root, &view, &doc, "t"));
    assert_eq!(t.get("externalLabel"), None);
    assert_eq!(t.get("externalLabelElementId"), None);
}

/// A `<label for>` written apart from its input names it (#2927): the
/// input, or the one an answer makes, sends its text as its accessible
/// name.
#[test]
fn a_label_written_apart_names_its_input() {
    let doc = load(
        r#"<p><label for="$t">Your name:</label></p><textInput name="t"/>
<p><label for="$a">1+1=</label></p><answer name="a">2</answer>
<textInput name="u"/>
<textInput name="d"><shortDescription>hello</shortDescription></textInput>"#,
    )
    .unwrap();
    // `for` is accepted, and counts as labeling `t`: only `u`, which
    // nothing labels, asks for a label.
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-a0003"], "{:?}", doc.diagnostics());
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name)).get(p).cloned();
    assert_eq!(prop("t", "externalLabel"), Some("Your name:".into()));
    assert_eq!(prop("u", "externalLabel"), None);
    // And the element the label is drawn as, which a control's markup can
    // name in its `aria-labelledby`.
    let label_id = |text: &str| {
        root.elements
            .iter()
            .find(|(_, e)| {
                matches!(e, Element::Component { component_type: name, children, .. }
                    if name == "label"
                        && matches!(children.first(), Some(Child::Text(t)) if t == text))
            })
            .map(|(id, _)| *id)
            .expect("the label is drawn")
    };
    assert_eq!(
        prop("t", "externalLabelElementId"),
        Some(label_id("Your name:").into())
    );
    assert_eq!(prop("u", "externalLabelElementId"), None);
    // A `<shortDescription>` child describes it, as the attribute does.
    assert_eq!(prop("d", "shortDescription"), Some("hello".into()));
    let Element::Component { children, .. } = element(&root, &view, &doc, "a") else {
        panic!("an error box");
    };
    let input = children
        .iter()
        .find_map(|c| match c {
            Child::Element(e) => Some(*e),
            Child::Text(_) => None,
        })
        .unwrap();
    assert_eq!(
        props(&root.elements[&input]).get("externalLabel"),
        Some(&"1+1=".into())
    );
    assert_eq!(
        props(&root.elements[&input]).get("externalLabelElementId"),
        Some(&label_id("1+1=").into())
    );
    // The label is drawn where it is written, an element of its own that
    // names, for its `htmlFor`, the input, or the one the answer makes.
    let for_target = |text: &str| {
        props(&root.elements[&label_id(text)])
            .get("forTargetElementId")
            .cloned()
    };
    let t = element_id(&root, &view, &doc, "t");
    assert_eq!(for_target("Your name:"), Some(t.into()));
    assert_eq!(for_target("1+1="), Some(input.into()));
    assert_eq!(
        props(&root.elements[&label_id("Your name:")]).get("forTargetIsGroup"),
        Some(&false.into())
    );
    // A choice input drawn as a list of choices is a group: no one field.
    let doc2 = load(
        r#"<p><label for="$c">Pick:</label></p><choiceInput name="c"><choice>x</choice><choice>y</choice></choiceInput>"#,
    )
    .unwrap();
    let (view2, root2) = self::view(&doc2, DisplayFlags::default());
    let label = root2
        .elements
        .iter()
        .find(|(_, e)| matches!(e, Element::Component { component_type: name, .. } if name == "label"))
        .map(|(_, e)| e)
        .expect("the label is drawn");
    assert_eq!(
        props(label).get("forTargetElementId"),
        Some(&element_id(&root2, &view2, &doc2, "c").into())
    );
    assert_eq!(props(label).get("forTargetIsGroup"), Some(&true.into()));
}

/// A `<label>` that labels nothing where it is written is drawn as an
/// element of its own, with its text and markup (#4019), as DoenetViewer
/// draws it, not as its text alone.
#[test]
fn a_label_that_labels_nothing_is_an_element() {
    let doc = load(r#"<p name="p1"><label name="l">  Hi <m>x</m> there </label></p>"#).unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let Element::Component { children, .. } = element(&root, &view, &doc, "p1") else {
        panic!("an error box")
    };
    let l = element_id(&root, &view, &doc, "l");
    assert!(
        matches!(children.as_slice(), [Child::Element(e)] if *e == l),
        "{children:?}"
    );
    let Element::Component {
        component_type: name,
        children,
        ..
    } = &root.elements[&l]
    else {
        panic!("an error box")
    };
    assert_eq!(name, "label");
    // Its text trimmed at either end, as its value is, around its math.
    assert!(matches!(children.first(), Some(Child::Text(t)) if t == "Hi "));
    assert!(matches!(children.get(1), Some(Child::Element(_))));
    assert!(matches!(children.last(), Some(Child::Text(t)) if t == " there"));
    assert_eq!(props(&root.elements[&l]).get("forTargetElementId"), None);
}

/// A graph sends its axis labels, each by the tag it is written with, and
/// where they sit (#3294).
#[test]
fn a_graph_sends_its_axis_labels() {
    let doc = load(
        r#"<graph name="g" xLabelPosition="left" yLabelAlignment="right">
<xLabel>time</xLabel><yLabel>height <m>h</m></yLabel></graph>
<graph name="h"/>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name)).get(p).cloned();
    assert_eq!(prop("g", "xLabel"), Some("time".into()));
    assert_eq!(prop("g", "xLabelHasLatex"), Some(false.into()));
    assert_eq!(prop("g", "yLabel"), Some("height \\(h\\)".into()));
    assert_eq!(prop("g", "yLabelHasLatex"), Some(true.into()));
    assert_eq!(prop("g", "xLabelPosition"), Some("left".into()));
    assert_eq!(prop("g", "yLabelAlignment"), Some("right".into()));
    assert_eq!(prop("h", "xLabel"), None, "no label, none sent");
}

/// A list of problems shows its items alone, as the current core renders
/// one: no text and nothing but its divisions, cascades, pages,
/// introduction and conclusion. With `asList="false"` it shows everything.
#[test]
fn a_division_shown_as_a_list_shows_its_items_alone() {
    let src = |as_list: &str| {
        format!(
            r#"<problems name="ps" {as_list}><title>Two</title>
                 <p>Instructions</p>
                 <introduction><p>Start here.</p></introduction>
                 <problem><p>One</p></problem>
                 <problem><p>Two</p></problem>
               </problems>"#
        )
    };
    for (attr, expected) in [
        ("", vec!["introduction", "division", "division"]),
        (
            r#"asList="false""#,
            vec!["p", "introduction", "division", "division"],
        ),
    ] {
        let doc = load(&src(attr)).unwrap();
        let (v, root) = view(&doc, DisplayFlags::default());
        let Element::Component { children, .. } = element(&root, &v, &doc, "ps") else {
            panic!("a division");
        };
        let names: Vec<String> = children
            .iter()
            .filter_map(|c| match c {
                Child::Element(e) => match &root.elements[e] {
                    Element::Component {
                        component_type: name,
                        ..
                    } => Some(name.clone()),
                    Element::Error { .. } => Some("error".into()),
                },
                Child::Text(_) => None,
            })
            .collect();
        assert_eq!(names, expected, "{attr}");
        let has_text = children
            .iter()
            .any(|c| matches!(c, Child::Text(t) if !t.trim().is_empty()));
        assert!(!has_text, "{attr}");
        let has_space = children.iter().any(|c| matches!(c, Child::Text(_)));
        assert_eq!(has_space, !attr.is_empty(), "{attr}");
    }
}

/// An angle in degrees is shown in degrees, also through a reference to it,
/// which reads `inDegrees` where it was written.
#[test]
fn an_angle_in_degrees_is_shown_in_degrees_through_a_reference() {
    let doc = load(
        r#"<graph><angle name="a" inDegrees degrees="30"/></graph>
           <p name="p">$a</p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let Element::Component { children, .. } = element(&root, &v, &doc, "p") else {
        panic!("a paragraph");
    };
    let Child::Element(e) = &children[0] else {
        panic!("an element");
    };
    let Element::Component {
        component_type: name,
        properties: data_props,
        ..
    } = &root.elements[e]
    else {
        panic!("an angle");
    };
    assert_eq!(name, "angle");
    assert_eq!(data_props["latex"], Value::from("30^\\circ"));
}

/// An angle's arc goes counterclockwise by its measure from the first point
/// sent: the side written second, where the angle measured goes that way
/// (#5427). A radius that is no number is sent as none (#5429).
#[test]
fn an_angles_arc_is_the_one_measured() {
    let sent = |angle: &str| {
        let doc = load(&format!(r#"<graph><angle name="a" {angle}/></graph>"#)).unwrap();
        let (v, root) = view(&doc, DisplayFlags::default());
        match element(&root, &v, &doc, "a") {
            Element::Component { properties, .. } => properties.clone(),
            _ => panic!("an angle"),
        }
    };
    let at = |x: i32, y: i32| serde_json::json!([f64::from(x), f64::from(y)]);
    for (angle, first, third) in [
        (r#"through="(1,0) (0,0) (0,1)""#, at(1, 0), at(0, 1)),
        (r#"through="(1,0) (0,0) (0,-1)""#, at(0, -1), at(1, 0)),
        (
            r#"through="(1,0) (0,0) (0,1)" chooseReflexAngle="always""#,
            at(0, 1),
            at(1, 0),
        ),
    ] {
        let props = sent(angle);
        assert_eq!(props["numericalFirstPoint"], first, "{angle}");
        assert_eq!(props["numericalThirdPoint"], third, "{angle}");
    }
    assert_eq!(
        sent(r#"radians="1" radius="r""#)["radius"],
        serde_json::Value::Null
    );
    assert_eq!(
        sent(r#"radians="1" radius="-3""#)["radius"],
        serde_json::json!(-3.0)
    );
}

/// An angle in a graph sends its three points: the PreFigure conversion
/// draws it through the third (#2925).
#[test]
fn an_angle_in_a_graph_sends_its_third_point() {
    let doc = load(r#"<graph><angle name="a" through="(3,0) (1,1) (1,4)"/></graph>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let Element::Component {
        properties: data_props,
        ..
    } = element(&root, &v, &doc, "a")
    else {
        panic!("an angle");
    };
    assert_eq!(
        data_props["numericalFirstPoint"],
        serde_json::json!([3.0, 0.0])
    );
    assert_eq!(data_props["numericalVertex"], serde_json::json!([1.0, 1.0]));
    assert_eq!(
        data_props["numericalThirdPoint"],
        serde_json::json!([1.0, 4.0])
    );
}

/// A function in a graph, drawn as a polyline through its samples, also
/// sends its type and its formula, which the PreFigure conversion draws it
/// by (#2925).
#[test]
fn a_function_in_a_graph_sends_its_type_and_formula() {
    let doc = load(
        r#"<graph><function name="f" domain="(-1,2]">t^2</function></graph>"#
            .replace("<function ", r#"<function variables="t" "#)
            .as_str(),
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let Element::Component {
        component_type: name,
        properties: data_props,
        ..
    } = element(&root, &v, &doc, "f")
    else {
        panic!("a function");
    };
    assert_eq!(name, "polyline");
    assert_eq!(data_props["componentType"], Value::from("function"));
    let definitions = data_props["fDefinitions"].as_array().unwrap();
    assert_eq!(definitions.len(), 1);
    let definition = &definitions[0];
    assert_eq!(definition["functionType"], Value::from("formula"));
    assert_eq!(definition["formula"], serde_json::json!(["^", "t", 2]));
    assert_eq!(definition["variables"], serde_json::json!(["t"]));
    assert_eq!(
        definition["domain"],
        serde_json::json!([["interval", ["tuple", -1.0, 2.0], ["tuple", false, true]]])
    );
}

/// A function written with no `variables` sends its formula in `x`.
#[test]
fn a_function_in_x_in_a_graph_sends_its_formula() {
    let doc = load(r#"<graph><function name="f">sin(pi x)</function></graph>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let Element::Component {
        properties: data_props,
        ..
    } = element(&root, &v, &doc, "f")
    else {
        panic!("a function");
    };
    let definitions = data_props["fDefinitions"].as_array().unwrap();
    assert_eq!(definitions.len(), 1, "{:?}", data_props["fDefinitions"]);
    assert_eq!(definitions[0]["variables"], serde_json::json!(["x"]));
    assert_eq!(definitions[0]["domain"], Value::Null);
}

/// An endpoint and an equilibrium point, named `point` in a graph, send
/// their own type (#2925).
#[test]
fn an_endpoint_and_an_equilibrium_point_send_their_type() {
    let doc = load(
        r#"<graph><endpoint name="e">(1,2)</endpoint><equilibriumPoint name="q">(3,4)</equilibriumPoint></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    for (name, ty) in [("e", "endpoint"), ("q", "equilibriumPoint")] {
        let Element::Component {
            component_type: element_name,
            properties: data_props,
            ..
        } = element(&root, &v, &doc, name)
        else {
            panic!("a point");
        };
        assert_eq!(element_name, "point");
        assert_eq!(data_props["componentType"], Value::from(ty));
    }
}

/// A curve in a graph sends its type, its parameter's range and its
/// formulas, which the PreFigure conversion draws it by (#2925).
#[test]
fn a_curve_in_a_graph_sends_its_type_and_formulas() {
    let doc = load(
        r#"<graph><curve name="f"><function>x^2</function></curve>
           <curve name="p" parMin="-2" parMax="3"><function>t</function><function>t^3</function></curve></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let props_of = |name: &str| match element(&root, &v, &doc, name) {
        Element::Component {
            properties: data_props,
            ..
        } => data_props.clone(),
        _ => panic!("a curve"),
    };
    let f = props_of("f");
    assert_eq!(f["componentType"], Value::from("curve"));
    assert_eq!(f["curveType"], Value::from("function"));
    assert_eq!(f["flipFunction"], Value::from(false));
    let definitions = f["fDefinitions"].as_array().unwrap();
    assert_eq!(definitions.len(), 1);
    assert_eq!(definitions[0]["formula"], serde_json::json!(["^", "x", 2]));
    let p = props_of("p");
    assert_eq!(p["curveType"], Value::from("parameterization"));
    assert_eq!(p["parMin"], Value::from(-2.0));
    assert_eq!(p["parMax"], Value::from(3.0));
    let definitions = p["fDefinitions"].as_array().unwrap();
    assert_eq!(definitions.len(), 2);
    assert_eq!(definitions[1]["formula"], serde_json::json!(["^", "t", 3]));
}

/// A best-fit line, named `line` in a graph, sends its own type (#2925).
#[test]
fn a_best_fit_line_sends_its_type() {
    let doc = load(
        r#"<graph><line name="l" through="(0,0) (1,1)"/><bestFitLine name="b" data="(1,2) (2,3) (3,5)"/></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    for (name, ty) in [("l", "line"), ("b", "bestFitLine")] {
        let Element::Component {
            component_type: element_name,
            properties: data_props,
            ..
        } = element(&root, &v, &doc, name)
        else {
            panic!("a line");
        };
        assert_eq!(element_name, "line");
        assert_eq!(data_props["componentType"], Value::from(ty));
    }
}

/// Diffs taken after several ticks (an action that submits as it
/// changes, the worker's `submitAllAnswers`): an element only one tick
/// changed keeps its change, and one both changed is sent whole, as it
/// now is.
#[test]
fn a_label_that_changes_describes_its_element_again() {
    let mut doc =
        load(r#"<booleanInput name="b"/><textInput name="t"><label>Value: $b</label></textInput>"#)
            .unwrap();
    let (mut v, root) = view(&doc, DisplayFlags::default());
    let t = doc.resolve_path("t").unwrap();
    let id = v.id_of(t).unwrap();
    assert_eq!(
        props(&root.elements[&id])["label"],
        Value::from("Value: false")
    );
    let b = doc.resolve_path("b").unwrap();
    let value = doc.prop_cells(b, "value").unwrap()[0];
    let tick = doc.request(&[Request {
        cell: value,
        value: 1.0,
    }]);
    let diff = v.after_tick(&doc, &tick);
    let changed = &diff.elements[&id];
    let label = match (&changed.properties(), &changed.element()) {
        (Some(state), _) => state["label"].clone(),
        (None, Some(whole)) => props(whole)["label"].clone(),
        _ => panic!("the text input changes"),
    };
    assert_eq!(label, Value::from("Value: true"));
}

#[test]
fn a_referenced_function_prop_and_a_copied_module_are_shown() {
    // Once a failed check of what the bridge read (#3527).
    for source in [
        r#"<function name="f">x^2</function><p>$f.numInputs</p>"#,
        r#"<derivative name="f">x^2</derivative><p>$f.numInputs</p>"#,
        r#"<setup><module name="g"><moduleAttributes><number name="a">1</number></moduleAttributes><p>$a</p></module></setup><module copy="$g" />"#,
    ] {
        let doc = load(source).unwrap();
        let (_, root) = view(&doc, DisplayFlags::default());
        assert!(
            shown(&root).ends_with(&["p".into(), "number".into()]),
            "{source}"
        );
        let numbers: Vec<_> = root
            .elements
            .values()
            .filter(|e| matches!(e, Element::Component { component_type: name, .. } if name == "number"))
            .collect();
        assert_eq!(numbers.len(), 1, "{source}");
        assert_eq!(props(numbers[0])["text"], Value::from("1"), "{source}");
    }
}

#[test]
fn an_image_names_its_doenet_media_id() {
    let doc = load(
        r#"<image name="a" source="doenet:abc123"><shortDescription>A</shortDescription></image>
           <image name="b" source=" DOENET:Xy9 "><shortDescription>B</shortDescription></image>
           <image name="c" source="doenet:cid=abc"><shortDescription>C</shortDescription></image>
           <image name="d" source="https://example.com/x.png"><shortDescription>D</shortDescription></image>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let id = |name| props(element(&root, &v, &doc, name))["imageId"].clone();
    assert_eq!(id("a"), Value::from("abc123"));
    assert_eq!(id("b"), Value::from("Xy9"));
    assert_eq!(id("c"), Value::Null);
    assert_eq!(id("d"), Value::Null);
}

#[test]
fn two_ticks_taken_at_once_lose_nothing() {
    let mut doc = load(r#"<hint name="n"><p>N</p></hint><hint name="m"><p>M</p></hint>"#).unwrap();
    let (mut v, _) = view(&doc, DisplayFlags::default());
    let (n, m) = (
        doc.resolve_path("n").unwrap(),
        doc.resolve_path("m").unwrap(),
    );
    let open_n = doc.prop_cells(n, "open").unwrap()[0];
    let open_m = doc.prop_cells(m, "open").unwrap()[0];
    let tick = doc.request(&[Request {
        cell: open_n,
        value: 1.0,
    }]);
    let first = v.after_tick(&doc, &tick);
    let tick = doc.request(&[
        Request {
            cell: open_n,
            value: 0.0,
        },
        Request {
            cell: open_m,
            value: 1.0,
        },
    ]);
    let second = v.after_tick(&doc, &tick);
    let (id_n, id_m) = (v.id_of(n).unwrap(), v.id_of(m).unwrap());
    assert!(first.elements.contains_key(&id_n) && second.elements.contains_key(&id_n));
    let merged = v.merge_diffs(first, second);
    let whole = merged.elements[&id_n]
        .element()
        .expect("changed by both ticks: sent whole");
    assert_eq!(props(whole)["open"], false);
    assert_eq!(merged.elements[&id_m].properties().unwrap()["open"], true);
}

/// The text of element `id` and of those under it.
fn text_of(root: &Tree, id: u32) -> String {
    let children = match &root.elements[&id] {
        Element::Component { children, .. } => children,
        Element::Error { children, .. } => children,
    };
    children
        .iter()
        .map(|c| match c {
            Child::Text(t) => t.clone(),
            Child::Element(e) => text_of(root, *e),
        })
        .collect()
}

/// A shuffled choice input's choices are sent in the order shown, and so
/// are their texts: a place's text is its choice's, and neither tells the
/// order they were written in (#3307).
#[test]
fn a_choice_inputs_texts_are_in_the_order_shown() {
    let doc = load(
        r#"<choiceInput name="ci" shuffleOrder><choice>a</choice><choice>b</choice><choice>c</choice><choice>d</choice></choiceInput>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let e = element(&root, &v, &doc, "ci");
    let Element::Component { children, .. } = e else {
        panic!("no element");
    };
    let shown: Vec<String> = children
        .iter()
        .filter_map(|c| match c {
            Child::Element(e) => Some(text_of(&root, *e)),
            Child::Text(_) => None,
        })
        .collect();
    assert_ne!(shown, ["a", "b", "c", "d"], "this seed shuffles them");
    let texts: Vec<String> = props(e)["choiceTexts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap().to_string())
        .collect();
    assert_eq!(texts, shown);
}

/// While LaTeX is typed into a math input and not entered (#3359), the
/// field is sent back what was typed, half typed or not, so the editor is
/// not rewritten under the cursor; once entered, its expression's LaTeX.
#[test]
fn a_math_input_is_sent_back_the_latex_being_typed() {
    let mut doc = load(r#"<mathInput name="mi" prefill="x"/>"#).unwrap();
    let (mut v, _) = view(&doc, DisplayFlags::default());
    let mi = doc.resolve_path("mi").unwrap();
    let base = doc.cells[doc.cell("mi", "expr").unwrap().index()];
    let raw = |v: &mut View, doc: &Document| {
        let root = v.tree(doc);
        props(element(&root, v, doc, "mi"))["rawRendererValue"].clone()
    };
    // Half typed: it parses to the blank.
    let blank = doc.parse_math_latex_for(mi, "").unwrap();
    v.type_latex(mi, Some((r"\frac{1}{".into(), blank, base)));
    let tick = doc.act(mi, "updateImmediateValue", &[blank]);
    let diff = v.after_tick(&doc, &tick);
    let id = v.id_of(mi).unwrap();
    assert!(diff.elements.contains_key(&id), "{diff:?}");
    assert_eq!(raw(&mut v, &doc), r"\frac{1}{");
    // Typed in full, and entered.
    let half = doc.parse_math_latex_for(mi, r"\frac{1}{2}").unwrap();
    v.type_latex(mi, Some((r"\frac{1}{2}".into(), half, base)));
    let tick = doc.act(mi, "updateImmediateValue", &[half]);
    v.after_tick(&doc, &tick);
    assert_eq!(raw(&mut v, &doc), r"\frac{1}{2}");
    v.type_latex(mi, None);
    let tick = doc.act(mi, "updateValue", &[]);
    v.after_tick(&doc, &tick);
    let root = v.tree(&doc);
    let p = props(element(&root, &v, &doc, "mi"));
    assert_eq!(p["rawRendererValue"], p["latex"]);
    assert_eq!(p["text"], "1/2");
}

/// Where a math input shows a preview, LaTeX typed that does not parse is
/// sent with why (`errorMessageRawRenderer`); null once it parses, and not
/// sent without a preview (CORE-REQUESTS row 37).
#[test]
fn a_math_input_with_a_preview_is_sent_why_the_latex_typed_does_not_parse() {
    let mut doc = load(r#"<mathInput name="mi" showPreview/><mathInput name="no"/>"#).unwrap();
    let (mut v, _) = view(&doc, DisplayFlags::default());
    let error = |v: &mut View, doc: &Document, name: &str| {
        let root = v.tree(doc);
        props(element(&root, v, doc, name))
            .get("errorMessageRawRenderer")
            .cloned()
    };
    for name in ["mi", "no"] {
        let c = doc.resolve_path(name).unwrap();
        let why = doc.parse_math_latex_for(c, "x@").unwrap_err();
        v.type_latex(c, Some(("x@".into(), f64::NAN, f64::NAN)));
        v.type_latex_error(c, Some(why));
    }
    let got = error(&mut v, &doc, "mi").unwrap();
    assert!(
        got.as_str().unwrap().contains("Invalid symbol '@'"),
        "{got}"
    );
    assert_eq!(error(&mut v, &doc, "no"), None);
    let mi = doc.resolve_path("mi").unwrap();
    let x = doc.parse_math_latex_for(mi, "x").unwrap();
    v.type_latex(mi, Some(("x".into(), x, f64::NAN)));
    assert_eq!(error(&mut v, &doc, "mi"), Some(Value::Null));
}

/// The bridge sends the blank for LaTeX that does not parse, as the
/// current core's immediate value is then the blank: the error is shown
/// all the same, and a `prefillLatex` that does not parse is read for its
/// error as typed LaTeX is, in the current core's words (CORE-REQUESTS
/// row 37).
#[test]
fn a_math_inputs_blank_typed_or_prefilled_shows_why_it_does_not_parse() {
    let mut doc = load(
        r#"<mathInput name="mi" showPreview/><mathInput name="pre" showPreview prefillLatex="s@g"/>"#,
    )
    .unwrap();
    let (mut v, _) = view(&doc, DisplayFlags::default());
    let error = |v: &mut View, doc: &Document, name: &str| {
        let root = v.tree(doc);
        props(element(&root, v, doc, name))["errorMessageRawRenderer"].clone()
    };
    assert_eq!(
        error(&mut v, &doc, "pre"),
        Value::from("Invalid symbol '@' (at 1)")
    );
    let root = v.tree(&doc);
    let pre = props(element(&root, &v, &doc, "pre"));
    assert_eq!(pre["immediateValueLatex"], "\u{ff3f}", "{pre:?}");
    assert_eq!(pre["rawRendererValue"], "s@g", "{pre:?}");
    let mi = doc.resolve_path("mi").unwrap();
    assert_eq!(
        doc.math_latex_error_for(mi, "@").as_deref(),
        Some("Invalid symbol '@' (at 0)")
    );
    assert_eq!(doc.math_latex_error_for(mi, "x"), None);
    let blank = doc.parse_math_latex_for(mi, "").unwrap();
    v.type_latex(mi, Some(("@".into(), blank, f64::NAN)));
    v.type_latex_error(mi, doc.math_latex_error_for(mi, "@"));
    assert_eq!(
        error(&mut v, &doc, "mi"),
        Value::from("Invalid symbol '@' (at 0)")
    );
}

/// A math and a text `<substitute>` in one document load, each keyed apart
/// (two types of one tag), and each shows its own result.
#[test]
fn a_math_and_a_text_substitute_load_together() {
    let doc = load(
        r#"<p><substitute name="m" match="x" replacement="y">x^2+x</substitute> <substitute name="t" type="text" match="cat" replacement="dog">a cat</substitute></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let t = props(element(&root, &v, &doc, "t"));
    assert_eq!(t["value"], "a dog", "{t:?}");
}

#[test]
fn a_cell_sends_the_column_it_starts_in() {
    let doc = load(
        r#"<tabular><row><cell name="a" colSpan="2">a</cell><cell name="b">b</cell></row></tabular>
<cell name="c">c</cell>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let column = |name: &str| props(element(&root, &view, &doc, name))["columnIndex"].clone();
    assert_eq!(column("a"), Value::from(0));
    assert_eq!(column("b"), Value::from(2));
    assert_eq!(column("c"), Value::Null);
}

#[test]
fn a_block_that_leads_a_list_item_says_so() {
    let doc = load(
        r#"<ol>
  <li><sideBySide name="sbs"><p>a</p><p>b</p></sideBySide></li>
  <li><tabular name="t"><row><cell>1</cell></row></tabular></li>
  <li><figure name="f"><image source="x.png" /></figure></li>
  <li><blockQuote name="q"><p>q</p></blockQuote></li>
  <li><p>first</p><tabular name="later"><row><cell>2</cell></row></tabular></li>
</ol>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let lead = |name: &str| {
        let p = props(element(&root, &view, &doc, name));
        (
            p["renderInlineForListItem"].clone(),
            p["listItemInlineAlignment"].clone(),
        )
    };
    assert_eq!(lead("sbs"), (Value::from(true), Value::from("baseline")));
    assert_eq!(lead("t"), (Value::from(true), Value::from("flex-start")));
    assert_eq!(lead("f"), (Value::from(true), Value::from("flex-start")));
    assert_eq!(lead("q"), (Value::from(true), Value::from("baseline")));
    assert_eq!(lead("later"), (Value::from(false), Value::from("none")));
}

/// A list in an `<m>` shows its items, comma-separated (LISTS-2.1).
#[test]
fn a_list_in_an_m_shows_its_items() {
    let doc = load(r#"<list name="l">1 2 3</list><p><m name="m">$l + 1</m></p>"#).unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &view, &doc, "m"))["latex"],
        "1, 2, 3 + 1"
    );
}

/// The props of the only element named `name` the view sends.
fn only_element<'a>(root: &'a Tree, name: &str) -> &'a std::collections::BTreeMap<String, Value> {
    let found: Vec<_> = root
        .elements
        .values()
        .filter(|e| matches!(e, Element::Component { component_type: n, .. } if n == name))
        .collect();
    assert_eq!(found.len(), 1, "one <{name}>");
    props(found[0])
}

#[test]
fn the_input_an_expanded_answer_makes_is_expanded() {
    // A hand-graded text answer written with no input: the input it makes
    // takes several lines when the answer says so (`expanded`, which the
    // answer accepts for it).
    let doc = load(r#"<answer type="text" handGraded expanded />"#).unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        only_element(&root, "textInput")["expanded"],
        Value::Bool(true)
    );

    let doc = load(r#"<answer type="text" handGraded />"#).unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        only_element(&root, "textInput")["expanded"],
        Value::Bool(false)
    );

    // An input written in the answer is expanded too, unless it says
    // otherwise (textInput.expanded).
    let doc = load(
        r#"<answer expanded><textInput name="t"/><award><when>$t = hi</when></award></answer>
           <answer expanded><textInput name="u" expanded="false"/><award><when>$u = hi</when></award></answer>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &v, &doc, "t"))["expanded"],
        Value::Bool(true)
    );
    assert_eq!(
        props(element(&root, &v, &doc, "u"))["expanded"],
        Value::Bool(false)
    );
}

#[test]
fn a_ref_to_another_activity_sends_the_activity_and_what_follows_it() {
    let doc = load(
        r#"<ref name="a" to="doenet:abc123">A</ref><ref name="b" to="doenet:abc?x=1#sec">B</ref><ref name="w" to="https://example.com">W</ref>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let a = props(element(&root, &v, &doc, "a"));
    assert_eq!(a["activityId"], Value::from("abc123"));
    assert_eq!(a["activityUrlPostfix"], Value::from(""));
    assert_eq!(a["url"], Value::Null);
    let b = props(element(&root, &v, &doc, "b"));
    assert_eq!(b["activityId"], Value::from("abc"));
    assert_eq!(b["activityUrlPostfix"], Value::from("?x=1#sec"));
    let w = props(element(&root, &v, &doc, "w"));
    assert!(!w.contains_key("activityId"));
    assert_eq!(w["url"], Value::from("https://example.com"));
}

/// A ref to a fragment of the page (`to="#n"`) sends it as its address,
/// as the current core does (a label holding a control, clickTarget).
#[test]
fn a_ref_to_a_fragment_sends_it_as_its_url() {
    let doc = load(r##"<ref name="f" to="#n">F</ref><p name="n">here</p>"##).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &v, &doc, "f"))["url"],
        Value::from("#n")
    );
}

#[test]
fn a_ref_sends_any_address_but_one_that_runs() {
    for (to, sent) in [
        ("https://example.org", true),
        ("mailto:a@example.org", true),
        ("tel:123", true),
        ("page.html", true),
        ("/page", true),
        ("javascript:alert(1)", false),
        (" JavaScript:alert(1)", false),
        ("data:text/html,x", false),
        ("", false),
        ("$nothing", false),
        ("$p", false),
        ("doenet:abc", false),
    ] {
        let doc = load(&format!(
            r#"<p name="p">x</p><ref name="f" to="{to}">F</ref>"#
        ))
        .unwrap();
        let (v, root) = view(&doc, DisplayFlags::default());
        let url = &props(element(&root, &v, &doc, "f"))["url"];
        assert_eq!(url.is_string(), sent, "{to}: {url}");
    }
}

#[test]
fn a_ref_says_whether_it_is_disabled() {
    let mut doc = load(
        r#"<booleanInput name="b"/><ref name="f" to="https://example.org" createButton disabled="$b">F</ref>"#,
    )
    .unwrap();
    let disabled = |doc: &Document| {
        let (v, root) = view(doc, DisplayFlags::default());
        props(element(&root, &v, doc, "f"))["disabled"].clone()
    };
    assert_eq!(disabled(&doc), Value::from(false));
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[Request { cell, value: 1.0 }]);
    assert_eq!(disabled(&doc), Value::from(true));
    // As written, in a load that leaves out what nothing reads too.
    for load in [load, load_unpruned] {
        for (written, is) in [
            ("disabled", true),
            (r#"disabled="false""#, false),
            ("", false),
        ] {
            let doc = load(&format!(
                r##"<ref name="f" to="#n" createButton {written}>F</ref>"##
            ))
            .unwrap();
            assert_eq!(disabled(&doc), Value::from(is), "{written}");
        }
    }
}

#[test]
fn a_tabular_and_its_rows_send_their_own_alignment_and_borders() {
    let doc = load(
        r#"<tabular name="t" hAlign="end" topBorder="major" bottomBorder="medium" endBorder="minor">
  <row name="h" header vAlign="top" bottomBorder="major"><cell>Name</cell></row>
  <row name="r" startBorder="major"><cell>x</cell></row>
</tabular>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let t = props(element(&root, &v, &doc, "t"));
    assert_eq!(t["hAlign"], Value::from("end"));
    assert_eq!(t["vAlign"], Value::from("middle"));
    assert_eq!(t["bottomBorder"], Value::from("medium"));
    assert_eq!(t["endBorder"], Value::from("minor"));
    assert_eq!(t["startBorder"], Value::from("none"));
    let h = props(element(&root, &v, &doc, "h"));
    assert_eq!(h["header"], Value::Bool(true));
    assert_eq!(h["bottomBorder"], Value::from("major"));
    assert_eq!(h["hAlign"], Value::from("end"));
    let r = props(element(&root, &v, &doc, "r"));
    assert_eq!(r["header"], Value::Bool(false));
    // Not written on the row: its tabular's.
    assert_eq!(r["bottomBorder"], Value::from("medium"));
}

#[test]
fn an_item_says_how_its_number_lines_up_with_its_lead() {
    let doc = load(
        r#"<ol>
  <li name="g"><graph size="small" /></li>
  <li name="p"><p>first</p></li>
  <li name="t">text</li>
  <li name="d"><div><image source="x.png" /></div></li>
</ol>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let align = |name: &str| {
        props(element(&root, &view, &doc, name))["firstChildListItemAlignment"].clone()
    };
    assert_eq!(align("g"), Value::from("flex-start"));
    assert_eq!(align("p"), Value::from("baseline"));
    assert_eq!(align("t"), Value::from("none"));
    assert_eq!(align("d"), Value::from("flex-start"));
}

#[test]
fn a_list_in_a_division_shown_as_a_list_is_a_level_down() {
    let doc = load(
        r#"<ol name="top"><li>a</li></ol>
<section asList><problem><ol name="inner"><li>b</li></ol></problem></section>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let level = |name: &str| props(element(&root, &view, &doc, name))["level"].clone();
    assert_eq!(level("top"), Value::from(1));
    assert_eq!(level("inner"), Value::from(2));
}

/// A text in typeset math goes into its LaTeX raw, nothing escaped, and
/// `\text{$t}` gives upright words (VALUES-2.7, #4048).
#[test]
fn a_text_in_an_m_goes_into_its_latex_raw() {
    let doc = load(
        r#"<setup><text name="t">x^2</text><text name="w">two words</text></setup>
<p><m name="a">$t + 1</m><m name="b">\text{$w}</m></p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &view, &doc, "a"))["latex"], "x^2 + 1");
    assert_eq!(
        props(element(&root, &view, &doc, "b"))["latex"],
        "\\text{two words}"
    );
}

#[test]
fn a_legend_pairs_its_labels_with_what_the_graph_draws() {
    let doc = load(
        r#"<graph>
<point name="p" styleNumber="2">(1,2)</point>
<point name="q" styleNumber="2">(2,2)</point>
<repeat hide for="1"><line through="(0,0) (1,3)" styleNumber="4"/></repeat>
<line name="l1" through="(0,0) (1,1)" />
<line name="l2" through="(0,1) (1,2)" styleNumber="3" />
<circle name="c" styleNumber="3"/>
<legend name="lg"><label>A</label><label>B \(x^2\)</label><label>C</label><label>D</label></legend>
</graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let lg = props(element(&root, &view, &doc, "lg"));
    let elements = lg["legendElements"].as_array().expect("legend elements");
    let style = |name: &str| props(element(&root, &view, &doc, name))["selectedStyle"].clone();
    // A, the first point; B and C, the lines of styles 1 and 3 (the
    // second point and the circle share a style already taken, the hidden
    // line is not drawn); D, nothing left.
    assert_eq!(elements.len(), 3, "{elements:?}");
    assert_eq!(elements[0]["swatchType"], "marker");
    assert_eq!(elements[0]["markerColor"], style("p")["markerColor"]);
    assert_eq!(elements[0]["markerStyle"], style("p")["markerStyle"]);
    assert_eq!(
        elements[0]["label"],
        serde_json::json!({ "value": "A", "hasLatex": false })
    );
    assert_eq!(elements[1]["swatchType"], "line");
    assert_eq!(elements[1]["lineColor"], style("l1")["lineColor"]);
    assert_eq!(elements[1]["lineWidth"], style("l1")["lineWidth"]);
    assert_eq!(
        elements[1]["label"],
        serde_json::json!({ "value": "B \\(x^2\\)", "hasLatex": true })
    );
    assert_eq!(elements[2]["lineColor"], style("l2")["lineColor"]);
    assert_eq!(
        elements[2]["lineColorDarkMode"],
        style("l2")["lineColorDarkMode"]
    );
}

#[test]
fn a_legend_takes_the_labels_a_repeat_makes() {
    let doc = load(
        r#"<graph>
<function styleNumber="1">x</function>
<function styleNumber="2">x^2</function>
<legend name="lg"><repeatForSequence length="2" indexName="i"><label>curve $i</label></repeatForSequence></legend>
</graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let lg = props(element(&root, &view, &doc, "lg"));
    let labels: Vec<&Value> = lg["legendElements"]
        .as_array()
        .expect("legend elements")
        .iter()
        .map(|e| &e["label"]["value"])
        .collect();
    assert_eq!(labels, ["curve 1", "curve 2"]);
}

/// It took the style of the first object no other label had, as one that
/// names none does.
#[test]
fn a_legend_label_for_an_iteration_is_for_the_object_it_makes() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><graph>
<repeatForSequence name="r" length="$n" valueName="v"><point styleNumber="$v">($v,1)</point></repeatForSequence>
<legend name="lg"><label forObject="$r[3]">third</label></legend>
</graph>"#,
    )
    .unwrap();
    let entries = |doc: &Document| {
        let (view, root) = view(doc, DisplayFlags::default());
        let lg = props(element(&root, &view, doc, "lg"));
        let entries = lg["legendElements"].as_array().unwrap();
        (entries.iter())
            .map(|e| e["markerColor"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(entries(&doc), [Value::Null; 0]);
    let third = {
        let doc = load(
            r#"<graph><point styleNumber="3">(1,1)</point><legend name="lg"><label>third</label></legend></graph>"#,
        )
        .unwrap();
        entries(&doc)
    };
    assert_eq!(third.len(), 1);
    for (n, drawn) in [(3.0, third), (2.0, Vec::new())] {
        let cell = doc.cell("n", "value").unwrap();
        doc.request(&[Request { cell, value: n }]);
        assert_eq!(entries(&doc), drawn, "{n}");
    }
}

#[test]
fn a_label_that_labels_nothing_shows_its_text_where_it_is_written() {
    let text_at_top = |source: &str| {
        let doc = load(source).unwrap();
        let (_, root) = view(&doc, DisplayFlags::default());
        let mut text = String::new();
        for c in &[Child::Element(root.root)] {
            match c {
                Child::Text(t) => text.push_str(t),
                Child::Element(e) => text.push_str(&text_of(&root, *e)),
            }
        }
        text
    };
    assert!(text_at_top("<label>My label text</label>").contains("My label text"));
    assert!(text_at_top("<p><label>In a <em>p</em></label></p>").contains("In a p"));
    // Its text is trimmed at either end, as its value is.
    assert_eq!(
        text_at_top("<p>[<label> Before <em>gone</em> </label>]</p>"),
        "[Before gone]"
    );
    // An input reads its label: it is not drawn again where it is written.
    assert!(!text_at_top("<p><mathInput><label>Mine</label></mathInput></p>").contains("Mine"));
}

#[test]
fn an_inputs_and_an_answers_own_label_is_sent_as_an_element_with_its_markup() {
    let doc = load(
        r#"<p><mathInput name="mi"><label>Enter <em>y</em>:</label></mathInput></p>
<p><answer name="a"><label>Say <m>x</m></label>x</answer></p>
<p><mathInput name="plain" label="plain" /></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    for (name, text) in [("mi", "Enter y:"), ("a", "Say ")] {
        let p = props(element(&root, &v, &doc, name));
        let id = p["labelElementId"].as_u64().expect("a label element") as u32;
        let Element::Component {
            component_type: tag,
            ..
        } = &root.elements[&id]
        else {
            panic!("not an element");
        };
        assert_eq!(tag, "label");
        assert!(
            text_of(&root, id).starts_with(text),
            "{name}: {}",
            text_of(&root, id)
        );
        // It is no element's child: nothing draws it twice.
        assert!(
            !shown(&root).iter().any(|n| n == "label"),
            "{:?}",
            shown(&root)
        );
    }
    assert_eq!(
        props(element(&root, &v, &doc, "a"))["label"],
        Value::from("Say \\(x\\)")
    );
    assert!(!props(element(&root, &v, &doc, "plain")).contains_key("labelElementId"));
}

/// An input's, an answer's and a graph's own `<description>` is sent as an
/// element of its own, named by `descriptionElementId`, which no element
/// shows as a child: DoenetViewer draws it behind an info button and names
/// it in `aria-details` (#2927).
#[test]
fn an_inputs_an_answers_and_a_graphs_description_is_sent_as_an_element() {
    let doc = load(
        r#"<mathInput name="mi"><shortDescription>Enter</shortDescription><description><p>Type <m>x</m>.</p></description></mathInput>
<answer name="a"><shortDescription>Answer</shortDescription><description><p>Say it.</p></description>x</answer>
<graph name="g"><shortDescription>A graph</shortDescription><description><p>A blank graph.</p></description></graph>
<textInput name="plain"><shortDescription>Plain</shortDescription></textInput>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    for (name, text) in [("mi", "Type "), ("a", "Say it."), ("g", "A blank graph.")] {
        let p = props(element(&root, &v, &doc, name));
        let id = p["descriptionElementId"]
            .as_u64()
            .expect("a description element") as u32;
        let Element::Component {
            component_type: tag,
            ..
        } = &root.elements[&id]
        else {
            panic!("not an element");
        };
        assert_eq!(tag, "description");
        assert!(
            text_of(&root, id).starts_with(text),
            "{name}: {}",
            text_of(&root, id)
        );
        // It is no element's child: nothing draws it twice.
        assert!(!shown(&root).iter().any(|n| n == "description"));
    }
    assert!(!props(element(&root, &v, &doc, "plain")).contains_key("descriptionElementId"));
    // The input the answer makes has the answer's, as its label is.
    let answer = props(element(&root, &v, &doc, "a"))["descriptionElementId"].clone();
    let made: Vec<_> = root
        .elements
        .values()
        .filter_map(|e| match e {
            Element::Component {
                component_type: name,
                properties: data_props,
                ..
            } if name == "mathInput" => data_props.get("descriptionElementId").cloned(),
            _ => None,
        })
        .collect();
    assert!(made.contains(&answer), "{made:?}");
}

#[test]
fn a_cell_with_no_children_sends_the_text_it_is_prefilled_with() {
    let doc = load(
        r#"<tabular><row><cell name="p" prefill="hi" /><cell name="e" /><cell name="c" prefill="no">own</cell></row></tabular>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &v, &doc, "p"))["text"],
        Value::from("hi")
    );
    assert!(!props(element(&root, &v, &doc, "e")).contains_key("text"));
    assert!(!props(element(&root, &v, &doc, "c")).contains_key("text"));

    // White space alone is nothing (tabular.cell-prefill, CORE-REQUESTS row
    // 219); one with no prefill has no text to send.
    let doc = load(
        "<tabular><row><cell name=\"p\" prefill=\"hi\"> </cell><cell name=\"q\" prefill=\"x\">\n\t</cell><cell name=\"e\"> </cell></row></tabular>",
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "p"))["text"], "hi");
    assert_eq!(props(element(&root, &v, &doc, "q"))["text"], "x");
    assert!(!props(element(&root, &v, &doc, "e")).contains_key("text"));

    // A prefill of references: the text they show, as the current core's.
    let doc = load(
        r#"<text name="t1">hi</text><tabular><row><cell name="p" prefill="$t1 there" /><cell name="q" prefill="$t1" /></row></tabular>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = props(element(&root, &v, &doc, "p"));
    let q = props(element(&root, &v, &doc, "q"));
    assert_eq!(p["text"], Value::from("hi there"));
    assert_eq!(q["text"], Value::from("hi"));
}

#[test]
fn a_spreadsheet_sends_its_grid_of_cells_as_the_current_core_places_them() {
    let doc = load(
        r#"<spreadsheet name="s" minNumRows="3" minNumColumns="2" hiddenRows="1 2" hiddenColumns="2" rowHeaders="false">
  <column width="30%" />
  <column colNum="C" width="80px" />
  <cellBlock rowNum="2" colNum="B">
    <row header><cell>x</cell><cell>y</cell></row>
    <row><cell>1</cell><cell colNum="3">2</cell></row>
  </cellBlock>
  <row rowNum="1"><cell prefill="p" /></row>
</spreadsheet>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let s = props(element(&root, &v, &doc, "s"));
    // Drawn as a grid, as the current core's spreadsheet is.
    let Element::Component {
        component_type: name,
        ..
    } = element(&root, &v, &doc, "s")
    else {
        panic!("not an element");
    };
    assert_eq!(name, "spreadsheet");
    assert_eq!(
        s["cells"],
        serde_json::json!([["p", "", "", ""], ["", "x", "y", ""], ["", "1", "", "2"],])
    );
    assert_eq!(
        s["cellsInHeader"][1],
        serde_json::json!([false, true, true, false])
    );
    assert_eq!(
        s["cellsInHeader"][2],
        serde_json::json!([false, false, false, false])
    );
    assert_eq!(s["columnHeaders"], Value::Bool(true));
    assert_eq!(s["rowHeaders"], Value::Bool(false));
    assert_eq!(s["hiddenRows"], serde_json::json!([1.0, 2.0]));
    assert_eq!(s["hiddenColumns"], serde_json::json!([2.0]));
    assert_eq!(
        s["columnWidths"],
        serde_json::json!([
            { "size": 30.0, "isAbsolute": false },
            null,
            { "size": 80.0, "isAbsolute": true },
        ])
    );
}

/// A spreadsheet sends how tall it is (40px and 23px a row unless a height
/// is written), how many rows and columns stay put as it scrolls, and which
/// cells are fixed, as the current core's `Spreadsheet.js` does.
#[test]
fn a_spreadsheet_sends_its_height_and_what_stays_fixed() {
    let doc = load(
        r#"<spreadsheet name="s" minNumRows="3" minNumColumns="2" fixedRowsTop="1.6" fixedColumnsLeft="-2">
  <row><cell fixed>a</cell><cell>b</cell></row>
</spreadsheet>
<spreadsheet name="t" height="200px" />"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let s = props(element(&root, &v, &doc, "s"));
    assert_eq!(
        s["height"],
        serde_json::json!({ "size": 40.0 + 23.0 * 3.0, "isAbsolute": true })
    );
    assert_eq!(s["fixedRowsTop"], serde_json::json!(2));
    assert_eq!(s["fixedColumnsLeft"], serde_json::json!(0));
    assert_eq!(
        s["cellsFixed"],
        serde_json::json!([[true, false], [false, false], [false, false],])
    );
    let t = props(element(&root, &v, &doc, "t"));
    assert_eq!(
        t["height"],
        serde_json::json!({ "size": 200.0, "isAbsolute": true })
    );
    assert_eq!(t["fixedRowsTop"], serde_json::json!(0));
}

/// A cell's `fixed` and a row's `header` written as a reference follow it:
/// as the boolean turns true, the cell is fixed and the row a header in
/// what the spreadsheet sends (CORE-REQUESTS row 135).
#[test]
fn a_spreadsheets_cell_flags_follow_a_reference() {
    let mut doc = load(
        r#"<booleanInput name="bi"/>
<spreadsheet name="s" minNumRows="2" minNumColumns="2"><row header="$bi"><cell fixed="$bi">maybe</cell><cell>open</cell></row></spreadsheet>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let s = props(element(&root, &v, &doc, "s"));
    let none = serde_json::json!([[false, false], [false, false]]);
    assert_eq!(s["cellsFixed"], none);
    assert_eq!(s["cellsInHeader"], none);
    let b = doc.resolve_path("bi").unwrap();
    let cell = doc.prop_cells(b, "value").unwrap()[0];
    doc.request(&[Request { cell, value: 1.0 }]);
    let (v, root) = view(&doc, DisplayFlags::default());
    let s = props(element(&root, &v, &doc, "s"));
    assert_eq!(
        s["cellsFixed"],
        serde_json::json!([[true, false], [false, false]])
    );
    assert_eq!(
        s["cellsInHeader"],
        serde_json::json!([[true, true], [false, false]])
    );
}

/// A spreadsheet's extend that writes nothing of its own shares its
/// source's grid (ADR 0134): it draws the same cells, typed text included,
/// and the same fixed ones.
#[test]
fn a_spreadsheets_extend_draws_its_sources_cells() {
    let mut doc = load(
        r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2">
  <row><cell fixed>a</cell><cell>b</cell></row>
</spreadsheet>
<spreadsheet name="t" extend="$s" />"#,
    )
    .unwrap();
    let s = doc.resolve_path("s").unwrap();
    let z = doc.typed_text("z");
    doc.act(s, "onChange", &[1.0, 1.0, z]);
    let (v, root) = view(&doc, DisplayFlags::default());
    let t = props(element(&root, &v, &doc, "t"));
    assert_eq!(t["cells"], serde_json::json!([["a", "b"], ["", "z"]]));
    // What is typed into the extend is typed into the source.
    let t_idx = doc.resolve_path("t").unwrap();
    let y = doc.typed_text("y");
    doc.act(t_idx, "onChange", &[1.0, 0.0, y]);
    let (v, root) = view(&doc, DisplayFlags::default());
    let s_props = props(element(&root, &v, &doc, "s"));
    assert_eq!(
        s_props["cells"],
        serde_json::json!([["a", "b"], ["y", "z"]])
    );
    let t = props(element(&root, &v, &doc, "t"));
    assert_eq!(
        t["cellsFixed"],
        serde_json::json!([[true, false], [false, false]])
    );
}

/// A cascade's message is drawn as a paragraph, as the current core's
/// `cascadeMessage` is a `<p>`.
#[test]
fn a_cascade_message_is_a_paragraph() {
    let doc = load(
        r#"<cascade><section><title>One</title><answer name="a">1</answer></section><cascadeMessage name="m">Finish the first part.</cascadeMessage><section><title>Two</title></section></cascade>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let Element::Component {
        component_type: name,
        ..
    } = element(&root, &v, &doc, "m")
    else {
        panic!("not an element");
    };
    assert_eq!(name, "p");
}

/// Each error box names the diagnostic it shows, by its place in the
/// document's diagnostics, so the core API can give it that diagnostic's
/// position: two boxes that say the same name different diagnostics.
#[test]
fn an_error_box_names_the_diagnostic_it_shows() {
    let doc =
        load(r#"<text name="s">a</text><graph><point name="P" extend="$s"/><point name="Q" extend="$s"/></graph>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let boxes: Vec<(String, Option<u32>)> = root
        .elements
        .values()
        .filter_map(|e| match e {
            Element::Error { message, id, .. } => Some((message.clone(), v.error_diagnostic(*id))),
            _ => None,
        })
        .collect();
    assert!(boxes.len() >= 2, "two boxes: {boxes:?}");
    let diagnostics = doc.diagnostics();
    let mut named = Vec::new();
    for (message, i) in &boxes {
        let i = i.expect("a box of the source names its diagnostic") as usize;
        assert_eq!(&diagnostics[i].message, message);
        named.push(i);
    }
    named.sort();
    named.dedup();
    assert_eq!(named.len(), boxes.len(), "each box its own: {boxes:?}");
}

/// A value drawn in text with a `styleNumber` written on it or around it
/// sends its text colors (`selectedStyle`: `textColor`, `backgroundColor`
/// and their dark-mode colors, as `textRendererStyle` reads them), so a
/// renderer colors it as `DoenetViewer` does (#2862). With none written it
/// sends none and keeps the page's text color, inside a list too, where
/// the core would resolve style 1 (#4042, comment 7939327234).
#[test]
fn values_with_a_style_number_send_their_text_colors() {
    let doc = load(
        r#"<setup><styleDefinition styleNumber="7" textColor="green" backgroundColor="yellow" /></setup>
<p><text name="t">hi</text> <number name="n">3</number> <math name="x">x</math> <m name="m">y</m></p>
<p><text name="t7" styleNumber="7">styled</text> <number name="n7" styleNumber="7">4</number> <math name="x7" styleNumber="7">z</math> <intComma name="ic7" styleNumber="7">12345</intComma></p>
<p styleNumber="7"><text name="inP">around</text></p>
<ol><li><text name="inLi">listed</text> <text name="inLi7" styleNumber="7">listed styled</text></li></ol>
<choiceInput name="ci" inline><choice><text name="ch" styleNumber="7">apple</text></choice></choiceInput>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let style = |name: &str| {
        props(element(&root, &view, &doc, name))
            .get("selectedStyle")
            .cloned()
    };
    for name in ["t", "n", "x", "m", "inLi"] {
        assert_eq!(style(name), None, "{name} has no style number written");
    }
    for name in ["t7", "n7", "x7", "ic7", "inP", "inLi7", "ch"] {
        let s = style(name).unwrap_or_else(|| panic!("{name} sends its colors"));
        let mut keys: Vec<&String> = s.as_object().unwrap().keys().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "backgroundColor",
                "backgroundColorDarkMode",
                "textColor",
                "textColorDarkMode"
            ],
            "{name} sends only text colors"
        );
        assert_eq!(s["textColor"], "green", "{name}'s style");
        assert_eq!(s["backgroundColor"], "yellow", "{name}'s style");
    }
}

/// A coordinate a reference names is a math, as the current core's:
/// typeset where it is symbolic. A `<number>` written stays a number.
#[test]
fn a_coordinate_referred_to_is_drawn_as_math() {
    let doc = load(
        r#"<graph><point name="P">(y^2,a/b)</point><point name="Q">(2,3)</point>
<vector name="v" head="(y^2,a/b)" tail="(c^2,1)"/><circle name="c" center="(y^2,1)" radius="3"/>
<polygon name="g" vertices="(y^2,1) (2,a/b) (3,3)"/></graph>
<p name="p">$P.x$P.y$Q.x$v.head.x$v.tail.x$v.x$c.center.x$g.vertices[1].x</p>
<p name="q"><number>$Q.x</number><number extend="$Q.x"/></p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let drawn = |name: &str| -> Vec<(String, Option<String>)> {
        let Element::Component { children, .. } = element(&root, &view, &doc, name) else {
            panic!("an element");
        };
        children
            .iter()
            .filter_map(|c| match c {
                Child::Element(e) => Some(&root.elements[e]),
                _ => None,
            })
            .map(|e| match e {
                Element::Component {
                    component_type: name,
                    properties: data_props,
                    ..
                } => (
                    name.clone(),
                    data_props
                        .get("latex")
                        .and_then(|l| l.as_str().map(String::from)),
                ),
                _ => panic!("an element"),
            })
            .collect()
    };
    let math = |latex: &str| ("math".to_string(), Some(latex.to_string()));
    let y2 = r"y^{2}";
    assert_eq!(
        drawn("p"),
        [
            math(y2),
            math(r"\frac{a}{b}"),
            math("2"),
            math(y2),
            math(r"c^{2}"),
            math(r"-c^{2} + y^{2}"),
            math(y2),
            math(y2),
        ]
    );
    let number = ("number".to_string(), None);
    assert_eq!(drawn("q"), [number.clone(), number]);
}

/// A legend's corner, its box and its closed swatches follow what they
/// name, though nothing in the document reads them (#3989).
#[test]
fn a_legends_settings_follow_a_reference() {
    let doc = load(
        r#"<text name="t">LowerLeft</text><textInput name="ti"/><booleanInput name="b" prefill="true"/><graph><circle/>
<legend name="lg" position="$t" boxed="$b" displayClosedSwatches="$b"><label>A</label></legend>
<legend name="no" position="$ti" boxed="false"><label>A</label></legend>
<legend name="bad" position="middle"/>
</graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let sent = |name: &str| props(element(&root, &view, &doc, name)).clone();
    let lg = sent("lg");
    assert_eq!(lg["position"], "lowerleft");
    assert_eq!(lg["boxed"], true);
    assert_eq!(lg["legendElements"][0]["swatchType"], "rectangle");
    let no = sent("no");
    assert_eq!(no["position"], "upperright");
    assert_eq!(no["boxed"], false);
    assert_eq!(sent("bad")["position"], "upperright");
}

#[test]
fn a_graph_object_sends_the_layer_it_is_drawn_on() {
    let doc = load(
        r#"<graph>
<point name="p" layer="2">(1,2)</point>
<line name="l" through="(0,0) (1,1)" />
<point name="q" extend="$p" />
<legend name="lg" layer="3"><label>A</label></legend>
</graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let layer = |name: &str| {
        props(element(&root, &view, &doc, name))
            .get("layer")
            .cloned()
    };
    assert_eq!(layer("p"), Some(Value::from(2.0)));
    assert_eq!(
        layer("q"),
        Some(Value::from(2.0)),
        "a copy's, its referent's"
    );
    assert_eq!(layer("l"), None, "none written");
    assert_eq!(layer("lg"), Some(Value::from(3.0)));
}

#[test]
fn an_me_is_sent_by_its_own_name() {
    let doc =
        load(r#"<me name="e">x \\ y</me><md name="d"><mrow>x</mrow><mrow>y</mrow></md>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let name = |n: &str| match element(&root, &v, &doc, n) {
        Element::Component {
            component_type: name,
            ..
        } => name.clone(),
        Element::Error { .. } => "error".into(),
    };
    assert_eq!(name("e"), "me");
    assert_eq!(name("d"), "md");
}

#[test]
fn an_empty_input_written_in_math_notation_is_a_blank_to_write_on() {
    let doc = load(
        r#"<p><m name="t">x = <textInput /> + 3</m></p>
<p><m name="a">x = <mathInput name="mi" /> + 3</m></p>
<p><m name="v">x = <textInput prefill="y^2" /> + 3</m></p>
<p><m name="r">x = $mi</m></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let latex = |n: &str| props(element(&root, &v, &doc, n))["latex"].clone();
    let blank = "\\underline{\\hspace{2em}}";
    assert_eq!(latex("t"), Value::from(format!("x = {blank} + 3")));
    assert_eq!(latex("a"), Value::from(format!("x = {blank} + 3")));
    assert_eq!(latex("v"), Value::from("x = y^2 + 3"));
    // A reference to an input shows its value.
    assert_ne!(latex("r"), Value::from(format!("x = {blank}")));
}

#[test]
fn the_input_an_answer_makes_puts_its_label_where_its_tag_does() {
    let doc = load(
        r#"<p><answer name="a1"><label>1+1=</label>2</answer></p>
<p><answer name="a2" type="text"><label>Say hi:</label>hi</answer></p>
<p><answer name="a3"><label>Pick:</label><choice credit="1">yes</choice><choice>no</choice></answer></p>
<p><answer name="a4" type="boolean"><label>True?</label>true</answer></p>
<p><mathInput name="w"><label>W</label></mathInput></p>
<p><textInput name="e" labelPosition="end"><label>E</label></textInput></p>"#,
    )
    .unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    let mut sent: Vec<(String, String, String)> = root
        .elements
        .values()
        .filter_map(|e| match e {
            Element::Component {
                component_type: name,
                properties: data_props,
                ..
            } => {
                let position = data_props.get("labelPosition")?.as_str()?.to_string();
                let label = data_props.get("label")?.as_str()?.to_string();
                Some((label, name.clone(), position))
            }
            Element::Error { .. } => None,
        })
        .collect();
    sent.sort();
    let want = |l: &str, n: &str, p: &str| (l.to_string(), n.to_string(), p.to_string());
    assert_eq!(
        sent,
        vec![
            want("1+1=", "mathInput", "start"),
            want("E", "textInput", "end"),
            want("Pick:", "choiceInput", "start"),
            want("Say hi:", "textInput", "start"),
            want("True?", "booleanInput", "end"),
            want("W", "mathInput", "start"),
        ]
    );
}

#[test]
fn a_button_names_its_label_element() {
    let doc = load(
        r#"<number name="n">1</number>
<updateValue name="u" target="$n" newValue="2"><label name="ul">Add <m>x</m></label></updateValue>
<callAction name="a" target="$u" actionName="updateValue"><label name="al">Go</label></callAction>
<updateValue name="plain" target="$n" newValue="3" />"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let id_of = |name: &str| Value::from(v.id_of(doc.resolve_path(name).unwrap()).unwrap());
    let sent = |name: &str| {
        props(element(&root, &v, &doc, name))
            .get("labelElementId")
            .cloned()
    };
    assert_eq!(sent("u"), Some(id_of("ul")));
    assert_eq!(sent("a"), Some(id_of("al")));
    assert_eq!(sent("plain"), None);
    assert!(
        root.elements
            .contains_key(&v.id_of(doc.resolve_path("ul").unwrap()).unwrap())
    );
}

#[test]
fn the_one_input_in_an_answer_takes_its_label() {
    let doc = load(
        r#"<p><answer name="ans"><label>Simplify <m>\frac{-8}{-16}</m></label><mathInput name="mi" /><award>1/2</award></answer></p>
<p><answer name="two"><label>Both</label><mathInput name="m1" /><mathInput name="m2" /><award>$m1 + $m2 = 2</award></answer></p>
<p><answer name="own"><label>A</label><mathInput name="mo"><label>B</label></mathInput><award>1</award></answer></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let label = |name: &str| props(element(&root, &v, &doc, name))["label"].clone();
    assert_eq!(label("mi"), Value::from("Simplify \\(\\frac{-8}{-16}\\)"));
    assert_eq!(
        props(element(&root, &v, &doc, "mi"))["labelHasLatex"],
        Value::from(true)
    );
    assert_eq!(label("m1"), Value::from(""), "one of two inputs");
    assert_eq!(label("mo"), Value::from("B"), "its own");
}

/// A matching's premises and responses as its own children, in the order
/// shown, each named by its slot (#3349): a slot's child, text and
/// matches are the item's shown there, so the order written is not told.
#[test]
fn a_matching_sends_its_premises_and_responses_by_their_slots_shown() {
    fn text_of(root: &Tree, id: u32) -> String {
        match &root.elements[&id] {
            Element::Component { children, .. } => children
                .iter()
                .filter_map(|c| match c {
                    Child::Text(t) => Some(t.as_str()),
                    Child::Element(_) => None,
                })
                .collect(),
            Element::Error { .. } => panic!("an error box"),
        }
    }
    let ints = |v: &Value| -> Vec<i64> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_i64().unwrap())
            .collect()
    };
    let strings = |v: &Value| -> Vec<String> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect()
    };

    // As written: the label is a prop, a `<match>` no element, and a
    // response in none a distractor.
    let mut doc = load(
        r#"<matching name="m" shuffleOrder="false"><label>L</label>
          <match><premise>A</premise><response>1</response></match>
          <match><premise>B</premise><response>2</response></match>
          <response>3</response></matching>"#,
    )
    .unwrap();
    let m = doc.resolve_path("m").unwrap();
    doc.act(m, "setMatch", &[1.0, 2.0]);
    let (v, root) = view(&doc, DisplayFlags::default());
    let e = element(&root, &v, &doc, "m");
    let p = props(e);
    assert_eq!(p["label"], "L");
    assert_eq!(ints(&p["premiseSlotChildIndices"]), [0, 1]);
    assert_eq!(ints(&p["responseSlotChildIndices"]), [2, 3, 4]);
    assert_eq!(ints(&p["activePremiseSlots"]), [1, 2]);
    assert_eq!(ints(&p["activeResponseSlots"]), [1, 2, 3]);
    assert_eq!(strings(&p["premiseSlotTexts"]), ["A", "B"]);
    assert_eq!(strings(&p["responseSlotTexts"]), ["1", "2", "3"]);
    assert_eq!(p["matchedResponseSlots"], serde_json::json!([[2], []]));
    assert_eq!(p["premisesLabel"], "Items");
    assert_eq!(p["responsesLabel"], "Matches");
    let Element::Component { children, .. } = e else {
        panic!("an error box")
    };
    let names: Vec<String> = children
        .iter()
        .map(|c| match c {
            Child::Element(x) => match &root.elements[x] {
                Element::Component {
                    component_type: name,
                    ..
                } => name.clone(),
                Element::Error { .. } => "error".into(),
            },
            Child::Text(t) => format!("text {t:?}"),
        })
        .collect();
    assert_eq!(
        names,
        ["premise", "premise", "response", "response", "response"]
    );

    // Shuffled, with a hidden premise: whatever the order drawn, a slot's
    // child shows its text, the hidden one is no active slot and names no
    // child, and a match names the response's slot shown.
    let mut doc = load(
        r#"<matching name="m">
          <match><premise>A</premise><response>1</response></match>
          <match><premise hide>B</premise><response>2</response></match>
          <match><premise>C</premise><response>3</response></match></matching>"#,
    )
    .unwrap();
    let m = doc.resolve_path("m").unwrap();
    doc.act(m, "setMatch", &[1.0, 2.0]);
    let (v, root) = view(&doc, DisplayFlags::default());
    let e = element(&root, &v, &doc, "m");
    let p = props(e);
    let Element::Component { children, .. } = e else {
        panic!("an error box")
    };
    let child_id = |index: i64| match &children[index as usize] {
        Child::Element(x) => *x,
        Child::Text(_) => panic!("a text child"),
    };
    let premise_texts = strings(&p["premiseSlotTexts"]);
    let response_texts = strings(&p["responseSlotTexts"]);
    let premise_indices = ints(&p["premiseSlotChildIndices"]);
    let active = ints(&p["activePremiseSlots"]);
    assert_eq!(children.len(), 5);
    for (slot, &index) in premise_indices.iter().enumerate() {
        if premise_texts[slot] == "B" {
            assert_eq!(index, -1);
            assert!(!active.contains(&(slot as i64 + 1)));
        } else {
            assert_eq!(text_of(&root, child_id(index)), premise_texts[slot]);
            assert!(active.contains(&(slot as i64 + 1)));
        }
    }
    for (slot, &index) in ints(&p["responseSlotChildIndices"]).iter().enumerate() {
        assert_eq!(text_of(&root, child_id(index)), response_texts[slot]);
    }
    let a = premise_texts.iter().position(|t| t == "A").unwrap();
    let matched = &p["matchedResponseSlots"][a];
    assert_eq!(matched.as_array().unwrap().len(), 1);
    let slot = matched[0].as_u64().unwrap() as usize;
    assert_eq!(response_texts[slot - 1], "2");
}

#[test]
fn a_label_written_apart_is_an_element_with_its_style_and_target() {
    let doc = load(
        r#"<p name="p1"><label name="l"> Hi <m>x</m> there </label></p>
<p name="p2"><label name="f" for="$a">Another question</label></p>
<answer name="a" type="text">x</answer>
<p name="p3"><label name="g" for="$c">Pick</label></p>
<choiceInput name="c"><choice>yes</choice><choice>no</choice></choiceInput>
<p><textInput name="t"><label name="own">Name <em>y</em></label></textInput></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let id_of = |name: &str| v.id_of(doc.resolve_path(name).unwrap()).unwrap();
    let children = |name: &str| match element(&root, &v, &doc, name) {
        Element::Component { children, .. } => children.clone(),
        Element::Error { .. } => panic!("an error box"),
    };
    // Each paragraph shows its label as an element, not as its text.
    for (p, l) in [("p1", "l"), ("p2", "f"), ("p3", "g")] {
        let shown: Vec<Option<u32>> = children(p)
            .iter()
            .map(|e| match e {
                Child::Element(e) => Some(*e),
                Child::Text(_) => None,
            })
            .collect();
        assert_eq!(shown, vec![Some(id_of(l))], "{p}");
    }
    let l = element(&root, &v, &doc, "l");
    let Element::Component {
        component_type: name,
        ..
    } = l
    else {
        panic!()
    };
    assert_eq!(name, "label");
    assert_eq!(children("l").first(), Some(&Child::Text("Hi ".into())));
    assert_eq!(children("l").last(), Some(&Child::Text(" there".into())));
    assert!(props(l)["selectedStyle"].is_object());
    assert!(props(l).get("forTargetElementId").is_none());
    // A `<label for>` an answer names the input the answer makes.
    let answer_input = match element(&root, &v, &doc, "a") {
        Element::Component { children, .. } => match &children[0] {
            Child::Element(e) => *e,
            _ => panic!(),
        },
        _ => panic!(),
    };
    let f = props(element(&root, &v, &doc, "f"));
    assert_eq!(f["forTargetElementId"], Value::from(answer_input));
    assert_eq!(f["forTargetIsGroup"], Value::from(false));
    let g = props(element(&root, &v, &doc, "g"));
    assert_eq!(g["forTargetElementId"], Value::from(id_of("c")));
    assert_eq!(g["forTargetIsGroup"], Value::from(true));
    // An input's own label has no style of its own: the input styles it.
    assert!(
        props(element(&root, &v, &doc, "own"))
            .get("selectedStyle")
            .is_none()
    );
}

/// A math value, such as an entry of a `<cumulativeProduct>`, writes its
/// number by the number-display settings it is under, as `DoenetViewer`
/// does: `displayDigits="4"` makes `1.0815` show as `1.082`, and with none
/// written a math's default three digits make it `1.08`, not the float
/// `1.0815000000000001` (#3960).
#[test]
fn a_math_value_is_written_by_its_display_settings() {
    let doc = load(
        r#"<list type="number" name="growth">1.05 1.03 1.08 0.97</list>
<cumulativeProduct name="total" displayDigits="4">$growth</cumulativeProduct>
<cumulativeProduct name="plain">$growth</cumulativeProduct>
<p name="p1">$total</p>
<p name="p2">$plain</p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let latexes = |name: &str| -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![element(&root, &v, &doc, name)];
        while let Some(e) = stack.pop() {
            let Element::Component {
                properties: data_props,
                children,
                ..
            } = e
            else {
                continue;
            };
            if let Some(Value::String(l)) = data_props.get("latex") {
                out.push(l.clone());
            }
            for c in children.iter().rev() {
                if let Child::Element(ch) = c {
                    stack.push(&root.elements[ch]);
                }
            }
        }
        out
    };
    assert_eq!(latexes("p1"), ["1.05", "1.082", "1.168", "1.133"]);
    assert_eq!(latexes("p2"), ["1.05", "1.08", "1.17", "1.13"]);
}

/// A label written in a graph, labeling nothing, is drawn there as a text
/// is: its text, math in it as `\(…\)`, at its anchor, where it sits
/// against it, and hidden while `hide` holds (the benchmark's unit circle).
#[test]
fn a_label_in_a_graph_is_drawn_at_its_anchor() {
    let doc = load(
        r#"<booleanInput name="h"/>
           <graph><label name="L" fixLocation anchor="(1.07,0.55)" positionFromAnchor="left"><m>\pi</m></label>
           <label name="M" anchor="(1,2)" hide="$h">b</label></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let l = props(element(&root, &v, &doc, "L"));
    assert_eq!(l["value"], Value::String("\\(\\pi\\)".into()));
    assert_eq!(l["hasLatex"], Value::Bool(true));
    assert_eq!(l["numericalAnchor"], serde_json::json!([1.07, 0.55]));
    assert_eq!(l["positionFromAnchor"], Value::String("left".into()));
    assert!(shown(&root).iter().filter(|n| *n == "label").count() == 2);
    let mut doc = doc;
    let cell = doc.cell("h", "value").unwrap();
    doc.request(&[Request { cell, value: 1.0 }]);
    let (_, root) = view(&doc, DisplayFlags::default());
    assert!(shown(&root).iter().filter(|n| *n == "label").count() == 1);
}

/// What the benchmark documents write on graphical objects and inputs is
/// read and sent: a circle not draggable, a point that hides its
/// coordinates while dragged, a polyline through a repeat's points not
/// draggable, and a math input's least width.
#[test]
fn drag_settings_and_a_least_width_are_sent() {
    let doc = load(
        r#"<graph><circle name="c" center="(0,0)" radius="1" draggable="false"/>
           <point name="P" showCoordsWhenDragging="false">(1,2)</point>
           <repeatForSequence name="S" length="3" valueName="x" indexName="i"><point>($i,$x)</point></repeatForSequence>
           <polyline name="pl" vertices="$S" draggable="false"/></graph>
           <mathInput name="mi" minWidth="2in"/><mathInput name="m0"/>"#,
    )
    .unwrap();
    let unsupported = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-"))
        .count();
    assert_eq!(unsupported, 0);
    assert_eq!(doc.value("pl", "draggable"), Some(0.0));
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &v, &doc, "c"))["draggable"],
        Value::Bool(false)
    );
    assert_eq!(
        props(element(&root, &v, &doc, "P"))["showCoordsWhenDragging"],
        Value::Bool(false)
    );
    assert_eq!(
        props(element(&root, &v, &doc, "mi"))["minWidth"],
        serde_json::json!(192.0)
    );
    assert_eq!(
        props(element(&root, &v, &doc, "m0"))["minWidth"],
        serde_json::json!(50.0)
    );
}

/// A math input's `minWidth` goes to its editor as a number of pixels, 50
/// where none is written (mathInput.min-width).
#[test]
fn a_math_inputs_min_width_is_sent() {
    let doc = load(r#"<p><mathInput name="a" minWidth="15"/><mathInput name="b"/></p>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let (view, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &view, &doc, "a"))["minWidth"], 15.0);
    assert_eq!(props(element(&root, &view, &doc, "b"))["minWidth"], 50.0);
}

/// A math input's `showPreview` is its own written flag, else its
/// parent's, an answer's, else false (CORE-REQUESTS row 36).
#[test]
fn a_math_inputs_show_preview_is_its_own_else_its_answers() {
    let doc = load(
        r#"<p><mathInput name="a" showPreview/><mathInput name="b"/></p>
           <answer showPreview><mathInput name="c"/>x</answer>
           <answer showPreview><mathInput name="d" showPreview="false"/>x</answer>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let (view, root) = view(&doc, DisplayFlags::default());
    let preview = |name: &str| props(element(&root, &view, &doc, name))["showPreview"].clone();
    assert_eq!(preview("a"), true);
    assert_eq!(preview("b"), false);
    assert_eq!(preview("c"), true);
    assert_eq!(preview("d"), false);
}

/// The names a math input's editor shows as functions: the defaults with
/// `removedFunctionNames` taken out and `additionalFunctionNames` added,
/// `resetFunctionNames` alone when written, and the defaults where none is
/// written, without `lim` and the others no math reads as a function
/// (CORE-REQUESTS row 38, #5945).
#[test]
fn a_math_inputs_function_names_are_sent() {
    let doc = load(
        r#"<p><mathInput name="a" additionalFunctionNames="erf g" removedFunctionNames="sin"/>
           <mathInput name="b" resetFunctionNames="erf sin erf"/><mathInput name="c"/></p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let names = |name: &str| {
        props(element(&root, &view, &doc, name))
            .get("effectiveFunctionNames")
            .cloned()
    };
    let a = names("a").unwrap();
    let a: Vec<&str> = a
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(a.contains(&"erf") && a.contains(&"cos") && !a.contains(&"sin") && !a.contains(&"g"));
    assert_eq!(names("b"), Some(serde_json::json!(["erf", "sin"])));
    let c = names("c").unwrap();
    let has = |n: &str| c.as_array().unwrap().iter().any(|v| v == n);
    assert!(has("sin") && has("max") && has("nPr") && !has("lim") && !has("Pr"));
}

/// A choice its `hide` hides is sent hidden among its input's choices, in
/// the order they are shown (CORE-REQUESTS row 15).
#[test]
fn a_hidden_choice_is_sent_hidden() {
    let doc = load(
        r#"<choiceInput name="ci"><choice>a</choice><choice hide>b</choice><choice hide="false">c</choice></choiceInput>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let (view, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &view, &doc, "ci"))["choicesHidden"],
        serde_json::json!([false, true, false])
    );
}

/// A copy of a label that holds markup (`$ti.label`) is drawn as a label
/// with the label's children, its markup kept (CORE-REQUESTS row 118).
#[test]
fn a_copy_of_a_label_keeps_its_markup() {
    let doc = load(
        r#"<textInput name="ti"><label>T <delete>A</delete></label></textInput><p name="pCopy">$ti.label</p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let Element::Component { children, .. } = element(&root, &view, &doc, "pCopy") else {
        panic!("pCopy is drawn");
    };
    let Child::Element(copy) = &children[0] else {
        panic!("pCopy holds an element");
    };
    let Element::Component {
        component_type: name,
        children,
        ..
    } = &root.elements[copy]
    else {
        panic!("the copy is drawn");
    };
    assert_eq!(name, "label");
    assert!(children.iter().any(|k| matches!(k, Child::Element(e)
        if matches!(&root.elements[e], Element::Component { component_type: name, .. } if name == "delete"))));
}

/// A bare `$ci.selectedValue` before a choice is sent as the blank, flagged
/// as one; an extend of it is a text of the same blank (REFERENCES-1.1's
/// exception, CORE-REQUESTS row 141; #3722).
#[test]
fn a_bare_selected_value_before_a_choice_is_the_blank() {
    let mut doc = load(
        r#"<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p name="p">C $ci.selectedValue D</p><p name="q"><text extend="$ci.selectedValue"/></p>"#,
    )
    .unwrap();
    let text_in = |doc: &Document, name: &str| {
        let (view, root) = view(doc, DisplayFlags::default());
        let Element::Component { children, .. } = element(&root, &view, doc, name) else {
            panic!("{name} is drawn");
        };
        let id = children
            .iter()
            .find_map(|k| match k {
                Child::Element(e) => Some(*e),
                Child::Text(_) => None,
            })
            .unwrap();
        props(&root.elements[&id]).clone()
    };
    // The blank is flagged, to be drawn as one; an extend's is its text.
    let p = text_in(&doc, "p");
    assert_eq!(p["value"], "＿");
    assert_eq!(p["blank"], true);
    let q = text_in(&doc, "q");
    assert_eq!(q["value"], "＿");
    assert!(!q.contains_key("blank"));
    // Once a choice is made the flag is sent false, since an update merges props.
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[2.0]);
    let p = text_in(&doc, "p");
    assert_eq!(p["value"], "b");
    assert_eq!(p["blank"], false);
}

/// A bare `$a` of an answer not yet submitted is sent as the blank,
/// flagged as one, and once submitted the flag is sent false; a `$t` of
/// an empty text input stays empty, with no flag (CORE-REQUESTS row 201).
#[test]
fn a_bare_reference_to_an_unsubmitted_answer_is_the_blank() {
    let mut doc = load(
        r#"<p><answer name="a" type="text"><award>x</award></answer></p><p name="p">$a</p><textInput name="t"/><p name="q">$t</p>"#,
    )
    .unwrap();
    let text_in = |doc: &Document, name: &str| {
        let (view, root) = view(doc, DisplayFlags::default());
        let Element::Component { children, .. } = element(&root, &view, doc, name) else {
            panic!("{name} is drawn");
        };
        let id = children
            .iter()
            .find_map(|k| match k {
                Child::Element(e) => Some(*e),
                Child::Text(_) => None,
            })
            .unwrap();
        props(&root.elements[&id]).clone()
    };
    let p = text_in(&doc, "p");
    assert_eq!(p["value"], "＿");
    assert_eq!(p["blank"], true);
    let q = text_in(&doc, "q");
    assert_eq!(q["value"], "");
    assert!(!q.contains_key("blank"));
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    let p = text_in(&doc, "p");
    assert_eq!(p["blank"], false);
}

/// `inline` on an answer of choices draws the choice input it makes
/// inline, as a dropdown, as written on a `<choiceInput>`.
#[test]
fn an_inline_choice_answer_draws_its_choice_input_inline() {
    for (src, inline) in [
        (
            r#"<answer inline><choice>x</choice><choice credit="1">y</choice></answer>"#,
            true,
        ),
        (
            r#"<answer><choice>x</choice><choice credit="1">y</choice></answer>"#,
            false,
        ),
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| !d.code.starts_with("cells")),
            "{:?}",
            doc.diagnostics()
        );
        let (_, root) = view(&doc, DisplayFlags::default());
        let json = serde_json::to_value(&root).unwrap();
        let found = serde_json::to_string(&json).unwrap();
        assert!(
            found.contains(&format!("\"inline\":{inline}")),
            "{src}: {found}"
        );
    }
}

/// An answer's button label where the host hides correctness
/// (answer.submit-label): `Submit Response` with none written, and a
/// written one, in either spelling, either way.
#[test]
fn an_answer_sends_its_label_without_correctness() {
    let doc = load(
        r#"<answer name="a1">x</answer>
<answer name="a2" submitLabel="Hit it!">x</answer>
<answer name="a3" submitLabelNoCorrectness="Guess">x</answer>
<answer name="a4" showCorrectness="false">x</answer>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name))[p].clone();
    assert_eq!(prop("a1", "submitLabel"), "Check Work");
    assert_eq!(prop("a1", "submitLabelNoCorrectness"), "Submit Response");
    assert_eq!(prop("a2", "submitLabel"), "Hit it!");
    assert_eq!(prop("a2", "submitLabelNoCorrectness"), "Hit it!");
    assert_eq!(prop("a3", "submitLabel"), "Guess");
    assert_eq!(prop("a3", "submitLabelNoCorrectness"), "Guess");
    assert_eq!(prop("a4", "submitLabel"), "Submit Response");
    assert_eq!(prop("a4", "submitLabelNoCorrectness"), "Submit Response");
}

/// A matching draws its own Check Work button (#3349), as the current
/// core's `Matching` sends it: unless a section's check work submits it,
/// with its labels and size as written.
#[test]
fn a_matching_sends_its_check_work_button() {
    let doc = load(
        r#"<matching name="m"><match><premise>A</premise><response>1</response></match></matching>
<matching name="n" submitLabel="Go" forceFullCheckWorkButton><match><premise>A</premise><response>1</response></match></matching>
<section sectionWideCheckWork><matching name="s"><match><premise>A</premise><response>1</response></match></matching></section>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str, p: &str| props(element(&root, &view, &doc, name))[p].clone();
    assert_eq!(prop("m", "showCheckWork"), true);
    assert_eq!(prop("m", "submitLabel"), "Check Work");
    assert_eq!(prop("m", "submitLabelNoCorrectness"), "Submit Response");
    assert_eq!(prop("m", "forceFullCheckWorkButton"), false);
    assert_eq!(prop("n", "submitLabel"), "Go");
    assert_eq!(prop("n", "forceFullCheckWorkButton"), true);
    assert_eq!(prop("n", "forceSmallCheckWorkButton"), false);
    assert_eq!(prop("s", "showCheckWork"), false);
}

/// An input written in an `<m>` is drawn over a slot of the expression, as
/// `DoenetViewer` draws it: the `<m>` sends a `latexTemplate` with
/// `\doenetInputSlot{id}` where each input is, its `embeddedInputs` (those
/// ids, in order) and the inputs as its only children. A reference to an
/// input is its value, no slot; an `<m>` with no input sends neither and
/// no children. `latex` stays the expression with a blank in each empty
/// input (#3960).
#[test]
fn an_input_in_an_m_is_drawn_over_a_slot_of_its_expression() {
    let doc = load(
        r#"<p><m name="a">x = <mathInput name="mi" /> + <textInput name="ti" prefill="y" /></m></p>
<p><m name="r">x = $mi</m></p>
<p><m name="c">y = <choiceInput name="ci" inline><choice>1</choice><choice>2</choice></choiceInput></m></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let id = |n: &str| v.id_of(doc.resolve_path(n).unwrap()).unwrap();
    let children = |n: &str| -> Vec<u32> {
        match element(&root, &v, &doc, n) {
            Element::Component { children, .. } => children
                .iter()
                .map(|c| match c {
                    Child::Element(e) => *e,
                    Child::Text(t) => panic!("{n} sends the text {t:?}"),
                })
                .collect(),
            Element::Error { .. } => panic!("an error box"),
        }
    };
    let a = props(element(&root, &v, &doc, "a"));
    let (mi, ti) = (id("mi"), id("ti"));
    assert_eq!(
        a["latexTemplate"],
        Value::from(format!(
            "x = \\doenetInputSlot{{{mi}}} + \\doenetInputSlot{{{ti}}}"
        ))
    );
    assert_eq!(a["embeddedInputs"], serde_json::json!([mi, ti]));
    assert_eq!(
        a["latex"],
        Value::from("x = \\underline{\\hspace{2em}} + y")
    );
    assert_eq!(children("a"), [mi, ti]);

    let r = props(element(&root, &v, &doc, "r"));
    assert!(!r.contains_key("latexTemplate"), "a reference is no slot");
    assert!(!r.contains_key("embeddedInputs"));
    assert_eq!(children("r"), Vec::<u32>::new());

    let c = props(element(&root, &v, &doc, "c"));
    let ci = id("ci");
    assert_eq!(
        c["latexTemplate"],
        Value::from(format!("y = \\doenetInputSlot{{{ci}}}"))
    );
    assert_eq!(children("c"), [ci]);
}

/// An input written in a display is drawn over a slot of it, as in an
/// `<m>` (#3960): an `<me>` sends a `latexTemplate` and its inputs as its
/// only children; an `<md>` sends one template of its rows, tagged as its
/// `latex` is, and the rows that hold an input as its children, each with
/// its inputs alone and `typesetByParent`. A display with no input sends
/// neither, and no children.
#[test]
fn an_input_in_a_display_is_drawn_over_a_slot_of_it() {
    let doc = load(
        r#"<me name="e">x = <mathInput name="a" /></me>
<md name="d"><mrow name="r1">x = <mathInput name="b" /></mrow><mrow name="r2">y = 2</mrow></md>
<md name="plain"><mrow>z = 1</mrow></md>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let id = |n: &str| v.id_of(doc.resolve_path(n).unwrap()).unwrap();
    let children = |n: &str| -> Vec<u32> {
        match element(&root, &v, &doc, n) {
            Element::Component { children, .. } => children
                .iter()
                .map(|c| match c {
                    Child::Element(e) => *e,
                    Child::Text(t) => panic!("{n} sends the text {t:?}"),
                })
                .collect(),
            Element::Error { .. } => panic!("an error box"),
        }
    };
    let (a, b) = (id("a"), id("b"));
    let e = props(element(&root, &v, &doc, "e"));
    assert_eq!(
        e["latexTemplate"],
        Value::from(format!("x = \\doenetInputSlot{{{a}}}"))
    );
    assert_eq!(e["embeddedInputs"], serde_json::json!([a]));
    assert_eq!(children("e"), [a]);

    let d = props(element(&root, &v, &doc, "d"));
    assert_eq!(
        d["latexTemplate"],
        Value::from(format!(
            "\\notag x = \\doenetInputSlot{{{b}}}\\\\\\notag y = 2"
        ))
    );
    assert_eq!(d["embeddedInputs"], serde_json::json!([b]));
    assert_eq!(children("d"), [id("r1")]);
    assert_eq!(
        props(element(&root, &v, &doc, "r1"))["typesetByParent"],
        Value::Bool(true)
    );
    assert_eq!(children("r1"), [b]);

    let plain = props(element(&root, &v, &doc, "plain"));
    assert!(!plain.contains_key("latexTemplate"));
    assert_eq!(children("plain"), Vec::<u32>::new());

    // An answer written in a display adds nothing to it, its input's blank
    // included, as in the current core.
    let doc =
        load(r#"<me name="q">x = <answer><mathInput /><award>1</award></answer></me>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let q = props(element(&root, &v, &doc, "q"));
    assert_eq!(q["latex"], Value::from("x ="));
    assert!(!q.contains_key("latexTemplate"));
}

#[test]
fn an_input_labelled_by_its_answer_names_the_answers_label_element() {
    let doc = load(
        r#"<p><answer name="a1"><label name="l1">Why <em>so</em>?</label><textInput name="t1" /><award><when>$t1 = "x"</when></award></answer></p>
<p><answer name="a2" type="text"><label name="l2">Say hi:</label>hi</answer></p>
<p><answer name="a3"><label name="l3">Own</label><mathInput name="m3" label="mine" /><award>1</award></answer></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let id_of = |name: &str| Value::from(v.id_of(doc.resolve_path(name).unwrap()).unwrap());
    let sent = |name: &str| {
        props(element(&root, &v, &doc, name))
            .get("labelElementId")
            .cloned()
    };
    assert_eq!(sent("t1"), Some(id_of("l1")), "the one input written in it");
    let made = match element(&root, &v, &doc, "a2") {
        Element::Component { children, .. } => match &children[0] {
            Child::Element(e) => *e,
            _ => panic!(),
        },
        _ => panic!(),
    };
    let made = props(&root.elements[&made]).get("labelElementId").cloned();
    assert_eq!(made, Some(id_of("l2")), "the input it makes");
    assert_eq!(sent("m3"), None, "a label attribute of its own");
}

/// A `<label for>` in a group, such as a shown `<conditionalContent>`, is
/// written where the group stands, so it names its input there too (#2927).
#[test]
fn a_label_for_in_a_conditional_content_names_its_input() {
    let doc = load(
        r#"<booleanInput name="show" prefill="true"/>
<conditionalContent condition="$show"><label name="l" for="$mi">Dynamic</label></conditionalContent>
<p><mathInput name="mi"/></p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let label = root
        .elements
        .values()
        .find(|e| matches!(e, Element::Component { component_type: name, .. } if name == "label"))
        .expect("the label is drawn");
    assert_eq!(
        props(label).get("forTargetElementId"),
        Some(&element_id(&root, &view, &doc, "mi").into())
    );
}

#[test]
fn a_matrix_input_shows_its_size_controls_unless_written_false() {
    let doc = load(
        r#"<p><matrixInput name="a" /><matrixInput name="b" showSizeControls="false" /><matrixInput name="c" showSizeControls /></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let shown = |name: &str| props(element(&root, &v, &doc, name))["showSizeControls"].clone();
    assert_eq!(shown("a"), Value::from(true));
    assert_eq!(shown("b"), Value::from(false));
    assert_eq!(shown("c"), Value::from(true));
}

#[test]
fn a_matrix_inputs_boxes_are_named_by_their_row_and_column() {
    let doc = load(r#"<p><matrixInput name="m" numRows="2" numColumns="3" /></p>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let rows: Vec<u32> = match element(&root, &v, &doc, "m") {
        Element::Component { children, .. } => children
            .iter()
            .filter_map(|e| match e {
                Child::Element(e) => Some(*e),
                Child::Text(_) => None,
            })
            .collect(),
        Element::Error { .. } => panic!(),
    };
    let mut names = Vec::new();
    for row in rows {
        let Element::Component { children, .. } = &root.elements[&row] else {
            panic!()
        };
        for b in children {
            if let Child::Element(b) = b {
                names.push(props(&root.elements[b])["shortDescription"].clone());
            }
        }
    }
    let want: Vec<Value> = [
        "row 1, column 1",
        "row 1, column 2",
        "row 1, column 3",
        "row 2, column 1",
        "row 2, column 2",
        "row 2, column 3",
    ]
    .into_iter()
    .map(Value::from)
    .collect();
    assert_eq!(names, want);
}

/// An input written in a cell beside other content is drawn there, with no
/// error: the cell's content is then no math (REFERENCES-1.11; the
/// benchmark's hardware-assignment-2).
#[test]
fn an_input_in_a_cell_beside_math_is_drawn() {
    let doc = load(
        r#"<tabular><row><cell name="c"><mathInput name="q"/><m>\div 2</m></cell></row>
           <row><cell>
             <mathInput name="w"/>
           </cell></row></tabular>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().all(|d| d.code != "doenet-e0100"),
        "{:?}",
        doc.diagnostics()
    );
    let (_, root) = view(&doc, DisplayFlags::default());
    assert!(shown(&root).contains(&"mathInput".to_string()));
}

/// A definition's value written as a reference to a `<text>` of literal
/// text, the one element of its name, is that text, known at load
/// (styleDefinition.reference).
#[test]
fn a_style_value_from_a_literal_text_is_its_text() {
    let doc = load(
        r#"<setup><text name="c">green</text><styleDefinition styleNumber="7" textColor="$c" /></setup>
<p><text name="t7" styleNumber="7">styled</text></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
    let (view, root) = view(&doc, DisplayFlags::default());
    let s = props(element(&root, &view, &doc, "t7"))["selectedStyle"].clone();
    assert_eq!(s["textColor"], "green");
}

#[test]
fn an_element_names_the_dast_node_it_was_built_from() {
    // An attribute nothing reads gives a diagnostic on the element's node.
    let doc = load(
        r#"<p name="p" bogusP="1">one <math name="m" bogusM="1">x</math></p>
<p><answer name="a"><label>A</label>x</answer></p>"#,
    )
    .unwrap();
    let node_of = |attr: &str| {
        doc.diagnostics()
            .iter()
            .find(|d| d.message.contains(attr))
            .and_then(|d| serde_json::to_value(d.node).ok())
            .unwrap_or_else(|| panic!("no diagnostic for {attr}"))
    };
    let (v, root) = view(&doc, DisplayFlags::default());
    let node = |e: &Element| match e {
        Element::Component { node, .. } | Element::Error { node, .. } => *node,
    };
    let p = node(element(&root, &v, &doc, "p"));
    let m = node(element(&root, &v, &doc, "m"));
    assert!(p.is_some() && m.is_some() && p != m);
    assert_eq!(Value::from(p.unwrap()), node_of("bogusP"));
    assert_eq!(Value::from(m.unwrap()), node_of("bogusM"));
    // The input the answer makes is built from no node of its own.
    let made = match element(&root, &v, &doc, "a") {
        Element::Component { children, .. } => children
            .iter()
            .find_map(|c| match c {
                Child::Element(e) => Some(*e),
                Child::Text(_) => None,
            })
            .unwrap(),
        Element::Error { .. } => panic!(),
    };
    assert_eq!(node(&root.elements[&made]), None);
}

/// A `<label forObject>` written in a graph is the object's label, drawn
/// with it, not on its own (CORE-REQUESTS row 4).
#[test]
fn a_label_for_an_object_is_its_label() {
    let doc = load(
        r#"<graph><point name="A">(1,2)</point><label forObject="$A">the <m>A</m></label></graph>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells")),
        "{:?}",
        doc.diagnostics()
    );
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &v, &doc, "A"))["labelForGraph"],
        Value::String("the \\(A\\)".into())
    );
    assert!(
        !shown(&root).iter().any(|n| n == "label"),
        "{:?}",
        shown(&root)
    );
}

/// An answer draws no check-work button when the document submits by
/// itself (`autoSubmit`), as the current core's `suppressCheckWork`: its
/// `showCheckWork` is false, and true otherwise.
#[test]
fn an_answer_draws_no_check_work_button_under_auto_submit() {
    let mut doc = load(r#"<answer name="x">x</answer>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let x = element(&root, &v, &doc, "x");
    assert_eq!(props(x)["showCheckWork"], Value::from(true));
    doc.set_auto_submit(true);
    let (v, root) = view(&doc, DisplayFlags::default());
    let x = element(&root, &v, &doc, "x");
    assert_eq!(props(x)["showCheckWork"], Value::from(false));
}

/// A matrix's named row or column shown in text is its entries,
/// comma-separated, as a `<mathList>`'s are, and as DoenetViewer draws a
/// `$col3` (`0, 0, 1`); the matrix itself is unchanged.
#[test]
fn a_matrix_row_or_column_in_text_is_its_entries() {
    let doc = load(
        r#"<matrix name="I3"><column>1 0 0</column><column>0 1 0</column><column name="col3">0 0 1</column></matrix>
<matrix name="B"><row name="r1">1 2</row><row>3 4</row></matrix>
<p name="pc">$col3</p><p name="pr">$r1</p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let of = |name: &str| markup(&root, element_id(&root, &v, &doc, name));
    for p in ["pc", "pr"] {
        let shown = of(p);
        assert!(!shown.contains("matrix"), "{p}: {shown}");
        assert!(shown.contains("<math"), "{p}: {shown}");
    }
    assert_eq!(of("pc").matches(", ").count(), 2, "{}", of("pc"));
    assert_eq!(of("pr").matches(", ").count(), 1, "{}", of("pr"));
    let Element::Component {
        component_type: name,
        ..
    } = element(&root, &v, &doc, "I3")
    else {
        panic!("the matrix");
    };
    assert_eq!(name, "math");
}

/// A card's or a premise's slot text reads an `<m>` in it as the math it
/// writes, not its LaTeX, as the current core's `<m>` text (CORE-REQUESTS
/// row 133).
#[test]
fn a_slot_text_reads_an_m_as_its_math() {
    let doc = load(
        r#"<cardSort name="s" shuffleOrder="false"><card><m>x^2+2x+1</m></card><card>is <m>(x+1)^2</m></card></cardSort>
        <matching name="m" shuffleOrder="false"><match><premise><m>x^2</m></premise><response>a</response></match></matching>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let s = props(element(&root, &v, &doc, "s"));
    assert_eq!(
        s["premiseSlotTexts"],
        serde_json::json!(["x² + 2 x + 1", "is (x + 1)²"])
    );
    let m = props(element(&root, &v, &doc, "m"));
    assert_eq!(m["premiseSlotTexts"], serde_json::json!(["x²"]));
}

/// A matching item's text has its white space collapsed to single spaces
/// and trimmed, as the current core's `clean` (`B: a dog`).
#[test]
fn a_matching_items_text_collapses_its_white_space() {
    let doc = load(
        r#"<matching name="m" shuffleOrder="false"><match><premise>  big
   cat </premise><response>  a   dog  </response></match></matching>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = props(element(&root, &v, &doc, "m"));
    assert_eq!(p["premiseSlotTexts"], serde_json::json!(["big cat"]));
    assert_eq!(p["responseSlotTexts"], serde_json::json!(["a dog"]));
}

/// A matching with `showItemFeedback` sends the places shown of the
/// premises to check again just after a submission, as the core computes
/// them (#3349); none before one.
#[test]
fn a_matching_sends_its_item_feedback() {
    let mut doc = load(
        r#"<matching name="m" shuffleOrder="false" showItemFeedback><match><premise>A</premise><response>1</response></match><match><premise>B</premise><response>2</response></match></matching>"#,
    )
    .unwrap();
    let m = doc.resolve_path("m").unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = props(element(&root, &v, &doc, "m"));
    assert_eq!(p["itemFeedback"], serde_json::json!([]));
    assert_eq!(p["numItemFeedback"], 0);
    // A matched to 2 (wrong), B to 2 (right), then submitted.
    doc.act(m, "setMatch", &[1.0, 2.0]);
    doc.act(m, "setMatch", &[2.0, 2.0]);
    doc.act(m, "submitAnswer", &[]);
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = props(element(&root, &v, &doc, "m"));
    assert_eq!(p["itemFeedback"], serde_json::json!([1]));
    assert_eq!(p["numItemFeedback"], 1);
}

/// A reference to a component an action waits on a click of is a click
/// target too, and a click on it is a click on what it refers to
/// (CORE-REQUESTS 40), whatever type it is.
#[test]
fn a_reference_to_a_clicked_component_is_a_click_target() {
    let mut doc = load(
        r#"<setup><text name="t">copied</text><number name="n">3</number></setup><p name="p">$t $n</p><number name="k">0</number><updateValue target="$k" newValue="$k+1" triggerWhenObjectsClicked="$t" hide /><updateValue target="$k" newValue="$k+10" triggerWhenObjectsClicked="$n" hide />"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let copies: Vec<(String, bool, cells_core::CompIdx)> =
        match &root.elements[&element_id(&root, &v, &doc, "p")] {
            Element::Component { children, .. } => children
                .iter()
                .filter_map(|c| match c {
                    Child::Element(e) => Some(*e),
                    Child::Text(_) => None,
                })
                .map(|id| match &root.elements[&id] {
                    Element::Component {
                        component_type: name,
                        properties: data_props,
                        ..
                    } => (
                        name.clone(),
                        data_props["clickTarget"] == true,
                        v.component_of(id).unwrap(),
                    ),
                    Element::Error { .. } => panic!("an error box"),
                })
                .collect(),
            Element::Error { .. } => panic!("an error box"),
        };
    let names: Vec<(&str, bool)> = copies.iter().map(|(n, t, _)| (n.as_str(), *t)).collect();
    assert_eq!(names, [("text", true), ("number", true)]);
    doc.act(copies[0].2, "textClicked", &[]);
    doc.act(copies[1].2, "numberClicked", &[]);
    assert_eq!(doc.value("k", "value"), Some(11.0));
}

/// A graph sends whether it is decorative, false unless written
/// (CORE-REQUESTS 45), and a graph's or an image's short description
/// written across lines is sent trimmed, as the current core sends it
/// (CORE-REQUESTS 46).
#[test]
fn a_graph_says_if_it_is_decorative_and_a_description_is_trimmed() {
    let doc = load(
        "<graph name=\"g\"><shortDescription>\n   a  graph\n  </shortDescription><point>(1,2)</point></graph><graph name=\"d\" decorative><point>(1,2)</point></graph><image name=\"i\" source=\"a.png\"><shortDescription>\n  an image \n</shortDescription></image>",
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let g = props(element(&root, &v, &doc, "g"));
    assert_eq!(g["shortDescription"], "a  graph");
    assert_eq!(g["decorative"], false);
    assert_eq!(props(element(&root, &v, &doc, "d"))["decorative"], true);
    assert_eq!(
        props(element(&root, &v, &doc, "i"))["shortDescription"],
        "an image"
    );
}

/// What an extend or a copy of a graph makes is its own, and a reference
/// written in either is what it names (ACTIONS-1.1, #5999).
#[test]
fn a_click_in_an_extend_of_a_graph_is_its_own() {
    for (graphs, clicked) in [
        (
            r#"<graph name="g"><point name="t">(1,2)</point></graph><graph name="h" extend="$g"/>"#,
            "t",
        ),
        (
            r#"<graph name="g"><point name="t">(1,2)</point></graph><graph name="h" copy="$g"/>"#,
            "t",
        ),
        (
            r#"<graph><point name="t">(1,2)</point></graph><graph name="g"/><graph name="h" extend="$g">$t</graph>"#,
            "t ref",
        ),
        (
            r#"<graph><point name="t">(1,2)</point></graph><graph name="g"/><graph name="h" copy="$g">$t</graph>"#,
            "t ref",
        ),
        (
            r#"<graph><point name="t">(1,2)</point></graph><graph name="g">$t</graph><graph name="h" extend="$g"/>"#,
            "t ref",
        ),
        (
            r#"<graph><point name="t">(1,2)</point></graph><graph name="g">$t</graph><graph name="h" extend="$g">$t</graph>"#,
            "t ref ref",
        ),
        (
            r#"<graph><point name="t">(1,2)</point></graph><graph name="g"/><graph name="h" extend="$g">$t</graph><graph extend="$h"/>"#,
            "t ref",
        ),
        (
            r#"<graph name="g"><point name="t">(1,2)</point></graph><group name="k">$g</group>"#,
            "t ref",
        ),
        (
            r#"<group name="g"><graph><point name="t">(1,2)</point></graph></group><group extend="$g"/>"#,
            "t",
        ),
        (
            r#"<graph><point name="t">(1,2)</point></graph><graph name="h"><repeat for="1 2">$t</repeat></graph>"#,
            "t ref ref",
        ),
    ] {
        let doc = load(&format!(
            r#"{graphs}<number name="n">0</number><updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t"/>"#
        ))
        .unwrap();
        let t = doc.resolve_path("t").unwrap();
        let got: Vec<&str> = (0..doc.n_components())
            .map(cells_core::CompIdx::from_index)
            .filter(|&c| doc.component_type(c).tag() == "point" && doc.click_target(c))
            .map(|c| if c == t { "t" } else { "ref" })
            .collect();
        assert_eq!(got.join(" "), clicked, "{graphs}");
    }
}

/// An extend is a component of its own: a click on it is no click on its
/// source (REFERENCES-2.3), and it is no click target for an action that
/// waits on its source.
#[test]
fn a_click_on_an_extend_is_its_own() {
    let mut doc = load(
        r#"<graph><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph><number name="n">0</number><updateValue target="$n" newValue="$n+1" type="number" triggerWhenObjectsClicked="$P"/>"#,
    )
    .unwrap();
    let (p, q) = (
        doc.resolve_path("P").unwrap(),
        doc.resolve_path("Q").unwrap(),
    );
    assert!(doc.click_target(p) && !doc.click_target(q));
    doc.act(q, "pointClicked", &[]);
    assert_eq!(doc.value("n", "value"), Some(0.0));
    doc.act(p, "pointClicked", &[]);
    assert_eq!(doc.value("n", "value"), Some(1.0));
}

/// A point's coordinates in its own label (`$p.coords`) are sent as math,
/// as the current core's label typesets them, not as text.
#[test]
fn a_point_in_a_label_is_sent_as_its_coordinates_latex() {
    let doc = load(
        r#"<graph><point name="p"><constrainToGrid xOffset="0.5" yOffset="0.5"/><label>$p.coords</label></point></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = props(element(&root, &v, &doc, "p"));
    assert_eq!(
        p["labelForGraph"],
        Value::String("\\(\\left( 0.5, 0.5 \\right)\\)".into())
    );
    assert_eq!(p["labelHasLatex"], Value::Bool(true));
}

/// It was refused for a list a repeat gives entries to, whether or not its
/// length can change, and drew nothing, without a word, for an entry whose
/// index a value gives (#4697).
#[test]
fn a_legend_label_for_an_entry_of_a_list_is_for_the_point_drawn_there() {
    let live =
        r#"<repeatForSequence length="$n" valueName="v"><point>($v,1)</point></repeatForSequence>"#;
    let fixed = r#"<repeat for="1 2" valueName="v"><point>($v,1)</point></repeat>"#;
    let source = |list: &str, index: &str| {
        format!(
            r#"<mathInput name="n" prefill="2"/><graph><list name="l" type="point">{list}</list>
<list name="c" extend="$l"/><legend name="lg"><label forObject="${index}">it</label></legend></graph>"#
        )
    };
    let entries = |doc: &Document| {
        let (view, root) = view(doc, DisplayFlags::default());
        let lg = props(element(&root, &view, doc, "lg"));
        lg["legendElements"].as_array().unwrap().len()
    };
    let refused = |doc: &Document| {
        (doc.diagnostics().iter()).any(|d| d.kind == cells_core::DiagnosticKind::Error)
    };
    let point = "<point>(9,9)</point>";
    for (list, index, at) in [
        (live.to_string(), "l[3]", [0, 1, 0]),
        (live.to_string(), "c[3]", [0, 1, 0]),
        (live.to_string(), "l[2]", [1, 1, 1]),
        (format!("{point}{live}"), "l[4]", [0, 1, 0]),
        (format!("{live}{live}"), "l[5]", [0, 1, 0]),
        (fixed.to_string(), "l[2]", [1, 1, 1]),
    ] {
        let mut doc = load(&source(&list, index)).unwrap();
        assert!(!refused(&doc), "{list} {index}");
        let drawn = [2.0, 3.0, 2.0].map(|value| {
            let cell = doc.cell("n", "value").unwrap();
            doc.request(&[Request { cell, value }]);
            entries(&doc)
        });
        assert_eq!(drawn, at, "{list} {index}");
    }
    for list in [live, point] {
        let doc = load(&source(list, "l[$n]")).unwrap();
        assert!(refused(&doc), "{list}");
        assert_eq!(entries(&doc), 0, "{list}");
    }
}

/// A `<label forObject>` in a legend labels the object's entry there, not
/// the object: it isn't drawn beside the object too, as the current core's
/// legend alone reads `forObject`.
#[test]
fn a_legend_label_for_an_object_is_not_its_own_label() {
    let doc = load(
        r#"<graph><point name="P">(1,2)</point><legend name="lg"><label forObject="$P">a point</label></legend></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = props(element(&root, &v, &doc, "P"));
    assert_eq!(p.get("labelForGraph"), None, "{p:?}");
    let legend = serde_json::to_string(&props(element(&root, &v, &doc, "lg"))).unwrap();
    assert!(legend.contains("a point"), "{legend}");
}

/// The elements a paragraph draws its references as: each one's name and
/// its LaTeX.
fn drawn_as(doc: &Document, name: &str) -> Vec<(String, String)> {
    let (v, root) = view(doc, DisplayFlags::default());
    let Element::Component { children, .. } = element(&root, &v, doc, name) else {
        panic!("an error box");
    };
    children
        .iter()
        .filter_map(|c| match c {
            Child::Element(e) => Some(*e),
            Child::Text(_) => None,
        })
        .map(|id| match &root.elements[&id] {
            Element::Component {
                component_type: name,
                properties: data_props,
                ..
            } => (
                name.clone(),
                data_props
                    .get("latex")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            ),
            Element::Error { .. } => panic!("an error box"),
        })
        .collect()
}

/// A value the current core makes a math of where a reference names it is
/// drawn as a math, though the cells core holds a number: a circle's
/// radius and diameter, a segment's length, a list operator's entry (its
/// `listEntryComponentType`), the entry keeping the list's digits, a
/// point's coordinate. A number list's entry stays a number
/// (CORE-REQUESTS row 117).
#[test]
fn a_value_the_current_core_makes_a_math_of_is_drawn_as_a_math() {
    let doc = load(
        r#"<graph><circle name="c" radius="3/2"/><lineSegment name="s" slope="1" length="4"/>
             <point name="P">(1,2)</point></graph>
           <numberList name="growth">1.05 1.03 1.08 0.97</numberList>
           <cumulativeProduct name="total" displayDigits="4">$growth</cumulativeProduct>
           <p name="maths">$c.radius $c.diameter $s.length $total[4] $P.x</p>
           <p name="numbers">$growth[2]</p>"#,
    )
    .unwrap();
    let maths = drawn_as(&doc, "maths");
    assert_eq!(
        maths.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        ["math", "math", "math", "math", "math"]
    );
    assert_eq!(maths[0].1, "1.5");
    assert_eq!(maths[3].1, "1.133");
    let numbers = drawn_as(&doc, "numbers");
    assert_eq!(
        numbers.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        ["number"]
    );
}

/// A label written in a caption, a title or code text labels nothing: it is
/// drawn where it is written, as DoenetViewer draws it.
#[test]
fn a_label_in_a_caption_title_or_code_text_is_drawn_in_place() {
    for (tag, wrap) in [
        ("caption", "<figure>{}<p>z</p></figure>"),
        ("title", "<section>{}</section>"),
        ("c", "<p>{}</p>"),
        ("tag", "<p>{}</p>"),
        ("attr", "<p>{}</p>"),
    ] {
        let src = wrap.replace(
            "{}",
            &format!(r#"<{tag} name="x"><label name="l">Lab</label> more</{tag}>"#),
        );
        let doc = load(&src).unwrap();
        let (view, root) = view(&doc, DisplayFlags::default());
        let label = element_id(&root, &view, &doc, "l");
        let Element::Component { children, .. } = element(&root, &view, &doc, "x") else {
            panic!("{tag}: an error box");
        };
        assert!(
            matches!(children.first(), Some(Child::Element(e)) if *e == label),
            "{tag}: its label is drawn first, in place: {children:?}"
        );
    }
}

/// A function drawn in text is its formula, typeset inline
/// (function.text, CORE-REQUESTS row 123), not a math with no LaTeX,
/// which the prototype typeset as the word `undefined`. Its formula is
/// read here where something reads it (`$f.formula`); one nothing else
/// reads is live too (row 130, below).
#[test]
fn a_function_in_text_is_drawn_as_its_formula() {
    let doc = load(
        r#"<p><function name="f">x^2+1</function></p><p>$f.formula</p>
           <graph><function name="g">2x</function></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let f = props(element(&root, &v, &doc, "f"));
    assert_eq!(f["latex"], Value::from("x^{2} + 1"));
    assert_eq!(f["renderMode"], Value::from("inline"));
    // In a graph it is its curve, as before.
    let g = props(element(&root, &v, &doc, "g"));
    assert!(g.contains_key("numericalVertices") && !g.contains_key("latex"));
}

/// A derivative drawn in text is its formula too (CORE-REQUESTS row 143):
/// `2 x` for x², where it was sent with no props, an empty math.
#[test]
fn a_derivative_in_text_is_drawn_as_its_formula() {
    let doc = load(
        r#"<function name="f" variable="x">x^2</function><p><derivative name="d">$f</derivative></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let d = props(element(&root, &v, &doc, "d"));
    assert_eq!(d["latex"], Value::from("2 x"));
    assert_eq!(d["renderMode"], Value::from("inline"));
}

/// An element the author named in a matrix input's label keeps its name as
/// its html id, as one in another input's label does (#3348), though the
/// names of a matrix input's children are its rows'.
#[test]
fn a_named_element_in_a_matrix_inputs_label_keeps_its_name() {
    let doc = load(
        r#"<p><booleanInput name="bi"><label>Keep <insert name="i1">B</insert></label></booleanInput></p>
<p><matrixInput name="mxi"><label>Matrix <insert name="i2">E</insert></label></matrixInput></p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    for name in ["i1", "i2"] {
        let Element::Component {
            html_id: data_html_id,
            ..
        } = element(&root, &view, &doc, name)
        else {
            panic!("{name}: an error box");
        };
        assert_eq!(data_html_id.as_deref(), Some(name));
    }
}

/// An image in a graph is drawn at its anchor, which a drag moves, as
/// wide in the graph's units as its width written in pixels, else that
/// percent of the graph's width, else its size's, as the current core's
/// `widthForGraph` (CORE-REQUESTS row 72).
#[test]
fn an_image_in_a_graph_has_an_anchor_and_a_width_for_the_graph() {
    let doc = load(
        r#"<graph xMin="-10" xMax="30"><image name="s" source="a.png" anchor="(-5,-4)" size="small"/><image name="p" source="a.png" width="40%"/><image name="x" source="a.png" width="3"/><image name="m" source="a.png"/></graph>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported-attribute"),
        "{:?}",
        doc.diagnostics()
    );
    let (v, root) = view(&doc, DisplayFlags::default());
    let width =
        |name: &str| props(element(&root, &v, &doc, name))["widthForGraph"]["size"].as_f64();
    assert_eq!(width("s"), Some(12.0));
    assert_eq!(width("p"), Some(16.0));
    assert_eq!(width("x"), Some(3.0));
    assert_eq!(width("m"), Some(20.0));
    assert_eq!(
        props(element(&root, &v, &doc, "s"))["numericalAnchor"],
        serde_json::json!([-5.0, -4.0])
    );
}

/// Its width written with a reference is as wide as that says (ATTRIBUTES-1.2,
/// 1.3, #3010), and follows it; an extend in a graph of an image outside one
/// has the width that one writes.
#[test]
fn an_images_width_in_a_graph_follows_a_reference() {
    let mut doc = load(
        r#"<mathInput name="w" prefill="40"/><image name="o" source="a.png" width="$w%"/><graph xMin="-10" xMax="30"><image name="p" source="a.png" width="$w%"/><image name="x" source="a.png" width="$w"/><image name="e" extend="$o"/></graph>"#,
    )
    .unwrap();
    let widths = |doc: &_| {
        let (v, root) = view(doc, DisplayFlags::default());
        ["p", "x", "e"]
            .map(|name| props(element(&root, &v, doc, name))["widthForGraph"]["size"].as_f64())
    };
    assert_eq!(widths(&doc), [Some(16.0), Some(40.0), Some(16.0)]);
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "o"))["width"]["size"], 255.0);
    let cell = doc
        .prop_cells(doc.resolve_path("w").unwrap(), "value")
        .unwrap()[0];
    doc.request(&[Request { cell, value: 5.0 }]);
    assert_eq!(widths(&doc), [Some(2.0), Some(5.0), Some(2.0)]);
}

/// A legend is drawn on layer 1 unless it writes one (docs/tags/legend.md),
/// so its box covers the layer-0 curves it describes, as DoenetViewer draws
/// it.
#[test]
fn a_legend_is_on_layer_one_unless_written() {
    let doc = load(
        r#"<graph><line through="(0,0) (1,1)"/><legend name="a"><label>l</label></legend></graph>
           <graph><line through="(0,0) (1,1)"/><legend name="b" layer="3"><label>l</label></legend></graph>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported-attribute"),
        "{:?}",
        doc.diagnostics()
    );
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "a"))["layer"], 1.0);
    assert_eq!(props(element(&root, &v, &doc, "b"))["layer"], 3.0);
}

/// A legend sends its corner, lower-cased, and whether it is boxed; with
/// `displayClosedSwatches` a closed shape's entry is a rectangle swatch
/// in its style, filled as it is, paired apart from the lines, as the
/// current core's `Legend.js` (CORE-REQUESTS row 21).
#[test]
fn a_legend_sends_its_position_and_box_and_a_closed_shapes_rectangle_swatch() {
    let doc = load(
        r#"<graph><line through="(0,0) (1,1)"/><circle styleNumber="2" filled/>
             <legend name="lg" position="lowerLeft" boxed displayClosedSwatches>
               <label>line</label><label>circle</label></legend></graph>
           <graph><line through="(0,0) (1,1)"/><circle styleNumber="2" filled/>
             <legend name="plain"><label>line</label><label>circle</label></legend></graph>
           <p name="t">$lg.position $lg.boxed $plain.position $plain.boxed</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported-attribute"),
        "{:?}",
        doc.diagnostics()
    );
    let t = doc.resolve_path("t").unwrap();
    assert_eq!(doc.rendered_text(t), "lowerleft true upperright false");
    let (v, root) = view(&doc, DisplayFlags::default());
    let lg = props(element(&root, &v, &doc, "lg"));
    assert_eq!(lg["position"], "lowerleft");
    assert_eq!(lg["boxed"], true);
    let swatches: Vec<&str> = lg["legendElements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["swatchType"].as_str().unwrap())
        .collect();
    assert_eq!(swatches, ["line", "rectangle"]);
    assert_eq!(lg["legendElements"][1]["filled"], true);
    let plain = props(element(&root, &v, &doc, "plain"));
    assert_eq!(plain["position"], "upperright");
    assert_eq!(plain["boxed"], false);
    let swatches: Vec<&str> = plain["legendElements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["swatchType"].as_str().unwrap())
        .collect();
    assert_eq!(swatches, ["line", "line"]);
}

/// An angle is drawn filled, so its swatch is, as the current core's
/// `Angle.js` has it; a polygon without `filled` has an unfilled one.
#[test]
fn an_angles_rectangle_swatch_is_filled() {
    let doc = load(
        r#"<graph><angle through="(1,0) (0,0) (0,1)"/><polygon styleNumber="2" vertices="(0,0) (1,0) (0,1)"/>
             <legend name="lg" displayClosedSwatches><label>A</label><label>P</label></legend></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let lg = props(element(&root, &v, &doc, "lg"));
    let swatches: Vec<(&str, bool)> = lg["legendElements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["swatchType"].as_str().unwrap(),
                e["filled"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(swatches, [("rectangle", true), ("rectangle", false)]);
}

/// A math that a component computes is rounded in a label on a graph as it
/// is in a paragraph: a circle's radius, in a point's label and a legend's.
#[test]
fn a_computed_math_in_a_graphs_label_is_rounded() {
    let doc = load(
        r#"<graph><circle name="c" radius="sqrt(2)"/><point name="P"><label>r = $c.radius</label></point>
             <legend name="lg"><label>r = $c.radius</label></legend></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &v, &doc, "P"))["labelForGraph"],
        "r = \\(1.41\\)"
    );
    let legend = props(element(&root, &v, &doc, "lg"));
    assert_eq!(
        legend["legendElements"][0]["label"]["value"],
        "r = \\(1.41\\)"
    );
}

/// A Parsons problem sends each block's text, its math written out, as
/// what a move is announced by.
#[test]
fn a_parsons_problem_sends_its_blocks_texts() {
    let doc =
        load(r#"<parsons name="p"><block>Let  <m>x^7</m></block><block>two</block></parsons>"#)
            .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let mut texts: Vec<&str> = props(element(&root, &v, &doc, "p"))["blockTexts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap())
        .collect();
    texts.sort_unstable();
    assert_eq!(texts, ["Let x⁷", "two"]);
}

/// The LaTeX typed into a math input is saved with its edit: after a
/// reload its field shows it as typed, not the value's own LaTeX, while
/// the value is still that edit; once the value changes otherwise, the
/// value's LaTeX (CORE-REQUESTS row 92).
#[test]
fn a_math_inputs_typed_latex_comes_back_after_a_reload() {
    let src =
        r#"<mathInput name="mi" prefill="x"/><updateValue name="uv" target="$mi" newValue="y"/>"#;
    let mut doc = load(src).unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    let typed = r"\frac{x2x^{2}}{3}";
    let h = doc.parse_math_latex_for(mi, typed).unwrap();
    let id = doc.typed_text(typed);
    doc.act(mi, "updateImmediateValue", &[h, id]);
    doc.act(mi, "updateValue", &[]);
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    let (v, root) = view(&fresh, DisplayFlags::default());
    let p = props(element(&root, &v, &fresh, "mi"));
    assert_eq!(p["rawRendererValue"], typed);
    assert_ne!(p["latex"], typed);
    // The value changed from elsewhere: its own LaTeX.
    let uv = fresh.resolve_path("uv").unwrap();
    fresh.act(uv, "updateValue", &[]);
    let (v, root) = view(&fresh, DisplayFlags::default());
    let p = props(element(&root, &v, &fresh, "mi"));
    assert_eq!(p["rawRendererValue"], p["latex"]);
    assert_eq!(p["text"], "y");
}

/// CORE-REQUESTS row 22: `maskLabel` on a graphical object and on a
/// label drawn alone, a stand-alone label's `anchor` read by reference,
/// and a curve's `<bezierControls alwaysVisible>`, each loading quietly
/// and sent as the current core sends it.
#[test]
fn a_masked_label_an_anchored_label_and_always_visible_controls_are_sent() {
    let doc = load(
        r#"<graph decorative>
             <point name="P" maskLabel>(1,2)<label>A</label></point>
             <line name="L" maskLabel through="(0,0) (1,1)"><label>L</label></line>
             <point name="Q">(3,4)<label>B</label></point>
             <label name="l" maskLabel anchor="(1,2)">hi</label>
             <curve name="c" through="(0,0) (1,1) (2,0)"><bezierControls alwaysVisible/></curve>
             <curve name="d" through="(0,0) (1,1) (2,0)"/>
           </graph>
           <p name="t">$l.anchor</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let t = doc.resolve_path("t").unwrap();
    assert_eq!(doc.rendered_text(t), "(1, 2)");
    let (v, root) = view(&doc, DisplayFlags::default());
    for name in ["P", "L", "l"] {
        assert_eq!(
            props(element(&root, &v, &doc, name))["maskLabel"],
            true,
            "{name}"
        );
    }
    assert!(
        props(element(&root, &v, &doc, "Q"))
            .get("maskLabel")
            .is_none()
    );
    assert_eq!(
        props(element(&root, &v, &doc, "l"))["numericalAnchor"],
        serde_json::json!([1.0, 2.0])
    );
    assert_eq!(
        props(element(&root, &v, &doc, "c"))["bezierControlsAlwaysVisible"],
        true
    );
    assert!(
        props(element(&root, &v, &doc, "d"))
            .get("bezierControlsAlwaysVisible")
            .is_none()
    );
}

/// A reference that is a math over a number (a segment's length, CORE-
/// REQUESTS row 117) is rounded inside an `<m>` and a label's LaTeX as it is
/// drawn on its own, and as a number referred to there is.
#[test]
fn a_math_over_a_number_in_notation_is_rounded_as_drawn() {
    let doc = load(
        r#"<graph><legend name="lg"><label><m>A = $sideA.length</m></label></legend><lineSegment name="sideA" endpoints="(1,2) (3,4)" /></graph>
<p><m name="m1">A = $sideA.length</m></p><p name="p1">$sideA.length</p><p><m name="m2">$n</m></p><number name="n">2.8284271247461903</number>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "m1"))["latex"], "A = 2.83");
    assert_eq!(props(element(&root, &v, &doc, "m2"))["latex"], "2.83");
    let p1 = element(&root, &v, &doc, "p1");
    let shown = serde_json::to_string(&root.elements).unwrap();
    assert!(shown.contains(r#""latex":"2.83""#), "{p1:?}");
    let lg = props(element(&root, &v, &doc, "lg"));
    assert_eq!(
        lg["legendElements"][0]["label"]["value"], r"\(A = 2.83\)",
        "{lg:?}"
    );
}

/// A graph's short description that names a point is sent again when the
/// point moves: the view reads what its text shows (CORE-REQUESTS row 69).
#[test]
fn a_short_description_naming_a_point_follows_it() {
    let mut doc = load(
        r#"<graph name="g"><shortDescription>A graph of the point $p</shortDescription><point name="p"/></graph>"#,
    )
    .unwrap();
    let (mut v, root) = view(&doc, DisplayFlags::default());
    let g = doc.resolve_path("g").unwrap();
    let id = v.id_of(g).unwrap();
    assert_eq!(
        props(&root.elements[&id])["shortDescription"],
        "A graph of the point (0, 0)"
    );
    let p = doc.resolve_path("p").unwrap();
    let x = doc.prop_cells(p, "x").unwrap()[0];
    let tick = doc.request(&[Request {
        cell: x,
        value: 3.0,
    }]);
    let diff = v.after_tick(&doc, &tick);
    let changed = &diff.elements[&id];
    let said = match (&changed.properties(), &changed.element()) {
        (Some(state), _) => state["shortDescription"].clone(),
        (None, Some(whole)) => props(whole)["shortDescription"].clone(),
        _ => panic!("the graph changes"),
    };
    assert_eq!(said, Value::from("A graph of the point (3, 0)"));
}

/// A function's curve is broken where it jumps across a pole, as
/// JSXGraph's adaptive plot breaks it (CORE-REQUESTS row 29): `1/x` is
/// sent with one gap, a null vertex, between its two branches; a steep
/// line is sent whole.
#[test]
fn a_function_curve_is_broken_at_a_pole() {
    let doc = load(
        r#"<graph><function name="f">1/x</function><function name="g">1000x</function></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    // The x before each gap and the one after it: how many points a branch
    // has is the curve's own matter.
    let gaps = |name: &str| -> Vec<[f64; 2]> {
        let p = props(element(&root, &v, &doc, name));
        let vs = p["numericalVertices"].as_array().unwrap().clone();
        let x = |i: usize| vs[i][0].as_f64().unwrap();
        (0..vs.len())
            .filter(|&i| vs[i][0].is_null())
            .map(|i| [x(i - 1), x(i + 1)])
            .collect()
    };
    let f = gaps("f");
    assert!(matches!(f[..], [[a, b]] if a < 0.0 && b > 0.0), "{f:?}");
    assert!(gaps("g").is_empty());
}

/// A function in text that nothing else reads is drawn as its formula
/// (function.text, CORE-REQUESTS 130): its formula is an output there,
/// though a function is rendered only in a graph; its samples are not.
#[test]
fn a_function_in_text_nothing_reads_sends_its_formula() {
    let doc = load(r#"<p><function name="f">x</function></p><p><piecewiseFunction name="g"><function domain="(-inf,0)">-x</function><function domain="[0,inf)">x^2</function></piecewiseFunction></p>"#)
        .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let f = props(element(&root, &view, &doc, "f"));
    assert_eq!(f.get("latex"), Some(&serde_json::json!("x")));
    assert_eq!(f.get("renderMode"), Some(&serde_json::json!("inline")));
    let g = props(element(&root, &view, &doc, "g"));
    assert_ne!(g.get("latex"), Some(&serde_json::json!("＿")), "{g:?}");
}

/// A number that is no number shows `NaN` in math notation, as the
/// current core writes it; a math with no value is blank.
#[test]
fn a_nan_shows_as_nan_in_math_and_notation() {
    let doc = load(
        r#"<function name="g" symbolic="false">x^2</function><p><m name="m1">g(a) = $$g(a)</m></p>
<p><math name="e"/></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "m1"))["latex"], "g(a) = NaN");
    assert_eq!(props(element(&root, &v, &doc, "e"))["latex"], "\u{ff3f}");
}

/// A reference to a `<description>` written in an input describes the
/// input, as `<description extend="$d"/>` would (#4134,
/// description.setup): a math, text or choice input names it as its
/// description element, and reads none of it as its value.
#[test]
fn a_reference_to_a_description_in_an_input_describes_it() {
    let doc = load(
        r#"<setup><description name="d"><p>A long description</p></description></setup>
<mathInput name="mi"><shortDescription>sd</shortDescription>$d</mathInput>
<textInput name="ti"><shortDescription>sd</shortDescription>$d</textInput>
<choiceInput name="ci"><shortDescription>sd</shortDescription>$d<choice>a</choice><choice>b</choice></choiceInput>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let (view, root) = view(&doc, DisplayFlags::default());
    for n in ["mi", "ti", "ci"] {
        let p = props(element(&root, &view, &doc, n));
        assert!(p.contains_key("descriptionElementId"), "{n}: {p:?}");
        assert_eq!(p.get("shortDescription"), Some(&Value::from("sd")), "{n}");
    }
}

/// An `<md>`'s rows are its `<mrow>`s and a repeat's, each a row of its
/// own (CORE-REQUESTS 156), as the current core draws them, not the
/// repeat's rows joined as a list.
#[test]
fn an_md_draws_a_repeats_mrows_as_rows() {
    let doc = load(
        r#"<md name="m"><mrow>a</mrow><repeat for="0.5 0.7" valueName="x" indexName="i"><mrow>x_{<number>$i - 1</number>} &amp; = $x</mrow></repeat></md>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let m = props(element(&root, &v, &doc, "m"));
    assert_eq!(
        m["latex"],
        Value::from("\\notag a\\\\\\notag x_{0} & = 0.5\\\\\\notag x_{1} & = 0.7")
    );
}

/// An evaluate of a symbolic function at a blank puts the blank in (`＿^{2}
/// + 1`, CORE-REQUESTS 160), as the current core does.
#[test]
fn an_evaluate_at_a_blank_puts_the_blank_in() {
    let doc = load(
        r#"<function name="f">x^2+1</function><mathInput name="mi"/><p><evaluate name="ev" function="$f" input="$mi"/></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let ev = props(element(&root, &v, &doc, "ev"));
    assert_eq!(ev["latex"], Value::from("＿^{2} + 1"));
}

/// A math, or an operator over math, is typeset as its `renderMode` says,
/// `display` or `inline`, as the current core's; a copy as what it copies.
#[test]
fn a_maths_and_an_operators_render_mode_is_shown() {
    let doc = load(
        r#"<p><math name="md" renderMode="display">x+1</math><math name="mi">x</math>
           <abs name="ad" renderMode="display">x</abs><sum name="si"><math>x</math><math>y</math></sum>
           <round name="rd" renderMode="Display">x</round><math name="mc" extend="$md"/></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let (view, root) = view(&doc, DisplayFlags::default());
    let prop = |name: &str| props(element(&root, &view, &doc, name))["renderMode"].clone();
    assert_eq!(prop("md"), "display");
    assert_eq!(prop("mi"), "inline");
    assert_eq!(prop("ad"), "display");
    assert_eq!(prop("si"), "inline");
    assert_eq!(prop("rd"), "display");
    assert_eq!(prop("mc"), "display");
}

/// A name after a point-valued prop selects of that point (#3163): a
/// line's point's `coords` and `xs[1]`, a vector's head's `xs`; and a
/// slider of numbers draws its numbers as ticks, not as children.
#[test]
fn a_name_after_a_point_valued_prop_selects_of_the_point() {
    let doc = load(
        r#"<graph><line name="l" through="(1,2) (3,4)"/><vector name="v" head="(3,4)" tail="(1,1)"/></graph>
<p name="p">$l.points[1].coords $l.points[1].xs[1] $l.points[2].y</p><p name="q">$v.head.xs $v.head.y</p>
<slider name="s"><number>1</number><number>5</number></slider>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "(1, 2) 1 4"
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("q").unwrap()), "3, 4 4");
    let (_v, root) = view(&doc, DisplayFlags::default());
    let names = shown(&root);
    let at = names.iter().position(|n| n == "slider").unwrap();
    assert_ne!(
        names.get(at + 1).map(String::as_str),
        Some("number"),
        "{names:?}"
    );
}

/// A section's credit shows the digits it asks where a reference reads
/// it, as an answer's does (`displayDigitsForCreditAchieved`, #3760).
#[test]
fn a_sections_credit_shows_its_digits() {
    let mut doc = load(
        r#"<booleanInput name="b1"/><section name="s" displayDigitsForCreditAchieved="2"><answer name="a"><award><when>$b1</when></award></answer><answer>y</answer><answer>z</answer></section>
        <p name="t">$s.creditAchieved $s.percentCreditAchieved</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-"))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let b = doc.resolve_path("b1").unwrap();
    let cell = doc.prop_cells(b, "value").unwrap()[0];
    doc.request(&[Request { cell, value: 1.0 }]);
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    let (v, root) = view(&doc, DisplayFlags::default());
    let t = element(&root, &v, &doc, "t");
    let Element::Component { children, .. } = t else {
        panic!("an error box")
    };
    let texts: Vec<_> = children
        .iter()
        .filter_map(|c| match c {
            Child::Element(e) => Some(props(&root.elements[e])["text"].clone()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, [Value::from("0.33"), Value::from("33")]);
}

/// An index after a conditional with an `<else>`, or after a select that
/// picks one, reads into what it shows when every branch shows one
/// component of types that join (#3163); a select of several still picks
/// an item.
#[test]
fn an_index_after_a_choice_of_one_reads_into_what_it_shows() {
    let text = |src: &str| {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| !d.code.starts_with("cells-")),
            "{:?}",
            doc.diagnostics()
        );
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    assert_eq!(
        text(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><point>(3,4)</point></else></conditionalContent><p name="p">$cc[2]</p>"#
        ),
        "4"
    );
    let picked = text(
        r#"<select name="s"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select><p name="p">$s[2]</p>"#,
    );
    assert!(picked == "2" || picked == "4", "{picked}");
    assert_eq!(
        text(
            r#"<select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(1,2)</point></option></select><p name="p">$s[2]</p>"#
        ),
        "(1, 2)"
    );
}

/// A second index reads inside the entry a math holds, a tuple of tuples
/// indexed twice (#3163).
#[test]
fn a_math_holding_a_tuple_of_tuples_is_indexed_twice() {
    let doc = load(r#"<math name="m">((1,2),(3,4))</math><p name="p">$m[2][1] $m[1][2] $m[2]</p>"#)
        .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "3 2 (3, 4)"
    );
}

/// A name inside a list is reached through the list's extend, which
/// holds no components of its own (#3163).
#[test]
fn a_name_in_a_list_is_reached_through_its_extend() {
    let doc = load(
        r#"<list name="l"><math name="h">x</math> 2</list><list name="e" extend="$l"/><p name="p">$e.h</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "x");
}

/// What the renderers read of a graphical object's label and drag is
/// accepted and sent: an endpoint's label style and mask, a parabola's,
/// and whether a polygon's coordinates show while it is dragged.
#[test]
fn label_and_drag_settings_are_sent_on_more_graphical_types() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription>
           <endpoint name="e" applyStyleToLabel maskLabel showCoordsWhenDragging="false" labelIsName>(1,2)</endpoint>
           <parabola name="q" applyStyleToLabel maskLabel showCoordsWhenDragging="false" labelIsName/>
           <polygon name="g" vertices="(0,0) (1,0) (0,1)" showCoordsWhenDragging="false"/>
           <polygon name="h" vertices="(0,0) (1,0) (0,1)"/></graph>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    let (v, root) = view(&doc, DisplayFlags::default());
    for n in ["e", "q"] {
        let p = props(element(&root, &v, &doc, n));
        assert_eq!(p["applyStyleToLabel"], Value::Bool(true), "{n}");
        assert_eq!(p["maskLabel"], Value::Bool(true), "{n}");
        assert_eq!(p["showCoordsWhenDragging"], Value::Bool(false), "{n}");
    }
    assert_eq!(
        props(element(&root, &v, &doc, "g"))["showCoordsWhenDragging"],
        Value::Bool(false)
    );
    assert!(
        props(element(&root, &v, &doc, "h"))
            .get("showCoordsWhenDragging")
            .is_none()
    );
}

/// A math's `list` among a list's pieces contributes its entries, one
/// item each, when the math holds them (#3163).
#[test]
fn a_maths_list_among_pieces_is_its_entries() {
    let doc = load(
        r#"<list name="g"><math>(1,2)</math><math>(3,4)</math></list><list name="p" type="number">$g[1].list $g[2].list</list>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "1, 2, 3, 4"
    );
    let (_, root) = view(&doc, DisplayFlags::default());
    assert_eq!(shown(&root).iter().filter(|n| *n == "number").count(), 4);
}

/// A line, a ray and a circle send whether a reader may drag them, which
/// their renderers read (ADR 0070): `draggable`, and `movable` false
/// where it is false.
#[test]
fn a_line_ray_circle_and_curve_send_draggable() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription>
           <line name="l" through="(0,0) (1,1)" draggable="false"/><line name="m" through="(0,0) (1,2)"/>
           <ray name="r" endpoint="(0,0)" through="(1,1)" draggable="false"/>
           <circle name="c" draggable="false"/>
           <curve name="u" through="(0,0) (1,1) (2,0)" draggable="false"/></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    for n in ["l", "r", "c"] {
        let p = props(element(&root, &v, &doc, n));
        assert_eq!(p["draggable"], Value::Bool(false), "{n}");
        assert_eq!(p["movable"], Value::Bool(false), "{n}");
    }
    // A curve is drawn as a polyline through its samples, which a reader
    // does not drag: no `draggable`, and not movable.
    let p = props(element(&root, &v, &doc, "u"));
    assert!(p.get("draggable").is_none());
    assert_eq!(p["movable"], Value::Bool(false));
    let p = props(element(&root, &v, &doc, "m"));
    assert_eq!(p["draggable"], Value::Bool(true));
    assert_eq!(p["movable"], Value::Bool(true));
}

/// A style number read from an input colors a text's words, a function's
/// drawn as text in a group it writes, and a point, and follows what is
/// typed (#4227): its cell is kept though no renderer reads it. One
/// nothing writes colors nothing.
#[test]
fn a_style_number_read_from_an_input_colors_words_and_follows_it() {
    let mut doc = load(
        r#"<mathInput name="sn" prefill="2"/><graph><point name="P" styleNumber="$sn"/><point name="P2" styleNumber="2"/><point name="P3" styleNumber="3"/></graph>
           <p><text name="t" styleNumber="$sn">a</text> <group styleNumber="$sn"><function name="f">x^2</function></group></p>
           <p><function name="g">x</function></p>"#,
    )
    .unwrap();
    let color = |doc: &Document, name: &str| {
        let (view, root) = view(doc, DisplayFlags::default());
        let p = props(element(&root, &view, doc, name));
        // What the renderer reads: where it is drawn first (a math), else
        // its own.
        let style = p.get("textStyleWhereDrawn").or(p.get("selectedStyle"));
        style.unwrap_or_else(|| panic!("no text style on {name}: {p:?}"))["textColor"].clone()
    };
    assert_eq!(color(&doc, "t"), "#D4042D");
    assert_eq!(color(&doc, "f"), "#D4042D");
    let marker = |doc: &Document, name: &str| {
        let (view, root) = view(doc, DisplayFlags::default());
        props(element(&root, &view, doc, name))["selectedStyle"]["markerColor"].clone()
    };
    assert_eq!(marker(&doc, "P"), marker(&doc, "P2"));
    // A function whose style number no one writes, its default 1, is in
    // the page's text color: no text style is sent.
    let (v, root) = view(&doc, DisplayFlags::default());
    let g = props(element(&root, &v, &doc, "g"));
    assert!(
        g.get("selectedStyle").is_none() && g.get("textStyleWhereDrawn").is_none(),
        "{g:?}"
    );
    let sn = doc.cell("sn", "expr").unwrap();
    let three = doc.parse_math("3").unwrap();
    doc.request(&[Request {
        cell: sn,
        value: three,
    }]);
    assert_eq!(color(&doc, "t"), "#BE5A0E");
    assert_eq!(color(&doc, "f"), "#BE5A0E");
    assert_eq!(marker(&doc, "P"), marker(&doc, "P3"));
    assert_ne!(marker(&doc, "P2"), marker(&doc, "P3"));
}

/// A `<sequence>` whose length a value gives is, where a value is read, the
/// list of its values, as a repeat is (#4176, #3822).
#[test]
fn a_sequence_whose_length_a_value_gives_is_its_values() {
    let doc = load(
        r#"<mathInput name="n" prefill="3"/><p name="p"><sum><sequence length="$n"/></sum> <mean><sequence length="$n"/></mean></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().all(|d| d.code == "doenet-a0003"
            || d.code == "cells-parameter-may-empty"
            || d.code == "cells-items-may-be-none"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "6 2");
}

/// A min, a max, a median, a variance and a standard deviation of numbers
/// are numbers, a sum of none 0, the others of none blank (#4176).
#[test]
fn reductions_of_a_sequences_values_are_numbers() {
    let text = |n: &str| {
        let doc = load(&format!(
            r#"<mathInput name="n" prefill="{n}"/><p name="p"><sum><sequence length="$n"/></sum>|<max><sequence length="$n"/></max>|<median><sequence length="$n"/></median>|<variance><sequence length="$n"/></variance>|<standardDeviation><sequence length="$n"/></standardDeviation></p>"#
        ))
        .unwrap();
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    assert_eq!(text("2"), "3|2|1.5|0.5|0.707");
    assert_eq!(text("0"), "0|＿|＿|＿|＿");
}

/// A module copy's element whose `hide` turns false is drawn, in an
/// unpruned load too (CORE-REQUESTS row 166): its `hide` is its own,
/// computed where the copy is, not its source's in the `<setup>`, which
/// an unpruned load computes hidden.
#[test]
fn a_module_copys_element_shows_as_its_own_hide_turns_false() {
    let src = r#"<setup><module name="door">
          <moduleAttributes><number name="num">1</number><number name="chosen"/></moduleAttributes>
          <boolean name="sel">$num = $chosen</boolean>
          <p name="mark" hide="not $sel">chosen</p>
        </module></setup>
        <answer name="a"><mathInput name="mi"/>1</answer>
        <div name="d"><module name="d1" copy="$door" num="1" chosen="$a"/><module name="d2" copy="$door" num="2" chosen="$a"/></div>"#;
    for unpruned in [false, true] {
        let mut doc = if unpruned {
            cells_core::testing::test_utils::load_unpruned(src).unwrap()
        } else {
            load(src).unwrap()
        };
        let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
        let _ = view.tree(&doc);
        let a = doc.resolve_path("a").unwrap();
        let input = doc.resolve_path("mi").unwrap();
        let h = doc.parse_math_for(input, "2").unwrap();
        let cell = doc.prop_cells(input, "expr").unwrap()[0];
        for tick in [
            doc.submit(a),
            doc.request(&[Request { cell, value: h }]),
            doc.submit(a),
        ] {
            view.after_tick(&doc, &tick);
        }
        let root = view.tree(&doc);
        let mark = doc.resolve_path("d2.mark").unwrap();
        assert!(
            view.id_of(mark)
                .is_some_and(|id| root.elements.contains_key(&id)),
            "unpruned: {unpruned}"
        );
        assert_eq!(
            shown(&root).iter().filter(|n| *n == "p").count(),
            1,
            "unpruned: {unpruned}"
        );
    }
}

/// A collect's copy of a component that writes no style number takes the
/// collect's, not the one its source inherits; one whose source writes
/// one keeps it (INHERITANCE-1.7, #2983).
#[test]
fn a_collects_style_number_fills_in_what_an_entrys_source_doesnt_set() {
    let doc = load(
        r#"<group name="g"><text name="a" styleNumber="3">x</text><text name="b">y</text></group><collect name="c" componentType="text" from="$g" styleNumber="2"/><p name="p">$c[1].styleNumber $c[2].styleNumber</p>"#,
    )
    .unwrap();
    let at = |n: &str| doc.style_number(doc.resolve_path(n).unwrap()).0;
    assert_eq!((at("c[1]"), at("c[2]")), (3.0, 2.0));
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(
        doc.rendered_text(p).split_whitespace().collect::<Vec<_>>(),
        ["3", "2"]
    );
}

/// A point a list of points names by reference keeps its style: its row
/// takes the named point's `styleNumber` (INHERITANCE-1.7, #2983).
#[test]
fn a_point_in_a_list_of_points_keeps_its_style_number() {
    let doc = load(
        r#"<point name="P" styleNumber="2">(1,2)</point><list name="l" type="point">$P (3,4)</list><p name="p">$l[1].styleNumber $l[2].styleNumber</p>"#,
    )
    .unwrap();
    let at = |n: &str| doc.style_number(doc.resolve_path(n).unwrap()).0;
    assert_eq!((at("l[1]"), at("l[2]")), (2.0, 1.0));
}

/// A sort, a shuffle and a sortIndices of a collection whose count a value
/// gives list its live items, a capped list (ADR 0129, amended; #4176).
#[test]
fn a_sort_of_a_sequence_whose_length_a_value_gives_follows_its_count() {
    let text = |n: &str, body: &str| {
        let doc = load(&format!(
            r#"<mathInput name="n" prefill="{n}"/><p name="p">{body}</p>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics().iter().all(|d| d.code == "doenet-a0003"
                || d.code == "cells-parameter-may-empty"
                || d.code == "cells-items-may-be-none"),
            "{:?}",
            doc.diagnostics()
        );
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    let sort = r#"<sort>3 <sequence length="$n" from="10" step="-4"/></sort>"#;
    assert_eq!(text("2", sort), "3, 6, 10");
    assert_eq!(text("4", sort), "-2, 2, 3, 6, 10");
    assert_eq!(text("0", sort), "3");
    let mut shuffled: Vec<String> = text("3", r#"<shuffle><sequence length="$n"/></shuffle>"#)
        .split(", ")
        .map(String::from)
        .collect();
    shuffled.sort();
    assert_eq!(shuffled, ["1", "2", "3"]);
    assert_eq!(
        text(
            "2",
            r#"<sortIndices><sequence length="$n" from="9" step="-1"/></sortIndices>"#
        ),
        "2, 1"
    );
    // As many as there are when it loads.
    let all: Vec<String> = (1..=40).map(|k: u32| k.to_string()).collect();
    assert_eq!(
        text("40", r#"<sort><sequence length="$n"/></sort>"#),
        all.join(", ")
    );
    // Read whole, it is one value of its live entries.
    let s = r#"<sort name="s">9 <sequence length="$n"/></sort>"#;
    assert_eq!(
        text(
            "3",
            &format!("{s}|<sum>$s</sum>|<max>$s</max>|$s.numItems|<list>$s 7</list>")
        ),
        "1, 2, 3, 9|15|9|4|1, 2, 3, 9, 7"
    );
    // A tally, a scan and an indexOf's targets follow it too.
    assert_eq!(
        text(
            "3",
            r#"<tally name="t"><sequence length="$n"/> 2</tally>|<sum>$t</sum>"#
        ),
        "1, 2, 1|4"
    );
    assert_eq!(
        text(
            "3",
            r#"<cumulativeSum>5 <sequence length="$n"/></cumulativeSum>"#
        ),
        "5, 6, 8, 11"
    );
    assert_eq!(
        text(
            "4",
            r#"<differences><sequence length="$n" step="2"/></differences>"#
        ),
        "2, 2, 2"
    );
    assert_eq!(
        text(
            "3",
            r#"<sequence name="i" from="1" to="$n"/><indexOf target="$i">2</indexOf>"#
        ),
        "1, 2, 30, 1, 0"
    );
    // An argMax of none is 0, not its first slot.
    let arg = r#"<argMax><sequence length="$n"/></argMax>|<argMin>4 <sequence length="$n" from="9"/></argMin>"#;
    assert_eq!(text("3", arg), "3|1");
    assert_eq!(text("0", arg), "0|1");
    // A capped list among another's operands is its live entries.
    assert_eq!(
        text(
            "3",
            r#"<shuffle name="sh"><sequence length="$n"/></shuffle>|<sort>$sh</sort>"#
        )
        .split('|')
        .nth(1),
        Some("1, 2, 3")
    );
    assert_eq!(
        text(
            "3",
            r#"<sort name="s">9 <sequence length="$n"/></sort>|<cumulativeSum>$s</cumulativeSum>|<sort>$s 4</sort>|<list type="number">0 $s</list>"#
        ),
        "1, 2, 3, 9|1, 3, 6, 15|1, 2, 3, 4, 9|0, 1, 2, 3, 9"
    );
    // A capped list of a known count splices as its entries, past the
    // cap too.
    assert_eq!(
        text(
            "3",
            r#"<cumulativeSum name="c">2 3</cumulativeSum><sequence name="d" from="1" to="40"/><searchSorted name="w" target="$d">$c</searchSorted><tally name="t" categories="1 2 3">$w</tally>|$t|<sum>$t</sum>"#
        )
        .rsplit_once('|')
        .map(|(a, b)| format!("{}|{b}", a.rsplit('|').next().unwrap())),
        Some("2, 3, 35|40".to_string())
    );
}

/// A typed list holding, written last, a collection whose count a value
/// gives lists its items as the live entries of a capped list, alone or
/// beside other items (ADR 0129, amended; #4176).
#[test]
fn a_typed_list_with_a_sequence_whose_length_a_value_gives_follows_its_count() {
    let text = |n: &str, body: &str| {
        let doc = load(&format!(
            r#"<mathInput name="n" prefill="{n}"/><p name="p">{body}</p>"#
        ))
        .unwrap();
        // The infos at a count a reader enters and an index past it
        // (DIAGNOSTICS-2.9).
        assert!(
            doc.diagnostics().iter().all(|d| {
                ["doenet-a0003", "cells-parameter-may-empty", "doenet-i0054"].contains(&d.code)
            }),
            "{:?}",
            doc.diagnostics()
        );
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    assert_eq!(
        text(
            "3",
            r#"<list name="l" type="number"><sequence length="$n"/></list>|$l.numItems|<sum>$l</sum>"#
        ),
        "1, 2, 3|3|6"
    );
    let beside = r#"<list name="l" type="number">1 <sequence length="$n"/></list>|$l.numItems|<sum>$l</sum>"#;
    assert_eq!(text("3", beside), "1, 1, 2, 3|4|7");
    assert_eq!(text("0", beside), "1|1|1");
    assert_eq!(
        text(
            "2",
            r#"<list name="l" type="number">1 <number>$l[1]+1</number> <number>$l[4]</number> <sequence length="$n"/></list>"#
        ),
        "1, 2, 1, 1, 2"
    );
    assert_eq!(
        text(
            "3",
            r#"<list type="number">7 <repeatForSequence length="$n" valueName="v"><number>$v</number></repeatForSequence></list>"#
        ),
        "7, 1, 2, 3"
    );
}

// An `<odeSystem>`'s solution has no formula: a function of it shows as the
// current core's numerical function, `0`, and a number of its value shows
// as the function's settings say (CORE-REQUESTS row 159).
#[test]
fn an_ode_solution_shows_as_the_current_core_shows_it() {
    let doc = load(
        r#"<number name="t">10</number>
           <odeSystem name="ode" initialConditions="1"><rightHandSide>x</rightHandSide></odeSystem>
           <p><function name="f" extend="$ode.numericalSolutions[1]" displayDecimals="8"/></p>
           <p><m name="m">f($t) = <number>$$f($t)</number></m></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "f"))["latex"], "0");
    assert_eq!(
        props(element(&root, &v, &doc, "m"))["latex"],
        "f(10) = 22026.46854132"
    );
}

/// A button with no label written shows its `label` property, which an
/// `updateValue` may change (#2984).
#[test]
fn a_button_shows_the_label_an_update_writes() {
    let mut doc = load(r#"<updateValue name="uv" target="$uv.label" newValue="Hello!"/>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "uv"))["label"], "");
    let uv = doc.resolve_path("uv").unwrap();
    let _ = doc.trigger(uv);
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "uv"))["label"], "Hello!");
}

#[test]
fn a_sort_by_the_component_an_input_names_follows_it() {
    let text = |i: &str| {
        let doc = load(&format!(
            r#"<mathInput name="i" prefill="{i}"/><p name="p"><sort sortByComponent="$i"><point>(0,5)</point><point>(-2,6)</point><point>(7,-3)</point></sort>|<sortIndices sortByComponent="$i"><point>(0,5)</point><point>(-2,6)</point><point>(7,-3)</point></sortIndices>|<sort sortByComponent="2.2"><point>(0,5)</point><point>(-2,6)</point></sort></p>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics().iter().all(|d| d.code == "doenet-a0003"
                || d.code == "cells-parameter-may-empty"
                || d.code == "cells-items-may-be-none"),
            "{:?}",
            doc.diagnostics()
        );
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    assert_eq!(
        text("1"),
        "(-2, 6), (0, 5), (7, -3)|2, 1, 3|(0, 5), (-2, 6)"
    );
    assert_eq!(
        text("2"),
        "(7, -3), (0, 5), (-2, 6)|3, 1, 2|(0, 5), (-2, 6)"
    );
}

#[test]
fn a_property_after_a_list_entry_is_the_entrys() {
    let text = |body: &str| {
        let doc = load(&format!(r#"<p name="p">{body}</p>"#)).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code == "doenet-w0267" || d.code == "doenet-a0003"),
            "{:?}",
            doc.diagnostics()
        );
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    // A boolean entry's text is `true` or `false`, a text.
    assert_eq!(
        text(
            r#"<list name="bl" type="boolean">true false</list>|$bl[1].text|$bl[2].text|<text>$bl[1].text</text>|$bl[2].value"#
        ),
        "true, false|true|false|true|false"
    );
    // A number's number is itself; a math's is its number, as a math.
    assert_eq!(
        text(
            r#"<sequence name="q" length="3"/>|$q[2].number|<mathList name="l">x 2/4</mathList>|$l[1].number|$l[2].number"#
        ),
        "1, 2, 3|2|x, 2/4|NaN|0.5"
    );
    assert_eq!(
        text(
            r#"<sequence name="s" length="3" from="1.23456" step="1.23456"/><cumulativeSum name="c">$s</cumulativeSum>|$c[2].value|$c[2].text|$c[2].latex|$c[2].number"#
        ),
        "1.23, 2.47, 3.71.23, 3.7, 7.41|3.7|3.7|3.7|3.7"
    );
}

#[test]
fn a_tallys_categories_are_its_whole_list() {
    let text = |body: &str| {
        let doc = load(&format!(r#"<p name="p">{body}</p>"#)).unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    // CORE-REQUESTS row 178: `categories` read whole is every category.
    assert_eq!(
        text(
            r#"<list type="text" name="fruit">apple fig apple pear fig apple</list>|<tally name="t">$fruit</tally>|$t.categories"#
        ),
        "apple, fig, apple, pear, fig, apple|3, 2, 1|apple, fig, pear"
    );
    assert_eq!(
        text(r#"<tally name="t" categories="a b">a b a</tally>|$t.categories|$t.categories[2]"#),
        "2, 1|a, b|b"
    );
}

#[test]
fn a_typed_list_of_one_repeat_lists_its_iterations() {
    let text = |src: &str| {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics().iter().all(|d| d.code == "doenet-w0267"),
            "{:?}",
            doc.diagnostics()
        );
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    // A written type keeps the typed list (CORE-REQUESTS row 175): its
    // entries are the iterations', counted, sorted and indexed.
    for l in ["list type=\"number\"", "numberList"] {
        let tag = l.split(' ').next().unwrap();
        assert_eq!(
            text(&format!(
                r#"<setup><{l} name="v"><repeatForSequence from="1" to="2" valueName="j"><number>$j*5</number></repeatForSequence></{tag}></setup><p name="p">$v|$v.numItems|<sortIndices>$v</sortIndices>|$v[2]</p>"#
            )),
            "5, 10|2|1, 2|10"
        );
    }
    // A collection before other items is read as it was, not refused.
    assert_eq!(
        text(
            r#"<div name="d"><number>3</number><number>4</number></div><collect name="cn" componentType="number" from="$d"/><p name="p"><list>$cn 7</list>|<list>7 $cn</list></p>"#
        ),
        "3, 4, 7|7, 3, 4"
    );
}

/// An extend's label is drawn as its source's `<label>`, markup and all;
/// one with `labelIsName` draws its `label` property, which a reader may
/// change (INHERITANCE-1.9, #2984).
#[test]
fn an_extends_label_is_drawn_as_its_sources_or_its_own_name() {
    let mut doc = load(
        r#"<textInput name="n" prefill="A"/><textInput name="ti"><label>T <q>$n</q></label></textInput><textInput name="t2" extend="$ti"/><p name="p">$t2.label</p>
           <graph><point name="A"><label>A</label></point><point name="C" extend="$A" labelIsName/><point name="H" extend="$C"/></graph><textInput name="th">$H.label</textInput>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let p = match element(&root, &v, &doc, "p") {
        Element::Component { children, .. } => children.clone(),
        Element::Error { .. } => panic!("an error box"),
    };
    let [Child::Element(l)] = &p[..] else {
        panic!("{p:?}")
    };
    let Element::Component {
        component_type: name,
        ..
    } = &root.elements[l]
    else {
        panic!("an error box")
    };
    assert_eq!(name, "label", "the source's label, with its markup");
    assert_eq!(props(element(&root, &v, &doc, "C"))["labelForGraph"], "C");
    let th = doc.resolve_path("th").unwrap();
    let id = doc.typed_text("P");
    doc.act(th, "updateImmediateValue", &[id]);
    doc.act(th, "updateValue", &[]);
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "C"))["labelForGraph"], "P");
    assert_eq!(props(element(&root, &v, &doc, "H"))["labelForGraph"], "P");
}

/// A point's `<label>` of one literal text, changed through an input
/// bound to it or to an extend's label, is drawn changed (#3398, #2984).
#[test]
fn a_label_changed_through_an_input_is_redrawn() {
    let mut doc = load(
        r#"<graph><point name="A"><label>A</label></point><point name="B" extend="$A"/></graph><textInput name="tb">$B.label</textInput>"#,
    )
    .unwrap();
    let (mut v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "A"))["labelForGraph"], "A");
    let tb = doc.resolve_path("tb").unwrap();
    let id = doc.typed_text("N");
    let tick = doc.act(tb, "updateImmediateValue", &[id]);
    v.after_tick(&doc, &tick);
    let tick = doc.act(tb, "updateValue", &[]);
    let diff = v.after_tick(&doc, &tick);
    for name in ["A", "B"] {
        let id = v.id_of(doc.resolve_path(name).unwrap()).unwrap();
        let state = diff.elements[&id].properties().unwrap();
        assert_eq!(state["labelForGraph"], "N", "{name}");
    }
}

/// A `prefillLatex` naming a `<math>` or an `<m>` shows, in the box, the
/// LaTeX the element writes, as a literal one shows as written; an `<m>`
/// that can't be read still shows its LaTeX, though the value is blank
/// (#2996).
#[test]
fn a_prefill_latex_naming_an_element_shows_its_latex() {
    let doc = load(
        r#"<math name="u" format="latex" hide>A \cup B</math><m name="um" hide>A \cup B</m><setup><m name="h">\frac{a}{b} \hat{f}(x)</m></setup>
           <mathInput name="a" prefillLatex="$u"/><mathInput name="b" prefillLatex="$um"/><mathInput name="c" prefillLatex="$h"/>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(props(element(&root, &v, &doc, "a"))["latex"], r"A \cup B");
    assert_eq!(props(element(&root, &v, &doc, "b"))["latex"], r"A \cup B");
    assert_eq!(
        props(element(&root, &v, &doc, "c"))["latex"],
        r"\frac{a}{b} \hat{f}(x)"
    );
}

/// An `<argMin>`'s and an `<argMax>`'s `renderMode` is drawn as a
/// `<math>`'s, and a `<periodicSet>` takes one (#2866); an `<indexOf>`
/// takes none, as the current core's, which is no math.
#[test]
fn an_arg_max_is_typeset_as_its_render_mode_says() {
    let doc = load(
        r#"<p><argMax name="a" renderMode="display">1 3 2</argMax>
           <argMin name="b">1 3 2</argMin>
           <indexOf name="i" target="3" renderMode="display">1 3</indexOf>
           <periodicSet name="s" offsets="1" period="2" renderMode="display"/></p>"#,
    )
    .unwrap();
    let unsupported: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-unsupported-attribute")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(unsupported.len(), 1, "{unsupported:?}");
    assert!(unsupported[0].contains("<indexOf>"), "{unsupported:?}");
    let (v, root) = view(&doc, DisplayFlags::default());
    let a = props(element(&root, &v, &doc, "a"));
    assert_eq!(a["latex"], Value::from("2"));
    assert_eq!(a["renderMode"], Value::from("display"));
    let b = props(element(&root, &v, &doc, "b"));
    assert_eq!(b["renderMode"], Value::from("inline"));
}

#[test]
fn a_generated_entrys_hide_and_an_entrys_value_index() {
    let text = |body: &str| {
        let doc = load(&format!(r#"<p name="p">{body}</p>"#)).unwrap();
        let p = doc.resolve_path("p").unwrap();
        let codes: Vec<String> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code != "doenet-w0267")
            .map(|d| d.code.to_string())
            .collect();
        (doc.rendered_text(p), codes)
    };
    // An entry a list makes from its own text has no hide attribute: its
    // hide is false, and its hidden is the list's (#4378, LISTS-1.4).
    assert_eq!(
        text(
            r#"<sequence name="s" from="1" to="2"/><list name="ml" type="math" hide>1 2</list><sort name="st" hide>2 1</sort>|$s[1].hide $s[1].hidden|$ml[1].hide $ml[1].hidden $st[1].hide $st[1].hidden"#
        ),
        ("1, 2|false false|false true false true".into(), vec![])
    );
    // An entry that is a component is that component; an entry of a
    // typed list holding a component is not read as false.
    assert_eq!(
        text(r#"<list name="l"><math hide>1</math><math>2</math></list>|$l[1].hide|$l[2].hide"#),
        ("2|true|false".into(), vec![])
    );
    // A reference written before an element adds entries before it: an
    // index is no place among the elements (#2982).
    let (shown, _) = text(
        r#"<list name="h">1 2 3</list><list name="l"><math>0</math> $h <math>9</math></list>|$l[1]|$l[2]|$l[3]|$l[4]|$l[5]"#,
    );
    assert!(shown.ends_with("|0|1|2|3|9"), "{shown}");
    // An index counted to a component written with its own `hide` names
    // it, hidden while it is, after a reference whose entries are fixed
    // too (#2982); one only the run knows is refused.
    let (shown, codes) = text(
        r#"<list name="h" hide>1 2 3</list><list name="l"><math>0</math> $h <math hide>9</math></list>|$l[2]|$l[4]|$l[5]|"#,
    );
    assert!(
        shown.ends_with("|1|3||") && codes.is_empty(),
        "{shown} {codes:?}"
    );
    let (_, codes) = text(
        r#"<numberInput name="n" value="2"/><list name="l"><math>0</math> <math hide>9</math></list>|$l[$n]"#,
    );
    assert!(codes.iter().any(|c| c == "cells-unsupported"), "{codes:?}");
    let (shown, codes) =
        text(r#"<mathList name="ml"><math hide>2</math> 3</mathList>|$ml[1].hide"#);
    assert!(
        shown.ends_with("|true") && codes.is_empty(),
        "{shown} {codes:?}"
    );
    // An entry of a sort of references has its source's own hide
    // (INHERITANCE-2.4, #4502); one of a collection's is refused, not read
    // as false.
    let (shown, codes) = text(
        r#"<math name="a" hide>1</math><math name="b">2</math><sort name="s">$a $b</sort>|$s[1].hide"#,
    );
    assert!(
        shown.ends_with("|true") && codes.is_empty(),
        "{shown} {codes:?}"
    );
    let (_, codes) = text(
        r#"<section name="c"><math hide>1</math><math>2</math></section><sort name="s"><collect from="$c" componentType="math"/></sort>|$s[1].hide"#,
    );
    assert!(
        codes.iter().any(|c| c == "cells-path-too-deep"),
        "{codes:?}"
    );
    // An entry of a sort or shuffle of bare literals is a math (a number
    // where each piece is one): its text, LaTeX, value and number
    // (#4378).
    assert_eq!(
        text(
            r#"<sort name="s">3 1 2</sort><sort name="m">x/y b</sort>|$s[1].text $s[2].latex $s[3].value $s[1].number|$m[1].text $m[2].latex $m[2].number"#
        ),
        ("1, 2, 3b, x/y|1 2 3 1|b \\frac{x}{y} NaN".into(), vec![])
    );
    // An entry's value is the entry: an index after it indexes inside it,
    // as one after the entry does (#4378, LISTS-2.3).
    assert_eq!(
        text(
            r#"<number name="one">1</number><list name="tl" type="math">(1,2) (3,4)</list><list name="tm" type="math">((1,2),(3,4)) 5</list>|$tl[2].value[1]|$tl[2].value[$one]|$tm[1].value[2][1]|$tl[1].value"#
        ),
        (
            "1(1, 2), (3, 4)((1, 2), (3, 4)), 5|3|3|3|(1, 2)".into(),
            vec![]
        )
    );
}

#[test]
fn a_vector_list_entrys_displacement_is_the_entry() {
    // An entry of a list of vectors is its displacement (#4378): read
    // and written as the entry, and a vector's own name after it.
    let mut doc = load(
        r#"<p name="p"><list name="vl" type="vector">(1,2) <vector>(3,4)</vector></list>|$vl[1].displacement|$vl[2].displacement.x|$vl[2].x</p><updateValue name="u" target="$vl[1].displacement" newValue="(5,6)"/><updateValue name="w" target="$vl[2].displacement" newValue="(7,8)"/>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "(1, 2), (3, 4)|(1, 2)|3|3");
    for name in ["u", "w"] {
        let u = doc.resolve_path(name).unwrap();
        doc.act(u, "updateValue", &[]);
    }
    assert_eq!(doc.rendered_text(p), "(5, 6), (7, 8)|(5, 6)|7|7");
}

/// The blank past a capped list's count is one constant no component owns:
/// a list in a `<setup>` whose `fixed` is held doesn't hold it, so a load
/// with a reference to a `fixed` anywhere builds (CORE-REQUESTS row 182).
#[test]
fn a_held_capped_list_in_a_setup_loads() {
    let doc = load(
        r#"<mathInput name="n" prefill="2"/><setup><sequence name="src" length="$n" from="1.5"/><sortIndices name="s">$src</sortIndices></setup><p name="p">$s[2]|$n.fixed</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "2|false");
}

#[test]
fn a_region_between_curves_sends_what_its_prefigure_drawing_reads() {
    let doc = load(
        r#"<graph>
<function name="f">x^2</function>
<function name="g" variables="t">2t+1</function>
<regionBetweenCurves name="r" boundaryValues="3 -1">$f $g</regionBetweenCurves>
</graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let p = props(element(&root, &view, &doc, "r"));
    assert_eq!(p["haveFunctions"], Value::Bool(true));
    assert_eq!(p["flipFunctions"], Value::Bool(false));
    assert_eq!(p["boundaryValues"], serde_json::json!([3.0, -1.0]));
    assert_eq!(
        p["fDefinitions"],
        serde_json::json!([
            { "functionType": "formula", "formula": ["^", "x", 2], "variables": ["x"] },
            { "functionType": "formula", "formula": ["+", ["*", 2, "t"], 1], "variables": ["t"] },
        ])
    );
}

#[test]
fn a_flipped_region_between_curves_says_so() {
    let doc = load(
        r#"<graph>
<function name="f">x^2</function>
<function name="g">x</function>
<regionBetweenCurves name="r" flipFunctions>$f $g</regionBetweenCurves>
</graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let p = props(element(&root, &view, &doc, "r"));
    assert_eq!(p["flipFunctions"], Value::Bool(true));
    assert_eq!(p["boundaryValues"], serde_json::json!([0.0, 1.0]));
}

/// A count of a capped list (ADR 0129) is its live length, not one; a
/// typed list of an `<indexOf>` or `<searchSorted>` of a target whose
/// count is a cell, settled as a list of positions after the lists, is
/// the capped list of its type, and its positions past the count are
/// blanks (lists.md, `$which`).
#[test]
fn a_capped_list_of_positions_counts_and_lists_its_entries() {
    let doc = load(
        r#"<mathInput name="n" prefill="3"/><setup><sequence name="d" from="40" step="40" length="$n"/><cumulativeSum name="cs">$d</cumulativeSum><searchSorted name="ss" target="$d">50 100</searchSorted></setup><p name="p"><count>$cs</count> <count>$ss</count> <count>$ss 5</count> <count>$cs.numComponents</count>|<list type="number">$ss</list>|<list type="text">$ss</list>|<list>$ss</list></p><mathInput name="m" prefill="1"/><setup><sequence name="e" from="40" step="40" length="$m"/><searchSorted name="se" target="$e">50 100</searchSorted></setup><p name="q">$se|$se[2]</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "3 3 4 1|1, 2, 3|1, 2, 3|1, 2, 3");
    // A position past the live count is a blank, not where a missing
    // target would go.
    let q = doc.resolve_path("q").unwrap();
    assert_eq!(doc.rendered_text(q), "1|＿");
    // `$se[2]` names nothing while `m` is below 2: an info (DIAGNOSTICS-2.9).
    assert!(
        doc.diagnostics().iter().all(|d| [
            "doenet-a0003",
            "cells-parameter-may-empty",
            "doenet-i0054"
        ]
        .contains(&d.code)),
        "{:?}",
        doc.diagnostics()
    );
}

#[test]
fn a_chart_sends_its_values_and_the_attributes_its_prefigure_drawing_reads() {
    let doc = load(
        r#"<number name="n">7</number>
<chart name="c" type="bar" legend="false" legendPosition="upperLeft" layout="Stacked">4 $n <math>1/2</math></chart>
<chart name="d" type="pie"><number>1</number></chart>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let p = props(element(&root, &view, &doc, "c"));
    assert_eq!(p["values"], serde_json::json!([4.0, 7.0, 0.5]));
    assert_eq!(p["legend"], Value::Bool(false));
    assert_eq!(p["legendPosition"], Value::from("upperleft"));
    assert_eq!(p["layout"], Value::from("stacked"));
    assert!(!p.contains_key("displayValues"));
    assert!(!p.contains_key("closed"));
    let d = props(element(&root, &view, &doc, "d"));
    assert_eq!(d["values"], serde_json::json!([1.0]));
    assert!(!d.contains_key("legend"));
}

/// A vector outside a graph whose coordinate is held as math (a
/// sequence's entry) shows that math, not the handle as a number.
#[test]
fn a_vectors_math_coordinate_shows_its_latex() {
    let doc = load(
        r#"<setup><sequence name="l" length="1"/></setup><p><vector name="v">($l, 7)</vector></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &v, &doc, "v"))["latex"],
        r"\left( 1, 7 \right)"
    );
}

/// A property after an index into a sort or a shuffle of components is
/// its `k`-th entry's, the child the run puts there, not its `k`-th
/// child's (#4502): a math's value, text and LaTeX of one of maths,
/// numbers and lists of them; refused where it isn't read so (`hide`).
#[test]
fn a_property_after_an_index_into_a_sort_of_components_is_the_entrys() {
    let doc = load(
        r#"<p><sort name="s"><number>3</number><number>1</number><mathList>4 2</mathList></sort></p><p name="p">$s[1] $s[1].latex $s[2].text $s[3].value $s[4].number</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1 1 2 3 4");
    // No child writes a hide: each entry it shows is shown.
    let doc = load(
        r#"<p><sort name="s"><mathList>3 1</mathList><number>7</number></sort></p><p name="p">$s[1].hide $s[3].hidden</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "false false");
    // A child writes its hide: an entry's hide is the child the run puts
    // there, its own, and its hidden whether it is hidden (#2982).
    let doc = load(
        r#"<p><sort name="s"><math>3</math><math hide>1</math></sort></p><p name="p">$s[1].hide $s[1].hidden $s[2].hide $s[2].hidden</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code != "doenet-a0003")
        .map(|d| d.code.to_string())
        .collect();
    assert!(codes.is_empty(), "{codes:?}");
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "true true false false");
    // An entry of a list written in it has the entry's own hide (#4502);
    // of a list of elements and text, whose entries it can't tell apart,
    // refused, not read as false.
    let doc = load(
        r#"<p><sort name="s"><mathList><math hide>2</math></mathList><number>7</number></sort></p><p name="p">$s[1].hide</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "true");
    let doc = load(
        r#"<p><sort name="s"><mathList><math hide>2</math> 3</mathList><number>7</number></sort></p><p name="p">$s[1].hide</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-path-too-deep"),
        "{:?}",
        doc.diagnostics()
    );
}

/// A value in a graph that a reference made, not written, says so: its
/// PreFigure drawing orders it after what is written (#2925).
#[test]
fn a_reference_in_a_graph_says_it_was_made_by_one() {
    let doc = load(
        r#"<setup><point name="P">(3,4)</point></setup>
<graph name="g"><point name="Q">(1,2)</point>$P<list>$P (5,6)</list></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert!(
        props(element(&root, &v, &doc, "Q"))
            .get("madeByReference")
            .is_none()
    );
    let Element::Component { children, .. } = element(&root, &v, &doc, "g") else {
        panic!("a graph");
    };
    let made: Vec<bool> = children
        .iter()
        .filter_map(|c| match c {
            Child::Element(e) => {
                Some(props(&root.elements[e]).get("madeByReference") == Some(&Value::Bool(true)))
            }
            Child::Text(_) => None,
        })
        .collect();
    // The reference in the graph says so; those in its list do not.
    assert_eq!(made[..2], [false, true]);
    assert!(made[2..].iter().all(|m| !m), "{made:?}");
}

/// An entry's hide and hidden: a computed list's (a `<cumulativeSum>`'s)
/// are the list's own; a typed list of references, each to one value,
/// reads its `k`-th one's; a vector list's entry `value` is its
/// displacement, by index too (stream 14's reds of 167269889 and 482edbac5).
#[test]
fn an_entrys_hide_by_its_source_and_a_vector_entrys_value() {
    let doc = load(
        r#"<setup><math name="a" hide>1</math><math name="b">2</math><sequence name="q" length="3"/><cumulativeSum name="c">$q</cumulativeSum></setup><mathList name="l">$a $b</mathList><list name="vl" type="vector">(1,2) (3,4)</list><p name="p">$l[1].hide $l[1].hidden $l[2].hide $l[2].hidden|$c[2].hide $c[2].hidden|$vl[2].value[1] $vl[2].value</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(
        doc.rendered_text(p),
        "true true false false|false false|3 (3, 4)"
    );
    // An entry after a sequence among other items, its place found from
    // the sequence's count (#3847).
    let doc = load(
        r#"<mathInput name="k" prefill="2"/><p><list name="s" type="number"><number>1</number><sequence length="$k"/><number>7</number></list></p><p name="p">$s[4]</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code != "doenet-a0003" && d.code != "cells-parameter-may-empty")
        .map(|d| d.code.to_string())
        .collect();
    // `$s[4]` names nothing while `k` is below 2 (DIAGNOSTICS-2.9).
    assert_eq!(codes, ["doenet-i0054"]);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "7");
}

/// A list written as nothing but an `extend` (or `copy`) of a repeat is
/// the list of the repeat's values, indexed by entry, as `<list>$r</list>`
/// is, and so is a copy of it (#3015, copies.md).
#[test]
fn a_list_extending_a_repeat_is_indexed_by_its_values() {
    let doc = load(
        r#"<setup><repeat name="r" for="1 2" valueName="v"><math>2$v</math></repeat></setup><p><list name="e" extend="$r"/></p><p><list name="c" copyWithState="$e"/></p><p><mathList name="m" copy="$r"/></p><p name="p">$e[1]|$e[2]|$c[1]|$m[2]</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    // Each as written (math.content, VALUES-1.1), as the repeat shows it.
    // The copyWithState pastes a repeat of its own, from the repeat's
    // values (COPIES-1.9, #3015, #5896).
    assert_eq!(doc.rendered_text(p), "2 * 1|2 * 2|2 * 1|2 * 2");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-no-entry" && d.code != "cells-unsupported")
    );
}

/// A repeat written in a typed list whose iterations are each a bare
/// reference: each iteration is an entry of the list's type, as
/// `<number extend="$ns[$j]"/>` would be; a repeat named by a reference
/// with such iterations is refused, not one wrong entry (a NaN); and an
/// `<indexOf>` reads a capped list's live entries as its operands, so
/// row 175's repro (without its constraint) draws its points
/// (CORE-REQUESTS row 175).
#[test]
fn a_typed_list_reads_a_repeat_of_bare_references_by_iteration() {
    let doc = load(
        r#"<numberList name="ns">3 1 2</numberList><mathInput name="k" prefill="2"/><setup><numberList name="vals"><repeatForSequence from="1" to="3" valueName="j">$ns[$j]</repeatForSequence></numberList><list type="math" name="cap"><repeatForSequence from="1" to="$k" valueName="j">$ns[$j]</repeatForSequence></list><repeatForSequence name="r" from="1" to="3" valueName="j">$ns[$j]</repeatForSequence><sequence name="idx" from="1" to="3"/><sortIndices name="perm">$vals</sortIndices><indexOf name="pos" target="$idx">$perm</indexOf></setup><p name="p">$vals|$vals[2]|$cap|$cap[3]|$perm|$pos</p><p><numberList name="nl">$r</numberList></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(
        doc.rendered_text(p),
        "3, 1, 2|1|3, 1|\u{ff3f}|2, 3, 1|3, 1, 2"
    );
    let unsupported: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-unsupported")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(unsupported.len(), 1, "{unsupported:?}");
    assert!(unsupported[0].contains("bare reference"));
    let doc = load(
        r#"<numberList name="ns">1 2 3</numberList><graph><shortDescription>g</shortDescription><repeatForSequence from="1" to="3" indexName="i" name="Ps"><point name="P">($ns[$i], <number fixed>$pos[$i]</number>)</point></repeatForSequence></graph><setup><numberList name="vals"><repeatForSequence from="1" to="3" valueName="j">$Ps[$j].P.x</repeatForSequence></numberList><sequence name="idx" from="1" to="3"/><sortIndices name="perm">$vals</sortIndices><indexOf name="pos" target="$idx">$perm</indexOf></setup><p name="p">$vals|$pos|$Ps[3].P</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1, 2, 3|1, 2, 3|(3, 3)");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "doenet-e0005" && !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
}

#[test]
fn a_graph_sends_its_annotations_and_keeps_those_whose_ref_names_nothing() {
    // CORE-REQUESTS row 188: an annotation's texts and settings are
    // outputs, sent on its graph as the nesting a screen reader walks; one
    // whose `ref` names nothing is sent with no target, for the renderer to
    // drop alone, beside the others.
    let mut doc = load(
        r#"<point name="Q">(3,3)</point>
        <graph name="g"><point name="P">(1,2)</point>
        <annotations>
          <annotation ref="$g" text="the figure" circular>
            <annotation name="a" ref="$P" text="P at $P.x" speech="a point" sonify/>
            <annotation ref="$nothere" text="b"/>
            <annotation text="no ref"/>
          </annotation>
        </annotations></graph>"#,
    )
    .unwrap();
    let (mut v, root) = view(&doc, DisplayFlags::default());
    let g = element_id(&root, &v, &doc, "g");
    let p = element_id(&root, &v, &doc, "P");
    let node = |text: &str, ref_id: Option<u32>, written: bool, children: Value| {
        serde_json::json!({
            "text": text,
            "speech": if text == "P at 1" { "a point" } else { "" },
            "sonify": text == "P at 1",
            "circular": text == "the figure",
            "hasRefAttribute": written,
            "refResolutions": ref_id
                .map(|id| vec![serde_json::json!({ "componentIdx": id, "unresolvedPath": null })])
                .unwrap_or_default(),
            "children": children,
        })
    };
    let want = serde_json::json!([node(
        "the figure",
        Some(g),
        true,
        serde_json::json!([
            node("P at 1", Some(p), true, serde_json::json!([])),
            node("b", None, true, serde_json::json!([])),
            node("no ref", None, false, serde_json::json!([])),
        ]),
    )]);
    assert_eq!(props(&root.elements[&g])["annotations"], want);

    // A text that reads a value is sent again when the value changes.
    let x = doc.prop_cells(doc.resolve_path("P").unwrap(), "x").unwrap()[0];
    let tick = doc.request(&[Request {
        cell: x,
        value: 5.0,
    }]);
    let diff = v.after_tick(&doc, &tick);
    let changed = &diff.elements[&g];
    let sent = match (&changed.properties(), &changed.element()) {
        (Some(state), _) => state["annotations"].clone(),
        (None, Some(whole)) => props(whole)["annotations"].clone(),
        _ => panic!("the graph's annotations change"),
    };
    assert_eq!(sent[0]["children"][0]["text"], Value::from("P at 5"));

    // A graph with no <annotations> sends none.
    let doc = load(r#"<graph name="g"><point>(1,2)</point></graph>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert!(!props(element(&root, &v, &doc, "g")).contains_key("annotations"));
}

/// A field's function of two inputs sends its domain, an interval per
/// input, which narrows the lattice (CORE-REQUESTS row 194), whether
/// written on its formula or on the function it names.
#[test]
fn a_fields_function_of_two_inputs_sends_its_domain() {
    let doc = load(
        r#"<graph><slopeField name="s"><function variables="x y" domain="[0,5) (-2,2]">x y</function></slopeField>
           <slopeField name="t">x y</slopeField>
           <function name="f" variables="x y" domain="(-inf, inf) [0, inf)">(1, sqrt(y))</function>
           <vectorField name="v">$f</vectorField></graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let domain =
        |name: &str| props(element(&root, &view, &doc, name))["fDefinitions"][0]["domain"].clone();
    let (inf, neg) = (
        serde_json::json!({ "$": "Inf" }),
        serde_json::json!({ "$": "-Inf" }),
    );
    assert_eq!(
        domain("s"),
        serde_json::json!([
            ["interval", ["tuple", 0, 5], ["tuple", true, false]],
            ["interval", ["tuple", -2, 2], ["tuple", false, true]]
        ])
    );
    let whole = serde_json::json!(["interval", ["tuple", neg, inf], ["tuple", false, false]]);
    assert_eq!(domain("t"), serde_json::json!([whole, whole]));
    assert_eq!(
        domain("v"),
        serde_json::json!([
            whole,
            ["interval", ["tuple", 0, inf], ["tuple", true, false]]
        ])
    );
}

/// A curve's function has its domain, too, where a written `parMin` and
/// `parMax` are drawn in its place and nothing else reads it: a load that
/// leaves out what nothing reads keeps it.
#[test]
fn a_curve_s_function_has_its_domain_beside_a_written_range() {
    for tag in ["curve", "equilibriumCurve"] {
        let doc = load(&format!(
        r#"<graph><{tag} name="c" parMin="-10" parMax="10"><function domain="(-1,1)">x^2</function></{tag}></graph>"#
    ))
    .unwrap();
        let (view, root) = view(&doc, DisplayFlags::default());
        assert_eq!(
            props(element(&root, &view, &doc, "c"))["fDefinitions"][0]["domain"],
            serde_json::json!([["interval", ["tuple", -1.0, 1.0], ["tuple", false, false]]]),
            "{tag}"
        );
    }
}

/// A field's function that is no formula sends its kind, as the current
/// core's `definitionType`, which no renderer evaluates; its outputs
/// written are its own (CORE-REQUESTS row 194).
#[test]
fn a_fields_function_sends_its_kind_and_its_written_outputs() {
    let doc = load(
        r#"<function name="g" through="(0,0) (1,1) (2,0)"/>
           <piecewiseFunction name="h"><function domain="(-inf, 0]">x</function><function domain="(0, inf)">-x</function></piecewiseFunction>
           <graph><slopeField name="a"><function through="(0,0) (1,1) (2,0)"/></slopeField>
           <slopeField name="b">$g</slopeField>
           <slopeField name="c">$h</slopeField>
           <slopeField name="d"><function numOutputs="1">x + y</function></slopeField>
           <vectorField name="e"><function through="(0,0) (1,1) (2,0)"/></vectorField>
           <slopeField name="f">y - x</slopeField>
           <slopeField name="i"><piecewiseFunction><function domain="(-inf, 0]">x</function><function domain="(0, inf)">-x</function></piecewiseFunction></slopeField>
           <regionBetweenCurves name="r" boundaryValues="0 2">$g<function>x</function></regionBetweenCurves>
           <regionBetweenCurves name="q" boundaryValues="0 2">$h<function>x</function></regionBetweenCurves></graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let kind = |name: &str| {
        let p = props(element(&root, &view, &doc, name));
        let defs = p["fDefinitions"].as_array().unwrap().clone();
        (
            p["haveFunction"].as_bool().unwrap(),
            defs.iter()
                .map(|d| d["functionType"].as_str().unwrap().to_string())
                .collect::<Vec<_>>(),
        )
    };
    let one = |k: &str| (true, vec![k.to_string()]);
    assert_eq!(kind("a"), one("interpolated"));
    assert_eq!(kind("b"), one("interpolated"));
    assert_eq!(kind("c"), one("piecewise"));
    assert_eq!(kind("d"), one("formula"));
    assert_eq!(kind("e"), (false, vec![]));
    assert_eq!(kind("f"), one("formula"));
    assert_eq!(kind("i"), one("piecewise"));
    let types = |name: &str| {
        props(element(&root, &view, &doc, name))["fDefinitions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["functionType"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(types("r"), ["interpolated", "formula"]);
    assert_eq!(types("q"), ["piecewise", "formula"]);
    let d = props(element(&root, &view, &doc, "d"));
    assert_eq!(d["fDefinitions"][0]["numOutputs"], 1.0);
    assert_eq!(
        d["fDefinitions"][0]["formula"],
        serde_json::json!(["+", "x", "y"])
    );
}

/// Ones that aren't its formula's are an error at them, and read as not
/// written: the field has a function of two (function.outputs, #5968).
#[test]
fn a_fields_function_has_its_formulas_outputs() {
    for (field, written, formula, have) in [
        ("slopeField", "1", "(x, y)", false),
        ("slopeField", "2", "x + y", true),
        ("vectorField", "1", "(x, y)", true),
        ("vectorField", "2", "x + y", false),
    ] {
        let doc = load(&format!(
            r#"<graph><{field} name="d"><function numOutputs="{written}">{formula}</function></{field}></graph>"#
        ))
        .unwrap();
        let (view, root) = view(&doc, DisplayFlags::default());
        let d = props(element(&root, &view, &doc, "d"));
        assert_eq!(d["haveFunction"], have, "{field} {written}");
        let codes: Vec<&str> = (doc.diagnostics().iter().map(|d| d.code))
            .filter(|c| *c != "doenet-a0001")
            .collect();
        let mut expected = vec!["cells-bad-attribute-value"];
        if !have {
            expected.push("doenet-w0122");
        }
        assert_eq!(codes, expected, "{field} {written}");
    }
}

/// A region with fewer than two functions has none and draws nothing, a
/// warning at it (#5235); with more, it is between its first two.
#[test]
fn a_region_with_fewer_than_two_functions_has_none() {
    let doc = load(
        r#"<graph><regionBetweenCurves name="a" boundaryValues="0 2"><function>x^2</function></regionBetweenCurves>
           <regionBetweenCurves name="b" boundaryValues="0 2"></regionBetweenCurves>
           <regionBetweenCurves name="c" boundaryValues="0 2"><function>x^2</function><function>x</function><function>1</function></regionBetweenCurves>
           <point name="p" x="1" y="5"><constrainTo>$a</constrainTo></point></graph>"#,
    )
    .unwrap();
    let codes: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code)
        .collect();
    // c's third function is ignored, a warning at it (#5247).
    assert_eq!(
        codes,
        [
            "cells-region-needs-two-functions",
            "cells-region-needs-two-functions",
            "cells-region-extra-function"
        ]
    );
    let (view, root) = view(&doc, DisplayFlags::default());
    for (name, have, defs) in [("a", false, 0), ("b", false, 0), ("c", true, 2)] {
        let p = props(element(&root, &view, &doc, name));
        assert_eq!(p["haveFunctions"], have, "{name}");
        assert_eq!(p["fDefinitions"].as_array().unwrap().len(), defs, "{name}");
    }
}

/// An endpoint's and an equilibrium point's coordinates shown in text are
/// their LaTeX: their count of coordinates, read by the view, is kept
/// through pruning (PreTeXt reference/endpoint.mdx).
#[test]
fn an_endpoints_coordinates_in_text_show_as_latex() {
    let doc = load(
        r#"<graph><endpoint name="ep" x="-2" y="4"/><equilibriumPoint name="eq" x="1" y="3"/></graph>
           <p name="a">$ep.coords</p><p name="b">$eq.coords</p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    for (p, want) in [
        ("a", "\\left( -2, 4 \\right)"),
        ("b", "\\left( 1, 3 \\right)"),
    ] {
        let Element::Component { children, .. } = element(&root, &view, &doc, p) else {
            panic!("{p} is an element");
        };
        let Some(Child::Element(copy)) = children.first() else {
            panic!("{p} shows its copy");
        };
        let Element::Component {
            properties: data_props,
            ..
        } = &root.elements[copy]
        else {
            panic!("{p}'s copy is an element");
        };
        assert_eq!(data_props["coordsLatex"], Value::from(want), "{p}");
    }
}

/// A chart's `<title>` is no value, and its `<series>` are sent as series,
/// each its values, its label and its style: its own number, else the
/// chart's and one more for each series before it (CORE-REQUESTS row 199).
#[test]
fn a_chart_sends_its_series_and_no_title_as_a_value() {
    let doc = load(
        r#"<chart name="c" type="bar" categories="a b c" decorative><title>x</title>3 5 2</chart>
           <chart name="s" type="bar" decorative><series styleNumber="3">3 5 2</series><series><label>B</label>1 2 3</series><series>4</series></chart>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let props = |name: &str| match element(&root, &view, &doc, name) {
        Element::Component {
            properties: data_props,
            ..
        } => data_props.clone(),
        Element::Error { .. } => panic!("{name} is an error"),
    };
    let c = props("c");
    assert_eq!(c["values"], serde_json::json!([3.0, 5.0, 2.0]));
    assert!(!c.contains_key("series"));
    let s = props("s");
    let series = s["series"].as_array().unwrap();
    let summary: Vec<_> = series
        .iter()
        .map(|x| {
            (
                x["label"].clone(),
                x["values"].clone(),
                x["styleNumber"].clone(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("".into(), serde_json::json!([3.0, 5.0, 2.0]), 3.0.into()),
            ("B".into(), serde_json::json!([1.0, 2.0, 3.0]), 2.0.into()),
            ("".into(), serde_json::json!([4.0]), 3.0.into()),
        ]
    );
    assert_ne!(series[0]["selectedStyle"], series[1]["selectedStyle"]);
    assert_eq!(series[0]["selectedStyle"], series[2]["selectedStyle"]);
}

#[test]
fn a_list_reads_a_collect_of_texts_as_its_entries() {
    // #3847: a collect of texts or booleans named whole in a list is its
    // items, of the type it gathers, before other items too (points: `collect_points.rs`). A paragraph's text nothing names warns of nothing.
    let doc = load(
        r#"<section name="s"><text>apple</text><text>fig</text><boolean>true</boolean><math displayDigits="5">3.14159</math></section><setup><collect componentType="text" from="$s" name="ct" /><collect componentType="boolean" from="$s" name="cb" /></setup><p name="a"><list name="ul">$ct</list>|$ul[2]|<list>kiwi $ct</list>|<list>false $cb</list>|<count>$ul</count></p><p name="b"><list>$ct kiwi</list></p><text>$ct</text>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(
        doc.rendered_text(a),
        "apple, fig|fig|kiwi, apple, fig|false, true|2"
    );
    let unsupported: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-"))
        .map(|d| d.message.clone())
        .collect();
    assert!(unsupported.is_empty(), "{unsupported:?}");
    let b = doc.resolve_path("b").unwrap();
    assert_eq!(doc.rendered_text(b), "apple, fig, kiwi");
    let doc = load(
        r#"<section name="s"><number displayDigits="5">3.14159</number><number>4</number></section><p name="a"><collect componentType="number" from="$s" name="cn" /></p><text>$cn</text>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
}

#[test]
fn a_hidden_list_written_or_named_in_a_list_keeps_its_entries_hidden() {
    // #4278: a hidden list's reference, and a hidden list written in a
    // list, keep their entries' places but aren't drawn; an extend with
    // hide false is; a copy of the list keeps them hidden.
    let doc = load(
        r#"<list name="h" type="boolean" hide>true true false</list>
        <p name="b"><list name="l" type="boolean"><boolean>false</boolean> $h <boolean hide>true</boolean> <list extend="$h" hide="false"/></list></p>
        <p name="c"><list extend="$l" maxNumber="6"/></p>
        <mathList name="m"><mathList hide>1</mathList> 2</mathList>
        <p name="d"><mathList copy="$m"/></p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let count = |name: &str, tag: &str| {
        let id = element_id(&root, &view, &doc, name);
        let mut n = 0;
        let mut stack = vec![id];
        while let Some(id) = stack.pop() {
            if let Element::Component {
                component_type: name,
                children,
                ..
            } = &root.elements[&id]
            {
                n += usize::from(name == tag);
                stack.extend(children.iter().filter_map(|c| match c {
                    Child::Element(e) => Some(*e),
                    Child::Text(_) => None,
                }));
            }
        }
        n
    };
    assert_eq!(count("b", "boolean"), 4);
    assert_eq!(count("c", "boolean"), 2);
    assert_eq!(count("m", "math"), 1);
    assert_eq!(count("d", "math"), 1);
}

#[test]
fn a_text_reads_a_collect_of_texts_and_a_paragraph_a_texts_words() {
    // #3847: a `<text>` of a collect of texts or booleans is its items
    // joined, as many as it gathers; a `<p>` holding a text's words has
    // a text a reference can read.
    let doc = load(
        r#"<mathInput name="mi" prefill="2"/>
        <section name="s"><repeatForSequence from="1" to="$mi" valueName="v"><text>a$v</text></repeatForSequence><boolean>true</boolean></section>
        <collect name="ct" from="$s" componentType="text"/><collect name="cb" from="$s" componentType="boolean"/>
        <p name="p"><text>$ct</text>|<text>$ct kiwi</text>|<text>$cb</text></p>
        <text name="t">one two</text><p name="w">$t.words</p><text name="u">$w.text</text><p name="q">$u</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "a1, a2|a1, a2 kiwi|true"
    );
    assert_eq!(
        doc.rendered_text(doc.resolve_path("q").unwrap()),
        "one, two"
    );
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| {
            (d.code.starts_with("cells-") && d.code != "cells-parameter-may-empty")
                || d.code == "doenet-w0203"
        })
        .map(|d| d.code)
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

/// A reference to an iteration that holds several components (`$s[2]`)
/// shows them, as a group extending it does (#4586), and so does a
/// repeat's item that stands for one (`$d` over a repeat, #3825). One past
/// the iterations the DoenetML fixes is still an error, not a blank.
#[test]
fn a_reference_to_an_iteration_of_several_shows_its_components() {
    let shown = |src: &str| {
        let doc = load(src).unwrap();
        let codes: Vec<&str> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code.starts_with("cells-"))
            .map(|d| d.code)
            .collect();
        (doc.rendered_text(doc.resolve_path("p").unwrap()), codes)
    };
    let (text, codes) = shown(
        r#"<setup><repeat name="s" for="1 2" valueName="k"><math>$k</math><text>z</text></repeat></setup><p name="p">[$s[2]] [$s[1]]</p>"#,
    );
    assert_eq!((text.as_str(), codes.len()), ("[2z] [1z]", 0), "{codes:?}");
    let (text, codes) = shown(
        r#"<setup><repeat name="s" for="1 2" valueName="k"><math name="P">$k</math><text>z</text></repeat></setup><p name="p"><repeat for="$s" valueName="d">[$d / $d.P]</repeat></p>"#,
    );
    assert_eq!(
        (text.as_str(), codes.len()),
        ("[1z / 1], [2z / 2]", 0),
        "{codes:?}"
    );
    let (_, codes) = shown(
        r#"<setup><repeat name="s" for="1 2" valueName="k"><math>$k</math><text>z</text></repeat></setup><p name="p">[$s[3]]</p>"#,
    );
    assert!(!codes.is_empty(), "past the end is loud");
}

#[test]
fn a_text_entry_the_doenetml_fixes_holding_a_comma_is_an_info_at_its_list() {
    // #4653: one `doenet-i0065` at the outermost list for each entry it
    // fixes that holds a comma; none in a setup, in a list written
    // `asList="false"`, for text a list of maths converts, or for a comma
    // in brackets, which keep the entry together (LISTS-1.8, #5979).
    let doc = load(
        r#"<p><list type="text">f(a, b) g hello</list></p>
        <p><list type="text"><text>red, green</text> blue <text>red, green</text></list></p>
        <p><sort><text>b, c</text><text>a</text></sort></p>
        <p><list><list type="text"><text>e, f</text></list> g</list></p>
        <setup><list name="l" type="text"><text>a, b</text></list></setup>
        <p><list asList="false"><text>q, r</text></list></p>
        <p><list type="math"><text>1, 2</text></list></p>"#,
    )
    .unwrap();
    let mut found: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0065")
        .map(|d| d.message.split('`').nth(1).unwrap_or("").to_string())
        .collect();
    found.sort();
    assert_eq!(found, ["b, c", "e, f", "red, green"]);
}

/// So it is at a reference that shows a list of a `<setup>` or a choice
/// input's `choiceTexts`, naming no tag, and at a list made from one; none
/// in a list shown without commas (LISTS-1.8, #4653).
#[test]
fn a_text_entry_holding_a_comma_is_an_info_where_a_reference_shows_its_list() {
    let doc = load(
        r#"<setup><list name="l" type="text"><text>a, b</text> c</list></setup>
        <p>$l[1].text</p><p>$l</p>
        <choiceInput name="ci"><choice>d, e</choice><choice>c</choice></choiceInput>
        <p>$ci.choiceTexts</p><p><list extend="$ci.choiceTexts"/></p>
        <p><list type="text" name="w">f <text>g, h</text></list></p><p>$w</p>
        <p><list type="text" displayWithCommas="false"><text>i, j</text></list></p>
        <p><list name="u" extend="$u"/></p>"#,
    )
    .unwrap();
    let found: Vec<String> = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-i0065")
        .map(|d| d.message.split(" holds").next().unwrap_or("").to_string())
        .collect();
    assert_eq!(
        found,
        [
            "The entry `a, b` of this list",
            "The entry `d, e` of this list",
            "The entry `d, e` of this `<list>`",
            "The entry `g, h` of this `<list>`",
        ]
    );
}

/// A repeat whose `for` names a component in error (a collect with no
/// componentType) makes no iterations: the error is the collect's alone,
/// reported once at its cause (DIAGNOSTICS-2.5), not refused again at the
/// repeat (#3825).
#[test]
fn a_repeat_over_a_component_in_error_makes_no_iterations() {
    let doc = load(
        r#"<group name="g"><boolean>true</boolean></group><collect name="c" from="$g"/><p name="p">[<repeat for="$c" type="boolean" valueName="v"><number>$v+1</number></repeat>]</p>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-"))
        .map(|d| d.code)
        .collect();
    assert_eq!(codes, ["cells-bad-collect"]);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "[]");
}

/// A list whose length changes shows its live entries in math notation, and
/// no blank for the rows past them (#3691).
#[test]
fn math_notation_shows_a_list_s_live_entries() {
    let mut doc = load(
        r#"<number name="n">1</number>
<list type="number" name="l"><repeatForSequence from="1" to="$n" valueName="v"><number>$v</number></repeatForSequence></list>
<choiceInput name="ci" selectMultiple><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>
<m name="m1">3$l+1</m><m name="m2">$ci</m><m name="m3">$ci.selectedValues</m>"#,
    )
    .unwrap();
    let latex = |doc: &Document| {
        let (view, root) = view(doc, DisplayFlags::default());
        ["m1", "m2", "m3"].map(|name| props(element(&root, &view, doc, name))["latex"].clone())
    };
    assert_eq!(latex(&doc), ["31+1", "＿", ""]);
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0, 3.0]);
    assert_eq!(latex(&doc), ["31+1", "cat, monkey", "cat, monkey"]);
}

/// A property holding points, or a math's vector, referenced in a graph is
/// drawn there as points or a vector (CORE-REQUESTS row 221), in a copy of
/// the graph and in a group too; a coordinate of one stays a value.
#[test]
fn a_property_holding_points_is_drawn_as_points() {
    let drawn = |content: &str| {
        let doc = load(&format!(
            r#"<function name="f">x^4/4-x^2</function><math name="m">(3,4)</math>
            <number name="n">2</number><math name="two">3,4</math>
            <curve name="c" through="(-2,6) (0,0) (1,1) (-6,3)"/>
            <group name="g">$f.minima</group><graph name="h">$f.maxima $m.vector</graph>
            <graph><regularPolygon name="r" numSides="$n"/></graph>
            <section name="s">{content}</section>"#
        ))
        .unwrap();
        let (view, root) = view(&doc, DisplayFlags::default());
        let mut out = Vec::new();
        let mut stack = vec![element_id(&root, &view, &doc, "s")];
        while let Some(id) = stack.pop() {
            if let Element::Component {
                component_type: name,
                children,
                ..
            } = &root.elements[&id]
            {
                if name != "division" && name != "graph" {
                    out.push(name.clone());
                }
                stack.extend(children.iter().filter_map(|c| match c {
                    Child::Element(e) => Some(*e),
                    Child::Text(_) => None,
                }));
            }
        }
        out.join(" ")
    };
    for (content, expected) in [
        ("<graph>$f.maxima</graph>", "point"),
        ("<graph>$f.extrema</graph>", "point point point"),
        ("<graph>$f.globalMinimum</graph>", "point"),
        ("<graph>$f.minima[$n]</graph>", "point"),
        ("<graph>$f.minima[2][1]</graph>", "math"),
        ("<graph>$f.maxima[5]</graph>", ""),
        ("<graph>$c.curvatureChangePoints</graph>", "point point"),
        ("<graph>$r.vertices</graph>", "point point"),
        ("<graph>$r.vertices[2]</graph>", "point"),
        ("<graph><group>$r.vertices</group></graph>", "point point"),
        ("<graph>$m.vector</graph>", "vector"),
        // Two values are no vector.
        ("<graph>$two.vector</graph>", ""),
        ("<graph><group>$f.maxima</group></graph>", "point"),
        ("<graph>$g</graph>", "point point"),
        (r#"<graph extend="$h"/>"#, "vector point"),
        ("<graph><label>$f.maxima</label></graph>", "label math"),
        ("<p>$f.maxima</p>", "p math"),
    ] {
        assert_eq!(drawn(content), expected, "{content}");
    }
}

/// CORE-REQUESTS row 238: a graph sends its last `<annotations>` alone; an
/// annotation whose `ref` is text is one with no `ref`, and one whose `ref`
/// names several sends each, in order.
#[test]
fn a_graph_sends_its_last_annotations_and_what_each_ref_names() {
    let doc = load(
        r#"<graph name="g" renderer="prefigure" decorative>
        <point name="P">(1,2)</point><point name="Q">(3,4)</point>
        <annotations><annotation ref="$g" text="first"/></annotations>
        <annotations>
          <annotation ref="hello" text="a"/>
          <annotation ref="$P $Q" text="b"/>
        </annotations></graph>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let id = |name| element_id(&root, &v, &doc, name);
    let sent = props(&root.elements[&id("g")])["annotations"].clone();
    assert_eq!(sent.as_array().unwrap().len(), 2);
    assert_eq!(sent[0]["text"], "a");
    assert_eq!(sent[0]["hasRefAttribute"], false);
    assert_eq!(sent[0]["refResolutions"], serde_json::json!([]));
    // One that names two is read as one with no `ref` (annotations.ref).
    assert_eq!(sent[1]["hasRefAttribute"], false);
    assert_eq!(sent[1]["refResolutions"], serde_json::json!([]));
    let mut codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    codes.sort_unstable();
    assert_eq!(
        codes,
        [
            "cells-annotation-ref",
            "cells-annotation-unread",
            "cells-bad-attribute-value",
            "doenet-i0020"
        ]
    );
    let info = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "doenet-i0020")
        .unwrap();
    assert_eq!(info.kind, cells_core::DiagnosticKind::Info);
}

/// An item a repeat, a collect or a select gives a list of values is shown
/// as the component that writes it is, hidden with it or with what is
/// around it, and counts either way; so are its copies, an index into the
/// list and a sort of it (LISTS-1.5, INHERITANCE-2.4).
#[test]
fn a_hidden_item_given_to_a_list_is_not_drawn() {
    let r = r#"<repeat for="1 2 3" valueName="v"><number hide="$v = 2">$v</number></repeat>"#;
    let l = format!(r#"<setup><list type="number" name="l">{r}</list></setup>"#);
    let s = r#"<select numToSelect="2"><option><number hide>1</number></option><option><number hide>1</number></option></select>"#;
    for (source, n) in [
        (format!(r#"<p><list type="number">{r}</list></p>"#), 2),
        (format!(r#"<p><list type="number">{r}<number hide>4</number><number>5</number></list></p>"#), 3),
        (format!("{l}<p>$l</p>"), 2),
        (format!(r#"{l}<p><list extend="$l"/></p>"#), 2),
        (format!(r#"{l}<p><list type="number">$l[1] $l[2]</list></p>"#), 1),
        (format!("{l}<p>$l[2]</p>"), 0),
        (format!("<p><sort>{r}</sort></p>"), 2),
        (
            r#"<p><list type="number"><repeat hide for="1 2" valueName="v">$v</repeat><number>3</number></list></p>"#.into(),
            1,
        ),
        (format!(r#"<p><list type="number">{s}<number>3</number></list></p>"#), 1),
        (
            r#"<setup><number name="k">2</number><number name="n" hide="$k = 2">1</number></setup><p><list type="number">$n 7</list></p>"#.into(),
            1,
        ),
    ] {
        let doc = load(&source).unwrap();
        let (_, root) = view(&doc, DisplayFlags::default());
        let names = shown(&root);
        let numbers = names.iter().filter(|n| *n == "number").count();
        assert_eq!(numbers, n, "{source}: {names:?}");
    }
}

/// The text of a repeat or a sequence whose count is an input's is its
/// items, drawn alike in a pruned load and an unpruned one (#3847).
#[test]
fn a_text_of_a_live_repeat_is_drawn() {
    let src = r#"<mathInput name="n" prefill="2"/><setup><sequence name="s" length="$n"/><repeatForSequence name="r" length="$n" valueName="v"><text hide="$v = 2">t$v</text></repeatForSequence></setup><p name="p"><text>$s</text>|<text>$r</text></p>"#;
    for unpruned in [false, true] {
        let mut doc = if unpruned {
            cells_core::testing::test_utils::load_unpruned(src).unwrap()
        } else {
            load(src).unwrap()
        };
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "1, 2|t1", "unpruned: {unpruned}");
        let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
        let _ = view.tree(&doc);
        let input = doc.resolve_path("n").unwrap();
        let h = doc.parse_math_for(input, "3").unwrap();
        let cell = doc.prop_cells(input, "expr").unwrap()[0];
        let tick = doc.request(&[Request { cell, value: h }]);
        view.after_tick(&doc, &tick);
        assert_eq!(doc.rendered_text(p), "1, 2, 3|t1, t3");
        let root = view.tree(&doc);
        assert!(!shown(&root).contains(&"error".to_string()));
    }
}

/// What reads a collection of more items than 32 as the document loads, or
/// once a state is restored, shows them all, in a pruned document too
/// (#3847).
#[test]
fn a_reader_of_many_items_at_load_is_drawn() {
    let source = |n: usize| {
        format!(
            r#"<mathInput name="n" prefill="{n}"/><setup><sequence name="s" length="$n"/></setup><p name="p"><text>$s</text>|<sort>$s</sort>|<indexOf target="39 50">$s</indexOf></p>"#
        )
    };
    let all: Vec<String> = (1..=40).map(|k| k.to_string()).collect();
    let all = all.join(", ");
    let state = load(&source(40)).unwrap().save_state();
    let state = state.replace(
        "\"state\":[]",
        "\"state\":[[[],\"n\",\"expr\",\"m\",\"40\"]]",
    );
    for unpruned in [false, true] {
        for (prefill, restores) in [(40, false), (3, true)] {
            let src = &source(prefill);
            let mut doc = if unpruned {
                cells_core::testing::test_utils::load_unpruned(src).unwrap()
            } else {
                load(src).unwrap()
            };
            if restores {
                doc.restore_state(&state).unwrap();
            }
            let p = doc.resolve_path("p").unwrap();
            assert_eq!(doc.rendered_text(p), format!("{all}|{all}|39, 0"));
            let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
            let root = view.tree(&doc);
            assert!(!shown(&root).contains(&"error".to_string()));
        }
    }
}

#[test]
fn rows_written_in_a_table_are_drawn_as_one_tabular() {
    // table.rows (#1335): where the first of them is, the rest of the
    // table's content around it.
    let doc = load(
        r#"<table name="t"><title>F</title><p name="a">x</p><row name="r"><cell>A</cell></row><p name="b">y</p><row name="s"><cell>B</cell><cell>C</cell></row></table>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let (v, root) = view(&doc, DisplayFlags::default());
    let kids = |e: &serde_json::Value| -> Vec<u64> {
        e["children"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c.as_u64())
            .collect()
    };
    let json = serde_json::to_value(&root).unwrap();
    let id = |name: &str| u64::from(v.id_of(doc.resolve_path(name).unwrap()).unwrap());
    let drawn = kids(&json["elements"][id("t").to_string()]);
    let tabular = drawn[1];
    assert_eq!(drawn, [id("a"), tabular, id("b")]);
    let tabular = &json["elements"][tabular.to_string()];
    assert_eq!(tabular["type"], "tabular");
    assert_eq!(kids(tabular), [id("r"), id("s")]);
}

#[test]
fn a_collect_gathers_containers_whole() {
    // collect.component-type (#3846): content of any tag that is what it
    // holds, with no number or state of its own.
    for (tag, content, shown) in [
        (
            "row",
            "<tabular><row><cell>$x</cell><cell>b</cell></row></tabular>",
            "2b",
        ),
        (
            "cell",
            "<tabular><row><cell>$x</cell><cell>b</cell></row></tabular>",
            "2b",
        ),
        (
            "tabular",
            "<tabular><row><cell>$x</cell></row></tabular>",
            "2",
        ),
        ("em", "<em>a $x</em>", "a 2"),
        ("blockQuote", "<blockQuote><p>$x</p></blockQuote>", "2"),
        ("md", "<md><mrow>x^{$x}</mrow><mrow>2</mrow></md>", "x^{2}2"),
        (
            "sideBySide",
            "<sideBySide><p>$x</p><p>b</p></sideBySide>",
            "2b",
        ),
        ("graph", "<graph><point>($x,1)</point></graph>", "(2, 1)"),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="x" prefill="2"><label>x</label></mathInput><setup><group name="g">{content}</group></setup>
            <div name="q"><collect from="$g" componentType="{tag}"/></div>"#
        ))
        .unwrap();
        let text = |d: &Document| d.rendered_text(d.resolve_path("q").unwrap());
        assert_eq!(text(&doc), shown, "{tag}");
        let x = doc.resolve_path("x").unwrap();
        let value = doc.parse_math_for(x, "3").unwrap();
        let cell = doc.prop_cells(x, "expr").unwrap()[0];
        doc.request(&[Request { cell, value }]);
        assert_eq!(text(&doc), shown.replacen('2', "3", 1), "{tag}");
    }
}

#[test]
fn what_a_collect_gathers_from_a_setup_is_drawn_as_unpruned() {
    // What a gathered container holds is read by its copy alone.
    for (tag, content) in [
        (
            "p",
            r#"<p><mathInput name="i" prefill="2"/> <number>$i+1</number> <text styleNumber="$i">t</text></p>"#,
        ),
        (
            "graph",
            r#"<numberInput name="n" prefill="2"/><graph xMax="$n"><point>($n,1)</point><line labelIsName through="(1,$n) (3,4)"><label>l</label></line></graph>"#,
        ),
        (
            "p",
            r#"<p><group name="h"><em>a</em></group><collect from="$h" componentType="em"/></p>"#,
        ),
    ] {
        let src = format!(
            r#"<setup><group name="g">{content}</group></setup><div><collect from="$g" componentType="{tag}"/></div>"#
        );
        let sent = |doc: Document| serde_json::to_value(view(&doc, DisplayFlags::default()).1);
        assert_eq!(
            sent(load(&src).unwrap()).unwrap(),
            sent(load_unpruned(&src).unwrap()).unwrap(),
            "{content}"
        );
    }
}

/// A curve of any kind of function sends the PreFigure conversion its
/// formula, which its samples don't read where the function is evaluated by
/// its pieces: kept when the document is pruned. One with no formula at all
/// has none, and is drawn by its samples.
#[test]
fn a_curve_of_each_kind_of_function_sends_its_formula() {
    let src = r#"<piecewiseFunction name="f"><function domain="(-2,2)">x^3</function><function>x^2</function></piecewiseFunction>
        <function name="g" maxima="(2,5)" minima="(-2,-3)"/><function name="h">x^3</function>
        <graph><curve name="written"><piecewiseFunction><function domain="(-2,2)">x^3</function><function>x^2</function></piecewiseFunction></curve>
        <curve name="named">$f</curve><curve name="flipped" flipFunction>$f</curve>
        <equilibriumCurve name="equilibrium">$f</equilibriumCurve>
        <curve name="pair">($f, $f)</curve>
        <curve name="domain"><function domain="(-2,2]">x^2</function></curve>
        <curve name="derivative"><derivative>$h</derivative></curve>
        <curve name="interpolated">$g</curve>
        <curve name="slope"><derivative>$g</derivative></curve></graph>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        let (view, root) = view(&doc, DisplayFlags::default());
        let sent = |name: &str| props(element(&root, &view, &doc, name)).clone();
        for (name, n) in [
            ("written", 1),
            ("named", 1),
            ("flipped", 1),
            ("equilibrium", 1),
            ("pair", 2),
        ] {
            let p = sent(name);
            let defs = p["fDefinitions"].as_array().unwrap();
            assert_eq!(defs.len(), n, "{name}");
            for d in defs {
                assert_eq!(d["formula"][0], "piecewise", "{name}");
                assert_eq!(d["formula"].as_array().unwrap().len(), 3, "{name}");
            }
        }
        let d = &sent("domain")["fDefinitions"][0];
        assert_eq!(d["formula"], serde_json::json!(["^", "x", 2]));
        assert_eq!(
            d["domain"],
            serde_json::json!([["interval", ["tuple", -2.0, 2.0], ["tuple", false, true]]])
        );
        assert_eq!(
            sent("derivative")["fDefinitions"][0]["formula"],
            serde_json::json!(["*", 3, ["^", "x", 2]])
        );
        for name in ["interpolated", "slope"] {
            let p = sent(name);
            assert_eq!(p["curveType"], "function", "{name}");
            let vertices = p["numericalVertices"].as_array().unwrap();
            assert!(
                vertices.iter().any(|v| v[1].is_number()),
                "{name}: no sample has a value"
            );
        }
    }
}

/// So is an item of a list that joins one an input writes: a component
/// named in it, an iteration's own, the list again (LISTS-1.5).
#[test]
fn a_hidden_item_of_a_joined_list_is_not_drawn() {
    let e = r#"<setup><list name="e" type="math">x y</list><math name="h" hide>7</math></setup><mathInput list>$e</mathInput>"#;
    let w = r#"<setup><list name="w" type="math">$e $h 5</list></setup>"#;
    let r = r#"<setup><repeat name="r" for="1 2" valueName="v"><math hide="$v = 2">$v</math></repeat></setup>"#;
    for (source, n) in [
        (format!(r#"{e}<p><list type="math">$e $h 5</list></p>"#), 3),
        (format!(r#"{e}{w}<p><list type="math">$w</list></p>"#), 3),
        (format!(r#"{r}<p><list type="math">$r 7</list></p>"#), 2),
    ] {
        let doc = load(&source).unwrap();
        let (_, root) = view(&doc, DisplayFlags::default());
        let names = shown(&root);
        let maths = names.iter().filter(|n| *n == "math").count();
        assert_eq!(maths, n, "{source}: {names:?}");
    }
}

/// A list an input writes that has a `hide`, a list that is it again, and
/// a bare reference to one or to a joined list with a hidden item, are
/// drawn by it (LISTS-1.5); `hide="false"` on an extend shows it
/// (INHERITANCE-2.4), and an index names an item by its own `hide`.
#[test]
fn a_hidden_list_written_whole_is_hidden_in_what_is_it_again() {
    let e = r#"<setup><list name="e" type="math" hide>x y</list><math name="h" hide>7</math><list name="l" type="math">x y</list><list name="w" type="math">$l $h 5</list></setup><mathInput list>$e</mathInput><mathInput list>$l</mathInput>"#;
    for (uses, n) in [
        ("$e", 0),
        (r#"<list type="math">$e</list>"#, 0),
        (r#"<list type="math">$e 5</list>"#, 1),
        (r#"<list extend="$e"/>"#, 0),
        (r#"<list extend="$e" hide="false"/>"#, 2),
        (r#"<list type="math"><list extend="$e"/></list>"#, 0),
        ("$w", 3),
        ("<group>$w</group>", 3),
        (r#"<list extend="$w"/>"#, 3),
        ("$w[3]", 0),
        ("$e[1]", 1),
    ] {
        let doc = load(&format!("{e}<p>{uses}</p>")).unwrap();
        let (_, root) = view(&doc, DisplayFlags::default());
        let names = shown(&root);
        let maths = names.iter().filter(|n| *n == "math").count();
        assert_eq!(maths, n, "{uses}: {names:?}");
    }
}

/// A list input among a list's items gives as many as it holds, each
/// shown though the input is hidden (INHERITANCE-1.5): the items after it
/// are hidden by what gives them (LISTS-1.5).
#[test]
fn a_hidden_item_after_a_list_input_is_the_one_not_drawn() {
    let e = r#"<setup><math name="h" hide>7</math></setup><mathInput list hide name="m" prefill="x,y"/><mathInput hide name="n" prefill="z"/>"#;
    for (items, n) in [("$m $h", 2), ("$h $m $h", 2), ("$m 5 $h", 3), ("$n $m", 3)] {
        let doc = load(&format!(r#"{e}<p><list type="math">{items}</list></p>"#)).unwrap();
        let (_, root) = view(&doc, DisplayFlags::default());
        let names = shown(&root);
        let maths = names.iter().filter(|n| *n == "math").count();
        assert_eq!(maths, n, "{items}: {names:?}");
    }
}

/// A graph of an interpolated function sends its spline, however the
/// function is given, as the current core's `fDefinitions` (CORE-REQUESTS
/// row 191), and is drawn; each coordinate of a parametric curve its own,
/// with its domain.
#[test]
fn a_curve_of_an_interpolated_function_sends_its_spline() {
    let src = r#"<setup><function name="f" through="(0,0) (1,2) (3,1)"/>
        <function name="d" through="(0,0) (1,2)" domain="[0,1]"/></setup>
        <graph><function name="own" through="(0,0) (1,2) (3,1)"/>
        <function name="extended" extend="$f"/>
        <function name="wrapped">$f</function>
        <curve name="named">$f</curve>
        <curve name="flipped" flipFunction>$f</curve>
        <curve name="inside"><function>$f</function></curve>
        <curve name="written"><function through="(0,0) (1,2) (3,1)"/></curve>
        <equilibriumCurve name="equilibrium">$f</equilibriumCurve>
        <curve name="tuple">($f,$d)</curve>
        <curve name="two"><function>$f</function><function through="(0,0) (1,2)" domain="[0,1]"/></curve>
        <curve name="scaled"><function through="(0,0) (1,2) (3,1)" xScale="2"/></curve></graph>"#;
    // The JS core's.
    let spline = serde_json::json!({
        "functionType": "interpolated",
        "xs": [-1, 0, 1, 3, 4],
        "coeffs": [[-4, 4, 0, 0], [0, 4, -2, 0], [2, 0, -0.25, 0], [1, -1, 0, 0]],
        "domain": null,
    });
    let line = serde_json::json!({
        "functionType": "interpolated",
        "xs": [-1, 0, 1, 2],
        "coeffs": [[-2, 2, 0, 0], [0, 2, 0, 0], [2, 2, 0, 0]],
        "domain": [["interval", ["tuple", 0.0, 1.0], ["tuple", true, true]]],
    });
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        let (view, root) = view(&doc, DisplayFlags::default());
        let sent = |name: &str| props(element(&root, &view, &doc, name)).clone();
        for name in [
            "own",
            "extended",
            "wrapped",
            "named",
            "flipped",
            "inside",
            "written",
            "equilibrium",
        ] {
            assert_eq!(
                sent(name)["fDefinitions"],
                serde_json::json!([spline]),
                "{name}"
            );
        }
        for name in ["tuple", "two"] {
            let p = sent(name);
            assert_eq!(p["curveType"], "parameterization", "{name}");
            assert_eq!(
                p["fDefinitions"],
                serde_json::json!([spline, line]),
                "{name}"
            );
        }
        assert_eq!(
            sent("scaled")["fDefinitions"][0]["xs"],
            serde_json::json!([-2, 0, 1, 3, 5])
        );
        for name in ["named", "flipped", "inside", "written", "tuple", "two"] {
            let p = sent(name);
            let vertices = p["numericalVertices"].as_array().unwrap();
            assert!(
                vertices
                    .iter()
                    .any(|v| v[0].is_number() && v[1].is_number()),
                "{name}: no sample has a value"
            );
        }
    }
}

/// A domain with one end is sent with its infinite end as the math tree
/// writes it, which the PreFigure drawing reads.
#[test]
fn a_curve_sends_a_domain_with_one_end() {
    let doc = load(
        r#"<graph><curve name="c"><function domain="[0,infinity)">x^2</function></curve></graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        props(element(&root, &view, &doc, "c"))["fDefinitions"][0]["domain"],
        serde_json::json!([["interval", ["tuple", 0.0, {"$": "Inf"}], ["tuple", true, false]]])
    );
}

/// A vector, a line, an angle, a matrix and an atom in math notation are
/// the LaTeX each draws outside a graph, not left out.
#[test]
fn math_notation_shows_a_vector_and_a_line_named_in_it() {
    let doc = load(
        r#"<graph decorative><vector name="v"/><vector name="z" head="(1,2,3)"/><line name="l">y = 2x+1</line><angle name="a" radians="1"/></graph>
           <setup><matrix name="M"><row>1 2</row></matrix><atom name="at" symbol="C"/></setup>
           <p><m name="m1">v = $v</m> <m name="m2">$z</m> <m name="m3">$l</m> <m name="m4">$a</m> <m name="m5">$M</m> <m name="m6">$at</m></p>
           <md name="md"><mrow>w = $v</mrow></md>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let latex = |name: &str| props(element(&root, &view, &doc, name))["latex"].clone();
    assert_eq!(latex("m1"), r"v = \left( 1, 0 \right)");
    assert_eq!(latex("m2"), r"\left( 1, 2, 3 \right)");
    assert_eq!(latex("m3"), "y = 2 x + 1");
    assert_eq!(latex("m4"), "1");
    assert_eq!(latex("m5"), r"\begin{bmatrix} 1 & 2 \end{bmatrix}");
    assert_eq!(latex("m6"), r"\text{C}");
    assert_eq!(latex("md"), r"\notag w = \left( 1, 0 \right)");
}

/// A piecewise function in a graph sends the PreFigure conversion its
/// pieces, each its formula or, interpolated, its cubics, on its domain cut
/// to the function's own; a piece whose domain is no numbers is left out.
#[test]
fn a_piecewise_function_sends_its_pieces() {
    let doc = load(
        r#"<graph decorative><piecewiseFunction name="h" domain="(-5,9]"><function domain="(-inf, 0]">x^2</function><function domain="(0, 3)" through="(0,0) (1,1) (2,0)"/><function domain="[a,4]">x</function><function>3</function></piecewiseFunction>
           <piecewiseFunction name="e" extend="$h"/></graph>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    for name in ["h", "e"] {
        let p = props(element(&root, &view, &doc, name));
        let f = &p["fDefinitions"][0];
        assert_eq!(f["functionType"], "piecewise");
        assert_eq!(
            f["numericalDomainsOfChildren"],
            serde_json::json!([
                [[-5.0, 0.0], [false, true]],
                [[0.0, 3.0], [false, false]],
                [[-5.0, 9.0], [false, true]]
            ])
        );
        let children = f["fDefinitionsOfChildren"].as_array().unwrap();
        assert_eq!(children[0]["formula"], serde_json::json!(["^", "x", 2]));
        assert_eq!(children[0]["variables"], serde_json::json!(["x"]));
        assert_eq!(children[1]["functionType"], "piecewise");
        assert_eq!(
            children[1]["fDefinitionsOfChildren"]
                .as_array()
                .unwrap()
                .len(),
            4
        );
        assert_eq!(children[2]["formula"], 3);
    }
}

/// The choices of a `<conditionalContent>` in a choice input are drawn
/// while its case is shown, and an update sends those there then (#4447).
#[test]
fn a_choice_input_draws_the_choices_of_the_cases_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"/><choiceInput name="ci" inline><choice>x</choice><conditionalContent condition="$b"><choice>y</choice></conditionalContent><choice>z</choice></choiceInput>"#,
    )
    .unwrap();
    let (mut v, root) = view(&doc, DisplayFlags::default());
    let id = v.id_of(doc.resolve_path("ci").unwrap()).unwrap();
    let Element::Component { children, .. } = &root.elements[&id] else {
        panic!("an element");
    };
    assert_eq!(children.len(), 2);
    assert_eq!(
        props(&root.elements[&id])["choiceTexts"],
        serde_json::json!(["x", "z"])
    );
    let b = doc.resolve_path("b").unwrap();
    let value = doc.prop_cells(b, "value").unwrap()[0];
    for (on, shown) in [(1.0, vec!["x", "y", "z"]), (0.0, vec!["x", "z"])] {
        let tick = doc.request(&[Request {
            cell: value,
            value: on,
        }]);
        let diff = v.after_tick(&doc, &tick);
        let changed = &diff.elements[&id];
        let kids = match (&changed.children(), &changed.element()) {
            (Some(kids), _) => Some(kids.len()),
            (None, Some(Element::Component { children, .. })) => Some(children.len()),
            _ => None,
        };
        assert_eq!(kids, Some(shown.len()), "{on}");
        let now = match (&changed.properties(), &changed.element()) {
            (Some(state), _) => state["choiceTexts"].clone(),
            (None, Some(whole)) => props(whole)["choiceTexts"].clone(),
            _ => panic!("the choice input changes"),
        };
        assert_eq!(now, serde_json::json!(shown), "{on}");
    }
}

/// An input written in an equation is named by it, read as text with a
/// blank where the input sits, unless it has a name of its own; the blank
/// is there whatever is typed (DIAGNOSTICS-1.3, #4410).
#[test]
fn an_input_in_an_equation_is_named_by_it() {
    let doc = load(
        r#"<number name="n">4</number><textInput name="t" prefill="hi"/>
        <m>x = <mathInput name="mi" prefill="7"/> + $n</m>
        <me>y = <textInput name="te"/></me>
        <men>z = <textInput name="tn"/></men>
        <m>y = <choiceInput inline name="ci"><choice>2</choice></choiceInput> x + 1</m>
        <md><mrow>q \amp = \sin(x)</mrow><mrow>w \amp = <textInput name="r"/></mrow><mrow number>u &amp;= <textInput name="r2"/> + <textInput name="r3"/></mrow></md>
        <m>\frac{<textInput name="f"/>}{2} = \sin(x)</m>
        <m><textInput name="a"/> + <textInput name="b"/> = 5</m>
        <m>x = <textInput name="own"><shortDescription>mine</shortDescription></textInput></m>
        <m>x = <textInput name="lab"><label>L</label></textInput></m>
        <label for="$ext">E</label><m>x = <textInput name="ext"/></m>
        <m><textInput name="alone"/></m>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    for (name, described) in [
        ("mi", "x = blank + 4"),
        ("te", "y = blank"),
        ("tn", "z = blank"),
        ("ci", "y = blank x + 1"),
        ("r", "w = blank"),
        ("r2", "u = blank 1 of 2 + blank"),
        ("r3", "u = blank + blank 2 of 2"),
        ("f", "blank/2 = sin(x)"),
        ("a", "blank 1 of 2 + blank = 5"),
        ("b", "blank + blank 2 of 2 = 5"),
        ("own", "mine"),
        ("lab", ""),
        ("ext", ""),
        ("alone", "blank"),
        ("t", ""),
    ] {
        let shown = &props(element(&root, &v, &doc, name))["shortDescription"];
        assert_eq!(shown, described, "{name}");
    }
    // Only the input in no equation has no name.
    let reported: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-a0003")
        .collect();
    assert_eq!(reported.len(), 1, "{reported:?}");
}

/// Math on a graph draws no input, nor any math one with a shape that
/// can't sit in it, so it names none: each is reported.
#[test]
fn an_equation_names_no_input_it_cannot_draw() {
    for source in [
        r#"<graph decorative><m>x = <textInput/></m></graph>"#,
        r#"<m>x = <textInput expanded/></m>"#,
        r#"<m>x = <choiceInput><choice>2</choice></choiceInput></m>"#,
        r#"<p>x = <textInput/></p>"#,
    ] {
        let doc = load(source).unwrap();
        let reported = (doc.diagnostics().iter()).filter(|d| d.code == "doenet-a0003");
        assert_eq!(reported.count(), 1, "{source}");
    }
}

/// The boxes of a matrix or a fraction input are as wide as its
/// `minComponentWidth` says, a value it reads followed (#2996).
#[test]
fn an_inputs_boxes_have_its_least_width() {
    let boxes = |root: &Tree| -> Vec<Value> {
        (root.elements.values())
            .filter_map(|e| props(e).get("minWidth").cloned())
            .collect()
    };
    for (source, wide) in [
        (
            r#"<matrixInput numColumns="2" minComponentWidth="40"/>"#,
            40.0,
        ),
        (
            r#"<matrixInput numColumns="2" minComponentWidth="$m"/>"#,
            30.2,
        ),
        (r#"<fractionInput minComponentWidth="$m"/>"#, 30.2),
        // No size read: its default (#5192).
        (r#"<fractionInput minComponentWidth="-$m"/>"#, 20.0),
        (
            r#"<matrixInput bindValueTo="$A" showSizeControls="false" minComponentWidth="$m"/>"#,
            30.2,
        ),
    ] {
        let doc = load(&format!(
            r#"<setup><number name="m">30.2</number><matrix name="A">(1 2)</matrix></setup>{source}"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics().iter().all(|d| d.code.contains("-a00")),
            "{source}: {:?}",
            doc.diagnostics()
        );
        let (_, root) = view(&doc, DisplayFlags::default());
        let widths = boxes(&root);
        assert!(!widths.is_empty(), "{source}");
        assert!(
            widths.iter().all(|w| w.as_f64() == Some(wide)),
            "{source}: {widths:?}"
        );
    }
    let mut doc = load(
        r#"<slider name="s" from="10" to="100" step="10"/><matrixInput minComponentWidth="$s"/>"#,
    )
    .unwrap();
    let s = doc.resolve_path("s").unwrap();
    let cell = doc.prop_cells(s, "value").unwrap()[0];
    doc.request(&[Request { cell, value: 50.0 }]);
    let (_, root) = view(&doc, DisplayFlags::default());
    assert_eq!(boxes(&root)[0].as_f64(), Some(50.0));
}

/// A box shows a part left blank empty, for the reader to fill.
#[test]
fn a_box_leaves_a_blank_empty() {
    let doc = load(r#"<mathInput name="a" prefill="()/x"/>"#).unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    let a = props(&root.elements[&element_id(&root, &v, &doc, "a")]);
    assert_eq!(a["rawRendererValue"], r"\frac{}{x}");
    assert_eq!(a["latex"], r"\frac{}{x}");
}

/// A sort of components read whole shows them in its order: referenced,
/// extended, copied, in a list, and in a group or a repeat made again
/// (LISTS-2.5, COPIES-1.1). Each showed the positions of its order.
#[test]
fn a_sort_of_components_read_whole_shows_them_in_order() {
    let source = r#"<list name="a"><p>c</p><p>a</p><p>b</p></list><sort name="s" sortByProp="text">$a</sort>"#;
    for again in [
        r#"<section name="q">$s</section>"#,
        r#"<section name="q"><sort extend="$s"/></section>"#,
        r#"<section name="q"><sort copy="$s"/></section>"#,
        r#"<section name="q"><list>$s</list></section>"#,
        r#"<section name="q"><list extend="$s"/></section>"#,
        r#"<group name="g"><sort sortByProp="text">$a</sort></group><section name="q"><group extend="$g"/></section>"#,
        r#"<group name="g"><sort sortByProp="text">$a</sort></group><section name="q">$g</section>"#,
        r#"<sort name="t" extend="$s"/><section name="q">$t</section>"#,
    ] {
        let doc = load(&format!("{source}{again}")).unwrap();
        assert!(doc.error_boxes().is_empty(), "{again}");
        let (_, root) = view(&doc, DisplayFlags::default());
        let Child::Element(top) = &Child::Element(root.root) else {
            panic!("no document");
        };
        let shows: String = text_of(&root, *top)
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect();
        assert!(shows.ends_with("abc"), "{again}: {shows}");
    }
    for refused in [
        r#"<repeat for="$s" valueName="v">$v</repeat>"#,
        r#"<sort extend="$s"><p>d</p></sort>"#,
    ] {
        let doc = load(&format!("{source}{refused}")).unwrap();
        assert!(!doc.diagnostics().is_empty(), "{refused}");
    }
}

/// A math input bound to a number shows it rounded as the input's own
/// display settings ask, ten digits where it writes none, as it shows a
/// math (mathInput.display).
#[test]
fn a_math_input_bound_to_a_number_rounds_what_it_shows() {
    let doc = load(
        r#"<number name="k">sqrt(2)</number><number name="i">1/0</number>
        <mathInput name="a" bindValueTo="$k"/><mathInput name="b">$k</mathInput>
        <mathInput name="c" bindValueTo="$k" displayDigits="3"/>
        <mathInput name="d" bindValueTo="$i"/>
        <p name="p">$a.text $a.latex $c.text $c.latex</p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    for (name, latex) in [
        ("a", "1.414213562"),
        ("b", "1.414213562"),
        ("c", "1.41"),
        ("d", r"\infty"),
    ] {
        let p = props(&root.elements[&element_id(&root, &v, &doc, name)]);
        assert_eq!(p["rawRendererValue"], latex, "{name}");
        assert_eq!(p["latex"], latex, "{name}");
    }
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "1.414213562 1.414213562 1.41 1.41"
    );
}

/// The coordinates of a point shown as a list (`$P.xs`) are maths, as each
/// is by its name (CORE-REQUESTS 57, 90 and 117), with the point's display
/// settings; those a `<numberList>` holds are numbers.
#[test]
fn a_points_coordinates_shown_whole_are_maths() {
    let doc = load(
        r#"<graph><point name="P">(1.23456,2)</point><point name="A">(1,2,3)</point><point extend="$A" name="A2"/>
<point extend="$P" displayDigits="2" name="P2"/><vector name="v" head="(3,4)" tail="(1,1)"/>
<line name="l" through="(1,2) (3,4)"/><polygon name="g" vertices="(1,2) (3,4)"/><point name="S">(a,2)</point></graph>
<mathInput name="n" prefill="2"/><p name="p1">$P.xs</p><p name="p2">$A2.xs</p><p name="p3">$P2.xs</p><p name="p4">$v.xs</p>
<p name="p5">$v.head.xs</p><p name="p6">$l.points[1].xs</p><p name="p7">$g.vertices[2].xs</p><p name="p8">$g.vertices[$n].xs</p>
<p name="p9">$S.xs</p><p name="q"><numberList>$P.xs</numberList></p>"#,
    )
    .unwrap();
    let (view, root) = view(&doc, DisplayFlags::default());
    let drawn = |name: &str| {
        let Element::Component { children, .. } = element(&root, &view, &doc, name) else {
            panic!("an error box")
        };
        (children.iter())
            .filter_map(|c| match c {
                Child::Element(e) => match &root.elements[e] {
                    Element::Component {
                        component_type: name,
                        properties: data_props,
                        ..
                    } => {
                        let shown = data_props.get("latex").or(data_props.get("text"));
                        Some(format!("{name} {}", shown.unwrap().as_str().unwrap()))
                    }
                    Element::Error { .. } => Some("error".into()),
                },
                Child::Text(_) => None,
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    for (name, shows) in [
        ("p1", "math 1.23, math 2"),
        ("p2", "math 1, math 2, math 3"),
        ("p3", "math 1.2, math 2"),
        ("p4", "math 2, math 3"),
        ("p5", "math 3, math 4"),
        ("p6", "math 1, math 2"),
        ("p7", "math 3, math 4"),
        ("p8", "math 3, math 4"),
        ("p9", "math a, math 2"),
        ("q", "number 1.23, number 2"),
    ] {
        assert_eq!(drawn(name), shows, "{name}");
    }
}

/// Those of a point of a shape that is, or may be, in space are refused
/// where they are shown whole, a gap to close (ADR 0137), not shown as two.
#[test]
fn the_coordinates_of_a_vertex_in_space_are_not_shown_as_two() {
    for third in ["(3,4,5)", "$m"] {
        for read in ["$g.vertices[2].xs", "$g.vertices[$n].xs", "$l.points[2].xs"] {
            let doc = load(&format!(
                r#"<math name="m">(3,4,5)</math><mathInput name="n" prefill="2"/><graph><polygon name="g" vertices="(1,2) {third}"/><line name="l" through="(1,2) {third}"/></graph><p>{read}</p>"#
            ))
            .unwrap();
            assert!(
                doc.diagnostics()
                    .iter()
                    .any(|d| d.code == "cells-unsupported"),
                "{third} {read}: {:?}",
                doc.diagnostics()
            );
        }
    }
    let doc = load(
        r#"<graph><polygon name="g" vertices="(1,2,3) (3,4,5)"/></graph><p name="p"><math>($g.vertices[2].xs)</math></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "(3, 4, 5)"
    );
}

/// A copied or extended graph sends as many points of an intersection as
/// there are, as its original does: not a row past the live length.
#[test]
fn an_intersection_in_a_copy_sends_only_the_points_there_are() {
    for (line, points) in [("y=x", 2), ("y=2", 1), ("y=x+9", 0)] {
        for how in ["extend", "copy"] {
            let doc = load(&format!(
                r#"<graph name="g"><line name="l">{line}</line><circle name="r" radius="2"/><intersection name="i">$l $r</intersection></graph><graph name="h" {how}="$g"/>"#
            ))
            .unwrap();
            for graph in ["g", "h"] {
                let sent = drawn_as(&doc, graph);
                assert_eq!(
                    sent.iter().filter(|(tag, _)| tag == "point").count(),
                    points,
                    "{graph} ({how}) of {line}: {sent:?}"
                );
            }
        }
    }
}

/// An input written in math notation keeps its box in a copy, an extend
/// and a reference of what holds it; a reference to an input there is its
/// value, no box, in them too.
#[test]
fn an_input_in_math_is_drawn_in_a_copy_too() {
    fn boxes(root: &Tree) -> usize {
        (shown(root).iter())
            .filter(|t| ["mathInput", "textInput", "choiceInput"].contains(&t.as_str()))
            .count()
    }
    let choice = "<choiceInput inline><choice>1</choice><choice>2</choice></choiceInput>";
    for (inside, each) in [
        ("<m>x^2 + <mathInput/> x</m>", 1),
        ("<me>x = <textInput/></me>", 1),
        (
            "<md><mrow>x &= <mathInput/></mrow><mrow>y &= 2</mrow></md>",
            1,
        ),
        (&format!("<m>y = {choice} x</m>"), 1),
        ("<mathInput name=\"mi\"/><m>x + $mi</m>", 1),
    ] {
        for again in [
            "<section extend=\"$s\"/>",
            "<section copy=\"$s\"/>",
            "$s",
            "<section name=\"k\" copy=\"$s\"/><section extend=\"$k\"/>",
        ] {
            let source = format!("<section name=\"s\"><p>{inside}</p></section>{again}");
            let doc = load(&source).unwrap();
            let (_, root) = view(&doc, DisplayFlags::default());
            let times = 1 + again.matches("$s").count() + again.matches("$k").count();
            assert_eq!(boxes(&root), each * times, "{source}");
        }
    }
}

/// A button whose label holds math says so, for it to be typeset (#3993).
#[test]
fn a_buttons_label_with_math_says_it_has_latex() {
    for (label, latex) in [("Add <m>x^2</m>", true), ("Add one", false)] {
        let doc = load(&format!(
            r#"<number name="n">1</number><updateValue name="u" target="$n" newValue="2"><label>{label}</label></updateValue>"#
        ))
        .unwrap();
        let (v, root) = view(&doc, DisplayFlags::default());
        let Element::Component {
            properties: data_props,
            ..
        } = element(&root, &v, &doc, "u")
        else {
            panic!("an error box");
        };
        assert_eq!(data_props["labelHasLatex"], latex, "{label}");
    }
}

/// A missing point in a label is `＿`, as in a text (VALUES-1.3); a blank
/// math there is math still.
#[test]
fn a_missing_point_in_a_label_is_a_blank() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><setup><conditionalContent name="cc"><case condition="$b"><math name="m">1</math><point name="P">(3,4)</point></case></conditionalContent></setup><graph><shortDescription>g</shortDescription><point name="P1"><label>A $cc.P B</label></point><point name="P2"><label>A $cc.m B</label></point></graph>"#,
    )
    .unwrap();
    let sent = |doc: &Document| {
        let (_, root) = view(doc, DisplayFlags::default());
        serde_json::to_string(&root).unwrap()
    };
    assert!(sent(&doc).contains(r#""A ＿ B""#));
    assert!(sent(&doc).contains(r#""A \\(＿\\) B""#));
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[cells_core::Request { cell, value: 1.0 }]);
    assert!(sent(&doc).contains("3, 4"));
}

/// A reference to a list that extends a shape's points shows them, as the
/// list does: it showed nothing.
#[test]
fn a_reference_to_a_list_of_a_shapes_points_shows_them() {
    for source in [
        r#"<p>$v</p>"#,
        r#"<setup><list name="w" extend="$v"/></setup><p>$w</p>"#,
        r#"<p><repeat for="1">$v</repeat></p>"#,
    ] {
        let doc = load(&format!(
            r#"<setup><graph><polygon name="g" vertices="(1,2) (3,0)"/></graph><list name="v" extend="$g.vertices"/></setup>{source}"#
        ))
        .unwrap();
        let flat = View::new(&doc, Default::default(), Default::default()).tree(&doc);
        let json = serde_json::to_string(&flat).unwrap();
        let shown = json.matches("coordsLatex").count();
        assert_eq!(shown, 2, "{source}: {json}");
    }
}

/// A reference to an orbital diagram, or to an orbital diagram input's
/// `value` or `rows`, is drawn as the diagram, also after it changes; one
/// made into a text is that text (CORE-REQUESTS row 62). A diagram has no
/// `value` an author names (orbitalDiagram.no-value, #5588).
#[test]
fn an_orbital_diagram_referred_to_by_prop_is_drawn_as_one() {
    let mut doc = load(
        r#"<orbitalDiagramInput name="o" prefill="(u) (d)" prefillLabel="1s 2s"><label>o</label></orbitalDiagramInput>
           <orbitalDiagram name="d" labels="1s">(u)</orbitalDiagram>
           <p>$o</p><p>$o.value</p><p>$o.rows</p><p>$d</p><p><text extend="$o.value"/></p><p>$o.numRows</p>"#,
    )
    .unwrap();
    let drawn = |doc: &Document| {
        let (_, root) = view(doc, DisplayFlags::default());
        let mut out = Vec::new();
        for id in 0..root.elements.len() as u32 {
            if let Some(Element::Component {
                component_type: name,
                properties: data_props,
                ..
            }) = root.elements.get(&id)
                && ["orbitalDiagram", "text", "number"].contains(&name.as_str())
            {
                out.push(format!(
                    "{name} {}",
                    data_props.get("value").unwrap_or(&Value::Null)
                ));
            }
        }
        out
    };
    let u = r#"{"boxes":["U"],"orbitalText":"1s"}"#;
    let d = r#"{"boxes":["D"],"orbitalText":"2s"}"#;
    let as_text =
        Value::from(r#"[{"orbitalText":"1s","boxes":["U"]},{"orbitalText":"2s","boxes":["D"]}]"#);
    let [written, bare, value, rows, of, text, _] = &drawn(&doc)[..] else {
        panic!("{:?}", drawn(&doc));
    };
    assert_eq!(*written, format!("orbitalDiagram [{u}]"));
    assert_eq!(*bare, format!("orbitalDiagram [{u},{d}]"));
    assert_eq!(value, bare);
    assert_eq!(*rows, format!("orbitalDiagram [{d},{u}]"));
    assert_eq!(of, written);
    assert_eq!(*text, format!("text {as_text}"));
    let o = doc.resolve_path("o").unwrap();
    doc.act(o, "removeRow", &[]);
    assert_eq!(drawn(&doc)[2], *written);
}

/// Each point of a list that extends another and adds to it is drawn, the
/// added one too, and a point a reference puts there is dragged as it may
/// be itself.
#[test]
fn the_points_of_a_list_that_adds_to_its_source_are_drawn() {
    let doc = load(
        r#"<setup><list name="l"><point draggable="false">(1,2)</point> (3,0)</list></setup>
           <graph><list extend="$l">(8,8)</list></graph>"#,
    )
    .unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    let mut drawn = Vec::new();
    for id in 0..100 {
        if let Some(Element::Component {
            component_type: name,
            properties: data_props,
            ..
        }) = root.elements.get(&id)
            && name == "point"
        {
            // Left out where it may be.
            drawn.push(data_props.get("draggable") != Some(&Value::Bool(false)));
        }
    }
    assert_eq!(drawn, [false, true, true]);
}

/// An `<integer>` is shown rounded by its display settings, as a
/// `<number>` is (#3507).
#[test]
fn an_integer_is_shown_rounded_as_a_number_is() {
    let doc = load(
        r#"<p><integer displayDigits="2">12345</integer><integer displayDecimals="-2">12345</integer><integer padZeros displayDecimals="1">3.6</integer><integer>12345</integer><integer>$zz</integer></p>"#,
    )
    .unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    let mut shown: Vec<(u32, String)> = root
        .elements
        .iter()
        .filter_map(|(id, e)| match e {
            Element::Component {
                component_type: name,
                properties: data_props,
                ..
            } if name == "integer" => Some((*id, data_props["text"].as_str().unwrap().to_string())),
            _ => None,
        })
        .collect();
    shown.sort_unstable();
    let shown: Vec<&str> = shown.iter().map(|(_, t)| &t[..]).collect();
    assert_eq!(shown, ["12000", "12300", "4.0", "12345", "＿"]);
}

/// A math input that is bound, or has content or a `prefill`, starts as that
/// and not as its `prefillLatex`, in its box too, as in the current core.
#[test]
fn what_an_input_is_bound_to_wins_over_its_prefill_latex() {
    for attrs in [
        r#"prefillLatex="y" bindValueTo="$m"/>"#,
        r#"prefillLatex="$l" bindValueTo="$m"/>"#,
        r#"prefillLatex="y" prefill="x^2"/>"#,
        r#"prefillLatex="y" prefill="$m"/>"#,
        r#"prefillLatex="$l" prefill="$m"/>"#,
        r#"prefillLatex="y">$m</mathInput>"#,
        r#"prefillLatex="y"><math>x^2</math></mathInput>"#,
    ] {
        let doc = load(&format!(
            r#"<setup><math name="m">x^2</math><m name="l">y</m></setup><mathInput name="mi" {attrs}<p name="p">$mi|$mi.rawRendererValue</p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "x²|x^{2}", "{attrs}");
        let (mut v, _) = view(&doc, DisplayFlags::default());
        let root = v.tree(&doc);
        assert_eq!(
            props(element(&root, &v, &doc, "mi"))["rawRendererValue"],
            "x^{2}",
            "{attrs}"
        );
    }
}

/// With `hideNaN="false"` a number that is NaN shows as `NaN`; a blank is
/// still an empty box.
#[test]
fn a_blank_shows_an_empty_box_whatever_hide_nan_is() {
    for (content, want) in [("", ""), ("<math/>", ""), ("<number/>", "NaN")] {
        let doc = load(&format!(
            r#"<mathInput name="i" hideNaN="false">{content}</mathInput>"#
        ))
        .unwrap();
        let (mut v, _) = view(&doc, DisplayFlags::default());
        let root = v.tree(&doc);
        let shown = &props(element(&root, &v, &doc, "i"))["rawRendererValue"];
        assert_eq!(shown, want, "{content}");
    }
}

/// An error box that stands for a named element that could not be built
/// carries that element's html id, as DoenetViewer draws it (CORE-REQUESTS
/// row 250); one for an unnamed element, `_id_<n>`, as an element's.
#[test]
fn an_error_box_for_a_named_element_has_its_html_id() {
    let doc = load(r#"<text name="text1"><text>hello! <a name="a1"></text></text>"#).unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    let mut ids: Vec<Option<String>> = root
        .elements
        .values()
        .filter_map(|e| match e {
            Element::Error { html_id, .. } => Some(html_id.clone()),
            Element::Component { .. } => None,
        })
        .collect();
    ids.sort();
    let named: Vec<_> = ids
        .iter()
        .flatten()
        .filter(|id| !id.starts_with("_id_"))
        .collect();
    assert_eq!(named, ["a1", "text1"]);
    assert!(ids.iter().all(Option::is_some), "{ids:?}");
}

/// A container made from a reference that names nothing, with content of
/// its own, is sent as the blank with the reference's error box after it,
/// and what is written in it is not sent (DIAGNOSTICS-2.7, #4900).
#[test]
fn a_container_made_from_a_reference_that_names_nothing_is_a_blank_and_its_box() {
    let doc =
        load(r#"<p name="p">Hello</p><p extend="$p.badProp"> there<math name="m">1</math></p>"#)
            .unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    let Element::Component { children, .. } = &root.elements[&root.root] else {
        panic!("the document is an element")
    };
    let after_hello: Vec<String> = children
        .iter()
        .skip_while(|c| !matches!(c, Child::Element(_)))
        .skip(1)
        .map(|c| match c {
            Child::Text(t) => t.trim().to_string(),
            Child::Element(e) => match &root.elements[e] {
                Element::Component { component_type, .. } => component_type.clone(),
                Element::Error { .. } => "error".into(),
            },
        })
        .filter(|s| !s.is_empty())
        .collect();
    assert_eq!(after_hello, ["＿", "error"], "{children:?}");
    assert!(!shown(&root).iter().any(|n| n == "math"));
}

/// What an update says element `name` is now: the whole element it sends,
/// or the one sent before with the properties it sends.
fn after(
    before: &Tree,
    diff: &cells_core::api::TreeChanges,
    view: &View,
    doc: &Document,
    name: &str,
) -> std::collections::BTreeMap<String, Value> {
    let id = element_id(before, view, doc, name);
    let mut now = props(&before.elements[&id]).clone();
    match diff.elements.get(&id) {
        None => {}
        Some(change) => match (change.element(), change.properties()) {
            (Some(whole), _) => now = props(whole).clone(),
            (None, Some(changed)) => now.extend(changed.clone()),
            (None, None) => {}
        },
    }
    now
}

// A property that leaves an element, or changes inside a list, is sent
// (CORE-REQUESTS row 255): unchecking the input a circle's `filled` reads
// takes `filled` away, and the update must say so, not leave it filled.
#[test]
fn a_property_that_leaves_an_element_is_sent() {
    let doc_src = r#"<booleanInput name="bi" prefill="true"/><graph name="g"><circle name="c" filled="$bi"/><legend name="lg" displayClosedSwatches><label>c</label></legend></graph><p name="p">$bi</p>"#;
    let mut doc = load(doc_src).unwrap();
    let (mut v, before) = view(&doc, DisplayFlags::default());
    let filled = |p: &std::collections::BTreeMap<String, Value>| {
        p.get("filled").cloned().unwrap_or(Value::Bool(false))
    };
    assert_eq!(
        filled(props(element(&before, &v, &doc, "c"))),
        Value::Bool(true)
    );
    let bi = doc.resolve_path("bi").unwrap();
    let value = doc.prop_cells(bi, "value").unwrap()[0];
    let tick = doc.request(&[Request {
        cell: value,
        value: 0.0,
    }]);
    let diff = v.after_tick(&doc, &tick);
    let now = after(&before, &diff, &v, &doc, "c");
    assert_eq!(filled(&now), Value::Bool(false), "{diff:?}");
    // What a fresh tree holds now, the update gives too.
    let fresh = view(&doc, DisplayFlags::default()).1;
    let g = element_id(&before, &v, &doc, "g");
    let fresh_g = props(&fresh.elements[&g]).clone();
    assert_eq!(after(&before, &diff, &v, &doc, "g"), fresh_g, "{diff:?}");
    assert_eq!(
        now,
        props(&fresh.elements[&element_id(&before, &v, &doc, "c")]).clone()
    );
    // The legend's entry for it, inside a list, too.
    let lg = element_id(&before, &v, &doc, "lg");
    let entry =
        |p: &std::collections::BTreeMap<String, Value>| p["legendElements"][0]["filled"].clone();
    assert_eq!(entry(props(&before.elements[&lg])), Value::Bool(true));
    let fresh_lg = props(&fresh.elements[&lg]).clone();
    assert_eq!(entry(&fresh_lg), Value::Bool(false));
    assert_eq!(after(&before, &diff, &v, &doc, "lg"), fresh_lg, "{diff:?}");
}

/// What an update says `clickTarget` is now is what a fresh tree says, as
/// what decides it changes: the case around the action that names the text
/// (#5809), an index in the trigger (#5801), and the text's own `fixed`
/// (INHERITANCE-1.1).
#[test]
fn an_update_sends_a_click_target_as_what_decides_it_changes() {
    let action = |named: &str| {
        format!(
            r#"<number name="n">0</number><updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="{named}"/>"#
        )
    };
    let gated = format!(
        r#"<booleanInput name="i"/><text name="t">a</text><conditionalContent condition="$i">{}</conditionalContent>"#,
        action("$t")
    );
    let fixed = format!(
        r#"<booleanInput name="i" prefill="true"/><text name="t" fixed="$i">a</text>{}"#,
        action("$t")
    );
    let indexed = format!(
        r#"<mathInput name="i" prefill="0"/><repeatForSequence name="r" from="1" to="2"><text name="t">a</text></repeatForSequence>{}"#,
        action("$r[$i+1].t")
    );
    for (source, name) in [(&gated, "t"), (&fixed, "t"), (&indexed, "r[2].t")] {
        let mut doc = load(source).unwrap();
        let (mut v, mut before) = view(&doc, DisplayFlags::default());
        let i = doc.resolve_path("i").unwrap();
        let cell = doc.prop_cells(i, "value").unwrap()[0];
        let was = doc.cells[cell.index()];
        for value in [1.0 - was, was] {
            let tick = doc.request(&[Request { cell, value }]);
            let diff = v.after_tick(&doc, &tick);
            let now = after(&before, &diff, &v, &doc, name);
            before = view(&doc, DisplayFlags::default()).1;
            let fresh = props(element(&before, &v, &doc, name));
            assert_eq!(now["clickTarget"], fresh["clickTarget"], "{source}");
            assert_eq!(
                now["clickTarget"],
                Value::Bool((value == 1.0) == (source != &fixed)),
                "{source}"
            );
        }
    }
}

/// A copy's `<label>` is the copy's own, which says of the copy what its
/// source's says of the source (COPIES-1.4, #5135): what `$P2.label` shows,
/// and what is drawn, in that label's own style. An extend of the copy
/// shows the copy's, and a copy of the copy its own.
#[test]
fn a_copied_label_says_where_the_copy_is() {
    for copy in ["copy", "copyWithState"] {
        let mut doc = load(&format!(
            r#"<setup><styleDefinition styleNumber="3" textColor="red"/></setup><graph><point name="P">(0,0)<label styleNumber="3">a $P</label></point><point name="P2" {copy}="$P"/><point name="P3" copy="$P2"/><point name="P4" extend="$P2"/></graph><p name="p">$P.label|$P2.label|$P3.label|$P4.label</p>"#
        ))
        .unwrap();
        let (mut v, mut before) = view(&doc, DisplayFlags::default());
        for (name, to, expected) in [
            (
                "P2",
                [3.0, 4.0],
                ["a (0, 0)", "a (3, 4)", "a (0, 0)", "a (3, 4)"],
            ),
            (
                "P3",
                [5.0, 6.0],
                ["a (0, 0)", "a (3, 4)", "a (5, 6)", "a (3, 4)"],
            ),
            (
                "P",
                [-1.0, 2.0],
                ["a (-1, 2)", "a (3, 4)", "a (5, 6)", "a (3, 4)"],
            ),
        ] {
            let point = doc.resolve_path(name).unwrap();
            let asked: Vec<Request> = (doc.prop_cells(point, "xs").unwrap().iter())
                .zip(to)
                .map(|(&cell, value)| Request { cell, value })
                .collect();
            let tick = doc.request(&asked);
            let diff = v.after_tick(&doc, &tick);
            let drawn = ["P", "P2", "P3", "P4"]
                .map(|n| after(&before, &diff, &v, &doc, n)["labelForGraph"].clone());
            let latex = expected.map(|l| {
                let l = l.replace('(', r"\(\left( ").replace(')', r" \right)\)");
                Value::from(l)
            });
            assert_eq!(drawn, latex, "{copy}: {name}");
            before = view(&doc, DisplayFlags::default()).1;
            let read = doc.rendered_text(doc.resolve_path("p").unwrap());
            assert_eq!(read, expected.join("|"), "{copy}: {name}");
        }
        let color = |n: &str| props(element(&before, &v, &doc, n))["selectedStyle"].clone();
        for name in ["P2", "P3", "P4"] {
            assert_eq!(color(name), color("P"), "{copy}: {name}");
        }
    }
}

/// A vector or a point in a graph whose coordinates change in number (its
/// content read from an input) is sent again as it is then: with one
/// coordinate its view read that one alone, so gaining a second was sent
/// to no one.
#[test]
fn a_vector_that_gains_or_loses_a_coordinate_is_sent_again() {
    for object in [
        r#"<vector name="o">$mi</vector>"#,
        r#"<vector name="o" displacement="$mi"/>"#,
        r#"<vector name="o" head="$mi"/>"#,
        r#"<vector name="o" tail="$mi" displacement="$mi"/>"#,
        r#"<point name="o">$mi</point>"#,
    ] {
        for (from, to) in [
            ("3", "(3,4)"),
            ("(3,4)", "3"),
            ("(3,4)", "(3,4,5)"),
            ("(3,4,5)", "3"),
        ] {
            let mut doc = load(&format!(
                r#"<mathInput name="mi" prefill="{from}"/><graph>{object}</graph>"#
            ))
            .unwrap();
            let (mut v, before) = view(&doc, DisplayFlags::default());
            let mi = doc.resolve_path("mi").unwrap();
            let cell = doc.prop_cells(mi, "expr").unwrap()[0];
            let value = doc.parse_math_for(mi, to).unwrap();
            let tick = doc.request(&[Request { cell, value }]);
            let diff = v.after_tick(&doc, &tick);
            let fresh = view(&doc, DisplayFlags::default()).1;
            assert_eq!(
                &after(&before, &diff, &v, &doc, "o"),
                props(element(&fresh, &v, &doc, "o")),
                "{object}: {from} to {to}"
            );
        }
    }
}

/// A ray whose parts come to have different numbers of coordinates has no
/// value, so it isn't drawn (`ray.dimensions`, #5458): its endpoint and
/// its through point are sent as no coordinates, and as numbers again once
/// the parts agree.
#[test]
fn a_ray_whose_parts_disagree_on_their_coordinates_is_not_drawn() {
    for (ray, through) in [
        (
            r#"endpoint="(1,2)" direction="$d""#,
            serde_json::json!([3.0, 3.0]),
        ),
        (
            r#"endpoint="(1,2)" through="$d""#,
            serde_json::json!([2.0, 1.0]),
        ),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="d" prefill="(3,4)"/><graph><ray name="r" {ray}/></graph>"#
        ))
        .unwrap();
        let mut ends = |typed: &str| {
            let d = doc.resolve_path("d").unwrap();
            let cell = doc.prop_cells(d, "expr").unwrap()[0];
            let value = doc.parse_math_for(d, typed).unwrap();
            doc.request(&[Request { cell, value }]);
            let (v, tree) = view(&doc, DisplayFlags::default());
            let r = props(element(&tree, &v, &doc, "r"));
            [
                r["numericalEndpoint"].clone(),
                r["numericalThroughpoint"].clone(),
            ]
        };
        assert_eq!(
            ends("(1,2,3)"),
            [serde_json::json!([]), serde_json::json!([])],
            "{ray}"
        );
        assert_eq!(
            ends("(2,1)"),
            [serde_json::json!([1.0, 2.0]), through],
            "{ray}"
        );
    }
}

/// A case that turns moves the box of an error in it, and the page is sent
/// what draws it: after each change it holds what a new page would (the
/// error boxes of `cellsUpdatesKnown.ts`).
#[test]
fn an_error_box_moves_as_a_case_turns() {
    let boxed =
        r#"<conditionalContent><case condition="$b"><p>$nothing</p></case></conditionalContent>"#;
    for (held, off, on) in [
        (
            boxed.to_string(),
            vec!["document", "booleanInput", "error"],
            vec!["document", "booleanInput", "p", "error"],
        ),
        // Only the section draws it.
        (
            format!("<section>before {boxed} after</section><p>q</p>"),
            vec!["document", "booleanInput", "division", "error", "p"],
            vec!["document", "booleanInput", "division", "p", "error", "p"],
        ),
        (
            r#"<p hide="$b">a $nothing b</p>"#.to_string(),
            vec!["document", "booleanInput", "p", "error"],
            vec!["document", "booleanInput", "error"],
        ),
    ] {
        let mut doc = load(&format!(r#"<booleanInput name="b"/>{held}"#)).unwrap();
        let (mut v, mut page) = view(&doc, DisplayFlags::default());
        assert_eq!(shown(&page), off, "{held}");
        let b = doc.resolve_path("b").unwrap();
        let cell = doc.prop_cells(b, "value").unwrap()[0];
        for (value, want) in [(1.0, &on), (0.0, &off)] {
            let tick = doc.request(&[Request { cell, value }]);
            assert!(!tick.rebuilt);
            for (id, change) in v.after_tick(&doc, &tick).elements {
                if let Some(e) = change.element() {
                    page.elements.insert(id, e.clone());
                } else if let Some(now) = change.children()
                    && let Some(
                        Element::Component { children, .. } | Element::Error { children, .. },
                    ) = page.elements.get_mut(&id)
                {
                    *children = now.to_vec();
                }
            }
            assert_eq!(shown(&page), *want, "{held}: {value}");
            assert_eq!(shown(&v.tree(&doc)), *want, "{held}: {value}, a new page");
        }
    }
}

/// What starts an item, inside a `<div>`, is hidden and shown: where the
/// item's number sits is sent again (li.md, "what is hidden at the start of
/// an item is passed over, and the number moves as it is hidden and shown").
#[test]
fn an_items_number_moves_as_what_starts_it_in_a_div_is_hidden() {
    let mut doc = load(
        r#"<booleanInput name="b"/><ul><li name="i"><div><graph hide="$b"/><p>x</p></div></li></ul>"#,
    )
    .unwrap();
    let (mut v, page) = view(&doc, DisplayFlags::default());
    let at = |e: &Element| props(e)["firstChildListItemAlignment"].clone();
    assert_eq!(at(element(&page, &v, &doc, "i")), "flex-start");
    let id = element_id(&page, &v, &doc, "i");
    let b = doc.resolve_path("b").unwrap();
    let cell = doc.prop_cells(b, "value").unwrap()[0];
    for (value, want) in [(1.0, "baseline"), (0.0, "flex-start")] {
        let tick = doc.request(&[Request { cell, value }]);
        let sent = v.after_tick(&doc, &tick);
        let change = sent.elements.get(&id).expect("the item is sent");
        assert_eq!(
            change.properties().unwrap()["firstChildListItemAlignment"],
            want
        );
    }
}

/// An answer's button sits with its one input where a case, a repeat or a
/// select holds it too, as it does now: with another shown, or none, the
/// button is the answer's own (#3973).
#[test]
fn an_answers_button_follows_the_one_input_it_shows() {
    const MI: &str = r#"<mathInput name="i"/>"#;
    let cc = |condition: &str, held: &str| {
        format!(r#"<conditionalContent condition="{condition}">{held}</conditionalContent>"#)
    };
    // What the answer holds, and whether its button is its input's while
    // `$b` is off, on, and off again.
    for (held, off, on) in [
        (cc("true", MI), true, true),
        (cc("$b", MI), false, true),
        (format!("<p>{}</p>", cc("$b", MI)), false, true),
        (format!("{}{}", cc("$b", MI), cc("not $b", MI)), true, true),
        (format!("{}<textInput/>", cc("$b", MI)), true, false),
        (cc("$b", "<mathInput/><mathInput/>"), false, false),
        (format!(r#"<repeat for="1">{MI}</repeat>"#), true, true),
        (format!(r#"<repeat for="1 2">{MI}</repeat>"#), false, false),
        (
            format!("<select><option>{MI}</option></select>"),
            true,
            true,
        ),
        (format!("<p>{MI}</p>"), true, true),
        (format!("{MI}<textInput/>"), false, false),
    ] {
        let source = format!(
            r#"<booleanInput name="b"/><answer name="a">{held}<award><when>$b</when></award></answer>"#
        );
        let mut doc = load(&source).unwrap();
        let (mut v, _) = view(&doc, DisplayFlags::default());
        let a = doc.resolve_path("a").unwrap();
        let b = doc.resolve_path("b").unwrap();
        let value = doc.prop_cells(b, "value").unwrap()[0];
        let mut sent = {
            let (v, root) = view(&doc, DisplayFlags::default());
            props(element(&root, &v, &doc, "a")).clone()
        };
        let id = v.id_of(a).unwrap();
        for (turn, expected) in [(None, off), (Some(1.0), on), (Some(0.0), off)] {
            if let Some(value_now) = turn {
                let tick = doc.request(&[Request {
                    cell: value,
                    value: value_now,
                }]);
                let diff = v.after_tick(&doc, &tick);
                if let Some(changed) = diff.elements.get(&id) {
                    match (&changed.properties(), &changed.element()) {
                        (Some(state), _) => {
                            sent.extend(state.iter().map(|(k, v)| (k.clone(), v.clone())))
                        }
                        (None, Some(whole)) => sent = props(whole).clone(),
                        _ => {}
                    }
                }
            }
            for name in ["delegateCheckWorkToInput", "delegateCheckWork"] {
                assert_eq!(sent[name], Value::Bool(expected), "{source} {turn:?}");
            }
        }
    }
}

/// Which of a curve's Bézier controls a renderer draws (#3346): none of a
/// point whose `<controlVectors>` hides them, as it says now, and an end's
/// outer one only where the curve goes on past that end.
#[test]
fn a_curve_says_which_of_its_controls_show() {
    let mut doc = load(
        r#"<booleanInput name="b"/>
           <graph>
             <curve name="c" through="(-6,-4) (0,2) (6,-4)" extrapolateForward="$b"><bezierControls>
               <controlVectors>(2,2)</controlVectors><controlVectors hide>(3,0)</controlVectors><controlVectors hide="$b">(2,-2)</controlVectors>
             </bezierControls></curve>
             <curve name="d" through="(-6,-4) (0,2) (6,-4)" extrapolateBackward/>
             <curve name="e" through="(-6,-4) (0,2) (6,-4)"/>
           </graph>"#,
    )
    .unwrap();
    let of = |doc: &Document, name: &str| {
        let (v, root) = view(doc, DisplayFlags::default());
        let p = props(element(&root, &v, doc, name)).clone();
        [
            "hiddenControls",
            "extrapolateBackward",
            "extrapolateForward",
        ]
        .map(|k| p.get(k).cloned().unwrap_or_default())
    };
    let none = serde_json::Value::Null;
    let hidden = |third: bool| serde_json::json!([false, true, third]);
    assert_eq!(of(&doc, "c"), [hidden(false), none.clone(), none.clone()]);
    assert_eq!(of(&doc, "d"), [none.clone(), true.into(), none.clone()]);
    assert_eq!(of(&doc, "e"), [none.clone(), none.clone(), none.clone()]);
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[Request { cell, value: 1.0 }]);
    assert_eq!(of(&doc, "c"), [hidden(true), none, true.into()]);
}

/// An input a label names through a group or a repeat is sent as its value,
/// which follows it (REFERENCES-1.11, #5338); a paragraph shows the input.
#[test]
fn a_label_holding_an_input_shows_its_value() {
    let mut doc = load(
        r#"<setup><group name="g"><mathInput name="mi" prefill="7"/></group><repeat name="r" for="1 2" valueName="v"><mathInput prefill="$v"/></repeat></setup>
        <graph><point name="Q"><label>$g</label></point><point name="R"><label>$r</label></point></graph><p name="p">$Q.label $R.label</p><p name="q">$g</p>"#,
    )
    .unwrap();
    let labels = |root: &Tree| -> Vec<String> {
        let mut all: Vec<String> = root
            .elements
            .values()
            .filter_map(|e| match e {
                Element::Component {
                    component_type,
                    children,
                    ..
                } if component_type == "label" => Some(
                    children
                        .iter()
                        .map(|c| match c {
                            Child::Text(t) => t.as_str(),
                            _ => "[element]",
                        })
                        .collect(),
                ),
                _ => None,
            })
            .collect();
        all.sort();
        all
    };
    let (mut v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(labels(&root), ["1, 2", "7"]);
    assert!(matches!(
        element(&root, &v, &doc, "q"),
        Element::Component { children, .. } if matches!(children[..], [Child::Element(_)])
    ));
    let mi = doc.resolve_path("mi").unwrap();
    let entered = doc.prop_cells(mi, "value").unwrap()[0];
    let tick = doc.request(&[Request {
        cell: entered,
        value: 5.0,
    }]);
    let diff = v.after_tick(&doc, &tick);
    assert!(diff.elements.values().any(|u| {
        u.children()
            .is_some_and(|c| matches!(&c[..], [Child::Text(t)] if t == "5"))
    }));
    assert_eq!(labels(&v.tree(&doc)), ["1, 2", "5"]);
}

/// A `<problems>` lists the problems a repeat, a select, a conditional or a
/// group in it makes (#5633).
#[test]
fn problems_made_by_a_composite_are_items_of_the_list() {
    let doc = load(
        r#"<problems name="ps"><problem><p>one</p></problem><group><problem><p>two</p></problem>stray</group><repeat for="1 2"><problem><p>three</p></problem></repeat><conditionalContent condition="true"><problem><p>four</p></problem></conditionalContent></problems>"#,
    )
    .unwrap();
    let shown = format!("{:?}", view(&doc, DisplayFlags::default()).0);
    for p in ["one", "two", "three", "four"] {
        assert!(shown.contains(p), "{p}: {shown}");
    }
    assert!(!shown.contains("stray"), "{shown}");
}

/// A function in a list or a shuffle in a graph is drawn as its curve, not
/// as its formula (#5639).
#[test]
fn a_function_in_a_list_in_a_graph_is_a_curve() {
    for tag in ["list", "shuffle"] {
        let doc = load(&format!(
            r#"<function name="f">x/10</function><graph name="g"><{tag}>$f</{tag}></graph>"#
        ))
        .unwrap();
        let shown = format!("{:?}", view(&doc, DisplayFlags::default()).0);
        assert!(shown.contains("\"polyline\""), "{tag}: {shown}");
    }
}
