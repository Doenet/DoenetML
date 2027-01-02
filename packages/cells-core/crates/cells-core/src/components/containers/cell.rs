//! `<cell>`: a cell of a `<row>`, in a `<tabular>` or a `<spreadsheet>`,
//! with its content read as text, math and a number.

use super::table_layout::{self, TableRead};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::program::{MISSING, Post, SymKind};

component! {
    /// `<cell>` of a row: its children, rendered. `text` is its content's
    /// text joined, as a `<title>`'s is; `math` its content read as math
    /// text, an element child its value, and `number` that math's value;
    /// `inHeader` whether its row is a header. A cell that holds nothing
    /// reads its `prefill` as its content. Its alignment and borders are
    /// its own words, else what its row, its column and its tabular write
    /// (`docs/tags/tabular.md`, #4023); its `colSpan` the columns it
    /// covers, rounded. Where it lands (`rowNum`, `colNum`) is
    /// presentation, as written (ADR 0089).
    tags: ["cell"],
    flags: [container, text_drawn, gathered_whole, math_in_math],
    // Read where a text is, it is its text (#4034).
    default_prop: text,
    props {
        text: by_planner { text },
        // The text a `prefill` of references shows, which the view sends
        // for a cell that holds nothing; else none.
        prefillText: by_planner { text, rendered, private },
        // What a reader typed into a spreadsheet's cell whose `prefill`
        // follows references, none until then; else none.
        typedOver: by_planner { text, private },
        math: by_planner,
        number: by_planner { derived },
        inHeader: by_planner { boolean },
        hAlign: by_planner { text, derived },
        bottomBorder: by_planner { text, derived },
        endBorder: by_planner { text, derived },
        // Its `colSpan` as written, rounded to a whole number, a half up.
        colSpan: by_planner { derived },
        // How many columns it covers, which its tabular's `numColumns`
        // counts: its `colSpan`, from 1 to 1000.
        span: by_planner { private },
        // Attributes read back as the current core shows them (ADR 0124).
        rowNum: echo(""),
        colNum: echo(""),
        prefill: echo(""),
        // The text a setting written with a reference reads (#4032),
        // which the view and the cells fall back on; else not made.
        hAlignRead: by_planner { text, rendered, private },
        bottomBorderRead: by_planner { text, rendered, private },
        endBorderRead: by_planner { text, rendered, private },
        colSpanRead: by_planner { text, rendered, private },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
    }
    presentation { rowNum, colNum, halign, bottomBorder, endBorder, colSpan, prefill }
    planner: Plan(plan),
}

/// Its props from its content, or from `prefill` when it holds none.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    crate::components::containers::spreadsheet::check_places(ctx, &["rowNum", "colNum"]);
    let mut wiring = ElemWiring::of(ctx.component_type());
    let content = ctx.content_nodes_of(None);
    // Text a reader may type over (spreadsheet.reader-edits): a literal
    // written inside, or nothing (its `prefill`). Its math is read from
    // its text, as the current core's is, so it follows what is typed.
    // Only a spreadsheet's are typed into; white space alone is nothing
    // written (its prefill).
    let typed = ctx.within(|ty| {
        crate::components::containers::spreadsheet::placement::Sheet::of(ty).is_some()
    });
    let literal = ctx
        .sole_literal_text()
        .filter(|_| typed && !content.is_empty());
    let typed_over = typed && (content.is_empty() || literal.is_some());
    // A cell that extends a place of a spreadsheet (`<cell
    // extend="$s.cells[2][1]"/>`) holds that place's text, not typed over.
    let place = ctx.place_text();
    let typed_over = typed_over && place.is_none();
    // The text of any other cell, where the document reads what it holds:
    // the author's value, which a change to the cell's `text` or `math`
    // changes, its math read from it (PROPERTIES-1.2, #4026).
    let written = ctx
        .sole_literal_text()
        .filter(|_| !typed && place.is_none() && !content.is_empty())
        .filter(|_| {
            ["text", "math", "number"]
                .iter()
                .any(|n| crate::compile::name_read(n))
        });
    // One value, by reference or written in it: typing into the cell changes
    // that value, as an input bound to it does.
    let value = match typed && place.is_none() {
        true => ctx.sole_value_child()?,
        false => None,
    };
    let value = match value {
        Some(p) => {
            crate::components::inputs::text_input::text_written_through(ctx, &mut wiring, p)?
        }
        None => None,
    };
    let mut read_text = false;
    let (text, nodes) = if let Some(p) = place {
        (Wire::from(Source::reference(p)), Vec::new())
    } else if let Some(id) = literal.or(written) {
        (Wire::given_text(GivenId::Children(0), id), content)
    } else if content.is_empty() && ctx.extends() && ctx.written_attr_nodes("prefill").is_none() {
        // An extend that writes attributes (`rowNum`) but no content: the
        // text its source was written with, which a copy shares by its
        // given leaf, so typing into either changes both
        // (spreadsheet.reader-edits).
        // Its clones of the source's element children, joined, where the
        // source holds elements (`<math>`).
        match ctx.children_joined(&mut wiring)? {
            Some(text) if ctx.child_count().is_some_and(|n| n > 0) => {
                (Wire::from(text), Vec::new())
            }
            _ => {
                let id = ctx.intern("");
                (Wire::given_text(GivenId::Children(0), id), Vec::new())
            }
        }
    } else if let Some(text) = value {
        (text, content)
    } else if !content.is_empty() {
        let text = ctx
            .children_joined(&mut wiring)?
            .unwrap_or(Source::Leaf(Leaf::GivenText(None)));
        (Wire::from(text), content)
    } else if let Some(text) = prefill_text(ctx, &mut wiring)? {
        // A `prefill` that holds references (`prefill="$t1"`): the text
        // they show, a text attribute as the current core's; its math is
        // read from that text.
        read_text = true;
        if typed {
            // A spreadsheet's cell follows it until a reader types into
            // it: what is typed, none at first, else the prefill's text
            // (spreadsheet.prefill-reference). Typing writes what is
            // typed, never what the prefill references.
            let prefill = wiring.hidden(text);
            (
                Wire::computed(OpSpec::NanTo, vec![Props::PORTS.typedOver, prefill]),
                Vec::new(),
            )
        } else {
            (Wire::from(text), Vec::new())
        }
    } else {
        // Nothing written inside: its `prefill`, as written, if any.
        let prefill = ctx.written_attr_text("prefill").unwrap_or_default();
        let nodes = match prefill.trim() {
            "" => Vec::new(),
            _ => ctx.written_attr_nodes("prefill").unwrap_or_default(),
        };
        let id = ctx.intern(prefill.trim());
        (Wire::from(Source::Leaf(Leaf::GivenText(Some(id)))), nodes)
    };
    // A cell holding an input beside other content draws it
    // (REFERENCES-1.11): its content is no math, and the input is no value
    // read there. An input alone is the cell's value. So is one holding
    // content with no value (`April 1<ndash/>April 9`, `Amount<br/>due`):
    // it is drawn, and nothing it shows is read as math (#4871).
    let valueless = crate::components::values::boolean::valueless_in_math;
    let math = if nodes.len() > 1
        && ctx.holds_any_of(&nodes, crate::components::ComponentType::is_input)
        || ctx.holds_any_of(&nodes, valueless)
    {
        None
    } else {
        ctx.content_math(&nodes)
    };
    let (math, number) = match math {
        _ if typed_over || place.is_some() || read_text || written.is_some() => {
            let at = Props::PORTS;
            (
                Wire::computed(OpSpec::Sym(SymKind::TextAsMath), vec![at.text]),
                Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.math]),
            )
        }
        // One number, a `<math>3</math>` it holds: that math, as written,
        // which a change to the cell's math writes through (#4026).
        Some(expr) if crate::compile::name_read("math") && ctx.expr_is_numeric(expr) => {
            let number = ctx.plan_expr(expr);
            let lowered = match number {
                Source::Flow(Flow::Alias(Arg::Ref(p, _))) => ctx.lowered_math(p),
                _ => None,
            };
            let hidden = wiring.hidden(number);
            let math = match lowered {
                Some(math) => math,
                // A formula of numbers (`$n+1`), as a math input's.
                None if ctx.own_one_number(&nodes, Numbers::Lowered) => {
                    let written = wiring.hidden(Source::sym_expr(expr, Post::None));
                    Source::computed(
                        OpSpec::Sym(SymKind::NumberAsWritten { symbolic: false }),
                        vec![hidden, written, written],
                    )
                }
                None => Source::sym_expr(expr, Post::None),
            };
            (Wire::from(math), Wire::from(Source::own(hidden)))
        }
        Some(expr) => (
            Wire::from(Source::sym_expr(expr, Post::None)),
            Wire::from(Source::math(expr)),
        ),
        // An empty cell's math is a blank.
        None => (Wire::from(Source::constant(MISSING)), Wire::absent()),
    };
    // Its math's number, NaN where it has none, a blank's too (math.number).
    let number = if crate::compile::name_read("number") {
        let read = wiring.hidden_wire(number);
        Source::computed_k(OpSpec::BlankTo, read, NO_VALUE).into()
    } else {
        number
    };
    // Its row's header flag: live where the row's `header` is a reference
    // (CORE-REQUESTS row 135), else the literal.
    let is_row = |ty| ty == crate::components::ComponentType::Row;
    let live = match ctx.enclosing_attr(is_row, "header") {
        Some(None) => ctx.ancestor_prop(is_row, "headerFlag").flatten(),
        _ => None,
    };
    let in_header = match live {
        Some(live) => Wire::from(live),
        None => Wire::constant(if ctx.parent_flag("header") { 1.0 } else { 0.0 }),
    };
    let col_span = ctx.written_attr_text("colSpan");
    let col_span_read =
        (ctx.layout_setting_read("colSpan", &mut wiring)?).map_or_else(Wire::absent, Wire::from);
    let span = (ctx.live_own(&mut wiring, "colSpan", TableRead::ColSpan)).unwrap_or_else(|| {
        // NaN for a word, as its property shows it.
        Wire::from(Source::constant(table_layout::col_span_value(
            col_span.as_deref(),
        )))
    });
    let covers = (ctx.live_own(&mut wiring, "colSpan", TableRead::Covers))
        .unwrap_or_else(|| Wire::constant(table_layout::col_span(col_span.as_deref()) as f64));
    let at = Props::PORTS;
    let (h_align_read, h_align) = layout_setting(ctx, &mut wiring, "hAlign", at.hAlignRead, false)?;
    let (bottom_border_read, bottom_border) =
        layout_setting(ctx, &mut wiring, "bottomBorder", at.bottomBorderRead, false)?;
    let (end_border_read, end_border) =
        layout_setting(ctx, &mut wiring, "endBorder", at.endBorderRead, true)?;
    // None but where a `prefill` of references gives it: no author's
    // value per cell (the writable census).
    let prefill_text = if read_text {
        Wire::from(Source::own(Props::PORTS.text))
    } else {
        Wire::absent()
    };
    let typed_over_prefill = if read_text && typed {
        Wire::from(Source::Leaf(Leaf::GivenText(None)))
    } else {
        Wire::absent()
    };
    wiring.set_planned(Planned {
        text,
        prefillText: prefill_text,
        typedOver: typed_over_prefill,
        math,
        number,
        inHeader: in_header,
        hAlign: h_align,
        bottomBorder: bottom_border,
        endBorder: end_border,
        hAlignRead: h_align_read,
        bottomBorderRead: bottom_border_read,
        endBorderRead: end_border_read,
        colSpanRead: col_span_read,
        colSpan: span,
        span: covers,
    });
    Ok(wiring)
}

/// Its layout setting `name`, in PreTeXt's order (`tabular.cell-halign`,
/// `tabular.borders`): its own word, else its row's (not for the end
/// border, which a row has none of), else the `<column>`'s at the column
/// it starts in (at the last it covers for the end border; none for the
/// bottom border), else its tabular's, else the default.
///
/// Where only a build knows the column (a repeat or a choice among the
/// cells before it) and a `<column>` writes the setting, the property is
/// not made, with a warning where the document reads it: no wrong value.
///
/// Two wires: the text its own attribute reads, where that holds a
/// reference (#4032), planned at `read`, and the setting.
fn layout_setting(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    name: &str,
    read: Port,
    last: bool,
) -> Result<(Wire, Wire)> {
    let default = table_layout::setting_words(name).map_or("", |words| words[0]);
    let (own, mut given) = table_layout::own_setting(ctx, wiring, name, read)?;
    if name != "endBorder" {
        given.extend(ctx.row_layout_setting(name));
    }
    // A word settles it, whatever comes after.
    if !given.iter().any(|s| matches!(s, LayoutSetting::Word(_))) {
        let column = match name {
            "bottomBorder" => ColumnSetting::Set(Vec::new()),
            _ => ctx.cell_column_setting(wiring, name, last),
        };
        match column {
            ColumnSetting::Set(column) => given.extend(column),
            ColumnSetting::Varies => {
                if ctx.reads_prop(name) {
                    ctx.warn(
                        "cells-unsupported",
                        &format!(
                            "this <cell>'s {name} is not known: which <column> it is in depends on a repeat or a choice before it in its row, or on a <column> inside one"
                        ),
                    );
                }
                return Ok((own, Wire::absent()));
            }
        }
        given.extend(ctx.tabular_layout_setting(name));
    }
    let word = table_layout::settled(ctx, wiring, name, given, default);
    Ok((own, word))
}

#[cfg(all(test, feature = "testing"))]
#[path = "cell.spec.rs"]
mod spec;

/// The text a `prefill` holding references shows (`prefill="$t1"`), its
/// pieces joined as a `<text>`'s are; None when it holds none, so it is
/// the text it writes.
fn prefill_text(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring) -> Result<Option<Source>> {
    // Text alone is the text it writes.
    if ctx.written_attr_text("prefill").is_some() {
        return Ok(None);
    }
    let Some(nodes) = ctx.written_attr_nodes("prefill") else {
        return Ok(None);
    };
    let children = crate::compile::ir::record::ValueChildren {
        nodes: nodes.into(),
        value: crate::compile::ir::record::ChildValue::Math,
        element: None,
        references: 1,
    };
    ctx.content_joined(&children, wiring, crate::components::values::text::text_of)
}
