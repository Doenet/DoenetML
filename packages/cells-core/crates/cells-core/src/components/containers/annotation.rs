//! `<annotation>`: a node of a graph's annotations for screen readers, its
//! definition and its planner (ADR 0114).

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<annotation ref="$P" text="a point" speech="..." sonify
    /// circular>`, inside a graph's `<annotations>` or another annotation:
    /// what a screen reader reads as it walks the graph, the walk being
    /// the nesting of the annotations. `text` and `speech` are literal
    /// texts (empty by default), `sonify` and `circular` 0 or 1; `ref`
    /// names the component it is attached to, or is text. Nothing is
    /// drawn: the walk is the renderer's, which reads the attributes as
    /// written and the props.
    tags: ["annotation"],
    flags: [container],
    renders: Never,
    props {
        text: by_planner { text },
        speech: by_planner { text },
        sonify: by_planner { boolean },
        circular: by_planner { boolean },
    }
    attributes {
        r#ref: Link,
        text: Text,
        speech: Text,
        sonify: Flag(false),
        circular: Flag(false),
    }
    planner: Plan(plan),
}

/// Its texts and its two settings, as written.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    // What it is attached to is read, so the reference is resolved and
    // checked, as the current core's `ref` creates references; the
    // renderer reads it as written.
    let _ = attrs.r#ref;
    let text = ctx.intern(attrs.text.as_deref().unwrap_or(""));
    let speech = ctx.intern(attrs.speech.as_deref().unwrap_or(""));
    let mut wiring = ElemWiring::of(ctx.component_type());
    wiring.set_planned(Planned {
        text: Wire::given_text(GivenId::Attr(attr::text, 0), text),
        speech: Wire::given_text(GivenId::Attr(attr::speech, 0), speech),
        sonify: Wire::scalar(attrs.sonify, GivenId::Attr(attr::sonify, 0)),
        circular: Wire::scalar(attrs.circular, GivenId::Attr(attr::circular, 0)),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "annotation.spec.rs"]
mod spec;
