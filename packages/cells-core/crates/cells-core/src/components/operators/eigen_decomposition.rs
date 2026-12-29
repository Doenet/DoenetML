//! `<eigenDecomposition>`: the eigenvalues and eigenvectors of a numeric
//! square matrix, as the current core's `EigenDecomposition.js` finds
//! them with math.js's `eigs` ([`crate::sym::eigen`]).

use super::math_operand::held;
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::program::SymKind;

component! {
    /// `<eigenDecomposition><matrix>..</matrix></eigenDecomposition>`:
    /// the eigenvalues of the square matrix of numbers its children are,
    /// in order of their magnitude, each as often as it is a root
    /// (`eigenvalues`), and a unit eigenvector for each independent one
    /// (`eigenvectors`, `numEigenvectors` of them); none for anything
    /// else. Each is one math value, a list (ADR 0063): an eigenvalue is
    /// `$e.eigenvalues[i]`. Nothing renders.
    tags: ["eigenDecomposition"],
    flags: [copyable, own_display_settings],
    renders: Never,
    props {
        eigenvalues: by_planner { expr_when: eigenvalues },
        eigenvectors: by_planner { expr_when: eigenvectors },
        numEigenvectors: computed(OpSpec::Sym(SymKind::ListCount), [eigenvectors]),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
    }
    children: Value,
    planner: Plan(plan),
}

/// Its decomposition, `Eigen` of its children held as math, a hidden
/// tuple; the eigenvalues its first entry, the eigenvectors its second.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    let held = match held(ctx, &mut wiring, &attrs.children)? {
        Some(held) => held,
        None => wiring.hidden(Source::absent()),
    };
    let decomposition = wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Eigen), vec![held]));
    let mut entry = |k: f64| {
        let k = wiring.hidden_wire(Wire::constant(k));
        Wire::computed(OpSpec::Sym(SymKind::Entry), vec![decomposition, k])
    };
    let (eigenvalues, eigenvectors) = (entry(1.0), entry(2.0));
    wiring.set_planned(Planned {
        eigenvalues,
        eigenvectors,
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "eigen_decomposition.spec.rs"]
mod spec;
