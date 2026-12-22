//! Values derived from a type's props where a reference reads them, no
//! port of the type's own (ADR 0127): a `<number>`'s `text`, `latex` and
//! `math`, and a graph's, image's or video's `shortDescription` where it
//! has no `<shortDescription>` child. A port, even one nothing reads, costs every element of its type
//! at the load; one of these costs only the reference that reads it.

use super::{ComponentType, MAX_PARTS, PropSel};
use crate::program::{OpSpec, SymKind};

/// A derived prop: of type `of`, named `name`, the operator `spec` over
/// the props `args`.
pub(crate) struct Derived {
    pub(crate) of: ComponentType,
    pub(crate) name: &'static str,
    pub(crate) spec: OpSpec,
    pub(crate) args: &'static [&'static str],
}

/// A number's display settings, after its value twice, as
/// `SymKind::MathText` reads them.
const NUMBER_SHOWN: &[&str] = &[
    "value",
    "value",
    "displayDigits",
    "displayDecimals",
    "displaySmallAsZero",
    "padZeros",
    "avoidScientificNotation",
    "displayBlanks",
];

/// The empty text.
const NOTHING_WRITTEN: OpSpec = OpSpec::Sym(SymKind::EmptyText);

/// Every derived prop.
pub(crate) const DERIVED: &[Derived] = &[
    Derived {
        of: ComponentType::Number,
        name: "text",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: false,
            number: true,
        }),
        args: NUMBER_SHOWN,
    },
    Derived {
        of: ComponentType::Number,
        name: "latex",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: true,
        }),
        args: NUMBER_SHOWN,
    },
    Derived {
        of: ComponentType::Number,
        name: "math",
        spec: OpSpec::Sym(SymKind::NumberAsMath),
        args: &["value"],
    },
    // No `<shortDescription>` child: the empty text (ADR 0075).
    Derived {
        of: ComponentType::Graph,
        name: "shortDescription",
        spec: NOTHING_WRITTEN,
        args: &[],
    },
    // No `<shortDescription>` child: the empty text (ADR 0075).
    Derived {
        of: ComponentType::Image,
        name: "shortDescription",
        spec: NOTHING_WRITTEN,
        args: &[],
    },
    // No `<shortDescription>` child: the empty text (ADR 0075).
    Derived {
        of: ComponentType::Video,
        name: "shortDescription",
        spec: NOTHING_WRITTEN,
        args: &[],
    },
];

impl ComponentType {
    /// The derived prop `name` of this type, as a selection.
    pub fn derived_sel(self, name: &str) -> Option<PropSel> {
        let (op, d) = DERIVED
            .iter()
            .enumerate()
            .find(|(_, d)| d.of == self && d.name == name)?;
        let mut idx = [0u8; MAX_PARTS];
        for (slot, arg) in idx.iter_mut().zip(d.args) {
            *slot = self.prop_index(arg)? as u8;
        }
        Some(PropSel::Derived {
            idx,
            len: d.args.len() as u8,
            op: op as u8,
        })
    }
}

/// What derived prop `op` holds: 2 a text, 1 a math, 0 a number.
pub(crate) fn holds(op: u8) -> u8 {
    match DERIVED[op as usize].spec {
        OpSpec::Sym(kind) if kind.makes_text() => 2,
        OpSpec::Sym(kind) if kind.makes_math() => 1,
        _ => 0,
    }
}
