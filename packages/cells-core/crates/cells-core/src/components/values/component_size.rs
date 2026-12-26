//! `<componentSize>`: a size written as text (`300px`, `50%`), as the
//! current core's `ComponentSize.js`, chiefly a `<module>`'s attribute
//! (`<moduleAttributes><componentSize name="w">300px</componentSize>`)
//! that a graph's `width="$w"` reads (CORE-REQUESTS row 212).

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<componentSize>300px</componentSize>`: its `value` (also `number`)
    /// the size its text writes, in pixels where `isAbsolute` (`300px`,
    /// `300`, `1in`), else in percent (`50%`, an `em` a hundred), NaN for
    /// a text that is no size; shown as nothing, as the current core
    /// shows it.
    tags: ["componentSize"],
    flags: [copyable],
    renders: Never,
    value: Number,
    props {
        value: by_planner,
        isAbsolute: by_planner { boolean },
    }
    alternate_names {
        number: value,
    }
    children: Value,
    planner: Plan(plan),
}

/// Its size and whether it is absolute, from the text of its children,
/// as a `<text>`'s (`SymKind::ParseLength`).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let children = Attrs::of(ctx.record()).children;
    let mut wiring = ElemWiring::of(ctx.component_type());
    let text = crate::components::values::text::text_of_children(
        ctx,
        &mut wiring,
        &children,
        Some(GivenId::Children(0)),
    )?;
    let text = wiring.hidden_wire(text);
    let head = wiring.hidden(Source::computed(
        OpSpec::Sym(crate::program::SymKind::ParseLength),
        vec![text],
    ));
    wiring.set_planned(Planned {
        value: Wire::own(head),
        isAbsolute: Source::Flow(Flow::VecOut(head, 1)).into(),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "component_size.spec.rs"]
mod spec;
