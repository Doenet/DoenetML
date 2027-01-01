//! `<equilibriumPoint>`: a point of a dynamical system that is stable or
//! not, planned as a point (`point.rs`). A renderer draws it filled when
//! stable and open when not; with `switchable`, a click switches it.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::tick::snap::Shape;

component! {
    /// `<equilibriumPoint stable="false" switchable>(4, 0)</equilibriumPoint>`:
    /// a point with a 0/1 `stable` (1 by default), which the renderer's
    /// switch requests.
    tags: ["equilibriumPoint"],
    flags: [copyable, located],
    // Its coordinates, as many as it has, as a point's.
    text: Coords(numDimensions, x, y, z, x4),
    default_prop: coords,
    props {
        x: by_planner { interactive, rendered },
        y: by_planner { interactive, rendered },
        hide: by_planner { rendered },
        // As a point's (ADR 0080, ADR 0070).
        constraintUsed: by_planner { boolean },
        draggable: by_planner { rendered, boolean },
        labelPosition: choice(crate::components::POINT_LABEL_POSITIONS) { rendered },
        // Its third coordinate and how many it has, as a point's (#2989,
        // #5563).
        z: by_planner { interactive, rendered },
        numDimensions: by_planner { rendered },
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // As a point's: `open` is never 1, `stable` saying how it is drawn.
        x4: by_planner { interactive, rendered },
        open: by_planner { rendered, private },
        // A boolean in the current core; here a 0/1 cell.
        stable: by_planner { interactive, rendered },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        showCoordsWhenDragging: echo("true"),
        hideOffGraphIndicator: echo("false"),
        addControls: echo_choice(&["both", "none", "xonly=xOnly", "yonly=yOnly", "true=both", "false=none"]),
        controlOrder: echo("0"),
        // Whether a click switches it, which the renderer reads (#5536).
        switchable: by_planner { rendered, boolean },
    }
    combined_props {
        // Its first `numDimensions`, as a point's.
        coords: [x, y, z, x4],
        // The same, as a list (a point's, #2989).
        xs: [x, y, z, x4],
    }
    alternate_names {
        // The current core's alias.
        numDimensionsForConstraints: numDimensions,
    }
    presentation { markerStyle, markerSize, applyStyleToLabel, maskLabel, showCoordsWhenDragging, hideOffGraphIndicator, addControls, controlOrder }
    sticky: Shape::Point,
    attributes {
        coords: Point,
        x: Scalar,
        y: Scalar,
        hide: Flag(false),
        draggable: Flag(true),
        xs: Scalars,
        z: Scalar,
        stable: Flag(true),
        switchable: Flag(false),
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042), as on a point's.
    actions { pointClicked: super::point::nothing [Click], pointFocused: super::point::nothing [Focus] }
    children: Math {
        constraints: [
            ConstrainTo,
            ConstrainToGrid,
            AttractTo,
            AttractToGrid,
            ConstrainToGraph,
            ConstrainToInterior,
            ConstrainToAngles,
            AttractToAngles,
            // regions-geometry group
            AttractToConstraint,
            ConstraintUnion,
        ],
    },
    planner: Plan(plan),
}

// Planned as a point, whose table and attributes it starts with.
const _: () = assert!(
    Props::AT.x == super::point::X
        && Props::AT.y == super::point::Y
        && Props::AT.hide == super::point::HIDE
        && Props::AT.constraintUsed == super::point::Props::AT.constraintUsed
        && Props::AT.draggable == super::point::Props::AT.draggable
        && Props::AT.labelPosition == super::point::Props::AT.labelPosition
        && Props::AT.z == super::point::Props::AT.z
        && Props::AT.numDimensions == super::point::Props::AT.numDimensions
        && Props::AT.label == super::point::Props::AT.label
        && Props::AT.x4 == super::point::Props::AT.x4
        && Props::AT.open == super::point::Props::AT.open
        && Props::AT.stable == super::point::Props::AT.open + 1
        && attr::coords.index() == super::point::attr::coords.index()
        && attr::x.index() == super::point::attr::x.index()
        && attr::y.index() == super::point::attr::y.index()
        && attr::hide.index() == super::point::attr::hide.index()
        && attr::draggable.index() == super::point::attr::draggable.index()
        && attr::xs.index() == super::point::attr::xs.index()
        && attr::z.index() == super::point::attr::z.index(),
    "an equilibrium point's props and attributes must start as a point's"
);

/// Plans it as a point, with `stable` a 0/1 cell: a bare or literal flag,
/// or a bound cell, which a copy inherits.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let stable = Attrs::of(ctx.record()).stable;
    let stable = Wire::scalar(stable, GivenId::Attr(attr::stable, 0));
    let switchable = Attrs::of(ctx.record()).switchable;
    let switchable = Wire::scalar(switchable, GivenId::Attr(attr::switchable, 0));
    let mut wiring = super::point::plan_as(ctx, ComponentType::EquilibriumPoint, vec![stable])?;
    wiring.set_prop(Props::PORTS.switchable, switchable);
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "equilibrium_point.spec.rs"]
mod spec;
