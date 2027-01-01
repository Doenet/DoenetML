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
    OpSpec::Sym(SymKind::Chem { f, words: 0 })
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

/// What names an `<atom>`'s or an `<ion>`'s element, checked where it is
/// written (#5521, DIAGNOSTICS-2.8): an atom child (an ion's, `child`),
/// else its `symbol`, else its `atomicNumber`. One written but not used is
/// a warning at it; a `symbol` written empty is read as not written, with
/// a warning; none at all is an error at the tag, and a literal that names
/// no element an error at it, each boxing the tag. Returns whether the
/// `symbol` is read.
pub(crate) fn check_element(ctx: &mut PlanCtx<'_, '_>, tag: &str, child: bool) -> Result<bool> {
    let written = |ctx: &PlanCtx<'_, '_>, a: &str| ctx.written_attr_nodes(a).is_some();
    let mut symbol = written(ctx, "symbol");
    if symbol
        && ctx
            .written_attr_text("symbol")
            .is_some_and(|t| t.trim().is_empty())
    {
        symbol = false;
        ctx.warn_at_attribute(
            "symbol",
            crate::diagnostics::IGNORED,
            &format!("`symbol` is written empty, so the <{tag}> is made as if it weren't written."),
            &crate::diagnostics::ignored("symbol", "empty"),
        );
    }
    let number = written(ctx, "atomicNumber");
    let ignore = |ctx: &mut PlanCtx<'_, '_>, attr: &str, because: &str, what: &str| {
        ctx.warn_at_attribute(
            attr,
            crate::diagnostics::IGNORED,
            &format!("`{attr}` is ignored: the <{tag}>'s element is its {what}'s."),
            &crate::diagnostics::ignored_beside(attr, because),
        );
    };
    if child {
        if symbol {
            ignore(ctx, "symbol", "atom", "atom");
        }
        if number {
            ignore(ctx, "atomicNumber", "atom", "atom");
        }
        return Ok(false);
    }
    if symbol && number {
        ignore(ctx, "atomicNumber", "symbol", "symbol");
    }
    let no_element = |attr: &str, text: String| Error::AtAttr {
        attr: attr.into(),
        error: Box::new(Error::NoElement {
            tag: tag.into(),
            attr: attr.into(),
            text,
        }),
    };
    if symbol {
        if let Some(text) = ctx.written_attr_text("symbol")
            && crate::sym::chemistry::number_of_symbol(&text).is_nan()
        {
            return Err(no_element("symbol", text.trim().to_string()));
        }
    } else if number {
        if let Some(text) = ctx.written_attr_text("atomicNumber") {
            // Rounded as the plan rounds it (`Math.round`, ATTRIBUTES-1.1,
            // #5524): `1.5` is helium.
            let named = text
                .trim()
                .parse::<f64>()
                .is_ok_and(|n| (1.0..=118.0).contains(&crate::program::js_round(n)));
            if !named {
                return Err(no_element("atomicNumber", text.trim().to_string()));
            }
        }
    } else if !ctx.extends() {
        let atom = if tag == "ion" {
            ", an `atomicNumber` or an atom"
        } else {
            " or an `atomicNumber`"
        };
        return Err(Error::MissingAttribute {
            tag: tag.into(),
            attr: "symbol".into(),
            why: format!("it names no element without a `symbol`{atom}"),
        });
    }
    Ok(symbol)
}

/// Content of a `<{tag}>` it doesn't use (text in an atom, or beside an
/// ion's atom or a compound's ions): ignored, a warning at the tag
/// (#5525, DIAGNOSTICS-2.8), as the current core's invalid children.
pub(crate) fn warn_content_ignored(ctx: &mut PlanCtx<'_, '_>, tag: &str) {
    let children = "text".to_string();
    ctx.warn_with(
        "doenet-w0107",
        &format!(
            "Invalid children for `<{tag}>`: Found invalid children: {children}. It is ignored."
        ),
        &[
            ("componentType", tag.into()),
            ("children", children.clone()),
            ("rowOfTabular", "false".into()),
        ],
    );
}

/// The charge of what a child of a compound names, where the DoenetML
/// gives it: an atom or an ion written there, or named by a reference,
/// with a literal `symbol` or `atomicNumber` and, for an ion, a literal
/// `charge` or none (the element's common ion's, else 0). None where it
/// is decided otherwise.
pub(crate) fn static_charge(ctx: &mut PlanCtx<'_, '_>, piece: &ListPiece) -> Option<f64> {
    let p = match piece {
        ListPiece::Reference(p) | ListPiece::Element(p) => *p,
        ListPiece::Text(_) | ListPiece::Math(_) => return None,
    };
    let ty = ctx.reference_type(p).ok().flatten()?;
    if !ctx.ref_written_alone(p) {
        return None;
    }
    let number = match ctx.ref_attr_written(p, "symbol")? {
        Some(symbol) => crate::sym::chemistry::number_of_symbol(&symbol),
        None => ctx
            .ref_attr_written(p, "atomicNumber")??
            .trim()
            .parse()
            .ok()?,
    };
    let element = crate::sym::chemistry::element(number)?;
    let common = || {
        let c = element.charge_of_common_ion;
        if c.is_nan() { 0.0 } else { c }
    };
    match ty {
        ComponentType::Atom => Some(common()),
        ComponentType::Ion => match ctx.ref_attr_written(p, "charge")? {
            Some(charge) => charge.trim().parse().ok(),
            None => Some(common()),
        },
        _ => None,
    }
}

/// A label past the last of `rows` rows of a diagram, in `attr`
/// (`labels`, `prefillLabel`): it does nothing, a warning at the attribute
/// (orbitalDiagram.labels, #5531). With nothing written a diagram has one
/// row.
pub(crate) fn warn_labels_past_rows(
    ctx: &mut PlanCtx<'_, '_>,
    attr: &str,
    labels: Option<&str>,
    rows: usize,
) {
    let n = labels.map_or(0, |l| l.split_whitespace().count());
    if n > rows.max(1) {
        ctx.warn_at_attribute(
            attr,
            crate::diagnostics::IGNORED,
            &format!("`{attr}` names {n} rows, but the diagram has {}: a label past the last row does nothing.", rows.max(1)),
            &crate::diagnostics::past_the(attr, rows.max(1)),
        );
    }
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
