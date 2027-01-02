//! `<ion>`: an element with a charge, as the current core's `Ion.js`.

use super::{chem, datum};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::sym::{Chem, Column, IonPart};

component! {
    /// `<ion symbol="Fe" charge="2"/>`, `<ion charge="-1">$Cl</ion>`: the
    /// element its atom child names (a reference to an `<atom>`, or one
    /// written in it), else its `symbol`, else its `atomicNumber`; and its
    /// `charge`, else the charge of the element's common ion, else 0 (a
    /// charge that is no number is 0). Drawn as `\text{Fe}^{2+}`; made
    /// into a text it is its name, `Iron (II)` (D69); in math it is its
    /// `math`, `Fe^(2+)`. Made from an atom (`<ion extend="$fe"/>`) it is
    /// the ion of the atom's element, its atomic number.
    tags: ["ion"],
    flags: [copyable, math_in_math],
    text: Text(text),
    extend_value: Attr(atomicNumber),
    props {
        atomicNumber: by_planner,
        charge: by_planner,
        symbol: computed(datum(Column::Symbol), [atomicNumber]) { text },
        name: computed(chem(Chem::Ion(IonPart::Name)), [atomicNumber, charge]) { text },
        group: computed(datum(Column::Group), [atomicNumber]),
        metalCategory: computed(datum(Column::MetalCategory), [atomicNumber]) { text },
        groupName: computed(datum(Column::GroupName), [atomicNumber]) { text },
        period: computed(datum(Column::Period), [atomicNumber]),
        math: computed(chem(Chem::Ion(IonPart::Math)), [atomicNumber, charge]) { expr_of: math },
        latex: computed(chem(Chem::Ion(IonPart::Latex)), [atomicNumber, charge]) { text, rendered },
        text: computed(chem(Chem::Ion(IonPart::Text)), [atomicNumber, charge]) { text },
    }
    attributes {
        symbol: Content,
        atomicNumber: Scalar,
        charge: Scalar,
    }
    children: List,
    planner: Plan(plan),
}

/// Its atomic number, from its first atom child, its `symbol` or its
/// `atomicNumber`; its charge, from its `charge` or the element's common
/// ion.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ComponentType::Ion);
    let mut child = None;
    let mut stray = false;
    let mut passed_over = Vec::new();
    for piece in &attrs.children {
        if matches!(piece, ListPiece::Text(_) | ListPiece::Math(_)) {
            stray = true;
            continue;
        }
        match super::chemical_child(ctx, piece)? {
            // The last atom names the element: one before it is passed
            // over, an info at it (ion.md, #5522).
            Some((ComponentType::Atom, number, _)) => {
                if let Some((earlier, _)) = child.replace((piece.clone(), number)) {
                    passed_over.push(earlier);
                }
            }
            _ => {
                return Err(Error::Unsupported(
                    "<ion> with children other than atoms".into(),
                ));
            }
        }
    }
    if stray {
        super::warn_content_ignored(ctx, "ion");
    }
    for piece in passed_over {
        let (ListPiece::Reference(p) | ListPiece::Element(p)) = piece else {
            continue;
        };
        if let Some((node, _)) = ctx.piece_written(p) {
            ctx.info_at_attribute_of(
                node,
                None,
                "cells-atom-passed-over",
                "This atom is passed over: an <ion> is of its last atom's element.",
                &[("componentType", "ion".into())],
            );
        }
    }
    let child = child.map(|(_, number)| number);
    let read_symbol = super::check_element(ctx, "ion", child.is_some())?;
    let by_symbol = match (&child, &attrs.symbol) {
        (None, Some(symbol)) if read_symbol => super::of_symbol(ctx, &mut wiring, symbol)?,
        _ => None,
    };
    let number: Option<Wire> = match (child, by_symbol, attrs.atomicNumber) {
        (Some(number), _, _) => Some(Source::Flow(Flow::Alias(number)).into()),
        (None, Some(number), _) => Some(number.into()),
        // Rounded, as an atom's (#5524).
        (None, None, Some(number)) => {
            let given =
                wiring.hidden_wire(Wire::scalar(number, GivenId::Attr(attr::atomicNumber, 0)));
            Some(Source::computed(OpSpec::Round, vec![given]).into())
        }
        (None, None, None) => None,
    };
    let at = Props::PORTS;
    // A charge written as text that is no number is an error at it, read
    // as not written: its box follows the ion (DIAGNOSTICS-2.8, #5521).
    let mut charge = attrs.charge;
    if let Some(text) = ctx.written_attr_text("charge")
        && !text.trim().is_empty()
        && text.trim().parse::<f64>().is_err()
    {
        let error = Error::BadValue {
            attr: "charge".into(),
            text: text.trim().to_string(),
        };
        ctx.error_at_attribute(
            "charge",
            "cells-bad-attribute-value",
            &format!("{error}, so the <ion>'s charge is its element's common one"),
            &[
                ("attribute", "charge".into()),
                ("value", text.trim().to_string()),
                ("wanted", "other".into()),
            ],
        );
        charge = None;
    }
    let charge = match charge {
        Some(charge) => {
            // A whole number, rounded as the current core rounds one
            // (`Math.round`, ATTRIBUTES-1.1, #5524).
            let given = wiring.hidden_wire(Wire::scalar(charge, GivenId::Attr(attr::charge, 0)));
            let whole = wiring.hidden(Source::computed(OpSpec::Round, vec![given]));
            Source::computed_k(OpSpec::NanTo, whole, 0.0).into()
        }
        None => Wire::own(super::common_charge(&mut wiring, at.atomicNumber)),
    };
    // A blank where what an input gives names no element, as an atom's (#5524).
    let number = match number {
        Some(number) => {
            let named = wiring.hidden_wire(number);
            Source::computed(datum(Column::AtomicNumber), vec![named]).into()
        }
        None => Wire::absent(),
    };
    wiring.set_planned(Planned {
        atomicNumber: number,
        charge,
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "ion.spec.rs"]
mod spec;
