//! `<ionicCompound>`: the compound two ions make, as the current core's
//! `IonicCompound.js`.

use super::chem;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::sym::{Chem, CompoundPart};

component! {
    /// `<ionicCompound>$Li $O</ionicCompound>`: the formula of the
    /// compound its two children make, each an `<ion>` or an `<atom>` (as
    /// its common ion), by a reference or written in it: as many of each
    /// as balances the charges, the first first, `Li_2 O`. Drawn as
    /// `\text{Li}_{2} \text{O}`; its `math`, what it is made into and what
    /// a bare reference to it reads, is the product of the two.
    /// Children of charges of one sign make no compound: its text and
    /// LaTeX say so and its math is blank (the current core's value
    /// driven `w0054` is not given, a value-driven diagnostic this core
    /// does not make). Other than two children is `w0053`, and no
    /// compound.
    tags: ["ionicCompound"],
    flags: [copyable],
    text: Text(text),
    default_prop: math,
    props {
        math: by_planner { expr_of: math },
        latex: by_planner { text, rendered },
        text: by_planner { text },
    }
    children: List,
    planner: Plan(plan),
}

/// The warning of the current core for other than two children.
const NOT_TWO: (&str, &str) = (
    "doenet-w0053",
    "Have not implemented ionic compound for anything other than two ions",
);

/// Each prop the compound's instruction over the two children's atomic
/// numbers and charges.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ComponentType::IonicCompound);
    let mut ions = Vec::new();
    let mut statics = Vec::new();
    let mut stray = false;
    for piece in &attrs.children {
        if matches!(piece, ListPiece::Text(_) | ListPiece::Math(_)) {
            stray = true;
            continue;
        }
        match super::chemical_child(ctx, piece)? {
            Some(child) => {
                statics.push(super::static_charge(ctx, piece));
                ions.push(child);
            }
            None => {
                return Err(Error::Unsupported(
                    "<ionicCompound> with children other than ions and atoms".into(),
                ));
            }
        }
    }
    if stray {
        super::warn_content_ignored(ctx, "ionicCompound");
    }
    // Two ions whose charges the DoenetML gives, which aren't one of each
    // sign, make no compound: a warning at it (#5529, DIAGNOSTICS-2.8).
    if let [a, b] = &statics[..]
        && let (Some(ca), Some(cb)) = (a, b)
        && ca * cb >= 0.0
    {
        ctx.warn_with(
            "cells-no-ionic-compound",
            "These two make no ionic compound: it takes a positive ion and a negative one, so it is shown as invalid.",
            &[("componentType", "ionicCompound".into())],
        );
    }
    // Charges a reader could make not one of each sign (DIAGNOSTICS-2.9,
    // #5180).
    if statics.len() == 2 && statics.contains(&None) && ctx.content_reads_an_input() {
        ctx.info_at_attribute(
            None,
            "cells-ionic-compound-may-be-none",
            "The charges of these two are read from what a reader enters. While they aren't one positive and one negative, this `<ionicCompound>` is shown as invalid.",
            &[("componentType", "ionicCompound".into())],
        );
    }
    let mut inputs = Vec::with_capacity(4);
    if ions.len() == 2 {
        for (_, number, charge) in ions {
            let number = wiring.hidden(Source::Flow(Flow::Alias(number)));
            let charge = match charge {
                Some(charge) => wiring.hidden(Source::Flow(Flow::Alias(charge))),
                None => super::common_charge(&mut wiring, number),
            };
            inputs.extend([number, charge]);
        }
    } else {
        // No compound: what the compound of nothing is, invalid.
        let warned = ctx.warn(NOT_TWO.0, NOT_TWO.1);
        let none = wiring.hidden(Source::undefined(warned));
        inputs.extend([none; 4]);
    }
    let part = |p: CompoundPart| Wire::computed(chem(Chem::Compound(p)), inputs.clone());
    wiring.set_planned(Planned {
        math: part(CompoundPart::Math),
        latex: part(CompoundPart::Latex),
        text: part(CompoundPart::Text),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "ionic_compound.spec.rs"]
mod spec;
