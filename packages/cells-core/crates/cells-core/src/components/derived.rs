//! Values derived from a type's props where a reference reads them, no
//! port of the type's own (ADR 0127): a `<number>`'s `text`, `latex` and
//! `math`, and the attributes some types echo as props (ADR 0124), a
//! `<point>`'s `maskLabel`, and a graph's, image's or video's
//! `shortDescription` where it has no `<shortDescription>` child. A port, even one nothing reads, costs every
//! element of its type at the load; one of these costs only the reference
//! that reads it.

use super::{ComponentType, MAX_PARTS, PropSel};
use crate::program::{OpSpec, SymKind};
use crate::style::describe::{Kind as StyleKind, StyleProp};

/// A derived prop: of type `of`, named `name`, the operator `spec` over
/// the props `args`; or, with `echo`, the attribute of that name as the
/// element writes it (ADR 0124), with no operator and no args.
pub(crate) struct Derived {
    /// The types that have it; `EVERY_TYPE` for a prop of every type
    /// whose table has no prop of its name (ADR 0133).
    pub(crate) of: &'static [ComponentType],
    pub(crate) name: &'static str,
    pub(crate) spec: OpSpec,
    pub(crate) args: &'static [&'static str],
    pub(crate) echo: Option<Echo>,
    /// Read up the tree from the component (ADR 0133), not from its own
    /// props alone.
    pub(crate) up: Option<Up>,
}

/// The name of the row that reads `hide` as 1 or 0, which the planner
/// alone uses: no reference can name it.
pub(crate) const OWN_HIDE: &str = "own hide";

/// The `of` of a prop of every type (ADR 0133).
pub(crate) const EVERY_TYPE: &[ComponentType] = &[];

/// A derived prop read up the tree (ADR 0133).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Up {
    /// `hidden`: whether its own `hide` or an ancestor's holds
    /// (INHERITANCE-1.12, INHERITANCE-1.5).
    Hidden,
    /// `disabled` of a type with no `disabled` flag (ADR 0122): its
    /// nearest ancestor's flag, else false.
    Disabled,
    /// A style's text prop (ADR 0126, decision 2): the words of the style
    /// its `styleNumber` names in the table of its scope, with the style
    /// attributes it writes over it.
    Style(crate::style::describe::StyleProp),
    /// `doenetML`: the tag it is written as (PROPERTIES-2.3), which never
    /// changes.
    Written,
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
    /// An integer: what is written, rounded as `Math.round` rounds, 0
    /// where that is no number (`valueOnNaN="0"`, as the current core's
    /// `layer`).
    pub(crate) integer: bool,
    /// A list of words (`functionSymbols`): what is written as the
    /// current core shows its text list ([`words_shown`]).
    pub(crate) words: bool,
    /// Whether the attribute it names is written (`expandSpecified` of
    /// `expand`): `true` where it is, else the default, `false`.
    pub(crate) specified: Option<&'static str>,
    /// What the renderer alone draws by (`placeHolder`): the current core
    /// has no property of the name, or the type reads one of its own, so
    /// no reference reads the echo.
    pub(crate) drawn: bool,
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

/// The row of a shape of a math ([`MATH_SHAPED`]) named `name`.
const fn shape_row(
    of: &'static [ComponentType],
    name: &'static str,
    kind: SymKind,
    args: &'static [&'static str],
) -> Derived {
    Derived {
        of,
        name,
        spec: OpSpec::Sym(kind),
        args,
        echo: None,
        up: None,
    }
}

/// The containers whose display settings are those of what is in them
/// ([`passes_settings`]), but one that shows by them itself.
const PASSES_SETTINGS: &[ComponentType] = &[
    ComponentType::Choice,
    ComponentType::P,
    ComponentType::ShortDescription,
    ComponentType::Hint,
    ComponentType::Setup,
    ComponentType::Parts,
    ComponentType::LooseOption,
    ComponentType::StickyGroup,
    ComponentType::ConditionalContent,
    ComponentType::Case,
    ComponentType::Select,
    ComponentType::Group,
    ComponentType::Section,
    ComponentType::Title,
    ComponentType::Ref,
    ComponentType::List,
    ComponentType::ListItem,
    ComponentType::InlineMath,
    ComponentType::DisplayMath,
    ComponentType::MathRow,
    ComponentType::Aside,
    ComponentType::SideBySide,
    ComponentType::Stack,
    ComponentType::Tabular,
    ComponentType::Spreadsheet,
    ComponentType::SpreadsheetGrid,
    ComponentType::SpreadsheetRow,
    ComponentType::Row,
    ComponentType::Cell,
    ComponentType::Legend,
    ComponentType::TriggerSet,
    ComponentType::RepeatFor,
    ComponentType::Em,
    ComponentType::Alert,
    ComponentType::Term,
    ComponentType::Q,
    ComponentType::Sq,
    ComponentType::C,
    ComponentType::Attr,
    ComponentType::Span,
    ComponentType::Tag,
    ComponentType::Tagc,
    ComponentType::Tage,
    ComponentType::Div,
    ComponentType::Pre,
    ComponentType::BlockQuote,
    ComponentType::Ol,
    ComponentType::Proof,
    ComponentType::Solution,
    ComponentType::Introduction,
    ComponentType::Conclusion,
    ComponentType::Statement,
    ComponentType::Figure,
    ComponentType::Caption,
    ComponentType::Footnote,
    ComponentType::PostponeRenderContainer,
    ComponentType::Table,
    ComponentType::SbsGroup,
    ComponentType::Latex,
    ComponentType::Pretext,
    ComponentType::Article,
    ComponentType::Book,
    ComponentType::AxisLabel,
    ComponentType::AddedChildren,
    ComponentType::MatrixInputRow,
    ComponentType::BoundMatrixInputRow,
    ComponentType::Page,
    ComponentType::Cascade,
    ComponentType::CascadeMessage,
    ComponentType::OverValueTextList,
    ComponentType::OverValueBooleanList,
    ComponentType::PointListEntry,
    ComponentType::Label,
    ComponentType::PolylineOverIterations,
    ComponentType::PolygonOverIterations,
    ComponentType::StyleDefinitions,
    ComponentType::Col,
    ComponentType::RepeatForTypedSequence,
    ComponentType::NumberedEquation,
    ComponentType::NumberedDisplayMath,
    ComponentType::Delete,
    ComponentType::Insert,
    ComponentType::GivenAnswer,
    ComponentType::Description,
    ComponentType::Annotations,
    ComponentType::Annotation,
    ComponentType::CellBlock,
    ComponentType::Lorem,
    ComponentType::Parsons,
    ComponentType::Block,
    ComponentType::AnyOrder,
    ComponentType::Matching,
    ComponentType::Premise,
    ComponentType::MatchResponse,
    ComponentType::Match,
    ComponentType::CardSort,
    ComponentType::Card,
    ComponentType::Pile,
    ComponentType::Pretzel,
    ComponentType::PretzelArranger,
    ComponentType::PretzelProblem,
    ComponentType::Split,
    ComponentType::TextPieces,
    ComponentType::Iterates,
    ComponentType::Paginator,
    ComponentType::ModuleAttributes,
];

/// A number held as a math, then the number (a number-valued operator's
/// `asMath` and `value`).
const NUMBER_SHAPE_ARGS: &[&str] = &["asMath", "value"];

/// Those of its `isNumber` and `isNumeric`: it has no text as written, so
/// its expression again.
const NUMBER_SHAPE_TEST_ARGS: &[&str] = &["asMath", "value", "asMath"];

/// A math, then its number where it is lowered to one.
const SHAPE_ARGS: &[&str] = &["expr", "value"];

/// What holds one math whose shape a reference reads: a `<math>`, a math
/// input and the operators over math.
const MATH_SHAPED: &[ComponentType] = &[
    // A configuration of electrons, a math (#2866).
    ComponentType::ElectronConfiguration,
    // The sets, a math each (#2866): an interval, a subset of the reals,
    // a periodic set, as the current core's (`MathComponent`).
    ComponentType::Interval,
    ComponentType::SubsetOfReals,
    ComponentType::PeriodicSet,
    ComponentType::MathInput,
    ComponentType::Math,
    // A math's kin that hold one too, a point's coordinates and an
    // equation's right-hand side, as the current core's (#2866).
    ComponentType::Coords,
    ComponentType::RightHandSide,
    ComponentType::Abs,
    ComponentType::Ceil,
    ComponentType::ConvertSetToList,
    ComponentType::Count,
    ComponentType::ExtractMath,
    // An evaluation, a math (#2866).
    ComponentType::Evaluate,
    ComponentType::Floor,
    ComponentType::Gcd,
    ComponentType::Lcm,
    ComponentType::Max,
    ComponentType::Mean,
    ComponentType::Median,
    ComponentType::Min,
    ComponentType::Mod,
    ComponentType::Product,
    ComponentType::Round,
    ComponentType::SetSmallToZero,
    ComponentType::Sign,
    ComponentType::StandardDeviation,
    ComponentType::Sum,
    ComponentType::Variance,
];

/// What has a matrix's rows and columns (`rows`, `columns`) of its own
/// expression: a `<matrix>` and a matrix input.
const MATRIX_LINED: &[ComponentType] = &[
    ComponentType::Matrix,
    ComponentType::MatrixInput,
    ComponentType::BoundMatrixInput,
];

/// What a reference reads as a vector (`vector`): what holds one math
/// whose shape a reference reads, a math's kin that hold one too (a
/// point's coordinates, an equation's right-hand side), and a matrix,
/// one row or column of which is a vector (#2866).
const VECTOR_SHAPED: &[ComponentType] = &{
    let mut out = [ComponentType::Math; MATH_SHAPED.len() + 1];
    let mut i = 0;
    while i < MATH_SHAPED.len() {
        out[i] = MATH_SHAPED[i];
        i += 1;
    }
    out[i] = ComponentType::Matrix;
    out
};

/// What holds a boolean shown as `true` or `false`: a boolean input and
/// the operators that test.
const BOOLEAN_VALUED: &[ComponentType] = &[
    ComponentType::BooleanInput,
    ComponentType::And,
    ComponentType::Iff,
    ComponentType::Implies,
    ComponentType::IsBetween,
    ComponentType::IsBlank,
    ComponentType::IsInteger,
    ComponentType::IsNumber,
    ComponentType::Not,
    ComponentType::Or,
    ComponentType::Xor,
];

/// The operators whose value is a text.
const TEXT_VALUED: &[ComponentType] = &[
    ComponentType::ExtractMathOperator,
    ComponentType::Pluralize,
    ComponentType::IntComma,
];

/// What holds a text a reference reads in pieces (`characters`, `words`,
/// `list`): a `<text>`, a text input, the text operators and a `<latex>`,
/// as the current core's `Text` and its kin (#2988, #2866).
pub(crate) const TEXT_PIECED: &[ComponentType] = &[
    ComponentType::Text,
    ComponentType::TextInput,
    ComponentType::ExtractMathOperator,
    ComponentType::Pluralize,
    ComponentType::Latex,
    ComponentType::IntComma,
];

/// What has a depth a `level` may set.
const LEVELED: &[ComponentType] = &[
    ComponentType::Ol,
    ComponentType::List,
    ComponentType::Section,
    ComponentType::Aside,
    ComponentType::Proof,
];

/// The lists of items a renderer marks.
const LISTS: &[ComponentType] = &[ComponentType::Ol, ComponentType::List];

/// What gives feedbacks (`$ans.feedbacks`, #2991, #2993).
pub(crate) const FEEDBACK_GIVERS: &[ComponentType] = &[
    ComponentType::Answer,
    ComponentType::Award,
    ComponentType::Choice,
    ComponentType::ChoiceInput,
    ComponentType::MathChoiceInput,
];

/// The row an index on `feedbacks` reads (`$ans.feedbacks[2]`,
/// PROPERTIES-1.5): no name an author can write.
pub(crate) const FEEDBACK_ENTRIES: &str = "_feedbacks[]";

/// Whether the prop `name` is a feedback or several, which a reference
/// shows each in its box: an award's or an answer's `feedback`, the
/// `feedbacks` of an answer, an award, a choice or a choice input, or one
/// of those (`$a.feedbacks[1]`). A `feedbackText` is a text.
pub(crate) fn is_feedback_prop(name: &str) -> bool {
    ["feedback", "feedbacks", FEEDBACK_ENTRIES].contains(&name)
}

/// The row of a text's piece prop `name` (#2988): its text, one cell.
const fn pieces_row(name: &'static str) -> Derived {
    Derived {
        of: TEXT_PIECED,
        name,
        spec: OpSpec::Sym(SymKind::Join {
            n: 1,
            kinds: 0,
            booleans: false,
            writes: false,
        }),
        args: &["value"],
        echo: None,
        up: None,
    }
}

/// The row of an echo of `of` named `name`.
const fn echo(of: &'static [ComponentType], name: &'static str, default: &'static str) -> Derived {
    Derived {
        of,
        name,
        spec: OpSpec::Copy,
        args: &[],
        echo: Some(Echo {
            default,
            choices: None,
            integer: false,
            words: false,
            specified: None,
            drawn: false,
        }),
        up: None,
    }
}

/// The row of an integer echo ([`Echo::integer`]) of `of` named `name`.
const fn echo_integer(
    of: &'static [ComponentType],
    name: &'static str,
    default: &'static str,
) -> Derived {
    let mut row = echo(of, name, default);
    if let Some(echo) = row.echo.as_mut() {
        echo.integer = true;
    }
    row
}

/// A list of words as the current core's text list shows it (ADR 0041,
/// decision 9): split at commas when there are any, each trimmed, else at
/// spaces; joined with `, `.
pub(crate) fn words_shown(text: &str) -> String {
    let words: Vec<&str> = if text.contains(',') {
        text.split(',').map(str::trim).collect()
    } else {
        text.split_whitespace().collect()
    };
    words.join(", ")
}

/// The row of a word-list echo ([`Echo::words`]) of `of` named `name`.
const fn echo_words(
    of: &'static [ComponentType],
    name: &'static str,
    default: &'static str,
) -> Derived {
    let mut row = echo(of, name, default);
    if let Some(echo) = row.echo.as_mut() {
        echo.words = true;
    }
    row
}

/// The row of whether `of` writes attribute `attribute`
/// ([`Echo::specified`]), named `name`.
const fn echo_specified(
    of: &'static [ComponentType],
    name: &'static str,
    attribute: &'static str,
) -> Derived {
    let mut row = echo(of, name, "false");
    if let Some(echo) = row.echo.as_mut() {
        echo.specified = Some(attribute);
    }
    row
}

/// The row of what the renderer of `of` alone draws by ([`Echo::drawn`]).
const fn drawn(mut row: Derived) -> Derived {
    if let Some(echo) = row.echo.as_mut() {
        echo.drawn = true;
    }
    row
}

/// The row of a keyword echo of `of` named `name`.
const fn echo_choice(
    of: &'static [ComponentType],
    name: &'static str,
    choices: &'static [&'static str],
) -> Derived {
    Derived {
        of,
        name,
        spec: OpSpec::Copy,
        args: &[],
        echo: Some(Echo {
            default: super::define::choice_value(choices[0]),
            choices: Some(choices),
            integer: false,
            words: false,
            specified: None,
            drawn: false,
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
pub(crate) const NUMBER_SHOWN: &[&str] = &[
    "value",
    "value",
    "displayDigits",
    "displayDecimals",
    "displaySmallAsZero",
    "padZeros",
    "avoidScientificNotation",
    "displayBlanks",
];

/// The functions of one variable a formula makes, simplified `full` by
/// default.
const FORMULA_FUNCTIONS: &[ComponentType] = &[
    ComponentType::Function,
    ComponentType::Derivative,
    ComponentType::PiecewiseFunction,
];

/// The function operators over a function (`<clampFunction>`,
/// `<wrapFunctionPeriodic>`), functions too.
const FUNCTION_OPERATORS: &[ComponentType] = &[
    ComponentType::ClampFunction,
    ComponentType::WrapFunctionPeriodic,
];

/// The functions with extrema: the formula functions and the function
/// operators.
const EXTREMA_FUNCTIONS: &[ComponentType] = &[
    ComponentType::Function,
    ComponentType::Derivative,
    ComponentType::PiecewiseFunction,
    ComponentType::ClampFunction,
    ComponentType::WrapFunctionPeriodic,
];

/// A function's `simplify` levels, `full` first: its default, and what a
/// value it does not know is (`curve::post_code`).
pub(crate) const FUNCTION_SIMPLIFY: &[&str] = &[
    "full",
    "none",
    "numbers",
    "numberspreserveorder=numbersPreserveOrder",
    "normalizeorder=normalizeOrder",
    "true=full",
    "false=none",
    "=full",
];

/// A function's formula and display settings, as `SymKind::MathText`
/// reads them: no value but its formula.
const FORMULA_SHOWN: &[&str] = &[
    "expr",
    "expr",
    "displayDigits",
    "displayDecimals",
    "displaySmallAsZero",
    "padZeros",
    "avoidScientificNotation",
    "displayBlanks",
];

/// A math's value and display settings, as `SymKind::MathText` reads them.
pub(crate) const MATH_SHOWN: &[&str] = &[
    "expr",
    "value",
    "displayDigits",
    "displayDecimals",
    "displaySmallAsZero",
    "padZeros",
    "avoidScientificNotation",
    "displayBlanks",
];

/// The operators over math with display settings of their own, whose
/// text, LaTeX, number and the rest the current core gives as a `<math>`'s
/// (`MathBaseOperator`), each made only where a reference reads it.
const MATH_VALUED_OPERATORS: &[ComponentType] = &[
    // A configuration of electrons and a matrix, a math each (#2866).
    ComponentType::ElectronConfiguration,
    ComponentType::Matrix,
    // The sets, a math each (#2866): an interval, a subset of the reals,
    // a periodic set, as the current core's (`MathComponent`).
    ComponentType::Interval,
    ComponentType::SubsetOfReals,
    ComponentType::PeriodicSet,
    ComponentType::Abs,
    ComponentType::Ceil,
    ComponentType::ConvertSetToList,
    ComponentType::Count,
    ComponentType::ExtractMath,
    // An evaluation, a math (#2866).
    ComponentType::Evaluate,
    ComponentType::Floor,
    ComponentType::Gcd,
    ComponentType::Lcm,
    ComponentType::Max,
    ComponentType::Mean,
    ComponentType::Median,
    ComponentType::Min,
    ComponentType::Mod,
    ComponentType::Product,
    ComponentType::Round,
    ComponentType::SetSmallToZero,
    ComponentType::Sign,
    ComponentType::StandardDeviation,
    ComponentType::Sum,
    ComponentType::Variance,
];

/// Those whose text and LaTeX show by the defaults a `<math>` shows by: not
/// a `<round>`, which shows 14 digits by default (`MathText::rounded`).
const MATH_SHOWN_OPERATORS: &[ComponentType] = &[
    // A matrix (#2866).
    ComponentType::Matrix,
    // The sets, a math each (#2866): an interval, a subset of the reals,
    // a periodic set, as the current core's (`MathComponent`).
    ComponentType::Interval,
    ComponentType::SubsetOfReals,
    ComponentType::PeriodicSet,
    ComponentType::Abs,
    ComponentType::Ceil,
    ComponentType::ConvertSetToList,
    ComponentType::Count,
    ComponentType::ExtractMath,
    // An evaluation, a math (#2866).
    ComponentType::Evaluate,
    ComponentType::Floor,
    ComponentType::Gcd,
    ComponentType::Lcm,
    ComponentType::Max,
    ComponentType::Mean,
    ComponentType::Median,
    ComponentType::Min,
    ComponentType::Mod,
    ComponentType::Product,
    ComponentType::SetSmallToZero,
    ComponentType::Sign,
    ComponentType::StandardDeviation,
    ComponentType::Sum,
    ComponentType::Variance,
];

/// A number's value and display settings, as `SymKind::MathText` reads
/// them, where it has no `displayBlanks`: its value is never blank.
pub(crate) const NUMBER_SHOWN_NEVER_BLANK: &[&str] = &[
    "value",
    "value",
    "displayDigits",
    "displayDecimals",
    "displaySmallAsZero",
    "padZeros",
    "avoidScientificNotation",
];

/// The positions among operands, a math each in the current core
/// (`ListIndexBaseOperator`), whose value is never blank (0 with none).
const POSITION_OPERATORS: &[ComponentType] = &[ComponentType::ArgMax, ComponentType::ArgMin];

/// The operators whose value is a number that the current core holds as a
/// math (`MathComponent`): one entry, one row and one column (#2866).
const NUMBER_SHAPED: &[ComponentType] = &[
    ComponentType::ArgMax,
    ComponentType::ArgMin,
    ComponentType::ClampNumber,
    ComponentType::WrapNumberPeriodic,
];

/// The operators over numbers with display settings of their own.
const NUMBER_VALUED_OPERATORS: &[ComponentType] = &[
    ComponentType::ClampNumber,
    ComponentType::WrapNumberPeriodic,
];

/// The inputs that take a `<shortDescription>`, whose `shortDescription`
/// a reference reads.
const SHORT_DESCRIBED_INPUTS: &[ComponentType] = &[
    ComponentType::MathInput,
    ComponentType::TextInput,
    ComponentType::BooleanInput,
    ComponentType::ChoiceInput,
    ComponentType::MathChoiceInput,
    ComponentType::MatrixInput,
    ComponentType::FractionInput,
    ComponentType::Parsons,
    ComponentType::Matching,
    ComponentType::CardSort,
];

/// Whether `ty` is an input whose `shortDescription` with no
/// `<shortDescription>` child is the derived empty text.
pub(crate) fn input_short_description(ty: ComponentType) -> bool {
    SHORT_DESCRIBED_INPUTS.contains(&ty)
}

/// The empty text.
const NOTHING_WRITTEN: OpSpec = OpSpec::Sym(SymKind::EmptyText);

/// The operators over math (`MathOperators.js`), whose math-parsing and display attributes the current core echoes as props.
const MATH_OPERATORS: &[ComponentType] = &[
    ComponentType::Abs,
    ComponentType::ArgMax,
    ComponentType::ArgMin,
    ComponentType::Ceil,
    ComponentType::Count,
    ComponentType::Floor,
    ComponentType::Gcd,
    ComponentType::Lcm,
    ComponentType::Max,
    ComponentType::Mean,
    ComponentType::Median,
    ComponentType::Min,
    ComponentType::Mod,
    ComponentType::Product,
    ComponentType::Sign,
    ComponentType::StandardDeviation,
    ComponentType::Sum,
    ComponentType::Variance,
];
/// The operators over several operands, which take `forceSymbolic` and `forceNumeric`.
const FOLDS: &[ComponentType] = &[
    ComponentType::Count,
    ComponentType::Gcd,
    ComponentType::Lcm,
    ComponentType::Max,
    ComponentType::Mean,
    ComponentType::Median,
    ComponentType::Min,
    ComponentType::Mod,
    ComponentType::Product,
    ComponentType::StandardDeviation,
    ComponentType::Sum,
    ComponentType::Variance,
];
/// The boolean operators, with the comparison settings of a `<boolean>`.
const BOOLEAN_OPERATORS: &[ComponentType] = &[
    ComponentType::And,
    ComponentType::Iff,
    ComponentType::Implies,
    ComponentType::Or,
    ComponentType::Xor,
];
/// The function types, with a function's graph settings.
const FUNCTIONS: &[ComponentType] = &[
    ComponentType::ClampFunction,
    ComponentType::Derivative,
    ComponentType::Function,
    ComponentType::WrapFunctionPeriodic,
];

/// Every derived prop.
/// The graphical objects (`GraphicalComponent.js`), whose `layer` is an
/// integer, 0 where it is no number.
/// The graphical objects whose number display settings the current core
/// reads from the attribute, its extend's or a default, never a child's
/// (`returnNumberDisplayStateVariableDefinitions()`): a point, a graph,
/// the curves and lines and the polygons, and what extends them.
const GRAPHICAL_NUMBER_SHOWN: &[ComponentType] = &[
    ComponentType::Angle,
    ComponentType::BestFitLine,
    ComponentType::Circle,
    ComponentType::CobwebPolyline,
    ComponentType::Curve,
    ComponentType::CurveThroughLive,
    ComponentType::Endpoint,
    ComponentType::EquilibriumCurve,
    ComponentType::EquilibriumLine,
    ComponentType::EquilibriumPoint,
    ComponentType::Graph,
    ComponentType::Line,
    ComponentType::LineSegment,
    ComponentType::Parabola,
    ComponentType::Point,
    ComponentType::Polygon,
    ComponentType::Polyline,
    ComponentType::Ray,
    ComponentType::Rectangle,
    ComponentType::RegularPolygon,
    ComponentType::Triangle,
    ComponentType::Vector,
];

const LAYERED_GRAPHICAL: &[ComponentType] = &[
    ComponentType::Angle,
    ComponentType::BestFitLine,
    ComponentType::Circle,
    ComponentType::CobwebPolyline,
    ComponentType::Curve,
    ComponentType::CurveThroughLive,
    ComponentType::Endpoint,
    ComponentType::EquilibriumCurve,
    ComponentType::EquilibriumLine,
    ComponentType::EquilibriumPoint,
    ComponentType::Line,
    ComponentType::LineSegment,
    ComponentType::Parabola,
    ComponentType::Pegboard,
    ComponentType::Point,
    ComponentType::Polygon,
    ComponentType::PolygonOverIterations,
    ComponentType::Polyline,
    ComponentType::PolylineOverIterations,
    ComponentType::Ray,
    ComponentType::Rectangle,
    ComponentType::RegionBetweenCurveXAxis,
    ComponentType::RegionBetweenCurves,
    ComponentType::RegionHalfPlane,
    ComponentType::RegularPolygon,
    ComponentType::SlopeField,
    ComponentType::StickyGroup,
    ComponentType::Triangle,
    ComponentType::Vector,
    ComponentType::VectorField,
];
/// The math, number and text values, labels and images and functions that
/// a graph may show, whose `layer` is a number.
/// What a graph draws at its anchor with no flag of its own for a drag:
/// each type with an anchor and no `draggable` of its own (a test
/// checks it), whose `draggable` the view reads as written.
pub(crate) const ANCHORED: &[ComponentType] = &[
    ComponentType::Number,
    ComponentType::Math,
    // A numeric operator's result, number-like (#4176).
    ComponentType::MathValue,
    ComponentType::ElectronConfiguration,
    ComponentType::Evaluate,
    ComponentType::Text,
    // An input placed at an anchor in a graph (#4153).
    ComponentType::MathInput,
    ComponentType::TextInput,
    ComponentType::BooleanInput,
    // A button placed at an anchor in a graph (#4110).
    ComponentType::UpdateValue,
    ComponentType::CallAction,
    ComponentType::TriggerSet,
    ComponentType::InlineMath,
    ComponentType::DisplayMath,
    ComponentType::MathRow,
    ComponentType::AxisLabel,
    ComponentType::ClampNumber,
    ComponentType::Abs,
    ComponentType::Sign,
    ComponentType::Floor,
    ComponentType::Ceil,
    ComponentType::Round,
    ComponentType::SetSmallToZero,
    ComponentType::WrapNumberPeriodic,
    ComponentType::Sum,
    ComponentType::Product,
    ComponentType::Mean,
    ComponentType::Median,
    ComponentType::Min,
    ComponentType::Max,
    ComponentType::Mod,
    ComponentType::Gcd,
    ComponentType::Lcm,
    ComponentType::Count,
    ComponentType::Variance,
    ComponentType::StandardDeviation,
    ComponentType::Integer,
    ComponentType::IntComma,
    ComponentType::Pluralize,
    ComponentType::Latex,
    ComponentType::ArgMin,
    ComponentType::ArgMax,
    ComponentType::IndexOf,
    ComponentType::SearchSorted,
    ComponentType::Interval,
    ComponentType::SubsetOfReals,
    ComponentType::Matrix,
    ComponentType::Label,
    ComponentType::Image,
    ComponentType::Coords,
    ComponentType::ExtractMath,
    ComponentType::ExtractMathOperator,
    ComponentType::NumberedEquation,
    ComponentType::NumberedDisplayMath,
    ComponentType::DisplayDoenetML,
    ComponentType::ConvertSetToList,
    ComponentType::Substitute,
    ComponentType::SubstituteText,
    ComponentType::RightHandSide,
    ComponentType::PeriodicSet,
];

const LAYERED_VALUES: &[ComponentType] = &[
    ComponentType::Abs,
    ComponentType::ArgMax,
    ComponentType::ArgMin,
    ComponentType::Ceil,
    ComponentType::ClampFunction,
    ComponentType::ClampNumber,
    ComponentType::ConvertSetToList,
    ComponentType::Coords,
    ComponentType::Count,
    ComponentType::Derivative,
    ComponentType::ElectronConfiguration,
    ComponentType::Evaluate,
    ComponentType::ExtractMath,
    ComponentType::ExtractMathOperator,
    ComponentType::Floor,
    ComponentType::Function,
    ComponentType::Gcd,
    ComponentType::Image,
    ComponentType::IntComma,
    ComponentType::Integer,
    ComponentType::Interval,
    ComponentType::Label,
    ComponentType::Latex,
    ComponentType::Lcm,
    ComponentType::InlineMath,
    ComponentType::Math,
    ComponentType::Matrix,
    ComponentType::Max,
    ComponentType::DisplayMath,
    ComponentType::NumberedDisplayMath,
    ComponentType::Mean,
    ComponentType::Median,
    ComponentType::NumberedEquation,
    ComponentType::Min,
    ComponentType::Mod,
    ComponentType::MathRow,
    ComponentType::Number,
    ComponentType::PeriodicSet,
    ComponentType::PiecewiseFunction,
    ComponentType::Pluralize,
    ComponentType::Product,
    ComponentType::RightHandSide,
    ComponentType::Round,
    ComponentType::SetSmallToZero,
    ComponentType::Sign,
    ComponentType::StandardDeviation,
    ComponentType::SubsetOfReals,
    ComponentType::Sum,
    ComponentType::Text,
    ComponentType::Variance,
    ComponentType::WrapFunctionPeriodic,
    ComponentType::WrapNumberPeriodic,
    ComponentType::AxisLabel,
];

pub(crate) const DERIVED: &[Derived] = &[
    Derived {
        of: &[ComponentType::Number],
        name: "text",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: false,
            number: true,
            rounded: false,
            plain: false,
        }),
        args: NUMBER_SHOWN,
        echo: None,
        up: None,
    },
    Derived {
        of: &[ComponentType::Number],
        name: "latex",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: true,
            rounded: false,
            plain: false,
        }),
        args: NUMBER_SHOWN,
        echo: None,
        up: None,
    },
    Derived {
        of: &[ComponentType::Number],
        name: "math",
        spec: OpSpec::Sym(SymKind::NumberAsMath {
            writes: false,
            symbolic: false,
        }),
        args: &["value"],
        echo: None,
        up: None,
    },
    // An `<integer>`'s, as a `<number>`'s: no `displayBlanks`, its value
    // never blank.
    Derived {
        of: &[ComponentType::Integer],
        name: "text",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: false,
            number: true,
            rounded: false,
            plain: false,
        }),
        args: NUMBER_SHOWN_NEVER_BLANK,
        echo: None,
        up: None,
    },
    Derived {
        of: &[ComponentType::Integer],
        name: "latex",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: true,
            rounded: false,
            plain: false,
        }),
        args: NUMBER_SHOWN_NEVER_BLANK,
        echo: None,
        up: None,
    },
    Derived {
        of: &[ComponentType::Integer],
        name: "math",
        spec: OpSpec::Sym(SymKind::NumberAsMath {
            writes: false,
            symbolic: false,
        }),
        args: &["value"],
        echo: None,
        up: None,
    },
    // A `<selectFromSequence>` that picks one stands for what it shows, a
    // number: its text, LaTeX and math are that number's (CHOICES-1.8,
    // #5224). One of several picks has none (a collection's).
    Derived {
        of: &[ComponentType::SelectFromSequence],
        name: "text",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: false,
            number: true,
            rounded: false,
            plain: false,
        }),
        args: NUMBER_SHOWN_NEVER_BLANK,
        echo: None,
        up: None,
    },
    Derived {
        of: &[ComponentType::SelectFromSequence],
        name: "latex",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: true,
            rounded: false,
            plain: false,
        }),
        args: NUMBER_SHOWN_NEVER_BLANK,
        echo: None,
        up: None,
    },
    Derived {
        of: &[ComponentType::SelectFromSequence],
        name: "math",
        spec: OpSpec::Sym(SymKind::NumberAsMath {
            writes: false,
            symbolic: false,
        }),
        args: &["value"],
        echo: None,
        up: None,
    },
    // An operator's value shown as a `<math>`'s (or a `<number>`'s) is,
    // and a math one's number, whether it is one, and its entries' count.
    Derived {
        of: MATH_SHOWN_OPERATORS,
        name: "text",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: false,
            number: false,
            rounded: false,
            plain: false,
        }),
        args: MATH_SHOWN,
        echo: None,
        up: None,
    },
    Derived {
        of: MATH_SHOWN_OPERATORS,
        name: "latex",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: false,
            rounded: false,
            plain: false,
        }),
        args: MATH_SHOWN,
        echo: None,
        up: None,
    },
    // A function's formula as text and LaTeX, shown as a `<math>`'s; a
    // piecewise function's LaTeX, its cases (the current core's text of
    // one is blank).
    Derived {
        of: &[ComponentType::Function, ComponentType::Derivative],
        name: "text",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: false,
            number: false,
            rounded: false,
            plain: false,
        }),
        args: FORMULA_SHOWN,
        echo: None,
        up: None,
    },
    Derived {
        of: FORMULA_FUNCTIONS,
        name: "latex",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: false,
            rounded: false,
            plain: false,
        }),
        args: FORMULA_SHOWN,
        echo: None,
        up: None,
    },
    // A function's minima's, maxima's and extrema's locations and values,
    // each a list, as the current core's.
    shape_row(
        EXTREMA_FUNCTIONS,
        "minimumLocations",
        SymKind::Column { k: 1 },
        &["minima"],
    ),
    shape_row(
        EXTREMA_FUNCTIONS,
        "minimumValues",
        SymKind::Column { k: 2 },
        &["minima"],
    ),
    shape_row(
        EXTREMA_FUNCTIONS,
        "maximumLocations",
        SymKind::Column { k: 1 },
        &["maxima"],
    ),
    shape_row(
        EXTREMA_FUNCTIONS,
        "maximumValues",
        SymKind::Column { k: 2 },
        &["maxima"],
    ),
    shape_row(
        EXTREMA_FUNCTIONS,
        "extremumLocations",
        SymKind::Column { k: 1 },
        &["extrema"],
    ),
    shape_row(
        EXTREMA_FUNCTIONS,
        "extremumValues",
        SymKind::Column { k: 2 },
        &["extrema"],
    ),
    // A numbered equation's and a row's LaTeX read as math, as `<m>`'s.
    // (`<me>`'s stays a gap: it shares its type with `<md>`, which has
    // none in the current core.)
    shape_row(
        &[ComponentType::NumberedEquation, ComponentType::MathRow],
        "math",
        SymKind::LatexAsMath,
        &["latex"],
    ),
    // An electron configuration is ordered, as the current core's.
    echo(
        &[ComponentType::ElectronConfiguration],
        "unordered",
        "false",
    ),
    // A character's text: itself, as the current core's.
    echo(&[ComponentType::Ndash], "text", "–"),
    echo(&[ComponentType::Mdash], "text", "—"),
    echo(&[ComponentType::Nbsp], "text", "\u{a0}"),
    echo(&[ComponentType::Ellipsis], "text", "…"),
    echo(&[ComponentType::Lq], "text", "“"),
    echo(&[ComponentType::Rq], "text", "”"),
    echo(&[ComponentType::Lsq], "text", "‘"),
    echo(&[ComponentType::Rsq], "text", "’"),
    // A function operator's variable as a list and its domain, as a
    // `<function>`'s. Its formula shows nothing in the current core (a
    // function operator is evaluated numerically there), so its `text`
    // and `latex` stay gaps.
    shape_row(
        FUNCTION_OPERATORS,
        "variables",
        SymKind::EntriesList,
        &["variable"],
    ),
    shape_row(
        FUNCTION_OPERATORS,
        "domain",
        SymKind::Domains { n: 1 },
        &[
            "domainMin",
            "domainMax",
            "domainMinClosed",
            "domainMaxClosed",
        ],
    ),
    // A `<round>`'s, which shows 14 digits where no setting says.
    Derived {
        of: &[ComponentType::Round],
        name: "text",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: false,
            number: false,
            rounded: true,
            plain: false,
        }),
        args: MATH_SHOWN,
        echo: None,
        up: None,
    },
    Derived {
        of: &[ComponentType::Round],
        name: "latex",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: false,
            rounded: true,
            plain: false,
        }),
        args: MATH_SHOWN,
        echo: None,
        up: None,
    },
    Derived {
        of: MATH_VALUED_OPERATORS,
        name: "number",
        spec: OpSpec::Sym(SymKind::MathNumber),
        args: &["expr", "value"],
        echo: None,
        up: None,
    },
    Derived {
        of: MATH_VALUED_OPERATORS,
        name: "isNumber",
        spec: OpSpec::Sym(SymKind::MathIs { numeric: false }),
        args: &["expr", "value", "expr"],
        echo: None,
        up: None,
    },
    Derived {
        of: MATH_VALUED_OPERATORS,
        name: "isNumeric",
        spec: OpSpec::Sym(SymKind::MathIs { numeric: true }),
        args: &["expr", "value", "expr"],
        echo: None,
        up: None,
    },
    Derived {
        of: MATH_VALUED_OPERATORS,
        name: "numDimensions",
        spec: OpSpec::Sym(SymKind::Count),
        args: &["expr"],
        echo: None,
        up: None,
    },
    Derived {
        of: NUMBER_VALUED_OPERATORS,
        name: "text",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: false,
            number: true,
            rounded: false,
            plain: false,
        }),
        args: NUMBER_SHOWN,
        echo: None,
        up: None,
    },
    Derived {
        of: NUMBER_VALUED_OPERATORS,
        name: "latex",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: true,
            rounded: false,
            plain: false,
        }),
        args: NUMBER_SHOWN,
        echo: None,
        up: None,
    },
    Derived {
        of: POSITION_OPERATORS,
        name: "text",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: false,
            number: true,
            rounded: false,
            plain: false,
        }),
        args: NUMBER_SHOWN_NEVER_BLANK,
        echo: None,
        up: None,
    },
    Derived {
        of: POSITION_OPERATORS,
        name: "latex",
        spec: OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: true,
            rounded: false,
            plain: false,
        }),
        args: NUMBER_SHOWN_NEVER_BLANK,
        echo: None,
        up: None,
    },
    // A boolean input's or a boolean operator's value as the word it
    // shows, `true` or `false`, as a `<boolean>`'s `text`.
    Derived {
        of: BOOLEAN_VALUED,
        name: "text",
        spec: OpSpec::Sym(SymKind::BooleanWord { local: Some(0) }),
        args: &["value"],
        echo: None,
        up: None,
    },
    // A boolean operator's or a when's value as the word it shows, as a
    // `<boolean>`'s `text`.
    Derived {
        of: &[
            ComponentType::HasSameFactoring,
            ComponentType::IsBetween,
            ComponentType::IsBlank,
            ComponentType::IsInteger,
            ComponentType::IsNumber,
            ComponentType::MatchesPattern,
            ComponentType::Not,
            ComponentType::When,
        ],
        name: "text",
        spec: OpSpec::Sym(SymKind::BooleanWord { local: Some(0) }),
        args: &["value"],
        echo: None,
        up: None,
    },
    // A point's attributes read back (ADR 0124): six on every point, which
    // as table ports cost each point a fifth of its load.
    echo(&[ComponentType::Point], "labelIsName", "false"),
    echo(&[ComponentType::Point], "applyStyleToLabel", "false"),
    echo(&[ComponentType::Point], "maskLabel", "false"),
    echo(&[ComponentType::Point], "showCoordsWhenDragging", "true"),
    // Whether the renderer leaves out the mark at the graph's edge that
    // points to it while it is off the graph, as written.
    echo(&[ComponentType::Point], "hideOffGraphIndicator", "false"),
    echo_choice(
        &[ComponentType::Point],
        "addControls",
        &["both", "none", "xonly", "yonly", "true=both", "false=none"],
    ),
    echo(&[ComponentType::Point], "controlOrder", "0"),
    echo(&[ComponentType::Number], "renderAsMath", "false"),
    echo_choice(&[ComponentType::Number], "positionFromAnchor", POSITIONS),
    echo_choice(&[ComponentType::Math], "positionFromAnchor", POSITIONS),
    // How a value drawn as math is typeset, as written (inline by
    // default), what its view reads (#2866), as a `<math>`'s.
    echo_choice(
        &[
            ComponentType::Interval,
            ComponentType::SubsetOfReals,
            ComponentType::Matrix,
            ComponentType::ElectronConfiguration,
        ],
        "renderMode",
        &["inline", "display"],
    ),
    // A text operator's characters, words and comma-separated items, as a
    // `<text>`'s (#2988).
    shape_row(
        TEXT_VALUED,
        "numCharacters",
        SymKind::TextLength,
        &["value"],
    ),
    shape_row(
        TEXT_VALUED,
        "numWords",
        SymKind::SplitCount {
            by: crate::program::text_ops::SplitBy::TextWord,
        },
        &["value"],
    ),
    shape_row(
        TEXT_VALUED,
        "numListItems",
        SymKind::SplitCount {
            by: crate::program::text_ops::SplitBy::ListItem,
        },
        &["value"],
    ),
    // A text's characters, words and list items (#2988): its text where
    // a reference reads one cell; a `$ref` child of one shows the pieces
    // (`operators::split::pieces`).
    pieces_row("characters"),
    pieces_row("words"),
    pieces_row("list"),
    // The feedbacks an index takes one of, held as one text.
    Derived {
        of: FEEDBACK_GIVERS,
        name: FEEDBACK_ENTRIES,
        spec: OpSpec::Sym(SymKind::Join {
            n: 1,
            kinds: 0,
            booleans: false,
            writes: false,
        }),
        args: &["feedbackEntries"],
        echo: None,
        up: None,
    },
    // A math input's prefill as LaTeX, as written (`""` unwritten).
    echo(&[ComponentType::MathInput], "prefillLatex", ""),
    // A math's shape, as the current core's `mathVectorMatrixStateVariables`
    // reads it (#2987, #2996): its entries as a list (a tuple's or a
    // vector's, a list itself, anything else one item); how many; it as a matrix (a tuple a column, anything else
    // 1 by 1), its rows and columns, and its size. On a `<math>`, a math
    // input and the operators over math; one lowered to a number is that
    // number's.
    shape_row(MATH_SHAPED, "list", SymKind::EntriesList, SHAPE_ARGS),
    // The same entries as the current core's `vector` (a tuple's, a
    // vector's or a list's; anything else one entry), `$m.vector[2]` one of
    // them; `$m.x` names an entry through the reference (`named_entry`).
    shape_row(VECTOR_SHAPED, "vector", SymKind::EntriesVector, SHAPE_ARGS),
    shape_row(MATH_SHAPED, "numListItems", SymKind::Count, &["expr"]),
    // A number held as a math's shape, read off its value as a math
    // (`asMath`): one entry, 1 by 1.
    shape_row(
        NUMBER_SHAPED,
        "list",
        SymKind::EntriesList,
        NUMBER_SHAPE_ARGS,
    ),
    shape_row(NUMBER_SHAPED, "numListItems", SymKind::Count, &["asMath"]),
    shape_row(
        NUMBER_SHAPED,
        "matrix",
        SymKind::AsMatrix,
        NUMBER_SHAPE_ARGS,
    ),
    shape_row(
        NUMBER_SHAPED,
        "rows",
        SymKind::MatrixLines {
            cols: false,
            matrices: false,
        },
        NUMBER_SHAPE_ARGS,
    ),
    shape_row(
        NUMBER_SHAPED,
        "columns",
        SymKind::MatrixLines {
            cols: true,
            matrices: false,
        },
        NUMBER_SHAPE_ARGS,
    ),
    shape_row(
        NUMBER_SHAPED,
        "matrixSize",
        SymKind::MatrixSizeList,
        &["asMath"],
    ),
    shape_row(
        NUMBER_SHAPED,
        "numRows",
        SymKind::MatrixSize {
            cols: false,
            remembers: false,
        },
        &["asMath"],
    ),
    shape_row(
        NUMBER_SHAPED,
        "numColumns",
        SymKind::MatrixSize {
            cols: true,
            remembers: false,
        },
        &["asMath"],
    ),
    shape_row(NUMBER_SHAPED, "numDimensions", SymKind::Count, &["asMath"]),
    shape_row(
        NUMBER_SHAPED,
        "vector",
        SymKind::EntriesVector,
        NUMBER_SHAPE_ARGS,
    ),
    shape_row(
        NUMBER_SHAPED,
        "number",
        SymKind::MathNumber,
        NUMBER_SHAPE_ARGS,
    ),
    shape_row(
        NUMBER_SHAPED,
        "isNumber",
        SymKind::MathIs { numeric: false },
        NUMBER_SHAPE_TEST_ARGS,
    ),
    shape_row(
        NUMBER_SHAPED,
        "isNumeric",
        SymKind::MathIs { numeric: true },
        NUMBER_SHAPE_TEST_ARGS,
    ),
    // A matrix's entries as a list, and how many (its own `rows`,
    // `columns` and size are below and its planner's).
    shape_row(
        &[ComponentType::Matrix],
        "list",
        SymKind::EntriesList,
        SHAPE_ARGS,
    ),
    shape_row(
        &[ComponentType::Matrix],
        "numListItems",
        SymKind::Count,
        &["expr"],
    ),
    shape_row(MATH_SHAPED, "matrix", SymKind::AsMatrix, SHAPE_ARGS),
    shape_row(
        MATH_SHAPED,
        "rows",
        SymKind::MatrixLines {
            cols: false,
            matrices: false,
        },
        SHAPE_ARGS,
    ),
    shape_row(
        MATH_SHAPED,
        "columns",
        SymKind::MatrixLines {
            cols: true,
            matrices: false,
        },
        SHAPE_ARGS,
    ),
    shape_row(
        MATH_SHAPED,
        "matrixSize",
        SymKind::MatrixSizeList,
        &["expr"],
    ),
    shape_row(
        MATH_SHAPED,
        "numRows",
        SymKind::MatrixSize {
            cols: false,
            remembers: false,
        },
        &["expr"],
    ),
    shape_row(
        MATH_SHAPED,
        "numColumns",
        SymKind::MatrixSize {
            cols: true,
            remembers: false,
        },
        &["expr"],
    ),
    // A matrix's rows and columns (CORE-REQUESTS row 73, #3495):
    // `$A.rows[1]` a vector, `$A.columns[2][2]` an entry ([`matrix_line`]);
    // a matrix input's, of the matrix it holds, as the current core's
    // (#2866).
    Derived {
        of: MATRIX_LINED,
        name: "rows",
        spec: OpSpec::Sym(SymKind::MatrixLines {
            cols: false,
            matrices: false,
        }),
        args: &["expr"],
        echo: None,
        up: None,
    },
    Derived {
        of: MATRIX_LINED,
        name: "columns",
        spec: OpSpec::Sym(SymKind::MatrixLines {
            cols: true,
            matrices: false,
        }),
        args: &["expr"],
        echo: None,
        up: None,
    },
    // No `<shortDescription>` child: the empty text (ADR 0075).
    Derived {
        of: &[ComponentType::Graph, ComponentType::Chart],
        name: "shortDescription",
        spec: NOTHING_WRITTEN,
        args: &[],
        echo: None,
        up: None,
    },
    // No `<shortDescription>` child: the empty text (ADR 0075).
    Derived {
        of: &[ComponentType::Image],
        name: "shortDescription",
        spec: NOTHING_WRITTEN,
        args: &[],
        echo: None,
        up: None,
    },
    // No `<shortDescription>` child: the empty text (ADR 0075).
    Derived {
        of: &[ComponentType::Video],
        name: "shortDescription",
        spec: NOTHING_WRITTEN,
        args: &[],
        echo: None,
        up: None,
    },
    // An input's, with no `<shortDescription>` child: the empty text
    // (ADR 0075), where the reader does not refuse it
    // (`Reader::short_description_is_empty`).
    Derived {
        of: SHORT_DESCRIBED_INPUTS,
        name: "shortDescription",
        spec: NOTHING_WRITTEN,
        args: &[],
        echo: None,
        up: None,
    },
    // The codes of an award's or a choice's feedback, and the credit of
    // each attempt, as written (#2866).
    echo_words(
        &[ComponentType::Award, ComponentType::Choice],
        "feedbackCodes",
        "",
    ),
    echo_words(&[ComponentType::Answer], "creditByAttempt", ""),
    // Attributes read back as the current core shows them (ADR 0124), on
    // the types whose planner does not plan them: each row on every type
    // it lists. A list, a size or a math (`functionSymbols`,
    // `assumptions`, `width`) is no echo.
    // The function symbols the math, fraction and matrix inputs read their
    // text with (`math_input`, `boxes_reading`), as written, else `f, g`.
    echo_words(
        &[
            ComponentType::MathInput,
            ComponentType::FractionInput,
            ComponentType::MatrixInput,
        ],
        "functionSymbols",
        "f, g",
    ),
    // A math input's function names, as written (the current core's
    // lists, nothing where none is written).
    echo_words(&[ComponentType::MathInput], "additionalFunctionNames", ""),
    echo_words(&[ComponentType::MathInput], "removedFunctionNames", ""),
    echo_words(&[ComponentType::MathInput], "resetFunctionNames", ""),
    // A derivative's variables of differentiation, in order (its
    // `derivVariables`, else its first variable), and how many.
    shape_row(
        &[ComponentType::Derivative],
        "numDerivatives",
        SymKind::Count,
        &["derivVariablesExpr"],
    ),
    shape_row(
        &[ComponentType::Derivative],
        "derivVariables",
        SymKind::EntriesList,
        &["derivVariablesExpr"],
    ),
    // How a function's formula is simplified and whether expanded (as
    // `curve::post_code` reads them): `full` unless written otherwise.
    echo_choice(FORMULA_FUNCTIONS, "simplify", FUNCTION_SIMPLIFY),
    echo(FORMULA_FUNCTIONS, "expand", "false"),
    echo_choice(FUNCTION_OPERATORS, "simplify", FUNCTION_SIMPLIFY),
    echo(FUNCTION_OPERATORS, "expand", "false"),
    // The variable it solves for, as a list, as the current core's.
    shape_row(
        &[ComponentType::SolveEquations],
        "variables",
        SymKind::EntriesList,
        &["variable"],
    ),
    // Whether a function writes `expand`, as the current core's; never
    // a derivative's, which reads its function's.
    echo_specified(
        &[
            ComponentType::Function,
            ComponentType::PiecewiseFunction,
            ComponentType::ClampFunction,
            ComponentType::WrapFunctionPeriodic,
        ],
        "expandSpecified",
        "expand",
    ),
    echo(&[ComponentType::Derivative], "expandSpecified", "false"),
    // The other types the current core makes maths of, which read their
    // text with the current core's default function symbols (#2866):
    // what is written, else `f, g`.
    echo_words(
        &[
            ComponentType::ArgMin,
            ComponentType::ArgMax,
            ComponentType::ElectronConfiguration,
            ComponentType::Interval,
            ComponentType::Evaluate,
            ComponentType::PeriodicSet,
            ComponentType::SubsetOfReals,
            ComponentType::Matrix,
        ],
        "functionSymbols",
        "f, g",
    ),
    echo_choice(MATH_OPERATORS, "format", &["text", "latex"]),
    echo_choice(
        MATH_OPERATORS,
        "simplify",
        &[
            "none",
            "full",
            "numbers",
            "numberspreserveorder=numbersPreserveOrder",
            "normalizeorder=normalizeOrder",
            "true=full",
            "false=none",
            "=full",
        ],
    ),
    echo(MATH_OPERATORS, "expand", "false"),
    echo_choice(MATH_OPERATORS, "renderMode", &["inline", "display"]),
    echo(MATH_OPERATORS, "createVectors", "false"),
    echo(MATH_OPERATORS, "createIntervals", "false"),
    echo(MATH_OPERATORS, "splitSymbols", "true"),
    echo(MATH_OPERATORS, "parseScientificNotation", "false"),
    echo(
        &[ComponentType::ArgMax, ComponentType::ArgMin],
        "displayBlanks",
        "true",
    ),
    echo_choice(
        &[
            ComponentType::Abs,
            ComponentType::ArgMax,
            ComponentType::ArgMin,
            ComponentType::Ceil,
            ComponentType::Coords,
            ComponentType::Count,
            ComponentType::Floor,
            ComponentType::Gcd,
            ComponentType::Lcm,
            ComponentType::InlineMath,
            ComponentType::Max,
            ComponentType::DisplayMath,
            ComponentType::Mean,
            ComponentType::Median,
            ComponentType::Min,
            ComponentType::Mod,
            ComponentType::Product,
            ComponentType::RightHandSide,
            ComponentType::Sign,
            ComponentType::StandardDeviation,
            ComponentType::Sum,
            ComponentType::Variance,
            ComponentType::AxisLabel,
        ],
        "positionFromAnchor",
        POSITIONS,
    ),
    echo(BOOLEAN_OPERATORS, "symbolicEquality", "false"),
    echo(BOOLEAN_OPERATORS, "expandOnCompare", "false"),
    echo_choice(
        BOOLEAN_OPERATORS,
        "simplifyOnCompare",
        &[
            "none",
            "full",
            "numbers",
            "numberspreserveorder=numbersPreserveOrder",
            "normalizeorder=normalizeOrder",
            "true=full",
            "false=none",
            "=full",
        ],
    ),
    echo(BOOLEAN_OPERATORS, "unorderedCompare", "false"),
    echo(BOOLEAN_OPERATORS, "matchByExactPositions", "false"),
    echo(BOOLEAN_OPERATORS, "allowedErrorInNumbers", "0"),
    echo(BOOLEAN_OPERATORS, "includeErrorInNumberExponents", "false"),
    echo(BOOLEAN_OPERATORS, "allowedErrorIsAbsolute", "false"),
    echo(BOOLEAN_OPERATORS, "numSignErrorsMatched", "0"),
    echo(BOOLEAN_OPERATORS, "numPeriodicSetMatchesRequired", "3"),
    echo(BOOLEAN_OPERATORS, "caseInsensitiveMatch", "false"),
    echo(BOOLEAN_OPERATORS, "matchBlanks", "false"),
    echo(
        &[
            ComponentType::AnyOrder,
            ComponentType::ItemList,
            ComponentType::Match,
        ],
        "rendered",
        "true",
    ),
    echo(&[ComponentType::BooleanInput], "prefill", "false"),
    echo(
        &[
            ComponentType::CascadeMessage,
            ComponentType::Conclusion,
            ComponentType::Div,
            ComponentType::Introduction,
            ComponentType::ListItem,
            ComponentType::Matching,
            ComponentType::Ol,
            ComponentType::P,
            ComponentType::Span,
            ComponentType::Statement,
            ComponentType::List,
        ],
        "displayDigitsForCreditAchieved",
        "3",
    ),
    // A function's variables as a list (`$f.variables[2]`), as the current
    // core's `variables`: its variable, or the entries of the tuple of them
    // a function of several takes.
    // A function's and a derivative's are a sequence of their own (#5184).
    shape_row(
        &[ComponentType::PiecewiseFunction],
        "variables",
        SymKind::EntriesList,
        &["variablesExpr"],
    ),
    echo(FUNCTIONS, "xScale", "1"),
    echo(FUNCTIONS, "yScale", "1"),
    echo(
        &[
            ComponentType::ClampFunction,
            ComponentType::Derivative,
            ComponentType::Function,
            ComponentType::Legend,
            ComponentType::Matching,
            ComponentType::CardSort,
            ComponentType::WrapFunctionPeriodic,
        ],
        "labelIsName",
        "false",
    ),
    echo(
        &[
            ComponentType::ClampFunction,
            ComponentType::Derivative,
            ComponentType::Function,
            ComponentType::Legend,
            ComponentType::WrapFunctionPeriodic,
        ],
        "applyStyleToLabel",
        "false",
    ),
    echo_choice(
        &[
            ComponentType::ClampFunction,
            ComponentType::WrapFunctionPeriodic,
        ],
        "labelPosition",
        &[
            "upperright=upperRight",
            "upperleft=upperLeft",
            "lowerright=lowerRight",
            "lowerleft=lowerLeft",
            "top",
            "bottom",
            "left",
            "right",
        ],
    ),
    echo(&[ComponentType::CobwebPolyline], "rigid", "false"),
    echo(&[ComponentType::CobwebPolyline], "allowRotation", "true"),
    echo(&[ComponentType::CobwebPolyline], "allowTranslation", "true"),
    echo(&[ComponentType::CobwebPolyline], "allowReflection", "true"),
    drawn(echo(&[ComponentType::ChoiceInput], "placeHolder", "")),
    drawn(echo(LISTS, "marker", "")),
    drawn(echo(LEVELED, "level", "0")),
    drawn(echo(&[ComponentType::Ref], "createButton", "false")),
    drawn(echo(&[ComponentType::Cascade], "boxAll", "false")),
    drawn(echo(
        &[ComponentType::Figure],
        "suppressFigureNameInCaption",
        "false",
    )),
    drawn(echo(
        &[ComponentType::Table],
        "suppressTableNameInTitle",
        "false",
    )),
    drawn(echo(&[ComponentType::Spreadsheet], "hiddenRows", "")),
    drawn(echo(&[ComponentType::Spreadsheet], "hiddenColumns", "")),
    // As its renderer takes it; `$s.height` is its own prop, in pixels.
    drawn(echo(&[ComponentType::Spreadsheet], "height", "")),
    drawn(echo(
        &[ComponentType::PaginatorControls],
        "previousLabel",
        "",
    )),
    drawn(echo(&[ComponentType::PaginatorControls], "nextLabel", "")),
    drawn(echo(&[ComponentType::PaginatorControls], "pageLabel", "")),
    echo(FOLDS, "forceSymbolic", "false"),
    echo(FOLDS, "forceNumeric", "false"),
    echo(
        &[ComponentType::Legend, ComponentType::AxisLabel],
        "maskLabel",
        "false",
    ),
    echo(&[ComponentType::Legend], "boxed", "false"),
    echo(&[ComponentType::Legend], "displayClosedSwatches", "false"),
    echo(
        &[ComponentType::Matching, ComponentType::CardSort],
        "disableAfterCorrect",
        "false",
    ),
    echo(
        &[ComponentType::Matching, ComponentType::CardSort],
        "displayDigitsForResponses",
        "10",
    ),
    echo(&[ComponentType::LooseOption], "selectWeight", "1"),
    // The variants it is picked for, as the current core shows its text
    // list (#2866).
    echo_words(&[ComponentType::LooseOption], "selectForVariants", ""),
    echo(
        &[ComponentType::SlopeField, ComponentType::VectorField],
        "xOffset",
        "0",
    ),
    echo(
        &[ComponentType::SlopeField, ComponentType::VectorField],
        "yOffset",
        "0",
    ),
    echo(&[ComponentType::Spreadsheet], "minNumRows", "4"),
    echo(&[ComponentType::Spreadsheet], "minNumColumns", "4"),
    echo(&[ComponentType::Spreadsheet], "columnHeaders", "true"),
    echo(&[ComponentType::Spreadsheet], "rowHeaders", "true"),
    echo(&[ComponentType::Spreadsheet], "fixedRowsTop", "0"),
    echo(&[ComponentType::Spreadsheet], "fixedColumnsLeft", "0"),
    echo(&[ComponentType::SubsetOfRealsInput], "prefill", ""),
    // The layer it is drawn on, 0 by default (a legend's 1): a graphical
    // object's an integer, 0 where what is written is no number; a value's
    // a number. The view keeps sending the attribute as written.
    echo_integer(LAYERED_GRAPHICAL, "layer", "0"),
    // A graphical object's number display settings, as written, else its
    // extend's, else the current core's defaults; `displayDigits` is 0
    // where the element writes `displayDecimals`, and `displayDecimals`
    // -Infinity where it writes `displayDigits` (`plan_display`).
    echo_integer(GRAPHICAL_NUMBER_SHOWN, "displayDigits", "3"),
    echo_integer(GRAPHICAL_NUMBER_SHOWN, "displayDecimals", "2"),
    echo(GRAPHICAL_NUMBER_SHOWN, "displaySmallAsZero", "1e-14"),
    echo(GRAPHICAL_NUMBER_SHOWN, "padZeros", "false"),
    echo(GRAPHICAL_NUMBER_SHOWN, "avoidScientificNotation", "false"),
    // What a value gives a container, which the current core has no property
    // for: what is in it shows by it (INHERITANCE-1.5).
    drawn(echo(PASSES_SETTINGS, "displayDigits", "3")),
    drawn(echo(PASSES_SETTINGS, "displayDecimals", "2")),
    drawn(echo(PASSES_SETTINGS, "displaySmallAsZero", "1e-14")),
    drawn(echo(PASSES_SETTINGS, "padZeros", "false")),
    drawn(echo(PASSES_SETTINGS, "avoidScientificNotation", "false")),
    drawn(echo(PASSES_SETTINGS, "displayBlanks", "true")),
    // Whether a reader may drag it, as written (true by default): what a
    // graph's view reads of a type drawn at its anchor (`anchored`).
    echo(ANCHORED, "draggable", "true"),
    echo_integer(&[ComponentType::Legend], "layer", "1"),
    echo(LAYERED_VALUES, "layer", "0"),
    // Whether it is a response, as written (ADR 0133): what an award
    // reads where it is written in one (ANSWERS), and read back on every
    // type, as the current core's `isResponse`.
    Derived {
        of: EVERY_TYPE,
        name: "isResponse",
        spec: OpSpec::Copy,
        args: &[],
        echo: Some(Echo {
            default: "false",
            choices: None,
            integer: false,
            words: false,
            specified: None,
            drawn: false,
        }),
        up: None,
    },
    // Whether it is hidden: its own `hide` or an ancestor's (ADR 0133).
    Derived {
        of: EVERY_TYPE,
        name: "hidden",
        // Where the reference reaches no element (a chosen one), its own
        // `hide` alone.
        spec: OpSpec::Truthy,
        args: &["hide"],
        echo: None,
        up: Some(Up::Hidden),
    },
    // Its own `hide` where a number counts it (`<number
    // convertBoolean>$n.hide</number>`): 0 where it isn't given, as
    // `$n.hide` shows `false`. Its name can't be written in a reference.
    Derived {
        of: EVERY_TYPE,
        name: OWN_HIDE,
        spec: OpSpec::Truthy,
        args: &["hide"],
        echo: None,
        up: None,
    },
    // `disabled` of a type with no flag of its own: its nearest
    // ancestor's (ADR 0133).
    Derived {
        of: EVERY_TYPE,
        name: "disabled",
        spec: OpSpec::Copy,
        args: &[],
        echo: None,
        up: Some(Up::Disabled),
    },
    // The tag it is written as (PROPERTIES-2.3, #2982): a text the build
    // reads from the source, picked by the operator a style's words are.
    Derived {
        of: EVERY_TYPE,
        name: "doenetML",
        spec: OpSpec::Sym(SymKind::StyleText { list: 0 }),
        args: &[],
        echo: None,
        up: Some(Up::Written),
    },
    // A style's text props (ADR 0126, decision 2).
    style_row(EVERY_TYPE, "textColor", StyleProp::TextColor),
    style_row(EVERY_TYPE, "backgroundColor", StyleProp::BackgroundColor),
    style_row(
        EVERY_TYPE,
        "textStyleDescription",
        StyleProp::TextStyleDescription,
    ),
    style_row(DESCRIBED, "styleDescription", StyleProp::StyleDescription),
    style_row(
        DESCRIBED,
        "styleDescriptionWithNoun",
        StyleProp::StyleDescriptionWithNoun,
    ),
    style_row(
        CLOSED,
        "borderStyleDescription",
        StyleProp::BorderStyleDescription,
    ),
    style_row(
        CLOSED,
        "fillStyleDescription",
        StyleProp::FillStyleDescription,
    ),
];

/// The row of a style's text prop `prop` of `of`, named `name`: one
/// `StyleText` the reference's build makes (`Up::Style`).
const fn style_row(of: &'static [ComponentType], name: &'static str, prop: StyleProp) -> Derived {
    Derived {
        of,
        name,
        spec: OpSpec::Sym(SymKind::StyleText { list: 0 }),
        args: &[],
        echo: None,
        up: Some(Up::Style(prop)),
    }
}

// A row's place is a `u8` (`PropSel::Derived`).
const _: () = assert!(DERIVED.len() <= u8::MAX as usize + 1);

impl Derived {
    /// Whether it is a prop of `ty`: of a type it lists, or of every type
    /// but one whose table has a prop of its name.
    pub(crate) fn of_type(&self, ty: ComponentType) -> bool {
        if self.of.is_empty() {
            ty.prop_index(self.name).is_none()
        } else {
            self.of.contains(&ty)
        }
    }
}

/// Whether `name` is a derived prop of every type (`EVERY_TYPE`): a
/// collection's own (`$s.disabled` of a select is the select's), not its
/// items' (LISTS-2.3).
pub(crate) fn of_every_type(name: &str) -> bool {
    DERIVED.iter().any(|d| d.of.is_empty() && d.name == name)
}

/// Whether row `op` is a flag read up the tree, `hidden` or `disabled`
/// (ADR 0133): a number shown as a boolean.
pub(crate) fn up_flag(op: u8) -> bool {
    matches!(up_of(op), Some(Up::Hidden | Up::Disabled))
}

/// Row `op`'s reading up the tree, if it reads one.
pub(crate) fn up_of(op: u8) -> Option<Up> {
    DERIVED[op as usize].up
}

/// The echo of row `op`, if it is one.
pub(crate) fn echo_of(op: u8) -> Option<Echo> {
    DERIVED[op as usize].echo
}

/// Whether row `op` echoes a number display setting (`displayDigits`),
/// which a property's value keeps (PROPERTIES-1.1).
pub(crate) fn echoes_a_display_setting(op: u8) -> bool {
    crate::document::DISPLAY_SETTINGS.contains(&DERIVED[op as usize].name)
}

/// The row of the number display setting `name` that `ty` echoes, where it
/// has no port of its own for it (a point's `displayDigits`).
pub(crate) fn display_echo(ty: ComponentType, name: &str) -> Option<u8> {
    (echoes_of(ty).find(|(_, d)| d.name == name)).map(|(op, _)| op)
}

/// The echoes no view reads: what an input starts from, what a sampler
/// draws from.
const GIVEN_VALUES: &[&str] = &["prefill", "prefillLatex", "from", "to", "step", "type"];

/// The settings of `ty` a prop of it holds (`PropDef::is_setting`, ADR
/// 0124), by the prop's name, which the view draws by. An echo that is a
/// value the type starts from or draws from ([`GIVEN_VALUES`]) is none,
/// nor is how a value is read, which takes no reference (doenet-e0090).
fn settings_of(ty: ComponentType) -> impl Iterator<Item = &'static str> {
    (ty.prop_defs().iter())
        .filter(|d| d.is_setting())
        .map(|d| d.name)
        .chain(echoes_of(ty).map(|(_, d)| d.name))
        .filter(|name| {
            !GIVEN_VALUES.contains(name)
                && !crate::compile::ir::record::READING_SETTINGS.contains(name)
        })
}

/// The setting `written` of `ty` whose prop holds all it says: its `hide`,
/// or an echo of a flag (`boxed`).
pub(crate) fn setting_read(ty: ComponentType, written: &str) -> Option<&'static str> {
    if crate::dast::same_attr("hide", written) {
        return Some("hide");
    }
    let own = ty.prop_defs().iter().find(|d| {
        crate::dast::same_attr(d.name, written) && d.echo.is_some() && d.boolean && !d.private
    });
    if let Some(own) = own {
        return Some(own.name);
    }
    (echoes_of(ty).map(|(_, d)| d))
        .find(|d| {
            crate::dast::same_attr(d.name, written)
                && d.echo
                    .is_some_and(|e| e.boolean() && e.specified.is_none() && !e.drawn)
        })
        .map(|d| d.name)
}

/// The settings ([`settings_of`]) of `dast` whose value the view reads
/// from the prop that holds it, as what is written doesn't say it: each an
/// element writes with a reference, by element, and, where the document
/// writes to a prop (an `<updateValue>`, an input bound to one), each it
/// names, under [`NodeId::NONE`](crate::dast::NodeId::NONE), as a write may
/// change it on any element.
pub(crate) fn given_settings(dast: &crate::dast::Dast) -> Vec<(crate::dast::NodeId, &'static str)> {
    use crate::dast::{NodeId, NodeKind, same_attr};
    let is_macro = |c: &NodeId| dast.kind(*c) == NodeKind::Macro;
    let mut given = Vec::new();
    let mut writes = false;
    let elements = || NodeId::below(dast.len()).filter(|&n| dast.kind(n) == NodeKind::Element);
    // A function called (`$$f(2)`) is an element there.
    let by_reference = |a: &crate::dast::AttrId| {
        (dast.attr_children(*a).iter())
            .any(|&c| matches!(dast.kind(c), NodeKind::Macro | NodeKind::Element))
    };
    for n in elements() {
        // Most elements write no reference, and give nothing.
        let holds_one = dast.children(n).iter().any(is_macro);
        if !holds_one && !dast.attrs(n).any(|a| by_reference(&a)) {
            continue;
        }
        let Some(ty) = ComponentType::from_tag(dast.str(n)) else {
            continue;
        };
        writes |= ty.is_input() && holds_one;
        for a in dast.attrs(n).filter(by_reference) {
            let written = dast.attr_name(a);
            writes |= ["target", "bindValueTo"]
                .iter()
                .any(|w| same_attr(w, written));
            let held = settings_of(ty).find(|name| same_attr(name, written));
            given.extend(held.map(|name| (n, name)));
        }
    }
    if writes {
        let mut types: Vec<ComponentType> = Vec::new();
        for ty in elements().filter_map(|n| ComponentType::from_tag(dast.str(n))) {
            if !types.contains(&ty) {
                types.push(ty);
            }
        }
        let mut named: Vec<&'static str> = Vec::new();
        for n in NodeId::below(dast.len()).filter(is_macro) {
            for &part in dast.macro_path(n) {
                let part = dast.strings.get(part);
                let held =
                    (types.iter()).find_map(|&ty| settings_of(ty).find(|&name| name == part));
                named.extend(held.filter(|name| !named.contains(name)));
            }
        }
        given.extend(named.into_iter().map(|name| (NodeId::NONE, name)));
    }
    given
}

/// Whether the renderer reads setting `name` of `ty` as written, with no
/// prop holding what a reference in it names: its `presentation` less its
/// echoes, a style's settings (ADR 0089, `crate::style`), and a layout's,
/// which its private props follow (#4032).
pub(crate) fn drawn_as_written(ty: ComponentType, name: &str) -> bool {
    use crate::dast::same_attr;
    let def = ty.def();
    (def.presentation.iter()).any(|p| same_attr(p, name))
        && !def.flags.style_definition
        // A palette's, which has its own warning (#4203).
        && !same_attr("palette", name)
        // Every type's, planned as its `hidden` (ADR 0133).
        && !same_attr("hide", name)
        && !crate::style::is_override(name)
        && !crate::components::containers::layout::lays_out(ty)
        && !(ty.prop_defs().iter()).any(|d| d.is_setting() && same_attr(d.name, name))
        && !echoes_of(ty).any(|(_, d)| same_attr(d.name, name))
}

/// Whether `name` is a number display setting that type `ty` neither has nor
/// echoes: it shows nothing by it. A `<list>`, a `<sort>` and a `<shuffle>`
/// show their entries by it; `<controlVectors>` takes it, as in the current
/// core.
pub(crate) fn ignores_setting(ty: ComponentType, name: &str) -> bool {
    use ComponentType as T;
    let takes = matches!(
        ty,
        T::UntypedList | T::Sort | T::Shuffle | T::ControlVectors
    ) || passes_settings(ty);
    (crate::document::DISPLAY_SETTINGS.iter())
        .filter(|_| !takes)
        .find(|s| crate::dast::same_attr(s, name))
        .is_some_and(|s| ty.prop_index(s).is_none() && !echoes_of(ty).any(|(_, d)| d.name == *s))
}

/// Whether what is written on a `ty` of the display settings is what is in it
/// shows by, at every level (INHERITANCE-1.5, #3214). A `<module>`'s
/// attributes are those it declares. One with settings of its own passes
/// them where it only holds what is in it (a `<repeatForSequence>`).
pub(crate) fn passes_settings(ty: ComponentType) -> bool {
    ty != ComponentType::Module
        && (ty.structure_kind().is_some()
            || (ty.container() && ty.prop_index("displayDigits").is_none()))
}

/// How the settings a container writes fill in what derived row `op` reads of
/// a component of type `ty` in it: by input, `(input, setting, other)`,
/// that `setting` where the input is not given, nor input `other`, the one of
/// digits and decimals this one is not.
pub(crate) fn filled_by_container(
    op: u8,
    ty: ComponentType,
    around: &crate::document::Around<impl Copy>,
) -> Vec<(usize, usize, Option<usize>)> {
    let args = DERIVED[op as usize].args;
    let place = |name: &str| args.iter().position(|a| *a == name);
    let coupled = [place("displayDecimals"), place("displayDigits")];
    (crate::document::DISPLAY_SETTINGS.iter())
        .enumerate()
        // A `<round>`'s digits are its own (INHERITANCE-1.8).
        .filter(|&(k, _)| around.says(k) && !(k < 2 && ty.def().flags.shows_rounded_digits))
        .filter_map(|(k, name)| Some((place(name)?, k, coupled.get(k).copied().flatten())))
        .collect()
}

/// What reads echo `op`.
pub(crate) fn echo_sel(op: u8) -> PropSel {
    PropSel::Derived {
        idx: [0; MAX_PARTS],
        len: 0,
        op,
    }
}

/// The echo of `ty` that holds display setting `k`, which a value gives a
/// container.
pub(crate) fn setting_echo(ty: ComponentType, k: usize) -> Option<u8> {
    (echoes_of(ty).find(|(_, d)| d.name == crate::document::DISPLAY_SETTINGS[k])).map(|(op, _)| op)
}

/// The rows that are echoes of `ty`, with their places.
/// Planned for every element, so looked up once per type.
pub(crate) fn echoes_of(ty: ComponentType) -> impl Iterator<Item = (u8, &'static Derived)> {
    static BY_TYPE: std::sync::OnceLock<Vec<Vec<u8>>> = std::sync::OnceLock::new();
    let by_type = BY_TYPE.get_or_init(|| {
        let mut by_type = vec![Vec::new(); ComponentType::ALL.len()];
        for (i, d) in DERIVED.iter().enumerate() {
            if d.echo.is_some() {
                for &t in ComponentType::ALL {
                    if d.of_type(t) {
                        by_type[t as usize].push(i as u8);
                    }
                }
            }
        }
        by_type
    });
    by_type[ty as usize]
        .iter()
        .map(|&i| (i, &DERIVED[i as usize]))
}

/// What derived prop `name` of `ty` holds where its operator says more
/// than [`super::types`]' `COMMON` does: a test of whether it is a number a
/// boolean, a number as math a math. None for any other.
pub(crate) fn derived_type(ty: ComponentType, name: &str) -> Option<super::types::PropType> {
    use super::types::PropType::{Is, ListOf};
    // A reference's type is asked for at every reference a document
    // writes, so the rows naming `ty` are looked up once per type, not
    // found among every row each time.
    static BY_TYPE: std::sync::OnceLock<Vec<Vec<u8>>> = std::sync::OnceLock::new();
    let by_type = BY_TYPE.get_or_init(|| {
        let mut by_type = vec![Vec::new(); ComponentType::ALL.len()];
        for (i, d) in DERIVED.iter().enumerate() {
            if d.echo.is_none() {
                for &t in d.of {
                    by_type[t as usize].push(i as u8);
                }
            }
        }
        by_type
    });
    let d = by_type[ty as usize]
        .iter()
        .map(|&i| &DERIVED[i as usize])
        .find(|d| d.name == name)?;
    match d.spec {
        OpSpec::Sym(SymKind::MathIs { .. }) => Some(Is(ComponentType::Boolean)),
        // A number's math holds a math (#2987), as does the tuple of a
        // math's entries (`$m.vector`, #3444).
        OpSpec::Sym(
            SymKind::MathNumber
            | SymKind::EntriesVector
            | SymKind::AsMatrix
            | SymKind::NumberAsMath { .. }
            | SymKind::LatexAsMath,
        ) => Some(Is(ComponentType::Math)),
        OpSpec::Sym(
            SymKind::EntriesList
            | SymKind::MatrixLines { .. }
            | SymKind::Column { .. }
            | SymKind::Domains { .. },
        ) => Some(ListOf(ComponentType::Math)),
        // A value's text: a text's `list` holds its text, not a math
        // input's entries (#2988).
        OpSpec::Sym(SymKind::Join { .. }) => Some(Is(ComponentType::Text)),
        _ => None,
    }
}

/// Whether the derived prop `name` of `ty` is a boolean its operator
/// makes (a sum's `isNumber`, #2987), which a reference shows as one.
pub(crate) fn derived_boolean(ty: ComponentType, name: &str) -> bool {
    derived_type(ty, name) == Some(super::types::PropType::Is(ComponentType::Boolean))
}

/// The echo of `ty` named `name`, if it has one.
pub(crate) fn echo_named(ty: ComponentType, name: &str) -> Option<Echo> {
    echoes_of(ty)
        .find(|(_, d)| d.name == name)?
        .1
        .echo
        .filter(|echo| !echo.drawn)
}

impl ComponentType {
    /// The derived prop `name` of this type, as a selection.
    pub fn derived_sel(self, name: &str) -> Option<PropSel> {
        // The name first: few entries have it, and every name a document
        // reads that is no prop of its own goes through the whole table.
        let mut named = DERIVED.iter().enumerate().filter(|(_, d)| d.name == name);
        let mut of_any = None;
        let (op, d) = named
            .find(|&(op, d)| {
                if d.of.is_empty() {
                    of_any = of_any.or(Some((op, d)));
                }
                d.of.contains(&self) && !d.echo.is_some_and(|echo| echo.drawn)
            })
            .or(of_any)?;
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

/// Whether an index on derived prop `op` takes an entry inside the value
/// its one cell holds: a matrix's rows or columns, and any derived prop
/// that holds a math (a math's `list`, a math input's `matrix`, #2996).
pub(crate) fn indexed_in_handle(op: u8) -> bool {
    matrix_line(op).is_some() || holds(op) == 1
}

/// The operator derived prop `op` is read through when `entries` indices
/// follow it: a matrix's (`$mi.matrix[2]`) one index names a row, a
/// matrix of it (#2996), where its `rows` are vectors; any other prop, its own.
pub(crate) fn indexed_spec(op: u8, entries: usize) -> OpSpec {
    match DERIVED[op as usize].spec {
        OpSpec::Sym(SymKind::AsMatrix) if entries == 1 => OpSpec::Sym(SymKind::MatrixLines {
            cols: false,
            matrices: true,
        }),
        spec => spec,
    }
}

/// How derived prop `op` breaks its text when it is a text's piece prop
/// (`$t.words[2]`, #2988), or a giver's feedbacks (`$ans.feedbacks[2]`): an
/// index takes that piece (`SplitPiece`).
pub(crate) fn pieces_split(op: u8) -> Option<crate::program::text_ops::SplitBy> {
    let d = &DERIVED[op as usize];
    // A list of words an element writes (`$m.functionSymbols[2]`, #2987).
    if d.echo.is_some_and(|e| e.words) {
        return Some(crate::program::text_ops::SplitBy::ListItem);
    }
    if d.name == FEEDBACK_ENTRIES {
        return Some(crate::program::text_ops::SplitBy::Entry);
    }
    let &ty = d.of.first()?;
    crate::components::operators::split::pieces::split_of(ty, d.name)
}

/// Whether derived prop `op` is a matrix's rows (`Some(false)`) or columns
/// (`Some(true)`), whose two indices name an entry of the matrix itself:
/// `$A.rows[i][j]` is `$A[i][j]`, `$A.columns[j][i]` is it too.
pub(crate) fn matrix_line(op: u8) -> Option<bool> {
    match DERIVED[op as usize].spec {
        OpSpec::Sym(SymKind::MatrixLines { cols, .. }) => Some(cols),
        _ => None,
    }
}

/// The prop that counts the maths prop `rp` holds as one value, a list of
/// them: an eigenDecomposition's eigenvectors, a matrix's rows or columns, a
/// function's extrema, their locations and their values, a derivative's
/// variables of differentiation (#5184).
pub(crate) fn maths_count(rp: &crate::compile::api::RefProp) -> Option<&'static str> {
    if rp.of == ComponentType::Derivative && rp.name() == "derivVariables" {
        return Some("numDerivatives");
    }
    if EXTREMA_FUNCTIONS.contains(&rp.of) {
        return match &*rp.name() {
            "minima" | "minimumLocations" | "minimumValues" => Some("numMinima"),
            "maxima" | "maximumLocations" | "maximumValues" => Some("numMaxima"),
            "extrema" | "extremumLocations" | "extremumValues" => Some("numExtrema"),
            _ => None,
        };
    }
    if let PropSel::Derived { op, .. } = rp.sel {
        return matrix_line(op).map(|columns| if columns { "numColumns" } else { "numRows" });
    }
    (rp.of == ComponentType::EigenDecomposition && rp.name() == "eigenvectors")
        .then_some("numEigenvectors")
}

/// The kind of style description type `ty` has and the noun it names
/// (ADR 0126, decision 2), as the current core's components ask for
/// them; none for a type with none.
pub(crate) fn style_kind(ty: ComponentType) -> Option<(StyleKind, &'static str)> {
    use ComponentType as C;
    Some(match ty {
        // A type the current core makes as another's (a `<bestFitLine>`
        // is a `<line>`) has its noun.
        C::Line | C::BestFitLine | C::EquilibriumLine => (StyleKind::Stroke, "line"),
        C::LineSegment => (StyleKind::Stroke, "line segment"),
        C::Ray => (StyleKind::Stroke, "ray"),
        C::Vector | C::VectorList => (StyleKind::Stroke, "vector"),
        C::Curve | C::CurveThroughLive | C::EquilibriumCurve => (StyleKind::Stroke, "curve"),
        C::Function
        | C::Derivative
        | C::PiecewiseFunction
        | C::ClampFunction
        | C::WrapFunctionPeriodic => (StyleKind::Stroke, "function"),
        C::SlopeField => (StyleKind::Stroke, "slope field"),
        C::VectorField => (StyleKind::Stroke, "vector field"),
        C::Parabola => (StyleKind::Stroke, "parabola"),
        C::Polyline | C::CobwebPolyline => (StyleKind::Stroke, "polyline"),
        C::Point | C::PointList | C::Endpoint | C::EquilibriumPoint => (StyleKind::Marker, "point"),
        C::Circle => (StyleKind::ClosedShape, "circle"),
        C::Polygon => (StyleKind::ClosedShape, "polygon"),
        C::Triangle => (StyleKind::ClosedShape, "triangle"),
        C::Rectangle => (StyleKind::ClosedShape, "rectangle"),
        C::RegularPolygon => (StyleKind::ClosedShape, "regular polygon"),
        C::RegionBetweenCurves | C::RegionBetweenCurveXAxis => (StyleKind::Region, "region"),
        _ => return None,
    })
}

/// The types with a `styleDescription` and `styleDescriptionWithNoun`.
pub(crate) const DESCRIBED: &[ComponentType] = {
    use ComponentType as C;
    &[
        C::Line,
        C::BestFitLine,
        C::EquilibriumLine,
        C::LineSegment,
        C::Ray,
        C::Vector,
        C::VectorList,
        C::Curve,
        C::EquilibriumCurve,
        C::Function,
        C::Derivative,
        C::PiecewiseFunction,
        C::ClampFunction,
        C::WrapFunctionPeriodic,
        C::SlopeField,
        C::VectorField,
        C::Parabola,
        C::Polyline,
        C::CobwebPolyline,
        C::Point,
        C::PointList,
        C::Endpoint,
        C::EquilibriumPoint,
        C::Circle,
        C::Polygon,
        C::Triangle,
        C::Rectangle,
        C::RegularPolygon,
        C::RegionBetweenCurves,
        C::RegionBetweenCurveXAxis,
    ]
};

/// The types with a `borderStyleDescription` and `fillStyleDescription`.
pub(crate) const CLOSED: &[ComponentType] = {
    use ComponentType as C;
    &[
        C::Circle,
        C::Polygon,
        C::Triangle,
        C::Rectangle,
        C::RegularPolygon,
    ]
};

#[cfg(test)]
mod anchored_tests {
    use super::*;

    /// A name is this type's own derived prop, drawn echoes aside, before
    /// one every type has: in each type, for each name of the table.
    #[test]
    fn a_name_is_the_types_own_before_every_types() {
        for &t in ComponentType::ALL {
            for name in DERIVED.iter().map(|d| d.name).chain(["noSuchProp"]) {
                let own = |d: &Derived| d.of.contains(&t) && !d.echo.is_some_and(|echo| echo.drawn);
                let named = |of: &dyn Fn(&Derived) -> bool| {
                    DERIVED.iter().position(|d| d.name == name && of(d))
                };
                let want = named(&own)
                    .or_else(|| named(&|d| d.of.is_empty()))
                    .filter(|&op| DERIVED[op].args.iter().all(|a| t.prop_index(a).is_some()));
                let got = t.derived_sel(name).map(|sel| match sel {
                    PropSel::Derived { op, .. } => op as usize,
                    _ => panic!("{name} of {t:?} is no derived prop"),
                });
                assert_eq!(got, want, "{name} of {t:?}");
            }
        }
    }

    /// [`PASSES_SETTINGS`] is what it says.
    #[test]
    fn a_container_holds_the_settings_a_value_gives_it() {
        let of = |t: &ComponentType| {
            passes_settings(*t)
                && t.prop_index("displayDigits").is_none()
                && !GRAPHICAL_NUMBER_SHOWN.contains(t)
        };
        let containers: Vec<_> = ComponentType::ALL.iter().copied().filter(of).collect();
        assert_eq!(PASSES_SETTINGS, containers);
    }

    /// [`ANCHORED`] is each type a graph draws at its anchor that has no
    /// `draggable` of its own.
    #[test]
    fn anchored_is_each_anchored_type_with_no_drag_flag() {
        let want: Vec<_> = ComponentType::ALL
            .iter()
            .copied()
            .filter(|t| {
                t.anchor_props().is_some() && !t.prop_defs().iter().any(|d| d.name == "draggable")
            })
            .collect();
        let mut got = ANCHORED.to_vec();
        got.sort_by_key(|t| *t as usize);
        let mut want = want;
        want.sort_by_key(|t| *t as usize);
        assert_eq!(got, want);
    }
}
