//! What a reader enters in an input that is disabled or fixed changes
//! nothing (INHERITANCE-1.1, INHERITANCE-1.4), whatever the input and
//! however it came to be so.

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::{Document, Request};

/// One thing a reader does to the input at a path.
enum Does {
    /// An action of the input's own.
    Act(&'static str, &'static [f64]),
    /// The value put in a prop of the input, or of its part at a path after
    /// it.
    Put(&'static str, &'static str, f64),
    /// Math typed into the input, or into its part.
    Math(&'static str),
    /// Text put in a prop of the input or of its part.
    Text(&'static str, &'static str),
    /// Text typed into the input, then entered.
    Edit,
}

use Does::*;

const MATCHES: &str = "<match><premise>A</premise><response>1</response></match><match><premise>B</premise><response>2</response></match>";
const CARDS: &str = "<pile><card>A</card><card>B</card></pile><pile><card>C</card></pile>";
const PROBLEMS: &str = "<problem name=\"q1\"><statement>q</statement><answer>5</answer></problem><problem><statement>r</statement><answer>6</answer></problem>";

/// Each input: its tag, its attributes, its children, and what a reader
/// does in it.
#[rustfmt::skip]
const INPUTS: &[(&str, &str, &str, &[Does])] = &[
    ("mathInput", "", "", &[Math("")]),
    ("textInput", "", "", &[Edit]),
    ("numberInput", "", "", &[Put("", "value", 7.0)]),
    ("booleanInput", "", "", &[Put("", "value", 1.0)]),
    ("choiceInput", "", "<choice>a</choice><choice>b</choice>", &[Act("updateSelectedIndices", &[1.0])]),
    ("choiceInput", "inline", "<choice>a</choice><choice>b</choice>", &[Act("updateSelectedIndices", &[1.0])]),
    ("choiceInput", "selectMultiple", "<choice>a</choice><choice>b</choice>", &[Act("updateSelectedIndices", &[1.0])]),
    ("slider", "", "", &[Put("", "value", 5.0)]),
    ("slider", "", "<number>1</number><number>5</number>", &[Put("", "value", 5.0)]),
    ("fractionInput", "", "", &[Math("[1]"), Math("[2]")]),
    ("matrixInput", "", "", &[Math("[1][1][1]"), Put("", "numRows", 3.0), Put("", "numColumns", 3.0)]),
    ("subsetOfRealsInput", "", "", &[Act("setToR", &[]), Act("addPoint", &[2.0])]),
    ("subsetOfRealsInput", r#"prefill="(1,3)""#, "", &[
        Act("clear", &[]), Act("togglePoint", &[0.0]), Act("movePoint", &[0.0, 2.0]),
        Act("deletePoint", &[0.0]), Act("toggleInterval", &[0.0]),
    ]),
    ("matching", "", MATCHES, &[Act("setMatch", &[1.0, 1.0, 1.0])]),
    ("cardSort", "", CARDS, &[Act("setMatch", &[1.0, 0.0, 1.0]), Act("setMatchWith", &[1.0, 2.0])]),
    ("parsons", "", "<block>a</block><block>b</block>", &[Act("updateArrangement", &[1.0, 2.0, 0.0, 0.0])]),
    ("codeEditor", "", "", &[Edit]),
    ("orbitalDiagramInput", "", "", &[Act("addRow", &[]), Act("addBox", &[])]),
    ("orbitalDiagramInput", r#"prefill="U" prefillLabel="1s""#, "", &[Act("removeBox", &[]), Act("addDownArrow", &[]), Act("removeArrow", &[])]),
    ("pretzel", "", PROBLEMS, &[Text(".q1[1]", "value")]),
];

/// A reader's entry of `value` in `prop` of the input at `at`.
fn enter(doc: &mut Document, at: &str, prop: &str, value: f64) {
    let input = doc.resolve_path(at).unwrap();
    let cell = doc.cell(at, doc.write_prop(input, prop)).unwrap();
    doc.request_from(input, &[Request { cell, value }]);
}

/// What `does` changed: the essential cells before and after, compared.
fn changes(doc: &mut Document, at: &str, does: &Does) -> bool {
    let u = doc.resolve_path(at).unwrap_or_else(|| panic!("no {at}"));
    let was = doc.save_state();
    match *does {
        Act(name, args) => {
            doc.act(u, name, args);
        }
        Put(part, prop, to) => enter(doc, &format!("{at}{part}"), prop, to),
        Math(part) => {
            let at = format!("{at}{part}");
            let of = doc.resolve_path(&at).unwrap();
            let to = doc.parse_math_for(of, "q").unwrap();
            enter(doc, &at, "expr", to);
        }
        Text(part, prop) => {
            let to = doc.intern("zz");
            enter(doc, &format!("{at}{part}"), prop, to);
        }
        Edit => {
            let to = doc.intern("zz");
            doc.act(u, "updateImmediateValue", &[to]);
            doc.act(u, "updateValue", &[]);
        }
    }
    format!("{was:?}") != format!("{:?}", doc.save_state())
}

#[test]
fn an_input_held_however_takes_nothing_entered() {
    let mut wrong = Vec::new();
    for (tag, attrs, kids, acts) in INPUTS {
        let one = |name: &str, more: &str| {
            format!(r#"<{tag} name="{name}" {attrs} {more}>{kids}</{tag}>"#)
        };
        let mut held = vec![(one("u", ""), false)];
        for hold in ["disabled", "fixed"] {
            held.extend([
                (one("u", hold), true),
                (
                    format!(
                        r#"<booleanInput name="on" prefill="true"/>{}"#,
                        one("u", &format!(r#"{hold}="$on""#))
                    ),
                    true,
                ),
                (format!("<section {hold}>{}</section>", one("u", "")), true),
                (
                    format!("<group {hold}><p>{}</p></group>", one("u", "")),
                    true,
                ),
                (
                    format!(
                        "<section {hold}>{}</section>",
                        one("u", &format!(r#"{hold}="false""#))
                    ),
                    false,
                ),
                (
                    format!(r#"{}<{tag} name="u" extend="$s"/>"#, one("s", hold)),
                    true,
                ),
                (
                    format!(r#"{}<{tag} name="u" copy="$s"/>"#, one("s", hold)),
                    true,
                ),
                (
                    format!(r#"{}<{tag} name="u" extend="$s" {hold}/>"#, one("s", "")),
                    true,
                ),
                (
                    format!(
                        r#"<group name="g" {hold}>{}</group><group name="h" extend="$g"/>"#,
                        one("u", "")
                    ),
                    true,
                ),
            ]);
        }
        held.push((
            format!(r#"{}<{tag} name="u" extend="$s"/>"#, one("s", "")),
            false,
        ));
        for (src, holds) in held {
            let at = if src.contains(r#"name="h""#) {
                "h.u"
            } else if src.contains("<repeat") {
                "r[2].u"
            } else {
                "u"
            };
            // As a consumer builds it, with only the cells something reads,
            // and with all of them.
            let tries = (acts.iter().enumerate()).flat_map(|a| [(a, true), (a, false)]);
            for ((k, does), pruned) in tries {
                let build = if pruned { load } else { load_unpruned };
                let mut doc = build(&src).unwrap();
                if let Some(d) = doc
                    .diagnostics()
                    .iter()
                    .find(|d| ["cells-unsupported", "cells-banned"].contains(&d.code))
                {
                    eprintln!("REFUSED {src}: {}", d.message);
                    break;
                }
                let (part, prop) = match *does {
                    Math(part) => (part, "expr"),
                    Put(part, prop, _) | Text(part, prop) => (part, prop),
                    Act(..) | Edit => ("", "disabled"),
                };
                if doc.cell(&format!("{at}{part}"), prop).is_none() {
                    wrong.push(format!("NO PART {part}.{prop} {pruned} {src}"));
                    continue;
                }
                // The later actions of a widget follow the earlier.
                if changes(&mut doc, at, does) == holds {
                    wrong.push(format!(
                        "{} {k} {pruned} {src}",
                        if holds { "TAKES" } else { "HELD" }
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_copied_pretzel_has_boxes_of_its_own() {
    let mut doc = load_unpruned(
        r#"<pretzel name="s"><problem name="q1"><statement>a</statement><answer>2</answer></problem><problem name="q2"><statement>b</statement><answer>3</answer></problem></pretzel>
        <pretzel name="c" copy="$s"/><pretzel name="x" extend="$s"/>"#,
    )
    .unwrap();
    let text = |doc: &Document, at: &str| {
        let v = doc.value(at, "response").unwrap();
        doc.text_of(v).unwrap_or("?").to_string()
    };
    let (one, two) = (doc.intern("1"), doc.intern("2"));
    enter(&mut doc, "c.q1[1]", "value", one);
    enter(&mut doc, "c.q2[1]", "value", two);
    assert_eq!(
        [text(&doc, "c.q1"), text(&doc, "s.q1"), text(&doc, "x.q1")],
        ["1", "", ""]
    );
    assert_eq!(doc.value("c", "creditAchievedIfSubmit"), Some(1.0));
    assert_eq!(doc.value("s", "creditAchievedIfSubmit"), Some(0.0));
    // An extend is the same pretzel.
    enter(&mut doc, "x.q1[1]", "value", two);
    assert_eq!(
        [text(&doc, "c.q1"), text(&doc, "s.q1"), text(&doc, "x.q1")],
        ["1", "2", "2"]
    );
}

#[test]
fn an_extend_that_selects_several_chooses_among_its_sources_choices() {
    let mut doc = load_unpruned(
        r#"<choiceInput name="s" selectMultiple><choice>a</choice><choice disabled>b</choice><choice>c</choice></choiceInput><choiceInput name="u" extend="$s"/>"#,
    )
    .unwrap();
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateSelectedIndices", &[1.0, 2.0, 3.0]);
    let ranks: Vec<f64> = (1..=3)
        .map(|k| doc.value(&format!("s[{k}]"), "selectedRank").unwrap())
        .collect();
    assert_eq!(ranks, [1.0, 0.0, 2.0]);
}
