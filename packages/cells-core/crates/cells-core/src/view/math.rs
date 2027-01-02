//! Values and math (ADR 0120, step 5, PR 4): numbers, booleans, maths and
//! the math notation that refers to them, the operators, and the values
//! drawn as text. The bridge's contracts for them (`contracts.ts`),
//! ported.

use serde_json::Value;

use crate::document::{CellIdx, Child, CompIdx, Document};
use crate::program::ValueType;

use super::elements::{Contract, Props, atom_prop_name, props};
use super::graph::insert_text_style;
use super::read::{BLANK, Reader, prop_cell};
use super::values::{embedded_input, holds_rows, md_rows, number_latex};

/// Whether the cell of `c`'s prop `name` holds text (the bridge's
/// `cell_holds(cell) === "text"`).
fn holds_text(doc: &Document, c: CompIdx, name: &str) -> bool {
    prop_cell(doc, c, name)
        .is_some_and(|cell| doc.value_types.get(cell.index()) == Some(&ValueType::Text))
}

/// Number `c`'s `value` as text, rounded and written by the number-display
/// settings of `shown_by`, as the current core writes a `text` (ADR 0071); the
/// blank when it is missing (the bridge's `numberText`).
fn number_text(r: &mut Reader<'_>, c: CompIdx, shown_by: CompIdx) -> String {
    if r.missing(c, "value") {
        return BLANK.into();
    }
    let value = r.num(c, "value");
    let display = r.display(shown_by);
    let shown = prop_cell(r.doc, c, "value").map_or(value, |cell| r.doc.shown_value_of(c, cell));
    match r.doc.number_shown_math(c, shown) {
        // A coordinate that is no number, `$P.x` of `(a, 2)`, which the
        // current core holds as math (#3441).
        Some(h) => r.doc.math.engine.display_text(h, &display),
        None if crate::program::is_blank_number(value) => BLANK.into(),
        None => display.number_text(value),
    }
}

/// Whether number `c` shows the one response of an answer that recorded a
/// math (`$a.submittedResponse` of an answer comparing `$P.y`): what it
/// records is a math as the value it is of is (TYPES-2.2).
fn is_math_response(doc: &Document, c: CompIdx) -> bool {
    let Some(&of) = doc.components.response_digits.get(&c) else {
        return false;
    };
    let made = if doc
        .component_type(of)
        .plays(crate::components::Role::Response)
    {
        vec![of]
    } else {
        doc.response_components(of)
    };
    matches!(made[..], [r] if prop_cell(doc, r, "recorded")
        .and_then(|cell| doc.text_of(doc.cells[cell.index()]))
        .is_some_and(|told| told.split(' ').next() == Some("math")))
}

/// Whether number `c` is a reference to a coordinate (`$P.x`,
/// `$v.head.y`, `$g.vertices[1].x`, each of `$P.xs`): the current core's are maths, so it is
/// drawn as one, typeset where it is symbolic. A `<number>` an author
/// writes is a number whatever it reads.
fn is_coordinate(doc: &Document, c: CompIdx) -> bool {
    use crate::components::{ComponentType as T, PropType};
    // An entry of all of them shown whole (`$P.xs`) is a row of the list
    // made for the reference, which reads the point.
    let owner_of = |c| doc.components.settings_from.get(&c).copied();
    let of_list = || {
        (doc.parent(c))
            .filter(|&l| doc.written_tag(l).is_none())
            .and_then(owner_of)
    };
    if is_math_response(doc, c) {
        return true;
    }
    let Some(owner) = owner_of(c).or_else(of_list) else {
        return false;
    };
    let mut root = c;
    while let Some(r) = doc.referent(root) {
        root = r;
    }
    if doc.written_tag(root) == Some("number") {
        return false;
    }
    let ty = doc.component_type(owner);
    // A measure that is a math (`$v.magnitude`), which may hold a symbol
    // (`sqrt(a^2 + b^2)`).
    if let Some(name) = doc.components.prop_of.get(&c)
        && crate::components::types::MEASURES_AS_MATH
            .iter()
            .any(|&(of, prop)| of == ty && prop == &**name)
    {
        return true;
    }
    // A prop of its own that is no part of a point (`$q.a` of a
    // parabola) is no coordinate, though its cell may be one a point of
    // the owner shares (a constant, as NaN where the parabola has none).
    if let Some(name) = doc.components.prop_of.get(&c)
        && owner_of(c).is_some()
        // A prop the type declares: not a coordinate of an entry of its
        // list (`x1`, a polygon's first vertex's).
        && ty.prop_index(name).is_some()
        // Nor one named for a coordinate of an entry by rule (`y2` of a
        // line, its second point's).
        && !ty
            .table_points()
            .is_some_and(|pts| pts.iter().flatten().any(|&n| n == &**name))
        && matches!(ty.prop_type(name), Some(PropType::Is(T::Number | T::Math)))
        && !ty.combined_names().any(|n| {
            ty.combined_prop(n)
                .is_some_and(|parts| parts.contains(&&**name))
        })
    {
        return false;
    }
    let Some(cell) = prop_cell(doc, c, "value") else {
        return false;
    };
    // An entry of a math (`$m.x`) is a math too.
    if doc.is_entry_of_math(c, cell) {
        return true;
    }
    if !ty.is_graphical() {
        return false;
    }
    let of_points = |name: &str| {
        matches!(
            ty.prop_type(name),
            Some(PropType::Is(T::Point | T::Vector) | PropType::ListOf(T::Point))
        ) && doc
            .prop_cells(owner, name)
            .is_some_and(|cells| cells.contains(&cell))
    };
    ty.combined_names().any(of_points)
        || ty
            .list()
            .is_some_and(|list| list.names.iter().any(|n| of_points(n)))
}

/// A boolean prop as a boolean element's value: the blank when it is
/// missing, which the renderer prints as it prints the value.
fn bool_value(r: &mut Reader<'_>, c: CompIdx, name: &str) -> Value {
    if r.missing(c, name) {
        BLANK.into()
    } else {
        r.bool(c, name).into()
    }
}

/// LaTeX of a value that is a number or, when the core made it one, an
/// expression in `expr` (an operator over math; ADR 0043): the expression
/// when its cell holds one, else the number `prop`, the blank when that is
/// missing (VALUES-2.3: a number operator over a blank is a blank).
fn expr_or_number_latex(r: &mut Reader<'_>, c: CompIdx, expr: &str, prop: &str) -> String {
    if let Some(cell) = prop_cell(r.doc, c, expr)
        && !r.cell(cell).is_nan()
    {
        return r.doc.math_latex(cell);
    }
    if r.missing(c, prop) {
        return BLANK.into();
    }
    let v = prop_cell(r.doc, c, prop).map_or(f64::NAN, |cell| r.shown_value(cell));
    if v.is_finite() {
        number_latex(v)
    } else {
        r.number_shown_latex(v, &crate::sym::Display::default())
    }
}

/// The text of a `<latex>`: its text as written and the LaTeX of the
/// values inside it, each trimmed and the empty left out, joined by
/// spaces. A text inside shows its text.
fn latex_text(r: &mut Reader<'_>, c: CompIdx) -> String {
    let doc = r.doc;
    if let Some(text) = super::values::changed_latex(r, c) {
        return text;
    }
    let pieces: Vec<String> = doc
        .children(c)
        .map(|child| match child {
            Child::Text(t) => t.trim().to_string(),
            Child::Component(k) => {
                let tag = doc.component_type(k).tag();
                if tag == "text" || tag == "textInput" {
                    r.text(k, "value").trim().to_string()
                } else {
                    r.value_latex(k).trim().to_string()
                }
            }
        })
        .filter(|p| !p.is_empty())
        .collect();
    pieces.join(" ")
}

/// An atom's `electronConfiguration` referred to by prop: math whose
/// products are spaces, as the current core's `ElectronConfiguration`
/// writes its LaTeX.
pub(crate) fn electron_configuration(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let latex = match prop_cell(r.doc, c, "value") {
        Some(cell) if !r.cell(cell).is_nan() => r.doc.math_latex(cell),
        _ => BLANK.to_string(),
    };
    props([
        (
            "latex",
            latex.replace("\\,", "").replace("\\cdot", "~").into(),
        ),
        ("renderMode", "inline".into()),
    ])
}

/// A summary statistics' statistics, in the order its `statisticsShown`
/// mask names them (bit `k` the `k`th), by the names the current core
/// keys them by.
const STATISTICS: &[&str] = &[
    "mean",
    "stdev",
    "variance",
    "stderr",
    "count",
    "minimum",
    "quartile1",
    "median",
    "quartile3",
    "maximum",
    "range",
    "sum",
];

fn summary_statistics(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let shown = r.num(c, "statisticsShown");
    let display = r.display(c);
    let mut out = serde_json::Map::new();
    for (k, name) in STATISTICS.iter().enumerate() {
        if shown.fract() != 0.0 || !shown.is_finite() || (shown as i64 >> k) & 1 == 0 {
            continue;
        }
        let text = if r.missing(c, name) {
            // One of no numbers: an empty cell (#5706).
            String::new()
        } else {
            let v = r.num(c, name);
            match *name {
                // Whole, whatever the digits.
                "count" => v.to_string(),
                _ => display.number_text(v),
            }
        };
        out.insert((*name).to_string(), text.into());
    }
    props([("summaryStatistics", Value::Object(out))])
}

/// A math, drawn inline from its LaTeX.
/// LaTeX of what a math value's cell holds, a number or an expression
/// written by the value's number-display settings, as a math writes its
/// own (`math_latex`); text and blanks as `held_latex` writes them.
pub(crate) fn displayed_held_latex(r: &mut Reader<'_>, c: CompIdx, cell: CellIdx) -> String {
    let v = r.cell(cell);
    match r.doc.value_types.get(cell.index()) {
        Some(ValueType::Math) if !v.is_nan() => {
            let display = r.display(c);
            r.doc.display_latex(cell, &display)
        }
        Some(ValueType::Text) | Some(ValueType::Math) => r.held_latex(cell),
        _ if r.missing_cell(cell) => r.held_latex(cell),
        _ => {
            let (shown, display) = (r.shown_value(cell), r.display(c));
            r.number_shown_latex(shown, &display)
        }
    }
}

fn math_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    props([
        ("latex", r.math_latex(c).into()),
        ("renderMode", render_mode(r, c).into()),
    ])
}

/// How a math, or an operator over math, is typeset: `display` where it,
/// or what it copies, writes that, else `inline` (a mode that is neither
/// is an error at the attribute, read as unwritten).
pub(crate) fn render_mode(r: &Reader<'_>, c: CompIdx) -> &'static str {
    match r
        .doc
        .written_through_settings(c, "renderMode", &mut Vec::new())
    {
        Some(mode) if mode.trim().eq_ignore_ascii_case("display") => "display",
        _ => "inline",
    }
}

/// An operator: its value as math notation, the expression an operator
/// over math holds (ADR 0043), else its number.
fn operator_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    // One that declares number-display settings rounds by them, as a
    // `<math>`'s value (#4233); another writes every digit.
    let latex = if r.doc.has_display_settings(c) {
        r.value_latex(c)
    } else {
        expr_or_number_latex(r, c, "expr", "value")
    };
    props([
        ("latex", latex.into()),
        ("renderMode", render_mode(r, c).into()),
    ])
}

/// A math display's `latexTemplate` and `embeddedInputs`, when it has
/// inputs to draw over slots of it.
fn insert_template(template: Option<(String, Vec<u32>)>, out: &mut Props) {
    if let Some((template, ids)) = template {
        out.insert("latexTemplate".into(), template.into());
        out.insert("embeddedInputs".into(), ids.into());
    }
}

/// The html id of each row `<md>` or `<mdn>` `c` shows, in order: its rows
/// are no elements of their own, and a `<ref>` to one links to its id.
fn insert_row_ids(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let rows = md_rows(r, c);
    let ids: Vec<&str> = rows.iter().filter_map(|&row| r.html_id(row)).collect();
    if !ids.is_empty() && ids.len() == rows.len() {
        out.insert("rowHtmlIds".into(), ids.into());
    }
}

/// What a display keeps of its children: an input written in it (an
/// `<me>`'s), or a row that holds one (an `<md>`'s), those of what stands as
/// its children (a repeat's) too.
fn display_input_or_row(doc: &Document, k: CompIdx) -> bool {
    embedded_input(doc, k)
        || (doc.component_type(k).tag() == "mrow"
            && doc
                .children(k)
                .any(|child| matches!(child, Child::Component(i) if embedded_input(doc, i))))
}

/// Whether number `c` is typeset as a math (`renderAsMath`): its prop,
/// where something reads it and so it has a cell, else the attribute
/// written on it, or on what it was made from (`$n` is typeset as `n`
/// is), a flag written bare or `true`, or a reference that is.
fn renders_as_math(r: &mut Reader<'_>, c: CompIdx) -> bool {
    if prop_cell(r.doc, c, "renderAsMath").is_some() {
        return r.bool(c, "renderAsMath");
    }
    let mut k = Some(c);
    for _ in 0..32 {
        let Some(at) = k else { break };
        if let Some(text) = r.doc.setting_written(at, "renderAsMath") {
            let text = text.trim();
            return text.is_empty() || text.eq_ignore_ascii_case("true");
        }
        // A property (`$n.value`) is a value of its own (PROPERTIES-1.1).
        if r.doc.components.of_property.contains(&at) {
            break;
        }
        k = r.doc.referent(at);
    }
    false
}

/// Number `c`, as its text, or typeset where it is a coordinate; or what a
/// collect gathered from number `of`, by the settings `c` has.
fn number_props(r: &mut Reader<'_>, c: CompIdx, of: Option<CompIdx>) -> Props {
    let mut out = if of.is_none() && is_coordinate(r.doc, c) {
        props([
            ("latex", r.value_latex(c).into()),
            ("renderMode", render_mode(r, c).into()),
        ])
    } else {
        props([
            ("text", number_text(r, of.unwrap_or(c), c).into()),
            ("clickTarget", r.click_target(c).into()),
        ])
    };
    // With `renderAsMath`, typeset as a math with the same digits: its
    // LaTeX beside its text, as the JavaScript core sends it
    // (number.render-as-math, #5812).
    if !out.contains_key("latex") && renders_as_math(r, c) {
        out.insert("renderAsMath".into(), true.into());
        out.insert("latex".into(), r.value_latex(c).into());
    }
    insert_text_style(r, c, &mut out);
    out
}

/// The number a collect gathered as math `c`, or as what `c` refers to,
/// which is drawn as it is (VALUES-1.8): none for a coordinate, a math, nor
/// for an entry of a list of maths (LISTS-1.4).
fn number_gathered(doc: &Document, c: CompIdx) -> Option<CompIdx> {
    use crate::components::ComponentType as T;
    let mut item = c;
    loop {
        let of = (doc.components.referent(item)).filter(|_| doc.written_tag(item).is_none())?;
        if doc.component_type(of) == T::Math {
            item = of;
            continue;
        }
        let gathered = doc.parent(item).map(|p| doc.component_type(p)) == Some(T::Collect);
        let number = matches!(doc.component_type(of), T::Number | T::Integer);
        return (gathered && number && !is_coordinate(doc, of)).then_some(of);
    }
}

/// The contracts of the values and math, by tag.
pub(crate) fn contracts() -> &'static [(&'static str, Contract)] {
    const fn with(props: fn(&mut Reader<'_>, CompIdx) -> Props) -> Contract {
        Contract {
            props: Some(props),
            ..Contract::PLAIN
        }
    }
    const fn bare_with(props: fn(&mut Reader<'_>, CompIdx) -> Props) -> Contract {
        Contract {
            props: Some(props),
            no_children: true,
            ..Contract::PLAIN
        }
    }
    const fn as_math(no_children: bool) -> Contract {
        Contract {
            name: Some("math"),
            props: Some(math_props),
            no_children,
            ..Contract::PLAIN
        }
    }
    static ALL: &[(&str, Contract)] = &[
        // Whether a click on it presses something, as the core says (ADR
        // 0092); fixed by the build, so it reads no cell.
        (
            "number",
            Contract {
                props: Some(|r, c| number_props(r, c, None)),
                name_of: Some(|doc, c, _| is_coordinate(doc, c).then_some("math")),
                ..Contract::PLAIN
            },
        ),
        (
            "boolean",
            with(|r, c| props([("value", bool_value(r, c, "value"))])),
        ),
        (
            "math",
            Contract {
                props: Some(|r, c| {
                    let of = number_gathered(r.doc, c);
                    if of.is_some() {
                        return number_props(r, c, of);
                    }
                    let mut out = math_props(r, c);
                    insert_text_style(r, c, &mut out);
                    out
                }),
                name_of: Some(|doc, c, _| number_gathered(doc, c).map(|_| "number")),
                ..Contract::PLAIN
            },
        ),
        // `<m>` and `<md>` are drawn from the `latex` prop alone: text as
        // written, and a component referred to as its value.
        // An input written in it is drawn over a slot of its expression,
        // as the current viewer draws one (`span.doenet-math-root`): the
        // `latexTemplate` marks where, `embeddedInputs` names them, and
        // they are its only children. `latex` is the expression with a
        // blank in each empty one, for what draws no inputs.
        (
            "m",
            Contract {
                props: Some(|r, c| {
                    // One of a literal LaTeX a change can set (#4375): its
                    // `latex`, where planned.
                    let given = r.kept_prop(c, "latex").is_some_and(|v| !v.is_nan())
                        && r.doc.children(c).all(|ch| matches!(ch, Child::Text(_)));
                    let latex = if given {
                        r.text(c, "latex")
                    } else {
                        r.children_latex(c, " ")
                    };
                    let mut out = props([("latex", latex.into()), ("renderMode", "inline".into())]);
                    insert_template(r.children_template(c), &mut out);
                    insert_text_style(r, c, &mut out);
                    out
                }),
                only_children: Some(embedded_input),
                ..Contract::PLAIN
            },
        ),
        (
            "md",
            Contract {
                // An `<me>`, one equation, is the type of an `<md>` and is
                // sent by its own name, as the current core sends it: an
                // exporter writes its lines as one equation, not as rows.
                name_of: Some(|doc, c, _| (doc.written_tag(c) == Some("me")).then_some("me")),
                // An input written in it, or in one of its rows, is drawn
                // over a slot of the display, as in an `<m>`: its inputs,
                // or the rows that hold them, are its only children.
                only_children: Some(display_input_or_row),
                no_children: false,
                ..bare_with(|r, c| {
                    // Rows, one or more, are aligned, those a repeat, a
                    // group or a reference gives too.
                    let rows = holds_rows(r.doc, c);
                    let mut out = props([
                        ("latex", r.md_latex(c).into()),
                        ("renderMode", if rows { "align" } else { "display" }.into()),
                    ]);
                    insert_template(r.md_template(c), &mut out);
                    insert_row_ids(r, c, &mut out);
                    insert_text_style(r, c, &mut out);
                    out
                })
            },
        ),
        // A row of an `<md>` that holds an input: drawn as nothing of its
        // own, the display typesets it, but its inputs, its only children,
        // over their slots in the display's (`typesetByParent`, as the
        // current core's `<mrow>`).
        (
            "mrow",
            Contract {
                props: Some(|_, _| props([("typesetByParent", true.into())])),
                only_children: Some(embedded_input),
                ..Contract::PLAIN
            },
        ),
        // A numbered equation (ADR 0044, amended): `<men>` is drawn
        // numbered by its tag; `<mdn>` as an `<md>`, its rows tagged.
        (
            "men",
            Contract {
                only_children: Some(embedded_input),
                no_children: false,
                ..bare_with(|r, c| {
                    let mut out = props([
                        ("latex", r.children_latex(c, " ").into()),
                        ("renderMode", "numbered".into()),
                        ("equationTag", r.text(c, "equationTag").into()),
                    ]);
                    insert_template(r.children_template(c), &mut out);
                    insert_text_style(r, c, &mut out);
                    out
                })
            },
        ),
        (
            "mdn",
            Contract {
                only_children: Some(display_input_or_row),
                no_children: false,
                ..bare_with(|r, c| {
                    let mut out = props([
                        ("latex", r.md_latex(c).into()),
                        ("renderMode", "align".into()),
                    ]);
                    insert_template(r.md_template(c), &mut out);
                    insert_row_ids(r, c, &mut out);
                    insert_text_style(r, c, &mut out);
                    out
                })
            },
        ),
        // A number shown as math notation.
        ("clampNumber", with(math_props)),
        ("evaluate", with(math_props)),
        // A part of a math, and its top operator as text (ADR 0104).
        (
            "extractMathOperator",
            bare_with(|r, c| {
                let mut out = props([("text", r.text(c, "value").into())]);
                insert_text_style(r, c, &mut out);
                out
            }),
        ),
        // A `<substitute type="text">` is a text; the other a math.
        (
            "substitute",
            Contract {
                name_of: Some(|doc, c, _| {
                    Some(if holds_text(doc, c, "value") {
                        "text"
                    } else {
                        "substitute"
                    })
                }),
                props: Some(|r, c| {
                    if holds_text(r.doc, c, "value") {
                        props([("value", r.text(c, "value").into())])
                    } else {
                        operator_props(r, c)
                    }
                }),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
        (
            "integer",
            with(|r, c| {
                let mut out = props([("text", number_text(r, c, c).into())]);
                insert_text_style(r, c, &mut out);
                out
            }),
        ),
        (
            "intComma",
            with(|r, c| {
                let mut out = props([("text", r.text(c, "value").into())]);
                insert_text_style(r, c, &mut out);
                out
            }),
        ),
        (
            "pluralize",
            with(|r, c| {
                let mut out = props([("text", r.text(c, "value").into())]);
                insert_text_style(r, c, &mut out);
                out
            }),
        ),
        (
            "latex",
            bare_with(|r, c| {
                let mut out = props([("text", latex_text(r, c).into())]);
                insert_text_style(r, c, &mut out);
                out
            }),
        ),
        // A math value: a text when its value holds text, else a math.
        (
            "mathValue",
            Contract {
                name_of: Some(|doc, c, _| {
                    atom_prop_name(doc, c).or(Some(if holds_text(doc, c, "value") {
                        "text"
                    } else {
                        "math"
                    }))
                }),
                props: Some(|r, c| {
                    match atom_prop_name(r.doc, c) {
                        Some("orbitalDiagram") => {
                            let rows = serde_json::from_str(&r.text(c, "value")).unwrap_or_else(
                                |_| serde_json::json!([{ "orbitalText": "", "boxes": [] }]),
                            );
                            return props([("value", rows)]);
                        }
                        Some(_) => return electron_configuration(r, c),
                        None => {}
                    }
                    let Some(cell) = prop_cell(r.doc, c, "value") else {
                        return props([("latex", BLANK.into()), ("renderMode", "inline".into())]);
                    };
                    if holds_text(r.doc, c, "value") {
                        let value = if r.missing_cell(cell) {
                            BLANK.to_string()
                        } else {
                            r.text(c, "value")
                        };
                        let mut out = props([("value", value.into())]);
                        insert_text_style(r, c, &mut out);
                        return out;
                    }
                    // As the math it shows is typeset (LISTS-1.5, #5813).
                    let mut out = props([
                        ("latex", displayed_held_latex(r, c, cell).into()),
                        ("renderMode", render_mode(r, c).into()),
                    ]);
                    insert_text_style(r, c, &mut out);
                    out
                }),
                ..Contract::PLAIN
            },
        ),
        // Values with entries inside a math (ADR 0041, decision 8): each
        // a math, drawn as one; a matrix's rows and columns (ADR 0055) are
        // what it is made of, never drawn.
        ("interval", as_math(false)),
        ("subsetOfReals", as_math(false)),
        ("matrix", as_math(true)),
        ("coords", as_math(false)),
        // An iterate of a `<functionIterates>`: its number, or the tuple of
        // its entries (#3436).
        (
            "tuple",
            Contract {
                name: Some("math"),
                props: Some(|r, c| {
                    let latex = match prop_cell(r.doc, c, "value") {
                        Some(cell) => displayed_held_latex(r, c, cell),
                        None => BLANK.into(),
                    };
                    props([("latex", latex.into()), ("renderMode", "inline".into())])
                }),
                no_children: true,
                ..Contract::PLAIN
            },
        ),
        // Summary statistics (ADR 0067): the statistics `statisticsShown`
        // masks in, each as text rounded by its number-display settings
        // (ADR 0071); its operands are never drawn.
        ("summaryStatistics", bare_with(summary_statistics)),
        // Deleted and inserted text: no props, each drawn by its own tag.
        ("delete", Contract::PLAIN),
        ("insert", Contract::PLAIN),
        // Placeholder text: its items are texts, each a paragraph, a
        // sentence or a word (`unit` 2, 1 or 0; ADR 0119).
        (
            "lorem",
            with(|r, c| props([("paragraphs", (r.num(c, "unit") == 2.0).into())])),
        ),
    ];
    ALL
}

/// The operators (`components/operators` in the core): a number drawn as
/// math notation, a boolean as `true` or `false`. Their children are their
/// operands, never drawn.
pub(crate) fn operator_contracts() -> impl Iterator<Item = (&'static str, &'static Contract)> {
    static OPERATOR: Contract = Contract {
        props: Some(operator_props),
        no_children: true,
        ..Contract::PLAIN
    };
    static BOOLEAN: Contract = Contract {
        props: Some(|r, c| props([("value", bool_value(r, c, "value"))])),
        no_children: true,
        ..Contract::PLAIN
    };
    OPERATORS
        .iter()
        .map(|&tag| (tag, &OPERATOR))
        .chain(BOOLEAN_OPERATORS.iter().map(|&tag| (tag, &BOOLEAN)))
}

const OPERATORS: [&str; 25] = [
    "abs",
    "sign",
    "floor",
    "ceil",
    "round",
    "setSmallToZero",
    "wrapNumberPeriodic",
    "sum",
    "product",
    "mean",
    "median",
    "variance",
    "standardDeviation",
    "count",
    "min",
    "max",
    "mod",
    "gcd",
    "lcm",
    "extractMath",
    "convertSetToList",
    "argMin",
    "argMax",
    "indexOf",
    "searchSorted",
];

const BOOLEAN_OPERATORS: [&str; 12] = [
    "and",
    "or",
    "xor",
    "iff",
    "implies",
    "not",
    "isBlank",
    "isInteger",
    "isNumber",
    "isBetween",
    "hasSameFactoring",
    "matchesPattern",
];
