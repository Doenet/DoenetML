//! A `<list>` of objects or content (LISTS-2.5, the list plan, step 4):
//! what a `<list>` whose items have no typed list settles as (atoms,
//! lines, `<p>`s, groups kept whole). It shows its items as a group does
//! (`asList`), counts them (`numItems`), and `$l[k]` with a literal `k` is
//! its `k`-th item.

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// A `<list>` of components with no typed list: its element children
    /// are its items. Shown as a `<group>` is, its tag the renderer's.
    tags: ["group"],
    flags: [container, internal],
    roles: [ItemList],
    props {
        numItems: by_planner,
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // How the values among its items are shown (LISTS-1.5); no
        // reference names one of them.
        displayDigits: display { unnamed },
        displayDecimals: display { unnamed },
        displaySmallAsZero: display { unnamed },
        padZeros: display { unnamed },
        avoidScientificNotation: display { unnamed },
        displayBlanks: display { unnamed },
        // Attributes read back as the current core shows them (ADR 0124).
        rendered: echo("true"),
    }
    presentation { asList }
    planner: Plan(plan),
}

/// Its count, of its items: what it holds, and what a repeat or a select
/// in it makes.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut wiring = ElemWiring::of(ctx.component_type());
    let count = ctx.items_counted(&mut wiring);
    wiring.set_planned(Planned {
        numItems: count.into(),
    });
    Ok(wiring)
}
