//! `<cell>`: a cell of a `<row>`, in a `<tabular>` or a `<spreadsheet>`,
//! with its content read as text, math and a number.

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::program::{Post, SymKind};

component! {
    /// `<cell>` of a row: its children, rendered. `text` is its content's
    /// text joined, as a `<title>`'s is; `math` its content read as math
    /// text, an element child its value, and `number` that math's value;
    /// `inHeader` whether its row is a header. A cell that holds nothing
    /// reads its `prefill` as its content. Where it lands (`rowNum`,
    /// `colNum`), its alignment, borders, span and `prefill` are
    /// presentation, as written (ADR 0089).
    tags: ["cell"],
    flags: [container],
    props {
        text: by_planner { text },
        math: by_planner,
        number: by_planner,
        inHeader: by_planner { boolean },
        // Attributes read back as the current core shows them (ADR 0124).
        rowNum: echo(""),
        colNum: echo(""),
        colSpan: echo("1"),
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
    }
    presentation { rowNum, colNum, halign, bottomBorder, endBorder, colSpan, prefill }
    planner: Plan(plan),
}

/// Its props from its content, or from `prefill` when it holds none.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut wiring = ElemWiring::of(ctx.component_type());
    let content = ctx.content_nodes();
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
    let (text, nodes) = if let Some(id) = literal {
        (Wire::given_text(GivenId::Children(0), id), content)
    } else if !content.is_empty() {
        let text = ctx
            .children_joined(&mut wiring)?
            .unwrap_or(Source::Leaf(Leaf::GivenText(None)));
        (Wire::from(text), content)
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
    // read there. An input alone is the cell's value.
    let math = if nodes.len() > 1 && ctx.holds_input(&nodes) {
        None
    } else {
        ctx.content_math(&nodes)
    };
    let (math, number) = match math {
        _ if typed_over => {
            let at = Props::PORTS;
            (
                Wire::computed(OpSpec::Sym(SymKind::TextAsMath), vec![at.text]),
                Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.math]),
            )
        }
        Some(expr) => (
            Wire::from(Source::sym_expr(expr, Post::None)),
            Wire::from(Source::math(expr)),
        ),
        None => (Wire::absent(), Wire::absent()),
    };
    let in_header = if ctx.parent_flag("header") { 1.0 } else { 0.0 };
    wiring.set_planned(Planned {
        text,
        math,
        number,
        inHeader: Wire::from(Source::constant(in_header)),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "cell.spec.rs"]
mod spec;
