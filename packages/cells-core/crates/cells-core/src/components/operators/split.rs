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
    // A tag written in it is split by its text, as a `<text>` joins its
    // children's (#4931).
    flags: [copyable, derived_items, joins_elements],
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
    crate::components::values::text::planned(
        Wire::computed(OpSpec::Sym(SymKind::SplitPiece), args),
        false,
    )
}

/// A text's pieces, by reference (#2988): what a `$ref` child naming a
/// text's `characters`, `words` or `list` is, made where it is written by
/// outlining, extending that reference. Its count follows the text, a
/// structural cell, so the document rebuilds only when the count changes
/// (ADR 0032); each piece is a `<text>` (`SplitPiece`). The one planner of
/// those props as a list: a list-of-texts value could replace it (#4057).
pub(crate) mod pieces {
    use super::*;
    use crate::components::ComponentType;

    /// How the piece prop `name` of a referent of type `ty` breaks its
    /// text; None for any other prop.
    pub(crate) fn split_of(ty: ComponentType, name: &str) -> Option<SplitBy> {
        if !crate::components::derived::TEXT_PIECED.contains(&ty) {
            return None;
        }
        by_name(name)
    }

    /// How piece prop `name` breaks a text.
    fn by_name(name: &str) -> Option<SplitBy> {
        match name {
            "characters" => Some(SplitBy::Character),
            "words" => Some(SplitBy::TextWord),
            "list" => Some(SplitBy::ListItem),
            _ => None,
        }
    }

    component! {
        /// The pieces of a text, made for `$t.words` and its kin.
        tags: ["_textPieces"],
        flags: [internal, copyable, derived_items],
        roles: [TextPieces],
        structure: Repeat { count: numComponents },
        item: Text(super::item),
        extend_value: Children,
        props {
            // The text it breaks, and how (`SplitBy::code`).
            original: by_planner { text },
            by: by_planner,
            numComponents: by_planner { rendered },
        }
        alternate_names {
            numItems: numComponents,
        }
        presentation { asList }
        children: Value,
        planner: Plan(plan),
    }

    /// Its text, the reference it extends, and how many pieces.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let at = Props::PORTS;
        let attrs = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ctx.component_type());
        let by = match attrs.children.value {
            crate::compile::api::ChildValue::Reference(p) => ctx
                .ref_prop_name(p)
                .and_then(|name| by_name(&name))
                .unwrap_or(SplitBy::TextWord),
            _ => SplitBy::TextWord,
        };
        // The text it breaks, not its pieces joined (`text_of_children`).
        let original = match attrs.children.value {
            crate::compile::api::ChildValue::Reference(p) => Source::reference(p).into(),
            _ => text_of_children(ctx, &mut wiring, &attrs.children, None)?,
        };
        wiring.set_planned(Planned {
            original,
            by: Wire::constant(by.code()),
            numComponents: Wire::computed(
                OpSpec::Sym(SymKind::SplitCount { by }),
                vec![at.original],
            ),
        });
        Ok(wiring)
    }
}

#[cfg(test)]
#[path = "split.spec.rs"]
mod spec;
