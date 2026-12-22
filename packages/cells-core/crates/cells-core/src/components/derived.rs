//! Values derived from a type's props where a reference reads them, no
//! port of the type's own (ADR 0127): a `<number>`'s `text`, `latex` and
//! `math`, and the attributes some types echo as props (ADR 0124), a
//! `<point>`'s `maskLabel`, and a graph's, image's or video's
//! `shortDescription` where it has no `<shortDescription>` child. A port, even one nothing reads, costs every
//! element of its type at the load; one of these costs only the reference
//! that reads it.

use super::{ComponentType, MAX_PARTS, PropSel};
use crate::program::{OpSpec, SymKind};

/// A derived prop: of type `of`, named `name`, the operator `spec` over
/// the props `args`; or, with `echo`, the attribute of that name as the
/// element writes it (ADR 0124), with no operator and no args.
pub(crate) struct Derived {
    /// The type it is a prop of; none for a prop of every type (ADR 0133).
    pub(crate) of: Option<ComponentType>,
    pub(crate) name: &'static str,
    pub(crate) spec: OpSpec,
    pub(crate) args: &'static [&'static str],
    pub(crate) echo: Option<Echo>,
    /// Read up the tree from the component (ADR 0133), not from its own
    /// props alone.
    pub(crate) up: Option<Up>,
}

/// A derived prop read up the tree (ADR 0133).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Up {
    /// `hidden`: whether its own `hide` or an ancestor's holds
    /// (INHERITANCE-1.12, INHERITANCE-1.5).
    Hidden,
    /// `disabled` of a type with no `disabled` flag (ADR 0122): its
    /// nearest ancestor's flag, else false.
    Disabled,
}

/// An attribute echoed where a reference reads it (ADR 0124, 0127): what
/// the element writes, else what its extend's referent writes, else
/// `default`, read as `crate::components::define::echo` and `echo_choice`
/// read it for a table prop.
#[derive(Clone, Copy)]
pub(crate) struct Echo {
    /// Written as an author writes the attribute: `"false"`, `"0"`, a
    /// keyword.
    pub(crate) default: &'static str,
    /// The keywords a keyword attribute takes (`written=value`), the first
    /// its default.
    pub(crate) choices: Option<&'static [&'static str]>,
}

impl Echo {
    /// A flag: shows `true` or `false`.
    pub(crate) fn boolean(self) -> bool {
        self.choices.is_none() && matches!(self.default, "true" | "false")
    }
    /// A text: a keyword, or a default no number reads.
    pub(crate) fn text(self) -> bool {
        self.choices.is_some() || (!self.boolean() && self.default.parse::<f64>().is_err())
    }
}

/// The row of an echo of `of` named `name`.
const fn echo(of: ComponentType, name: &'static str, default: &'static str) -> Derived {
    Derived {
        of: Some(of),
        name,
        spec: OpSpec::Copy,
        args: &[],
        echo: Some(Echo {
            default,
            choices: None,
        }),
        up: None,
    }
}

/// The row of a keyword echo of `of` named `name`.
const fn echo_choice(
    of: ComponentType,
    name: &'static str,
    choices: &'static [&'static str],
) -> Derived {
    Derived {
        of: Some(of),
        name,
        spec: OpSpec::Copy,
        args: &[],
        echo: Some(Echo {
            default: super::define::choice_value(choices[0]),
            choices: Some(choices),
        }),
        up: None,
    }
}

/// Where a label sits from an anchor, as the current core spells it.
const POSITIONS: &[&str] = &[
    "center",
    "upperright=upperRight",
    "upperleft=upperLeft",
    "lowerright=lowerRight",
    "lowerleft=lowerLeft",
    "top",
    "bottom",
    "left",
    "right",
];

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
        of: Some(ComponentType::Number),
        name: "text",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: false,
            number: true,
        }),
        args: NUMBER_SHOWN,
        echo: None,
        up: None,
    },
    Derived {
        of: Some(ComponentType::Number),
        name: "latex",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: true,
        }),
        args: NUMBER_SHOWN,
        echo: None,
        up: None,
    },
    Derived {
        of: Some(ComponentType::Number),
        name: "math",
        spec: OpSpec::Sym(SymKind::NumberAsMath),
        args: &["value"],
        echo: None,
        up: None,
    },
    // A point's attributes read back (ADR 0124): six on every point, which
    // as table ports cost each point a fifth of its load.
    echo(ComponentType::Point, "labelIsName", "false"),
    echo(ComponentType::Point, "applyStyleToLabel", "false"),
    echo(ComponentType::Point, "maskLabel", "false"),
    echo(ComponentType::Point, "showCoordsWhenDragging", "true"),
    echo_choice(
        ComponentType::Point,
        "addControls",
        &[
            "both",
            "none",
            "xonly=xOnly",
            "yonly=yOnly",
            "true",
            "false",
        ],
    ),
    echo(ComponentType::Point, "controlOrder", "0"),
    echo(ComponentType::Number, "renderAsMath", "false"),
    echo_choice(ComponentType::Number, "positionFromAnchor", POSITIONS),
    // A math's size read as a matrix's (#2987): rows and columns of the
    // value it holds, a tuple a column, anything else 1 by 1.
    Derived {
        of: Some(ComponentType::Math),
        name: "numRows",
        spec: OpSpec::Sym(SymKind::MatrixSize {
            cols: false,
            remembers: false,
        }),
        args: &["expr"],
        echo: None,
        up: None,
    },
    Derived {
        of: Some(ComponentType::Math),
        name: "numColumns",
        spec: OpSpec::Sym(SymKind::MatrixSize {
            cols: true,
            remembers: false,
        }),
        args: &["expr"],
        echo: None,
        up: None,
    },
    echo_choice(ComponentType::Math, "positionFromAnchor", POSITIONS),
    // A math input's entries as a list: a tuple's or a vector's, a list
    // itself, anything else one item (#2996).
    Derived {
        of: Some(ComponentType::MathInput),
        name: "list",
        spec: OpSpec::Sym(SymKind::EntriesList),
        args: &["expr"],
        echo: None,
        up: None,
    },
    // A math input's value as a matrix, and its size (#2996).
    Derived {
        of: Some(ComponentType::MathInput),
        name: "matrix",
        spec: OpSpec::Sym(SymKind::AsMatrix),
        args: &["expr"],
        echo: None,
        up: None,
    },
    Derived {
        of: Some(ComponentType::MathInput),
        name: "matrixSize",
        spec: OpSpec::Sym(SymKind::MatrixSizeList),
        args: &["expr"],
        echo: None,
        up: None,
    },
    // A math input's size read as a matrix's, as a math's (#2996).
    Derived {
        of: Some(ComponentType::MathInput),
        name: "numRows",
        spec: OpSpec::Sym(SymKind::MatrixSize {
            cols: false,
            remembers: false,
        }),
        args: &["expr"],
        echo: None,
        up: None,
    },
    Derived {
        of: Some(ComponentType::MathInput),
        name: "numColumns",
        spec: OpSpec::Sym(SymKind::MatrixSize {
            cols: true,
            remembers: false,
        }),
        args: &["expr"],
        echo: None,
        up: None,
    },
    // No `<shortDescription>` child: the empty text (ADR 0075).
    Derived {
        of: Some(ComponentType::Graph),
        name: "shortDescription",
        spec: NOTHING_WRITTEN,
        args: &[],
        echo: None,
        up: None,
    },
    // No `<shortDescription>` child: the empty text (ADR 0075).
    Derived {
        of: Some(ComponentType::Image),
        name: "shortDescription",
        spec: NOTHING_WRITTEN,
        args: &[],
        echo: None,
        up: None,
    },
    // Whether it is a response, as written (ADR 0133): what an award
    // reads where it is written in one (ANSWERS), and read back on every
    // type, as the current core's `isResponse`.
    Derived {
        of: None,
        name: "isResponse",
        spec: OpSpec::Copy,
        args: &[],
        echo: Some(Echo {
            default: "false",
            choices: None,
        }),
        up: None,
    },
    // Whether it is hidden: its own `hide` or an ancestor's (ADR 0133).
    Derived {
        of: None,
        name: "hidden",
        // Where the reference reaches no element (a chosen one), its own
        // `hide` alone.
        spec: OpSpec::Truthy,
        args: &["hide"],
        echo: None,
        up: Some(Up::Hidden),
    },
    // `disabled` of a type with no flag of its own: its nearest
    // ancestor's (ADR 0133).
    Derived {
        of: None,
        name: "disabled",
        spec: OpSpec::Copy,
        args: &[],
        echo: None,
        up: Some(Up::Disabled),
    },
    // No `<shortDescription>` child: the empty text (ADR 0075).
    Derived {
        of: Some(ComponentType::Video),
        name: "shortDescription",
        spec: NOTHING_WRITTEN,
        args: &[],
        echo: None,
        up: None,
    },
];

impl Derived {
    /// Whether it is a prop of `ty`: of that type, or of every type but
    /// one whose table has a prop of its name.
    pub(crate) fn of_type(&self, ty: ComponentType) -> bool {
        match self.of {
            Some(of) => of == ty,
            None => ty.prop_index(self.name).is_none(),
        }
    }
}

/// Row `op`'s reading up the tree, if it reads one.
pub(crate) fn up_of(op: u8) -> Option<Up> {
    DERIVED[op as usize].up
}

/// The echo of row `op`, if it is one.
pub(crate) fn echo_of(op: u8) -> Option<Echo> {
    DERIVED[op as usize].echo
}

/// The rows that are echoes of `ty`, with their places.
pub(crate) fn echoes_of(ty: ComponentType) -> impl Iterator<Item = (u8, &'static Derived)> {
    DERIVED
        .iter()
        .enumerate()
        .filter(move |(_, d)| d.of_type(ty) && d.echo.is_some())
        .map(|(i, d)| (i as u8, d))
}

impl ComponentType {
    /// The derived prop `name` of this type, as a selection.
    pub fn derived_sel(self, name: &str) -> Option<PropSel> {
        let (op, d) = DERIVED
            .iter()
            .enumerate()
            .find(|(_, d)| d.of == Some(self) && d.name == name)
            .or_else(|| {
                DERIVED
                    .iter()
                    .enumerate()
                    .find(|(_, d)| d.of.is_none() && d.name == name)
            })?;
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
    if let Some(echo) = echo_of(op) {
        return if echo.text() { 2 } else { 0 };
    }
    match DERIVED[op as usize].spec {
        OpSpec::Sym(kind) if kind.makes_text() => 2,
        OpSpec::Sym(kind) if kind.makes_math() => 1,
        _ => 0,
    }
}
