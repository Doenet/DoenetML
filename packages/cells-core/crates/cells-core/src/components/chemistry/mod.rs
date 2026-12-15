//! Chemistry: atoms, ions and ionic compounds looked up in the periodic
//! table the current core reads (`@doenet/static-assets`'
//! `atom-database.csv`, embedded in [`crate::sym::chemistry`]), electron
//! configurations, orbital diagrams and the input that builds one, as the
//! current core's `components/chemistry/*.js`.
//!
//! Every lookup and every formula runs in the tick, one instruction
//! ([`SymKind::Chem`]) over an atomic number (and a charge), so an atom
//! named by a value (`<atom atomicNumber="$n"/>`) follows it. Names are
//! English, as the current core's are in a document that declares no
//! language.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::error::{Error, Result};
use crate::program::{OpSpec, SymKind};
use crate::sym::{Chem, Column};

pub(crate) mod atom;
pub(crate) mod electron_configuration;
pub(crate) mod ion;
pub(crate) mod ionic_compound;
pub(crate) mod orbital_diagram;
pub(crate) mod orbital_diagram_input;

/// The instruction computing `f`.
pub(crate) const fn chem(f: Chem) -> OpSpec {
    OpSpec::Sym(SymKind::Chem { f })
}

/// The instruction reading column `c` of the element an atomic number
/// names.
pub(crate) const fn datum(c: Column) -> OpSpec {
    chem(Chem::Datum(c))
}

/// The atomic number a `symbol` attribute names, in any case: a constant
/// for a literal symbol, else looked up in the tick from the text its
/// content joins (`symbol="$s"`). `None` when it is blank.
pub(crate) fn of_symbol(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    symbol: &ValueChildren,
) -> Result<Option<Source>> {
    Ok(match &symbol.value {
        ChildValue::Blank => None,
        ChildValue::Text { text, .. } => Some(Source::constant(
            crate::sym::chemistry::number_of_symbol(text),
        )),
        _ => {
            let joined = ctx
                .content_joined(symbol, wiring, |_, _, p| Source::reference(p))?
                .ok_or_else(|| Error::Unsupported("a symbol that is no text".into()))?;
            let text = wiring.hidden(joined);
            Some(Source::computed(chem(Chem::NumberOfSymbol), vec![text]))
        }
    })
}

/// What a child of an ion or a compound names: an atom or an ion (by a
/// reference, or written there), with its atomic number and, for an ion,
/// its charge; `None` for anything else.
pub(crate) fn chemical_child(
    ctx: &mut PlanCtx<'_, '_>,
    piece: &ListPiece,
) -> Result<Option<(ComponentType, Arg, Option<Arg>)>> {
    let p = match piece {
        ListPiece::Reference(p) | ListPiece::Element(p) => *p,
        ListPiece::Text(_) | ListPiece::Math(_) => return Ok(None),
    };
    Ok(match ctx.reference_type(p)? {
        Some(ComponentType::Atom) => Some((
            ComponentType::Atom,
            ctx.reference_prop(p, "atomicNumber")?,
            None,
        )),
        Some(ComponentType::Ion) => Some((
            ComponentType::Ion,
            ctx.reference_prop(p, "atomicNumber")?,
            Some(ctx.reference_prop(p, "charge")?),
        )),
        _ => None,
    })
}

/// The charge of the common ion of the element atomic number `number`
/// names, 0 for an element with none (the current core's `<ion>` without a
/// `charge`).
pub(crate) fn common_charge(wiring: &mut ElemWiring, number: Port) -> Port {
    let common = wiring.hidden(Source::computed(
        datum(Column::ChargeOfCommonIon),
        vec![number],
    ));
    wiring.hidden(Source::computed_k(OpSpec::NanTo, common, 0.0))
}
