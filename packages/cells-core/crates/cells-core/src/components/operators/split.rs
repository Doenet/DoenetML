//! `<split>`: the pieces of a text, as the current core's `Split.js`
//! breaks it, each a `<text>`. Its count follows the text, so it is a
//! repeat-like type (ADR 0032, "counts that follow values": where no cap
//! exists the count is a structural cell and a change of it a rebuild).

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::prop;
use crate::components::values::text::text_of_children;
use crate::error::Result;
use crate::program::SymKind;
use crate::program::text_ops::SplitBy;

component! {
    /// `<split splitBy="word">abc,def ghi</split>`: the text its children
    /// are broken into pieces, each a `<text>` (`$s[2]`): by `letter`
    /// (the default) each character, by `word` at each run of white
    /// space, by `comma` at each comma and the white space around it.
    /// `numComponents` is how many; it is a structural cell, so a change
    /// of the text that changes the count rebuilds the document (ADR
    /// 0004). Shown as a list unless `asList="false"`.
    tags: ["split"],
    flags: [copyable],
    structure: Repeat { count: numComponents },
    item: Text(item),
    props {
        // The text it breaks, and how (`SplitBy::code`).
        original: by_planner { text },
        by: by_planner,
        numComponents: by_planner { rendered },
    }
    // Whether a renderer shows the pieces separated by commas.
    presentation { asList }
    attributes {
        r#type: Choice(&["text"]),
        splitBy: Choice(&["letter", "word", "comma"]),
    }
    children: Value,
    planner: Plan(plan),
}

/// Its text, and how many pieces (`SplitCount`).
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let by = SplitBy::of(attrs.splitBy);
    let mut wiring = ElemWiring::of(ctx.component_type());
    let original = text_of_children(
        ctx,
        &mut wiring,
        &attrs.children,
        Some(GivenId::Children(0)),
    )?;
    wiring.set_planned(Planned {
        original,
        by: Wire::constant(by.code()),
        numComponents: Wire::computed(OpSpec::Sym(SymKind::SplitCount { by }), vec![at.original]),
    });
    Ok(wiring)
}

/// Piece `k`: a `<text>` holding the `k`-th piece of the text
/// (`SplitPiece`), broken as its owner's `by` says.
fn item(ctx: &mut ItemCtx<'_>) -> prop::text::Planned {
    let at = Props::PORTS;
    let args = vec![ctx.owner(at.original), ctx.index(), ctx.owner(at.by)];
    prop::text::Planned {
        value: Wire::computed(OpSpec::Sym(SymKind::SplitPiece), args),
        numCharacters: crate::components::values::text::num_characters(
            prop::text::Props::PORTS.value,
        ),
    }
}

#[cfg(test)]
#[path = "split.spec.rs"]
mod spec;
