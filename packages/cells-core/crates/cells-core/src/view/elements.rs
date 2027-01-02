//! What the viewer is sent of each component type: the element it stands
//! as, its props and its children. The bridge's contracts
//! (`contracts.ts`), ported type by type (ADR 0120, step 5); a type with
//! no contract here is sent by its tag with no props.

use crate::order::Gather;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::{Value, json};

use crate::components::ComponentType;
use crate::document::{CompIdx, Document};

use super::inputs;
use super::kinds::{TRANSPARENT, is};
use super::layout;
use super::read::{
    Reader, children_of_type, described_by, flag, hidden_by_hide, is_tag, prop_cell, shown_parent,
};
use super::values::js_number;

/// An element's props, by name.
pub(crate) type Props = BTreeMap<String, Value>;

/// The element's name by the component and whether it is in a graph.
pub(crate) type NameOf = fn(&Document, CompIdx, bool) -> Option<&'static str>;

/// What the viewer is sent of a component type.
pub(crate) struct Contract {
    /// The element's name; the component's tag by default.
    pub(crate) name: Option<&'static str>,
    /// The element's name when it depends on the component.
    pub(crate) name_of: Option<NameOf>,
    /// Its props.
    pub(crate) props: Option<fn(&mut Reader<'_>, CompIdx) -> Props>,
    /// Leave this child out of the element's children (a title drawn from
    /// a prop instead).
    pub(crate) exclude_child: Option<fn(&Document, CompIdx) -> bool>,
    /// Leave this child out by what the element reads (a paginator's
    /// page): the cells are recorded, so a change describes it again.
    pub(crate) exclude_child_read: Option<fn(&mut Reader<'_>, CompIdx, CompIdx) -> bool>,
    /// Only the element's children are in its graph (a graph's own).
    pub(crate) graph: bool,
    /// No children at all, text included: all it shows is in its props.
    pub(crate) no_children: bool,
    /// Only the child components this keeps, and no text: all else it
    /// shows is in its props (an `<m>`'s inputs, drawn over the slots its
    /// `latexTemplate` leaves for them).
    pub(crate) only_children: Option<fn(&Document, CompIdx) -> bool>,
}

impl Contract {
    /// A type sent by its tag with its children and no props.
    pub(crate) const PLAIN: Contract = Contract {
        name: None,
        name_of: None,
        props: None,
        exclude_child: None,
        exclude_child_read: None,
        graph: false,
        no_children: false,
        only_children: None,
    };
}

/// The contract of type `ty`, if this view has one.
pub(crate) fn contract(ty: ComponentType) -> Option<&'static Contract> {
    static BY_TYPE: OnceLock<Vec<Option<&'static Contract>>> = OnceLock::new();
    let by_type = BY_TYPE.get_or_init(|| {
        ComponentType::ALL
            .iter()
            .map(|t| contracts().find(|(tag, _)| *tag == t.tag()).map(|(_, c)| c))
            .collect()
    });
    *by_type.get(ty as usize)?
}

/// The tags of the types this view describes as the bridge does. The
/// parity check skips a document that shows a type the bridge has a
/// contract for and this list does not name.
pub fn ported_tags() -> Vec<&'static str> {
    contracts().map(|(tag, _)| tag).collect()
}

/// Every contract, by tag: the first of a tag is its own. The tables are
/// constant data, not code that builds them.
fn contracts() -> impl Iterator<Item = (&'static str, &'static Contract)> {
    let listed = |all: &'static [(&'static str, Contract)]| all.iter().map(|(tag, c)| (*tag, c));
    listed(own_contracts())
        // Values and math.
        .chain(listed(super::math::contracts()))
        .chain(super::math::operator_contracts())
        // Graphs and what is drawn in them, and the rest.
        .chain(listed(super::graph::contracts()))
        .chain(listed(super::rest::contracts()))
}

/// The contracts of the text, sections, inputs and layout, by tag.
fn own_contracts() -> &'static [(&'static str, Contract)] {
    const fn plain(tag: &'static str) -> (&'static str, Contract) {
        (tag, Contract::PLAIN)
    }
    const fn bare(tag: &'static str) -> (&'static str, Contract) {
        (
            tag,
            Contract {
                no_children: true,
                ..Contract::PLAIN
            },
        )
    }
    const fn named(tag: &'static str, name: &'static str) -> (&'static str, Contract) {
        (
            tag,
            Contract {
                name: Some(name),
                ..Contract::PLAIN
            },
        )
    }
    fn not_title(doc: &Document, k: CompIdx) -> bool {
        is_tag(doc, k, "title")
    }
    static ALL: &[(&str, Contract)] = &[
        (
            "document",
            Contract {
                // Its title (the last `<title>` child, REFERENCES-1.7),
                // drawn as the document's heading, as `DoenetViewer`'s
                // section renderer draws a document's at level 0.
                // One in a group there shows where it is written.
                props: Some(|r, c| {
                    let title = children_of_type(r.doc, c, "title")
                        .pop()
                        .and_then(|t| r.id_of(t));
                    let mut out = vec![("title", title.map_or(Value::Null, Value::from))];
                    if r.doc.parent(c).is_some() {
                        out.push(("nested", true.into()));
                    }
                    let lang = r.doc.marked_lang(c);
                    out.push(("renderedLang", lang.map_or(Value::Null, Value::from)));
                    props_from(&mut out)
                }),
                exclude_child: Some(|doc, k| {
                    is_tag(doc, k, "title")
                        && doc.parent(k).is_some_and(|p| is_tag(doc, p, "document"))
                }),
                ..Contract::PLAIN
            },
        ),
        plain("p"),
        plain("title"),
        // A `<feedback>` is a box of its own with a heading, as
        // `DoenetViewer` draws it; a `<conditionalContent>`, the same
        // type, stands as what it shows.
        (
            "conditionalContent",
            Contract {
                name_of: Some(|doc, c, _| doc.is_feedback(c).then_some("feedback")),
                props: Some(|r, c| {
                    if r.doc.is_feedback(c) {
                        props([("heading", r.word("feedback", "Feedback").into())])
                    } else {
                        Props::default()
                    }
                }),
                ..Contract::PLAIN
            },
        ),
        // A label drawn in a graph: its text, at its anchor, as a
        // text is.
        (
            "label",
            Contract {
                props: Some(|r, c| {
                    // A label elsewhere is drawn by its children, a
                    // click target when an action waits on a click on
                    // it, as the current core's label is (#4019).
                    if !r.in_graph {
                        return props([("clickTarget", r.click_target(c).into())]);
                    }
                    let value = super::inputs::label_value(r, c);
                    let mut out = props([
                        ("hasLatex", super::inputs::label_has_latex(&value).into()),
                        ("value", value.into()),
                    ]);
                    super::graph::insert_text_style(r, c, &mut out);
                    out
                }),
                ..Contract::PLAIN
            },
        ),
        // An element inside a text is a component of it, read by its
        // value alone (ADR 0053): the text draws no children.
        (
            "text",
            Contract {
                props: Some(|r, c| match atom_prop_name(r.doc, c) {
                    // An atom's diagram or configuration referred to
                    // by prop, drawn as the atom draws it.
                    Some("orbitalDiagram") => {
                        props([("value", super::rest::diagram_rows(&r.text(c, "value")))])
                    }
                    Some(_) => super::math::electron_configuration(r, c),
                    None => {
                        let value = r.text(c, "value");
                        // The bare `$ci.selectedValue` before a choice
                        // is the blank (REFERENCES-1.1's exception,
                        // CORE-REQUESTS row 141; #3722).
                        let input = selected_value_of(r, c);
                        let blank = input.is_some() && value == super::read::BLANK;
                        // So is a bare `$a` of an answer not yet
                        // submitted (answers.md, CORE-REQUESTS row 201);
                        // a `$t` of an empty text input is empty.
                        let answer = unsubmitted_answer_of(r, c);
                        let blank = blank
                            || (answer.is_some()
                                && (value.is_empty() || value == super::read::BLANK));
                        let value = if blank {
                            super::read::BLANK.to_string()
                        } else {
                            value
                        };
                        let mut out = props([
                            ("value", value.into()),
                            ("clickTarget", r.click_target(c).into()),
                        ]);
                        // Drawn as the JS viewer's `_blank`, announced as a blank;
                        // sent either way, since an update merges its props.
                        if input.is_some() || answer_of(r, c).is_some() {
                            out.insert("blank".to_string(), blank.into());
                        }
                        super::graph::insert_text_style(r, c, &mut out);
                        out
                    }
                }),
                name_of: Some(|doc, c, _| atom_prop_name(doc, c)),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
        (
            "section",
            Contract {
                name: Some("division"),
                props: Some(section_props),
                exclude_child: Some(not_title),
                ..Contract::PLAIN
            },
        ),
        (
            "aside",
            Contract {
                props: Some(aside_props),
                exclude_child: Some(not_title),
                ..Contract::PLAIN
            },
        ),
        (
            "hint",
            Contract {
                // Whether it is open, and its title (the last `<title>`
                // child, drawn in its heading), as a section's; with
                // none, the word it is headed with, in the document's
                // language, as the current core sends it (#5573).
                props: Some(|r, c| {
                    let title = match shown_title(r, c) {
                        Some(id) => Value::from(id),
                        None if title_child(r, c).is_none() => Value::from(r.text(c, "title")),
                        None => Value::Null,
                    };
                    props([("open", (r.num(c, "open") == 1.0).into()), ("title", title)])
                }),
                // Of several titles, the one it uses is drawn
                // (REFERENCES-1.7), as the current core draws a hint.
                exclude_child_read: Some(|r, c, k| {
                    is_tag(r.doc, k, "title") && title_child(r, c) != Some(k)
                }),
                ..Contract::PLAIN
            },
        ),
        (
            "ul",
            Contract {
                props: Some(list_props),
                ..Contract::PLAIN
            },
        ),
        (
            "ol",
            Contract {
                props: Some(list_props),
                ..Contract::PLAIN
            },
        ),
        (
            "li",
            Contract {
                props: Some(|r, c| {
                    props([
                        ("label", li_label(r, c).into()),
                        (
                            "firstChildListItemAlignment",
                            first_child_list_item_alignment(r, c).into(),
                        ),
                    ])
                }),
                ..Contract::PLAIN
            },
        ),
        // Text markup, characters and plain blocks: no props, each
        // drawn by its own tag, except where the other cores draw it
        // as another's.
        plain("em"),
        plain("alert"),
        named("term", "alert"),
        plain("q"),
        plain("sq"),
        plain("c"),
        plain("attr"),
        plain("span"),
        plain("tag"),
        plain("tagc"),
        // The prototype has no self-closing tag of its own: a `<tage>`
        // is a `<tag>` with `selfClosed`.
        (
            "tage",
            Contract {
                name: Some("tag"),
                props: Some(|_, _| props([("selfClosed", true.into())])),
                ..Contract::PLAIN
            },
        ),
        bare("ndash"),
        bare("mdash"),
        bare("nbsp"),
        bare("ellipsis"),
        bare("lq"),
        bare("rq"),
        bare("lsq"),
        bare("rsq"),
        bare("br"),
        bare("hr"),
        plain("div"),
        // A page (ADR 0058): on screen a block around its children,
        // which says it is a page for a printout's layout (PreTeXt
        // export lays pages out as a worksheet's).
        (
            "page",
            Contract {
                name: Some("div"),
                props: Some(|_, _| props([("page", true.into())])),
                ..Contract::PLAIN
            },
        ),
        plain("pre"),
        // How it leads a list item, for its top margin.
        (
            "blockQuote",
            Contract {
                props: Some(|r, c| props_of(layout::list_item_lead(r, c).into())),
                ..Contract::PLAIN
            },
        ),
        (
            "proof",
            Contract {
                props: Some(proof_props),
                exclude_child: Some(not_title),
                ..Contract::PLAIN
            },
        ),
        // Revealed by the reader (`revealSolution`), and closed again.
        (
            "solution",
            Contract {
                props: Some(|r, c| {
                    props([
                        ("open", r.bool(c, "open").into()),
                        ("canBeClosed", true.into()),
                        (
                            "sectionName",
                            disclosed_as(r, c, "section-name.solution", "Solution").into(),
                        ),
                        ("hide", false.into()),
                    ])
                }),
                exclude_child: Some(not_title),
                ..Contract::PLAIN
            },
        ),
        // Inputs, answers and buttons (step 5, PR 2).
        (
            "answer",
            Contract {
                props: Some(inputs::answer_props),
                ..Contract::PLAIN
            },
        ),
        (
            "slider",
            Contract {
                props: Some(inputs::slider_props),
                // Its numbers or texts are its items, which it draws
                // as its ticks, not as children (slider.items).
                exclude_child: Some(|doc, k| is_tag(doc, k, "number") || is_tag(doc, k, "text")),
                ..Contract::PLAIN
            },
        ),
        (
            "numberInput",
            Contract {
                props: Some(inputs::number_input_props),
                ..Contract::PLAIN
            },
        ),
        (
            "mathInput",
            Contract {
                props: Some(inputs::math_input_props),
                ..Contract::PLAIN
            },
        ),
        (
            "textInput",
            Contract {
                props: Some(inputs::text_input_props),
                ..Contract::PLAIN
            },
        ),
        (
            "booleanInput",
            Contract {
                props: Some(inputs::boolean_input_props),
                ..Contract::PLAIN
            },
        ),
        // Only its choices: the renderer finds them by position.
        (
            "choiceInput",
            Contract {
                props: Some(inputs::choice_input_props),
                exclude_child: Some(|doc, k| !is_tag(doc, k, "choice")),
                ..Contract::PLAIN
            },
        ),
        // Its premises and responses as shown (`matching::shown_children`):
        // the renderer finds them by slot.
        (
            "matching",
            Contract {
                props: Some(super::matching::matching_props),
                exclude_child: Some(|doc, k| {
                    !is_tag(doc, k, "premise") && !is_tag(doc, k, "matchResponse")
                }),
                ..Contract::PLAIN
            },
        ),
        // A card sort, drawn by `<matching>`'s renderer in its open
        // mode, as the current core's; its cards as premises.
        (
            "cardSort",
            Contract {
                name: Some("matching"),
                props: Some(super::matching::matching_props),
                exclude_child: Some(|doc, k| !is_tag(doc, k, "card")),
                ..Contract::PLAIN
            },
        ),
        (
            "card",
            Contract {
                name: Some("premise"),
                ..Contract::PLAIN
            },
        ),
        // A matching's response, by the current core's name for it.
        (
            "matchResponse",
            Contract {
                name: Some("response"),
                ..Contract::PLAIN
            },
        ),
        (
            "choice",
            Contract {
                props: Some(|_, _| Props::new()),
                ..Contract::PLAIN
            },
        ),
        // Buttons; a `<triggerSet>`'s `<updateValue>`s are what it
        // does, not what it shows.
        (
            "triggerSet",
            Contract {
                props: Some(|r, c| inputs::button_props(r, c, "triggerActions")),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
        (
            "callAction",
            Contract {
                props: Some(|r, c| inputs::button_props(r, c, "callAction")),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
        (
            "updateValue",
            Contract {
                props: Some(|r, c| inputs::button_props(r, c, "updateValue")),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
        // Layout (ADR 0089): resolved from the literal attributes.
        (
            "sideBySide",
            Contract {
                props: Some(|r, c| props_of(layout::side_by_side_props(r, c))),
                ..Contract::PLAIN
            },
        ),
        plain("stack"),
        // Its side-by-sides one above the other; each takes the
        // group's `widths` when it gives none.
        named("sbsGroup", "stack"),
        // Its size, top border and columns; what its cells inherit of
        // its alignment and borders reaches them.
        (
            "tabular",
            Contract {
                props: Some(|r, c| props_of(layout::tabular_props(r, c))),
                ..Contract::PLAIN
            },
        ),
        // A spreadsheet sends its grid of cells and settings, as the
        // current core's spreadsheet does: a renderer draws it as a
        // grid a reader types into (`onChange`), an exporter prints it.
        // Its `<cell>`s are drawn only through the grid.
        (
            "spreadsheet",
            Contract {
                props: Some(|r, c| props_of(layout::spreadsheet_props(r, c))),
                exclude_child: Some(|_, _| true),
                // Nor is text in it, which it doesn't use (#4137).
                only_children: Some(|_, _| true),
                ..Contract::PLAIN
            },
        ),
        (
            "row",
            Contract {
                props: Some(|r, c| props_of(layout::row_props(r, c))),
                ..Contract::PLAIN
            },
        ),
        (
            "cell",
            Contract {
                props: Some(|r, c| props_of(layout::cell_props(r, c))),
                ..Contract::PLAIN
            },
        ),
        (
            "table",
            Contract {
                props: Some(table_props),
                exclude_child: Some(not_title),
                ..Contract::PLAIN
            },
        ),
        // The PreTeXt wrappers, drawn as their children.
        plain("pretext"),
        plain("article"),
        plain("book"),
        plain("introduction"),
        plain("conclusion"),
        plain("statement"),
        (
            "figure",
            Contract {
                props: Some(figure_props),
                exclude_child: Some(|doc, k| is_tag(doc, k, "caption")),
                ..Contract::PLAIN
            },
        ),
        plain("caption"),
        // Its text is the marker's tooltip, and the marker its number
        // among the document's footnotes (ADR 0044).
        (
            "footnote",
            Contract {
                props: Some(|r, c| {
                    let tag = r.counter(c).map(|n| n.to_string()).unwrap_or_default();
                    props([
                        ("footnoteTag", tag.into()),
                        ("text", r.doc.rendered_text(c).into()),
                    ])
                }),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
    ];
    ALL
}

/// Props from name and value pairs.
pub(crate) fn props<const N: usize>(mut entries: [(&str, Value); N]) -> Props {
    props_from(&mut entries)
}

/// [`props`] of a slice, so compiled once and not for each count.
fn props_from(entries: &mut [(&str, Value)]) -> Props {
    let mut out = Props::new();
    for (k, v) in entries {
        out.insert(k.to_string(), std::mem::take(v));
    }
    out
}

/// A section's tag and the word its title shows, by its `label` cell: the
/// core's `SECTION_TAGS`, in order.
const SECTION_KINDS: &[(&str, &str)] = &[
    ("section", "Section"),
    ("subsection", "Section"),
    ("subsubsection", "Section"),
    ("problem", "Problem"),
    ("exercise", "Exercise"),
    ("example", "Example"),
    ("question", "Question"),
    ("activity", "Activity"),
    ("definition", "Definition"),
    ("note", "Note"),
    ("theorem", "Theorem"),
    ("paragraphs", "Paragraphs"),
    ("objectives", "Objectives"),
    ("part", "Part"),
    ("task", "Task"),
    ("problems", "Problems"),
    ("exercises", "Exercises"),
];

/// The `<title>` child it uses: of several, the last one written
/// (REFERENCES-1.7), so one added inside an extend replaces the referent's.
fn title_child(r: &mut Reader<'_>, c: CompIdx) -> Option<CompIdx> {
    described_by(r, c, "title")
}

/// The element of the title `c` uses ([`title_child`]), none where it, or a
/// group it is written in, is hidden.
fn shown_title(r: &mut Reader<'_>, c: CompIdx) -> Option<u32> {
    let title = title_child(r, c)?;
    let mut at = title;
    while at != c {
        if hidden_by_hide(r, at) {
            return None;
        }
        at = r.doc.parent(at)?;
    }
    r.id_of(title)
}

/// What a solution is headed by: its title, unless that is hidden, else the
/// word for it.
pub(super) fn disclosed_as(r: &mut Reader<'_>, c: CompIdx, word: &str, english: &str) -> String {
    if title_child(r, c).is_some() && shown_title(r, c).is_none() {
        return r.word(word, english);
    }
    r.text(c, "title")
}

/// A section's full number ("2.1"), as the core composes it (ADR 0054).
/// The `number` and `includeParentNumber` cells of it and its numbered
/// ancestors are read, so one that changes describes it again.
fn section_number(r: &mut Reader<'_>, c: CompIdx) -> String {
    let mut p = Some(c);
    while let Some(at) = p {
        if is_tag(r.doc, at, "section") || is_tag(r.doc, at, "aside") {
            r.num(at, "number");
            // A value may say whether it includes its parent's (#5348).
            r.num(at, "includeParentNumber");
        }
        p = r.doc.parent(at);
    }
    match r.doc.section_number(c) {
        Some(n) => n,
        None => js_number(r.num(c, "number")),
    }
}

/// A division's heading level, which DoenetViewer draws as
/// `h{level + 1}`: its written `level` when above zero (section.depth:
/// "level sets the depth"), else one deeper than its nearest sectioning
/// ancestor's, else 1. An aside, objectives, proof or paragraphs too
/// (aside.depth, #4149), where the current core fixes it at 3 or 4 (#4152).
fn division_level(r: &mut Reader<'_>, c: CompIdx) -> usize {
    if let Some(level) = r
        .doc
        .attr_through(c, "level")
        .and_then(|t| t.trim().parse::<f64>().ok())
        .filter(|v| *v > 0.0)
    {
        return level.round() as usize;
    }
    let mut p = r.doc.parent(c);
    while let Some(at) = p {
        if division_kind(r, at).is_some() {
            return division_level(r, at) + 1;
        }
        p = r.doc.parent(at);
    }
    1
}

/// The kind of sectioning tag `c` is, if it is one: an aside or a proof
/// by its type, a section's kind by its `label` cell, as
/// `section_props` reads it.
fn division_kind(r: &mut Reader<'_>, c: CompIdx) -> Option<&'static str> {
    if is_tag(r.doc, c, "aside") {
        return Some("aside");
    }
    if is_tag(r.doc, c, "proof") {
        return Some("proof");
    }
    if !is_tag(r.doc, c, "section") {
        return None;
    }
    let kind = r.num(c, "label");
    (kind >= 0.0 && kind.fract() == 0.0)
        .then(|| SECTION_KINDS.get(kind as usize))
        .flatten()
        .map(|(tag, _)| *tag)
        .or(Some("section"))
}

fn section_depth(doc: &Document, c: CompIdx) -> usize {
    let mut depth = 1;
    let mut p = doc.parent(c);
    while let Some(at) = p {
        if is_tag(doc, at, "section") {
            depth += 1;
        }
        p = doc.parent(at);
    }
    depth
}

/// Whether a division of tag `tag` is drawn boxed: its own `boxed`, else a
/// cascade's `boxAll` when it is one of the cascade's steps (ADR 0062),
/// else its tag's default, as in the current core.
fn section_boxed(doc: &Document, c: CompIdx, tag: &str) -> bool {
    if doc.attr_through(c, "boxed").is_some() {
        return flag(doc, c, "boxed");
    }
    if let Some(p) = shown_parent(doc, c)
        && is_tag(doc, p, "cascade")
        && flag(doc, p, "boxAll")
    {
        return true;
    }
    tag == "objectives"
}

/// A division's `collapsible` and `open`.
fn open_state(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let collapsible = r.bool(c, "collapsible");
    let open = !collapsible || r.bool(c, "openState");
    out.insert("collapsible".into(), collapsible.into());
    out.insert("open".into(), open.into());
}

fn division_props(
    r: &mut Reader<'_>,
    c: CompIdx,
    number: &str,
    division_type: &str,
    label: String,
    boxed: bool,
) -> Props {
    let title = shown_title(r, c);
    let titled = title_child(r, c).is_some();
    let level = division_level(r, c);
    let rename_to = renamed(r.doc, c, division_type);
    let prefix = title_prefix(r, c, number, &label, rename_to.clone(), titled);
    // An untitled division that is no list item is headed by its automatic
    // title, `{label} {codeNumber}` (section.heading): its name and its
    // number only as its title attributes ask. A list item's number is its
    // marker, whatever they say.
    let (label, number) = if !titled && !r.doc.is_list_item(c) {
        untitled_heading(r, c, number, rename_to.unwrap_or(label))
    } else {
        (label, number.to_string())
    };
    let number = number.as_str();
    let list_item = r.doc.is_list_item(c).then(|| (number.to_string(), title));
    let mut out = props([
        ("title", title.map_or(Value::Null, Value::from)),
        ("titlePrefix", prefix.into()),
        ("containerTag", container_tag(division_type).into()),
        ("codeNumber", number.into()),
        ("divisionDepth", level.into()),
        ("divisionType", division_type.into()),
        (
            "xrefLabel",
            json!({
                "label": label,
                "global_ident": number,
                "local_ident": number,
                "preferred_form": "Global",
            }),
        ),
    ]);
    open_state(r, c, &mut out);
    out.insert("boxed".into(), boxed.into());
    list_item_division(r, c, &mut out);
    // A list item (a `<part>`, a `<task>`, a `<problems>`' problem) is
    // headed by its number as its marker, "1.", then its title if it has
    // one (problem.parts, #4091): the number and the title element the
    // renderer draws it from, as the current core sends them.
    if let Some((number, title)) = list_item {
        out.insert("sectionNumber".into(), number.into());
        if let Some(title) = title {
            out.insert("titleChildName".into(), title.into());
        }
    }
    if boxed || out.get("collapsible") == Some(&Value::Bool(true)) {
        title_colors(r, c, &mut out);
    }
    out
}

/// The name and the number an untitled division's heading shows, as its
/// `title` composes them (section.title): its name, `word` (its
/// `renameTo` where it takes one, [`renamed`]), unless `includeAutoNameIfNoTitle="false"` or `noAutoTitle`
/// leaves it out, and its number the same by `includeAutoNumberIfNoTitle`;
/// `includeAutoName` and `includeAutoNumber` put each back.
fn untitled_heading(
    r: &mut Reader<'_>,
    c: CompIdx,
    number: &str,
    word: String,
) -> (String, String) {
    let doc = r.doc;
    let written_off = |name: &str| {
        doc.attr_through(c, name)
            .is_some_and(|t| t.trim().eq_ignore_ascii_case("false"))
    };
    let no_auto = flag(doc, c, "noAutoTitle");
    let with_name =
        flag(doc, c, "includeAutoName") || (!written_off("includeAutoNameIfNoTitle") && !no_auto);
    let with_number = flag(doc, c, "includeAutoNumber")
        || (!written_off("includeAutoNumberIfNoTitle") && !no_auto);
    let name = word;
    (
        if with_name { name } else { String::new() },
        if with_number {
            number.to_string()
        } else {
            String::new()
        },
    )
}

/// A division's `renameTo`, trimmed, where its tag takes one: on any
/// other it is an error at the attribute, and the division is drawn as if
/// it weren't written (CORE-REQUESTS row 207).
fn renamed(doc: &Document, c: CompIdx, division_type: &str) -> Option<String> {
    crate::components::containers::section::takes_rename_to(division_type)
        .then(|| doc.attr_through(c, "renameTo"))
        .flatten()
        .map(|n| n.trim().to_string())
}

/// What a titled division's heading shows before its title
/// (`titlePrefix`, section.heading): its number with `includeAutoNumber`
/// ("1. "), its name with `includeAutoName` ("Section: "), both with both
/// ("Section 2: "); else nothing. Its name is its `renameTo`, else the
/// word for its kind. An untitled division is headed by its automatic
/// title instead, so it has none.
fn title_prefix(
    r: &mut Reader<'_>,
    c: CompIdx,
    number: &str,
    word: &str,
    rename_to: Option<String>,
    titled: bool,
) -> String {
    if !titled {
        return String::new();
    }
    let name = rename_to.unwrap_or_else(|| word.to_string());
    let with_number = flag(r.doc, c, "includeAutoNumber") && !number.is_empty();
    let with_name = flag(r.doc, c, "includeAutoName") && !name.is_empty();
    match (with_name, with_number) {
        (true, true) => format!("{name} {number}: "),
        (true, false) => format!("{name}: "),
        (false, true) => format!("{number}. "),
        (false, false) => String::new(),
    }
}

/// Whether a division is drawn as a list item (a `<problems>`' problem,
/// a `<part>`) and how its number hangs: beside its lead in a grid when
/// an untitled, unboxed, uncollapsible item is led by something
/// (`useListItemGridLayout`), the lead's top margin dropped when it is a
/// component (`firstVisibleChildAdjustedForListItem`), and where the
/// number lines up with it (`firstChildListItemAlignment`).
fn list_item_division(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let doc = r.doc;
    // A step its cascade holds back shows none of its children, so it is
    // led by none, as the current core's `firstVisibleChild` is null then.
    // A step its cascade holds back shows only its cascade message, so it
    // is led by that message, or by nothing when it has none, as the
    // current core's `firstVisibleChild` is then.
    let held = r.revealed(c) == crate::document::Revealed::Heading;
    if doc.is_list_item(c) {
        follow_lead(r, c);
    }
    let lead = doc.first_visible_child(c).filter(|&l| {
        !held || matches!(l, crate::LeadChild::Component(k) if is_tag(doc, k, "cascadeMessage"))
    });
    out.insert("isListItem".into(), doc.is_list_item(c).into());
    out.insert("useListItemGridLayout".into(), lead.is_some().into());
    out.insert(
        "firstVisibleChildAdjustedForListItem".into(),
        matches!(lead, Some(crate::LeadChild::Component(_))).into(),
    );
    out.insert(
        "firstChildListItemAlignment".into(),
        if lead.is_none() {
            "none".into()
        } else {
            doc.first_child_list_item_alignment(c).into()
        },
    );
}

/// The element `DoenetViewer` draws a division of type `division_type`
/// in (its `containerTag`).
fn container_tag(division_type: &str) -> &'static str {
    match division_type {
        "aside" => "aside",
        "objectives" | "problem" | "exercise" | "question" | "activity" | "example"
        | "definition" | "note" | "theorem" | "proof" => "article",
        "part" | "task" => "div",
        _ => "section",
    }
}

/// Whether `c` has an answer inside it and each hides its correctness: then
/// `c` hides its own too, which would tell how they did
/// (answer.show-correctness, #5964).
fn answers_hide_correctness(r: &mut Reader<'_>, c: CompIdx) -> bool {
    let doc = r.doc;
    let (mut todo, mut found) = (vec![c], false);
    while let Some(at) = todo.pop() {
        for child in doc.children(at) {
            let crate::Child::Component(k) = child else {
                continue;
            };
            let scored = doc.component_type(k).scored();
            if matches!(scored, Some(crate::components::Scored::Item { .. }))
                && prop_cell(doc, k, "showCorrectness").is_some()
            {
                // Graded later, none of whose submissions is told right or
                // wrong.
                if flag(doc, k, "handGraded") {
                    continue;
                }
                if r.bool(k, "showCorrectness") {
                    return false;
                }
                found = true;
            } else {
                todo.push(k);
            }
        }
    }
    found
}

/// The color of a boxed or collapsible division's heading (#3350), as
/// the current core's `titleColor`: its heading color for the state its
/// credit puts it in, `completed` at full credit, `inProgress` above none,
/// else `notStarted`; in the light theme and the dark one. Its credit is
/// its progress, or its credit with `completedColorRequiresCredit`; none,
/// whatever is inside it, unless it keeps track of its own: it aggregates
/// its scores, or is a step of a cascade (`tracksProgress`). Where
/// correctness is hidden, by it, around it, by every answer in it or by the
/// host, it keeps the color it has before any submission, whatever its credit.
fn title_colors(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let Some(colors) = r
        .doc
        .heading_colors(c)
        .and_then(|j| serde_json::from_str::<Value>(&j).ok())
    else {
        return;
    };
    // As written, else as on the nearest section around it that writes it.
    let requires_credit = std::iter::successors(Some(c), |&at| r.doc.parent(at))
        .find(|&at| {
            r.doc
                .attr_through(at, "completedColorRequiresCredit")
                .is_some()
        })
        .is_some_and(|at| flag(r.doc, at, "completedColorRequiresCredit"));
    let credit_prop = if requires_credit {
        "creditAchieved"
    } else {
        "creditAchievedForProgress"
    };
    let step = shown_parent(r.doc, c).is_some_and(|p| is_tag(r.doc, p, "cascade"));
    let mut given = |prop: &str| prop_cell(r.doc, c, prop).map_or(0.0, |_| r.num(c, prop));
    let tracks = step || given("aggregateScores") == 1.0;
    // One with nothing to score has all its credit, though no progress; its
    // progress is never below its credit otherwise.
    let mut credit = match tracks {
        true => given(credit_prop).max(given("creditAchieved")),
        false => 0.0,
    };
    // Full credit with no progress is that of nothing to score, which no
    // submission changes.
    let hidden = !r.shows_correctness
        || (prop_cell(r.doc, c, "drawsCorrectness").is_some() && !r.bool(c, "drawsCorrectness"))
        || (credit > 0.0 && answers_hide_correctness(r, c));
    if hidden && credit > 0.0 && r.num(c, "creditAchievedForProgress") != 0.0 {
        credit = 0.0;
    }
    // The states in the order of the colors (`style/headings.rs`).
    let state = if credit == 1.0 {
        0
    } else if credit > 0.0 {
        1
    } else {
        2
    };
    for (key, theme) in [("titleColor", "light"), ("titleColorDarkMode", "dark")] {
        if let Some(color) = colors[theme].get(state).and_then(Value::as_str) {
            out.insert(key.into(), color.into());
        }
    }
}

fn section_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let number = section_number(r, c);
    let kind = r.num(c, "label");
    let (tag, word) = (kind >= 0.0 && kind.fract() == 0.0)
        .then(|| SECTION_KINDS.get(kind as usize))
        .flatten()
        .copied()
        .unwrap_or(("section", "Section"));
    let label = r.word(tag, word);
    let boxed = section_boxed(r.doc, c, tag);
    division_props(r, c, &number, tag, label, boxed)
}

fn aside_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let number = section_number(r, c);
    let label = r.word("aside", "Aside");
    division_props(r, c, &number, "aside", label, true)
}

fn proof_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let titled = title_child(r, c).is_some();
    let label = if titled {
        String::new()
    } else {
        r.word("proof", "Proof")
    };
    let boxed = flag(r.doc, c, "boxed");
    // A proof is unnumbered, its label's idents empty, but as an item of a
    // list (section.as-list, #5683).
    let number = r.num(c, "number");
    let number = if number.is_nan() {
        String::new()
    } else {
        js_number(number)
    };
    division_props(r, c, &number, "proof", label, boxed)
}

/// A table's title, its number (shared with the figures' counter, ADR
/// 0044) and how it is named.
fn table_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let title = title_child(r, c);
    let number = r.counter(c);
    // In the document's language where the host gave the word
    // (CORE-REQUESTS 217).
    let word = r.word("table-name", "Table");
    let name = match number {
        Some(n) => format!("{word} {n}"),
        None => word.clone(),
    };
    let ident = number.map(|n| n.to_string()).unwrap_or_default();
    let title_id = shown_title(r, c);
    let prefix = if flag(r.doc, c, "suppressTableNameInTitle") {
        String::new()
    } else if title.is_none() {
        name
    } else {
        format!("{name}: ")
    };
    props([
        ("title", title_id.map_or(Value::Null, Value::from)),
        ("titlePrefix", prefix.into()),
        ("codeNumber", ident.clone().into()),
        ("divisionDepth", section_depth(r.doc, c).into()),
        ("divisionType", "table".into()),
        (
            "xrefLabel",
            json!({
                "label": word,
                "global_ident": ident,
                "local_ident": ident,
                "preferred_form": "Global",
            }),
        ),
    ])
}

/// Props from name and value pairs.
fn props_of(mut entries: Vec<(&'static str, Value)>) -> Props {
    props_from(&mut entries)
}

fn figure_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let caption = described_by(r, c, "caption");
    let word = r.word("figure-name", "Figure");
    let name = match r.counter(c) {
        Some(n) => format!("{word} {n}"),
        None => word,
    };
    let caption_child = caption.and_then(|k| r.id_of(k));
    props([
        ("caption", "".into()),
        (
            "captionChild",
            caption_child.map_or(Value::Null, Value::from),
        ),
        (
            "figureNamePrefix",
            if caption.is_none() {
                name.clone()
            } else {
                format!("{name}: ")
            }
            .into(),
        ),
        ("figureName", name.into()),
        (
            "suppressFigureNameInCaption",
            flag(r.doc, c, "suppressFigureNameInCaption").into(),
        ),
    ])
    .into_iter()
    .chain(props_of(layout::list_item_lead(r, c).into()))
    .gathered()
}

/// A list's props (#3350): its `level`, and its `marker` as written, which
/// picks the marker over the level's.
fn list_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    props([
        ("level", list_level(r.doc, c).into()),
        ("marker", list_marker(r.doc, c).into()),
    ])
}

/// A list's `marker` as written or as the value it follows gives it, `""`
/// where it has none.
fn list_marker(doc: &Document, list: CompIdx) -> String {
    doc.attr_through(list, "marker")
        .map(|m| m.trim().to_string())
        .unwrap_or_default()
}

/// How an item's number lines up with what leads it
/// (`firstChildListItemAlignment`): `flex-start` when its lead asks for its
/// top, `baseline` for any other component lead, `none` when text or
/// nothing leads it.
fn first_child_list_item_alignment(r: &mut Reader<'_>, li: CompIdx) -> &'static str {
    follow_lead(r, li);
    let doc = r.doc;
    match doc.list_item_targets(li).first() {
        Some(&k) if doc.list_item_inline_alignment(k) == "flex-start" => "flex-start",
        Some(_) => "baseline",
        None => "none",
    }
}

/// Record the cells that say which child of `c` leads the item it is or
/// starts, down to the first that shows something: what `hide`s each before
/// it, and which case is shown. Whether one does.
pub(crate) fn follow_lead(r: &mut Reader<'_>, c: CompIdx) -> bool {
    use crate::components::{ListItemRole as Role, Renders, StructureKind};
    let doc = r.doc;
    for child in doc.children(c) {
        let k = match child {
            crate::Child::Component(k) => k,
            crate::Child::Text(t) if t.trim().is_empty() => continue,
            crate::Child::Text(_) => return true,
        };
        let ty = doc.component_type(k);
        let role = ty.def().list_item;
        if role == Some(Role::Naming) || hidden_by_hide(r, k) {
            continue;
        }
        match ty.structure_kind() {
            Some(StructureKind::Gate { active }) => {
                let active = doc.comp_cells(k)[active];
                if r.cell(active) == 1.0 && follow_lead(r, k) {
                    return true;
                }
            }
            Some(_) => {
                if follow_lead(r, k) {
                    return true;
                }
            }
            None => {
                if ty.def().renders == Renders::Never
                    || r.revealed(k) == crate::document::Revealed::Hidden
                {
                    continue;
                }
                if matches!(role, Some(Role::Wrapper | Role::Answer | Role::Panels)) {
                    follow_lead(r, k);
                }
                return true;
            }
        }
    }
    false
}

/// An item's marker, as the current core's `list.tsx` draws it: in an
/// `<ol>`, its place among the list's items shown (a hidden one takes no
/// number; those a repeat makes are the list's own), in the style the
/// list's `marker` picks by its first character, else that of its level,
/// `1.`, `a.`, `i.`, `A.`, `I.` and around again; in a `<ul>`, the bullet
/// its `marker` names, else its level's, `•`, `◦`, `▪` and around again
/// (#4123, #4126).
fn li_label(r: &mut Reader<'_>, c: CompIdx) -> String {
    const NUMBERED: [fn(usize) -> String; 5] = [
        |n| n.to_string(),
        |n| alpha(n),
        |n| roman(n),
        |n| alpha(n).to_uppercase(),
        |n| roman(n).to_uppercase(),
    ];
    const BULLETS: [&str; 3] = ["•", "◦", "▪"];
    let doc = r.doc;
    let Some(list) = item_list(doc, c) else {
        return "•".into();
    };
    let by_level = list_level(doc, list) - 1;
    let marker = list_marker(doc, list);
    if !is_tag(doc, list, "ol") {
        let named = crate::components::containers::check_work::BULLETS
            .iter()
            .position(|b| marker.eq_ignore_ascii_case(b));
        return BULLETS[named.unwrap_or(by_level % BULLETS.len())].into();
    }
    let named = marker
        .chars()
        .next()
        .and_then(|m| ['1', 'a', 'i', 'A', 'I'].iter().position(|&x| x == m));
    let style = NUMBERED[named.unwrap_or(by_level % NUMBERED.len())];
    let mut place = 0;
    for k in super::layout::child_components(doc, list) {
        if k == c {
            return format!("{}.", style(place + 1));
        }
        if is_tag(doc, k, "li") && !hidden_by_hide(r, k) {
            place += 1;
        }
    }
    // Not among its list's items: JavaScript's `findIndex` gives -1.
    "0.".into()
}

/// The `<ol>` or `<ul>` an item is in: the nearest component above it a
/// view does not look through (a repeat, a group).
fn item_list(doc: &Document, c: CompIdx) -> Option<CompIdx> {
    let mut p = doc.parent(c);
    while let Some(at) = p {
        if is_tag(doc, at, "ol") || is_tag(doc, at, "ul") {
            return Some(at);
        }
        if !is(doc.component_type(at), TRANSPARENT) {
            return None;
        }
        p = doc.parent(at);
    }
    None
}

/// A list's level, as the current core counts it: its `level` as written,
/// where that is above 0; else one past the list around it; with none, 2 in a division that is a list's item (a
/// `<part>`), else 1.
fn list_level(doc: &Document, list: CompIdx) -> usize {
    if let Some(level) = doc
        .attr_through(list, "level")
        .and_then(|t| t.trim().parse::<f64>().ok())
        .map(f64::round)
        .filter(|v| *v >= 1.0)
    {
        return level as usize;
    }
    let mut p = doc.parent(list);
    let mut division = None;
    while let Some(at) = p {
        if is_tag(doc, at, "ol") || is_tag(doc, at, "ul") {
            return list_level(doc, at) + 1;
        }
        if division.is_none() && doc.component_type(at).def().numbered.is_some() {
            division = Some(at);
        }
        p = doc.parent(at);
    }
    if division.is_some_and(|d| doc.is_list_item(d)) {
        2
    } else {
        1
    }
}

/// `n` in letters, `a` to `z`, then `aa`.
fn alpha(mut n: usize) -> String {
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push(b'a' + (n % 26) as u8);
        n /= 26;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// `n` in lowercase Roman numerals.
fn roman(mut n: usize) -> String {
    const PARTS: [(usize, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut out = String::new();
    for (value, letters) in PARTS {
        while n >= value {
            out.push_str(letters);
            n -= value;
        }
    }
    out
}

/// The name of a text that is an atom's `orbitalDiagram` or
/// `electronConfiguration` referred to by prop (`$o.orbitalDiagram`):
/// the current core makes them an `<orbitalDiagram>` and an
/// `<electronConfiguration>`, drawn as a diagram and as math. So are an
/// orbital diagram's `value`, and an orbital diagram input's `value` and
/// `rows`, an `<orbitalDiagram>` (CORE-REQUESTS row 62). A `<text>`
/// written to extend a diagram is a text.
pub(crate) fn atom_prop_name(doc: &Document, c: CompIdx) -> Option<&'static str> {
    let owner = *doc.components.settings_from.get(&c)?;
    let written = doc.components.dast_node[c.index()] != crate::dast::NodeId::NONE;
    if is_tag(doc, owner, "orbitalDiagram") || is_tag(doc, owner, "orbitalDiagramInput") {
        let cell = prop_cell(doc, c, "value")?;
        let holds = |prop: &str| prop_cell(doc, owner, prop) == Some(cell);
        return (!written && ["value", "rows"].iter().any(|p| holds(p)))
            .then_some("orbitalDiagram");
    }
    if !is_tag(doc, owner, "atom") {
        return None;
    }
    let cell = prop_cell(doc, c, "value")?;
    if prop_cell(doc, owner, "orbitalDiagram") == Some(cell) {
        (!written).then_some("orbitalDiagram")
    } else if prop_cell(doc, owner, "electronConfiguration") == Some(cell) {
        Some("math")
    } else {
        None
    }
}

/// The types whose element shows the check work of the answers inside
/// it, when it suppresses their own submit buttons.
const CHECK_WORK: &[&str] = &[
    "document", "section", "aside", "proof", "p", "div", "span", "ol", "ul", "li",
];

/// What a renderer shows of a container's section-wide check work, when
/// `c` is one of [`CHECK_WORK`] and suppresses its answers' buttons. When
/// it doesn't, and could (its check work is given by a reference), it says
/// so: the view sends no removal, so check work turned off must send
/// `false` over the `true` it sent while it was on (#3973).
pub(crate) fn check_work_props(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    if !CHECK_WORK.contains(&r.doc.component_type(c).tag()) {
        return;
    }
    let Some(suppress) = prop_cell(r.doc, c, "suppressAnswerSubmitButtons") else {
        return;
    };
    if !r.bool(c, "suppressAnswerSubmitButtons") {
        if r.doc.is_const(suppress) {
            return;
        }
        out.insert("createSubmitAllButton".into(), false.into());
        out.insert("suppressAnswerSubmitButtons".into(), false.into());
        return;
    }
    let num = |r: &mut Reader<'_>, name| Value::from(r.num(c, name));
    let entries = [
        (
            // None where the document submits by itself (`autoSubmit`), as
            // an answer's own isn't shown there (`showCheckWork`).
            "createSubmitAllButton",
            Value::from(r.bool(c, "createSubmitAllButton") && !r.doc.auto_submit()),
        ),
        ("suppressAnswerSubmitButtons", Value::from(true)),
        ("justSubmitted", Value::from(r.bool(c, "justSubmitted"))),
        // The credit its button reports (ADR 0097): its check work's
        // where that differs (every item weighing nothing), as
        // DoenetViewer reads `creditAchievedForCheckWork`, else its
        // credit (#3878).
        ("creditAchieved", {
            let for_check_work = r.num(c, "creditAchievedForCheckWork");
            Value::from(if for_check_work.is_nan() {
                r.num(c, "creditAchieved")
            } else {
                for_check_work
            })
        }),
        ("numSubmissions", num(r, "numSubmissions")),
        ("numAttemptsLeft", num(r, "numAttemptsLeft")),
        // A reader can't press it where the answers are disabled: in a
        // container written so, and in a read-only document.
        ("disabled", (r.kept_prop(c, "disabled") == Some(1.0)).into()),
        (
            "submitLabel",
            r.doc
                .attr_through(c, "submitLabel")
                .unwrap_or_else(|| r.word("answer-submit-label", "Check Work"))
                .into(),
        ),
        (
            "submitLabelNoCorrectness",
            r.doc
                .attr_through(c, "submitLabelNoCorrectness")
                .unwrap_or_else(|| r.word("answer-submit-label-no-correctness", "Submit Response"))
                .into(),
        ),
    ];
    out.extend(entries.into_iter().map(|(k, v)| (k.to_string(), v)));
    // Whether its button says how the submission did
    // (answer.show-correctness, #5846).
    if prop_cell(r.doc, c, "drawsCorrectness").is_some() {
        let shows = r.bool(c, "drawsCorrectness") && !answers_hide_correctness(r, c);
        out.insert("showCorrectness".into(), shows.into());
    }
}

/// The choice input whose `selectedValue` text `c` is a bare reference to
/// (no element of its own): it shares that cell.
/// The answer text `c` is a bare reference to (`$a`): a text made for
/// the reference, whose referent is an answer.
fn answer_of(r: &Reader<'_>, c: CompIdx) -> Option<CompIdx> {
    let doc = r.doc;
    if doc.components.dast_node[c.index()] != crate::dast::NodeId::NONE {
        return None;
    }
    doc.referent(c)
        .filter(|&a| doc.component_type(a).tag() == "answer")
}

/// [`answer_of`], while that answer has never been submitted.
fn unsubmitted_answer_of(r: &mut Reader<'_>, c: CompIdx) -> Option<CompIdx> {
    let a = answer_of(r, c)?;
    let n = r.num(a, "numSubmissions");
    (n.is_nan() || n == 0.0).then_some(a)
}

fn selected_value_of(r: &Reader<'_>, c: CompIdx) -> Option<CompIdx> {
    let doc = r.doc;
    if doc.components.dast_node[c.index()] != crate::dast::NodeId::NONE {
        return None;
    }
    let cell = super::read::prop_cell(doc, c, "value")?;
    (0..doc.n_components())
        .map(|i| CompIdx::new(i as u32))
        .find(|&ci| {
            doc.component_type(ci).tag() == "choiceInput"
                && super::read::prop_cell(doc, ci, "selectedValue") == Some(cell)
        })
}
