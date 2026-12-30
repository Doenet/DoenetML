//! `<atom>`: an element of the periodic table and what the table says of
//! it, as the current core's `Atom.js`.

use super::datum;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::sym::Column;

component! {
    /// `<atom symbol="Cl"/>`, `<atom atomicNumber="17"/>`: the element
    /// its symbol (in any case) or its atomic number names, a symbol
    /// winning, and every column the table has for it, NaN or missing
    /// where it has none or nothing is named. It is drawn as its symbol,
    /// `\text{Cl}`; made into a text it is its name (D69), and its `math`
    /// is the symbol as one variable.
    tags: ["atom"],
    flags: [copyable, math_in_math],
    text: Text(text),
    props {
        atomicNumber: by_planner,
        symbol: computed(datum(Column::Symbol), [atomicNumber]) { text },
        name: computed(datum(Column::Name), [atomicNumber]) { text },
        group: computed(datum(Column::Group), [atomicNumber]),
        atomicMass: computed(datum(Column::AtomicMass), [atomicNumber]),
        phaseAtSTP: computed(datum(Column::PhaseAtStp), [atomicNumber]) { text },
        chargeOfCommonIon: computed(datum(Column::ChargeOfCommonIon), [atomicNumber]),
        metalCategory: computed(datum(Column::MetalCategory), [atomicNumber]) { text },
        groupName: computed(datum(Column::GroupName), [atomicNumber]) { text },
        period: computed(datum(Column::Period), [atomicNumber]),
        ionizationEnergy: computed(datum(Column::IonizationEnergy), [atomicNumber]),
        meltingPoint: computed(datum(Column::MeltingPoint), [atomicNumber]),
        boilingPoint: computed(datum(Column::BoilingPoint), [atomicNumber]),
        atomicRadius: computed(datum(Column::AtomicRadius), [atomicNumber]),
        density: computed(datum(Column::Density), [atomicNumber]),
        electronegativity: computed(datum(Column::Electronegativity), [atomicNumber]),
        electronConfiguration: computed(datum(Column::ElectronConfiguration), [atomicNumber]) {
            expr_of: electronConfiguration
        },
        orbitalDiagram: computed(datum(Column::OrbitalDiagram), [atomicNumber]) { text },
        math: computed(datum(Column::Math), [atomicNumber]) { expr_of: math },
        latex: computed(datum(Column::Latex), [atomicNumber]) { text, rendered },
        text: computed(datum(Column::Text), [atomicNumber]) { text },
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
    }
    attributes {
        symbol: Content,
        atomicNumber: Scalar,
    }
    children: None,
    planner: Plan(plan),
}

/// Its atomic number: its `symbol`'s, else its `atomicNumber`, else none.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ComponentType::Atom);
    // It keeps no children: what is written in it is read from the
    // DoenetML.
    if !ctx.children_source().trim().is_empty() {
        super::warn_content_ignored(ctx, "atom");
    }
    let read_symbol = super::check_element(ctx, "atom", false)?;
    let by_symbol = match &attrs.symbol {
        Some(symbol) if read_symbol => super::of_symbol(ctx, &mut wiring, symbol)?,
        _ => None,
    };
    let atomic_number = match (by_symbol, attrs.atomicNumber) {
        (Some(number), _) => number.into(),
        (None, Some(number)) => Wire::scalar(number, GivenId::Attr(attr::atomicNumber, 0)),
        (None, None) => Wire::absent(),
    };
    wiring.set_planned(Planned {
        atomicNumber: atomic_number,
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "atom.spec.rs"]
mod spec;
