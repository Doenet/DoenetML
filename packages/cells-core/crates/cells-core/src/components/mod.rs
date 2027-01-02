//! Component definitions: which props each tag has, where each prop's value
//! comes from, and its default. This is the only place that knows DoenetML
//! tag vocabulary.
//!
//! A prop may be computed from the component's other props by an operator
//! ([`PropFrom::Computed`]), so a value chain such as a `<slider>`'s is data,
//! inverted by the generic operator inverse.
//!
//! Each type is one `component!` block, grouped by family; the list of
//! every type is `component_types!`. The vocabulary those blocks are
//! written in, a type's row and the declarations of its props, attributes
//! and children, is [`decl`]'s.

pub(crate) mod containers;
pub(crate) mod current_actions;
mod decl;
pub(crate) mod define;
pub(crate) mod derived;
pub(crate) mod geometry;
pub(crate) mod inputs;
pub mod one_value;
pub(crate) mod operators;
pub(crate) mod parts;
pub mod prop;
mod shape;
pub(crate) mod structure;
#[cfg(test)]
pub(crate) mod test_only;
pub mod types;
pub(crate) mod values;
// chemistry group
pub(crate) mod chemistry;

pub(crate) use containers::DESCRIBED_THROUGH;
pub use containers::SECTION_TAGS;
pub use decl::*;
pub use shape::{ListShape, Live};
pub(crate) use shape::{SameCell, entry_item_type, entry_row_type};

/// How a reader can set the `x` of a point a function goes through
/// (`PlanCtx::reader_sets_x`, DIAGNOSTICS-2.9, #5193).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum XSet {
    /// By typing, a slider, a button or a grid: exactly.
    Exact,
    /// By free drags alone, from its `x` at load.
    Drag(f64),
    /// Not at all, to a value that matters.
    Never,
    /// Not known at compile.
    Unknown,
}

/// What a made row's prop is ([`ComponentType::made_row_prop`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum MadeRowProp {
    /// Its list's prop at this position.
    Of(usize),
    /// A constant.
    Const(f64),
}
pub use types::{
    AuthorType, Fit, Place, PropType, StandsIn, TypeDecl, TypeKind, Typing, Want,
    accepted_attributes, prop_names, schema,
};

/// The attributes a comparison by `=` is made under, as the current core's
/// `<boolean>` declares them: read where something compares
/// (`compare_attrs`), and accepted where nothing does, changing nothing
/// there as in the current core ([`Flags::compares_nothing`], a
/// `<boolean>` of no comparison).
pub const COMPARE_ATTRS: &[&str] = &[
    "symbolicEquality",
    "expandOnCompare",
    "simplifyOnCompare",
    "unorderedCompare",
    "matchByExactPositions",
    "allowedErrorInNumbers",
    "includeErrorInNumberExponents",
    "allowedErrorIsAbsolute",
    "numSignErrorsMatched",
    "numPeriodicSetMatchesRequired",
    "caseInsensitiveMatch",
    "matchBlanks",
];

/// When a prop the view reads only where it is given is an output
/// ([`ComponentType::sent_if_given`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SentIfGiven {
    /// Unless it is the constant given, its default, or missing.
    Unless(f64),
    /// Where it is computed: a constant one is read as it is written.
    Computed,
}

/// What [`ComponentType::sent_if_given`] answers of any prop it is some of.
const SENT_IF_GIVEN: [SentIfGiven; 3] = [
    SentIfGiven::Unless(0.0),
    SentIfGiven::Unless(1.0),
    SentIfGiven::Computed,
];

impl SentIfGiven {
    /// Whether the prop is an output where it is the constant `value`
    /// (none: where it is computed).
    pub fn is_output(self, value: Option<f64>) -> bool {
        match (self, value) {
            (_, None) => true,
            (SentIfGiven::Unless(default), Some(v)) => !v.is_nan() && v != default,
            (SentIfGiven::Computed, Some(_)) => false,
        }
    }
}

/// What a point a list of points gives takes, beside its style, from the
/// point its reference names (`<list>$B</list>`), with what it is where the
/// entry is written as coordinates; none for one left the missing value.
/// Its label is none, as a point's with none written: an entry of a list
/// has no label (LISTS-1.4, #2984).
pub(crate) const POINT_ROW_SETTINGS: [(&str, Option<f64>); 7] = [
    ("draggable", Some(1.0)),
    ("fixed", Some(0.0)),
    ("fixLocation", Some(0.0)),
    ("label", Some(crate::compile::ir::NO_VALUE)),
    ("labelPosition", None),
    // Drawn open: an endpoint's that gives the entry (#5308).
    ("open", Some(0.0)),
    // The point's own constraints; a list's are `EntryOf::Constrained`.
    ("constraintUsed", Some(0.0)),
];

/// The names a credit has, an answer's or a container's of them.
pub(crate) const CREDITS: [&str; 3] = ["credit", "creditAchieved", "percentCreditAchieved"];

/// Presentation attributes a renderer reads and the core does not, accepted
/// on any element. Every other attribute must be read by the type's
/// planner, or the element is refused.
pub const PRESENTATION_ATTRS: &[&str] = &[
    "displayDecimals",
    "label",
    "labelPosition",
    "layer",
    "styleNumber",
    // How a number shows, beside `displayDecimals`: the display's only,
    // read where the LaTeX is written (`sym::Display`).
    "displayDigits",
    "displaySmallAsZero",
    "padZeros",
    "avoidScientificNotation",
    "displayBlanks",
    // A label made from the name, which the bridge makes where it makes
    // a label (ADR 0080).
    "labelIsName",
];
/// Where a point, a curve or a function puts its label (ADR 0089), its
/// default first: the current core's `labelPosition` valid values.
pub(crate) const POINT_LABEL_POSITIONS: &[&str] = &[
    "upperright",
    "upperleft",
    "lowerright",
    "lowerleft",
    "top",
    "bottom",
    "left",
    "right",
];
/// Where a line, a segment, a ray or a vector puts its label (ADR 0089).
pub(crate) const LINE_LABEL_POSITIONS: &[&str] = &[
    "center",
    "upperright",
    "upperleft",
    "lowerright",
    "lowerleft",
    "top",
    "bottom",
    "left",
    "right",
];
/// Where an input puts its label (ADR 0089): before it by default; the
/// physical values the current core migrates read as the logical ones.
pub(crate) const INPUT_LABEL_POSITIONS: &[&str] = &["start", "end", "left=start", "right=end"];
/// Where a boolean input puts its label: after it by default.
pub(crate) const BOOLEAN_INPUT_LABEL_POSITIONS: &[&str] =
    &["end", "start", "left=start", "right=end"];
/// Presentation attributes a renderer reads and the core does not, accepted
/// on any type with an anchor ([`PropFrom::Anchor`]): where the value sits
/// against its anchor, and whether a drag moves it.
pub const ANCHOR_PRESENTATION_ATTRS: &[&str] = &["positionFromAnchor", "draggable"];
/// The props of where a type drawn at its anchor is, its `anchor`.
const ANCHOR_PARTS: &[&str] = &["anchorX", "anchorY"];
/// A point the core makes (a point list's, a reference child's of two
/// cells): its props that no element gives, each a constant: shown, not
/// constrained, draggable and not held (ADR 0080, ADR 0070, ADR 0087). Not
/// state, so a made point has no essential key.
pub const MADE_POINT: [(&str, f64); 6] = [
    ("hide", 0.0),
    ("constraintUsed", 0.0),
    ("draggable", 1.0),
    ("fixed", 0.0),
    ("fixLocation", 0.0),
    // A point of two coordinates, unless the build says otherwise (#2989).
    ("numDimensions", 2.0),
];
pub use geometry::{MAX_RIGID_VERTICES, MAX_VERTICES};
pub use values::MAX_TUPLE;

/// Declares every component type from one list: the [`ComponentType`] enum,
/// [`ComponentType::ALL`], and `COMPONENT_DEFS`, all in list order. Each
/// entry names a `component!` block's `DEFINITION`. The `#[cfg(test)]`
/// entries come last, so no other type's discriminant depends on them.
macro_rules! component_types {
    (
        $($(#[$doc:meta])* $variant:ident => $def:path $([$tag:literal])?,)*;
        #[cfg(test)] {
            $($(#[$tdoc:meta])* $tvariant:ident => $tdef:path,)*
        }
    ) => {
        /// `repr(u16)` so the renderer can read the type column as a
        /// 16-bit array; the discriminants follow the list in
        /// `component_types!`.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(u16)]
        pub enum ComponentType {
            $(
                $(#[$doc])*
                #[doc = concat!("\n\nDefined by [`", stringify!($def), "`]" $(, ", as `<", $tag, ">`")?, ".")]
                $variant,
            )*
            $(
                #[cfg(test)]
                $(#[$tdoc])*
                #[doc = concat!("\n\nDefined by [`", stringify!($tdef), "`], for tests.")]
                $tvariant,
            )*
        }

        /// The default of number display setting `i` of `ty` where nothing gives
/// it, as the current core's (`returnNumberDisplayStateVariableDefinitions`):
/// 3 digits, 2 decimals and 10^(-14) as zero; 14 digits on a `<round>`, which
/// shows what it computes; 10 digits and no small number as zero on the
/// math inputs. A math's `unordered` is `false`. None for any other prop.
pub(crate) fn display_default(ty: ComponentType, i: usize) -> Option<f64> {
    let def = ty.prop_defs().get(i)?;
    if def.from != PropFrom::Display {
        return None;
    }
    let input = has_own_display_defaults(ty);
    Some(match def.name {
        "displayDigits" if ty == ComponentType::Round => 14.0,
        "displayDigits" if input => 10.0,
        "displayDigits" => 3.0,
        "displayDecimals" => 2.0,
        "displaySmallAsZero" if input => 0.0,
        "displaySmallAsZero" => 1e-14,
        // A math is compared in order unless it says otherwise.
        "unordered" => 0.0,
        _ => return None,
    })
}

/// Whether a type is a choice input: of texts (which an answer's
/// `<choice>`s make, `Role::ImplicitChoiceInput`) or of maths (#3731).
pub(crate) fn is_choice_input(ty: ComponentType) -> bool {
    ty.plays(Role::ImplicitChoiceInput) || ty == ComponentType::MathChoiceInput
}

/// Whether one of type `a` and one of type `b` are of one tag, so one is
/// made from the other: of one type, or both choice inputs (#4426).
pub(crate) fn one_tag(a: ComponentType, b: ComponentType) -> bool {
    a == b || is_choice_input(a) && is_choice_input(b)
}

/// What one of a type `a` made from one of another type `b` of its tag is:
/// a choice input of texts, with choices of maths and of texts (TYPES-2.1).
pub(crate) fn of_both(a: ComponentType, b: ComponentType) -> Option<ComponentType> {
    (a != b && one_tag(a, b)).then_some(ComponentType::ChoiceInput)
}

/// Whether a type's display settings have defaults of its own, not a
/// math's (10 digits, no small number as zero): the math inputs. A reader
/// holding one takes none of them, only those it writes (#3630).
pub(crate) fn has_own_display_defaults(ty: ComponentType) -> bool {
    matches!(
        ty,
        ComponentType::MathInput | ComponentType::MatrixInput | ComponentType::FractionInput
    )
}

impl ComponentType {
            /// Every type, in discriminant order.
            pub const ALL: &[ComponentType] = &[
                $(ComponentType::$variant,)*
                $(#[cfg(test)] ComponentType::$tvariant,)*
            ];
        }

        /// Every type's row, indexed by discriminant.
        /// A `static`, not a `const`: each crate that reads a `const` table
        /// holds its own copy of it and of all it points to, and the wasm
        /// then carries every type's props twice (331 kB of it).
        pub static COMPONENT_DEFS: &[ComponentDef] = &[
            $($def $(.get($tag))?,)*
            $(#[cfg(test)] $tdef,)*
        ];

        /// Each non-test type with the path its entry names
        /// (`geometry::circle::DEFINITION`), and the tag it names of a
        /// `tags { .. }` table (`operators::abs::TAGS["sign"]`), else "".
        #[cfg(test)]
        const DEFINED_IN: &[(ComponentType, &str, &str)] =
            &[$((ComponentType::$variant, stringify!($def), concat!("" $(, $tag)?)),)*];
    };
}

component_types! {
    Document => containers::document::DEFINITION,
    Graph => containers::graph::DEFINITION,
    Point => geometry::point::DEFINITION,
    Number => values::number::DEFINITION,
    NumberInput => inputs::number_input::DEFINITION,
    Slider => inputs::slider::DEFINITION,
    ItemSlider => inputs::item_slider::DEFINITION,
    TextSlider => inputs::item_slider::text::DEFINITION,
    RepeatForSequence => values::structural_sequence::REPEAT_FOR,
    Collect => structure::collect::DEFINITION,
    BooleanInput => inputs::boolean_input::DEFINITION,
    Math => values::math::TAGS["math"],
    Evaluate => values::evaluate::DEFINITION,
    MathInput => inputs::math_input::DEFINITION,
    ChoiceInput => inputs::choice_input::DEFINITION,
    MathChoiceInput => inputs::choice_input::math::DEFINITION,
    Choice => inputs::choice::DEFINITION,
    Circle => geometry::circle::DEFINITION,
    Line => geometry::line::DEFINITION,
    LineSegment => geometry::segment::DEFINITION,
    Polygon => geometry::polygon::DEFINITION,
    PointList => geometry::point_list::DEFINITION,
    VectorList => geometry::vector_list::DEFINITION,
    NumberList => values::number_list::DEFINITION,
    TextList => values::text_list::DEFINITION,
    BooleanList => values::boolean_list::DEFINITION,
    MathList => values::math_list::DEFINITION,
    CappedNumberList => values::capped_number_list::DEFINITION,
    IndexOfList => operators::index_of::list::DEFINITION,
    CappedTextList => values::capped_text_list::DEFINITION,
    CappedBooleanList => values::capped_boolean_list::DEFINITION,
    CappedMathList => values::capped_math_list::DEFINITION,
    CappedPointList => geometry::capped_point_list::DEFINITION,
    MathValue => values::math_value::DEFINITION,
    P => containers::check_work::p::TAGS["p"],
    ShortDescription => containers::short_description::DEFINITION,
    Error => containers::error::DEFINITION,
    Hint => containers::hint::DEFINITION,
    Setup => containers::setup::DEFINITION,
    Parts => containers::parts::DEFINITION,
    LooseOption => containers::loose_option::DEFINITION,
    StickyGroup => containers::sticky_group::DEFINITION,
    Function => values::curve::TAGS["function"],
    Derivative => values::curve::TAGS["derivative"],
    Answer => values::answer::DEFINITION,
    Text => values::text::DEFINITION,
    ConditionalContent => structure::conditional_content::DEFINITION,
    Case => structure::case::DEFINITION,
    Select => structure::select::DEFINITION,
    SelectFromSequence => structure::select_from_sequence::DEFINITION,
    Group => containers::group::TAGS["group"],
    Section => containers::section::DEFINITION,
    Title => containers::title::DEFINITION,
    Ref => containers::reference::DEFINITION,
    List => containers::check_work::block::TAGS["ul"],
    ListItem => containers::check_work::list_item::TAGS["li"],
    InlineMath => containers::inline_math::DEFINITION,
    DisplayMath => containers::display_math::DEFINITION,
    MathRow => containers::math_row::DEFINITION,
    Aside => containers::aside::DEFINITION,
    SideBySide => containers::side_by_side::DEFINITION,
    Stack => containers::stack::DEFINITION,
    Tabular => containers::tabular::TABULAR,
    Spreadsheet => containers::spreadsheet::DEFINITION,
    SpreadsheetGrid => containers::spreadsheet::grid::DEFINITION,
    SpreadsheetRow => containers::spreadsheet::grid_row::DEFINITION,
    SpreadsheetPlace => containers::spreadsheet::place::DEFINITION,
    Row => containers::row::DEFINITION,
    Cell => containers::cell::DEFINITION,
    Legend => containers::legend::DEFINITION,
    TriggerSet => inputs::trigger_set::DEFINITION,
    UpdateValue => inputs::update_value::DEFINITION,
    ClampNumber => values::clamp_number::DEFINITION,
    Tuple => values::tuple::DEFINITION,
    RepeatFor => structure::repeat_for::DEFINITION,
    FunctionIterates => structure::function_iterates::DEFINITION,
    Polyline => geometry::polyline::DEFINITION,
    Boolean => values::boolean::DEFINITION,
    Award => values::award::DEFINITION,
    When => values::when::DEFINITION,
    Response => values::response::DEFINITION,
    TextInput => inputs::text_input::DEFINITION,
    Triangle => geometry::triangle::DEFINITION,
    ConstrainTo => geometry::constrain_to::DEFINITION,
    ConstrainToGrid => geometry::constrain_to_grid::DEFINITION,
    Em => containers::markup::inline::TAGS["em"],
    Alert => containers::markup::inline::TAGS["alert"],
    Term => containers::markup::inline::TAGS["term"],
    Q => containers::markup::inline::TAGS["q"],
    Sq => containers::markup::inline::TAGS["sq"],
    C => containers::markup::inline::TAGS["c"],
    Attr => containers::markup::inline::TAGS["attr"],
    Span => containers::check_work::block::TAGS["span"],
    Tag => containers::markup::inline::TAGS["tag"],
    Tagc => containers::markup::inline::TAGS["tagc"],
    Tage => containers::markup::inline::TAGS["tage"],
    Ndash => containers::markup::character::TAGS["ndash"],
    Mdash => containers::markup::character::TAGS["mdash"],
    Nbsp => containers::markup::character::TAGS["nbsp"],
    Ellipsis => containers::markup::character::TAGS["ellipsis"],
    Lq => containers::markup::character::TAGS["lq"],
    Rq => containers::markup::character::TAGS["rq"],
    Lsq => containers::markup::character::TAGS["lsq"],
    Rsq => containers::markup::character::TAGS["rsq"],
    Br => containers::markup::character::TAGS["br"],
    Hr => containers::markup::character::TAGS["hr"],
    Div => containers::check_work::block::TAGS["div"],
    Pre => containers::markup::block::TAGS["pre"],
    BlockQuote => containers::markup::block::TAGS["blockQuote"],
    Ol => containers::check_work::block::TAGS["ol"],
    Proof => containers::blocks::proof::DEFINITION,
    Solution => containers::blocks::solution::DEFINITION,
    Introduction => containers::check_work::block::TAGS["introduction"],
    Conclusion => containers::check_work::block::TAGS["conclusion"],
    Statement => containers::check_work::block::TAGS["statement"],
    Figure => containers::blocks::figure::DEFINITION,
    Caption => containers::blocks::caption::DEFINITION,
    Footnote => containers::blocks::footnote::DEFINITION,
    PostponeRenderContainer => containers::blocks::postpone_render_container::DEFINITION,
    Abs => operators::abs::TAGS["abs"],
    Sign => operators::abs::TAGS["sign"],
    Floor => operators::abs::TAGS["floor"],
    Ceil => operators::abs::TAGS["ceil"],
    Round => operators::round::DEFINITION,
    SetSmallToZero => operators::set_small_to_zero::DEFINITION,
    WrapNumberPeriodic => operators::wrap_number_periodic::DEFINITION,
    Sum => operators::fold::TAGS["sum"],
    Product => operators::fold::TAGS["product"],
    Mean => operators::fold::TAGS["mean"],
    Median => operators::fold::TAGS["median"],
    Min => operators::fold::TAGS["min"],
    Max => operators::fold::TAGS["max"],
    Mod => operators::fold::TAGS["mod"],
    Gcd => operators::fold::TAGS["gcd"],
    Lcm => operators::fold::TAGS["lcm"],
    Count => operators::fold::TAGS["count"],
    Variance => operators::variance::TAGS["variance"],
    StandardDeviation => operators::variance::TAGS["standardDeviation"],
    And => operators::logic::TAGS["and"],
    Or => operators::logic::TAGS["or"],
    Xor => operators::logic::TAGS["xor"],
    Iff => operators::logic::TAGS["iff"],
    Implies => operators::logic::TAGS["implies"],
    Not => operators::not::DEFINITION,
    IsInteger => operators::is_integer::DEFINITION,
    IsNumber => operators::is_number::DEFINITION,
    IsBetween => operators::is_between::DEFINITION,
    IsBlank => operators::is_blank::DEFINITION,
    Ray => geometry::ray::DEFINITION,
    Vector => geometry::vector::DEFINITION,
    Rectangle => geometry::rectangle::DEFINITION,
    RegularPolygon => geometry::regular_polygon::DEFINITION,
    Angle => geometry::angle::DEFINITION,
    Integer => values::formatted::INTEGER,
    IntComma => values::formatted::INT_COMMA,
    Pluralize => values::pluralize::DEFINITION,
    Table => containers::layout::TABLE,
    SbsGroup => containers::layout::SBS_GROUP,
    Latex => containers::layout::LATEX,
    Pretext => containers::layout::wrapper::TAGS["pretext"],
    Article => containers::layout::wrapper::TAGS["article"],
    Book => containers::layout::wrapper::TAGS["book"],
    AxisLabel => containers::layout::AXIS_LABEL,
    CumulativeSum => operators::scan::TAGS["cumulativeSum"],
    CumulativeProduct => operators::scan::TAGS["cumulativeProduct"],
    CumulativeMin => operators::scan::TAGS["cumulativeMin"],
    CumulativeMax => operators::scan::TAGS["cumulativeMax"],
    Differences => operators::scan::TAGS["differences"],
    ArgMin => operators::index_of::TAGS["argMin"],
    ArgMax => operators::index_of::TAGS["argMax"],
    IndexOf => operators::index_of::TAGS["indexOf"],
    SearchSorted => operators::index_of::TAGS["searchSorted"],
    Sort => operators::sort::TAGS["sort"],
    Shuffle => operators::sort::TAGS["shuffle"],
    Sequence => values::sequence::DEFINITION,
    SelectRandomNumbers => structure::select_random_numbers::DEFINITION,
    SampleRandomNumbers => structure::sample_random_numbers::DEFINITION,
    SelectPrimeNumbers => structure::select_prime_numbers::DEFINITION,
    SamplePrimeNumbers => structure::sample_prime_numbers::DEFINITION,
    AddedChildren => structure::added_children::DEFINITION,
    CaseCondition => structure::case_condition::DEFINITION,
    ClampFunction => values::function_operators::TAGS["clampFunction"],
    WrapFunctionPeriodic => values::function_operators::TAGS["wrapFunctionPeriodic"],
    BestFitLine => geometry::best_fit_line::DEFINITION,
    Intersection => geometry::intersection::DEFINITION,
    EquilibriumPoint => geometry::equilibrium_point::DEFINITION,
    EquilibriumLine => geometry::equilibrium_line::DEFINITION,
    Endpoint => geometry::endpoint::DEFINITION,
    Parabola => geometry::parabola::DEFINITION,
    CallAction => inputs::call_action::DEFINITION,
    FractionInput => inputs::fraction_input::DEFINITION,
    FractionInputPart => inputs::fraction_input::part::DEFINITION,
    PiecewiseFunction => values::piecewise_function::DEFINITION,
    Curve => geometry::curve::DEFINITION,
    BezierControls => geometry::curve::bezier_controls_tag::DEFINITION,
    ControlVectors => geometry::curve::control_vectors_tag::DEFINITION,
    EquilibriumCurve => geometry::equilibrium_curve::DEFINITION,
    Interval => values::interval::DEFINITION,
    SubsetOfReals => values::subset_of_reals::DEFINITION,
    IntervalList => values::interval_list::DEFINITION,
    /// `<list>`: settled at load as the typed list of its entry type (LISTS-1.8).
    UntypedList => values::list::DEFINITION,
    /// A `<list>` of objects or content, settled from one (LISTS-2.5).
    ItemList => values::item_list::DEFINITION,
    StructuralSequence => values::structural_sequence::DEFINITION,
    Matrix => values::matrix::DEFINITION,
    MatrixRow => values::matrix::line::TAGS["matrixRow"],
    MatrixColumn => values::matrix::line::TAGS["matrixColumn"],
    CappedMatrixRow => values::matrix::capped_line::TAGS["matrixRow"],
    CappedMatrixColumn => values::matrix::capped_line::TAGS["matrixColumn"],
    MatrixInput => inputs::matrix_input::DEFINITION,
    BoundMatrixInput => inputs::matrix_input::bound::DEFINITION,
    MatrixInputRow => inputs::matrix_input::row::DEFINITION,
    BoundMatrixInputRow => inputs::matrix_input::bound_row::DEFINITION,
    MatrixInputCell => inputs::matrix_input::cell::DEFINITION,
    Page => containers::blocks::page::DEFINITION,
    /// `<cascade>`: steps revealed as the ones before them are complete
    /// (ADR 0062).
    Cascade => containers::cascade::DEFINITION,
    /// `<cascadeMessage>`: what a cascade shows for a gap between its
    /// steps, a `<p>`.
    CascadeMessage => containers::check_work::p::TAGS["cascadeMessage"],
    /// A `<mathList>` over a math value (ADR 0063).
    OverValueMathList => values::over_value::math_list::DEFINITION,
    /// A `<numberList>` over a math value (ADR 0063).
    OverValueNumberList => values::over_value::number_list::DEFINITION,
    OverValueTextList => values::over_text::text_list::DEFINITION,
    OverValueBooleanList => values::over_text::boolean_list::DEFINITION,
    /// A `<pointList>` over a math value (ADR 0063).
    OverValuePointList => values::over_value::point_list::DEFINITION,
    /// A `<vectorList>` over a math value (ADR 0063, ADR 0137 amended).
    OverValueVectorList => values::over_value::vector_list::DEFINITION,
    /// `<summaryStatistics>`: statistics of the finite values of its
    /// operands.
    SummaryStatistics => operators::summary_statistics::DEFINITION,
    /// `<sampleMultivariateRandomNumber>`: one number per category, drawn
    /// together at load.
    SampleMultivariateRandomNumber => structure::sample_multivariate_random_number::DEFINITION,
    /// `<attractTo>` among a point's constraints.
    AttractTo => geometry::attract_to::DEFINITION,
    /// A `<pointList>` of one entry of a point list chosen by an index, a
    /// count of 0 or 1 (ADR 0074).
    PointListEntry => geometry::point_list_entry::DEFINITION,
    /// A `<sequence type="letters">` whose count follows a value: its
    /// items texts (ADR 0074).
    StructuralLetterSequence => values::structural_sequence::LETTERS,
    StructuralMathSequence => values::structural_sequence::MATHS,
    /// `<label>`: a component's label, with its text as a value (ADR
    /// 0024, ADR 0075).
    Label => containers::label::DEFINITION,
    /// A `<polyline>` whose vertices are a repeat's points (ADR 0075).
    PolylineOverIterations => geometry::over_iterations::polyline::DEFINITION,
    /// A `<polygon>` whose vertices are a repeat's points (ADR 0075).
    PolygonOverIterations => geometry::over_iterations::polygon::DEFINITION,
    /// A `<curve>` through points whose count a value gives (#5262).
    CurveThroughLive => geometry::curve::THROUGH_LIVE,
    /// `<sortIndices>`: the positions of its operands in sorted order.
    SortIndices => operators::sort_indices::DEFINITION,
    /// `<binCounts>`: how many operands fall in each bin (ADR 0078).
    BinCounts => operators::bin_counts::DEFINITION,
    /// `<tally>`: how many operands equal each declared category (ADR
    /// 0078).
    Tally => operators::tally::DEFINITION,
    /// `<image>`: an image laid out in the flow (ADR 0078).
    Image => containers::image::DEFINITION,
    /// `<video>`: a video laid out in the flow (ADR 0078).
    Video => containers::video::DEFINITION,
    /// `<variantControl>`: the document's or a section's variants, read
    /// when compiled (ADR 0085).
    VariantControl => structure::variant_control::DEFINITION,
    /// `<attractToGrid>` among a point's constraints (ADR 0080).
    AttractToGrid => geometry::attract_to_grid::DEFINITION,
    /// `<constrainToGraph>` among a point's constraints (ADR 0080).
    ConstrainToGraph => geometry::constrain_to_graph::DEFINITION,
    /// `<constrainToInterior>` among a point's constraints (ADR 0080).
    ConstrainToInterior => geometry::constrain_to_interior::DEFINITION,
    ConstrainToAngles => geometry::constrain_to_angles::DEFINITION,
    AttractToAngles => geometry::attract_to_angles::DEFINITION,
    /// `<styleDefinition>`: what a style number means in its scope,
    /// settled at load (ADR 0084).
    StyleDefinition => containers::style::style_definition::DEFINITION,
    /// `<stylePalette>`: the palette a scope's styles start from (ADR 0084).
    StylePalette => containers::style::style_palette::DEFINITION,
    /// `<styleDefinitions>`: a setup's wrapper of style definitions (ADR 0084).
    StyleDefinitions => containers::style::style_definitions::DEFINITION,
    /// `<column>` of a tabular or spreadsheet: presentation only (ADR 0089).
    Col => containers::layout::COL,
    /// `<slopeField>`: marks of a function's slope over a graph (ADR 0092).
    SlopeField => geometry::field::TAGS["slopeField"],
    /// `<vectorField>`: arrows of a function's two outputs over a graph
    /// (ADR 0092).
    VectorField => geometry::field::TAGS["vectorField"],
    /// A `<pointList>` of a repeat's points: one extending a
    /// `<regularPolygon>`'s vertices (ADR 0091).
    PointListOverIterations => geometry::over_iterations::point_list::DEFINITION,
    /// `<considerAsResponses>` in an `<answer>`: the values it names are
    /// responses the answer records at submit (ADR 0098).
    ConsiderAsResponses => values::consider_as_responses::DEFINITION,
    /// `<coords>`: a math whose tuples are vectors.
    Coords => values::math::TAGS["coords"],
    /// `<extractMath>`: a part of a math (ADR 0104).
    ExtractMath => operators::extract_math::DEFINITION,
    /// `<extractMathOperator>`: a math's top operator, a text (ADR 0104).
    ExtractMathOperator => operators::extract_math_operator::DEFINITION,
    /// A `<repeatForSequence>` of letters or math, its values counted
    /// when compiled (ADR 0074).
    RepeatForTypedSequence => structure::repeat_for_typed_sequence::DEFINITION,
    /// A `<repeatForSequence>` of letters whose parameters follow a value,
    /// its count a structural cell (#3793).
    RepeatForLetterSequence => values::structural_sequence::REPEAT_FOR_LETTERS,
    /// A `<repeatForSequence>` of maths whose parameters follow a value,
    /// its count a structural cell (#3793).
    RepeatForMathSequence => values::structural_sequence::REPEAT_FOR_MATHS,
    /// `<men>`: a displayed equation, numbered (ADR 0044, amended).
    NumberedEquation => containers::numbered_equation::DEFINITION,
    /// `<mdn>`: aligned equations, each row numbered (ADR 0044, amended).
    NumberedDisplayMath => containers::numbered_display_math::DEFINITION,
    // markup-text group
    /// `<delete>`: text marked deleted.
    Delete => containers::markup::inline::TAGS["delete"],
    /// `<insert>`: text marked inserted.
    Insert => containers::markup::inline::TAGS["insert"],
    /// `<givenAnswer>`: a solution named an answer.
    GivenAnswer => containers::blocks::given_answer::DEFINITION,
    /// `<description>`: a longer description of what holds it.
    Description => containers::description::DEFINITION,
    /// `<annotations>`: a graph's annotations for screen readers (ADR 0119).
    Annotations => containers::annotations::DEFINITION,
    /// `<annotation>`: one of them (ADR 0119).
    Annotation => containers::annotation::DEFINITION,
    /// `<cellBlock>`: a block of a spreadsheet's cells.
    CellBlock => containers::cell_block::DEFINITION,
    /// `<lorem>`: placeholder text (ADR 0119).
    Lorem => structure::lorem::LOREM,
    /// `<displayDoenetML>`: DoenetML shown as text (ADR 0119).
    DisplayDoenetML => values::display_doenetml::DEFINITION,
    /// `<componentSize>`: a size written as text (CORE-REQUESTS row 212).
    ComponentSize => values::component_size::DEFINITION,
    // parsons group
    /// `<parsons>`: blocks a student arranges into a solution column.
    Parsons => inputs::parsons::DEFINITION,
    /// `<block>`: one block of a `<parsons>`.
    Block => inputs::parsons::block::DEFINITION,
    /// `<anyOrder>`: a `<parsons>`' blocks that may come in any order.
    AnyOrder => inputs::parsons::any_order::DEFINITION,
    /// `<matching>`: premises a student matches to responses.
    Matching => inputs::matching::DEFINITION,
    /// `<premise>` in a `<matching>`.
    Premise => inputs::matching::premise::DEFINITION,
    /// `<response>` in a `<matching>`.
    MatchResponse => inputs::matching::response::DEFINITION,
    /// `<match>`: premises and their response, in a `<matching>`.
    Match => inputs::matching::group::DEFINITION,
    /// `<cardSort>`: cards a student sorts into piles.
    CardSort => inputs::card_sort::DEFINITION,
    /// `<card>` in a `<cardSort>`.
    Card => inputs::card_sort::card::DEFINITION,
    /// `<pile>`: cards that belong together, in a `<cardSort>`.
    Pile => inputs::card_sort::pile::DEFINITION,
    /// `<pretzel>`: problems a student numbers back into order.
    Pretzel => inputs::pretzel::DEFINITION,
    /// `_pretzelArranger`: what the parser wraps a `<pretzel>`'s children in.
    PretzelArranger => inputs::pretzel::arranger::DEFINITION,
    /// `<problem>` in a `<pretzel>`.
    PretzelProblem => inputs::pretzel::problem::DEFINITION,
    /// The box a `<pretzel>`'s problem owns.
    PretzelResponse => inputs::pretzel::response::DEFINITION,
    // chemistry group
    Atom => chemistry::atom::DEFINITION,
    Ion => chemistry::ion::DEFINITION,
    IonicCompound => chemistry::ionic_compound::DEFINITION,
    ElectronConfiguration => chemistry::electron_configuration::DEFINITION,
    OrbitalDiagram => chemistry::orbital_diagram::DEFINITION,
    OrbitalDiagramInput => chemistry::orbital_diagram_input::DEFINITION,
    // math-operators group
    /// `<solveEquations>`: the numerical solutions of an equation.
    SolveEquations => operators::solve_equations::DEFINITION,
    /// `<convertSetToList>`: a set's distinct entries as a list.
    ConvertSetToList => operators::convert_set_to_list::DEFINITION,
    /// `<eigenDecomposition>`: a matrix's eigenvalues and eigenvectors.
    EigenDecomposition => operators::eigen_decomposition::DEFINITION,
    /// `<hasSameFactoring>`: whether two maths are factored alike.
    HasSameFactoring => operators::has_same_factoring::DEFINITION,
    /// `<matchesPattern>`: whether a math matches a pattern.
    MatchesPattern => operators::matches_pattern::DEFINITION,
    /// `<substitute>`: a math with a symbol replaced.
    Substitute => operators::substitute::DEFINITION,
    /// `<substitute type="text">`: a text with a match replaced.
    SubstituteText => operators::substitute::text::DEFINITION,
    Split => operators::split::DEFINITION,
    TextPieces => operators::split::pieces::DEFINITION,
    Iterates => structure::function_iterates::shown::DEFINITION,
    Series => operators::series::DEFINITION,
    // structure-pages group
    /// `<paginator>`: a block showing one of its children at a time.
    Paginator => containers::paginator::DEFINITION,
    /// `<paginatorControls>`: the buttons that turn a paginator's pages.
    PaginatorControls => containers::paginator::CONTROLS,
    /// `<animateFromSequence>`: a value stepped through a sequence, a step
    /// an action the host calls on its clock (ADR 0116).
    AnimateFromSequence => inputs::animate_from_sequence::DEFINITION,
    /// `<feedbackDefinition>`: what a feedback code means in its section,
    /// read when compiled.
    FeedbackDefinition => values::feedback_definition::DEFINITION,
    /// `<module>`: a group whose `<moduleAttributes>` declare the
    /// attributes it, and a copy of it, may write (ADR 0117).
    Module => containers::module::DEFINITION,
    /// `<moduleAttributes>`: a module's attributes, each its default.
    ModuleAttributes => containers::module::ATTRIBUTES,
    // inputs-ode group
    /// `<odeSystem>`: a system of first-order ODEs and its numerical
    /// solution (ADR 0118).
    OdeSystem => values::ode_system::DEFINITION,
    /// `<rightHandSide>`: a math that is an equation of an `<odeSystem>`.
    RightHandSide => values::math::TAGS["rightHandSide"],
    /// `<codeEditor>`: an editor of text, its edit in progress its
    /// `immediateValue` until committed (ADR 0118).
    CodeEditor => inputs::code_editor::DEFINITION,
    /// `<subsetOfRealsInput>`: a number line on which a subset of the
    /// reals is marked (ADR 0118).
    SubsetOfRealsInput => inputs::subset_of_reals_input::DEFINITION,
    // regions-geometry group
    /// `<pegboard>`: a lattice of pegs over its graph.
    Pegboard => geometry::pegboard::DEFINITION,
    /// `<regionHalfPlane>`: a half-plane a point may be constrained to.
    RegionHalfPlane => geometry::region_half_plane::DEFINITION,
    /// `<regionBetweenCurves>`: the region between two functions' graphs.
    RegionBetweenCurves => geometry::region_between_curves::DEFINITION,
    /// `<regionBetweenCurveXAxis>`: the region between a function's graph
    /// and the x-axis.
    RegionBetweenCurveXAxis => geometry::region_between_curve_x_axis::DEFINITION,
    /// `<cobwebPolyline>`: a cobweb diagram of iterating a function.
    CobwebPolyline => geometry::cobweb_polyline::DEFINITION,
    /// `<periodicSet>`: a periodic set of numbers.
    PeriodicSet => values::periodic_set::DEFINITION,
    /// `<chart>`: the data of a chart of one series of values.
    Chart => values::chart::DEFINITION,
    /// `<attractToConstraint>` among a point's constraints (ADR 0080).
    AttractToConstraint => geometry::attract_to_constraint::DEFINITION,
    /// `<constraintUnion>` among a point's constraints (ADR 0080).
    ConstraintUnion => geometry::constraint_union::DEFINITION,
    ;
    #[cfg(test)] {
        /// `<testValue>`: planned from its table alone.
        TestValue => test_only::test_value::DEFINITION,
        /// `<testShape>`: planned by a function inside `plan_with_extend`.
        TestShape => test_only::test_shape::DEFINITION,
        /// `<testList>`: a list of points, planned by a function.
        TestList => test_only::test_list::DEFINITION,
    }
}

/// The type that plays each role, by `Role` discriminant: found, and
/// checked to be exactly one, when the crate compiles.
const ROLE_TYPES: [ComponentType; Role::ALL.len()] = {
    let mut found: [Option<ComponentType>; Role::ALL.len()] = [None; Role::ALL.len()];
    let mut i = 0;
    while i < COMPONENT_DEFS.len() {
        let roles = COMPONENT_DEFS[i].roles;
        let mut j = 0;
        while j < roles.len() {
            let r = roles[j] as usize;
            assert!(found[r].is_none(), "a role is claimed by two types");
            found[r] = Some(ComponentType::ALL[i]);
            j += 1;
        }
        i += 1;
    }
    let mut out = [ComponentType::ALL[0]; Role::ALL.len()];
    let mut r = 0;
    while r < Role::ALL.len() {
        assert!(
            Role::ALL[r] as usize == r,
            "Role::ALL is in declaration order"
        );
        out[r] = match found[r] {
            Some(ty) => ty,
            None => panic!("a role no type claims"),
        };
        r += 1;
    }
    out
};

impl Role {
    /// The type that plays the role.
    pub const fn ty(self) -> ComponentType {
        ROLE_TYPES[self as usize]
    }
}

/// What a prop is, by its type's table ([`ComponentType::is_input_prop`],
/// [`ComponentType::is_root_prop`]).
struct PropMarks {
    input: bool,
    root: bool,
}

impl ComponentType {
    /// Whether the type plays `role`.
    pub fn plays(self, role: Role) -> bool {
        role.ty() == self
    }

    /// Whether a component of this type is a function: a `<function>`, a
    /// derivative, a function operator or a piecewise function.
    pub(crate) fn is_function(self) -> bool {
        let has = |name: &str| self.prop_defs().iter().any(|d| d.name == name);
        self.plays(Role::Function)
            || self.plays(Role::PiecewiseFunction)
            || (has("numOutputs") && (has("variablesExpr") || has("evalExpr")))
    }

    /// The type's row in `COMPONENT_DEFS`.
    pub fn def(self) -> &'static ComponentDef {
        &COMPONENT_DEFS[self as usize]
    }

    /// The argument its `tags { .. }` table's row hands the planner, which
    /// the macro's wrapper reads for it. Panics for a type with none of type
    /// `V`, which the table's compile-time checks rule out.
    pub(crate) fn planner_argument<V: 'static>(self) -> &'static V {
        self.def()
            .planner_argument
            .and_then(|v| v.downcast_ref())
            .unwrap_or_else(|| {
                panic!(
                    "<{}> has no planner argument of type {}",
                    self.tag(),
                    std::any::type_name::<V>()
                )
            })
    }

    /// The type a tag in the source makes, if any; internal types have none.
    pub fn from_tag(tag: &str) -> Option<Self> {
        static BY_TAG: std::sync::OnceLock<crate::fx::HashMap<&'static str, ComponentType>> =
            std::sync::OnceLock::new();
        let by_tag = BY_TAG.get_or_init(|| {
            ComponentType::ALL
                .iter()
                .filter(|k| !k.def().flags.internal)
                .flat_map(|&k| k.def().tags.iter().map(move |&t| (t, k)))
                // A matching's, by the name it is written with wherever it
                // is: in a setup or a group, for a matching to copy.
                .chain([("response", ComponentType::MatchResponse)])
                .collect()
        });
        by_tag.get(tag).copied()
    }

    /// The type an element of this type is, given whether each attribute
    /// it carries holds literal numbers only (`is_literal`): a
    /// structural sequence's (ADR 0041) when one its count follows does
    /// not, else this.
    pub fn laid_out(self, is_literal: impl Fn(&str) -> bool) -> ComponentType {
        match self.def().structural {
            Some(s) if !s.when.iter().all(|a| is_literal(a)) => s.is,
            _ => self,
        }
    }

    /// The type an element of this type is when its content is one
    /// reference to a math value (ADR 0063): a list whose count follows
    /// the value, settled by outlining once names resolve.
    pub fn over_value(self) -> Option<ComponentType> {
        self.def().over_value
    }

    /// The type an element of this type is when its points attribute
    /// names a structural sequence of points (ADR 0075), settled by
    /// outlining once names resolve.
    pub fn over_iterations(self) -> Option<ComponentType> {
        self.def().over_iterations
    }

    /// Whether the type is a list over a math value (ADR 0063): what some
    /// type's [`over_value`](Self::over_value) names.
    pub fn is_over_value(self) -> bool {
        // Asked of each instance a build makes, so not a scan of the types.
        const OVER: [bool; ComponentType::ALL.len()] = {
            let mut over = [false; ComponentType::ALL.len()];
            let mut i = 0;
            while i < over.len() {
                if let Some(t) = COMPONENT_DEFS[i].over_value {
                    over[t as usize] = true;
                }
                i += 1;
            }
            over
        };
        OVER[self as usize]
    }

    /// Whether a component of the type shows what it holds as a list of
    /// items (LISTS-1.1): a repeat's iterations, a collect's gathered
    /// components, each one item.
    pub fn lists_items(self) -> bool {
        matches!(self.structure_kind(), Some(StructureKind::Repeat { .. }))
            || self.def().machinery == Some(Machinery::Collect)
    }

    /// Whether a component of the type gathers components of their own (a
    /// collect's copies): an entry of it is a component, held as its source
    /// plans it, not as the gathering element is (#3292).
    pub fn gathers_components(self) -> bool {
        self.def().machinery == Some(Machinery::Collect)
    }

    /// How many of the `n` components a gathering element of this type
    /// (a collect), planned with `props`, finds it gathers: at most its
    /// literal `maxNumber`, the first ones; all of them without one, or
    /// with one that can change, which the build applies (#3832).
    pub(crate) fn gathered(self, props: &[crate::compile::ir::Source], n: usize) -> usize {
        use crate::compile::ir::{Leaf, Source};
        match self.prop_index("maxNumber").and_then(|pi| props.get(pi)) {
            Some(Source::Leaf(Leaf::Const(m))) if *m <= 0.0 => 0,
            Some(Source::Leaf(Leaf::Const(m))) if m.is_finite() => n.min(m.floor() as usize),
            _ => n,
        }
    }

    /// The type a child element of tag `tag` is under an element of this
    /// type (ADR 0055): the one the type declares for the tag, else the
    /// tag's own.
    pub fn child_type(self, tag: &str) -> Option<ComponentType> {
        self.def()
            .child_types
            .iter()
            .find(|(t, _)| *t == tag)
            .map(|&(_, ty)| ty)
            .or_else(|| ComponentType::from_tag(tag))
    }

    /// The tag the type shows as: the first of its tags.
    pub fn tag(self) -> &'static str {
        self.def().tags[0]
    }

    /// Single-cell props, in declaration order.
    pub fn prop_defs(self) -> &'static [&'static PropDef] {
        self.def().props
    }

    /// The prop of `member` a stand-in of this type reads at its prop `pi`
    /// (a choice's case of another type whose type joins at this one, ADR
    /// 0076 §5): the same position for a member of this type, else the
    /// prop of the same name, if it has one.
    pub fn stand_in_prop(self, member: ComponentType, pi: usize) -> Option<usize> {
        if member == self {
            return Some(pi);
        }
        member.prop_index(self.prop_defs().get(pi)?.name)
    }

    /// The table position of the single-cell prop `name`, current core spellings
    /// accepted.
    pub fn prop_index(self, name: &str) -> Option<usize> {
        let name = self.canonical_prop(name);
        self.prop_defs().iter().position(|p| p.name == name)
    }

    /// Of `children`, each with its type, in the order written, the ones
    /// this type supersedes (REFERENCES-1.7): of each type of child it uses
    /// only one of ([`ComponentDef::read_once`]), every one but the last.
    /// The one rule the compile pass, the planners and the view all read.
    pub fn superseded<K>(
        self,
        children: impl DoubleEndedIterator<Item = (K, ComponentType)>,
    ) -> Vec<K> {
        let read_once = self.def().read_once;
        let mut seen: Vec<ComponentType> = Vec::new();
        let mut out = Vec::new();
        for (k, ty) in children.rev() {
            if !read_once.contains(&ty) {
                continue;
            }
            if seen.contains(&ty) {
                out.push(k);
            } else {
                seen.push(ty);
            }
        }
        out.reverse();
        out
    }

    /// The prop an author's `name` reads, in any spelling the type takes;
    /// none for a name that is the core's alone ([`ListProp::unnamed`]), nor
    /// for a list's own entries.
    pub fn named_prop(self, name: &str) -> Option<PropSel> {
        if self.list().is_some_and(|l| l.unnamed.contains(&name)) {
            return None;
        }
        // One the type spells in another case (`circumradius`, whose
        // property is `circumRadius`) is the core's own spelling, which an
        // author's reference doesn't name (NAMES-2.2, #5344).
        if (self.def().alternate_names.iter())
            .any(|(from, to)| *to == name && *from != name && from.eq_ignore_ascii_case(name))
        {
            return None;
        }
        let name = self.canonical_prop(name);
        self.resolve_prop(name)
            .filter(|&sel| !self.is_its_own_entries(name, sel))
    }

    /// Whether `sel`, read by `name`, is the entries of a list, or one of
    /// them: the list itself, which `$l` and `$l[2]` read, no property it
    /// has (LISTS-2.3). A line's `points` are a property of the line, and a
    /// chart's `values` one of the chart ([`ListProp::named`]).
    fn is_its_own_entries(self, name: &str, sel: PropSel) -> bool {
        matches!(
            sel,
            PropSel::At(PropAt::List | PropAt::Item(_) | PropAt::Coord(..))
        ) && self.list().is_some_and(|l| {
            !l.named.contains(&name)
                && self
                    .def()
                    .default_prop
                    .is_some_and(|own| l.names.contains(&own))
        })
    }

    /// A prop name with the current core's spellings mapped to ours.
    pub fn canonical_prop(self, name: &str) -> &str {
        // `numValues` alone needs the table read (`alternate_names`).
        if name != "numValues" {
            return self
                .def()
                .alternate_names
                .iter()
                .find(|(from, _)| *from == name)
                .map_or(name, |(_, to)| to);
        }
        self.alternate_names()
            .find(|(from, _)| *from == name)
            .map_or(name, |(_, to)| to)
    }

    /// The current core's spellings of its props, each with ours: the
    /// type's own, and `numValues` for a `numComponents` prop unless the
    /// type opts out ([`Flags::no_num_values`]).
    pub fn alternate_names(self) -> impl Iterator<Item = (&'static str, &'static str)> {
        let def = self.def();
        let num_values = (!def.flags.no_num_values
            && self.prop_defs().iter().any(|p| p.name == "numComponents"))
        .then_some(("numValues", "numComponents"));
        def.alternate_names.iter().copied().chain(num_values)
    }

    /// Whether `name` is one of the names made for each entry by rule, a
    /// word and the entry's number (`$P.x2`, `$g.vertex2`, `$t.vertexX1_2`,
    /// `$v.headX1`), deprecated for the index form (PROPERTIES-1.5, #3448):
    /// not a prop of the type's own, nor a name it defines on purpose
    /// (`coeffVar1`, a spelling of its `coeffvar1`). A segment's
    /// `endpoint1` is one.
    pub fn is_entry_name(self, name: &str) -> bool {
        if self.prop_defs().iter().any(|p| p.name == name) {
            return false;
        }
        // `vertexX1_2`: the entry, then its coordinate.
        let head = match name.rsplit_once('_') {
            Some((head, tail)) if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) => {
                head
            }
            _ => name,
        };
        let word = head.trim_end_matches(|c: char| c.is_ascii_digit());
        if word.is_empty() || word.len() == head.len() {
            return false;
        }
        if self.entry_of_prop(name).is_some() {
            return true;
        }
        // A segment's `endpoint1`, `endpoint2`: a family numbered by entry.
        if self.def().combined_props.iter().any(|(n, _)| *n == name) {
            return true;
        }
        if let Some((_, to)) = self.alternate_names().find(|(from, _)| *from == name) {
            return !to.bytes().any(|b| b.is_ascii_digit());
        }
        if word == "x" && head.len() == name.len() {
            return true;
        }
        let Some(list) = self.list() else {
            return false;
        };
        let item_x = format!("{}X", list.item);
        word == list.item
            || word == item_x
            || self
                .given_list()
                .is_some_and(|(_, coords, alt)| coords.contains(&word) || alt == Some(word))
    }

    /// The prop whose entry `name` is, by the name made for it, and the
    /// entry's number, where the prop holds its entries in one math: a
    /// pattern's `patternMatch2`, `patternMatches[2]` (PROPERTIES-1.5,
    /// #5872).
    pub fn entry_of_prop(self, name: &str) -> Option<(&'static str, i64)> {
        if self != ComponentType::MatchesPattern {
            return None;
        }
        let digits = name.strip_prefix("patternMatch")?;
        if !digits.bytes().all(|b| b.is_ascii_digit()) || digits.starts_with('0') {
            return None;
        }
        Some(("patternMatches", digits.parse().ok()?))
    }

    /// A prop made of several single-cell props: one of the type's combined
    /// props, or an array item by name (`vertex3`, `point1`).
    pub fn combined_prop(self, name: &str) -> Option<&'static [&'static str]> {
        let def = self.def();
        if let Some((_, parts)) = def.combined_props.iter().find(|(v, _)| *v == name) {
            return Some(*parts);
        }
        // Where a type drawn at its anchor is, a point, as the current
        // core's `anchor` (#2866).
        if name == "anchor" && self.anchor_props().is_some() {
            return Some(ANCHOR_PARTS);
        }
        let list = def.list.as_ref()?;
        let ListPoints::Table(points) = list.points else {
            return None;
        };
        let k: usize = name.strip_prefix(list.item)?.parse().ok()?;
        (1..=points.len()).contains(&k).then(|| &points[k - 1][..])
    }

    /// The names of the type's combined props ([`Self::combined_prop`]):
    /// its own, then `anchor` where it is drawn at one.
    pub fn combined_names(self) -> impl Iterator<Item = &'static str> {
        let own = self.def().combined_props.iter().map(|(n, _)| *n);
        let anchor = (self.combined_prop("anchor") == Some(ANCHOR_PARTS)
            && !self
                .def()
                .combined_props
                .iter()
                .any(|(n, _)| *n == "anchor"))
        .then_some("anchor");
        own.chain(anchor)
    }

    /// The type's list prop, if it has one.
    pub fn list(self) -> Option<&'static ListProp> {
        self.def().list.as_ref()
    }

    /// The coordinate names of the type's list when its points are as many
    /// as an element was given ([`ListPoints::Given`]), with the list.
    fn given_list(
        self,
    ) -> Option<(
        &'static ListProp,
        &'static [&'static str],
        Option<&'static str>,
    )> {
        let list = self.list()?;
        match list.points {
            ListPoints::Given {
                coords,
                alternate_name,
                ..
            } => Some((list, coords, alternate_name)),
            ListPoints::Table(_) => None,
        }
    }

    /// The cell names of an entry of the type's list when its entries are
    /// as many as an element was given, stored after the table: `throughX`
    /// and `throughY`, or a value list's one, `number`.
    pub fn given_coords(self) -> Option<&'static [&'static str]> {
        self.given_list().map(|(_, coords, _)| coords)
    }

    /// Whether an element of the type has public ports after its table's:
    /// a given list's entries, or the named sequences of any list (a line's
    /// `variables`, its points being table props).
    pub fn has_list_ports(self) -> bool {
        self.given_coords().is_some() || self.shape().n_sequences() > 0
    }

    /// How many cells an entry of the type's given list is: two for a
    /// point, one for a value (ADR 0041); 0 without a given list.
    pub fn list_width(self) -> usize {
        self.given_coords().map_or(0, <[_]>::len)
    }

    /// What a `$ref` child naming `sel` of this type shows as, when the
    /// port alone says: an entry of a boolean list is a boolean (ADR 0041),
    /// and so is a prop declared to hold one (ADR 0077).
    pub fn shows_as(self, sel: PropSel) -> Option<Role> {
        match sel {
            // A boolean flag, or a prop the type declares a boolean (a
            // `<boolean>`'s `value`, #3544).
            PropSel::At(PropAt::Position(i))
                if self.prop_defs().get(i).is_some_and(|d| {
                    d.boolean || self.prop_type(d.name).is_some_and(PropType::is_boolean)
                }) =>
            {
                Some(Role::BooleanValue)
            }
            PropSel::At(PropAt::List | PropAt::Item(_) | PropAt::Coord(..))
                if self.list_entry() == Some(EntryKind::Boolean) =>
            {
                Some(Role::BooleanValue)
            }
            // An entry of a named sequence the type declares a list of
            // booleans (a cobweb's `correctVertices`, a response's
            // boolean entries).
            PropSel::At(PropAt::Sequence(_))
                if self.sel_type(sel).is_some_and(
                    |t| matches!(t, PropType::ListOf(e) if PropType::Is(e).is_boolean()),
                ) =>
            {
                Some(Role::BooleanValue)
            }
            // A flag read up the tree (ADR 0133).
            PropSel::Derived { op, .. } if derived::up_flag(op) => Some(Role::BooleanValue),
            // A flag echoed where a reference reads it (ADR 0124, 0127).
            PropSel::Derived { op, .. }
                if derived::echo_of(op).is_some_and(|e| {
                    e.boolean()
                        || self
                            .prop_type(derived::DERIVED[op as usize].name)
                            .is_some_and(PropType::is_boolean)
                }) =>
            {
                Some(Role::BooleanValue)
            }
            _ => None,
        }
    }

    /// Whether the type declares the prop at `sel` a math (ADR 0076 §7):
    /// one the current core makes a math of where a reference names it,
    /// whatever cell holds it (a circle's radius, a list operator's
    /// entry; CORE-REQUESTS row 117). Asked only where a reference shows
    /// one value, so a list prop there is one of its entries.
    pub fn declares_math(self, sel: PropSel) -> bool {
        if matches!(sel, PropSel::Derived { .. }) {
            return false;
        }
        match self.prop_type(&self.sel_name(sel)) {
            Some(PropType::Is(ComponentType::Math)) => true,
            // One entry of a list of maths, where a reference names the
            // list with an index (`$total[4]`).
            Some(PropType::ListOf(ComponentType::Math)) => {
                matches!(sel, PropSel::At(PropAt::List) | PropSel::TableList)
            }
            _ => false,
        }
    }

    /// Whether the prop at `sel`, or with `entry` an entry of it, may be
    /// held as a number and is a math to an author: a point's coordinate
    /// (`$P.x`, `$C.center.x`) or the list of them (`$P.xs`), an entry of a
    /// math (`$m[2]`), or a measure made of coordinates
    /// ([`types::MEASURES_AS_MATH`]).
    pub fn math_held_as_number(self, sel: PropSel, entry: bool) -> bool {
        let at = match sel {
            PropSel::At(at) => at,
            PropSel::Parts { list, .. } => return list,
            _ => return false,
        };
        if matches!(at, PropAt::Coord(..)) {
            return true;
        }
        let name = self.sel_name(sel);
        match self.prop_type(&name) {
            Some(PropType::ListOf(ComponentType::Math)) => entry,
            Some(PropType::Is(ComponentType::Number)) => {
                let axis = name.trim_end_matches(|c: char| c.is_ascii_digit());
                matches!(at, PropAt::Position(_))
                    && (matches!(axis, "x" | "y" | "z")
                        || axis.ends_with(['X', 'Y', 'Z'])
                        || types::MEASURES_AS_MATH.contains(&(self, &*name)))
            }
            _ => false,
        }
    }

    /// Where an answer, a scored item or a container of them keeps the
    /// digits its credit shows, when `sel` is its credit
    /// (`displayDigitsForCreditAchieved`, #3760): `credit`,
    /// `creditAchieved` or `percentCreditAchieved`.
    pub fn credit_digits(self, sel: PropSel) -> Option<usize> {
        let digits = self.prop_index("displayDigitsForCreditAchieved")?;
        CREDITS
            .iter()
            .filter_map(|n| self.prop_index(n))
            .any(|i| sel == PropSel::At(PropAt::Position(i)))
            .then_some(digits)
    }

    /// Where a component of the type holds display setting `name` of its
    /// property at `sel`: a credit's digits are a setting of their own.
    pub fn setting_of(self, name: &str, sel: Option<PropSel>) -> Option<usize> {
        let credit = sel
            .filter(|_| name == "displayDigits")
            .and_then(|sel| self.credit_digits(sel));
        credit.or_else(|| self.prop_index(name))
    }

    /// Whether the prop at `sel` is one its element types
    /// ([`PropType::ByElement`]): an answer's `submitted` and `response`,
    /// which planning decides (#3706).
    pub fn prop_by_element(self, sel: PropSel) -> bool {
        match sel {
            PropSel::At(PropAt::Position(i)) => self
                .prop_defs()
                .get(i)
                .and_then(|d| self.prop_type(d.name))
                .is_some_and(|ty| ty == PropType::ByElement),
            _ => false,
        }
    }

    /// What an entry of the type's given list is, if it has one.
    pub fn list_entry(self) -> Option<EntryKind> {
        match self.list()?.points {
            ListPoints::Given { entry, .. } => Some(entry),
            ListPoints::Table(_) => None,
        }
    }

    /// The attribute whose literal number cuts a value list's entries
    /// (`maxNumber`), if the type declares one.
    pub(crate) fn list_max_attr(self) -> Option<crate::compile::api::Attr> {
        match self.list()?.points {
            ListPoints::Given { max_by, .. } => max_by,
            ListPoints::Table(_) => None,
        }
    }

    /// How many fewer entries the type's list has than its children
    /// contribute, when its count follows its children's (a value list's,
    /// a `<sort>`'s, a `<cumulativeSum>`'s, one for a `<differences>`).
    pub(crate) fn list_from_children(self) -> Option<u8> {
        match self.list()?.points {
            ListPoints::Given { from_children, .. } => from_children,
            ListPoints::Table(_) => None,
        }
    }

    /// The type of a row of an entry of the type's list (ADR 0041,
    /// decision 4), when the entries are the element's own (its children
    /// or its planner give them, never an attribute: a value list's, a
    /// list operator's, a sampler's): a number, a text, a boolean, a math
    /// value or a point, as the entry is. Each entry of such an element is
    /// a component of this type, a child of the list, whose ports
    /// ([`ComponentType::entry_ports`]) alias the entry's cells.
    pub fn entry_row(self) -> Option<ComponentType> {
        let ListPoints::Given {
            attribute: None,
            entry,
            ..
        } = self.list()?.points
        else {
            return None;
        };
        // A list of vectors' entries are vectors, each a displacement
        // (row 70).
        if self == ComponentType::VectorList {
            return Some(ComponentType::Vector);
        }
        (!self.given_coords()?.is_empty()).then(|| shape::entry_row_type(entry))
    }

    /// Whether child `kid` of a list of this type stays its child, after
    /// its rows, once they are made: the label of an object a graph draws
    /// (INHERITANCE-1.9, #5535).
    pub(crate) fn keeps_beside_rows(self, kid: ComponentType) -> bool {
        self.is_graphical() && kid.tag() == "label"
    }

    /// The ports of a row of this type (an [`ComponentType::entry_row`])
    /// that alias an entry's cells, in the entry's order: a value's one,
    /// a point's two coordinates.
    pub fn entry_ports(self) -> Vec<usize> {
        match self.default_sel() {
            // A point's first two coordinates: an entry of a list of points
            // is two cells (#2989).
            Some(sel @ PropSel::Parts { .. })
                if matches!(self.text_kind(), Some(TextKind::Coords(..))) =>
            {
                sel.parts()
                    .iter()
                    .take(2)
                    .map(|&p| usize::from(p))
                    .collect()
            }
            Some(sel @ PropSel::Parts { .. }) => {
                sel.parts().iter().map(|&p| usize::from(p)).collect()
            }
            _ => self.scalar_prop().into_iter().collect(),
        }
    }

    /// How many of combined prop `sel`'s parts a component of this type
    /// has, given its plan's props (`None` for a made component): a
    /// point's `coords` its `numDimensions` (#2989), else every part.
    pub(crate) fn parts_used(
        self,
        sel: PropSel,
        props: Option<&[crate::compile::api::Source]>,
    ) -> usize {
        use crate::compile::api::{Leaf, Source};
        let all = sel.parts().len();
        let Some(TextKind::Coords(n, ..)) = self.text_kind() else {
            return all;
        };
        // A point's `coords`, a vector's `tail`, `head` and
        // `displacement`: each a part for every coordinate.
        if all != crate::limits::MAX_POINT_DIMS {
            return all;
        }
        match props.and_then(|props| props.get(n)) {
            Some(Source::Leaf(Leaf::Const(v))) => (*v as usize).clamp(1, all),
            _ => 2,
        }
    }

    /// The table position of the count of combined prop `sel`'s parts,
    /// where a component's plan (`props`) leaves it to a value: a point
    /// whose dimension is a math's (`<point>$mi</point>`, an entry of a
    /// list over a value, #2989). None where the count is fixed, or `sel`
    /// is no point's coordinates.
    pub(crate) fn live_parts(
        self,
        sel: PropSel,
        props: Option<&[crate::compile::api::Source]>,
    ) -> Option<usize> {
        use crate::compile::api::{Leaf, Source};
        let at = self.parts_count(sel)?;
        match props?.get(at)? {
            Source::Leaf(Leaf::Const(_)) => None,
            _ => Some(at),
        }
    }

    /// The table position of the flag that puts the coordinates `sel` names
    /// in angle brackets: a vector's `displayWithAngleBrackets`, for its
    /// displacement, unless its plan (`props`) has it off for good (#3428).
    /// None for any other value.
    pub(crate) fn angle_flag(
        self,
        sel: PropSel,
        props: Option<&[crate::compile::api::Source]>,
    ) -> Option<usize> {
        use crate::compile::api::{Leaf, Source};
        let Some(TextKind::Coords(_, x, ..)) = self.text_kind() else {
            return None;
        };
        if sel.is_list_parts() || sel.parts().first().map(|&p| usize::from(p)) != Some(x) {
            return None;
        }
        let at = self.angle_position()?;
        (!matches!(props?.get(at)?, Source::Leaf(Leaf::Const(v)) if *v == 0.0)).then_some(at)
    }

    /// Where the tuple of the coordinates `sel` names is one value made in
    /// the tick, its count or its brackets following a value: the table
    /// position of its count, and of the flag for angle brackets.
    pub(crate) fn made_parts(
        self,
        sel: PropSel,
        props: Option<&[crate::compile::api::Source]>,
    ) -> Option<(usize, Option<usize>)> {
        match self.angle_flag(sel, props) {
            Some(flag) => Some((self.parts_count(sel)?, Some(flag))),
            None => Some((self.live_parts(sel, props)?, None)),
        }
    }

    /// The table position of a vector's `displayWithAngleBrackets`.
    pub(crate) fn angle_position(self) -> Option<usize> {
        self.prop_index("displayWithAngleBrackets")
    }

    /// The table position of what counts combined prop `sel`'s parts: a
    /// point's `numDimensions`, for its `coords` (#2989).
    fn parts_count(self, sel: PropSel) -> Option<usize> {
        match self.text_kind() {
            Some(TextKind::Coords(n, ..)) if sel.parts().len() == crate::limits::MAX_POINT_DIMS => {
                Some(n)
            }
            _ => None,
        }
    }

    /// The table positions of the count of the coordinates of an object
    /// that is a point or a vector, and of every one it can have: what a
    /// math of its coordinates (`$P.coords`) reads.
    pub(crate) fn coords_positions(self) -> Option<(usize, Vec<usize>)> {
        let sel = self.value_sel()?;
        let parts = sel.parts().iter().map(|&i| usize::from(i)).collect();
        Some((self.parts_count(sel)?, parts))
    }

    /// The table position of the live length of the value `sel` names
    /// read whole: a point's count of coordinates, a named sequence's own,
    /// else a capped list's.
    pub(crate) fn live_value(self, sel: Option<PropSel>) -> Option<usize> {
        let sequence = |sel| match ListShape::new(self, None).live_of(sel)? {
            Live::Prop(live) => Some(live),
            Live::Counted { .. } => None,
        };
        sel.and_then(|sel| self.parts_count(sel).or_else(|| sequence(sel)))
            .or_else(|| self.live_len())
    }

    /// Whether `prop`, or a bare reference, of a component of this type
    /// names whole a list of a live length.
    pub(crate) fn lists_live(self, prop: Option<crate::compile::api::RefProp>) -> bool {
        let sel = match prop {
            Some(p) => p.sel_on(self),
            None => self.value_sel(),
        };
        !matches!(
            sel,
            None | Some(PropSel::Parts { .. } | PropSel::At(PropAt::Position(_)))
        ) && self.live_value(sel).is_some()
    }

    /// Whether the type's given list holds points, two cells an entry.
    pub fn lists_points(self) -> bool {
        self.list_width() == 2
    }

    /// [`Self::lists_points`], of a type an author writes it as too: a list
    /// of points over a repeat's, whose points are its iterations'.
    pub(crate) fn is_a_list_of_points(self) -> bool {
        self.lists_points()
            || matches!(self.type_decl(), TypeDecl::Presents(x)
                if x.lists_points() && !self.is_over_value())
    }

    /// Whether the type is a list of points over a value, one math that
    /// holds them.
    pub(crate) fn is_over_a_value_of_points(self) -> bool {
        self.is_over_value()
            && matches!(self.type_decl(), TypeDecl::Presents(x) if x.lists_points())
    }

    /// The attribute that gives the type's list its points, and the most
    /// the list keeps, when they are as many as an element was given
    /// ([`ListPoints::Given`]): a circle's `through`, at most three.
    pub(crate) fn given_from(self) -> Option<(crate::compile::api::Attr, Option<usize>)> {
        match self.list()?.points {
            ListPoints::Given { attribute, max, .. } => Some((attribute?, max)),
            ListPoints::Table(_) => None,
        }
    }

    /// How many points a shape has whatever it is given: a triangle's
    /// three vertices, a rectangle's four.
    pub(crate) fn fixed_points(self) -> Option<usize> {
        match self {
            ComponentType::Triangle => Some(3),
            ComponentType::Rectangle => Some(4),
            _ => None,
        }
    }

    /// How many entries the type's list holds, the prop that says
    /// (`numVertices`), where the list counts them itself.
    pub(crate) fn list_len_prop(self) -> Option<&'static str> {
        self.prop_defs()
            .iter()
            .find(|p| matches!(p.from, PropFrom::ListLen))
            .map(|p| p.name)
    }

    /// The points of the list `name` when they are the table's props
    /// ([`ListPoints::Table`]): each one's two prop names.
    pub fn table_list(self, name: &str) -> Option<&'static [[&'static str; 2]]> {
        let list = self.list().filter(|l| l.names.contains(&name))?;
        match list.points {
            ListPoints::Table(points) => Some(points),
            ListPoints::Given { .. } => None,
        }
    }

    /// The name of point `k` (1-based) of the list `name` whose points are
    /// the table's props (`point2`).
    pub fn table_list_item(self, name: &str, k: usize) -> Option<String> {
        self.table_list(name)
            .map(|_| format!("{}{k}", self.list().expect("a list").item))
    }

    /// Prop `name` of the type, found once: a combined prop or a table
    /// list's point by its parts, then where `prop_at` finds it, then a
    /// table list as a whole. None when the type has no such prop.
    pub fn resolve_prop(self, name: &str) -> Option<PropSel> {
        // A private prop is no prop a reference names; the core reads it
        // by position ([`PropDef::private`]).
        if self
            .prop_index(name)
            .is_some_and(|i| self.prop_defs()[i].private)
        {
            return None;
        }
        if let Some(parts) = self.combined_prop(name) {
            // A combined prop typed as a list is read as a list of its
            // parts (a point's `xs`, #2989).
            let mut sel = self.parts_sel(parts);
            if let PropSel::Parts { list, .. } = &mut sel {
                *list = matches!(self.prop_type(name), Some(PropType::ListOf(_)));
            }
            return Some(sel);
        }
        if let Some(at) = self.prop_at(name) {
            return Some(PropSel::At(at));
        }
        self.table_list(name)
            .map(|_| PropSel::TableList)
            .or_else(|| self.derived_sel(name))
    }

    /// The `Parts` of the table props named `parts`.
    pub fn parts_sel(self, parts: &[&str]) -> PropSel {
        let mut idx = [0u8; MAX_PARTS];
        assert!(
            parts.len() <= MAX_PARTS,
            "a combined prop of at most MAX_PARTS parts"
        );
        for (slot, part) in idx.iter_mut().zip(parts) {
            let i = self.prop_index(part).expect("a part is a table prop");
            *slot = u8::try_from(i).expect("fewer than 256 table props");
        }
        PropSel::Parts {
            idx,
            len: parts.len() as u8,
            list: false,
        }
    }

    /// The type's default prop (`default_prop`), resolved: once per type.
    pub fn default_sel(self) -> Option<PropSel> {
        static DEFAULTS: std::sync::OnceLock<Vec<Option<PropSel>>> = std::sync::OnceLock::new();
        let table = DEFAULTS.get_or_init(|| {
            let mut table = vec![None; ComponentType::ALL.len()];
            for &ty in ComponentType::ALL {
                table[ty as usize] = ty.default_prop().and_then(|dp| ty.resolve_prop(dp));
            }
            table
        });
        table[self as usize]
    }

    /// The table positions of each point of the type's list when its
    /// points are table props (`table_points`): once per type.
    pub fn table_point_positions(self) -> &'static [[u8; 2]] {
        static POSITIONS: std::sync::OnceLock<Vec<Vec<[u8; 2]>>> = std::sync::OnceLock::new();
        let table = POSITIONS.get_or_init(|| {
            let mut table = vec![Vec::new(); ComponentType::ALL.len()];
            for &ty in ComponentType::ALL {
                table[ty as usize] = ty.table_points().map_or_else(Vec::new, |points| {
                    points
                        .iter()
                        .map(|p| {
                            let parts = ty.parts_sel(p);
                            [parts.parts()[0], parts.parts()[1]]
                        })
                        .collect()
                });
            }
            table
        });
        &table[self as usize]
    }

    /// The points of the type's list when they are table props.
    pub fn table_points(self) -> Option<&'static [[&'static str; 2]]> {
        match self.list()?.points {
            ListPoints::Table(points) => Some(points),
            ListPoints::Given { .. } => None,
        }
    }

    /// The name of `sel` on this type, as an error shows it or another
    /// type looks it up by.
    pub fn sel_name(self, sel: PropSel) -> std::borrow::Cow<'static, str> {
        let list = self.list();
        let list_name = || list.map_or("", |l| l.names.first().copied().unwrap_or(""));
        match sel {
            PropSel::At(PropAt::Position(i)) => self.prop_defs()[i].name.into(),
            PropSel::At(PropAt::Item(k)) => format!("{}{k}", list.map_or("", |l| l.item)).into(),
            PropSel::At(PropAt::Coord(k, j)) => {
                format!("{}{k}", self.given_coords().map_or("", |c| c[j])).into()
            }
            PropSel::At(PropAt::List) | PropSel::TableList => list_name().into(),
            PropSel::Derived { op, .. } => derived::DERIVED[op as usize].name.into(),
            PropSel::At(PropAt::Sequence(i)) => self.shape().sequence_name(i).unwrap_or("").into(),
            PropSel::Parts { .. } => {
                let named = |parts: &[&str]| self.parts_sel(parts).parts() == sel.parts();
                if let Some((name, _)) = self
                    .def()
                    .combined_props
                    .iter()
                    .find(|(name, p)| named(p) && self.resolve_prop(name) == Some(sel))
                {
                    return (*name).into();
                }
                if self.combined_prop("anchor") == Some(ANCHOR_PARTS)
                    && named(ANCHOR_PARTS)
                    && self.resolve_prop("anchor") == Some(sel)
                {
                    return "anchor".into();
                }
                match self
                    .table_points()
                    .and_then(|ps| ps.iter().position(|p| named(p)))
                {
                    Some(k) => format!("{}{}", list.map_or("", |l| l.item), k + 1).into(),
                    None => "".into(),
                }
            }
        }
    }

    /// Where the prop `name` is: a position in the table, or a point (or
    /// coordinate) of the type's list when its points are stored after the
    /// table ([`ListPoints::Given`]), or nowhere. Whether such a point exists
    /// depends on the element (`list_slot`). A table list's points are
    /// table props already.
    pub fn prop_at(self, name: &str) -> Option<PropAt> {
        if let Some(i) = self.prop_index(name) {
            return Some(PropAt::Position(i));
        }
        // A named sequence, of a table list too (a line's `variables`).
        if let Some(i) = self.shape().sequence_position(name) {
            return Some(PropAt::Sequence(i));
        }
        let (list, coords, alternate_name) = self.given_list()?;
        if list.names.contains(&name) {
            return Some(PropAt::List);
        }
        let index = |s: &str| s.parse::<usize>().ok().filter(|&k| k >= 1);
        if let Some(k) = name.strip_prefix(list.item).and_then(index) {
            return Some(PropAt::Item(k));
        }
        for (j, c) in coords.iter().enumerate() {
            if let Some(k) = name.strip_prefix(c).and_then(index) {
                return Some(PropAt::Coord(k, j));
            }
        }
        let rest = name.strip_prefix(alternate_name?)?;
        let (k, j) = rest.split_once('_')?;
        match (index(k), j) {
            (Some(k), "1") => Some(PropAt::Coord(k, 0)),
            (Some(k), "2") => Some(PropAt::Coord(k, 1)),
            _ => None,
        }
    }

    /// The position of coordinate `j` of list point `k` (1-based) in an
    /// element with `n_props` props, if the element has that point, when
    /// the element's entries are the type's ([`ListShape::list_slot`]).
    pub fn list_slot(self, n_props: usize, k: usize, j: usize) -> Option<usize> {
        ListShape::list_slot(self.shape(), n_props, k, j)
    }

    /// The name of prop `pi` of an element with `n_props` public props:
    /// the table's, or a list coordinate (`throughX2`); None for a hidden
    /// slot ([`ListShape::prop_name`]).
    pub fn prop_name(self, n_props: usize, pi: usize) -> Option<std::borrow::Cow<'static, str>> {
        self.shape().prop_name(n_props, pi)
    }

    /// How many points the list of an element with `n_props` props holds
    /// ([`ListShape::list_len`]).
    pub fn list_len(self, n_props: usize) -> usize {
        self.shape().list_len(n_props)
    }

    /// The prop a bare `$x[k]` reads entries inside the expression of
    /// (ADR 0041, decision 2): its default prop, when that is one cell that
    /// stands for an expression (`expr_of`) and the type has no list (a
    /// `<math>`'s, a `<mathInput>`'s `value`).
    pub fn handle_sel(self) -> Option<PropSel> {
        let sel = self.default_sel()?;
        let PropSel::At(PropAt::Position(pi)) = sel else {
            return None;
        };
        (!self.lists_entries() && self.expr_of(pi).is_some()).then_some(sel)
    }

    /// Whether the type has a list of entries, a name of its own (a value
    /// list's `numbers`, a polygon's `vertices`): not a list of none whose
    /// only cells are a named sequence (a math's `entries`, a choice
    /// input's `choiceOrder`, ADR 0086), which leaves the type's value
    /// what it is.
    pub fn lists_entries(self) -> bool {
        self.list().is_some_and(|l| !l.names.is_empty())
    }

    /// The table position of a capped list's live length
    /// ([`ListProp::live`], ADR 0041 decision 2), if the type's list is one.
    pub fn live_len(self) -> Option<usize> {
        self.prop_index(self.list()?.live?)
    }

    /// The table position of how many entries a list of the type has: its
    /// live length, else its `numItems`. None for what lists no entries.
    pub(crate) fn entry_count_prop(self) -> Option<usize> {
        self.live_len().or_else(|| {
            self.lists_entries()
                .then(|| self.prop_index("numItems"))
                .flatten()
        })
    }

    /// How many public props an element with `n` list entries has after
    /// its table's: the entries' cells, then the named sequences' and the
    /// hide sequence's ([`ListShape::list_props`]).
    pub fn list_props(self, n: usize) -> usize {
        self.shape().list_props(n)
    }

    /// The positions of named sequence `i` ([`ListProp::sequences`]) of
    /// an element with `n_props` props ([`ListShape::sequence_slots`]).
    pub fn sequence_slots(self, n_props: usize, i: usize) -> std::ops::Range<usize> {
        self.shape().sequence_slots(n_props, i)
    }

    /// The list shape of an element of the type whose entries are the
    /// type's: every element's but a `<sort>`'s or `<shuffle>`'s of
    /// points or booleans, whose entries are its own (ADR 0053).
    pub fn shape(self) -> ListShape {
        ListShape::new(self, None)
    }

    /// Whether prop `pi` of an element with `n_props` public props is
    /// interactive: marked so in the table, or a point of a list marked
    /// so. Of a capped list (ADR 0041 decision 2), only the entries' cells:
    /// its named sequences and hide sequence are what its planner derives
    /// (a cobweb's grades and its rows' `hide`).
    pub fn is_interactive_prop(self, n_props: usize, pi: usize) -> bool {
        let n_table = self.prop_defs().len();
        if pi >= n_table && self.live_len().is_some() {
            let shape = self.shape();
            let entries = shape.width() * shape.list_len(n_props);
            if pi >= n_table + entries {
                return false;
            }
        }
        self.is_marked(n_props, pi, |d| d.interactive, |l| l.interactive)
    }

    /// Whether prop `pi` is an output of a component of this type drawn in
    /// text as its value ([`Flags::value_in_text`]): its formula
    /// as drawn (`drawn`, a piecewise function's), its default prop, or a
    /// line's equation.
    pub fn is_value_prop(self, pi: usize) -> bool {
        self.def().flags.value_in_text
            && self
                .prop_index("drawn")
                .or_else(|| self.default_prop().and_then(|n| self.prop_index(n)))
                .or_else(|| self.prop_index("equation"))
                == Some(pi)
    }

    /// Whether prop `pi` of an element with `n_props` public props is one
    /// a renderer reads: marked so in the table, or a point of a list
    /// marked so, or a graphical type's hold flag (`fixed`,
    /// `fixLocation`), which its renderer reads to draw it as one a reader
    /// can't drag (#3292). An output when the component is rendered.
    pub fn is_rendered_prop(self, n_props: usize, pi: usize) -> bool {
        (self.is_marked(n_props, pi, |d| d.rendered, |l| l.rendered) && !self.is_quiet(n_props, pi))
            || (self.is_graphical() && (0..DISABLED).any(|k| self.hold_prop(k) == Some(pi)))
            || (self.draws_disabled()
                && self.hold_prop(DISABLED) == Some(pi)
                && !self.is_quiet(n_props, pi))
            || self.sheet_hold(pi)
    }

    /// Whether the view reads prop `pi` of a drawn component of the type
    /// only where it is given another value than its default, and what that
    /// default is: how a value placed in a graph is held there (`fixed`,
    /// `fixLocation`, `draggable`). Every value drawn in text has these
    /// too, so one left at its default is no output, and the view reads the
    /// default (`Reader::kept`).
    ///
    /// Every load asks it of every prop of every drawn element, and the
    /// answer is the type's alone, so each type's is found once.
    pub fn sent_if_given(self, pi: usize) -> Option<SentIfGiven> {
        /// The props of a type sent as each of [`SENT_IF_GIVEN`], by bit.
        static TABLE: std::sync::OnceLock<[[u128; SENT_IF_GIVEN.len()]; ComponentType::ALL.len()]> =
            std::sync::OnceLock::new();
        if pi >= 128 {
            return self.finds_sent_if_given(pi);
        }
        let table = TABLE.get_or_init(|| {
            std::array::from_fn(|t| {
                let ty = ComponentType::ALL[t];
                let mut sent = [0; SENT_IF_GIVEN.len()];
                for pi in 0..ty.prop_defs().len().min(128) {
                    if let Some(when) = ty.finds_sent_if_given(pi) {
                        let k = SENT_IF_GIVEN.iter().position(|&w| w == when);
                        sent[k.expect("one of them")] |= 1 << pi;
                    }
                }
                sent
            })
        });
        let sent = &table[self as usize];
        (0..sent.len())
            .find(|&k| sent[k] >> pi & 1 == 1)
            .map(|k| SENT_IF_GIVEN[k])
    }

    /// [`Self::sent_if_given`], worked out from the type's definition.
    fn finds_sent_if_given(self, pi: usize) -> Option<SentIfGiven> {
        // A graphical object drawn in text as its value (a function) is not
        // rendered there, so its `hide` is no display setting's output.
        if self.def().flags.value_in_text && self.prop_index("hide") == Some(pi) {
            return Some(SentIfGiven::Unless(0.0));
        }
        // Nor are the settings its numbers are rounded by there
        // (`displayDigits="$n+1"`).
        if self.def().flags.value_in_text
            && let Some(def) = self.prop_defs().get(pi)
            && crate::document::DISPLAY_SETTINGS.contains(&def.name)
        {
            return Some(SentIfGiven::Computed);
        }
        // What a reader works, held by `fixed`, is drawn as disabled
        // (INHERITANCE-1.4): an input, one with no response of its own (a
        // code editor) too, or what a reader arranges and submits (a
        // matching).
        if (self.is_input()
            || self.is_inner_input()
            || self.takes_submissions()
            || self.reader_works())
            && self.hold_prop(0) == Some(pi)
        {
            return Some(SentIfGiven::Unless(0.0));
        }
        if self.prop_index("componentMissing") == Some(pi) {
            return Some(SentIfGiven::Unless(0.0));
        }
        // A ref drawn as a button is one that can't be pressed (#3350).
        if self == ComponentType::Ref && self.hold_prop(DISABLED) == Some(pi) {
            return Some(SentIfGiven::Unless(0.0));
        }
        // A container's check-work button, as the answers it submits are.
        if self.prop_index("createSubmitAllButton").is_some()
            && self.hold_prop(DISABLED) == Some(pi)
        {
            return Some(SentIfGiven::Unless(0.0));
        }
        self.anchor_props()?;
        if (0..DISABLED).any(|k| self.hold_prop(k) == Some(pi)) {
            return Some(SentIfGiven::Unless(0.0));
        }
        (self.prop_index("draggable") == Some(pi)).then_some(SentIfGiven::Unless(1.0))
    }

    /// Whether prop `pi` holds (`PropDef::is_setting`) a setting among
    /// `given`, those the document writes with a reference: the view reads
    /// it of every drawn component.
    pub(crate) fn echoes_setting(
        self,
        pi: usize,
        given: &[(crate::dast::NodeId, &'static str)],
    ) -> bool {
        !given.is_empty()
            && self
                .prop_defs()
                .get(pi)
                .is_some_and(|d| d.is_setting() && given.iter().any(|&(_, name)| name == d.name))
    }

    /// The echo rows that are number display settings (`displayDigits` on
    /// a `<point>`), which whatever shows the component, or a value of it,
    /// rounds by: the document reads one given by a value, drawn or not.
    pub(crate) fn echoed_settings(self) -> impl Iterator<Item = u8> {
        derived::echoes_of(self)
            .filter(|(_, row)| crate::document::DISPLAY_SETTINGS.contains(&row.name))
            .map(|(op, _)| op)
    }

    /// Whether prop `pi` is a spreadsheet's `fixed` or `disabled`, which
    /// its renderer draws (a grid a reader can't type into) and its
    /// `onChange` reads (ADR 0134): the places no `<cell>` fills are held
    /// by nothing else; or a cell's `disabled`, which its spreadsheet's
    /// `onChange` reads to keep typing out of the place it fills.
    fn sheet_hold(self, pi: usize) -> bool {
        (self == ComponentType::Spreadsheet
            && (self.hold_prop(0) == Some(pi) || self.hold_prop(DISABLED) == Some(pi)))
            // A cell's `disabled`, which keeps a reader from typing into
            // the place it fills.
            || (self == ComponentType::Cell && self.hold_prop(DISABLED) == Some(pi))
    }

    /// Whether prop `pi` of an element with `n_props` public props is in
    /// a named sequence of its list that no renderer reads
    /// ([`ListProp::quiet`]).
    fn is_quiet(self, n_props: usize, pi: usize) -> bool {
        let Some(list) = self.list() else {
            return false;
        };
        list.quiet.iter().any(|q| {
            list.sequences
                .iter()
                .position(|s| s == q)
                .is_some_and(|i| self.sequence_slots(n_props, i).contains(&pi))
        })
    }

    /// How many consecutive cells prop `pi` is the first of: 1 but for a
    /// curve's samples.
    pub fn prop_span(self, pi: usize) -> usize {
        self.prop_defs().get(pi).map_or(1, |d| d.span)
    }

    /// The prop whose nonzero value says prop `pi`'s run of `prop_span`
    /// cells is there (a function's `curve`).
    pub fn prop_span_when(self, pi: usize) -> Option<usize> {
        self.prop_defs().get(pi)?.span_when.map(usize::from)
    }

    /// Whether prop `pi` is a score a grader reads.
    pub fn is_score_prop(self, pi: usize) -> bool {
        self.prop_defs().get(pi).is_some_and(|d| d.score)
    }

    /// Whether prop `pi` is one an action reads.
    pub fn is_read_by_action_prop(self, pi: usize) -> bool {
        self.prop_defs().get(pi).is_some_and(|d| d.read_by_action)
            // What a reader works reads its `disabled` when it acts (ADR
            // 0122).
            || (self.reader_works() && self.disabled_is_flag() && self.hold_prop(DISABLED) == Some(pi))
            || self.sheet_hold(pi)
    }

    /// Whether it is a repeat, which draws what it holds once an iteration
    /// in what holds it.
    pub(crate) fn repeats_values(self) -> bool {
        matches!(self.tag(), "repeat" | "repeatForSequence")
    }

    /// Whether what it holds is drawn in what holds it, and once: a group,
    /// a conditional and a case of one, not a repeat.
    pub(crate) fn holds_values_once(self) -> bool {
        self.plays(Role::Group) || self.plays(Role::Conditional) || self.plays(Role::Case)
    }

    /// Whether a point its props give is a part of its shape (a circle's
    /// center), whose blank coordinates show, and not an entry or a value
    /// that may be no point, which is the blank then (VALUES-1.3, #4592).
    pub(crate) fn gives_its_own_points(self) -> bool {
        self.is_graphical() && !values::list::is_settled_list(self)
    }

    /// Whether it is a shape its points make, where a number a reader enters
    /// for one is no point (polygon.vertex-not-a-point, #5965).
    pub(crate) fn is_made_of_points(self) -> bool {
        use ComponentType as C;
        matches!(
            self,
            C::Polygon
                | C::Polyline
                | C::Triangle
                | C::RegularPolygon
                | C::Rectangle
                | C::Line
                | C::LineSegment
                | C::EquilibriumLine
                | C::EquilibriumCurve
                | C::Curve
                | C::Circle
                | C::Ray
                | C::Angle
        )
    }

    /// Whether it is a graphical object (INHERITANCE-1.5): one drawn only in a graph,
    /// or one that takes a line, marker or fill setting. Its default style
    /// is 1, any other type's 0, the page's text.
    pub fn is_graphical(self) -> bool {
        matches!(self.renders(), Renders::InGraph | Renders::InGraphAlone)
            || self
                .def()
                .presentation
                .iter()
                .any(|a| a.starts_with("line") || a.starts_with("marker") || a.starts_with("fill"))
    }

    /// The positions of its presentation settings written as a text
    /// ([`PropDef::choices`], ADR 0089).
    pub fn setting_props(self) -> impl Iterator<Item = usize> {
        self.prop_defs()
            .iter()
            .enumerate()
            .filter(|(_, d)| d.choices.is_some())
            .map(|(i, _)| i)
    }

    /// Whether prop `pi` is one the core reads whether or not the
    /// component is rendered: a score, an input, what an action reads, a
    /// repeat's count, or what the view reads of it for its parent, whose
    /// tree need not hold it (a chart's `<series>`).
    pub fn is_root_prop(self, n_props: usize, pi: usize) -> bool {
        self.marks(n_props, pi).root
    }

    /// [`Self::is_root_prop`], worked out from the type's definition.
    fn finds_root_prop(self, n_props: usize, pi: usize) -> bool {
        self.is_score_prop(pi)
            || self.finds_input_prop(n_props, pi)
            || self.is_read_by_action_prop(pi)
            || self.count_prop() == Some(pi)
            // The entries of a list response, which its submit reads.
            || (self.def().submit.and_then(|s| s.lists))
                .and_then(|(live, _)| self.shape().sequence_position(live))
                .is_some_and(|i| self.sequence_slots(n_props, i).any(|at| at == pi))
            || (self.def().flags.read_by_view && self.is_rendered_prop(n_props, pi))
    }

    /// Whether prop `pi` is marked: its table entry by `prop`, or a point
    /// of the type's list by `list`, a table point by either.
    fn is_marked(
        self,
        n_props: usize,
        pi: usize,
        prop: impl Fn(&PropDef) -> bool,
        list: impl Fn(&ListProp) -> bool,
    ) -> bool {
        if let Some(def) = self.prop_defs().get(pi) {
            return prop(def)
                || self.list().is_some_and(|l| {
                    list(l)
                        && matches!(l.points, ListPoints::Table(points)
                            if points.iter().flatten().any(|&p| p == def.name))
                });
        }
        pi < n_props && self.list().is_some_and(list)
    }

    /// Where a component of the type is drawn.
    pub fn renders(self) -> Renders {
        self.def().renders
    }

    /// The positions of the props giving where a component of the type is
    /// drawn in a graph, x then y ([`PropFrom::Anchor`]), if it has them.
    pub fn anchor_props(self) -> Option<[usize; 2]> {
        let defs = self.prop_defs();
        let at = |k: u8| {
            defs.iter()
                .position(|d| d.from == PropFrom::Anchor { coord: k })
        };
        Some([at(0)?, at(1)?])
    }

    /// Whether prop `pi` of an element with `n_props` public props is one
    /// an action writes: marked `written_by_action` in the table, or in a
    /// named sequence its list marks written ([`ListProp::written`]).
    pub fn is_action_prop(self, n_props: usize, pi: usize) -> bool {
        if let Some(d) = self.prop_defs().get(pi) {
            return d.written_by_action;
        }
        let Some(list) = self.list() else {
            return false;
        };
        list.written.iter().any(|w| {
            list.sequences
                .iter()
                .position(|s| s == w)
                .is_some_and(|i| self.sequence_slots(n_props, i).contains(&pi))
        })
    }

    /// Whether prop `pi` is where a student's action starts: a renderer's
    /// request (`is_interactive_prop`) or an action (`is_action_prop`).
    pub fn is_input_prop(self, n_props: usize, pi: usize) -> bool {
        self.marks(n_props, pi).input
    }

    /// [`Self::is_input_prop`], worked out from the type's definition.
    fn finds_input_prop(self, n_props: usize, pi: usize) -> bool {
        self.is_interactive_prop(n_props, pi) || self.is_action_prop(n_props, pi)
    }

    /// Whether prop `pi` is an input and a root. Every load asks it of
    /// every prop of every element, and for a prop of the table the answer
    /// is the type's alone, so those are found once.
    fn marks(self, n_props: usize, pi: usize) -> PropMarks {
        /// The props of a type that are inputs, and that are roots, by bit.
        static TABLE: std::sync::OnceLock<[(u128, u128); ComponentType::ALL.len()]> =
            std::sync::OnceLock::new();
        if pi >= self.prop_defs().len().min(128) {
            return PropMarks {
                input: self.finds_input_prop(n_props, pi),
                root: self.finds_root_prop(n_props, pi),
            };
        }
        let table = TABLE.get_or_init(|| {
            std::array::from_fn(|t| {
                let ty = ComponentType::ALL[t];
                let n = ty.prop_defs().len();
                (0..n.min(128)).fold((0, 0), |(input, root), pi| {
                    (
                        input | u128::from(ty.finds_input_prop(n, pi)) << pi,
                        root | u128::from(ty.finds_root_prop(n, pi)) << pi,
                    )
                })
            })
        });
        let (input, root) = table[self as usize];
        PropMarks {
            input: input >> pi & 1 == 1,
            root: root >> pi & 1 == 1,
        }
    }

    /// Whether a given value of prop `pi`, of an element with `n_props`
    /// public props, is one that changes to a formula computed from it: the
    /// element's value (a `<number>`'s), what a renderer asks for (a
    /// point's coordinate) or an entry of a list. A parameter (a sequence's
    /// `from`, how often a sample was drawn) is a constant to it.
    pub(crate) fn is_changeable_value(self, n_props: usize, pi: usize) -> bool {
        match self.prop_defs().get(pi) {
            Some(d) => {
                d.from == PropFrom::Children
                    || self.default_prop() == Some(d.name)
                    || self.value_of_expr(pi).is_some()
                    || self.is_interactive_prop(n_props, pi)
            }
            None => pi < n_props,
        }
    }

    /// The prop a bare `$name` reference resolves to.
    pub fn default_prop(self) -> Option<&'static str> {
        self.def().default_prop
    }

    /// Whether it is a note on the text it is written in, no part of that
    /// text (a footnote, footnote.marker).
    pub(crate) fn is_a_note(self) -> bool {
        (self.def().counted).is_some_and(|c| matches!(c.counter, Counter::Footnotes))
    }

    /// The prop a container of this type draws in place of the one text
    /// written in it ([`Flags::text_drawn`]).
    pub(crate) fn drawn_text_prop(self) -> &'static str {
        self.prop_index("text").map_or("value", |_| "text")
    }

    /// The prop of this type that prop `name` of `as_type`, the type a
    /// bare reference to it reads as, aliases (ADR 0025): this type's
    /// default prop for `as_type`'s (a choice input's `selectedValue` for
    /// a text's `value`, ADR 0077), else the prop of the same name.
    pub fn value_alias(self, as_type: ComponentType, name: &'static str) -> Option<&'static str> {
        match (as_type.default_prop(), self.default_prop()) {
            // Its default, where that is one value; a list default (a
            // `<selectFromSequence>`'s `values`) leaves the prop of the
            // same name, its one pick (CORE-REQUESTS row 71).
            (Some(d), Some(r))
                if d == name
                    && (self.prop_index(r).is_some() || self.prop_index(name).is_none()) =>
            {
                Some(r)
            }
            // A reference read as its value is shown wherever it is (`$mi`
            // of a hidden input, INHERITANCE-1.5): it takes no `hide`.
            _ if name == "hide" => None,
            // A math's expression: a math choice input's `selectedValue`
            // (#3731) and a subset input's `subsetValue`, their defaults.
            (_, Some(r))
                if name == "expr"
                    && matches!(
                        self,
                        ComponentType::MathChoiceInput | ComponentType::SubsetOfRealsInput
                    ) =>
            {
                Some(r)
            }
            _ => Some(name),
        }
    }

    /// Whether `$name` as a child may produce a copy of this component, and
    /// `<collect componentType>` name the type.
    pub fn copyable(self) -> bool {
        self.def().flags.copyable
    }

    /// Whether it gathers components it copies (a `<collect>`): a bare
    /// reference to one shows copies of what it gathers (CORE-REQUESTS
    /// row 97).
    pub fn gathers(self) -> bool {
        self.aggregate_prop(AggOp::Count, Collection::Gathered)
            .is_some()
    }

    /// Containers whose children are rendered; `extend` copies them deeply.
    pub fn container(self) -> bool {
        self.def().flags.container
    }

    /// Drawn as a block (a `<p>`, an `<me>`), which turns off the commas of
    /// a list that holds it (LISTS-1.1), as the view draws it.
    pub fn is_block(self) -> bool {
        crate::view::kinds::is(self, crate::view::kinds::BLOCK)
    }

    /// A container never drawn (a `<setup>`), or the response an answer
    /// makes (in an iteration it records, #3715): no component of the
    /// group, iteration, pick or case that holds it (LISTS-2.4).
    pub fn is_aside(self) -> bool {
        (self.container() && self.renders() == Renders::Never) || self.plays(Role::Response)
    }

    /// Function, derivative and answer: planned as math cells.
    pub fn symbolic(self) -> bool {
        self.def().flags.symbolic
    }

    /// Whether a reader works a component of the type (`flags: [worked]`):
    /// an input (one another type makes included), a button, an answer,
    /// a Parsons problem, a paginator's controls.
    pub fn reader_works(self) -> bool {
        self.def().flags.worked
    }

    /// Whether a copy with state of its owner starts it as the source's is
    /// (`flags: [seeded_with_owner]`).
    pub(crate) fn seeded_with_owner(self) -> bool {
        self.def().flags.seeded_with_owner
    }

    /// Whether text in it is a list of what it works on, split as a
    /// `<list>`'s is (LISTS-1.6): an operator's operands, and a curve's
    /// control vectors.
    pub(crate) fn operands_are_text_list(self) -> bool {
        self == ComponentType::BezierControls || self.def().children.kind == ChildrenKind::List
    }

    /// Whether references written side by side among its operands are one
    /// (`flags: [joins_references]`).
    pub(crate) fn joins_references(self) -> bool {
        self.def().flags.joins_references
    }

    /// Whether text in it is read as nothing (`flags: [reads_no_text]`).
    pub(crate) fn reads_no_text(self) -> bool {
        self.def().flags.reads_no_text
    }

    /// Whether `disabled` is an attribute of the type (INHERITANCE-1.4):
    /// what a reader works, or a container, which passes it to what is
    /// inside (`<ref>`, `<solution>` and the spreadsheet among them). A
    /// `<choice>`'s is not modelled.
    pub fn takes_disabled(self) -> bool {
        // A graphical has the flag but not the attribute (INHERITANCE-1.4,
        // ADR 0122, addendum).
        self.def().has_disabled() && self != ComponentType::Choice && !self.def().flags.located
    }

    /// The position of the type's `disabled`: one it declares itself (a
    /// Parsons problem's, a paginator's), which its planner plans, else
    /// the flag every table ends with (ADR 0122).
    pub fn disabled_prop(self) -> Option<usize> {
        self.prop_index("disabled")
    }

    /// Whether the type's `disabled` flag is a graphical's (`located`),
    /// which no attribute writes and nothing reads: a value a request may
    /// set, held as the rest of it is (ADR 0122, addendum).
    pub fn disabled_holds_nothing(self) -> bool {
        self.def().flags.located && self.disabled_is_flag()
    }

    /// Whether the flag every table ends with is the type's `disabled`:
    /// it declares none of its own.
    pub fn disabled_is_flag(self) -> bool {
        self.hold_prop(DISABLED).is_some() && self.disabled_prop() == self.hold_prop(DISABLED)
    }

    /// The type's `disabled` where it stops what a reader does: an
    /// input's, a button's, an answer's. A container's only passes on to
    /// what is inside: a reader opens and closes a disabled section, hint
    /// or solution (INHERITANCE-1.4).
    pub(crate) fn stopped_by(self) -> Option<usize> {
        self.disabled_prop()
            .filter(|&pi| !self.disabled_is_flag() || self.is_read_by_action_prop(pi))
    }

    /// Whether its renderer draws nothing: it is rendered for its clock.
    pub(crate) fn draws_nothing(self) -> bool {
        self == ComponentType::AnimateFromSequence
    }

    /// Whether a renderer draws the type's `disabled` flag (ADR 0122):
    /// what a reader works, but not a type that declares a `disabled` of
    /// its own. A container's is what it passes on, which nothing draws.
    pub fn draws_disabled(self) -> bool {
        self.reader_works() && self.disabled_is_flag()
    }

    /// Whether a reader submits to a component of the type: an answer,
    /// whose submit copies its responses (not a response it makes).
    pub fn takes_submissions(self) -> bool {
        self.def().submit.is_some() && !self.def().flags.internal
    }

    /// Whether the type is an input another type owns ([`InnerInput`],
    /// ADR 0045): a fraction input's box, a pretzel's.
    pub fn is_inner_input(self) -> bool {
        // A repeat another type owns (a spreadsheet's grid, ADR 0134)
        // holds its places; it is no input.
        !matches!(self.structure_kind(), Some(StructureKind::Repeat { .. }))
            && ComponentType::ALL
                .iter()
                .any(|owner| owner.inner().iter().any(|i| i.ty == self))
    }

    /// Whether its value is a set of real numbers, which has no entries:
    /// an index into it names nothing (NAMES-1.3, #4547).
    pub fn holds_a_set(self) -> bool {
        matches!(
            self,
            ComponentType::SubsetOfReals | ComponentType::SubsetOfRealsInput
        )
    }

    /// Whether its property `name` is one function, which has no entries: an
    /// index into it names nothing (odeSystem.solution, #5537).
    pub fn prop_is_a_function(self, name: &str) -> bool {
        self == ComponentType::OdeSystem && self.canonical_prop(name) == "numericalSolution"
    }

    /// Whether it draws in a style's colors (INHERITANCE-1.5): a graphical
    /// object, or a button. Its default style is 1, and style 0, the
    /// page's text, which draws no graphics, is read on it as not written.
    /// A `<legend>` is text: its labels are the page's, style 0, as the
    /// current core's (CORE-REQUESTS row 256, spec question #5306); its
    /// swatches are in the styles of what they label.
    pub fn draws_in_style_colors(self) -> bool {
        (self.is_graphical() && self != ComponentType::Legend) || self.is_button()
    }

    /// Whether the type is a button: a reader presses it, and it acts.
    pub fn is_button(self) -> bool {
        matches!(
            self,
            ComponentType::UpdateValue | ComponentType::CallAction | ComponentType::TriggerSet
        )
    }

    /// Whether every value it holds is a location.
    pub fn located(self) -> bool {
        self.def().flags.located
    }

    /// Whether prop `name` holds a boolean, by its author type: a setting
    /// beside a located type's location (`draggable`, `hide`), which
    /// `fixLocation` does not hold (ADR 0087).
    pub fn holds_a_boolean(self, name: &str) -> bool {
        self.prop_type(name) == Some(PropType::Is(ComponentType::Boolean))
    }

    /// The table position of the style number every type has, before the
    /// flags that hold it (ADR 0126); none on a type with no props (the
    /// refused box).
    pub fn style_prop(self) -> Option<usize> {
        self.hold_prop(0).map(|pi| pi - 1)
    }

    /// Whether it is a list of points' row: a point, whose draws and drags
    /// follow the settings of [`POINT_ROW_SETTINGS`].
    fn is_point_row(self) -> bool {
        self.entry_ports().len() == 2 && self.prop_index("headX").is_none()
    }

    /// What a row made for a point of list `list` written as coordinates
    /// has for prop `pi`, a setting; none for any other prop or type. One of
    /// a list that computes its points can't be dragged
    /// (intersection.not-draggable, #5459).
    pub(crate) fn point_row_default(self, list: ComponentType, pi: usize) -> Option<f64> {
        let name = self.prop_defs()[pi].name;
        if name == "draggable" && self.is_point_row() && list.computes_points() {
            return Some(0.0);
        }
        let of = POINT_ROW_SETTINGS.iter().find(|(n, _)| *n == name);
        of.filter(|_| self.is_point_row())?.1
    }

    /// What a row of this type made for an entry of list `list`, a numeric
    /// operator's results, has for prop `pi`, past its entry, hide and
    /// point settings: its operator's display setting or style of that
    /// name, fixed, else the type's default, never the missing value
    /// (#4176). None for another list, or a prop no default stands for.
    pub(crate) fn made_row_prop(self, list: ComponentType, pi: usize) -> Option<MadeRowProp> {
        let def = &self.prop_defs()[pi];
        if !list.computes_entries() {
            return None;
        }
        let name = def.name;
        if crate::components::values::DISPLAY_SETTINGS.contains(&name) {
            return Some(match list.prop_index(name) {
                Some(of) => MadeRowProp::Of(of),
                None => MadeRowProp::Const(def.default),
            });
        }
        if Some(pi) == self.style_prop() {
            return Some(match list.style_prop() {
                Some(of) => MadeRowProp::Of(of),
                None => MadeRowProp::Const(0.0),
            });
        }
        if name == "fixed" {
            return Some(MadeRowProp::Const(1.0));
        }
        match def.from {
            PropFrom::Hold | PropFrom::Anchor { .. } => Some(MadeRowProp::Const(def.default)),
            _ => None,
        }
    }

    /// Whether its list is of points it computes from others, which no
    /// reader moves (an `<intersection>`'s).
    fn computes_points(self) -> bool {
        self.list().is_some_and(|list| {
            !list.interactive
                && matches!(
                    list.points,
                    ListPoints::Given {
                        attribute: None,
                        entry: EntryKind::Point,
                        ..
                    }
                )
        })
    }

    /// Whether the entries of a list of this type are an operator's
    /// results over its operands (a `<cumulativeSum>`'s), each fixed as the
    /// current core makes them.
    pub(crate) fn computes_entries(self) -> bool {
        matches!(
            self,
            ComponentType::CumulativeSum
                | ComponentType::CumulativeProduct
                | ComponentType::CumulativeMin
                | ComponentType::CumulativeMax
                | ComponentType::Differences
        )
    }

    /// The props a row takes from the component of its type its reference
    /// names: its style, and a point's settings.
    pub(crate) fn row_settings(self) -> Vec<usize> {
        let mut settings = Vec::from_iter(self.style_prop());
        if self.is_point_row() {
            for (name, _) in POINT_ROW_SETTINGS {
                settings.extend(self.prop_index(name));
            }
        }
        settings
    }

    /// The props a made row of a value (a math, a number, a text, a
    /// boolean) takes from the component its entry comes from, whatever its
    /// type: where it is drawn, and whether a reader drags it (LISTS-1.4).
    /// None of a type a graph draws at no anchor.
    pub(crate) fn row_place(self) -> Vec<usize> {
        let Some(at) = self.anchor_props() else {
            return Vec::new();
        };
        let holds = [0, 1].map(|f| self.hold_prop(f));
        let flags = [self.prop_index("draggable")].into_iter().chain(holds);
        at.into_iter().chain(flags.flatten()).collect()
    }

    /// The table ports a list's hold on where its made row is drawn spares:
    /// every one but its anchor.
    pub(crate) fn spares_but_anchor(self) -> Vec<u16> {
        let at = self.anchor_props().unwrap_or_default();
        (0..self.prop_defs().len())
            .filter(|pi| !at.contains(pi))
            .map(|pi| pi as u16)
            .chain([crate::compile::ir::SPARES_PAST_TABLE])
            .collect()
    }

    /// The prop of a component of type `of` that gives prop `pi` of
    /// [`Self::row_place`]: that of the name. None of an input, which gives
    /// a list its value and not itself (REFERENCES-1.3).
    pub(crate) fn row_place_of(self, of: ComponentType, pi: usize) -> Option<usize> {
        of.anchor_props().filter(|_| !of.is_input())?;
        of.prop_index(self.prop_defs()[pi].name)
    }

    /// The prop of a component of type `of`, the one a row of this type
    /// stands for, that gives setting `pi` of [`Self::row_settings`]: the
    /// same of its own type, and by name of one drawn as a point row (an
    /// `<endpoint>` in a list of points, #5308). A point row's style is
    /// that of whatever it stands for, a `<vector>` too (LISTS-1.4, #5803).
    /// None for any other.
    pub(crate) fn row_setting_of(self, of: ComponentType, pi: usize) -> Option<usize> {
        if of == self {
            return Some(pi);
        }
        if self.is_point_row() && Some(pi) == self.style_prop() {
            return of.style_prop();
        }
        (self.is_point_row() && of.drawn_as_point_row())
            .then(|| of.prop_index(self.prop_defs()[pi].name))
            .flatten()
    }

    /// Whether the style number every type has is the type's
    /// `styleNumber`: it declares none of its own (a `<series>` does).
    pub fn style_is_trailing(self) -> bool {
        self.style_prop().is_some() && self.prop_index("styleNumber") == self.style_prop()
    }

    /// The table position of flag `k` of [`HOLD_PROPS`]: `fixed` (0),
    /// `fixLocation` (1) or `disabled` (2), which every table ends with (ADR 0087); none on
    /// a type with no props (the refused box).
    pub fn hold_prop(self, k: usize) -> Option<usize> {
        debug_assert!(k < HOLD_PROPS.len());
        // A type with no `disabled` ends with the other two (ADR 0122).
        let flags = if self.def().has_disabled() {
            HOLD_PROPS.len()
        } else {
            DISABLED
        };
        let n = self.prop_defs().len();
        (k < flags && n >= flags).then(|| n - flags + k)
    }

    /// The type a bare reference to a component of this type reads as.
    pub fn reads_as(self) -> Option<ComponentType> {
        self.def().reads_as
    }

    /// What the type is to the document's variants (ADR 0085): the
    /// current core's types that create variants, and how each counts
    /// them.
    pub fn creates_variants(self) -> Option<VariantDecl> {
        use ComponentType::*;
        Some(match self {
            Document => VariantDecl::Document,
            RepeatForSequence => VariantDecl::Repeat,
            ChoiceInput | MathChoiceInput => VariantDecl::ChoiceInput,
            Choice => VariantDecl::Choice,
            ConditionalContent => VariantDecl::Repeat,
            Select => VariantDecl::Select,
            SelectFromSequence => VariantDecl::Sequence,
            Group => VariantDecl::Product,
            Section | Aside | Proof => VariantDecl::Section,
            RepeatFor
            | RepeatForTypedSequence
            | RepeatForLetterSequence
            | RepeatForMathSequence => VariantDecl::Repeat,
            Shuffle => VariantDecl::Shuffle,
            CardSort => VariantDecl::Arranged(Arrangement {
                item: Card,
                group: Pile,
                shuffle_attr: Some("shuffleOrder"),
                fixed_first: None,
                second: None,
            }),
            Matching => VariantDecl::Arranged(Arrangement {
                item: Premise,
                group: Match,
                shuffle_attr: Some("shuffleOrder"),
                fixed_first: None,
                second: Some(MatchResponse),
            }),
            Pretzel => VariantDecl::Arranged(Arrangement {
                item: PretzelProblem,
                group: PretzelArranger,
                shuffle_attr: None,
                fixed_first: Some(("mode", "circuit")),
                second: None,
            }),
            Parsons => VariantDecl::Arranged(Arrangement {
                item: Block,
                group: AnyOrder,
                shuffle_attr: Some("shuffle"),
                fixed_first: None,
                second: None,
            }),
            SelectRandomNumbers => VariantDecl::Uncounted(UncountedStops::DiscreteNumToSelect),
            SampleRandomNumbers => VariantDecl::Sampler,
            SelectPrimeNumbers => VariantDecl::Primes,
            SamplePrimeNumbers => VariantDecl::Sampler,
            SampleMultivariateRandomNumber => VariantDecl::Sampler,
            VariantControl => VariantDecl::Control,
            _ => return None,
        })
    }

    /// How the type is structure rather than content, if it is.
    pub fn structure_kind(self) -> Option<StructureKind> {
        self.def().structure_kind
    }

    /// What the type is to the sequences numbering the divisions and the
    /// list items, when it is neither numbered nor structure (ADR 0054).
    pub fn numbering(self) -> Option<Numbering> {
        self.def().numbering
    }

    /// Whether a component of the type takes a section's number, which its
    /// `sectionNumber` and title say (PROPERTIES-2.2).
    pub(crate) fn says_a_section_number(self) -> bool {
        self.def().numbered.is_some()
            && self
                .aggregate_prop(AggOp::Count, Collection::SectionsThrough)
                .is_some()
    }

    /// Whether a component of the type takes a figure's number, which its
    /// name and enumeration say (#3001).
    pub(crate) fn says_a_figure_number(self) -> bool {
        self.def()
            .counted
            .is_some_and(|c| matches!(c.counter, Counter::Figures))
    }

    /// Whether the list items' sequence passes through it (ADR 0054, ADR
    /// 0058): a structure, or a type both sequences pass through (a
    /// `<page>`). A section's parent, whose `asList` makes it a list item,
    /// is its nearest ancestor that is neither.
    pub fn passes_list_items(self) -> bool {
        self.structure_kind().is_some() || self.numbering() == Some(Numbering::PassesBoth)
    }

    /// Whether a `<collect>` gathers from inside an element of this type:
    /// not from a `<setup>`, whose content is defined, not shown (#3873),
    /// nor the vertices of a shape, which are its own (#3847, #5999).
    pub fn collected_through(self) -> bool {
        !self.is_defined_not_shown()
            && self.def().machinery != Some(Machinery::OverIterations)
            && !self.owns_its_vertices()
    }

    /// Whether its iterations' points are a shape's vertices (a
    /// `<regularPolygon>`'s), not entries of a list.
    pub(crate) fn owns_its_vertices(self) -> bool {
        self.def().items_named.is_some() && self.is_graphical()
    }

    /// Whether a `<collect>` gathers from it, in a setup, in place of the
    /// value right after that setup, which is written of what it holds (a
    /// `<_parts>`).
    pub fn gathered_as_parts(self) -> bool {
        self == ComponentType::Parts
    }

    /// Whether what it holds is defined there and shown only elsewhere (a
    /// `<setup>`): it takes no number among what is shown (PROPERTIES-2.4).
    pub fn is_defined_not_shown(self) -> bool {
        self == ComponentType::Setup
    }

    /// The structural cell of a type built like a repeat (one scope per
    /// iteration, [`StructureKind::Repeat`]): its `count` prop.
    pub fn count_prop(self) -> Option<usize> {
        match self.structure_kind() {
            Some(StructureKind::Repeat { count }) => Some(count),
            _ => None,
        }
    }

    /// The port a bare reference reads where a value is read: its default
    /// prop's, or, for a collection with none, the list of its items'
    /// values (ADR 0041 decision 5, CORE-REQUESTS 126).
    pub fn value_sel(self) -> Option<PropSel> {
        match self.default_prop() {
            Some(_) => self.default_sel(),
            // A collection's list of its items' values, as its table
            // declares it. A shape's is of its vertices, which only their
            // name reads.
            None if self.is_graphical() => None,
            None => (0..self.prop_defs().len())
                .find(|&pi| {
                    matches!(
                        self.prop_defs()[pi].from,
                        PropFrom::Aggregate(Aggregate {
                            op: AggOp::Values { first: None },
                            over: Collection::Gathered | Collection::Iterations,
                        })
                    )
                })
                .and_then(|pi| self.resolve_prop(self.prop_defs()[pi].name)),
        }
    }

    /// Whether the value a reference reads of this type is one the element
    /// types, a math or a number as it is written (a `mathValue`).
    pub fn value_typed_by_element(self) -> bool {
        self.plays(Role::MathValue)
            || self.default_prop().is_some_and(|name| {
                self.prop_type(name)
                    .map_or_else(|| PropType::Is(self).value_kind(), |pt| pt.value_kind())
                    .is_none()
            })
    }

    /// Whether a math list reads an item of this type as the tuple of its
    /// coordinates (`SymKind::ListOfMath`): a point's or a vector's, of
    /// as many as it has (a repeat of points read as a value).
    pub fn lists_as_coords(self) -> bool {
        matches!(self.text_kind(), Some(TextKind::Coords(..)))
            && matches!(self.default_sel(), Some(PropSel::Parts { .. }))
    }

    /// The ports a list reads an item with coordinates from, where the type
    /// counts them (a point, a vector): how many it has, then each (#2989).
    /// None for a type that always has as many as it reads.
    pub(crate) fn counted_coords(self) -> Option<Vec<usize>> {
        ["numDimensions", "x", "y", "z", "x4"]
            .into_iter()
            .map(|name| self.prop_index(name))
            .collect()
    }

    /// Where a math list reads an item of this type (`SymKind::ListOfMath`):
    /// its expression's port (None for a number, held as one) and its
    /// value's. None for a text, boolean or point.
    pub fn math_list_ports(self) -> Option<(Option<usize>, usize)> {
        use crate::compile::api::ValueKind as K;
        if self.value_typed_by_element() {
            return None;
        }
        let name = self.default_prop()?;
        let value = self.prop_index(name)?;
        // By what its value is to an author: a text input's is a text, a
        // choice input's an index, neither a math.
        let kind = self
            .prop_type(name)
            .map_or_else(|| PropType::Is(self).value_kind(), |pt| pt.value_kind());
        match kind {
            Some(K::Number) => Some((None, value)),
            // A math: its expression where it has one, else its value.
            Some(K::Math) => Some((
                Some(self.expr_of(value).map_or(value, |x| usize::from(x.at))),
                value,
            )),
            // A value the element types (a function iterates' item): a
            // math handle.
            None if self.plays(Role::Item) => Some((Some(value), value)),
            _ => None,
        }
    }

    /// The op with which the type prop `name` holds a value of makes its
    /// `text` (or its `latex`) of its expression alone, where it does: an
    /// atom's `electronConfiguration`, whose text is a configuration's
    /// (#5527). None where the prop holds no such value.
    pub fn own_text_op(self, name: &str, latex: bool) -> Option<crate::program::OpSpec> {
        let Some(PropType::Is(ty)) = self.prop_type(name) else {
            return None;
        };
        let pi = ty.prop_index(if latex { "latex" } else { "text" })?;
        let PropFrom::Computed { op, args } = ty.prop_defs()[pi].from else {
            return None;
        };
        match args[..] {
            [ArgFrom::Prop(a)] if ty.expr_of(usize::from(a)).is_some() => Some(op),
            _ => None,
        }
    }

    /// Where the expression prop `pi` stands for is, if it stands for one
    /// ([`PropDef::expr`]).
    pub fn expr_of(self, pi: usize) -> Option<ExprOf> {
        self.prop_defs().get(pi)?.expr
    }

    /// The prop of the expression its value stands for, if it has one.
    pub(crate) fn expression_prop(self) -> Option<usize> {
        let value = self.expr_of(self.prop_index(self.default_prop()?)?)?;
        Some(usize::from(value.at))
    }

    /// The expression a box of a grid stands for (ADR 0045): the prop its
    /// default prop stands for, or the default prop itself.
    /// With `immediate`, what is being typed in it (#5820).
    pub fn box_expr(self, immediate: bool) -> Option<usize> {
        if immediate {
            return self.prop_index("immediateValue");
        }
        let at = self.prop_index(self.default_prop()?)?;
        Some(self.expr_of(at).map_or(at, |x| usize::from(x.at)))
    }

    /// The prop that stands for the expression prop `pi` holds, if one
    /// does: a `<math>`'s `value` for its `expr`.
    pub fn value_of_expr(self, pi: usize) -> Option<usize> {
        (0..self.prop_defs().len())
            .find(|&k| k != pi && self.expr_of(k).is_some_and(|x| usize::from(x.at) == pi))
    }

    /// What an answer's response reads of an input of the type; None for a
    /// type that is no answer's input.
    pub fn response(self) -> Option<ResponseKind> {
        self.def().response
    }

    /// Whether a component of the type is an input: shown where it is
    /// written, never read as its value there (REFERENCES-1.11), where
    /// a reference to it is its value (REFERENCES-1.3).
    pub fn is_input(self) -> bool {
        self.response().is_some()
            || matches!(
                self,
                ComponentType::NumberInput
                    | ComponentType::Slider
                    | ComponentType::ItemSlider
                    | ComponentType::TextSlider
            )
    }

    /// [`Self::is_input`], or an input whose value is a set or a diagram:
    /// what a tag that reads its children can't read (REFERENCES-1.11).
    pub fn is_shown_input(self) -> bool {
        self.is_input()
            || matches!(
                self,
                ComponentType::SubsetOfRealsInput | ComponentType::OrbitalDiagramInput
            )
    }

    /// Whether a bare reference to a component of the type is its value,
    /// not the component again (REFERENCES-1.3): an input, an
    /// `<answer>`, an `<award>` or a `<choice>`. Such a reference takes
    /// no `hide` of the component's (INHERITANCE-2.4).
    pub fn bare_reference_is_value(self) -> bool {
        self.is_input()
            || matches!(
                self,
                ComponentType::Answer | ComponentType::Award | ComponentType::Choice
            )
    }

    /// The inputs a component of the type owns ([`InnerInput`], ADR 0045).
    pub fn inner(self) -> &'static [InnerInput] {
        self.def().inner
    }

    /// How a component of the type shows in text; None for its children's
    /// text.
    pub fn text_kind(self) -> Option<TextKind> {
        self.def().text
    }

    /// What a component of the type changes about where its descendants
    /// are, if anything.
    pub fn encloses(self) -> Option<Encloses> {
        self.def().encloses
    }

    /// The props of the view of a type that encloses a graph
    /// ([`Encloses::Graph`]): `xmin`, `xmax`, `ymin`, `ymax`.
    pub fn graph_bounds(self) -> Option<[usize; 4]> {
        match self.encloses() {
            Some(Encloses::Graph { bounds }) => Some(bounds),
            _ => None,
        }
    }

    /// Whether the type is math notation ([`Encloses::Notation`]): what is
    /// drawn only in a graph is rendered inside it, as its value.
    pub fn is_notation(self) -> bool {
        matches!(self.encloses(), Some(Encloses::Notation))
    }

    /// The part of a tabular the type is (`docs/tags/tabular.md`): where a
    /// table's layout reads it (#4023).
    pub fn table_part(self) -> Option<TablePart> {
        match self {
            ComponentType::Tabular => Some(TablePart::Tabular),
            ComponentType::Row => Some(TablePart::Row),
            ComponentType::Cell => Some(TablePart::Cell),
            ComponentType::Col => Some(TablePart::Column),
            _ => None,
        }
    }

    /// Whether a bare reference to a component of the type, holding one
    /// component, stands for that component (ACTIONS-1.6, LISTS-2.4): a
    /// group of one, a pick of one, a conditional content of one case and
    /// that case.
    pub fn stands_for_its_one(self) -> bool {
        matches!(
            self,
            ComponentType::Group
                | ComponentType::Select
                | ComponentType::ConditionalContent
                | ComponentType::Case
        )
    }

    /// Whether a component of the type may add children to another, as
    /// a `<callAction actionName="addChildren">` does (ADR 0138).
    pub fn adds_children(self) -> bool {
        matches!(self, ComponentType::CallAction)
    }
    /// The type whose action adds children.
    pub(crate) fn adder() -> ComponentType {
        ComponentType::CallAction
    }

    /// The type of the children an adder adds to its target (ADR 0138).
    pub fn added_children() -> ComponentType {
        ComponentType::AddedChildren
    }

    /// The type of the repeat over the picks of a select whose count only the
    /// check knows, which a list of them reads (#4531).
    pub fn repeat_over_picks() -> ComponentType {
        ComponentType::RepeatFor
    }

    /// Whether a `parent` draws what one holds though it holds it apart from
    /// its children, its values (a chart's), or draws those itself (a
    /// `<piecewiseFunction>`): its label, not one of the values of a list.
    pub(crate) fn drawn_apart(self, parent: ComponentType) -> bool {
        let label = match self {
            ComponentType::Label => "label",
            ComponentType::AxisLabel => "xLabel",
            _ => return false,
        };
        parent.prop_index(label).is_some()
    }

    /// Whether the type is a sticky group ([`Encloses::Sticky`]).
    pub fn is_sticky_group(self) -> bool {
        matches!(self.encloses(), Some(Encloses::Sticky { .. }))
    }

    /// The type an element of this type is, given whether it carries
    /// each attribute: the type a `rewrite` names when it carries that
    /// attribute (`<group rendered>` is a conditional content), else this.
    pub fn rewritten(self, has_attr: impl Fn(&str) -> bool) -> ComponentType {
        match self.def().rewrite {
            Some((attr, to)) if has_attr(attr) => to,
            _ => self,
        }
    }

    /// Whether an element of the type is only ever its owner's, which reads
    /// it from its own children, never built (a point's constraints): one
    /// built anywhere does nothing there, so it is left out, with
    /// `doenet-w0107` at its parent (DIAGNOSTICS-2.1).
    pub fn only_in_owner(self) -> bool {
        let def = self.def();
        def.flags.owned && def.owner.is_some_and(|o| !o.def().children.built())
    }

    /// Whether an element of the type, only its owner's, is also built
    /// where it is written with a name, never drawn, for references to
    /// read its props (an attraction's `threshold`, CORE-REQUESTS row 198;
    /// ADR 0080, amended): its owner still reads it as written.
    pub fn named_in_owner(self) -> bool {
        matches!(
            self,
            ComponentType::AttractTo
                | ComponentType::AttractToGrid
                | ComponentType::AttractToConstraint
                | ComponentType::ConstrainTo
                | ComponentType::ConstrainToInterior
                | ComponentType::ConstrainToGrid
                | ComponentType::ConstrainToGraph
                | ComponentType::BezierControls
                | ComponentType::ControlVectors
        )
    }

    /// Whether an element of the type constrains the point, or each point
    /// of the list, it is written in (point.constraints).
    pub fn is_a_constraint(self) -> bool {
        self.def().owner == Some(ComponentType::Point)
    }

    /// Whether the type is a subset of the reals read from math, which a
    /// comparison reads as a set (#5542).
    pub fn is_subset_of_reals(self) -> bool {
        self == ComponentType::SubsetOfReals
    }

    /// Whether what a reader enters in an input of the type is a subset of
    /// the reals whatever it is (#5543).
    pub fn always_holds_a_subset(self) -> bool {
        self == ComponentType::SubsetOfRealsInput
    }

    /// Whether a `<function>` written in an element of the type is its
    /// graph's, or one of its coordinates.
    pub fn draws_functions_written_in_it(self) -> bool {
        matches!(
            self,
            ComponentType::Curve
                | ComponentType::CurveThroughLive
                | ComponentType::EquilibriumCurve
        )
    }

    /// Whether an element of the type is `holder`'s to read: `holder` owns
    /// it, or owns what owns it (a `<curve>`'s `<controlVectors>`, in its
    /// `<bezierControls>`).
    pub fn owned_within(self, holder: ComponentType) -> bool {
        self.def().owner.is_some_and(|owner| {
            owner == holder || (owner.def().flags.owned && owner.owned_within(holder))
        })
    }

    /// Why an element of an owned type standing free is refused: what owns
    /// it (`an <award> outside an <answer>`), or that only its owner makes
    /// it.
    pub fn free_owned_refusal(self) -> String {
        let a = |tag: &str| {
            if tag.starts_with(['a', 'e', 'i', 'o', 'u']) {
                "an"
            } else {
                "a"
            }
        };
        let tag = self.tag();
        match self.def().owner {
            Some(owner) => format!(
                "{} <{tag}> outside {} <{}>",
                a(tag),
                a(owner.tag()),
                owner.tag()
            ),
            None => format!("{} <{tag}>, which only what owns it makes", a(tag)),
        }
    }

    /// The prop that holds the value of an element of the type, when it
    /// holds a scalar ([`ExtendValue::Scalar`]): a number's `value`.
    pub fn scalar_prop(self) -> Option<usize> {
        match self.def().extend_value {
            Some(ExtendValue::Scalar(pi)) => Some(pi),
            _ => None,
        }
    }

    /// The prop whose value picks what a choice of the type holds
    /// ([`StructureKind::Transparent`]'s `choice`): a conditional
    /// content's, which makes it a reactive choice.
    pub fn choice_prop(self) -> Option<usize> {
        match self.structure_kind() {
            Some(StructureKind::Transparent { choice }) => choice,
            _ => None,
        }
    }

    /// Whether the type is a choice made at load (a `<select>`): the
    /// `Choice` machinery plans it, and no prop picks what it holds.
    pub fn chooses_at_load(self) -> bool {
        self.def().machinery == Some(Machinery::Choice) && self.choice_prop().is_none()
    }

    /// Whether the type is a list of the points of a repeat's iterations
    /// (ADR 0091), its items the points the repeat's stand for.
    pub(crate) fn lists_iterations_points(self) -> bool {
        self == ComponentType::PointListOverIterations
    }

    /// Whether an index into an element of the type is one of the points
    /// it holds as rows: a `<pointList>`, which may hold those of the list
    /// it extends, made when built ([`ExtendValue::List`]).
    pub fn holds_list_points(self) -> bool {
        matches!(self.def().extend_value, Some(ExtendValue::List))
            // A list of vectors' entries, by their displacements (row 70).
            || self == ComponentType::VectorList
            // An intersection's points (`$i[1]`, CORE-REQUESTS row 231).
            || self == ComponentType::Intersection
    }

    /// What the type is to scoring, if anything ([`Scored`]).
    pub fn scored(self) -> Option<Scored> {
        self.def().scored
    }

    /// The position of the prop the type declares as `op` over `over`
    /// ([`PropFrom::Aggregate`]): a section's credit is its `Credit` over
    /// its `ScoredItems`, its number its `Count` over `SectionsThrough`.
    pub fn aggregate_prop(self, op: AggOp, over: Collection) -> Option<usize> {
        // Asked of every element for each collection, and most types
        // declare none.
        static DECLARES: std::sync::OnceLock<[bool; ComponentType::ALL.len()]> =
            std::sync::OnceLock::new();
        let declares = DECLARES.get_or_init(|| {
            std::array::from_fn(|t| {
                (ComponentType::ALL[t].prop_defs().iter())
                    .any(|d| matches!(d.from, PropFrom::Aggregate(_)))
            })
        });
        if !declares[self as usize] {
            return None;
        }
        self.prop_defs()
            .iter()
            .position(|d| d.from == PropFrom::Aggregate(Aggregate { op, over }))
    }

    /// The 0/1 prop a gate holds its children by ([`StructureKind::Gate`]).
    pub fn gate_prop(self) -> Option<usize> {
        match self.structure_kind() {
            Some(StructureKind::Gate { active }) => Some(active),
            _ => None,
        }
    }

    /// The gate the type sets on each of its children by its place
    /// ([`StepGate`], ADR 0062): a `<cascade>`'s.
    pub fn step_gate(self) -> Option<StepGate> {
        self.def().gate
    }

    /// The [`StepGate`] whose message type the type is, when one is: what
    /// shows a message of the type (ADR 0062).
    pub fn message_of(self) -> Option<StepGate> {
        static GATES: std::sync::OnceLock<Vec<StepGate>> = std::sync::OnceLock::new();
        GATES
            .get_or_init(|| {
                ComponentType::ALL
                    .iter()
                    .filter_map(|t| t.step_gate())
                    .collect()
            })
            .iter()
            .copied()
            .find(|g| g.message == self)
    }

    /// How a member of the type behaves in a sticky group: its shape, and where
    /// its points are. None for a type that is never a member.
    pub fn sticky_layout(self) -> Option<(crate::tick::snap::Shape, StickyPoints)> {
        self.def().sticky
    }
}

/// Whether attribute `attr` of a `<tag>` is read as written when the
/// document loads, before any reference is, so that a reference in it is
/// an error at it (ATTRIBUTES-1.2): what decides how the element is made
/// (a `<select>`'s `type`, a `<choiceInput>`'s `inline`), as the current
/// core's attributes of a primitive.
pub(crate) fn read_as_written(tag: &str, attr: &str) -> bool {
    let read: &[&str] = match tag {
        "select" | "list" => &["type"],
        "choiceInput" | "answer" => &["inline"],
        "repeat" | "repeatForSequence" => &["type", "valueName", "indexName"],
        "graph" => &["decorative", "identicalAxisScales", "renderer"],
        "chart" | "image" => &["decorative"],
        "sampleRandomNumbers" | "sampleMultivariateRandomNumber" | "samplePrimeNumbers" => {
            &["variantDeterminesSeed"]
        }
        _ => &[],
    };
    read.iter().any(|name| attr.eq_ignore_ascii_case(name))
}

/// Whether attribute `attr` of `<tag>` takes one value, which a conditional
/// showing nothing leaves as not written (VALUES-1.7): not a list, which
/// has no entry for it then, nor what makes, links or runs the element.
pub(crate) fn attr_is_left_by_nothing(tag: &str, attr: &str) -> bool {
    const OTHER: &[&str] = &[
        "extend",
        "copy",
        "copyWithState",
        "for",
        "name",
        "condition",
        // What an action does then is the action's.
        "target",
        "newValue",
        "triggerWhen",
        "triggerWith",
        "triggerWithTargets",
        // Lists, of no kind that says so.
        "numbers",
        "forResponse",
        "offsets",
        // An empty text there (DIAGNOSTICS-2.8).
        "replacement",
    ];
    // A collect's source and a link's place, not a range's ends.
    if matches!((tag, attr), ("collect", "from") | ("ref", "to")) {
        return false;
    }
    if attr.eq_ignore_ascii_case("bindValueTo") {
        // Bound to nothing then (INTERACTION-1.1).
        return matches!(tag, "mathInput" | "textInput" | "booleanInput");
    }
    !(OTHER.iter()).any(|name| attr.eq_ignore_ascii_case(name))
        && ComponentType::from_tag(tag).is_some_and(|ty| {
            !(ty.def().attributes.iter()).any(|a| {
                crate::dast::same_attr(attr, a.name)
                    && matches!(
                        a.kind,
                        AttrKind::Points { .. } | AttrKind::Scalars | AttrKind::Entries
                    )
            })
        })
}

/// Whether attribute `attr` of a `<tag>` takes true or false.
pub(crate) fn attr_is_boolean(tag: &str, attr: &str) -> bool {
    use crate::compile::api::ValueKind as K;
    ComponentType::from_tag(tag).is_some_and(|ty| {
        let def = ty
            .prop_defs()
            .iter()
            .find(|d| d.attr_name().eq_ignore_ascii_case(attr));
        // One echoed as its own name has no definition here (a text's
        // `draggable`).
        let kind = ty.prop_type(def.map_or(attr, |d| d.name));
        // A literal flag is one whatever a prop of its name holds (a math
        // input's `list`, where `$mi.list` is the list of its maths).
        ty.def().attributes.iter().any(|a| {
            matches!(a.kind, AttrKind::LiteralFlag) && crate::dast::same_attr(attr, a.name)
        }) || matches!(kind, Some(t @ PropType::Is(_)) if t.value_kind() == Some(K::Boolean))
    })
}

/// Whether an element of type `ty` takes attribute `attr`.
pub(crate) fn accepts_attribute(ty: ComponentType, attr: &str) -> bool {
    (accepted_attributes(ty).iter()).any(|(name, _)| name.eq_ignore_ascii_case(attr))
}

/// Whether attribute `attr` of a `<tag>` is one every tag takes (`hide`,
/// `isResponse`), or one its planner declares, which checks what is written
/// itself; any other is a setting echoed as written.
pub(crate) fn attr_is_read(tag: &str, attr: &str) -> bool {
    ["hide", "isResponse"]
        .iter()
        .any(|a| attr.eq_ignore_ascii_case(a))
        || ComponentType::from_tag(tag).is_some_and(|ty| {
            // `switchable`: a click is decided by it as written (the
            // bridge's `switchFlag`), so one that is neither is taken out.
            // So is a literal flag (`includeAutoName`), which no planner
            // checks (#5536).
            (ty.def().attributes.iter()).any(|a| {
                a.name != "switchable"
                    && !matches!(a.kind, AttrKind::LiteralFlag)
                    && crate::dast::same_attr(attr, a.name)
            })
        })
}

/// Whether a component of type `ty` is one a graph has no place for, a
/// paragraph or a division (graph.children, #4061).
pub(crate) fn has_no_place_in_a_graph(ty: ComponentType) -> bool {
    matches!(ty.tag(), "p" | "div") || ty.def().list_item == Some(ListItemRole::Section)
}

/// Whether a graph doesn't draw a component of type `ty` written in it: a
/// paragraph, a division, or DoenetML shown as text (graph.children).
pub(crate) fn not_drawn_in_a_graph(ty: ComponentType) -> bool {
    has_no_place_in_a_graph(ty) || ty.def().flags.shows_source
}

/// Whether attribute `attr` of a `<tag>` is a boolean one read by its
/// declaration (`AttrKind::Flag`), which may be a condition. `hide` is read
/// apart (`Planning::hide_condition`), as is a container's hold.
pub(crate) fn attr_is_flag(tag: &str, attr: &str) -> bool {
    !attr.eq_ignore_ascii_case("hide")
        && ComponentType::from_tag(tag).is_some_and(|ty| {
            ty.def().attributes.iter().any(|a| {
                matches!(
                    a.kind,
                    AttrKind::Flag { .. } | AttrKind::FlagOrWords(_) | AttrKind::OnOrRef
                ) && crate::dast::same_attr(attr, a.name)
            })
        })
}

/// Whether attribute `attr` of a `<tag>` takes a text or a list, which
/// written with no value is an error at it, read as not written
/// (ATTRIBUTES-1.1, #5065): a value as content (an input's `prefill`) or
/// a list of entries or scalars. A literal text attribute is a keyword (a
/// `simplify`, a `format`), where written alone it is `true`.
pub(crate) fn attr_takes_text_or_list(tag: &str, attr: &str) -> bool {
    use crate::compile::api::ValueKind as K;
    ComponentType::from_tag(tag).is_some_and(|ty| {
        // One a boolean prop takes is `true` (a `hideInitialCondition`).
        let boolean = ty
            .prop_defs()
            .iter()
            .find(|d| d.attr_name().eq_ignore_ascii_case(attr))
            .is_some_and(|d| {
                matches!(ty.prop_type(d.name), Some(t @ PropType::Is(_)) if t.value_kind() == Some(K::Boolean))
            });
        !boolean
            && ty.def().attributes.iter().any(|a| {
                crate::dast::same_attr(attr, a.name)
                    && matches!(
                        a.kind,
                        AttrKind::Content | AttrKind::Entries | AttrKind::Scalars
                    )
                    // What an `<indexOf>` looks for may be of any type.
                    || a.name == "target" && matches!(a.kind, AttrKind::Scalar)
                        && crate::dast::same_attr(attr, a.name)
            })
    })
}

/// Whether attribute `attr` of a `<tag>` takes one number, math or point:
/// written empty, it is read as not written, with a warning at it
/// (DIAGNOSTICS-2.8, #3250). A boolean written with no value is true, but
/// `quoted` with nothing or spaces in it, it is written empty too
/// (ATTRIBUTES-1.1, #4588, #4615); a text, a list or a keyword written
/// empty is a value of its own, but a style's setting on what it styles.
pub(crate) fn attr_takes_one_value(tag: &str, attr: &str, quoted: bool) -> bool {
    use crate::compile::api::ValueKind as K;
    let Some(ty) = ComponentType::from_tag(tag) else {
        return false;
    };
    // An input bound to nothing (INTERACTION-1.1, #5970).
    if quoted && attr.eq_ignore_ascii_case("bindValueTo") && ty.is_input() {
        return true;
    }
    // A style's number and its settings, on what they style (#4229) and in
    // the style's own definition (#4199). A palette's name reads its own.
    if attr.eq_ignore_ascii_case("styleNumber")
        || (ty.draws_in_style_colors() && crate::style::is_setting(attr))
        || (ty.def().flags.style_definition && crate::style::is_setting(attr))
    {
        return true;
    }
    let boolean = |t: Option<PropType>| matches!(t, Some(t @ PropType::Is(_)) if t.value_kind() == Some(K::Boolean));
    if quoted
        && (attr.eq_ignore_ascii_case("isResponse")
            || attr.eq_ignore_ascii_case("convertBoolean")
            || attr.eq_ignore_ascii_case("hide")
            // A number of no prop, as the tag is never a component (#5697).
            || (ty == ComponentType::AttractToAngles && attr.eq_ignore_ascii_case("threshold"))
            || (ty == ComponentType::Select && attr.eq_ignore_ascii_case("withReplacement"))
            || (ty == ComponentType::FunctionIterates && attr.eq_ignore_ascii_case("function"))
            // Bare it is a medium grid; empty, none is asked for (#5656).
            || (ty == ComponentType::Graph && attr.eq_ignore_ascii_case("grid"))
            // The one set or diagram it starts with, unlike a text or a
            // math input's, which an empty one is a value of (#5755).
            || (matches!(
                ty,
                ComponentType::SubsetOfRealsInput | ComponentType::OrbitalDiagramInput
            ) && attr.eq_ignore_ascii_case("prefill"))
            || ty
                .prop_defs()
                .iter()
                .find(|d| d.attr_name().eq_ignore_ascii_case(attr))
                .is_some_and(|d| boolean(ty.prop_type(d.name))))
    {
        return true;
    }
    // One of a list of keywords, written empty: read as not written, with
    // a warning at it, not an error for a keyword it isn't (`<chart
    // type="">`, DIAGNOSTICS-2.8, #5250).
    if quoted
        && ty.def().attributes.iter().any(|a| {
            a.name.eq_ignore_ascii_case(attr)
                && matches!(a.kind, AttrKind::Choice(_) | AttrKind::ChoiceOrRef(_))
        })
    {
        return true;
    }
    // How a number shows, on any type (ADR 0058): `displayDigits=""` is
    // read as not written (DIAGNOSTICS-2.8, #5105).
    if let Some(name) = PRESENTATION_ATTRS
        .iter()
        .find(|n| n.eq_ignore_ascii_case(attr))
        && let Some(t @ PropType::Is(_)) = ty.prop_type(name)
    {
        return matches!(t.value_kind(), Some(K::Number))
            || (quoted && t.value_kind() == Some(K::Boolean));
    }
    // How many of its items a list shows (`maxNumber=""`, #4379): read from
    // a value, or a number alone on a `<list>` before it is settled.
    if (ty.def().attributes.iter()).any(|a| {
        a.name.eq_ignore_ascii_case(attr)
            && (matches!(a.kind, AttrKind::Limit) || a.name == "maxNumber")
    }) {
        return true;
    }
    // A random selection's count and the range it selects from, numbers
    // it reads at load: written empty, read as not written, with a
    // warning at it (DIAGNOSTICS-2.8, #5400).
    let selection = ty == ComponentType::Select
        || ty.tag().starts_with("select")
        || ty.tag().starts_with("sample");
    if selection
        && ["numToSelect", "numSamples", "from", "to", "step", "length"]
            .iter()
            .any(|n| n.eq_ignore_ascii_case(attr))
        && (ty == ComponentType::Select && attr.eq_ignore_ascii_case("numToSelect")
            || ty
                .def()
                .attributes
                .iter()
                .any(|a| a.name.eq_ignore_ascii_case(attr)))
    {
        return true;
    }
    // The prop the attribute gives, or the props it combines (a circle's
    // `center`): one a display setting reads, or a style, has its own
    // reading of a bare attribute (a flag's on).
    let name = match ty
        .prop_defs()
        .iter()
        .find(|d| d.attr_name().eq_ignore_ascii_case(attr))
    {
        Some(def) if matches!(def.from, PropFrom::Attribute | PropFrom::ByPlanner) => def.name,
        Some(_) => return false,
        None => match ty.combined_names().find(|n| n.eq_ignore_ascii_case(attr)) {
            Some(n) => n,
            // One no prop shows as it is written: a number all the same
            // (a regular polygon's `radius`, #4169). An `<indexOf>`'s targets
            // are a list, which an empty one is of none (indexOf.targets).
            None => {
                return !attr.eq_ignore_ascii_case("target")
                    && ty.def().attributes.iter().any(|a| {
                        a.name.eq_ignore_ascii_case(attr) && matches!(a.kind, AttrKind::Scalar)
                    });
            }
        },
    };
    match ty.prop_type(name) {
        Some(t @ PropType::Is(_)) => {
            matches!(t.value_kind(), Some(K::Number | K::Math | K::Point))
        }
        _ => false,
    }
}

/// Whether attribute `attr` of a `<tag>` takes one value, whatever its type:
/// given a reference to what holds nothing, it is read as written empty, so
/// as not written (VALUES-1.7, #5716). Not a list, a name or what names a
/// component; nor a text `<substitute>`'s `replacement`, an empty text there.
pub(crate) fn attr_takes_one_of_any(tag: &str, attr: &str) -> bool {
    let Some(ty) = ComponentType::from_tag(tag) else {
        return false;
    };
    if ty == ComponentType::Substitute && attr.eq_ignore_ascii_case("replacement") {
        return false;
    }
    let of_anchor = match ty.anchor_props() {
        Some(_) => ANCHOR_PRESENTATION_ATTRS,
        None => &[],
    };
    // Declared as lists: a graph's `grid`, a word or two spacings, and a
    // sequence's parameters, each one value.
    let of_type: &[&str] = match ty.tag() {
        "graph" => &["grid"],
        "sequence" | "repeatForSequence" => &["type", "from", "to", "step", "length"],
        _ => &[],
    };
    attr_takes_one_value(tag, attr, true)
        || of_type.iter().any(|p| crate::dast::same_attr(attr, p))
        || ty.def().attributes.iter().any(|a| {
            crate::dast::same_attr(attr, a.name)
                && !matches!(
                    a.kind,
                    AttrKind::Points { .. }
                        | AttrKind::Scalars
                        | AttrKind::Entries
                        | AttrKind::Written
                        | AttrKind::Ref
                        | AttrKind::Component
                        | AttrKind::Link
                        | AttrKind::After(_)
                )
        })
        || (PRESENTATION_ATTRS.iter())
            .chain(of_anchor)
            .chain(ty.def().presentation)
            .any(|p| crate::dast::same_attr(attr, p))
}

/// Whether attribute `attr` of a `<tag>` is read as not written where a
/// reference in it is a type mix (VALUES-1.4, DIAGNOSTICS-2.8): one that
/// takes one value, and a point's `coords` or `xs` where the reference is
/// the `whole` of it. A `condition` and a `credit` are not: the one shows
/// nothing, the other gives none. Nor is what the tag can do nothing
/// without: an argument, a blank there (LISTS-1.7); an action's target and
/// its value, an error at the action (ACTIONS-1.2); what an `<indexOf>`
/// looks for; and a selection's parameters, with which nothing is drawn
/// (CHOICES-2.6).
pub(crate) fn attr_unwritten_by_a_mix(tag: &str, attr: &str, whole: bool) -> bool {
    let is = |name: &str| crate::dast::same_attr(attr, name);
    let its_own = ["condition", "credit", "input", "target", "newValue"];
    let selects = tag.starts_with("select") || tag.starts_with("sample");
    let parameter = !["hide", "fixed", "disabled"].iter().any(|n| is(n));
    if its_own.iter().any(|n| is(n)) || selects && parameter {
        return false;
    }
    let of_coordinates = whole
        && (is("coords") || is("xs"))
        && ComponentType::from_tag(tag) == Some(ComponentType::Point);
    of_coordinates || attr_takes_one_of_any(tag, attr)
}

/// The named sequence a bare reference to a component of type `ty` reads
/// whole, `prop` its planned props: the values chosen of a choice input
/// that selects several (choiceInput.select-multiple, #3691). None for any
/// other, whose bare reference is one value.
pub(crate) fn bare_sequence(
    ty: ComponentType,
    prop: impl Fn(usize) -> Option<crate::compile::api::Source>,
) -> Option<PropSel> {
    use crate::compile::api::{Leaf, Source};
    if !is_choice_input(ty) {
        return None;
    }
    matches!(prop(ty.prop_index("selectMultiple")?)?, Source::Leaf(Leaf::Const(v)) if v == 1.0)
        .then(|| ty.resolve_prop("selectedValues"))?
}

/// Of a copy of a choice input that aliases its referent's ports (a bare
/// extend, `ListLen::AsReferent`), the `inline` it writes itself, which
/// is its own and not its referent's (#3692): its position and value, when
/// its planned source (`prop`) is a constant.
pub(crate) fn own_copy_inline(
    ty: ComponentType,
    prop: impl Fn(usize) -> Option<crate::compile::api::Source>,
) -> Option<(usize, f64)> {
    if !ty.def().flags.drawn_extend_is_bare {
        return None;
    }
    let pi = ty.prop_index("inline")?;
    match prop(pi)? {
        crate::compile::api::Source::Leaf(crate::compile::api::Leaf::Const(v)) => Some((pi, v)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::ComponentType;
    use std::path::Path;

    /// Every prop of every type, resolved, spells back (`sel_name`) to a
    /// name that resolves to the same place.
    #[test]
    fn a_resolved_prop_spells_back_to_itself() {
        for &ty in ComponentType::ALL {
            let mut names: Vec<String> = ty.prop_defs().iter().map(|d| d.name.into()).collect();
            names.extend(ty.combined_names().map(str::to_string));
            if let Some(list) = ty.list() {
                names.extend(list.names.iter().map(|n| n.to_string()));
                names.extend((1..=3).map(|k| format!("{}{k}", list.item)));
            }
            if let Some(coords) = ty.given_coords() {
                names.extend(coords.iter().map(|c| format!("{c}2")));
            }
            for name in names {
                let Some(sel) = ty.resolve_prop(&name) else {
                    continue;
                };
                let spelled = ty.sel_name(sel);
                assert_eq!(
                    ty.resolve_prop(&spelled),
                    Some(sel),
                    "{}.{name} spells as {spelled}",
                    ty.tag()
                );
            }
        }
    }

    /// A default prop resolves wherever a type has one.
    #[test]
    fn every_default_prop_resolves() {
        for &ty in ComponentType::ALL {
            if let Some(dp) = ty.default_prop() {
                assert_eq!(ty.default_sel(), ty.resolve_prop(dp), "{}", ty.tag());
                assert!(ty.default_sel().is_some(), "{}.{dp}", ty.tag());
            }
            if let Some(points) = ty.table_points() {
                assert_eq!(ty.table_point_positions().len(), points.len());
            }
        }
    }

    /// Every `.rs` file under `dir`.
    fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    /// No component file but `define.rs` writes `f64::NAN` itself: NaN
    /// is `NO_VALUE` or [`Wire::undefined`] / [`Source::undefined`]. A spec
    /// (`*.spec.rs`) may expect one.
    #[test]
    fn components_write_no_nan_of_their_own() {
        // Spelled in two halves, so this file does not find itself.
        let needle = concat!("f64", "::NAN");
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components");
        let mut files = Vec::new();
        sources(&dir, &mut files);
        let found: Vec<String> = files
            .iter()
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n != "define.rs" && !n.ends_with(".spec.rs"))
            })
            .flat_map(|p| {
                let text = std::fs::read_to_string(p).unwrap();
                text.lines()
                    .enumerate()
                    .filter(|(_, l)| l.contains(needle) && !l.trim_start().starts_with("//"))
                    .map(|(i, l)| format!("{}:{}: {}", p.display(), i + 1, l.trim()))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(
            found.is_empty(),
            "write NO_VALUE for a value not given, or Wire::undefined after a warning:\n{}",
            found.join("\n")
        );
    }

    /// No planner computes a slot position (`list_slot`, [`Port::table`]):
    /// it names a port.
    #[test]
    fn components_compute_no_slot_positions() {
        // Spelled in halves, so this file does not find itself.
        let needles = [concat!(".list_", "slot("), concat!("Port::", "table(")];
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components");
        let mut files = Vec::new();
        sources(&dir, &mut files);
        let found: Vec<String> = files
            .iter()
            .filter(|p| p.file_name().is_some_and(|n| n != "define.rs"))
            .flat_map(|p| {
                let text = std::fs::read_to_string(p).unwrap();
                text.lines()
                    .enumerate()
                    .filter(|(_, l)| {
                        needles.iter().any(|n| l.contains(n)) && !l.trim_start().starts_with("//")
                    })
                    .map(|(i, l)| format!("{}:{}: {}", p.display(), i + 1, l.trim()))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(
            found.is_empty(),
            "name a port (`Props::PORTS`, `wiring.item(k)`, `wiring.hidden(..)`) instead of computing a position:\n{}",
            found.join("\n")
        );
    }

    /// A type planned from its table has no `by_planner` prop.
    #[test]
    fn a_table_type_plans_every_prop() {
        let found: Vec<String> = ComponentType::ALL
            .iter()
            .filter(|ty| matches!(ty.def().planner, crate::compile::api::Planner::Props))
            // What owns it, or machinery, plans it.
            .filter(|ty| !ty.def().flags.owned && ty.def().machinery.is_none())
            // Nor a repeat-like type's item, which its declared function
            // wires (ADR 0040), when nothing else makes one.
            .filter(|&&ty| {
                !(ty.def().flags.internal
                    && ComponentType::ALL
                        .iter()
                        .any(|o| o.def().item.is_some_and(|i| i.ty == ty)))
            })
            .flat_map(|ty| {
                ty.prop_defs()
                    .iter()
                    .filter(|d| d.from == super::PropFrom::ByPlanner)
                    .map(move |d| format!("{}.{}", ty.tag(), d.name))
            })
            .collect();
        assert!(
            found.is_empty(),
            "by_planner props of table types: {found:?}"
        );
    }

    /// No planner reaches the DAST, a node, an `extend` referent or the
    /// `extend` itself: it reads its record.
    #[test]
    fn components_read_no_source() {
        // Spelled in halves, so this file does not find itself.
        let needles = [
            concat!(".da", "st()"),
            concat!(".no", "de()"),
            concat!(".ba", "se()"),
            concat!(".ext", "end()"),
        ];
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components");
        let mut files = Vec::new();
        sources(&dir, &mut files);
        let found: Vec<String> = files
            .iter()
            .flat_map(|p| {
                let text = std::fs::read_to_string(p).unwrap();
                text.lines()
                    .enumerate()
                    .filter(|(_, l)| {
                        needles.iter().any(|n| l.contains(n)) && !l.trim_start().starts_with("//")
                    })
                    .map(|(i, l)| format!("{}:{}: {}", p.display(), i + 1, l.trim()))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(
            found.is_empty(),
            "read the element's record (`Attrs::of(ctx.record())`) instead of the source:\n{}",
            found.join("\n")
        );
    }

    /// [`PlanCtx`]'s planner methods match a recorded count, so the API
    /// grows only deliberately.
    /// REFERENCES-1.7: of each type of child a type uses only one of, every
    /// one but the last is superseded; a type it reads many of is not.
    #[test]
    fn of_a_child_read_once_the_earlier_ones_are_superseded() {
        use ComponentType as T;
        let children = [
            (0, T::Label),
            (1, T::Math),
            (2, T::Label),
            (3, T::Title),
            (4, T::Label),
        ];
        assert_eq!(T::Point.superseded(children.into_iter()), vec![0, 2]);
        // A matrix reads one `<math>`, an award one `<when>`.
        assert_eq!(
            T::Matrix.superseded([(0, T::Math), (1, T::Math)].into_iter()),
            vec![0]
        );
        assert_eq!(
            T::Award.superseded([(0, T::When), (1, T::When)].into_iter()),
            vec![0]
        );
        // A legend takes a label per curve.
        assert!(
            T::Legend
                .superseded([(0, T::Label), (1, T::Label)].into_iter())
                .is_empty()
        );
    }

    #[test]
    fn plan_ctx_grows_deliberately() {
        // 25: ADR 0045 added `inner`, `plan_inner`, `inner_quotient` and
        // `Inner::port`, for the inputs a type owns; ADR 0041 a list's
        // entries and an entry read as math. 27: ADR 0043 added
        // `operand_expr` and `operator_expr`, for operators over math. 31:
        // ADR 0049 added `interval`, a domain's endpoints and closedness,
        // `symbol`, a function's variable as a math cell,
        // `children_playing`, a piecewise function's pieces, and
        // `sym_tokens`, a curve's coordinate from its tuple's entry.
        // 33: ADR 0041 step 3 added which entries are a value list's
        // element children as they stand, and a point list's points. 35:
        // ADR 0053 added `entry_kind` and `reference_entries`, for what a
        // sort compares and what a text joins. 38: ADR 0053 added
        // `ref_prop`, `ref_of_elem` and `ref_cells`, for a sort by a prop
        // of its operands (`sortByProp`, a vector's displacement or tail).
        // 40: ADR 0058 added `ancestor_prop` and `kept_child_text`, for a
        // section's full number and title as text. 41: ADR 0062 added
        // `is_step`, for a step of a cascade, which aggregates its scores.
        // 44: ADR 0064 added `ref_kind`, `not_a_boolean` and `type_mix`, for
        // a `<boolean>` of a number or a text, a type mix (VALUES-1.4). 45:
        // ADR 0072 added `entry_number`, a list's entry read as a number, a
        // math cell evaluated.
        // ADR 0074 added `source_text`, a sequence's letters or math as
        // written.
        // ADR 0075 added `children_joined`, a label's text as a value.
        // ADR 0077 added `place_among`, a choice's place among its input's.
        // ADR 0076 added `boolean_as_number`, for a boolean among an
        // operator's operands (VALUES-1.4).
        // ADR 0083 added `equation_value`, a line's equation that is a
        // math value, read in the tick.
        // ADR 0088 added `set_formula_binds`, the variables a function's
        // formula binds, which an evaluation inlined in it must not
        // capture.
        // ADR 0053 (sweep 5) added `content_joined`, an `<updateValue
        // type="text">`'s new value of text and references joined.
        // ADR 0095 added `may_be_number`, whether an operator's operand
        // may hold a number as it runs, so a sum of numbers is a number.
        // The list plan (step 4) added `item_count`, how many items a
        // list of components holds (LISTS-2.5).
        // ADR 0096 added `ref_shown` back (a callAction's missing-action
        // warning names its target as written) and `warn_with`, a coded
        // warning with the values of its message's blanks.
        // ADR 0097 added `check_work_ancestor`, the prop of the nearest
        // container a section-wide check work may be under.
        // The list plan (step 4) added `component_rows`, a sort's or a
        // shuffle's components as its rows (LISTS-2.5), and `item_refs`,
        // the items of a list of components it is given by reference
        // (and `iteration_refs`, a repeat's iterations of components, each
        // one, which a shuffle moves whole, #3163);
        // `names_components_in_order`, a `<text>` reading a shuffle of
        // components, which has no value.
        // ADR 0100 added `own_ports_expr`, a math cell over the element's
        // own ports (a parabola's equation over its coefficients).
        // ADR 0104 added `lenient_math`, an attribute's math read as a
        // `<math>`'s own text is (a math's `assumptions`, `x ∈ R`).
        // ADR 0044 (amended) added `enclosing_type`, the type an element
        // sits in through the structure (an `<mrow>`'s display).
        // ANSWERS-1.5 (amended) removed `is_step`: a cascade's step aggregates only
        // when its author says so.
        // ADR 0077 (amended) added `parent_record`, a choice reading
        // whether its input selects several.
        // `valueOnBlank` (VALUES-2.5) added `math_shape`, a math's `valueOnBlank` reading whether
        // its expression is a number or one reference to a math, and
        // `lone_element`, a boolean reading a lone value element as a type
        // mix (VALUES-1.4).
        // ADR 0108 added `items_count`, the count of a repeat's or a
        // collect's items a `<count>` adds.
        // #2937 added `host_attempts_cap`, the host's `maxNumAttempts`
        // flag, which a section-wide check work's limit is under.
        // #2945 added `host_word`, a word of the document's language the
        // host gave the load (a section's name and title template).
        // `kept_child` came with a section's title that is not literal
        // text, which reads its `<title>` child's `value`.
        // The markup-text group (ADR 0119) added `children_doenetml`, a
        // `<displayDoenetML>`'s children as DoenetML; the parsons group
        // added `children_through`, a parsons's blocks read through its
        // `<anyOrder>`s, and `has_content`, a block warning when it is
        // empty; the structure-pages group added `child_count`, how
        // many components the children are (a paginator's pages); the inputs-ode group (ADR 0118) added
        // `inner_expr`, a child's prop as a math cell (an ODE's right-hand
        // side), and `children_source`, the children written back as
        // DoenetML (a code editor's prefill). The tables group (#2970)
        // added `content_nodes`, `content_math`, `written_attr_nodes`,
        // `written_attr_text` and `parent_flag`: a `<cell>`'s content read
        // as text, math and a number, its `prefill` read when it holds
        // nothing, and whether its row is a header. #2866 added
        // `sole_literal_text`, a label written as one literal text, a
        // given value a change through `$P.label` sets. `list_pieces`
        // reads an attribute's text and references as a list's children
        // (an `<updateValue>`'s `newValue="$l 4"`, ACTIONS-1.4). The
        // read-once declaration (REFERENCES-1.7) renamed `last_child` and
        // `last_child_text` to `kept_child` and `kept_child_text`, and added
        // `supersedes` and `superseded_ref`, which a matrix reads its one
        // `<math>` through. REFERENCES-1.9 added `extend_shown` and
        // `writes_child`: what a choice input's extend can't write, choices
        // of its own and `shuffleOrder`. `stand_in` plans a group or
        // conditional content of one component, read for its text, as that
        // component. `error_not_boxing` reports an attribute in error on an
        // element made without it (DIAGNOSTICS-2.8: `<math simplify="banana">`).
        // The constraints family (#2962) added `element_refs`: the elements
        // written in a point's constraint (`<constrainTo><line/>`), each read
        // as a reference to it.
        // `correctness` is whether a container's answers show and color
        // correctness, its own or its container's (INHERITANCE-1.5), and
        // `submit_label` what its check-work button says.
        // `referent_rounding` reads the digits a number reference's
        // source shows, which its text keeps (VALUES-2.1).
        // `coords` reads a point's content of one or three coordinates
        // (#2989).
        // `warn_at_attribute` marks an attribute, not the element (a
        // math input's function names, #2996).
        // The constraints family (#2962) added `element_refs`: the
        // elements written in a point's constraint (`<constrainTo><line/>`),
        // each read as a reference to it.
        // #2993 added `feedback_texts`, a `<choice>`'s feedbacks: the texts
        // its `feedbackCodes` name in the definitions around it, then its
        // `feedbackText`. The copy of a repeat (#3464) and `<matching>`
        // (#3497) added two more.
        // `holds_input` says a cell's content holds an input it draws
        // (REFERENCES-1.11), which it does not read as math.
        // `condition_of_tokens` reads a boolean list's entry written as a
        // condition (`!$p.open`), whose references are planned already.
        // `list_read_opts` reads how a math list reads its items' text, its
        // `splitSymbols` and `functionSymbols` (#2986).
        // A label's text with its elements shown (`children_shown`,
        // #2984) one more.
        // `shows_correctness` reads whether an element writing no
        // `showCorrectness` shows it, a matching's item feedback (#3349).
        // `ref_list_parts` says a reference names a point's `xs`, which an
        // `<updateValue>` writes as the point (#2989).
        // `object_refs` reads a constraint's objects through a `<group>`
        // (PLACEMENT-1.2).
        // `element_refs` was dropped again (object_refs replaced it,
        // 852498180).
        // `rendered_text` is a `<p>`'s or an `<li>`'s content as it shows
        // in text (#3837). `ref_written_tag` and `ref_written_text` read the
        // tag and the heading flags written on a ref's target (#4150).
        // `error_at_member`: a point's constraint it can't plan is an
        // error at the constraint, and the point is made without it
        // (#4240).
        // `warn_at_member` marks a constraint's own warning at it
        // (`doenet-w0222` at a `<constrainToAngles>`, #2962).
        // `warn_at_child_attribute` marks a child's attribute, a choice's
        // ignored `preSelect` (choiceInput.preselect).
        // `source_input_in` finds an input in a source's choice, which an
        // inline copy or extend can't show (choiceInput.inline), and
        // `extend_chain_attr_text` the `inline` its sources write.
        // `notation_latex` is math notation's LaTeX, an `<m>`'s and an
        // `<md>`'s `latex` (#4266).
        // `answer_list_entry`: a choice input that selects several reads
        // each place its answer submitted, its response's texts (#3762).
        // `own_elem` names the element a spreadsheet plans, whose grid's
        // counts alias its own (ADR 0134). `within` says a `<cell>` sits in
        // a spreadsheet, whose cells a reader types into (ADR 0134).
        // `last_child_written` finds a graph's `<xLabel>` and `<yLabel>`
        // children, one type told apart by its tag (#3000). `place_text`
        // is what a `<cell>` that extends a spreadsheet's place holds: that
        // place's text (ADR 0134).
        // `referent_without_commas`: a text of a list written
        // `displayWithCommas="false"` joins its items with nothing between
        // them (LISTS-1.1, #4311).
        // `enclosing_attr` reads the `boxAll` a section's cascade writes,
        // and `extends` says a section takes its `boxed` from its referent
        // (#107, `SectioningComponent`'s `boxed`).
        // `literal_not_a_number` refuses a literal number attribute at the
        // attribute (DIAGNOSTICS-2.8), and `literal_text` tells an attribute
        // written wrong, an error, from one written blank or as a reference.
        // `info_at_attribute` and `input_read_by`: a bound read from an
        // input keeps its default, with an info at compile (#3072).
        // `draggable` is an object's own `draggable`, else the nearest
        // container's (INHERITANCE-1.5, #3214).
        // `repeat_objects` reads a repeat of objects written in a
        // constraint, one per iteration (#3380).
        // `choice_runs`: the choices a choice input's `<shuffle>` or
        // `<sort>` orders, which the outline makes its own (#3694).
        // `math_read_with` reads a math input's prefill as a `<math>`'s
        // own text, with the input's reading options (#2996).
        // `child_literal_text`: a card's text as written, for a card
        // sort's warning that one text is in two piles (`doenet-w0248`).
        // `shows_correctness` is gone: a matching and a card sort take
        // their own `showCorrectness` through `correctness`.
        // `case_shown` and `case_objects`: the case a `<conditionalContent>`
        // of constraints, or of a constraint's objects, shows (ADR 0135).
        // `reads_as`: what a bare reference to the element reads as, where
        // its type says nothing (a letters `<selectFromSequence>` that picks
        // one, a text: CORE-REQUESTS row 71).
        // `info_at_attribute` and `input_read_by`: a bound read from an
        // input keeps its default, with an info at compile (#3072).
        // `only_child_math`: a `<choice>`'s `math`, its one child's value
        // read as math where it is a math or a number.
        // `as_number`: one reference read as a number, a text as the math
        // it writes, a math list's entry as its number: a point's
        // coordinate's (moved from the point's planner) and a selection's
        // exclude's and combination entry's (#3892).
        // `through_one`: a bare reference to a wrapper of one as one to the
        // component it stands for, an action's target (#4096).
        // `added_count_ref`: an adder's reference to the count of the
        // children it adds (ADR 0138).
        // `warn_listing_at_attribute`: a warning at an attribute whose
        // catalog message takes a list (CORE-REQUESTS row 153).
        // `written_as_value` and `notation_math`: an `<m>` written in a
        // math or a list of maths is read as its math (#3163).
        // `keeps_item_whole`: a shuffle keeps a group of several
        // whole, one operand (#3163).
        // `group_of_several`: a group of several written with text and
        // elements alone is its content in a text or a boolean (#3015).
        // `read_as_operand`: a one-input operator over math read as its
        // operand's text is, by the `format`, `splitSymbols` and the like
        // the operator writes, as a `<math>`'s are (#2986).
        // `expr_is_numeric`: whether a tuple's entry is lowered, so a
        // simplify reaches a symbolic one alone (CORE-REQUESTS 138, 139).
        // `ref_prop_name`: a text's pieces take their split from the prop
        // their reference reads, `$t.words` (#2988).
        // `compares_nothing`: a `<boolean>` of no comparison takes the
        // compare attributes, which change nothing there.
        // `ref_written_dims`: how many coordinates a point or a vector
        // writes, for an updateValue that would change it (#4120).
        // `referent_dims`: a point whose content is one point of three
        // coordinates has its three (#2989).
        // `inherited_flag`: a flag attribute as the nearest element
        // around writes it (a section's `completedColorRequiresCredit`).
        // `ref_written_choice_texts`: the choices a literal newValue of an
        // updateValue must name (#4120).
        // `ref_never_shown`: a conditionalContent whose conditions are all
        // written false, which an updateValue can never act on (#4120).
        // `expr_reads_nothing`: a simplified math of text alone holds what
        // is written to it, shown simplified (#4325).
        // `ref_written_content`: a math input's prefillLatex naming an
        // element is that element's literal LaTeX (#2996).
        // `error_at_input_in`: an input in an inline choice input's own
        // choice is an error at it (REFERENCES-1.11, #3075).
        // `item_ref`: item `k` of a repeat or a collect whose count is a
        // cell, an entry of a capped list over it (ADR 0129, amended).
        // `capped_items`: a capped list's live length and entries, among a
        // list operator's operands (ADR 0129, amended).
        // `children_as_text`: a label's `text` and `latex`, its children
        // with each math's own text or LaTeX (#4614).
        // `written_text`: content or an attribute written as an array, a
        // set or an interval isn't a point's coordinates (#3327).
        // `warn_decided`: such content written literally is a warning,
        // though its code is the current core's info (#3327).
        // `ref_function_symbols`: the references a one-input operator
        // over math reads as function symbols in its text, as a
        // `<math>`'s `referencesAreFunctionSymbols` (#2986).
        // `read_as`: an operator's expression read as its text operands
        // are, a `<sum splitSymbols="false">`'s.
        // `operator_attr_text`: how an operator over math reads its text,
        // as written or as an operator it is written in says.
        // `path_hides`: the `hide` of each element on a sort or shuffle
        // operand's path, which hides its entry (#2982).
        // `static_entries`: how many entries a reference names, so a select
        // of one binds a plain math input (row 167).
        // `extend_prop`: a prop of the element whose prop the element
        // extends, a vector's angle brackets through its displacement
        // (#3428).
        // `entry_hides`: the hide of each entry of a capped list whose
        // entries can hide but with it, which its text leaves out (#2982).
        // `ref_content_one_number`: a math input bound to a lowered math of one
        // number takes an exact entry (ADR 0141).
        // `condition_attr_nodes`: an attribute written as a condition, a
        // choice's credit `$animal=cat` read as 1 or 0 (#3759).
        // `referent_display_text`: a `<text>` of a math, a number or a
        // number's math shows it as its display settings, written or not,
        // round it, its `text` (INHERITANCE-1.8, #3582).
        // `attempts_may_be_written`: a container's unwritten
        // `maxNumAttempts` is stored only where a reference may write it
        // (#3678).
        // `list_part_refs`: a point's coordinates read whole in a text
        // (`$v.xs`) are each coordinate's text, joined (#2989).
        // `named_by_bare_reference`: notation read as what it shows
        // (`$m`, #4267) plans it.
        // `warn_at_child`, `child_written_attr_text`: PreFigure's warnings
        // about a graph's descendants (CORE-REQUESTS row 187).
        // `iteration_reference_kind`: a typed list refuses a repeat whose
        // iterations are each a bare reference rather than read it as one
        // wrong entry (CORE-REQUESTS row 175).
        // `reads_response`: a `<boolean>` of an answer's response, missing
        // before a submission, is false (ANSWERS-1.2).
        // `ref_pieces`: a text reads `$t.words` whole as its pieces
        // joined (#2988).
        // `child_attr_references`: an annotation's `ref` PreFigure reads
        // (CORE-REQUESTS row 187).
        // `blank_valueless_leaf`: a reference that is a math to a component
        // with no value a math reads is a warning and the blank (#4513).
        // `sole_literal_trimmed`: an `<m>` of one literal LaTeX holds it as
        // a given text, which a change to a label of it sets (#4375).
        // `parent_in_graph`: whether a constraint named in its point
        // (`named_in_owner`) has its point in a graph (CORE-REQUESTS row
        // 198).
        // `is_module_attr`: a module's list attribute is a capped list
        // (ADR 0117, amended).
        // `through_one_list`: a list input bound to a list whose only content
        // is one list writes that list (#4106).
        // `copied_list_pieces`: a copy of a list of its own pieces has a list
        // of its own, of those pieces (#4106).
        // `referent_num_inputs`: how many inputs a function an
        // `<evaluate>` names takes, where its DoenetML fixes it, for the
        // count's diagnostic (`doenet-w0249`, #4759).
        // `attr_written_tuple`: whether an `<evaluate>`'s `input` is one
        // tuple, one input, with references in it (#4759).
        // `reading_one_value`: an operator on one value reads a list in it
        // outside brackets as a blank with a warning (LISTS-1.7).
        // `collect_value_items`: a `<text>` of a collect of texts or
        // booleans joins its items, as a capped list's (#3847).
        // `argument_not_a_value`, `names_nothing`: a reference given to a
        // function that names what is no value it takes is a blank with a
        // warning (#4581).
        // `value_shown`, `list_shown`, `is_one_argument`,
        // `maths_shown_by_items`: a conditional given to a function is the
        // value or the list it shows, and a list of `<m>`s their maths (LISTS-1.7, #4581).
        // `text_math_as`: an `<evaluate>`'s input text read with its
        // `splitSymbols`, `functionSymbols` and `parseScientificNotation`
        // (#2866).
        // `names_several`: an action's target that is a wrapper of several
        // is refused, saying what to write (ACTIONS-1.6, #4120).
        // `expr_is_complex`: a `<number>` reads `i` as the imaginary unit.
        // `names_points_collect`: a best-fit line reads a collect of points
        // whose count changes as the list of them (#3847).
        // `own_one_number`: whether a `<mathInput>`'s own formula is one
        // number, so an entry solves it for its number (#3601).
        // `input_as_content`: the error of an input whose content is another
        // input alone, marked at it (REFERENCES-1.11, #3075).
        // `follow_dims`: a point or a vector whose coordinates are one
        // reference to a point takes its dimension (#2989).
        // `child_hides`: a choice's text leaves out a list's entries hidden
        // by a hide of their own (#4278).
        // `point_math`: a list of points of any dimension reads the math a
        // point of it is, so a write reaches that math once (#2989).
        // `live_coords`: a point's or a vector's coordinates with a list among
        // them whose count follows a value; `names_a_listed_tuple`: a math of
        // such a tuple named by them (#4315).
        // `entry_written`: what the DoenetML writes for a list's entry, read to
        // warn of a search's items written out of order (#4352, #4179).
        // `names_capped`: which capped list a reference names whole, a named
        // sequence of a live length (`$ci.selectedValues`) among them (#3691).
        // `own_prop_named`: which of its element's own props a reference
        // names, so a vector's displacement from its own end is no cycle
        // (#4387).
        // `list_as_one_value`: a `<boolean>` of a list is false, with a
        // warning (LISTS-2.8, #4458).
        // `names_three`: a segment placed by a midpoint of three coordinates is
        // in space (#2989).
        // `operand_rows`: a sort's operands, whose settings its rows show by
        // (#3857).
        // `names_live_points`, `static_points`, `points_count`: whether a list
        // of points has a live count, and how many it has (#4315).
        // `ref_elem_type`: the type of what a reference names, whose props
        // count the iterates it lists (#3645).
        // `shows_nothing_at_times`: a `<boolean>` of a conditional with no
        // else is false while no case is shown (VALUES-1.3, #3015).
        // `held_by_group`: what a sort can't compare, a group of several,
        // holds, for the error that says so (#3045).
        // `written_items`: a repeat's items where the DoenetML fixes how
        // many, in a list or a sort of any number of them (#3847).
        // `live_point`: the dimension of a shape follows that of the points
        // of a list input (#2989).
        // `lowered_math`: a math lowered to numbers, as written where a list
        // or a math input reads it as math (ADR 0139, amended).
        // `one_pick_whole`: a select of one whose pick is a list written
        // whole is read and written as that list (#4531).
        // `report_unused_content`: a point's or a vector's content its
        // attributes cover, an info where an input decides it (#4608).
        // `piece_rows`: what each item of a joined list names, for its
        // display settings.
        // `reads_as_list`: a list input or a repeat among a list's items
        // joins them, as a list written whole does.
        // `coords_of_items`: a list in `xs` is its items; `around_nothing`: an
        // operator on one value shows the blank an empty list is (#4315).
        // `sym_tokens_id`: `sym_tokens`, for a formula planned further.
        // `live_cap`: how many items of a collection an element reads, by
        // what the load finds there (#3847).
        // `is_nothing`: the blank of an item in error is of no type among a
        // sort's items (LISTS-2.8, #4575).
        // `repeats_with_text`: iterations a sort would read the first
        // component of alone are refused.
        // `names_ordered_value`: a value of a sort of what the load can't
        // tell is refused, not read as a number.
        // `most_held_by`: an sbsGroup's panels per row, its widest
        // side-by-side's (#2866).
        // `indexed_list_count`: a `<count>` of one iteration's list, as many
        // as the run finds in it.
        // `exact_entry`: a tuple's entry written `1/3` keeps its exact number
        // (ADR 0141).
        // `brackets_ignored`: a piece of a list's text that its unbalanced
        // brackets leave unreadable is a blank (LISTS-1.6, #4691).
        // `child_written_text`: an item or category of a `<tally>` written as a tag of
        // text alone, for its info (#4180).
        // `exact_entry`: a tuple's entry written `1/3` keeps its exact number
        // (ADR 0141).
        // `number_of_text`: an angle's measure that names a text is the
        // number it writes beside its math (REFERENCES-2.2).
        // `names_booleans` and `ref_written`, for a math input bound to a
        // boolean, which it doesn't edit (#4317).
        // `with_private_prop`: a curve reads a function's spline, which no
        // reference names.
        // `answer_setting`: what an input takes from its answer (#3740).
        // `names_intervals`: a function's domain given as a reference to an
        // interval (#4298).
        // `sole_text_child`: the one text written in a text, which a change is
        // passed on to (#3581).
        // `target_writes_false`: a `<callAction>` of an action its target
        // is written to refuse (`allowReflection="false"`, #4120).
        // `piece_items`: a text's items in a list or an operator (#2988).
        // `shown_by` and `operands_kind`: the display settings a number in a
        // list shows by in a text, and whether a sort's are numbers
        // (LISTS-1.5).
        // `held_copy`: a copy of a list written whole is a list of its own,
        // holding what that loads with (COPIES-1.1).
        // `fixed_written`: a draw takes a write where `fixed` is written on
        // it or on what it copies (#3861).
        // `function_chosen`: an evaluation of a function a choice picks is by
        // that one's own variables and domain (CHOICES-1.8).
        // `may_show_none`: and a blank while a conditional shows no case.
        // `need_live_lists`: the lists an index only the run knows names one
        // of, for the next compile to give live lengths (ADR 0143).
        // `shown_at_times` and `count_shown`: a list or a count of what a
        // conditional shows, nothing while it shows no case (#4273).
        // `choice_conditionals`: the choices of a `<conditionalContent>`
        // among a choice input's, there while their case is shown (#4447).
        // `names_a_part`: a coordinate that is no number shows its math in a
        // text (ADR 0139).
        // `known_text`: a run of letters or maths takes its parameters from
        // values written elsewhere (#4637).
        // `item_list_count`: a count of a list of components (#4441).
        // `read_text_as_written`: a text among maths is read by their
        // `splitSymbols` and `functionSymbols` (#4049).
        // `text_of_nodes`: a paginator's button says what a reference in its
        // label gives (ADR 0124, decision 8).
        // `panel_count`: a side by side's panels, text's among them (#4359).
        // `no_number_written`: a sampler's parameter that is no number
        // (#3938).
        // `content_written`: a slider's values may be references and maths
        // (#4271).
        // `among_live_choices`: a choice whose place others move (#4447).
        // `choice_input_record`: a choice in a copy of an input reads the
        // settings that input takes from its source (#4426).
        // `may_have_no_coords`: a point made of what may be missing is the
        // blank then (#4592).
        // `text_written_at`: a point reading a math that is an array (#3371).
        // `live_repeat_objects`: a constraint to a repeat whose count
        // follows a value (#3380).
        // `live_cap_from`: a cobweb's fewer places (row 246).
        // `conditional_shown`: a text reads a conditional a reference names.
        // `weight_unused_while_zero`: a weight its section doesn't carry
        // (#3010).
        // `live_cap_up_to`: a sampler holds more than an operator reads (#4348).
        // `is_a_list_given`: a list given to a function is its items, none
        // for an empty one (#4581).
        // `ref_written_items`: an update of a list of points with a sum of a
        // reference, whose count is fixed (#4389).
        // `made_from`, `made_from_text`: an angle made from a value (#4515).
        // `never_shows`: a conditional whose conditions are written false
        // gives a function no input (#4581).
        // `extended_value`, `first_of_tuple`, `starts_as`, `nothing_chosen`,
        // `names_entry_math`: a point or a vector made from a value is
        // missing, with an info, while that is no tuple (#4480).
        // `ref_written_alone`: an orbital diagram input prefilled by an
        // atom's diagram the load knows (docs examples, C5).
        // `ref_decided_dims`, `list_written_dims`: an update of a point
        // given by another one, or of a list of points from elsewhere, with
        // a new value of another dimension, is an error at load (#4120).
        // `child_hidden_as_written`, `kept_child_hidden_as_written`: a
        // hidden series or title of a chart is none (#4981).
        // `chosen_at_load`: a point made from a choice input whose choice
        // at the load is no tuple is missing, with an info (#4480).
        // `bare_call_written`: `$$s`, with no parentheses, is an error at
        // the reference (#5118).
        // `inner_functions`: a formula PreFigure can't evaluate, in a
        // function a graph it draws holds, is a warning at load
        // (CORE-REQUESTS row 187).
        // `reads_itself`: a slider's initialValue that reads the slider
        // is a cycle (#5175).
        // `ref_attr_written`: a sort by a prop of a list of objects is of
        // its items only where the list says no type (#4717, #4719).
        // `referent_variables`: a derivative of a function of several
        // variables that writes none takes that function's (#2998).
        // `extend_attr_written`: a copy of a math's value with content of
        // its own keeps the math's simplify (COPIES-1.6).
        // `input_start_text`: a sequence's parameter from an input that
        // starts invalid is an info at load (#3798).
        // `writes_these`: a copy of a point or a vector doesn't say again
        // what its source's content says (#4855).
        // `names_a_whole_sequence`: a text joins a sequence named whole
        // whose count only its referent's plan tells (#5184).
        // `counts_vary`: an evaluation given a conditional whose cases a
        // reader decides give different counts is an info at load (#5180).
        // `attr_reads_an_input`, `info_if_reader_decides`: an attribute a
        // reader decides is an info at load (#5180).
        // `input_may_leave_invalid`: no info at a parameter read from a
        // slider whose range keeps it valid (DIAGNOSTICS-2.9).
        // `ref_may_be_hidden`, `ref_entry_past_end`, `attr_ref_written`: an
        // action a value can make change nothing is an info at load (#5179).
        // `ref_may_show_no_case`: and one on a conditional whose case a
        // value decides (#5179). `entry_dims_set_elsewhere`: and a write
        // to a list's entry another action may give another dimension.
        // `ref_dims_at_load`: and one to an entry an input's dimension
        // decides, refused at load. `ref_is_fixed_size_matrix`: and one,
        // or an input bound, to a matrix input that keeps its size.
        // `error_at_attribute`: an attribute value that can't be used is an
        // error at it, read as not written (#5234).
        // `info_at_attribute_of`: an info at a member's attribute, a
        // point's grid settings (#5180).
        // `error_listing`: a vector's pieces of different dimensions are an
        // error at it (#5234).
        // `written_as_call`: an evaluate's miscount is an error at its
        // `input` when written as a tag, a warning in a call (#5234).
        // `ref_prop_is_none`, `dims_from_a_value`: a new value a reader
        // decides that its target may not hold (#5179).
        // `content_joined_by`, `writes_only_spaces`: a `<text>`'s runs of
        // spaces are one space, where its pieces meet and when it is only
        // spaces (VALUES-2.10, #21).
        // `content_reads_an_input`: an operator over items a reader can
        // leave none is an info at load (#4235).
        // `attr_fixed_text`: a size fixed through references (#5253).
        // `ref_count_may_change`: a count a value decides, given to a list
        // that takes a fixed count, is an info at load (#5179).
        // `position_reads_an_input`: a position in an element's content a
        // reader enters is an info at load (DIAGNOSTICS-2.9, #5180).
        // `with_sequence`: a point constrained to a curve through points
        // reads its control vectors, which no reference names (#5258).
        // `copied_live_count`: a copy of a sampler counted by a case follows
        // its referent's count (#3011).
        // `prop_refuses_zero`: a 0 written to a style number that a 0 gives
        // way on is an error at load (ACTIONS-1.2, #4120).
        // `draws_in_graph`: a sort keeps where its made rows were dragged
        // only where a graph draws them (#4378).
        // `content_count_read`: a constraint whose objects a repeat a
        // reader counts makes is an info at load (#3798).
        // `entry_element`: a sort of a list of vectors by tail reads the
        // vector written for each entry (#5315).
        // `reader_sets_x`: how a reader can set the x of a point a function
        // goes through (#5193).
        // `written_attr_source`: an attribute's references as written,
        // for a square's sizes (#5285).
        // `warn_at_attribute_of`: a warning at a member's attribute (#5193).
        // `error_at_child_attribute`: a premise's `matches` naming no response
        // is an error at it (#5234).
        // `ref_named_tags`: a target whose type a value decides may lack the
        // action, an info at load (#5179).
        // `extended_entry_start`: a point made from a list's entry of a
        // math input is missing, with an info, while it is no tuple (#4480).
        // `content_refs_reading_an_input`: a chart's value a reader
        // decides is an info at its reference (#5180).
        // `added_part`: what an `_addedChildren` is, a target's or one gate
        // of its iteration, with its log's base (#5416).
        // `written_list_text`: a copy of a list of its own text is that text
        // written again (#5551, a2c9ee8b).
        // `piece_written`: a chart's value beside its series, or one that
        // isn't a number, is a warning at it (#5250).
        // `attr_emptied`: a chart's `type` written empty is the one
        // warning at it (#5250).
        // `own_port_leaf`: a matrix's filled entry, its own port, is a leaf
        // of its expression a change writes through (#5363).
        // `ancestor_entry`: a `<controlVectors>`'s direction is its
        // curve's at its point (#5266).
        // `entry_row_type`: an input bound to a coordinate of an entry of
        // a list of vectors takes it as a vector's (#5313).
        // `writes_beside`: a `<matrixInput>` holding what it doesn't
        // take is refused, not left out (#4937).
        // `entry_may_be_one_coordinate`: a point's content an input picks
        // from a list, beside `x`, is an info at load (#4608).
        // `known_list_texts`: a select's exclude read from a list a
        // module's attribute gives is the instance's (#4944).
        // `warn_held_module_attrs`: a select in an iteration in a
        // `copyWithState` that a module attribute reaches (#4944).
        // `extended_case_starts`: a point made from a conditional none of
        // whose cases may be a tuple is an info at load (#4957).
        // `enclosing_copied_attr`: a pretzel problem reads its pretzel's
        // mode, in a copy too (#5501).
        // `inner_quotient` removed: a fraction input's value is
        // `SymKind::FractionOf` of its boxes, which writes each (#4905).
        // `attr_fixed_text_of`, `error_at_attribute_of`: a point's
        // constraint's negative threshold (#5605).
        // `extend_chain_attr_text`, `source_input_in`, `input_in_error` and
        // `marked_here`: an inline copy of a source with an input in a
        // choice, through copies of copies, and an extend adding one, are
        // errors at the input or the copy (REFERENCES-1.11, #5340);
        // `extend_input_in` is gone, as `source_input_in` covers it.
        // `choice_input_always_holds`: a graph's axis read from a choice
        // input that always holds one of its words has no info (#5630).
        // `extended_whole`: an extend of an angle made by points or lines has
        // its source's measure (#5659).
        // `chosen_type`: an intersection reads a line a conditional shows
        // at times (`$cc.n`) by the type its cases share (#5460).
        // `referent_attr_reads_an_input`: an evaluation of a function whose
        // `numInputs` a reader decides is an info at load (#5383).
        // `matrix_input_fixed_bound` and `ref_matrix_input_fixed_bound`: a
        // matrix input bound to a vector or a matrix keeps their size, and
        // an action on it is an error at load (#5249).
        // `warn_beside_list_items`: what a division shown as a list draws
        // not, beside its items, is a warning at it (section.as-list, #5558).
        // `ref_prop_of`: a `<text>` reads a label's value, or what an
        // object's `label` holds, as text, and `is_copy`, which a copy of
        // a label doesn't (#5790).
        // `entry_component_type`: a callAction's target that is an entry of
        // a list of maths is the math there (#4695).
        // `gathered_item_refs`: a sort's operands, what a collect written
        // in it gathers (#5528).
        // `ref_mark`: a boolean as a selection's count is an error at the
        // reference (#5426).
        // `sole_marked_text`: a label's one text in inline markup is written
        // there (#5791).
        // `word_of_text` and `word_of_boolean`: a math's setting read from a
        // reference and an answer's or a condition's `simplifyOnCompare`
        // are read by one rule (ATTRIBUTES-1.4, #5713).
        // `linked_list` and `copied_max_number`: a list written whole in a
        // container made with `extend` or `copy` is its source's list, or a
        // copy of it, and shows as its source's settings say (#5602).
        // `names_a_conditional_without_else`: a function whose content is one
        // is the function 0 while it shows nothing (#5205).
        // `nodes_math`: an attribute's own nodes read as math, where the
        // element's children are something else (#5927).
        // `written_up_to_it`: a `<controlVectors>` with no `pointNumber`
        // is for the point after the one before it (#5266).
        // `texts_a_reader_gives` and `content_values_read_an_input`: what a
        // tally counts or a search looks through is an info at load where a
        // reader could leave it in no category or out of order (#4179,
        // #4180).
        // `through_groups_of_one`: a `<text>` of a group of one reads the
        // conditional or the pick it holds (LISTS-2.4, #5350).
        // `function_of_a_case` and `case_variables`: a function of a conditional is the function
        // its case holds (#5205).
        // `or_default`: an attribute a conditional gives is read as not
        // written while that shows nothing (#5716).
        // `word_shown`: an attribute of words that names a conditional reads
        // the word its case shows (#5713).
        // `or_with_no_case`: a `<text>` of a conditional that shows no case
        // is empty, not a blank (VALUES-1.7).
        // `placed_lines` and `placed_entries`: a matrix's rows and columns
        // are placed through a group, a select or a conditional (#5381).
        // `values_written_in`, and `place_written`: what a chart
        // says of the values it does not draw, at each (#5581, #5585).
        // `flag_param`: a selection's `withReplacement` or `coprime` is a
        // constant or another selection's pick (#5347).
        // `info_listing`: the variables a derivative leaves out, where a
        // reader names them (#4859).
        // `child_subject` and `warn_at_child_about`: a curve's label that
        // PreFigure leaves out is a warning at the `<label>`, named by the
        // curve (#5666).
        // `keeps_a_value_s_place`: a graph keeps where its values are
        // drawn only when a reference makes one in it (#2934).
        // `warn_content_needed`: a tag given less than it needs (#5461).
        // `ref_plain_math`: a `<math>` in a function's formula (#4843).
        // `called_by_an_action`: a component an action calls can change though
        // no graph draws it (#5341).
        // `half_expression`: an operand that is half an expression keeps its
        // blank, with a warning at it (#5724); `warn_of_half_expression`: so
        // is an entry of a list or a sort (#4704). `letters_of_domain`: a
        // piece's domain with a letter for an end, which the cases show as
        // written (#5272). `text_of_group`: a reference to a group of text
        // alone is that text (#5646).
        // `holds_no_subset` and `subset_may_be_none`: a `<subsetOfReals>`
        // whose content is no subset has a warning, or an info where a
        // reader could make it so (#5543).
        // `variable_from_curve`: a function with a name written in a curve is
        // in the curve's `variable` (#5263).
        // `names_unnumbered_row`: a ref to a row that is never numbered shows
        // `???`, with a warning (ref.text).
        // `member_prop`: a point's program reads a setting of a constraint a
        // reference names from its prop, which a change writes (#5625).
        // `target_writes_number`: a point on a curve is held to the
        // `parMin` and `parMax` written on it or its source (#5302).
        // `blank_label`: a label is no operand, argument or coordinate
        // (#4976).
        // `case_text`: the text made in each option of a `<select>`, which the
        // text of the `<p>` or `<choice>` holding it reads.
        // `sole_value_child`: a spreadsheet's cell of one value changes it
        // when typed into (spreadsheet.reader-edits).
        // `target_tokens`: what a function or curve a reference names is
        // written as is read where it is written (NAMES-1.6).
        // `is_number_entry`: an entry of a list of numbers takes no blank an
        // action writes (ACTIONS-1.3, #5669).
        //
        // Until 2026-12-31 this was the exact count, and the notes above say
        // why each method was added. By the maintainer's decision of that day
        // it is a limit, 20 above the 428 methods of then, so that adding one
        // doesn't change this line, which most streams did. Write no more
        // notes here: a method's own comment says what it is for. A
        // helper of one tag that needs nothing private of `PlanCtx` is a
        // function in that tag's file instead. Don't raise the limit: raising
        // it is the maintainer's decision, which the tip-health stream asks
        // for. On 2027-01-01 the maintainer set it to 500, counting `ctx.rs`
        // and the files of `ctx/` together: a method moved there counts too.
        const PLAN_CTX_METHODS: usize = 500;
        let plan = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/compile/stages/plan");
        let mut paths = vec![plan.join("ctx.rs"), plan.join("ctx")];
        let mut n = 0;
        while let Some(path) = paths.pop() {
            if path.is_dir() {
                let entries = std::fs::read_dir(path).unwrap();
                paths.extend(entries.map(|e| e.unwrap().path()));
                continue;
            }
            n += std::fs::read_to_string(path)
                .unwrap()
                .lines()
                .filter(|l| l.starts_with(concat!("    pub(crate) ", "fn ")))
                .count();
        }
        assert!(
            n <= PLAN_CTX_METHODS,
            "`PlanCtx` has {n} methods for planners, over the limit of {PLAN_CTX_METHODS}. \
             The limit keeps what planners share from growing unseen. A helper of one \
             tag that needs nothing private of `PlanCtx` is a function in that tag's \
             file; a method is for what several tags use, or what must read the \
             document. First look for a method that already does this. Don't raise the \
             limit: ask the tip-health stream (T)."
        );
    }

    /// The lines of `text` that name a [`ComponentType`] variant
    /// (`ComponentType::Graph`) or read a prop's position (`case::ACTIVE`,
    /// `prop::case::ACTIVE`, or `ACTIVE` after `use case::{ACTIVE}`),
    /// where `modules` are `prop`'s modules.
    fn naming_type_lines<'t>(text: &'t str, modules: &[String]) -> Vec<(usize, &'t str)> {
        let variants: Vec<String> = ComponentType::ALL
            .iter()
            .map(|ty| format!("{ty:?}"))
            .collect();
        let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let constant = |name: &str| {
            name.starts_with(|c: char| c.is_ascii_uppercase())
                && name
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        };
        // Each `path::rest` on the line: the identifier before the `::`,
        // what precedes it, and what follows it.
        let paths = |line: &'t str| {
            line.match_indices("::").map(move |(at, _)| {
                let before = &line[..at];
                let start = before.rfind(|c| !ident(c)).map_or(0, |i| i + 1);
                (&before[..start], &before[start..], &line[at + 2..])
            })
        };
        // `prop`'s module `path`, as `prop::case` or `case` alone; not the
        // `document` of `crate::document`.
        let is_module = |prefix: &str, path: &str| {
            modules.iter().any(|m| m == path)
                && (prefix.ends_with("prop::") || !prefix.ends_with("::"))
        };
        // The constants imported by name, `use section::{CREDIT, NUMBER};`.
        let imported: Vec<&str> = text
            .split(';')
            .filter(|u| u.trim_start().starts_with("use "))
            .flat_map(|u| {
                paths(u)
                    .filter(|(prefix, path, _)| is_module(prefix, path))
                    .collect::<Vec<_>>()
            })
            .flat_map(|(_, _, rest)| rest.split(|c| !ident(c)))
            .filter(|name| constant(name))
            .collect();
        let names_one = |line: &'t str| {
            paths(line).any(|(prefix, path, after)| {
                let name = &after[..after.find(|c| !ident(c)).unwrap_or(after.len())];
                (path == "ComponentType" && variants.iter().any(|v| v == name))
                    || (is_module(prefix, path) && constant(name))
            }) || line
                .split(|c| !ident(c))
                .any(|word| imported.contains(&word))
        };
        text.lines()
            .enumerate()
            .filter(|(_, l)| names_one(l))
            .map(|(i, l)| (i + 1, l))
            .collect()
    }

    /// No file outside `components/` names a type or reads a prop's
    /// position (ADR 0038): what the core needs of a type it reads from the
    /// type's definition, a role, a declaration or a machinery.
    /// What a reader works says so (`worked`, ADR 0122): an input, one a
    /// type makes, a button and an answer have `disabled`.
    #[test]
    fn an_input_a_button_and_an_answer_have_disabled() {
        for t in ComponentType::ALL {
            let works =
                t.is_input() || t.is_inner_input() || t.is_button() || t.takes_submissions();
            if works {
                assert!(t.reader_works(), "<{}> is worked: flags: [worked]", t.tag());
                assert!(
                    t.hold_prop(super::DISABLED).is_some(),
                    "<{}> has disabled",
                    t.tag()
                );
            }
        }
    }

    #[test]
    fn the_core_names_no_type() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let components = src.join("components");
        // `prop`'s modules: the names in its `pub use super::...::{..}`.
        let prop = std::fs::read_to_string(components.join("prop.rs")).unwrap();
        let modules: Vec<String> = prop
            .split("pub use ")
            .skip(1)
            .filter_map(|u| {
                let u = &u[..u.find(';')?];
                Some(&u[u.find('{')? + 1..u.find('}')?])
            })
            .flat_map(|names| names.split(','))
            .map(|m| m.trim().to_string())
            .filter(|m| !m.is_empty())
            .collect();
        assert!(
            modules.iter().any(|m| m == "case"),
            "prop's modules: {modules:?}"
        );

        let mut files = Vec::new();
        sources(&src, &mut files);
        files.retain(|p| !p.starts_with(&components));
        files.sort();
        let found: Vec<String> = files
            .iter()
            .flat_map(|p| {
                let text = std::fs::read_to_string(p).unwrap();
                let file = p.strip_prefix(&src).unwrap().display().to_string();
                naming_type_lines(&text, &modules)
                    .into_iter()
                    .map(|(i, l)| format!("{file}:{i}: {}", l.trim()))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(
            found.is_empty(),
            "the core names a type; say it in the type's definition instead (ADR 0038):\n{}",
            found.join("\n")
        );
    }

    /// Types a spec is still to be written for: the list only shrinks.
    const WITHOUT_SPEC: &[super::ComponentType] = {
        use super::ComponentType::*;
        &[
            // Read at load into a scope's style table, which
            // `document/styles.test.rs` specifies (ADR 0084).
            StyleDefinition,
            StylePalette,
            StyleDefinitions,
        ]
    };

    /// Every type an author writes has a spec beside its definition,
    /// `<family>/<file>.spec.rs` (or, for a row of a `tags { .. }` table,
    /// named after its tag: `operators/sign.spec.rs`), included by the
    /// file that defines it, exactly when it is not in `WITHOUT_SPEC`. A spec nothing includes
    /// would never run, so it counts as missing.
    #[test]
    fn every_component_has_a_spec() {
        let components = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components");
        let mut missing = Vec::new();
        let mut listed_with_spec = Vec::new();
        for &(component_type, defined_in, tag) in super::DEFINED_IN {
            // Specified with what owns it, or never written.
            if component_type.def().flags.internal || component_type.def().flags.owned {
                continue;
            }
            // `geometry::circle::DEFINITION` is `geometry/circle.rs`, its
            // spec `geometry/circle.spec.rs`. A type in an inline module is
            // defined by the file of the nearest module that has one
            // (`inputs::slider` by `inputs/mod.rs`, `containers::markup::inline`
            // by `containers/markup.rs`), and its spec sits beside that file,
            // named after the file, an inline module on the way, or the row's
            // tag (`operators/sign.spec.rs`).
            let (module, _) = defined_in.rsplit_once("::").unwrap();
            let segments: Vec<&str> = module.split("::").collect();
            let (defining, depth) = (1..=segments.len())
                .rev()
                .find_map(|n| {
                    let stem = segments[..n].join("/");
                    [format!("{stem}.rs"), format!("{stem}/mod.rs")]
                        .into_iter()
                        .map(|f| components.join(f))
                        .find(|f| f.is_file())
                        .map(|f| (f, n))
                })
                .unwrap_or_else(|| panic!("no file defines {defined_in}"));
            let dir = defining.parent().unwrap().to_path_buf();
            let snake: String = tag
                .chars()
                .flat_map(|c| {
                    let lower = c.to_ascii_lowercase();
                    (c.is_ascii_uppercase().then_some('_').into_iter()).chain([lower])
                })
                .collect();
            let mut names: Vec<&str> = segments[depth.saturating_sub(1)..].to_vec();
            names.push(&snake);
            let source = std::fs::read_to_string(&defining).unwrap_or_default();
            let has_spec = names.iter().any(|name| {
                !name.is_empty()
                    && dir.join(format!("{name}.spec.rs")).is_file()
                    && source.contains(&format!("#[path = \"{name}.spec.rs\"]"))
            });
            let spec_file = format!("{}/{}.spec.rs", segments[..depth].join("/"), names[0]);
            let listed = WITHOUT_SPEC.contains(&component_type);
            if !has_spec && !listed {
                missing.push(format!(
                    "{component_type:?} (src/components/{spec_file}, included by {})",
                    defining.strip_prefix(&components).unwrap().display()
                ));
            }
            if has_spec && listed {
                listed_with_spec.push(format!("{component_type:?}"));
            }
        }
        assert!(
            missing.is_empty() && listed_with_spec.is_empty(),
            "without a spec: {missing:?}\nin WITHOUT_SPEC but with a spec (take them off): {listed_with_spec:?}"
        );
    }
}
