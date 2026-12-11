//! `<displayDoenetML>`: DoenetML shown as text, its definition and its
//! planner (ADR 0114).

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<displayDoenetML><p>hi</p></displayDoenetML>`: its children shown
    /// as the DoenetML they are written in, never built. `value` (also
    /// `text`) is the string id of that DoenetML, as the current core's
    /// `requestComponentDoenetML` trims a component's children: a leading
    /// and a trailing line break dropped and their shared indent taken
    /// off. The DoenetML is written back from the normalized source, so
    /// what the normalizer changed shows changed, and a comment is gone.
    tags: ["displayDoenetML"],
    flags: [copyable, shows_source],
    value: Text,
    props {
        value: by_planner { text, rendered },
        ..anchor
    }
    alternate_names {
        text: value,
    }
    children: None,
    planner: Plan(plan),
}

/// Its `value`: the DoenetML of its children, a given text.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let doenetml = ctx.children_doenetml();
    let id = ctx.intern(&doenetml);
    let mut wiring = ElemWiring::of(ctx.component_type());
    wiring.set_planned(Planned {
        value: Wire::given_text(GivenId::Children(0), id),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "display_doenetml.spec.rs"]
mod spec;
