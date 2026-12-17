//! What the viewer is sent of each component type: the element it stands
//! as, its props and its children. The bridge's contracts
//! (`contracts.ts`), ported type by type (ADR 0120, step 5); a type with
//! no contract here is sent by its tag with no props.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::{Value, json};

use crate::components::ComponentType;
use crate::document::{Child, CompIdx, Document};

use super::inputs;
use super::kinds::{TRANSPARENT, is};
use super::read::{Reader, children_of_type, flag, is_tag, prop_cell, shown_parent};
use super::values::js_number;

/// An element's props, by name.
pub(crate) type Props = BTreeMap<String, Value>;

/// What the viewer is sent of a component type.
#[derive(Default)]
pub(crate) struct Contract {
    /// The element's name; the component's tag by default.
    pub(crate) name: Option<&'static str>,
    /// The element's name when it depends on the component.
    pub(crate) name_of: Option<fn(&Document, CompIdx) -> Option<&'static str>>,
    /// Its props.
    pub(crate) props: Option<fn(&mut Reader<'_>, CompIdx) -> Props>,
    /// Leave this child out of the element's children (a title drawn from
    /// a prop instead).
    pub(crate) exclude_child: Option<fn(&Document, CompIdx) -> bool>,
    /// Only the element's children are in its graph (a graph's own).
    pub(crate) graph: bool,
    /// No children at all, text included: all it shows is in its props.
    pub(crate) no_children: bool,
}

/// The contract of type `ty`, if this view has one.
pub(crate) fn contract(ty: ComponentType) -> Option<&'static Contract> {
    static BY_TYPE: OnceLock<Vec<Option<usize>>> = OnceLock::new();
    let by_type = BY_TYPE.get_or_init(|| {
        let all = contracts();
        ComponentType::ALL
            .iter()
            .map(|t| all.iter().position(|(tag, _)| *tag == t.tag()))
            .collect()
    });
    let i = (*by_type.get(ty as usize)?)?;
    contracts().get(i).map(|(_, c)| c)
}

/// The tags of the types this view describes as the bridge does. The
/// parity check skips a document that shows a type the bridge has a
/// contract for and this list does not name.
pub fn ported_tags() -> Vec<&'static str> {
    contracts().iter().map(|(tag, _)| *tag).collect()
}

fn contracts() -> &'static [(&'static str, Contract)] {
    static ALL: OnceLock<Vec<(&'static str, Contract)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let plain = |tag| (tag, Contract::default());
        let bare = |tag| {
            (
                tag,
                Contract {
                    no_children: true,
                    ..Contract::default()
                },
            )
        };
        let named = |tag, name| {
            (
                tag,
                Contract {
                    name: Some(name),
                    ..Contract::default()
                },
            )
        };
        let not_title: fn(&Document, CompIdx) -> bool = |doc, k| is_tag(doc, k, "title");
        vec![
            plain("document"),
            plain("p"),
            plain("title"),
            // An element inside a text is a component of it, read by its
            // value alone (ADR 0053): the text draws no children.
            (
                "text",
                Contract {
                    props: Some(|r, c| {
                        props([
                            ("value", r.text(c, "value").into()),
                            ("clickTarget", r.doc.click_target(c).into()),
                        ])
                    }),
                    name_of: Some(atom_prop_name),
                    no_children: true,
                    ..Contract::default()
                },
            ),
            (
                "section",
                Contract {
                    name: Some("division"),
                    props: Some(section_props),
                    exclude_child: Some(not_title),
                    ..Contract::default()
                },
            ),
            (
                "aside",
                Contract {
                    props: Some(aside_props),
                    exclude_child: Some(not_title),
                    ..Contract::default()
                },
            ),
            (
                "hint",
                Contract {
                    props: Some(|r, c| props([("open", (r.num(c, "open") == 1.0).into())])),
                    ..Contract::default()
                },
            ),
            (
                "ul",
                Contract {
                    props: Some(|r, c| {
                        props([("listDepth", json!({ "Ul": list_depth(r.doc, c) }))])
                    }),
                    ..Contract::default()
                },
            ),
            (
                "ol",
                Contract {
                    props: Some(|r, c| {
                        props([("listDepth", json!({ "Ol": list_depth(r.doc, c) }))])
                    }),
                    ..Contract::default()
                },
            ),
            (
                "li",
                Contract {
                    props: Some(|r, c| props([("label", li_label(r.doc, c).into())])),
                    ..Contract::default()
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
                    ..Contract::default()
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
            // A page (ADR 0058): on screen a block around its children.
            named("page", "div"),
            plain("pre"),
            plain("blockQuote"),
            (
                "proof",
                Contract {
                    props: Some(proof_props),
                    exclude_child: Some(not_title),
                    ..Contract::default()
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
                            ("sectionName", r.word("solution", "Solution").into()),
                            ("hide", false.into()),
                        ])
                    }),
                    ..Contract::default()
                },
            ),
            // Inputs, answers and buttons (step 5, PR 2).
            (
                "answer",
                Contract {
                    props: Some(inputs::answer_props),
                    ..Contract::default()
                },
            ),
            (
                "slider",
                Contract {
                    props: Some(inputs::slider_props),
                    ..Contract::default()
                },
            ),
            (
                "numberInput",
                Contract {
                    props: Some(inputs::number_input_props),
                    ..Contract::default()
                },
            ),
            (
                "mathInput",
                Contract {
                    props: Some(inputs::math_input_props),
                    ..Contract::default()
                },
            ),
            (
                "textInput",
                Contract {
                    props: Some(inputs::text_input_props),
                    ..Contract::default()
                },
            ),
            (
                "booleanInput",
                Contract {
                    props: Some(inputs::boolean_input_props),
                    ..Contract::default()
                },
            ),
            // Only its choices: the renderer finds them by position.
            (
                "choiceInput",
                Contract {
                    props: Some(inputs::choice_input_props),
                    exclude_child: Some(|doc, k| !is_tag(doc, k, "choice")),
                    ..Contract::default()
                },
            ),
            (
                "choice",
                Contract {
                    props: Some(|_, _| Props::new()),
                    ..Contract::default()
                },
            ),
            // Buttons; a `<triggerSet>`'s `<updateValue>`s are what it
            // does, not what it shows.
            (
                "triggerSet",
                Contract {
                    props: Some(|r, c| inputs::button_props(r, c, "triggerActions")),
                    no_children: true,
                    ..Contract::default()
                },
            ),
            (
                "callAction",
                Contract {
                    props: Some(|r, c| inputs::button_props(r, c, "callAction")),
                    no_children: true,
                    ..Contract::default()
                },
            ),
            (
                "updateValue",
                Contract {
                    props: Some(|r, c| inputs::button_props(r, c, "updateValue")),
                    no_children: true,
                    ..Contract::default()
                },
            ),
            // Layout (ADR 0089): the attributes as written, which the viewer
            // resolves.
            (
                "sideBySide",
                Contract {
                    props: Some(side_by_side_props),
                    ..Contract::default()
                },
            ),
            plain("stack"),
            // Its side-by-sides one above the other; each takes the
            // group's widths, margins and alignments, as written, when it
            // gives none.
            (
                "sbsGroup",
                Contract {
                    name: Some("stack"),
                    props: Some(|r, c| written(r.doc, c, PANEL_ATTRIBUTES)),
                    ..Contract::default()
                },
            ),
            // Its size, alignment and borders, and its `<column>`s', which
            // its rows and cells fall back on.
            (
                "tabular",
                Contract {
                    props: Some(tabular_props),
                    ..Contract::default()
                },
            ),
            // A spreadsheet shows as a table.
            named("spreadsheet", "tabular"),
            (
                "row",
                Contract {
                    props: Some(|r, c| written(r.doc, c, ROW_ATTRIBUTES)),
                    ..Contract::default()
                },
            ),
            (
                "cell",
                Contract {
                    props: Some(|r, c| written(r.doc, c, CELL_ATTRIBUTES)),
                    ..Contract::default()
                },
            ),
            (
                "table",
                Contract {
                    props: Some(table_props),
                    exclude_child: Some(not_title),
                    ..Contract::default()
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
                    ..Contract::default()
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
                    ..Contract::default()
                },
            ),
        ]
    })
}

fn props<const N: usize>(entries: [(&str, Value); N]) -> Props {
    entries
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect()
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

/// The last `<title>` child: of several, the last one written is used, so
/// one added inside an extend replaces the referent's.
fn title_child(doc: &Document, c: CompIdx) -> Option<CompIdx> {
    children_of_type(doc, c, "title").last().copied()
}

/// A section's full number ("2.1"), as the core composes it (ADR 0054).
/// The `number` cells of it and its numbered ancestors are read, so a
/// count that changes describes it again.
fn section_number(r: &mut Reader<'_>, c: CompIdx) -> String {
    let mut p = Some(c);
    while let Some(at) = p {
        if is_tag(r.doc, at, "section") || is_tag(r.doc, at, "aside") {
            r.num(at, "number");
        }
        p = r.doc.parent(at);
    }
    match r.doc.section_number(c) {
        Some(n) => n,
        None => js_number(r.num(c, "number")),
    }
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

/// A division's `boxed` as written, and its cascade's `boxAll` when it is
/// one of the cascade's steps (ADR 0062): the viewer draws the box from
/// them and its type.
fn boxed_attributes(doc: &Document, c: CompIdx, out: &mut Props) {
    let box_all = shown_parent(doc, c)
        .filter(|&p| is_tag(doc, p, "cascade"))
        .and_then(|p| doc.attr_text(p, "boxAll"));
    out.insert("boxed".into(), doc.attr_text(c, "boxed").into());
    out.insert("cascadeBoxAll".into(), box_all.into());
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
) -> Props {
    let title = title_child(r.doc, c).and_then(|t| r.id_of(t));
    let mut out = props([
        ("title", title.map_or(Value::Null, Value::from)),
        ("titlePrefix", "".into()),
        ("codeNumber", number.into()),
        ("divisionDepth", section_depth(r.doc, c).into()),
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
    boxed_attributes(r.doc, c, &mut out);
    out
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
    division_props(r, c, &number, tag, label)
}

fn aside_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let number = section_number(r, c);
    let label = r.word("aside", "Aside");
    division_props(r, c, &number, "aside", label)
}

fn proof_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let titled = title_child(r.doc, c).is_some();
    let label = if titled {
        String::new()
    } else {
        r.word("proof", "Proof")
    };
    // A proof is unnumbered: its label's idents are empty.
    division_props(r, c, "", "proof", label)
}

/// A table's title, its number (shared with the figures' counter, ADR
/// 0044) and how it is named.
fn table_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let title = title_child(r.doc, c);
    let number = r.counter(c);
    let name = match number {
        Some(n) => format!("Table {n}"),
        None => "Table".into(),
    };
    let ident = number.map(|n| n.to_string()).unwrap_or_default();
    let title_id = title.and_then(|t| r.id_of(t));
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
                "label": "Table",
                "global_ident": ident,
                "local_ident": ident,
                "preferred_form": "Global",
            }),
        ),
    ])
}

/// Props from name and value pairs.
/// The layout attributes of each container (ADR 0089), sent as written:
/// the viewer resolves them (ADR 0120, step 5).
const PANEL_ATTRIBUTES: &[&str] = &["widths", "width", "margins", "valigns", "valign"];
const TABULAR_ATTRIBUTES: &[&str] = &[
    "width",
    "height",
    "halign",
    "valign",
    "topBorder",
    "startBorder",
    "bottomBorder",
    "endBorder",
];
const COLUMN_ATTRIBUTES: &[&str] = &["width", "halign", "topBorder", "endBorder"];
const ROW_ATTRIBUTES: &[&str] = &["halign", "valign", "startBorder", "bottomBorder", "header"];
const CELL_ATTRIBUTES: &[&str] = &["halign", "bottomBorder", "endBorder", "colSpan"];

/// Each of `names` as `c` writes it, else as the component it copies
/// writes it; null when neither does.
fn written(doc: &Document, c: CompIdx, names: &[&str]) -> Props {
    names
        .iter()
        .map(|&name| (name.to_string(), doc.attr_through(c, name).into()))
        .collect()
}

/// The component children of `c`, looked through those that stand as
/// their children.
fn child_components(doc: &Document, c: CompIdx) -> Vec<CompIdx> {
    let mut out = Vec::new();
    for child in doc.children(c) {
        if let Child::Component(k) = child {
            if is(doc.component_type(k), TRANSPARENT) {
                out.extend(child_components(doc, k));
            } else {
                out.push(k);
            }
        }
    }
    out
}

/// The nearest component above `c` that is not looked through, if it is
/// of type `tag`.
fn parent_of_type(doc: &Document, c: CompIdx, tag: &str) -> Option<CompIdx> {
    let mut p = doc.parent(c);
    while let Some(at) = p {
        if is_tag(doc, at, tag) {
            return Some(at);
        }
        if !is(doc.component_type(at), TRANSPARENT) {
            return None;
        }
        p = doc.parent(at);
    }
    None
}

/// A side-by-side's widths, margins and alignments as written, and the
/// `<sbsGroup>` it sits in, whose own the viewer falls back on.
fn side_by_side_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let mut out = written(r.doc, c, PANEL_ATTRIBUTES);
    let group = parent_of_type(r.doc, c, "sbsGroup").and_then(|g| r.ancestor_id(g));
    out.insert("sbsGroup".into(), group.into());
    out
}

/// A tabular's size, alignment and borders as written, and each of its
/// `<column>`s'.
fn tabular_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let doc = r.doc;
    let mut out = written(doc, c, TABULAR_ATTRIBUTES);
    let columns: Vec<Value> = child_components(doc, c)
        .into_iter()
        .filter(|&k| is_tag(doc, k, "column"))
        .map(|k| Value::Object(written(doc, k, COLUMN_ATTRIBUTES).into_iter().collect()))
        .collect();
    out.insert("columns".into(), columns.into());
    out
}

fn figure_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let caption = children_of_type(r.doc, c, "caption").first().copied();
    let name = match r.counter(c) {
        Some(n) => format!("Figure {n}"),
        None => "Figure".into(),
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
}

fn list_depth(doc: &Document, c: CompIdx) -> usize {
    let mut depth = 1;
    let mut p = doc.parent(c);
    while let Some(at) = p {
        if is_tag(doc, at, "ol") || is_tag(doc, at, "ul") {
            depth += 1;
        }
        p = doc.parent(at);
    }
    depth
}

/// An item's marker: its place among its `<ol>`'s items, or a bullet.
fn li_label(doc: &Document, c: CompIdx) -> String {
    let Some(parent) = doc.parent(c).filter(|&p| is_tag(doc, p, "ol")) else {
        return "•".into();
    };
    let position = doc
        .children(parent)
        .filter_map(|child| match child {
            Child::Component(k) if is_tag(doc, k, "li") => Some(k),
            _ => None,
        })
        .position(|k| k == c);
    // Not among its parent's children: JavaScript's `findIndex` gives -1.
    format!("{}.", position.map_or(0, |i| i + 1))
}

/// The name of a text that is an atom's `orbitalDiagram` or
/// `electronConfiguration` referred to by prop (`$o.orbitalDiagram`):
/// the current core makes them an `<orbitalDiagram>` and an
/// `<electronConfiguration>`, drawn as a diagram and as math.
fn atom_prop_name(doc: &Document, c: CompIdx) -> Option<&'static str> {
    let owner = *doc.components.settings_from.get(&c)?;
    if !is_tag(doc, owner, "atom") {
        return None;
    }
    let cell = prop_cell(doc, c, "value")?;
    if prop_cell(doc, owner, "orbitalDiagram") == Some(cell) {
        Some("orbitalDiagram")
    } else if prop_cell(doc, owner, "electronConfiguration") == Some(cell) {
        Some("math")
    } else {
        None
    }
}

/// The types whose element shows the check work of the answers inside
/// it, when it suppresses their own submit buttons.
const CHECK_WORK: &[&str] = &["document", "section", "p", "div", "span", "ol", "ul", "li"];

/// What a renderer shows of a container's section-wide check work, when
/// `c` is one of [`CHECK_WORK`] and suppresses its answers' buttons.
pub(crate) fn check_work_props(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    if !CHECK_WORK.contains(&r.doc.component_type(c).tag())
        || !r.bool(c, "suppressAnswerSubmitButtons")
    {
        return;
    }
    let num = |r: &mut Reader<'_>, name| Value::from(r.num(c, name));
    let entries = [
        (
            "createSubmitAllButton",
            Value::from(r.bool(c, "createSubmitAllButton")),
        ),
        ("suppressAnswerSubmitButtons", Value::from(true)),
        ("justSubmitted", Value::from(r.bool(c, "justSubmitted"))),
        ("creditAchieved", num(r, "creditAchieved")),
        ("numSubmissions", num(r, "numSubmissions")),
        ("numAttemptsLeft", num(r, "numAttemptsLeft")),
        (
            "submitLabel",
            r.doc
                .attr_text(c, "submitLabel")
                .unwrap_or_else(|| "Check Work".into())
                .into(),
        ),
        (
            "submitLabelNoCorrectness",
            r.doc
                .attr_text(c, "submitLabelNoCorrectness")
                .unwrap_or_else(|| "Submit Response".into())
                .into(),
        ),
    ];
    out.extend(entries.into_iter().map(|(k, v)| (k.to_string(), v)));
}
