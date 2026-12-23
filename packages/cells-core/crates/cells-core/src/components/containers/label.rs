//! `<label>`: a component's label (ADR 0024), a container that stands as
//! its children, as a `<group>` does, with its text as a value a
//! reference reads (ADR 0075): `$P.label` names a component's `<label>`
//! child, and a bare reference to a label reads as a `<text>` of it.

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<label>Q is $n</label>`: its children, drawn as a group's, and
    /// `value`, their text joined in the tick (ADR 0053): a text piece as
    /// written, a reference's or an element child's value as a join writes
    /// it, an `<em>` its children's text, an `<m>` written as text its
    /// LaTeX in `\(` and `\)` (INHERITANCE-1.9). With another element
    /// child that shows in no text, `value` is missing.
    tags: ["label"],
    flags: [container, copyable],
    reads_as: Text,
    structure: Transparent,
    list_item: Naming,
    default_prop: value,
    props {
        value: by_planner { text },
        // Attributes read back as the current core shows them (ADR 0124).
        maskLabel: echo("false"),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // Shown or not, a display setting (ADR 0071): a label drawn in a
        // graph, as a text is, at its anchor.
        hide: display,
        ..anchor
    }
    combined_props {
        // Where it is drawn in a graph, standing alone (CORE-REQUESTS row
        // 22), as a text's.
        anchor: [anchorX, anchorY],
    }
    // `maskLabel`: an opaque background behind it, which the renderer
    // draws (CORE-REQUESTS row 22); a reference reads its echo.
    presentation { asList, maskLabel }
    // The input it names when written apart from it (`<label for="$mi">`,
    // #2927): that input's accessible name is its text.
    attributes {
        r#for: Link,
        // The graphical object whose label it is, drawn there
        // (`<label forObject="$P">`), as the object's own `<label>` is.
        forObject: Link,
    }
    // A click or a focus: what waits on it acts (ADR 0092).
    actions {
        labelClicked: crate::components::geometry::point::nothing [Click],
        labelFocused: crate::components::geometry::point::nothing [Focus],
    }
    planner: Plan(plan),
}

/// Its value: its children's text joined ([`PlanCtx::children_joined`]):
/// a label's, and a short description's.
/// The position of `forObject` among its attributes: what
/// `Document::linked` reads.
pub(crate) const FOR_OBJECT: u16 = attr::forObject.index() as u16;

pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut wiring = ElemWiring::of(ctx.component_type());
    // One literal text is a given value, which a change written through
    // a reference to it (`<textInput>$P.label</textInput>`) sets, as a
    // `<text>`'s is (INHERITANCE-2.1).
    if let Some(id) = ctx.sole_literal_text() {
        let value = Wire::given_text(GivenId::Children(0), id);
        wiring.set_planned(Planned { value });
        return Ok(wiring);
    }
    let value = match ctx.children_shown(&mut wiring)? {
        Some(source) => Wire::from(source),
        None => Wire::absent(),
    };
    wiring.set_planned(Planned { value });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "label.spec.rs"]
mod spec;
