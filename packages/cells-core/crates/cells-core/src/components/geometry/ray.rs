//! `<ray>`: its definition and its planner. A ray is given by any two of
//! its endpoint, a point it passes through and its direction (`pair.rs`).

use super::pair::{PairGiven, plan_pair};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<ray endpoint="(1,2)" through="(3,4)"/>`, or with a `direction`:
    /// its endpoint, a point it passes through, and the direction from the
    /// first to the second.
    tags: ["ray"],
    flags: [copyable, located],
    renders: InGraph,
    props {
        // A whole-ray drag requests both points.
        endpointX: by_planner { interactive, rendered },
        endpointY: by_planner { interactive, rendered },
        throughX: by_planner { interactive, rendered },
        throughY: by_planner { interactive, rendered },
        directionX: by_planner,
        directionY: by_planner,
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::LINE_LABEL_POSITIONS) { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        // Its points' coordinates: two, as its points' are here (#2989).
        numDimensions: computed(OpSpec::Copy, [(2.0)]),
        // Whether a reader may drag it (ADR 0070): true unless written
        // false, or false on a container around it.
        draggable: by_planner { rendered, boolean },
    }
    combined_props {
        endpoint: [endpointX, endpointY],
        through: [throughX, throughY],
        direction: [directionX, directionY],
    }
    alternate_names {
        endpointX1: endpointX,
        endpointX2: endpointY,
        throughX1: throughX,
        throughX2: throughY,
        directionX1: directionX,
        directionX2: directionY,
    }
    // A point constrained to it is moved onto it (ADR 0080).
    // Its style overrides (ADR 0084), over its style's.
    presentation { lineStyle, lineWidth, applyStyleToLabel, maskLabel }
    constrain_target { ports: [endpointX, endpointY, throughX, throughY], shape: Ray }
    // One point dragged alone holds the other where it is, as the current
    // core's `moveRay` does, so a ray given by a direction turns about the
    // point not moved (ADR 0125).
    drag { anchors { endpoint: [through], through: [endpoint] } }
    attributes {
        endpoint: Point,
        through: Point,
        direction: Point,
        draggable: Flag(true),
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { rayClicked: super::point::nothing [Click], rayFocused: super::point::nothing [Focus] }
    params {
        // The endpoint and direction when not given: (0, 0) and (1, 0).
        ENDPOINTX, ENDPOINTY, DIRECTIONX, DIRECTIONY,
    }
    children: None,
    planner: Plan(plan),
}

/// Plans a ray from any two of `endpoint`, `through` and `direction`;
/// given all three, `through` is ignored, as in the current core.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let mut point = |p: Option<PointAttr>, name, a: Attr| -> Result<Option<[Wire; 2]>> {
        Ok(super::in_plane(ctx, name, p)?.map(|p| Wire::point(&p, a, 0)))
    };
    let given = PairGiven {
        start: point(attrs.endpoint, "endpoint", attr::endpoint)?,
        end: point(attrs.through, "through", attr::through)?,
        offset: point(attrs.direction, "direction", attr::direction)?,
        start_default: Wire::point_or_default(
            None,
            attr::endpoint,
            0,
            ([param::ENDPOINTX, param::ENDPOINTY], [0.0, 0.0]),
        ),
        offset_default: Wire::point_or_default(
            None,
            attr::direction,
            0,
            ([param::DIRECTIONX, param::DIRECTIONY], [1.0, 0.0]),
        ),
    };
    let mut wiring = ElemWiring::of(ComponentType::Ray);
    let [ex, ey, tx, ty, dx, dy] = plan_pair(
        ctx,
        &mut wiring,
        [
            at.endpointX,
            at.endpointY,
            at.throughX,
            at.throughY,
            at.directionX,
            at.directionY,
        ],
        given,
        (
            "doenet-w0005",
            "Ray is prescribed by through, endpoint, and direction.  Ignoring specified through.",
            "through",
        ),
    );
    wiring.set_planned(Planned {
        endpointX: ex,
        endpointY: ey,
        throughX: tx,
        throughY: ty,
        directionX: dx,
        directionY: dy,
        draggable: Wire::scalar(
            ctx.draggable(attrs.draggable)?,
            GivenId::Attr(attr::draggable, 0),
        ),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "ray.spec.rs"]
mod spec;
