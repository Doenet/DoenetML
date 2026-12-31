//! `<pointList>`: a static sequence of points (ADR 0041), its definition and
//! its planner; or, as `extend="$shape.points"`, the points of a shape's
//! list prop.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<pointList>`: one point per piece of its text (`(1,2)`, split at
    /// the spaces outside any bracket pair), per reference among its
    /// children (a point list's, its points) and per element child, in
    /// order; its points are its list, `points` (`point1`, `x1`, `y1`,
    /// ...), each a row drawn and dragged as a point (decision 4), and
    /// `numPoints` how many there are, at most `maxNumber`. As
    /// `extend="$shape.points"`, its children are points aliasing the
    /// shape's (`extend_value: List`).
    tags: ["pointList"],
    // Its constraints constrain each of its points (#4255).
    flags: [copyable, located, internal, lends_owned],
    // What a reference to a list of points whole shows as (#3447).
    roles: [PointValues],
    over_value: OverValuePointList,
    // Extending a repeat's points, a point list over them (ADR 0091).
    over_iterations: PointListOverIterations,
    extend_value: List,
    default_prop: points,
    props {
        numPoints: list_len { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // 1 when it is written `unordered`; not given (NaN) otherwise, as a
        // list of numbers' is (LISTS-2.3, #5468).
        unordered: display { boolean },
        // How its entries are shown (ADR 0071); no reference names
        // one of them.
        displayDigits: display { unnamed },
        displayDecimals: display { unnamed },
        displaySmallAsZero: display { unnamed },
        padZeros: display { unnamed },
        avoidScientificNotation: display { unnamed },
        displayBlanks: display { unnamed },
    }
    list {
        names: [points],
        item: point,
        entry_coords: [x, y], max_by: maxNumber, entries: children,
        interactive: true,
        rendered: true,
    }
    alternate_names {
        numComponents: numPoints,
        numValues: numPoints,
        numItems: numPoints,
    }
    // Whether a renderer shows the entries separated by commas.
    presentation { asList }
    attributes {
        maxNumber: Literal(f64::INFINITY),
    }
    // A point's constraints, written among its children, constrain each
    // of its points (#4255), as they would a point (ADR 0080).
    children: List {
        constraints: [
            ConstrainTo,
            ConstrainToGrid,
            AttractTo,
            AttractToGrid,
            ConstrainToGraph,
            ConstrainToInterior,
            ConstrainToAngles,
            AttractToAngles,
            AttractToConstraint,
            ConstraintUnion,
        ],
    },
    planner: Plan(plan),
}

/// Plans the list from its children: each piece of text a point given by
/// the list, each reference or element child the point it names (or a
/// point list's points), at most `maxNumber`; each constrained by the
/// constraints among them (#4255).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let pieces = attrs.children;
    let points = super::list_points(ctx, pieces.clone(), attrs.maxNumber?)?;
    let n = points.len();
    super::warn_of_dropped_entries(ctx, &pieces);
    ctx.element_rows(&pieces, n, true);
    let mut wiring = ElemWiring::with_list(ComponentType::PointList, n);
    let mut list = Vec::with_capacity(n);
    let mut constrained = Vec::new();
    for (k, p) in points.iter().enumerate() {
        let [x, y] = Wire::point_given(p, |j| GivenId::Children((2 * k + j) as u32));
        // Each point constrained as a point is (#4255).
        let [x, y, used] = super::point::constrain(ctx, &mut wiring, [x, y], &attrs.constraints)?;
        if !attrs.constraints.is_empty() {
            constrained.push(wiring.hidden_wire(used));
        }
        list.push([x, y]);
    }
    ctx.constrained_rows(&constrained);
    wiring.set_list(list);
    wiring.set_planned(Planned {});
    Ok(wiring)
}

#[cfg(test)]
#[path = "point_list.spec.rs"]
mod spec;
