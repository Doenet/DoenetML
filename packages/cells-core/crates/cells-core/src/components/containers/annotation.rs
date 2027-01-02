//! `<annotation>`: a node of a graph's annotations for screen readers, its
//! definition and its planner (ADR 0119).

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::{Error, Result};

component! {
    /// `<annotation ref="$P" text="a point" speech="..." sonify
    /// circular>`, inside a graph's `<annotations>` or another annotation:
    /// what a screen reader reads as it walks the graph, the walk being
    /// the nesting of the annotations. `text` and `speech` are texts as a
    /// `<text>`'s content is, which may hold references (`text="P is at
    /// $P.x"`), empty by default; `sonify` and `circular` 0 or 1; `ref`
    /// names the component it is attached to, or is text. Nothing is
    /// drawn: the walk is the renderer's, which reads the attributes as
    /// written and the props.
    tags: ["annotation"],
    flags: [container, gathered_whole],
    // Not drawn (`view::kinds` omits it), but placed in a graph, so its
    // texts and settings are outputs the graph's `annotations` reads
    // (CORE-REQUESTS row 188).
    renders: InGraph,
    props {
        text: by_planner { text, rendered },
        speech: by_planner { text, rendered },
        sonify: by_planner { boolean, rendered },
        circular: by_planner { boolean, rendered },
    }
    attributes {
        r#ref: Link,
        text: Content,
        speech: Content,
        sonify: Flag(false),
        circular: Flag(false),
    }
    planner: Plan(plan),
}

/// The position of `ref` among its attributes: what the graph's
/// `annotations` reads its targets by (`Document::linked`).
pub(crate) const REF: u16 = attr::r#ref.index() as u16;

/// Whether attribute `name` of a component of type `ty` may name several
/// components, each a link of its own: an annotation's `ref`, of which the
/// renderer uses the first (CORE-REQUESTS row 238).
pub(crate) fn links_several(ty: crate::components::ComponentType, name: &str) -> bool {
    ty == crate::components::ComponentType::Annotation && name == "ref"
}

/// Its texts and its two settings, as written.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    // What it is attached to is read, so the reference is resolved and
    // checked, as the current core's `ref` creates references; the
    // renderer reads it as written.
    let _ = attrs.r#ref;
    // With no text it has nothing to say: an error at it (annotations.text).
    if ctx.attr_emptied("text")
        || attrs.text.is_none()
        || ctx
            .written_attr_text("text")
            .is_some_and(|t| t.trim().is_empty())
    {
        ctx.error_not_boxing(&Error::MissingAttribute {
            tag: "annotation".into(),
            attr: "text".into(),
            why: "it has nothing to say without it".into(),
        });
    }
    let mut wiring = ElemWiring::of(ctx.component_type());
    let text = text_attr(ctx, &mut wiring, attrs.text, attr::text)?;
    let speech = text_attr(ctx, &mut wiring, attrs.speech, attr::speech)?;
    wiring.set_planned(Planned {
        text,
        speech,
        sonify: Wire::scalar(attrs.sonify, GivenId::Attr(attr::sonify, 0)),
        circular: Wire::scalar(attrs.circular, GivenId::Attr(attr::circular, 0)),
    });
    Ok(wiring)
}

/// Text attribute `a` as a `<text>`'s content is read: text as written,
/// one reference's text, or text and references joined, which follow
/// what they read (`text="P is at $P.x"`); empty when absent.
fn text_attr(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    written: Option<ValueChildren>,
    a: Attr,
) -> Result<Wire> {
    match written {
        Some(v) => crate::components::values::text::text_of_children(
            ctx,
            wiring,
            &v,
            Some(GivenId::Attr(a, 0)),
        ),
        None => {
            let empty = ctx.intern("");
            Ok(Wire::given_text(GivenId::Attr(a, 0), empty))
        }
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "annotation.spec.rs"]
mod spec;
