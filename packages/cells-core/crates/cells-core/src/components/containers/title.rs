//! `<title>`: the heading of the document or of the section it sits in,
//! with its text as a value a section's `title` reads when the title is
//! not literal text (`<title>Part $v</title>`).

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<title>`: the heading of the document or of the section it sits
    /// in. `value` is its children's text joined in the tick, as a
    /// `<label>`'s is: a text piece as written, a reference's or an element
    /// child's value as a join writes it; blank with an element child that
    /// has no value (an `<m>`).
    tags: ["title"],
    flags: [container, copyable],
    reads_as: Text,
    list_item: Title,
    default_prop: value,
    props {
        value: by_planner { text },
        hide: display,
    }
    alternate_names {
        // The current core's name for its text.
        text: value,
    }
    planner: Plan(plan),
}

/// The position of `value`: what a section's `title` reads of a title that
/// is not literal text.
pub(crate) const VALUE: Port = Props::PORTS.value;

/// The position of `hide`: what a chart reads of a title hidden as the
/// document runs (chart.title).
pub(crate) const HIDE: Port = Props::PORTS.hide;

/// Its value: its children's text joined ([`PlanCtx::children_joined`]),
/// blank text when one has no value to join.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut wiring = ElemWiring::of(ctx.component_type());
    let value = match ctx.children_joined(&mut wiring)? {
        Some(source) => Wire::from(source),
        None => Wire::from(Source::Leaf(Leaf::GivenText(None))),
    };
    wiring.set_planned(Planned { value });
    Ok(wiring)
}

/// What a `title` prop reads where its `<title>` child decides it: that
/// child's text, as written when literal, else joined in the tick; else
/// `default`.
pub(crate) fn of_child(ctx: &mut PlanCtx<'_, '_>, default: &str) -> Source {
    match ctx.kept_child_text(crate::components::ComponentType::Title) {
        Some(Some(child)) => Source::Leaf(Leaf::GivenText(Some(ctx.intern(&child)))),
        Some(None) => match ctx.kept_child(crate::components::ComponentType::Title) {
            Some(title) => title.port(VALUE),
            None => Source::absent(),
        },
        None => Source::Leaf(Leaf::GivenText(Some(ctx.intern(default)))),
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "title.spec.rs"]
mod spec;
