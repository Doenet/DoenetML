//! A math-operators group type's math operand: what is written in it (its
//! children, or an attribute such as a pattern) read as one math, as the
//! current core's sugar wraps it in a `<math>`.

use super::extract_math::held_math;
use crate::compile::api::*;
use crate::error::Result;
use crate::program::Post;

/// `children` held as one math cell, none when blank: text, with any
/// references in it, read as a `<math>`'s own text is (`()^2` holds
/// blanks, ADR 0104's `lenient_math`); one reference as
/// [`held_math`] reads it.
pub(super) fn held(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    children: &ValueChildren,
) -> Result<Option<Port>> {
    // A label is no math (REFERENCES-2.2, #4976).
    if let ChildValue::Reference(p) = children.value {
        ctx.blank_label(p);
    }
    match children.value {
        ChildValue::Text { .. } | ChildValue::Math if children.element.is_none() => {
            let id = ctx.lenient_math(&children.nodes)?;
            Ok(Some(wiring.hidden(Source::sym_expr(id, Post::None))))
        }
        _ => held_math(ctx, wiring, children),
    }
}
