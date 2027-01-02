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
    // No wrapper it may be written in (a `<div>`, a `<figure>`) takes a
    // label, so one there labels nothing and is drawn, leading it
    // (li.number-place, #5810).
    default_prop: value,
    props {
        value: by_planner { text },
        // Its text with an `<m>`'s or a `<math>`'s math written as text
        // (`x²`), and with it as LaTeX (#4614); made only where read
        // (ADR 0127).
        text: by_planner { text, derived },
        latex: by_planner { text, derived },
        // Whether its text holds LaTeX in `\(` and `\)`, as the view
        // draws it (#2866).
        hasLatex: computed(OpSpec::Sym(crate::program::SymKind::HasLatex), [value]) { derived },
        // Whether its component is missing, one made from what an index picks
        // while it picks nothing, and so is the label, whatever it holds
        // (`Planning::missing_with_its_component`, #4902).
        componentMissing: by_planner { boolean, private },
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

/// Whether attribute `attr` of a `ty` says which object a label is for. One
/// for an object that isn't there (`$r[3]` of a repeat of two) is linked to
/// itself, which is drawn as no object.
pub(crate) fn is_for_object(ty: crate::components::ComponentType, attr: u16) -> bool {
    ty == crate::components::ComponentType::Label && attr == FOR_OBJECT
}

/// Whether attribute `name` of a component of type `ty` names the input it
/// labels (a label's `for`), which planning checks names one (#4128).
pub(crate) fn labels_by(ty: crate::components::ComponentType, name: &str) -> bool {
    ty == crate::components::ComponentType::Label && name == "for"
}

/// Whether a label's `for` may name a component of type `ty`: any input,
/// a tag of the input category (`<…Input>`, whatever the response it
/// gives an answer), and the other tags a reader enters something in.
pub(crate) fn takes_a_label_for(ty: crate::components::ComponentType) -> bool {
    use crate::components::ComponentType as C;
    ty.is_input()
        || ty.tag().ends_with("Input")
        || matches!(ty, C::CodeEditor | C::Parsons | C::Matching | C::CardSort)
}

/// Whether a reference to prop `name` of a component of type `ty`, shown,
/// is drawn as that component: a label's `value`, its math typeset, as
/// the current core makes a label of it (#4375).
pub(crate) fn value_drawn_as_label(ty: crate::components::ComponentType, name: &str) -> bool {
    ty == crate::components::ComponentType::Label && name == "value"
}

/// Whether a label whose one child is of type `ty` is that child's LaTeX,
/// which a change to the label sets: a `<math>` or an `<m>` (#4375).
pub(crate) fn labels_with_latex(ty: crate::components::ComponentType) -> bool {
    matches!(
        ty,
        crate::components::ComponentType::Math | crate::components::ComponentType::InlineMath
    )
}

pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut wiring = ElemWiring::of(ctx.component_type());
    // One literal text is a given value, which a change written through
    // a reference to it (`<textInput>$P.label</textInput>`) sets, as a
    // `<text>`'s is (INHERITANCE-2.1).
    // So is one in a chain of inline markup, a change landing in the
    // markup (INHERITANCE-1.9, #5791); in a `<q>`, between its quotes, which
    // a change written with them leaves.
    let marked = match ctx.sole_literal_text() {
        Some(id) => Some((id, None)),
        None => ctx.sole_marked_text(),
    };
    if let Some((id, Some(single))) = marked {
        let inner = wiring.hidden_wire(Wire::given_text(GivenId::Children(0), id));
        let value = Wire::computed(
            crate::program::OpSpec::Sym(crate::program::SymKind::QuotedText { single }),
            vec![inner],
        );
        let same = |ctx: &PlanCtx<'_, '_>, name| match ctx.reads_prop(name) {
            true => Wire::from(Source::own(Props::PORTS.value)),
            false => Wire::absent(),
        };
        let (text, latex) = (same(ctx, "text"), same(ctx, "latex"));
        wiring.set_planned(Planned {
            value,
            text,
            latex,
            componentMissing: Wire::constant(0.0),
        });
        return Ok(wiring);
    }
    if let Some((id, None)) = marked {
        let value = Wire::given_text(GivenId::Children(0), id);
        // Its text, as text or LaTeX, is its value, and a change to
        // either sets it.
        let same = |ctx: &PlanCtx<'_, '_>, name| match ctx.reads_prop(name) {
            true => Wire::from(Source::own(Props::PORTS.value)),
            false => Wire::absent(),
        };
        let (text, latex) = (same(ctx, "text"), same(ctx, "latex"));
        wiring.set_planned(Planned {
            value,
            text,
            latex,
            componentMissing: Wire::constant(0.0),
        });
        return Ok(wiring);
    }
    let value = match ctx.children_shown(&mut wiring)? {
        Some(source) => Wire::from(source),
        None => Wire::absent(),
    };
    let mut as_text = |ctx: &mut PlanCtx<'_, '_>, latex: bool| -> Result<Wire> {
        if !ctx.reads_prop(if latex { "latex" } else { "text" }) {
            return Ok(Wire::absent());
        }
        Ok(match ctx.children_as_text(&mut wiring, latex)? {
            Some(source) => Wire::from(source),
            None => Wire::absent(),
        })
    };
    let text = as_text(ctx, false)?;
    let latex = as_text(ctx, true)?;
    wiring.set_planned(Planned {
        value,
        text,
        latex,
        componentMissing: Wire::constant(0.0),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "label.spec.rs"]
mod spec;
