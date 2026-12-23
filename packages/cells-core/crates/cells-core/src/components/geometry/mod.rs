//! Point, circle, line, line segment, ray, vector, polygon, triangle,
//! rectangle, polyline and point list, and what is derived from them (a
//! best-fit line, an intersection, a parabola, an equilibrium point or
//! line, an endpoint), with what they share: the default
//! points of a line and a segment, a ray's and a vector's two points and
//! offset (`pair`), and the limits on a polygon's vertices.

use super::define::*;

pub(crate) mod angle;
pub mod circle;
mod drag;
pub mod line;
mod pair;
pub mod point;
pub(crate) mod point_list;
pub(crate) mod point_list_entry;
pub mod polygon;
pub mod polyline;
pub(crate) mod ray;
pub(crate) mod rectangle;
pub(crate) mod regular_polygon;
pub mod segment;
pub(crate) mod triangle;
pub(crate) mod vector;
pub(crate) mod vector_list;

pub(crate) mod best_fit_line;
pub(crate) mod curve;
pub(crate) mod endpoint;
pub(crate) mod equilibrium_curve;
pub(crate) mod equilibrium_line;
pub(crate) mod equilibrium_point;
pub(crate) mod intersection;
pub(crate) mod over_iterations;
pub(crate) mod parabola;
// A slope field and a vector field (ADR 0092).
pub(crate) mod field;

// regions-geometry group
pub(crate) mod cobweb_polyline;
pub(crate) mod pegboard;
pub(crate) mod region_between_curve_x_axis;
pub(crate) mod region_between_curves;
pub(crate) mod region_half_plane;

/// The most vertices of a polygon, and of a rigid one.
pub use crate::limits::{MAX_RIGID_VERTICES, MAX_VERTICES};

/// A line's or segment's default points: a missing first point is (1, 0)
/// and a missing second one (0, 0); a direction-based line's first point
/// is the latter.
pub(crate) const DEFAULT_FIRST_POINT: [f64; 2] = [1.0, 0.0];
pub(crate) const DEFAULT_SECOND_POINT: [f64; 2] = [0.0, 0.0];

pub(crate) mod constrain_to {
    use super::*;

    component! {
        /// `<constrainTo>$c</constrainTo>` among a point's constraints: the
        /// point is projected onto what the reference names, or onto the
        /// nearest of several (`<constrainTo>$l1 $l2</constrainTo>`). Only
        /// ever a member of a point's `constraints` group (ADR 0080).
        tags: ["constrainTo"],
        flags: [owned],
        attributes {
            relativeToGraphScales: Bool(false),
        }
        children: Value,
        owner: Point,
    }
}

pub(crate) mod attract_to {
    use super::*;

    component! {
        /// `<attractTo threshold="0.5">$c</attractTo>` among a point's
        /// constraints: the point is projected onto what the reference
        /// names (the nearest of several) when it is within `threshold` of
        /// it, else left where it is. Only ever a member of a point's
        /// `constraints` group (ADR 0080).
        tags: ["attractTo"],
        flags: [owned],
        attributes {
            threshold: Scalar,
            relativeToGraphScales: Bool(false),
        }
        children: Value,
        owner: Point,
    }
}

pub(crate) mod constrain_to_grid {
    use super::*;

    component! {
        /// `<constrainToGrid dx dy xoffset yoffset>` among a point's
        /// constraints: the point snaps to the grid. Only ever a member of a
        /// point's `constraints` group (ADR 0080).
        tags: ["constrainToGrid"],
        flags: [owned],
        attributes {
            dx: Scalar,
            dy: Scalar,
            xoffset: Scalar,
            yoffset: Scalar,
        }
        owner: Point,
    }
}

pub(crate) mod attract_to_grid {
    use super::*;

    component! {
        /// `<attractToGrid dx dy xoffset yoffset xThreshold yThreshold
        /// includeGridlines>` among a point's constraints: the point snaps
        /// to a grid point when both coordinates are within their
        /// thresholds of it, or each coordinate to a grid line with
        /// `includeGridlines`. Only ever a member of a point's
        /// `constraints` group (ADR 0080).
        tags: ["attractToGrid"],
        flags: [owned],
        attributes {
            dx: Scalar,
            dy: Scalar,
            xoffset: Scalar,
            yoffset: Scalar,
            xthreshold: Scalar,
            ythreshold: Scalar,
            includeGridlines: Flag(false),
        }
        owner: Point,
    }
}

pub(crate) mod constrain_to_graph {
    use super::*;

    component! {
        /// `<constrainToGraph buffer="0.01"/>` among a point's constraints:
        /// the point is held inside the graph it is in, `buffer` of the
        /// graph's width and height in from its edges. Only ever a member
        /// of a point's `constraints` group (ADR 0080).
        tags: ["constrainToGraph"],
        flags: [owned],
        attributes {
            buffer: Scalar,
        }
        owner: Point,
    }
}

pub(crate) mod constrain_to_interior {
    use super::*;

    component! {
        /// `<constrainToInterior>$c</constrainToInterior>` among a point's
        /// constraints: the point stays where it is inside what the
        /// reference names (a circle, a polygon), and is moved onto its
        /// edge from outside. Only ever a member of a point's
        /// `constraints` group (ADR 0080).
        tags: ["constrainToInterior"],
        flags: [owned],
        attributes {
            relativeToGraphScales: Bool(false),
        }
        children: Value,
        owner: Point,
    }
}

pub(crate) mod constrain_to_angles {
    use super::*;

    component! {
        /// `<constrainToAngles center="(1,1)">0, pi/2</constrainToAngles>`
        /// among a point's constraints: the point moves to the nearest of
        /// the angles (radians) about the center, the origin unless given,
        /// keeping its distance from it, as the current core's
        /// `ConstrainToAngles.js`. Its angles are a list (LISTS-1.6): split
        /// by commas, else by spaces; a reference to a list gives one per
        /// entry. Only ever a member of a point's `constraints` group, or
        /// of another constraint's (ADR 0080).
        tags: ["constrainToAngles"],
        flags: [owned],
        attributes {
            center: Point,
        }
        children: List,
        owner: Point,
    }
}

pub(crate) mod attract_to_angles {
    use super::*;

    component! {
        /// `<attractToAngles threshold="0.3">` among a point's constraints:
        /// [`constrain_to_angles`] only when
        /// that moves the point less than `threshold`, as the current
        /// core's `AttractToAngles.js`.
        tags: ["attractToAngles"],
        flags: [owned],
        attributes {
            center: Point,
            threshold: Scalar,
        }
        children: List,
        owner: Point,
    }
}

// regions-geometry group

pub(crate) mod attract_to_constraint {
    use super::*;

    component! {
        /// `<attractToConstraint threshold="0.5">` around one constraint
        /// among a point's constraints: that constraint's result when it
        /// applied within `threshold` of the point, else the point as it
        /// was, as the current core's `AttractToConstraint.js`. Only ever a
        /// member of a point's `constraints` group, or of another
        /// constraint's (ADR 0080).
        tags: ["attractToConstraint"],
        flags: [owned],
        attributes {
            threshold: Scalar,
        }
        children: None {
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
        owner: Point,
    }
}

pub(crate) mod constraint_union {
    use super::*;

    component! {
        /// `<constraintUnion>` of constraints among a point's constraints:
        /// the result nearest the point among those of its constraints that
        /// applied, as the current core's `ConstraintUnion.js`. Only ever a
        /// member of a point's `constraints` group, or of another
        /// constraint's (ADR 0080).
        tags: ["constraintUnion"],
        flags: [owned],
        children: None {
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
        owner: Point,
    }
}

impl crate::components::ComponentType {
    /// Whether it is drawn as text outside a graph (a point's coordinates,
    /// a vector, a line's equation, an angle, a function's formula), in the
    /// text color around it, so a `styleNumber` written on it there colors
    /// nothing (INHERITANCE-1.5, `doenet-i0067`).
    pub(crate) fn drawn_as_text_outside_graph(self) -> bool {
        use crate::components::ComponentType as T;
        matches!(
            self,
            T::Point | T::Vector | T::Line | T::Angle | T::Function
        )
    }
}
