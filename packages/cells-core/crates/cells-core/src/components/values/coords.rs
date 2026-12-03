//! `<coords>`: a math whose tuples are vectors, the coordinates of a
//! point as the current core's `Coords.js` holds them.

use crate::compile::api::*;
use crate::components::values::math::MathKind;
use crate::components::{ComponentDef, ComponentType, Settle};

/// `<coords>`: a `<math>` with `createVectors` always on, which outlining
/// settles as itself whatever its text (`<coords extend="$P.coords"/>`,
/// `<coords>(1, 2)</coords>`). Planned by the math's planner.
pub(crate) const DEFINITION: ComponentDef = super::math::DEFINITION
    .variant(&["coords"], &MathKind::Coords)
    .settle(Settle::FromMathText(settled_type));

/// A coords is a coords whatever its text.
fn settled_type(_: &[Token]) -> ComponentType {
    ComponentType::Coords
}

#[cfg(test)]
#[path = "coords.spec.rs"]
mod spec;
