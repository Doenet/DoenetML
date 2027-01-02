//! The declaration vocabulary: a component type's row ([`ComponentDef`]),
//! and how it declares its props ([`PropDef`], [`PropFrom`]), attributes
//! ([`AttrDecl`]), children ([`ChildrenDecl`]), list, flags and where it
//! renders. `component!` writes these; the compile and the build read them.

use super::*;
use crate::program::OpSpec;

/// The children a type uses only one of unless it says otherwise
/// (REFERENCES-1.7): what describes it.
pub const DESCRIBING: &[ComponentType] = &[
    ComponentType::Label,
    ComponentType::Title,
    ComponentType::ShortDescription,
    ComponentType::Caption,
];

/// What the core knows about a type apart from how it is planned and
/// expanded: one row per type in `COMPONENT_DEFS`, indexed by discriminant.
pub struct ComponentDef {
    /// The tag the type shows as, then other tags that make it.
    pub tags: &'static [&'static str],
    /// The single-cell props, in table order.
    pub props: &'static [&'static PropDef],
    /// The prop a bare `$name` reference resolves to.
    pub default_prop: Option<&'static str>,
    /// Props made of several single-cell props, read together: a point's
    /// `coords` is `x` and `y`.
    pub combined_props: &'static [(&'static str, &'static [&'static str])],
    /// The type's one list prop of points, if it has one.
    pub list: Option<ListProp>,
    /// The current core's spellings of a few props, accepted in references
    /// so its documents resolve unchanged.
    pub alternate_names: &'static [(&'static str, &'static str)],
    /// What the type is apart from its props.
    pub flags: Flags,
    /// Where a component of the type is drawn.
    pub renders: Renders,
    /// The type a bare reference to a component of this type reads as: `$mi` of
    /// a `<mathInput>` is a `<math>` holding what the reader entered, not a
    /// second input. `None` for a type a bare reference copies.
    pub reads_as: Option<ComponentType>,
    /// How an element of the type is planned.
    pub(crate) planner: crate::compile::api::Planner,
    /// The attributes the type's planner reads, each with its kind.
    pub attributes: &'static [AttrDecl],
    /// How the type reads its children.
    pub children: ChildrenDecl,
    /// The machinery several types share that plans an element of the type, in
    /// place of a planner of its own.
    pub machinery: Option<Machinery>,
    /// What owns an `owned` type, for the refusal of a free one.
    pub owner: Option<ComponentType>,
    /// An element of the type carrying this attribute is one of that type
    /// instead: a `<matrixInput bindValueTo>` is a bound one.
    pub rewrite: Option<(&'static str, ComponentType)>,
    /// The type an element of the type is when its count follows a value
    /// (ADR 0041, decision 2): a structural sequence.
    pub structural: Option<Structural>,
    /// The type an element of the type is when its content is one
    /// reference to a math value, settled once names resolve (ADR 0063):
    /// a list whose count follows that value.
    pub over_value: Option<ComponentType>,
    /// The type an element of the type is when its points attribute
    /// (`vertices`) names a structural sequence of points, one per
    /// iteration of a repeat-like element, settled once names resolve
    /// (ADR 0075): a polyline whose count follows the repeat's.
    pub over_iterations: Option<ComponentType>,
    /// The names a repeat-like type's iterations' items go by, as a
    /// list's points do (ADR 0091): `$rp.vertices` is `$rp`,
    /// `$rp.vertices[2]` and `$rp.vertex2` are `$rp[2]`.
    pub items_named: Option<ItemsNamed>,
    /// What a child element of a tag is under an element of the type, in
    /// place of what the tag alone makes it (ADR 0055): a `<matrix>`'s
    /// `<row>` is a `<matrixRow>`.
    pub child_types: &'static [(&'static str, ComponentType)],
    /// What outlining settles of an element of the type from its own
    /// source, for a reference to it to read: its type, or what it
    /// collects.
    pub(crate) settle: Option<Settle>,
    /// What `extend="$x.prop"` makes of the value for an element of the
    /// type; `None` for a type that cannot extend a prop.
    pub(crate) extend_value: Option<ExtendValue>,
    /// The type's actions, each a function over the built document that
    /// returns requests (ADR 0040).
    pub actions: &'static [ActionDecl],
    /// What presses a component of the type besides a student (ADR 0042).
    pub triggers: Option<Triggers>,
    /// How a numbered component's full number and title read.
    pub numbered: Option<Numbered>,
    /// The document-wide counter a component of the type takes its number
    /// from ("Figure 2", a footnote's marker), read when asked (ADR 0044).
    pub counted: Option<Counted>,
    /// What the type is to the sequences that number the divisions and
    /// the list items, when it is neither numbered nor structure (ADR
    /// 0054).
    pub numbering: Option<Numbering>,
    /// The inputs a component of the type owns, made for it in this order
    /// as its first children and wired by its planner (ADR 0045).
    pub inner: &'static [InnerInput],
    /// The component a repeat-like type makes per iteration, and how it is
    /// wired (ADR 0040, decision 3).
    pub item: Option<ItemDecl>,
    /// How many entries a static sequence whose planner makes its entries
    /// has (a `<sequence>`'s, a sampler's), counted from its record alone
    /// (ADR 0041, decision 2), so a reference to it among a list's
    /// children contributes its entries; None for a record it cannot
    /// count.
    pub(crate) static_count: Option<fn(&crate::compile::api::Record) -> Option<usize>>,
    /// An element whose written attributes can't work together, which it
    /// refuses before it is planned, boxed (DIAGNOSTICS-1.2): a
    /// `<clampNumber>` whose bounds, as the DoenetML shows them, are the
    /// wrong way round. Given the document and the element's node; None
    /// where it can be made.
    pub(crate) refuses:
        Option<fn(&crate::dast::Dast, crate::dast::NodeId) -> Option<crate::error::Error>>,
    /// How many entries a static sequence counted from an attribute has
    /// (a `<tally>`'s, one per category; a `<binCounts>`'s, one per bin;
    /// ADR 0078): the pieces of its record it counts, each reference to a
    /// static sequence among them its entries, and its count from theirs.
    pub(crate) counted_entries: Option<CountedEntries>,
    /// When a component of the type next wants to hear the host's time,
    /// in ms (ADR 0120, Decision 1): missing for never, `-inf` for at once.
    /// `Some` for a type the host's clock drives, whose `animateTo` takes
    /// the time.
    pub(crate) clock: Option<fn(&crate::document::Document, crate::index::CompIdx) -> f64>,
    /// What an answer's response is, for what reads an answer's responses
    /// (not for its submit, which is an action).
    pub submit: Option<Submit>,
    /// The roles the type plays for the core: what it makes when it needs a
    /// root, a refused element's box, an iteration's index, ... Each role is
    /// claimed by exactly one type.
    pub roles: &'static [Role],
    /// How the type is structure rather than content: looked through, a
    /// gate, or a repeat. `None` for a type whose children are its own.
    pub structure_kind: Option<StructureKind>,
    /// A gate the type sets on each of its children by its place (ADR
    /// 0062): a `<cascade>`'s steps.
    pub gate: Option<StepGate>,
    /// What an answer's response reads of an input of this type, and what
    /// kind of value it is; `Some` marks the type as an answer's input.
    pub response: Option<ResponseKind>,
    /// How a component of the type shows in text; `None` for its
    /// children's text.
    pub text: Option<TextKind>,
    /// What a component of the type changes about where its descendants
    /// are: inside a graph, or in a sticky group.
    pub encloses: Option<Encloses>,
    /// What an author must give an element of the type for accessibility,
    /// which the lint asks for.
    pub needs: Option<Needs>,
    /// The part it plays in where a list item's number lines up (ADR
    /// 0084).
    pub list_item: Option<ListItemRole>,
    /// What the type is to scoring: skipped, a scored item, or an
    /// aggregate of the items inside it. `None` for a container scoring
    /// looks through.
    pub scored: Option<Scored>,
    /// How a point is constrained to a component of the type: a type without
    /// one is no constraint target.
    pub constrain_target: Option<ConstrainTarget>,
    /// What an element of the type is as a constraint target where its
    /// record decides other than [`Self::constrain_target`] says: a
    /// `<function>` returning a pair is a parametric curve (#5258).
    pub refine_target: Option<ByElementTarget>,
    /// What a reader's drag of the type's props holds and where it writes
    /// (ADR 0125): read by the core API, which takes a drag as requests
    /// on the props dragged.
    pub drag: DragDecl,
    /// The types of child it uses only one of (REFERENCES-1.7): of several
    /// written, the last is used and the earlier ones are superseded
    /// ([`ComponentType::superseded`]). By default its `<label>`,
    /// `<title>`, `<shortDescription>` and `<caption>` ([`DESCRIBING`]);
    /// a type declares its own with `read_once { .. }`, as the JS core's
    /// `childGroupsReadOnce`.
    pub read_once: &'static [ComponentType],
    /// The parameters the type's planner introduces that no attribute gives:
    /// named given leaves a copy shares.
    pub params: &'static [&'static str],
    /// Attributes of this type a renderer reads and the core does not.
    pub presentation: &'static [&'static str],
    /// The attributes that give the element's value besides its content
    /// (a point's `coords`, `xs`, `x` and `y`): what a `<module>`'s
    /// attribute, which gives the content, replaces, so that the value
    /// supplied is the whole value (PLACEMENT-1.3, ADR 0117).
    pub value_attributes: &'static [&'static str],
    /// The argument its `tags { .. }` table's row hands the planner the
    /// types of the table share ([`ComponentType::planner_argument`]).
    /// `None` for a type of a block without one.
    pub(crate) planner_argument: Option<&'static PlannerArgument>,
    /// How a member of a sticky group attracts and snaps: its shape, and
    /// where its points are.
    pub sticky: Option<(crate::tick::snap::Shape, StickyPoints)>,
}

/// What a [`VariantDecl::Arranged`] type arranges: its items, the groups
/// they may sit in (at the top only), and the attribute that turns the
/// shuffle off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arrangement {
    /// The type of the items drawn in order: a card, a block.
    pub item: super::ComponentType,
    /// The type an item may sit in: a pile, an `<anyOrder>`.
    pub group: super::ComponentType,
    /// The attribute that, false, shows the items in the order written,
    /// if there is one.
    pub shuffle_attr: Option<&'static str>,
    /// The attribute and its value that keep the first item first, if
    /// any: a pretzel's `mode="circuit"`.
    pub fixed_first: Option<(&'static str, &'static str)>,
    /// The type of a second set of items drawn in an order of their own:
    /// a matching's responses, beside its premises.
    pub second: Option<super::ComponentType>,
}

/// What a type is to the document's variants (ADR 0085), as the current
/// core's `createsVariants` types count their unique variants
/// (`compile/variants.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariantDecl {
    /// The root: its variants are its control's, or its one controlled
    /// section's.
    Document,
    /// A sectioning component: variants of its own with a
    /// `<variantControl>` child, else those of the components under it.
    Section,
    /// `<variantControl>`: the variants of what it sits in, read when
    /// compiled.
    Control,
    /// A load-time choice of options.
    Select,
    /// A selection from a sequence.
    Sequence,
    /// A selection of primes (`<selectPrimeNumbers>`): counted as one from
    /// a sequence of the primes in its range, less its excludes.
    Primes,
    /// An order drawn of its children, one component each.
    Shuffle,
    /// A choice input, the order of its choices drawn with `shuffleOrder`.
    ChoiceInput,
    /// An order of its items drawn at load, one per variant unless its
    /// shuffle attribute is false: a `<cardSort>`'s cards, a `<parsons>`'s
    /// blocks, each also inside a pile or an `<anyOrder>` (`cardSort.order`,
    /// `parsons.order`).
    Arranged(Arrangement),
    /// A choice of a choice input: counted by it, no variant component.
    Choice,
    /// The variants of the components under it, combined.
    Product,
    /// Stamped in scopes of its own (a repeat, a conditional content's
    /// cases): one variant when nothing under it has more, else not
    /// counted.
    Repeat,
    /// A sampler: one variant, which `variantDeterminesSeed` makes
    /// uncountable; without it, it draws from the load's own seed.
    Sampler,
    /// Draws no variant count names (`<selectRandomNumbers>`): the
    /// document's variants are not counted.
    /// Which of its parameters would stop a count all the same, said in an
    /// info (CHOICES-2.10).
    Uncounted(UncountedStops),
}

/// Which parameters of an uncounted selection stop the count of unique
/// variants (CHOICES-2.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UncountedStops {
    /// A reference in `numToSelect`, with a discrete `type`, whose values
    /// may repeat (`<selectRandomNumbers>`).
    DiscreteNumToSelect,
}

/// A planner argument, of whatever type the planner takes
/// ([`ComponentDef::planner_argument`]).
pub(crate) type PlannerArgument = dyn std::any::Any + Send + Sync;

/// What an attribute a planner reads holds: how it is parsed, and the type of
/// its field in the type's `Attrs`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AttrKind {
    /// A number, a reference or math (`radius="2"`, `x="$n"`,
    /// `slope="2 $m"`): a source.
    Scalar,
    /// A literal number or one reference, as a table prop's attribute is read:
    /// a source, or an error for math.
    Value,
    /// A point: one reference, or a tuple `(a, b)`.
    Point,
    /// A list of points, at most `max` when given.
    Points {
        /// The most points the list may hold.
        max: Option<usize>,
        /// Points in the plane: one of three coordinates loses its third,
        /// with a warning at the attribute (a rectangle's corners, #2989).
        planar: bool,
        /// Points in space: one of three coordinates keeps its third, and
        /// one of two beside it is given a third of 0, with a warning at
        /// the attribute (ADR 0137, #4072).
        spatial: bool,
        /// A collect whose count follows the build is given whole, one
        /// reference, which the planner reads live (a best-fit line's
        /// data, #3847); else such a collect is refused.
        live: bool,
        /// How many points the type reads, the rest unused (a line's two):
        /// a list whose length a value gives (`through="$P $f.maxima"`),
        /// written last, gives its first entries, a blank past its end.
        first: Option<usize>,
    },
    /// A list of scalars, each a number or one reference, separated by
    /// spaces as DoenetML writes a list (`exclude="$a 7 $b"`): a source
    /// each.
    Scalars,
    /// A list of values written as a list's children are (ADR 0041):
    /// pieces of text split at the spaces outside any bracket pair, and
    /// each reference a piece (`exclude="$every3 9"`), for the planner to
    /// read through `PlanCtx::list_entries`, which splices a reference to
    /// a static sequence into its entries.
    Entries,
    /// An on/off attribute that may be bound (`hide="$h"`): a 0/1 source,
    /// `default` without one.
    Flag {
        /// The value when the attribute is absent.
        default: bool,
    },
    /// A literal on/off attribute: present and empty or `true`.
    Bool {
        /// The value when the attribute is absent.
        default: bool,
    },
    /// A literal number, `default` when absent; text that is no number is
    /// `default` too, with an error at the attribute (`doenet-i0051`).
    Number {
        /// The value when the attribute is absent or not a number.
        default: f64,
    },
    /// A literal number, `default` when absent; a reference or text that is no
    /// number is an error when the planner reads it.
    Literal {
        /// The value when the attribute is absent.
        default: f64,
    },
    /// How many at most (a list's `maxNumber`): a literal number, as
    /// [`AttrKind::Literal`], infinity when absent; or a value, followed
    /// as the document runs ([`Limit`]).
    Limit,
    /// A literal on/off attribute that may also take a value: present and
    /// not `false` or `none` (`simplify`, `simplify="full"`).
    On,
    /// An [`On`](AttrKind::On) of an element whose value is math (`expand`),
    /// or a boolean: false to its planner, and then done to what it planned
    /// while the boolean is true.
    OnOrRef,
    /// Whether the attribute is written at all, whatever it holds: one a
    /// type refuses.
    Written,
    /// A literal on/off attribute that decides the wiring: present and
    /// empty or `true`, read as written; one holding a reference is no
    /// literal, which the planner refuses.
    LiteralFlag,
    /// A value as children are one: a literal, one reference, or math text (a
    /// `<mathInput>`'s `prefill`).
    Content,
    /// Literal text, none when it holds a reference.
    Text,
    /// Literal text as written, or one reference, read as the document
    /// runs (a math's `simplify`, ATTRIBUTES-1.2, #3010): [`OrRef`].
    TextOrRef,
    /// Literal text among `choices`, trimmed and lower-cased; text that
    /// is none of them is none, as if the attribute were not written, with
    /// an error at the attribute (`cells-bad-keyword`). None when absent.
    Choice(&'static [&'static str]),
    /// A [`Choice`](AttrKind::Choice) as written, or one reference, read
    /// as the document runs (a graph's `size`, ATTRIBUTES-1.2,
    /// CORE-REQUESTS row 142): [`OrRef`].
    ChoiceOrRef(&'static [&'static str]),
    /// A length as the current core's `<componentSize>` reads it, a number
    /// and a unit, `100`, `100px`, `1in`, `50%` ([`Length`]), or one
    /// reference (a graph's `width`): [`OrRef`]. Text that is no length is
    /// none, with an error at the attribute (`cells-bad-size`); a reference
    /// with text beside it (`width="$w%"`) is none, for the planner to read
    /// (`media::layout_following`).
    LengthOrRef,
    /// A [`Flag`](AttrKind::Flag) that also takes words (`true` and
    /// `false` among them, the first two): a word written, in any case;
    /// one reference to a text, which the planner reads as words as the
    /// document runs; or a flag as [`Flag`](AttrKind::Flag) is one (a
    /// graph's `displayXAxis`): [`WordFlag`]. None when absent.
    FlagOrWords(&'static [&'static str]),
    /// Math text, kept as the nodes it is written in for the planner to
    /// parse as it needs (a line's equation).
    Math,
    /// One reference and nothing else.
    Ref,
    /// One reference to a component, not a prop (`target="$ans"`): the
    /// component an action of the type acts on (ADR 0040). The compile
    /// records it on the element's plan and the build resolves it.
    Component,
    /// Literal text, or one reference to a component, not a prop (a
    /// `<ref>`'s `to="https://doenet.org"` or `to="$sec"`): the text, or
    /// the reference.
    Link,
    /// References to components, separated by spaces, whose `event`
    /// presses the element (`triggerWith="$a $b"`, ADR 0042). The compile
    /// records them on the element's plan and the build resolves them.
    After(Event),
}

/// What an [`AttrKind::FlagOrWords`] attribute gives.
#[derive(Debug, Clone)]
pub(crate) enum WordFlag {
    /// A word written, other than `true` and `false`, as declared.
    Word(&'static str),
    /// One reference to a text, read as words as the document runs.
    Text(crate::compile::ir::RefId),
    /// What a word says, held as a number by the component whose
    /// attribute it is (the portion of an axis drawn).
    Held(crate::compile::ir::Source),
    /// A flag: `true` or `false` written, or a boolean.
    Flag(crate::compile::ir::Source),
}

/// What an [`AttrKind::Limit`] attribute gives.
#[derive(Debug, Clone)]
pub(crate) enum Limit {
    /// The number written, infinity when absent.
    Written(f64),
    /// A value followed as the document runs: no limit while it is no
    /// number.
    Live(crate::compile::ir::Source),
}

impl From<f64> for Limit {
    fn from(most: f64) -> Self {
        Limit::Written(most)
    }
}

/// An attribute that is a literal or one reference
/// ([`AttrKind::ChoiceOrRef`], [`AttrKind::LengthOrRef`]): the literal
/// read as its kind reads it, or the reference, for the planner to read
/// as the document runs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum OrRef<T> {
    /// The literal, read as its kind reads it.
    Literal(T),
    /// The one reference written.
    Ref(crate::compile::ir::RefId),
}

/// The font size a page starts with, in pixels: what an `em` is where the
/// core needs a number of pixels (the preset nearest a graph's width).
const FONT_SIZE: f64 = 16.0;

/// A length written as the current core's `<componentSize>` reads it
/// ([`AttrKind::LengthOrRef`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Length {
    /// Its size: in pixels when `absolute`, else a percentage.
    pub size: f64,
    /// Whether it is in pixels (`100`, `100px`, `1in`, `12pt`) rather
    /// than a percentage (`50%`).
    pub absolute: bool,
}

impl Length {
    /// The length `text` is, as every size is read
    /// ([`crate::program::text_ops::read_size`]), an `em` as the font size
    /// a page starts with (#4020); none for one that can't be, a negative
    /// one or one in no known unit (#5092).
    pub fn parse(text: &str) -> Option<Length> {
        let (size, unit) = crate::program::text_ops::read_size(text)?;
        Some(Length {
            size: if unit == "em" { FONT_SIZE * size } else { size },
            absolute: unit != "%",
        })
    }
}

/// One attribute a type's planner reads.
#[derive(Debug, Clone, Copy)]
pub struct AttrDecl {
    /// The attribute's name, as written.
    pub name: &'static str,
    /// How it is parsed.
    pub kind: AttrKind,
}

impl AttrDecl {
    /// Whether what it names in the cases of a conditional is each case's,
    /// of which the one shown acts, not a stand-in for them: what its
    /// element waits on (`triggerWith="$a"`, #3163) or acts on
    /// (`target="$a"`, #3840), and where a link leads (`to="$cc.b"`, #5973).
    pub(crate) fn links_each_case(&self) -> bool {
        matches!(self.kind, AttrKind::After(_) | AttrKind::Component)
            || self.kind == AttrKind::Link && self.name == "to"
    }
}

/// How a type reads its children: what they are parsed into before the planner
/// runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChildrenKind {
    /// Read by nothing and built as nothing: only presentation (a `<label>`) is
    /// built, for a renderer. A shape's.
    None,
    /// Math text: the text and references, kept as the nodes they are
    /// written in for the planner to parse as it needs (a `<math>`'s, a
    /// `<function>`'s, a `<point>`'s `(a, b)`).
    Math,
    /// A value: a blank, a literal, one reference, or math text (a
    /// `<number>`'s, a `<text>`'s, an input's initial state), the one
    /// reference planned.
    Value,
    /// Entries of a list (ADR 0041): text split into pieces at the spaces
    /// outside any bracket pair, and each reference one entry, in order
    /// (a `<numberList>`'s, a `<textList>`'s).
    List,
    /// Content a renderer shows: every child is built as a component, and
    /// nothing reads them as a value. What a type that declares nothing
    /// has.
    Rendered,
}

/// Whether a function's graph is drawn flipped, `x = f(y)` (ADR 0092).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flipped {
    /// It isn't: `y = f(x)`.
    No,
    /// It is.
    Yes,
    /// As the target's `flipFunction` says as the document runs, one given
    /// by a reference (#3010).
    AsSaid,
}

/// How a `<constrainTo>` naming a component of a type constrains its point.
#[derive(Debug, Clone, Copy)]
pub enum ConstrainTarget {
    /// The point's coordinates are the point of the target nearest what
    /// it was asked, the target a `shape` given by its props `props`, in
    /// order (`constrain_target { ports: [cx, cy, radius], shape: Circle
    /// }`, ADR 0080).
    Project {
        /// The target's props the shape reads.
        props: &'static [&'static str],
        /// The shape they give.
        shape: crate::program::Target,
    },
    /// The point's coordinates are the point of the target's edges
    /// nearest what it was asked, its vertices the points of its list
    /// prop `vertices` (`constrain_target { polygon: true }`, ADR 0080):
    /// a polygon's edges close, a polyline's do not.
    Polygon {
        /// Whether its last vertex joins its first.
        closed: bool,
        /// How many vertices it has whatever gives them (a triangle's
        /// three), or None for as many as its `vertices` holds.
        vertices: Option<usize>,
    },
    /// The point rides a graph: its `x` is what was asked, its `y` the
    /// target's prop `expr` evaluated there (`constrain_target { graph:
    /// expr }`).
    Graph {
        /// The target's prop holding the curve's expression.
        expr: &'static str,
        /// Whether the target is a function with a variable and a domain
        /// (ADR 0049), in the props [`FUNCTION_PROPS`] names (`constrain_target
        /// { function: expr }`): the point is held in the domain, and the
        /// expression evaluated in the variable. Without, it is in `x` on
        /// the whole line (a `<parabola>`).
        function: bool,
        /// Whether the graph is drawn flipped, `x = f(y)` (a `<curve
        /// flipFunction>`'s, ADR 0092): the point's `y` is what was asked
        /// and its `x` the function there. Only a function's may be.
        flipped: Flipped,
    },
    /// The point is held in a region between graphs over an interval (a
    /// `<regionBetweenCurves>`, a `<regionBetweenCurveXAxis>`), by its own
    /// wiring as a graph is ridden: the target's props
    /// `boundaryValue1`, `boundaryValue2` and its functions'
    /// (`components::geometry::region_between_curves`). Decided by
    /// element, for `flipped`.
    Region {
        /// Whether the region is between one function's graph and the
        /// x-axis, rather than two functions' graphs.
        x_axis: bool,
        /// Whether the functions are of `y`, drawn `x = f(y)`.
        flipped: bool,
    },
    /// The point is held at the point of a parametric curve nearest what it
    /// was asked (a `<curve>` of two coordinates' functions, #5258): its
    /// props `parMin`, `parMax` and its two functions' (ADR 0092).
    Parametric,
    /// The point is held at the point of a `<curve>`'s Bézier spline
    /// nearest what it was asked (#5258): its `n` through points and their
    /// control vectors, past an end where it is extrapolated.
    Spline {
        /// How many through points it has, as written.
        n: usize,
        /// The uniform spline instead of the centripetal one.
        uniform: bool,
    },
    /// Decided per element, by what its record says it is (ADR 0087): a
    /// `<curve>` that is a function's graph is ridden as the function, a
    /// parametric or Bézier one refused. The function returns the target
    /// the element is, or why it is none.
    ByElement(ByElementTarget),
}

/// What a `<constrainTo>` naming an element of a type whose target is
/// decided per element makes of it, from the reference naming it and its record
/// ([`ConstrainTarget::ByElement`]): never itself `ByElement`.
#[derive(Debug, Clone, Copy)]
pub struct ByElementTarget(
    pub(crate)  fn(
        &mut crate::compile::api::PlanCtx<'_, '_>,
        crate::compile::api::RefId,
        &crate::compile::api::Record,
    ) -> crate::error::Result<ConstrainTarget>,
);

/// The props of a function of one variable (ADR 0049) besides its
/// expression: the math cell holding its variable, and its domain's lower
/// and upper endpoints and whether each is closed, as
/// [`SymKind::EvalFunction`](crate::program::SymKind::EvalFunction) reads
/// a piece.
pub const FUNCTION_PROPS: [&str; 5] = [
    "variable",
    "domainMin",
    "domainMax",
    "domainMinClosed",
    "domainMaxClosed",
];

/// Machinery several types share, which plans an element of a type that names
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Machinery {
    /// An answer, its inputs, awards and whens.
    Answer,
    /// A choice, reactive or at load.
    Choice,
    /// What a named case tells about its condition.
    CaseCondition,
    /// A repeat over a list.
    RepeatFor,
    /// A function's iterates, built as a repeat.
    FunctionIterates,
    /// A shape whose vertices are the points of a repeat's iterations
    /// (ADR 0075): its count the repeat's, its item each point.
    OverIterations,
    /// Copies of the components under what an attribute names, of the type
    /// outlining recorded (`<collect from>`).
    Collect,
}

/// A component the core makes without a tag in the source, or recognizes
/// in a part it played: which type plays it is the definition's to say
/// (`roles: [Root]`), so the core names the role and not the type (ADR
/// 0038). Each role is claimed by exactly one type, checked when the
/// types are listed; [`Role::ty`] finds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The document's root, synthesized when the source has none; it also
    /// stands in for a `$ref` child until the reference resolves.
    Root,
    /// What a refused element is in the document: its box.
    Refused,
    /// A repeat's `indexName`: the iteration's 1-based position.
    Index,
    /// A `<repeat>`'s `valueName`, and a function iteration's hidden
    /// item: a tuple.
    Item,
    /// A point of a list given by an attribute (`<pointList from>`).
    ListPoint,
    /// What a `$ref` child naming a list prop of numbers, maths, texts or
    /// booleans shows as (`$s.values`): a value list of its entries.
    NumberValues,
    /// As [`Role::NumberValues`], of maths.
    MathValues,
    /// As [`Role::NumberValues`], of texts.
    TextValues,
    /// As [`Role::NumberValues`], of booleans.
    BooleanValues,
    /// What a `$ref` child naming a capped list prop shows as: a value
    /// list of its entries, its live length the referent's (ADR 0041
    /// decision 2). Of numbers, maths, texts and booleans.
    CappedNumberValues,
    /// A list of texts written as a whole (#4107): what it holds a text a
    /// write replaces, its items that text's.
    WrittenTexts,
    /// What a `$ref` child naming a text's `characters`, `words` or `list`
    /// shows as (#2988): its pieces, one text each, as many as the text
    /// holds, a count that rebuilds when it changes (ADR 0032).
    TextPieces,
    /// What a `$ref` child naming a `<functionIterates>`, its `iterates` or
    /// its `allIteratesWithInitial` shows as (#3645): one math each.
    Iterates,
    /// As [`Role::WrittenTexts`], of booleans.
    WrittenBooleans,
    /// As [`Role::CappedNumberValues`], of maths.
    CappedMathValues,
    /// As [`Role::CappedNumberValues`], of texts.
    CappedTextValues,
    /// As [`Role::CappedNumberValues`], of booleans.
    CappedBooleanValues,
    /// What a `$ref` child naming a list of points whole shows as
    /// (`$pg.vertices`, #3447): a point list of them.
    PointValues,
    /// As [`Role::PointValues`], where the list has a live length of its
    /// own (a cobweb's `vertices`).
    CappedPointValues,
    /// What an `<indexOf>` whose `target` is a list settles as (#3984):
    /// a number list, one position per target entry.
    IndexPositions,
    /// One built branch of a reactive choice.
    Case,
    /// What a named case tells about its condition.
    CaseCondition,
    /// An answer's record of one input's submitted value.
    Response,
    /// The input an answer makes when it names none.
    ImplicitInput,
    /// What a `$ref` child naming a prop's number shows as, and one that
    /// finds nothing: its value prop (`ExtendValue::Scalar`) aliases it.
    Value,
    /// What a `$ref` child naming a prop's text shows as.
    TextValue,
    /// What a `$ref` child naming an entry of a boolean list shows as
    /// (ADR 0041).
    BooleanValue,
    /// What a `$ref` child naming a math cell that stands for no
    /// component's expression shows as: an entry of a math list (ADR 0041).
    MathValue,
    /// An answer's award: the credit it gives when its condition holds.
    Award,
    /// An award's condition.
    When,
    /// One option of an input whose response is an index (a
    /// `<choiceInput>`'s `<choice>`).
    Choice,
    /// What a function's iterates iterate (a `<function>`), and a piece
    /// of a piecewise function.
    Function,
    /// A function of one variable made of the functions among its
    /// children, each on its own domain (a `<piecewiseFunction>`,
    /// ADR 0049): its value at `x` is its first piece's whose domain holds
    /// `x`.
    PiecewiseFunction,
    /// The input a text answer makes when it has none (ADR 0067).
    ImplicitTextInput,
    /// The input a boolean answer makes when it has none (ADR 0077).
    ImplicitBooleanInput,
    /// The input an answer makes of the `<choice>`s written in it, which
    /// it holds (ADR 0088).
    ImplicitChoiceInput,
    /// A `<list>` of objects or content (LISTS-2.5): its items are its
    /// element children, which a literal index reaches.
    ItemList,
    /// A container whose sequence is its children (a `<group>`, ADR 0041,
    /// decision 1): a `<repeat for>` over it is over its items.
    Group,
    /// The values an answer records as responses beside its inputs (a
    /// `<considerAsResponses>`, ADR 0098).
    ConsiderAsResponses,
    // parsons group
    /// One problem of a `<pretzel>`, whose place among its siblings says
    /// whether a circuit starts at it.
    PretzelProblem,
    /// A series of a chart, whose place among its siblings is the style
    /// it is drawn in after the chart's (chart.series-style).
    ChartSeries,
    // structure-pages group
    /// What a feedback code means in its section, which an award's
    /// `feedbackCodes` read when compiled (a `<feedbackDefinition>`).
    FeedbackDefinition,
    /// A group whose attributes give the content of the components its
    /// `<moduleAttributes>` holds (a `<module>`, ADR 0117).
    Module,
    /// The components that are a module's attributes (a
    /// `<moduleAttributes>`, ADR 0117).
    ModuleAttributes,
    // inputs-ode group
    /// An equation of an `<odeSystem>` (a `<rightHandSide>`, ADR 0118):
    /// the system reads each one's expression.
    RightHandSide,
    /// A reactive choice: what the core makes to show one copy of what an
    /// index a value gives names, among several (#3811).
    Conditional,
}

impl Role {
    /// Every role, in declaration order.
    pub const ALL: &[Role] = &[
        Role::Root,
        Role::Refused,
        Role::Index,
        Role::Item,
        Role::ListPoint,
        Role::NumberValues,
        Role::MathValues,
        Role::TextValues,
        Role::BooleanValues,
        Role::CappedNumberValues,
        Role::WrittenTexts,
        Role::TextPieces,
        Role::Iterates,
        Role::WrittenBooleans,
        Role::CappedMathValues,
        Role::CappedTextValues,
        Role::CappedBooleanValues,
        Role::PointValues,
        Role::CappedPointValues,
        Role::IndexPositions,
        Role::Case,
        Role::CaseCondition,
        Role::Response,
        Role::ImplicitInput,
        Role::Value,
        Role::TextValue,
        Role::BooleanValue,
        Role::MathValue,
        Role::Award,
        Role::When,
        Role::Choice,
        Role::Function,
        Role::PiecewiseFunction,
        Role::ImplicitTextInput,
        Role::ImplicitBooleanInput,
        Role::ImplicitChoiceInput,
        Role::ItemList,
        Role::Group,
        Role::ConsiderAsResponses,
        // parsons group
        Role::PretzelProblem,
        Role::ChartSeries,
        // structure-pages group
        Role::FeedbackDefinition,
        Role::Module,
        Role::ModuleAttributes,
        // inputs-ode group
        Role::RightHandSide,
        Role::Conditional,
    ];
}

/// How a type is structure rather than content (ADR 0038): what the core
/// looks through when it scores, numbers sections, gathers a sticky
/// group's members, reads a component's text or signs the input, so no
/// walk names the types it looks through. Each prop it names is a
/// position in the type's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureKind {
    /// Expanded in place (a group, a collect, a choice): its children are
    /// scored, numbered and gathered as its parent's. A `hide` it has hides
    /// what it holds from its text. `choice`, when given, is the prop whose
    /// value picks what it holds, which whether anything inside exists
    /// depends on (a conditional content's).
    Transparent {
        /// The prop that picks what it holds.
        choice: Option<usize>,
    },
    /// Holds its children while `active` is 1 (a reactive choice's case):
    /// looked through, with what is inside gated by `active`, and nothing
    /// inside there while it is 0.
    Gate {
        /// The 0/1 prop that says whether its children are there.
        active: usize,
    },
    /// One scope per iteration, `count` of them (a repeat, a function's
    /// iterates): looked through, what is inside numbered as each iteration
    /// adds it, and whether it exists reads every prop of the repeat.
    Repeat {
        /// The structural prop holding how many iterations it has.
        count: usize,
    },
}

/// A gate a type sets on each of its children by its place (ADR 0062), as
/// `<cascade>` declares it: `gate: Step(numCompleted, revealAll,
/// hideFutureSections) { .. }`. Its *steps* are its component children,
/// looked through the structure (groups, the active cases, a repeat's
/// iterations), but those of a `skip` type and its `message`s; the k-th
/// (from 0) is there while k is at most `completed` or `all` is 1. A step
/// that is not there is not shown and not in the text, as a child of an
/// inactive case is not, but is scored (ANSWERS-1.5); a `headed` step keeps its heading
/// while held back unless `future` is 1, and its children are what the
/// gate holds. Section numbers and the document-wide counters count every
/// step, so a number stays put as the steps are revealed. Each prop it
/// names is a position in the type's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepGate {
    /// How many leading steps are complete (an aggregate over the steps,
    /// [`AggOp::Completed`]): the step at that place, and those before
    /// it, are there.
    pub completed: usize,
    /// The 0/1 prop that makes every step there.
    pub all: usize,
    /// The 0/1 prop that hides a held-back step's heading too.
    pub future: usize,
    /// The child types that are no step (a `<title>`, a `<setup>`).
    pub skip: &'static [ComponentType],
    /// The type of the messages the gate shows, one per gap: a child of
    /// it, or of a held-back `headed` step, is shown only while chosen.
    pub message: ComponentType,
    /// The step types that keep their heading while held back.
    pub headed: &'static [ComponentType],
}

/// What an answer's response reads of an input, by the kind of value it
/// is (ADR 0038): the answer code tells its inputs apart by this, not by
/// their types. Each holds the position of the prop the response reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseKind {
    /// An expression (a `<mathInput>`'s `expr`), compared as math; an
    /// answer with no input makes such an input.
    Math(usize),
    /// A boolean (a `<booleanInput>`'s `value`).
    Boolean(usize),
    /// A string (a `<textInput>`'s `value`), read by a text answer only.
    Text(usize),
    /// The index of a choice (a `<choiceInput>`'s `selectedIndex`), whose
    /// credit the choice earns.
    Index(usize),
}

impl ResponseKind {
    /// The position of the prop the response reads.
    pub const fn prop(self) -> usize {
        match self {
            Self::Math(pi) | Self::Boolean(pi) | Self::Text(pi) | Self::Index(pi) => pi,
        }
    }
}

/// How a component shows in text, as the current core's `text` state
/// variable reads it ([`crate::Document::rendered_text`]). Each holds the
/// positions of the props it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextKind {
    /// A number, formatted.
    Number(usize),
    /// A string id's text.
    Text(usize),
    /// `true` when the value is 1, else `false`.
    Boolean(usize),
    /// The expression's text (`expr`, the first), or the number (`value`)
    /// when there is no expression.
    Math(usize, usize),
    /// What the cell holds: an expression's text for a math cell, a
    /// number otherwise (a math list's entry, ADR 0041).
    Held(usize),
    /// The children's text between two fixed strings: a `<q>`'s quotes, a
    /// `<tag>`'s angle brackets, or, with no children, a single character
    /// (`<mdash/>` is `Delimited("—", "")`).
    Delimited(&'static str, &'static str),
    /// Each child's text, trimmed, the empty ones left out, joined by a
    /// separator: an `<asList>`'s, its children separated by commas.
    Separated(&'static str),
    /// Two numbers as a pair, `(1, 2)`: a point's coordinates, an entry of
    /// a point list shown by itself (ADR 0041).
    Pair(usize, usize),
    /// A tuple, `(1, 2, 3)`: as many entries as the first prop holds, from
    /// the second on, each as its cell holds it.
    Tuple(usize, usize),
    /// A point's coordinates (#2989): as many as the first prop holds, of
    /// the next four, rounded as [`TextKind::Pair`]'s; one alone is that
    /// coordinate, `1`, and more a tuple, `(1, 2, 3)`.
    Coords(usize, usize, usize, usize, usize),
}

/// What a component changes about where its descendants are (ADR 0038):
/// the core places, snaps and saves by this, not by the type. Each holds
/// positions in the type's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encloses {
    /// A graph: what is drawn only in a graph (`Renders::InGraph`) is drawn
    /// inside it, and its `bounds`, `xmin`, `xmax`, `ymin` and `ymax`,
    /// are the view a pan or a zoom writes.
    Graph {
        /// The props of its view, left, right, bottom and top.
        bounds: [usize; 4],
    },
    /// Math notation (`<m>`, `<me>`, `<md>`, `<mrow>`, ADR 0104): what is
    /// written in it is written by its value, so what is drawn only in a
    /// graph (a `<function>`, a `<piecewiseFunction>`) is rendered inside
    /// it as its value: its rendered cells are read.
    Notation,
    /// A sticky group: its members snap to one another when dragged.
    Sticky {
        /// How near a dragged member must come to snap.
        threshold: usize,
        /// 1 when `threshold` is measured in the graph's scales.
        relative: usize,
        /// How near a direction a member that turns must come to it.
        angle: usize,
    },
}

/// What an author must give an element for accessibility, which the lint
/// asks for (ADR 0038).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Needs {
    /// A `<shortDescription>` child, or `decorative` (a graph's).
    Description,
    /// A `<shortDescription>` child (a video's).
    ShortDescription,
    /// A `<shortDescription>` child, a `<label>` child, a `label`
    /// attribute or `labelIsName` (an input's).
    Label,
}

/// What a type is to scoring (ADR 0038): the credit walks read this, not
/// the type. An aggregate's own credit, percentage and number are the props
/// it declares as aggregates ([`ComponentType::aggregate_prop`]). Each
/// holds positions in the type's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scored {
    /// Never looked into for scored items (`<setup>`).
    Skip,
    /// A scored item (an answer): its `credit`, no credit while NaN,
    /// weighted by `weight`, and whether it was `just_submitted` (ADR
    /// 0097).
    Item {
        /// The item's credit.
        credit: usize,
        /// The item's weight.
        weight: usize,
        /// 1 while its responses are the ones it last submitted.
        just_submitted: usize,
        /// A literal 0/1: whether it is hand graded (ADR 0098), when its
        /// progress is `responded`, not its credit.
        hand_graded: usize,
        /// 1 once it was answered: a hand-graded item's progress.
        responded: usize,
    },
    /// Holds the credit of the scored items inside it (a section): a scored
    /// item itself, its credit weighted by `weight`, when the literal flag
    /// `when` is nonzero, and else looked through with a credit of 0.
    Aggregates {
        /// Its weight as an item.
        weight: usize,
        /// The literal flag that says it aggregates.
        when: usize,
    },
}

/// What outlining settles of an element from its own source, before
/// anything is planned, so a reference to it reads it (ADR 0038).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Settle {
    /// Its type, from its children's math text, which is kept for the
    /// planner (a `<math>` is a point, a tuple or a math).
    FromMathText(fn(&[crate::compile::ir::expr::Token]) -> ComponentType),
    /// It collects components of the type its literal attribute (the
    /// first) names, which must be copyable, under what the second names
    /// (a `<collect componentType from>`).
    CollectsByAttr(&'static str, &'static str),
    /// Its type, a typed list, from its literal `type` and the types of
    /// its items (a `<list>`), settled once names resolve.
    ListByEntry(
        fn(
            Option<&str>,
            &[ComponentType],
        ) -> crate::error::Result<crate::components::values::list::Settled>,
    ),
    /// The type it is from its written choices, if not its own (a
    /// `<choiceInput>` whose every choice holds one math, #3731).
    MathChoices(fn(&crate::dast::Dast, crate::dast::NodeId) -> Option<ComponentType>),
}

/// What `extend="$x.prop"` makes of the value for an element of a type
/// (ADR 0038): which of its props alias it.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ExtendValue {
    /// The prop at this position aliases the value, and any other is
    /// absent (a number, an input).
    Scalar(usize),
    /// Its coordinates alias the value's two, wired by the function (a
    /// point).
    Point(
        fn(
            crate::compile::api::Source,
            crate::compile::api::Source,
        ) -> Vec<crate::compile::api::Source>,
    ),
    /// The value is a leaf of its expression, wired by the function (a
    /// math), with what the element's own `simplify` and `expand` do to it.
    Expr(
        fn(
            crate::compile::ir::expr::ExprId,
            crate::program::Post,
        ) -> Vec<crate::compile::api::Source>,
    ),
    /// Its points are the value's list's, made when built (a point list).
    List,
    /// The value is given as the attribute of this name, and the type's
    /// planner plans the element as it would one that wrote it (a
    /// vector's `displacement`, ADR 0073). An attribute the element writes
    /// itself wins.
    Attr(&'static str),
    /// The value is given as the element's one child, a reference, and the
    /// type's planner plans the element as it would one that wrote it (a
    /// list's entries, ADR 0073). Children the element writes itself win.
    Children,
}

/// One of a type's actions (ADR 0040): a name a renderer, a
/// `<callAction>` or another action calls it by, and the function that
/// returns the requests it makes, over a read-only view of the built
/// document. `event` says what it is to a component waiting on it
/// (`triggerWith`, `triggerWhenObjectsClicked`, ADR 0042).
#[derive(Clone, Copy)]
pub struct ActionDecl {
    /// The name it is called by, matched without regard to case.
    pub name: &'static str,
    /// What it requests, given its arguments.
    pub run: fn(&crate::document::ActionView<'_>, &[f64]) -> Vec<crate::tick::Request>,
    /// What it is to a component waiting on it.
    pub event: Event,
    /// The prop, by its position in the type's table, that refuses it
    /// while it is false (a polygon's `allowReflection`): one written
    /// false can never act, an error at a `<callAction>` of it
    /// (ACTIONS-1.5), and one false by a value does nothing when called,
    /// with an info (DIAGNOSTICS-2.2).
    pub only_if: Option<usize>,
}

impl std::fmt::Debug for ActionDecl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActionDecl")
            .field("name", &self.name)
            .field("event", &self.event)
            .finish()
    }
}

/// What an action is to a component waiting on it (ADR 0042): an act
/// (`triggerWith` waits on one), a click (`triggerWhenObjectsClicked`) or
/// a focus (`triggerWhenObjectsFocused`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Event {
    /// The action itself: a press, a submit.
    Act,
    /// A click on the component, which changes nothing of it.
    Click,
    /// The component taking focus, which changes nothing of it.
    Focus,
    /// What nothing waits on: an edit typed into an input and not yet
    /// entered, as an input acts when a value is entered (ACTIONS-2.1), and
    /// what a video's player reports besides a segment watched.
    Edit,
}

/// What presses a component of the type besides a student (ADR 0042): the
/// rise of its 0/1 prop `when` (`triggerWhen`), and the events of the
/// components its `after` attributes name (`triggerWith`), each a
/// follow-up tick of the tick that raised or fired it.
#[derive(Debug, Clone, Copy)]
pub struct Triggers {
    /// The 0/1 prop whose rise from 0 to 1 presses it.
    pub when: usize,
}

/// What an answer's response is (ADR 0038): its live `response` and the
/// `submitted` copy its submit takes, for what reads an answer's responses
/// and inputs. The submit itself is an action of the type (ADR 0040).
/// Positions in the type's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Submit {
    /// The prop a submit reads.
    pub response: usize,
    /// The prop it writes the response into.
    pub submitted: usize,
    /// A response that is a list, as named sequences of the type: the
    /// live one a submit reads and the one it writes, entry by entry (an
    /// answer's `responseIndices` and `submittedIndices`, the places a
    /// `<choiceInput selectMultiple>` chose, ADR 0077, amended). Its
    /// length is the element's; past the live length its entries are the
    /// missing value.
    pub lists: Option<(&'static str, &'static str)>,
}

/// An input a component owns (ADR 0045): made for every element of the
/// type as one of its first children, in the order the type declares
/// them, with no element in the source; the owner's planner plans it and
/// wires its own props to its ports. A `<fractionInput>`'s numerator and
/// denominator.
#[derive(Debug, Clone, Copy)]
pub struct InnerInput {
    /// What the owner calls it (`numerator`).
    pub name: &'static str,
    /// Its type.
    pub ty: ComponentType,
}

/// When a sequence's count settles (ADR 0041, decision 2), from the leaf
/// kinds of what its count follows: an element of a type declaring this
/// whose attributes `when` all hold literal numbers (or are not given) is
/// a static sequence, of the type itself; one with any of them a
/// reference or math is of type `is`, a structural sequence, whose count
/// is a structural cell (`<sequence to="$n">`).
#[derive(Debug, Clone, Copy)]
pub struct Structural {
    /// The attributes the count follows.
    pub when: &'static [&'static str],
    /// The type of a structural one.
    pub is: ComponentType,
}

/// The names of a repeat-like type's items ([`ComponentDef::items_named`]).
#[derive(Debug, Clone, Copy)]
pub struct ItemsNamed {
    /// The names of them all: `vertices`.
    pub names: &'static [&'static str],
    /// The name of one, before its 1-based number: `vertex`.
    pub one: &'static str,
}

/// The component a repeat-like type makes per iteration (ADR 0040,
/// decision 3): of an ordinary type, wired by a function beside the
/// repeat over the iteration's position and the repeat's own ports
/// ([`ItemCtx`](crate::compile::api::ItemCtx)). With `children: None`
/// (a `<sequence>`) it is the body's one child; with written children it
/// is the hidden element `valueName` names (a `<repeatForSequence>`).
#[derive(Clone, Copy)]
pub struct ItemDecl {
    /// Its type.
    pub ty: ComponentType,
    /// Its wiring: a wire per prop of `ty`'s table its table does not
    /// give (its `Planned`), with its port.
    pub(crate) wire: fn(
        &mut crate::compile::api::ItemCtx<'_>,
    ) -> Vec<(crate::compile::api::Port, crate::compile::api::Wire)>,
}

impl std::fmt::Debug for ItemDecl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ItemDecl").field("ty", &self.ty).finish()
    }
}

/// A document-wide counter (ADR 0044): the components that advance one
/// are numbered 1, 2, ... in document order, through the active cases
/// only, whatever their type. The current core's counters: figures and
/// tables share `sectioning`, footnotes have their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Counter {
    /// Figures and tables ("Figure 1", "Table 2").
    Figures,
    /// Footnotes (their markers).
    Footnotes,
}

/// How a component of the type takes a number from a [`Counter`] (ADR
/// 0044): it advances `counter` when its `when` prop is nonzero (a
/// figure's `number`), or always without one.
#[derive(Debug, Clone, Copy)]
pub struct Counted {
    /// The counter it advances.
    pub counter: Counter,
    /// The 0/1 prop saying whether it takes a number; always without one.
    pub when: Option<usize>,
}

/// How a numbered component's full number and title read (ADR 0038): its
/// number is its `Count` over `SectionsThrough`, after its nearest
/// numbered ancestor's when `include_parent` is nonzero ("2.1"), and its
/// title the word `title` gives its `label` ("Problem 3").
#[derive(Debug, Clone, Copy)]
pub struct Numbered {
    /// The 0/1 prop that says its number follows its ancestor's.
    pub include_parent: usize,
    /// The prop holding which word its title shows.
    pub label: usize,
    /// The word a title shows for a `label`.
    pub title: fn(usize) -> &'static str,
    /// The 0/1 constant prop that says it is always an item of its
    /// parent's list (a `<part>`), numbered among the list items rather
    /// than the divisions (ADR 0054); never without one.
    pub list_item: Option<usize>,
    /// The 0/1 constant prop that says its sectioning children are the
    /// items of its list (a `<problems>`); never without one.
    pub as_list: Option<usize>,
    /// Whether, by its `label`, it is a titled block (`<definition>`,
    /// `<example>`, `<aside>`), numbered on the blocks' counter, not
    /// among the sections (PROPERTIES-2.2).
    pub block: fn(usize) -> bool,
}

/// What a type that is neither numbered nor structure is to the two
/// sequences that number the divisions and the list items (ADR 0054), as
/// the current core's `utils/sequenceNumbering.js` has them. A type with
/// none bounds both: it numbers the divisions and the items among its
/// children from 1 and takes no place in either around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Numbering {
    /// The divisions' sequence passes through it (a `<div>`, an
    /// `<introduction>`): a division inside it is numbered among the
    /// divisions around it, and the count continues after it. The list
    /// items' sequence does not: it bounds that one.
    PassesDivisions,
    /// A sectioning component that shows no number (a `<proof>`) but as an
    /// item of its parent's `asList` list: it takes a place among its
    /// parent's list items, none among the divisions, and bounds both.
    Unnumbered,
    /// Both sequences pass through it (a `<page>`; ADR 0058): a division
    /// and a list item inside it are numbered among those around it, and
    /// its parent's `asList` reaches the sections inside it, as through a
    /// structure. It is no structure otherwise: its children are its own.
    PassesBoth,
}

/// A group of element children of given types (`constraints:
/// [ConstrainTo, ConstrainToGrid]`), each parsed into a record of its
/// own, written directly under the element.
#[derive(Debug, Clone, Copy)]
pub struct ChildGroup {
    /// The group's name.
    pub name: &'static str,
    /// The types its elements may be.
    pub types: &'static [ComponentType],
}

/// A type's `children:` declaration: its kind, and the groups of element
/// children it reads beside it.
#[derive(Debug, Clone, Copy)]
pub struct ChildrenDecl {
    /// What the children are parsed into.
    pub kind: ChildrenKind,
    /// The groups of element children it reads beside them.
    pub groups: &'static [ChildGroup],
}

impl ChildrenDecl {
    /// What a type that declares nothing has: rendered children.
    pub const RENDERED: ChildrenDecl = ChildrenDecl {
        kind: ChildrenKind::Rendered,
        groups: &[],
    };

    /// Whether the children are built as components (rendered content)
    /// rather than read by the planner, presentation aside.
    pub fn built(&self) -> bool {
        self.kind == ChildrenKind::Rendered
    }
}

/// A type's one list prop of points: the names the list goes by
/// (`throughPoints`, `points`), the name of a point in it (`throughPoint`
/// for `throughPoint2`), and where its points are. However they are
/// stored, a document reads them alike: `$l.points`, `$l.point2`,
/// `$l.points[2].x`.
pub struct ListProp {
    /// The names the list goes by: `throughPoints`, `points`.
    pub names: &'static [&'static str],
    /// The name of one point in it, before its 1-based number: `throughPoint`.
    pub item: &'static str,
    /// Where its points are.
    pub points: ListPoints,
    /// A renderer may request every point: a drag of one point or of the
    /// whole shape moves them (a line's, a circle's through points, a
    /// polygon's vertices).
    pub interactive: bool,
    /// A renderer reads every point (a polygon's vertices).
    pub rendered: bool,
    /// The list's other named sequences over the element's own ports
    /// (ADR 0041 decision 1, ADR 0053, ADR 0086), each public by its
    /// name and one cell per entry, after the entries, in this order: a
    /// `<shuffle>`'s `componentOrder`, a `<tally>`'s `categories`. Beside
    /// points the table holds ([`ListPoints::Table`]), as many entries as
    /// those points: a line's two `variables`.
    pub sequences: &'static [&'static str],
    /// The list's named sequences of points over the element's own ports
    /// (ADR 0091, amended), each public by its name and two cells per
    /// entry, x then y, after the one-cell sequences, in this order: a
    /// curve's `previousControls`, its `nextControls`. `$c.nextControls[2]`
    /// is a point, `$c.nextControls[2][1]` and `$c.nextControls[2].x` its
    /// first coordinate. Each counts after the one-cell sequences in
    /// [`PropAt::Sequence`].
    pub point_sequences: &'static [&'static str],
    /// Names for several named sequences read entry first, then sequence
    /// (ADR 0091, amended): `controlVectors: [previousControls,
    /// nextControls]` makes `$c.controlVectors[k][j]` the `j`-th's entry
    /// `k`, the reference planner reading it as that sequence indexed by
    /// `k` (`$c.controlVectors[2][1]` is `$c.previousControls[2]`).
    pub groups: &'static [(&'static str, &'static [&'static str])],
    /// A capped list (ADR 0041, decision 2, a dynamic sequence): the table
    /// prop holding its live length. Its entries are as many as its cap,
    /// those past the live length the missing value; an entry's row hides
    /// as its entry of the list's hide sequence says (one hidden cell per
    /// entry after the named sequences, 1 past the live length, ADR 0086),
    /// a path (`$int[3]`) names no entry past it, and its text stops at it.
    pub live: Option<&'static str>,
    /// Named sequences a renderer does not read, though it reads the
    /// rest of a rendered list: a choice input's `selectedValues`, which
    /// only a reference reads.
    pub quiet: &'static [&'static str],
    /// Named sequences for the core alone, no name an author writes: a
    /// reference by it is an unknown prop, though another name may stand
    /// for it (`alternate_names`): a curve's `controlDirectionWords`,
    /// which `$c.vectorControlDirections` reads.
    pub unnamed: &'static [&'static str],
    /// The names of the list's entries that a reference reads though they
    /// are the type's own value (`default_prop`): a `<chart>`'s `values`.
    /// Those of any other such list name nothing (LISTS-2.3).
    pub named: &'static [&'static str],
    /// Named sequences an action writes, as a table prop marked
    /// `written_by_action` is: an answer's `submittedIndices`, the list
    /// its submit records (ADR 0077, amended).
    pub written: &'static [&'static str],
    /// A named sequence with a live length of its own, shorter than the
    /// list's: (the sequence, the table prop holding its length). A
    /// cobweb's `iterateValues` counts `numIterateValues`, not its
    /// vertices; a `<repeat for>` over it iterates that many times.
    pub sequence_lives: &'static [(&'static str, &'static str)],
    /// A capped list whose entries are its operands in an order the run
    /// decides (a `<sort>`'s, a `<shuffle>`'s): one more cell an entry,
    /// after the hide sequence and unnamed as it is, holding the `hide`
    /// of the component the entry shows, its own (`$s[2].hide`, #2982).
    pub own_hides: bool,
}

/// Where a component of a type is drawn, and so whether the props a renderer
/// reads are outputs. A component is rendered when its type's rule allows it
/// where it is and its parent is rendered; the document is. A dynamic `hide`,
/// or a case that is not active, leaves it rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Renders {
    /// Wherever it is; its children are rendered as their own rules say.
    Always,
    /// Nowhere, nor anything inside it: an `<award>`, a `<setup>`'s content,
    /// a `<function>` no renderer draws yet.
    Never,
    /// Only with a `<graph>` above it: a line, a circle.
    InGraph,
    /// Only with a `<graph>` above it, as one drawing: its children are
    /// parts it draws, none drawn on its own (a `<piecewiseFunction>`'s
    /// functions, ADR 0049).
    InGraphAlone,
}

/// Where a list's points are.
pub enum ListPoints {
    /// As many as the element was given, stored after the props of the type's
    /// table, `coords.len()` cells per entry (ADR 0041): two for a point,
    /// one for a value; the list's length is what is left over. Entry `k`
    /// (1-based) has cells `coords[0]` k, `coords[1]` k (`throughX2`),
    /// also spelled `alternate_name` k `_` 1 and `_` 2 (`throughPointX2_1`).
    /// The entries are given by the attribute `attribute`, or by the
    /// element's children when it has none (a value list's), and the list
    /// keeps at most `max` of them.
    Given {
        /// The names of an entry's cells, before its number: `throughX`,
        /// `throughY`; a value list's one, `number`.
        coords: &'static [&'static str],
        /// The current core's name for them: `throughPointX`.
        alternate_name: Option<&'static str>,
        /// The attribute that gives the points; None for a list its
        /// children give.
        attribute: Option<crate::compile::api::Attr>,
        /// The most points the list keeps.
        max: Option<usize>,
        /// The attribute whose literal number cuts the entries a value
        /// list's children give (`maxNumber`, ADR 0041).
        max_by: Option<crate::compile::api::Attr>,
        /// How a value list's count follows its children (ADR 0041): as
        /// many entries as they contribute, less this many (one for a
        /// `<differences>`), cut at `max_by`; None for a list whose count
        /// is no count of its children (a sequence's, a sampler's).
        from_children: Option<u8>,
        /// What an entry is: a point, or a value of a kind.
        entry: EntryKind,
    },
    /// A fixed number, each a pair of the table's props: a line's two
    /// points are `x1`, `y1` and `x2`, `y2`.
    Table(&'static [[&'static str; 2]]),
}

/// What an entry of a given list is (ADR 0041): a point, two cells; or one
/// cell holding a value of a kind, which says how it reads as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// A point's two coordinates.
    Point,
    /// A number.
    Number,
    /// A string id.
    Text,
    /// 1 for true, else false.
    Boolean,
    /// An expression handle, or a number where an entry aliases one.
    Math,
    /// What its operands hold, one kind for all, which the compile
    /// decides per element (a `<sort>`'s, ADR 0053): read as its cell
    /// holds it.
    Any,
}

/// Where a sticky group member's points are, as (x, y) pairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StickyPoints {
    /// `n` points from the table's prop `first`.
    Props {
        /// The table position of the first point's x.
        first: usize,
        /// How many points.
        n: usize,
    },
    /// The points of the type's list.
    List,
}

/// Where a prop name lands in an element's props: a position, or a point
/// of the type's list (`k` 1-based), whole or one coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PropAt {
    /// A single-cell prop, at this table position.
    Position(usize),
    /// A whole point of the list.
    Item(usize),
    /// One coordinate (0 for x, 1 for y) of a point of the list.
    Coord(usize, usize),
    /// The list as a whole (`throughPoints`).
    List,
    /// One of the list's named sequences as a whole, by its position
    /// among them: [`ListProp::sequences`], then
    /// [`ListProp::point_sequences`].
    Sequence(usize),
}

/// A prop of a component type, resolved from its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PropSel {
    /// Where `prop_at` finds it.
    At(PropAt),
    /// A combined prop (`center`) or a point of a list whose points are table
    /// props (`vertex3`, `point1`): its single-cell parts, as table positions.
    Parts {
        /// The parts' table positions; only the first `len` are used.
        idx: [u8; MAX_PARTS],
        /// How many parts there are.
        len: u8,
        /// Whether it is read as a list of its parts (a point's `xs`, #2989)
        /// rather than as one value of them (its `coords`).
        list: bool,
    },
    /// A list whose points are table props, as a whole (`points`).
    TableList,
    /// A value derived from table props where a reference reads it, no
    /// port of its own (ADR 0127): the operator [`super::derived`] number
    /// `op` names over these table positions (a number's `text`).
    Derived {
        /// The operator's inputs' table positions; the first `len` used.
        idx: [u8; MAX_PARTS],
        /// How many inputs.
        len: u8,
        /// Its place among the derived props.
        op: u8,
    },
}

/// The most parts a combined prop has: a tuple's entries.
pub const MAX_PARTS: usize = crate::limits::MAX_TUPLE;

impl PropSel {
    /// A `Derived`'s operator and its inputs' table positions.
    pub fn derived(&self) -> Option<(u8, &[u8])> {
        match self {
            PropSel::Derived { idx, len, op } => Some((*op, &idx[..*len as usize])),
            _ => None,
        }
    }

    /// Whether it is a `Parts` read as a list of its parts (a point's `xs`).
    pub fn is_list_parts(&self) -> bool {
        matches!(self, PropSel::Parts { list: true, .. })
    }

    /// A `Parts`'s table positions.
    pub fn parts(&self) -> &[u8] {
        match self {
            PropSel::Parts { idx, len, .. } => &idx[..*len as usize],
            _ => &[],
        }
    }
}

/// The part a type plays in where a list item's number lines up (ADR
/// 0084, the current core's `listItemChild.ts`): what leads a list item,
/// what forwards the lead to a child of its own, and what the lead asks
/// of the number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListItemRole {
    /// An `<li>`: its first child that renders leads it.
    Item,
    /// A section: an untitled, unboxed list item, led by its first child
    /// that renders, its title aside.
    Section,
    /// A wrapper (`<div>`, `<figure>`): forwards a lead to its first child
    /// that renders, a caption aside.
    Wrapper,
    /// An `<answer>`: forwards a lead to its first block choice input.
    Answer,
    /// A `<sideBySide>`: forwards a lead to every panel, and asks for the
    /// first line when its leading panel is a paragraph.
    Panels,
    /// A lead that asks for its top (`flex-start`): a graph, an image.
    Top,
    /// A choice input: a `Top` lead unless written `inline`.
    Choices,
    /// A lead that asks for its first line (`baseline`): a paragraph.
    Baseline,
    /// What names its container and never leads (a figure's caption).
    Naming,
    /// A section's title, which never leads it.
    Title,
}

/// What a type is, apart from its props: each false unless its `component!`
/// block's `flags` names it.
#[derive(Debug, Clone, Copy)]
pub struct Flags {
    /// `$name` as a child may produce a copy of the component, and
    /// `<collect componentType>` may name the type.
    pub copyable: bool,
    /// The children are rendered; `extend` copies them deeply.
    pub container: bool,
    /// A reader works it: an input, a button, an answer. With a
    /// container, it has `disabled` (ADR 0122).
    pub worked: bool,
    /// Planned as math cells; not allowed in a branch interface.
    pub symbolic: bool,
    /// Made by the builder, never by a tag in the source.
    pub internal: bool,
    /// Planned only by what owns it (an `<award>` by its `<answer>`, a
    /// constraint in its point's record): one that stands free is refused.
    pub owned: bool,
    /// Owned, and its `hide` is its owner's to read (a curve's control
    /// vectors, `hiddenControls`), not a setting that hides nothing (a
    /// point's constraint, ADR 0133).
    pub owner_reads_hide: bool,
    /// Owned, and what a reader works its owner by: a copy with state of
    /// the owner starts it as the source's is (a fraction input's boxes,
    /// COPIES-1.2, #4905).
    pub seeded_with_owner: bool,
    /// What it makes reads its `disabled`, as what is in a container
    /// reads the container's (INHERITANCE-1.4): a repeat's iterations, a
    /// conditional content's case, as the current core's replacements
    /// read their composite's. It has `disabled` (ADR 0122).
    pub passes_disabled: bool,
    /// Cannot be extended: an `extend` of one is refused. A choice's interface
    /// names are referenced instead.
    pub not_extendable: bool,
    /// Every value it holds is a location: a point's coordinates, a circle's
    /// center and radius, a polygon's vertices. `fixLocation` holds it as
    /// `fixed` does.
    pub located: bool,
    /// Its `<styleDefinition>`s and `<stylePalette>` make a style table
    /// over its parent's, read by what is inside it (ADR 0084): the
    /// document's and a section's.
    pub style_scope: bool,
    /// The `<styleDefinition>`s and `<stylePalette>`s among its children
    /// are its parent scope's (a `<setup>`'s).
    pub style_holder: bool,
    /// A `<styleDefinition>`: what one style number means.
    pub style_definition: bool,
    /// A `<stylePalette>`: the built-in palette a scope starts from.
    pub style_palette: bool,
    /// A division that is collapsible, and starts closed, unless it says
    /// otherwise (an aside, a proof).
    pub collapsible: bool,
    /// Has a `numComponents` prop that `numValues` does not name (a
    /// matrix's): every other type with one reads `numValues` as it.
    pub no_num_values: bool,
    /// A list whose copy writing entries of its own has those alone, not
    /// its source's before them (a matrix's row or column, COPIES-1.10,
    /// #4966); an extend adds them after the source's all the same.
    pub copy_replaces_entries: bool,
    /// A list it computes takes no write as a whole (a `<sort>`'s, a
    /// `<shuffle>`'s: ACTIONS-1.4), though an entry's write passes to the
    /// operand it shows: an `<updateValue>` of it whole can never act.
    pub takes_no_whole_write: bool,
    /// Its value is a list of its own, kept as one entry where a list
    /// holds it (a `<convertSetToList>`'s): no one coordinate of a point
    /// whose brackets splice that list (#4315).
    pub value_is_list: bool,
    /// Its value compares in any order, as a list written `unordered` does,
    /// with nothing written (`<convertSetToList>`).
    pub compares_unordered: bool,
    /// An extend of it with no children that writes only how it is drawn
    /// (`placeHolder`, `inline="false"`) is its source again, its own
    /// `inline` kept: a `<choiceInput>`'s, sharing its choices (#3692).
    pub drawn_extend_is_bare: bool,
    /// Whether an extend that writes display and style settings alone
    /// (`<math extend="$m" displayDigits="5"/>`) is a bare one with those
    /// settings, so it shares what a write sets with its referent, whatever
    /// that was written as (REFERENCES-1.1).
    pub shown_extend_is_bare: bool,
    /// A display whose LaTeX tags its rows with their numbers (an `<md>`):
    /// an extend's rows are numbered where it is shown, so even a bare one
    /// is planned (#4811).
    pub tags_rows: bool,
    /// Its `vertices` are all it has to draw: an extend of one with none is
    /// planned, to tell of its own (polygon.vertices, #6018).
    pub drawn_through_vertices: bool,
    /// Its rows are numbered where they do not say (an `<mdn>`).
    pub numbers_rows: bool,
    /// Lends its items the owned children it declares (ADR 0080, #4255):
    /// a point list's constraints, owned by a point, constrain each of its
    /// points. The outline leaves such a child to it, as to the owner.
    pub lends_owned: bool,
    /// A repeat-like type whose items are wired from its table alone, no
    /// state of their own (ADR 0091): a copy that aliases its table, an
    /// `extend` of it or a clone in a copied container, has the same
    /// items, so it may be copied (a `<regularPolygon>`).
    pub derived_items: bool,
    /// Its planner reads a `prefill` written as a condition (`not $b`),
    /// followed until an entry (INTERACTION-1.2, #3649).
    pub prefill_condition: bool,
    /// A container that holds one text and nothing else draws its `text`,
    /// or its `value` where that is its text, where that is state, so a
    /// change written to it shows (a `<cell>`, PROPERTIES-1.2, #4026; a
    /// `<latex>`, #5506).
    pub text_drawn: bool,
    /// A repeat whose body is written in its DoenetML (`<repeat>`,
    /// `<repeatForSequence>`): a copy of it, `copy="$r"` or a bare `$r`,
    /// is the repeat rebuilt from that DoenetML where the copy stands
    /// (COPIES-1.10), sharing nothing with its iterations.
    pub rebuilt_on_copy: bool,
    /// A `<collect>` may gather it, a copy with copies of what it holds
    /// (a `<p>`, CORE-REQUESTS 89): a container a copy of which is its
    /// content, with no numbering, checking or state of its own.
    pub gathered_whole: bool,
    /// A list whose entries show by its display settings and style
    /// number, which are theirs, no property of it (a `<cumulativeSum>`,
    /// LISTS-2.3).
    pub settings_for_entries: bool,
    /// Drawn in text as its value (a `<function>` as its formula,
    /// function.text, CORE-REQUESTS 130): outside a graph, where its type
    /// is not rendered, its default prop is still an output, and nothing
    /// else of it.
    pub value_in_text: bool,
    /// Never drawn, but the view reads its value for its parent (a
    /// `<shortDescription>`, its parent's accessible name, CORE-REQUESTS
    /// row 181): placed wherever its parent is, so its rendered props
    /// are kept, and nothing it holds is drawn.
    pub read_by_view: bool,
    /// Renders nowhere of its own, but its parent draws it with what it
    /// holds, as a label (`<yLabel>`, which its graph draws): its rendered
    /// props and its children's are outputs, as a drawn component's are.
    pub drawn_by_parent: bool,
    /// A press whose write its target can't take says so, a warning as
    /// the document runs (`doenet-w0223`, ACTIONS-1.4): an `<updateValue>`.
    pub warns_when_dropped: bool,
    /// What a reader opens to see the answer (`<solution>`,
    /// `<givenAnswer>`): the host's `solutionDisplayMode` may open every
    /// one, or none (solution.display-mode).
    pub solution: bool,
    /// Its press presses its children in turn, each a tick of its own that
    /// sees what the one before it did (ACTIONS-2.1): a `<triggerSet>`.
    pub presses_in_turn: bool,
    /// A reader's navigation, which a read-only document still takes
    /// (CORE-REQUESTS row 78): a request on its `currentPage`, `open` or
    /// `openState`, and its `setPage`. A `<paginator>`, its controls and a
    /// `<hint>`, a `<section>`, a `<solution>` and a `<givenAnswer>`; a
    /// collapsible division is one too.
    pub navigation: bool,
    /// A written `readOnly` refuses what a reader enters, a button or what
    /// it is bound to still changing it: a `<codeEditor>`
    /// (codeEditor.read-only, #5237).
    pub read_only_attr: bool,
    /// Its text, written in the DoenetML, warns at an operator with
    /// nothing on one side (`8/`), which is likely a typo, and holds the
    /// blank there (#3509, DIAGNOSTICS-2.2): a `<math>`.
    pub warns_at_dangling_operator: bool,
    /// Its value can't hold a blank: a `<math>` written as its content
    /// that holds one warns at it (#3509): a `<number>`.
    pub warns_at_blank_content: bool,
    /// Its value shows 14 digits where no display setting says otherwise,
    /// so what it rounds to can be seen: a `<round>` (the current core's
    /// `displayDigitsDefault: 14`).
    pub shows_rounded_digits: bool,
    /// Its value of a tuple is a tuple of as many entries, the operation
    /// on each, so a tuple written as its content tells how many entries
    /// its `list` has (LISTS-1.2, #4872): a `<round>`.
    pub keeps_entries: bool,
    /// Its number display settings are its own or the default, never a
    /// sole child's: the current core's
    /// `returnNumberDisplayStateVariableDefinitions()` with no
    /// `childGroupsIfSingleMatch` (`EigenDecomposition.js`), so an
    /// `<eigenDecomposition>` of a matrix input shows 3 digits, not the
    /// input's 10.
    pub own_display_settings: bool,
    /// A math reads it, named whole, as its `math`, though it stands in as
    /// a text elsewhere: an atom or an ion is its symbol in a math
    /// (REFERENCES-2.2, #4654).
    pub math_in_math: bool,
    /// Its text is a number grouped for a reader (an `<intComma>`), which
    /// a math or a number it is written in reads as its `math`, the number
    /// without the grouping (intComma.value).
    pub groups_a_number: bool,
    /// It compares nothing by the compare attributes (`symbolicEquality`,
    /// ..., [`super::COMPARE_ATTRS`]), which it takes all the same, as
    /// the current core's boolean operators do (an `<and>`, an
    /// `<isInteger>`): they change nothing, so they are accepted, not
    /// refused as unread.
    pub compares_nothing: bool,
    /// An evaluation of it at an input (`$$f(2)`, `<evaluate>`) is a
    /// number, never its formula with the input put in: a
    /// `<piecewiseFunction>`, evaluated numerically as the current core's
    /// (`symbolic` false).
    pub evaluated_numerically: bool,
    /// Its center (`centerX`, `centerY`) is numbers, whatever math it is
    /// read from (`(2e, 1/2)` is `(5.44, 0.5)`), as the current core holds
    /// a circle's (ADR 0141).
    pub center_in_numbers: bool,
    /// It shows what is written in it, an evaluation as its value
    /// (`function.evaluate`), so none is inlined in it (ADR 0088, amended).
    pub shows_evaluations: bool,
    /// It is an interval or a list of them, which a function's `domain` may
    /// name (#4298).
    pub gives_domain: bool,
    /// References written side by side among its operands are one, their
    /// product, as in a list (LISTS-1.6); those not all numbers or maths
    /// are each their own.
    pub joins_references: bool,
    /// Text or a reference written in it is read as nothing, though its
    /// definition doesn't show it: a value is entered in it, or its items
    /// are its children. So an extend with either is refused (#4518).
    pub reads_no_text: bool,
    /// An element among the children it reads as a value is built, a
    /// component of it, and shows in its value as it shows in text, joined
    /// with the rest (ADR 0053, amended for `<text>`).
    pub joins_elements: bool,
    /// Its children are DoenetML it shows as text, never made (ADR 0119):
    /// no lint rule and no unread-attribute check reads inside it (a
    /// `<displayDoenetML>`).
    pub shows_source: bool,
    /// Its content is another document's source, read as text and never
    /// checked as this document's (a `<codeEditor>`'s, ADR 0118).
    pub source_content: bool,
    /// What its descendants are would tell the order the author
    /// wrote them in (a matching's items): the viewer gets opaque element
    /// html ids for them, not names or places (ADR 0120, step 5): a
    /// `<matching>` (the JavaScript core's `MatchingItem`, CORE-REQUESTS
    /// row 104).
    pub hides_authored_order: bool,
    /// Its entries are generated by the tag rather than written by an
    /// author, so a reference to one is `fixed` unless `false` is written
    /// on the tag or a container of it (INHERITANCE-2.3); the tag's own
    /// `fixed` is its own (LISTS-2.3). A `<sequence>`.
    pub generated: bool,
    /// Its value is a matrix it was written as (a `<matrix>`): it has no
    /// coordinates, so `.x` names nothing on it (LISTS-1.3), and it
    /// multiplies a pair as a column (`<point>$A$P</point>`).
    pub matrix: bool,
}

/// Where a prop's value comes from: an attribute, the children, an operator
/// over the component's own props, and so on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PropFrom {
    /// Value given by an attribute ([`PropDef::attr`], or the prop's name).
    Attribute,
    /// Value given by the element's children (a literal or one reference).
    Children,
    /// Value computed by `op` from the component's own props at `args`.
    Computed {
        /// The operator.
        op: OpSpec,
        /// Its inputs, in order.
        args: Args,
    },
    /// Set by the type's planner (its `component!` block names it), which
    /// reads the whole element: a circle's center from whichever of
    /// `center`, `radius` and `through` the author gave.
    ByPlanner,
    /// An aggregate over a collection of components around the element,
    /// materialized by the build: no planner can wire it, and nothing overrides
    /// it.
    Aggregate(Aggregate),
    /// How many entries the element's list holds (a list's
    /// `numComponents`, a polygon's `numVertices`): a constant, as the
    /// count is a fact of the source (ADR 0041), which the wiring knows
    /// from the planner's `ElemWiring::with_list`.
    ListLen,
    /// Coordinate `coord` (0 for x, 1 for y) of the point where a value is
    /// drawn in a graph, given by the `anchor` attribute (`anchor="(1,2)"`
    /// or `anchor="$P"`): planned by the compile for every type that has
    /// one, whatever its planner, after the planner runs (ADR 0047). Without
    /// the attribute it is the origin, or under `extend` the referent's;
    /// with no graph above the element, not given, and no state.
    Anchor {
        /// 0 for x, 1 for y.
        coord: u8,
    },
    /// A number display setting of the same name (`displayDigits`,
    /// `displayDecimals`, `displaySmallAsZero`, `padZeros`,
    /// `avoidScientificNotation`, `displayBlanks`): the element's own
    /// attribute, a literal or a reference a tick may change, planned by
    /// the compile for every type that has one, whatever its planner, after
    /// the planner runs (ADR 0058). Without the attribute, not given (NaN):
    /// the reader takes it from the nearest referent that gives it. A
    /// value's `hide` is planned the same way (ADR 0071). A presentation
    /// setting written as a text ([`PropDef::choices`]: a `labelPosition`,
    /// a graph's axis-label positions and grid) is planned the same way,
    /// read as the current core reads it, its default without the
    /// attribute (ADR 0089, amended).
    Display,
    /// A flag that holds the element, `fixed` or `fixLocation`, or that
    /// stops a reader working it, `disabled` ([`HOLD_PROPS`]), which every
    /// type has, last in its table: planned
    /// by the compile for every element, whatever its planner, after the
    /// planner runs (ADR 0087). Its own attribute, else the nearest
    /// container's, else the referent's of a copy, else a value of its own,
    /// 0 to start; the element's hold reads it.
    Hold,
    /// Its style number (`styleNumber`, ADR 0126), which every type has,
    /// before the flags that hold it: planned by the compile for every
    /// element after the planner runs, in INHERITANCE-1.5's order: what
    /// it writes, a literal or a reference, then what its referent
    /// writes, then the nearest container's, else its type's default, 1
    /// for a graphical object and for what is inside one, else 0.
    Style,
}

/// The flags every type has, last in its table, in this order
/// ([`PropFrom::Hold`], ADR 0087): `fixed`, which holds every cell of the
/// element but itself; `fixLocation`, which holds a located element's
/// location; and `disabled`, which holds nothing but stops a reader
/// working the element, an input, a button or an answer (ADR 0122).
pub const HOLD_PROPS: [&str; 3] = ["fixed", "fixLocation", "disabled"];

/// The position of `disabled` among [`HOLD_PROPS`].
pub const DISABLED: usize = 2;

/// A set of components around an element, described at compile time and
/// materialized by the build. Each reaches through containers, repeats and
/// choices, with a *gate* per choice branch (a case's `active`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Collection {
    /// The scored items under the element, in document order: the answers,
    /// and the sections that aggregate scores, looking through other
    /// sections and containers but not into `<setup>`.
    ScoredItems,
    /// The sections among the element's siblings up to and including it,
    /// where siblings are counted through the containers the current core
    /// expands in place (choices, cases, groups, repeats, collects).
    SectionsThrough,
    /// The components of the type the element gathers, under what it gathers
    /// from, in document order, not entering a match: a collect's.
    Gathered,
    /// The points a point list holds: its children, one per item of the
    /// list it extends.
    ListPoints,
    /// The picks of a load-time select, each an option's template stamped
    /// once; a reference's `Item` into them (`$s[k]`).
    Picks,
    /// The items of a list of components (LISTS-2.5): its children, by
    /// an index only the run decides (`$l[$k]`).
    Items,
    /// A matrix input's boxes (ADR 0045), by row: the item of each item of
    /// its iterations, each standing for the expression its type's default
    /// prop stands for.
    Boxes,
    /// The steps of a type with a [`StepGate`], in document order (ADR
    /// 0062).
    Steps,
    /// The numbered equations of the document up to and including the
    /// element, in document order, through every container, repeat and
    /// choice (ADR 0044, amended): a `<men>`, and an `<mrow>` its own
    /// `number` or its display's numbers. Its number counts them, as a
    /// section's counts its siblings; one that is not numbered takes no
    /// number.
    Equations,
    /// The numbered figures and tables of the document up to and including
    /// the element, counted as [`Collection::Equations`] are, in one
    /// count (ADR 0044): one whose `number` is false takes no number (#3001).
    Figures,
    /// The footnotes of the document up to and including the element,
    /// counted as [`Collection::Equations`] are (ADR 0044): each takes a
    /// number, its marker.
    Footnotes,
    /// The iterations of a repeat, in order: the item of each, element 0
    /// of its body, standing for its default prop's value.
    Iterations,
    /// A spreadsheet's cells as placed when built (ADR 0134): its
    /// `<cell>`s, through its rows, columns, blocks and the structure
    /// around them, each at its row and column by the current core's rule.
    PlacedCells,
    /// The rows of a `<tabular>`, through the structure around them, each
    /// with the cells of its own, through the structure around them.
    TableRows,
}

/// An operator over a collection's ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggOp {
    /// How many rows the cells placed reach: one past the last row a
    /// cell is placed in, 0 with none (ADR 0134).
    PlacedRows,
    /// How many columns the cells placed reach, and the columns placed.
    PlacedColumns,
    /// A grid place's text: the text of the cell placed there, else the
    /// place's own `typed` (ADR 0134).
    PlaceText,
    /// The weighted mean of the items' credit, each weight gated; 1 with
    /// no item (nothing scored, or nothing active).
    Credit,
    /// The weighted mean of credit as a percentage.
    PercentCredit,
    /// How many items the collection holds.
    Count,
    /// A tabular's `numColumns` (`tabular.num-columns`): the furthest
    /// column any of its active rows reaches, each cell covering its span
    /// (the port at `span` of each cell), or any `<column>` lands at (its
    /// own port at `reach`), whichever is larger.
    NumColumns {
        /// The position of the tabular's port holding the furthest
        /// column a `<column>` lands at.
        reach: u8,
    },
    /// The matrix of the boxes' expressions (ADR 0045), `rows` by `cols`,
    /// the element's own ports at those positions
    /// ([`SymKind::Grid`](crate::program::SymKind::Grid)).
    Grid {
        /// The position of the port holding how many rows.
        rows: u8,
        /// The position of the port holding how many columns.
        cols: u8,
        /// Whether it is of what is being typed in each box, its
        /// `immediateValue` (#5820), else of the boxes' expressions.
        immediate: bool,
    },
    /// The weighted mean of the items' progress credit (ADR 0062): their
    /// credit, but a hand-graded answer's 1 once answered. What a
    /// `<cascade>` reads of a step to tell whether it is complete.
    ProgressCredit,
    /// The weight a container carries (ANSWERS-1.5, #3703): its written
    /// weight (`weightWritten`) while its scored items weigh anything,
    /// else 0; 0 for one that does not aggregate.
    CarriedWeight,
    /// How many leading steps are complete: whose progress credit is 1,
    /// or that hold nothing scored (ADR 0062).
    Completed,
    /// 1 while every item in an active case was just submitted: its
    /// responses are the ones last submitted (ADR 0097); 1 with no item.
    JustSubmitted,
    /// The credit a section-wide check work reports (ADR 0097): the
    /// items' weighted mean of their own such credit (else their credit),
    /// each weighing the same when none weighs anything; the missing value
    /// unless the port at `suppress` (whether it suppresses its answers'
    /// buttons) is 1 and that mean answers what its credit does not (no
    /// item weighs anything, or one is a container that aggregates).
    CheckWorkCredit {
        /// The position of the port holding whether it suppresses its
        /// answers' buttons.
        suppress: u8,
    },
    /// The items' texts, separated by a space
    /// ([`SymKind::JoinWith`](crate::program::SymKind::JoinWith)): a
    /// `<lorem>`'s words or sentences as they show in text, which a
    /// `<choice>` of one is (CORE-REQUESTS row 79).
    Texts,
    /// The items' texts, separated by `0`: a spreadsheet's row of places'
    /// texts, and its rows, as its formulas read them (#2970).
    TextsWith(crate::program::texts::Sep),
    /// The list of the items' values ([`SymKind::ListOfMath`](crate::program::SymKind::ListOfMath)),
    /// after the element's own port at `first` when there is one: a
    /// `<functionIterates>`' `iterates`, and its `allIteratesWithInitial`
    /// after its initial value. The missing value past the most inputs an
    /// instruction reads.
    Values {
        /// The position of the port holding the list's first value, if
        /// any.
        first: Option<u8>,
    },
    /// The list of its iterations' values where each holds several: an
    /// entry per iteration, the product of what it holds, as math reads
    /// a group of several (ADR 0136).
    Products,
    /// A coordinate, `y` or `x`, of the mean of the iterations' points
    /// ([`VecOp::Centroid`](crate::program::VecOp::Centroid)), as a
    /// polygon's center is of its vertices: a change to it moves them all.
    /// Blank with no point.
    PointsMean {
        /// Whether it is the y-coordinate.
        y: bool,
    },
    /// The length of the path through the iterations' points, or the area
    /// it encloses
    /// ([`VecOp::PolygonMeasures`](crate::program::VecOp::PolygonMeasures));
    /// 0 with no point.
    PointsMeasure {
        /// Whether the path ends where it starts.
        closed: bool,
        /// Whether it is the area.
        area: bool,
    },
    /// The shape its iterations' points move as
    /// ([`VecOp::Shape`](crate::program::VecOp::Shape)), over the coordinates
    /// each is given: a rigid polygon over a repeat's points (#4852). Its
    /// value is the first vertex's x; the ports after it hold the point it
    /// turns about, x and y, and how far it may shrink.
    Rigid(crate::program::RigidOpts),
    /// A coordinate of a vertex of the shape around it ([`Self::Rigid`]),
    /// which that shape's instruction gives.
    RigidVertex {
        /// The position of the vertex's own port holding the coordinate it
        /// is given.
        given: u16,
    },
}

impl AggOp {
    /// The instruction over the coordinates of `n` points that an operator
    /// over points reads its value from, which of its two outputs that is,
    /// and the value with no point; None for any other operator.
    pub(crate) fn over_points(self, n: usize) -> Option<(crate::program::VecOp, u8, f64)> {
        use crate::program::VecOp;
        let n = crate::limits::two_bytes(n);
        match self {
            AggOp::PointsMean { y } => Some((
                VecOp::Centroid { n },
                u8::from(y),
                crate::components::define::NO_VALUE,
            )),
            AggOp::PointsMeasure { closed, area } => {
                Some((VecOp::PolygonMeasures { n, closed }, u8::from(area), 0.0))
            }
            _ => None,
        }
    }
}

/// A prop wired from a collection: `op` over the ports of `over`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aggregate {
    /// The operator.
    pub op: AggOp,
    /// The collection it reads.
    pub over: Collection,
}

/// A computed prop's inputs: positions among its component's props, or
/// literals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Args {
    pub(super) at: [ArgFrom; MAX_ARGS],
    pub(super) len: u8,
}

/// One input of a computed prop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArgFrom {
    /// The component's own prop at this position.
    Prop(u8),
    /// A literal: the build's constant for it, by its place in [`LITS`].
    Const(Lit),
}

/// A computed prop's literal, by its place in [`LITS`]: a byte, so a
/// prop's inputs stay small in every type's table (each [`PropDef`] holds
/// [`MAX_ARGS`] of them inline).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lit(u8);

/// The literals a computed prop's inputs name. A declaration naming any
/// other fails to compile: add it here.
const LITS: [f64; 12] = [
    0.0,
    1.0,
    2.0,
    9.0,
    10.0,
    10000.0,
    1e-10,
    1.0000000001,
    std::f64::consts::TAU,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.1,
];

impl Lit {
    /// The literal `k`'s place in [`LITS`].
    pub(super) const fn of(k: f64) -> Lit {
        let mut i = 0;
        while i < LITS.len() {
            if LITS[i].to_bits() == k.to_bits() {
                return Lit(i as u8);
            }
            i += 1;
        }
        panic!("a computed prop's literal is not in LITS")
    }
    /// The literal's value.
    pub fn value(self) -> f64 {
        LITS[self.0 as usize]
    }
}

/// The most inputs a computed prop's operator takes.
pub(super) const MAX_ARGS: usize = 9;

impl std::ops::Deref for Args {
    type Target = [ArgFrom];
    fn deref(&self) -> &[ArgFrom] {
        &self.at[..self.len as usize]
    }
}

/// A prop as a component type declares it: its name, its default, where its
/// value comes from, and how it is read and written.
#[derive(Debug, Clone, Copy)]
pub struct PropDef {
    /// The prop's name, as a reference spells it.
    pub name: &'static str,
    /// The value before anything gives it one.
    pub default: f64,
    /// Where its value comes from.
    pub from: PropFrom,
    /// Attribute to read instead of `name`, for [`PropFrom::Attribute`]; for
    /// [`PropFrom::Children`], the attribute that stands in for blank
    /// children (a mathInput's `prefill`).
    pub attr: Option<&'static str>,
    /// An attribute whose reference, when present, this prop aliases
    /// (a slider's `bindValueTo`). Takes precedence over `attr`.
    pub bind: Option<&'static str>,
    /// When the attribute is a bare component reference, alias this prop of
    /// the referent instead of its default prop (`function="$m"` wants the
    /// math's `expr`, not its `value`).
    pub ref_prop: Option<&'static str>,
    /// The prop holds text, a string id (a `<text>`'s or `<textInput>`'s
    /// `value`), whatever gives it.
    pub text: bool,
    /// The prop holds a boolean, 1 or 0, which shows as `true` or `false`.
    pub boolean: bool,
    /// A renderer may request this prop: a student's action writes it, so it is
    /// one of the document's inputs.
    pub interactive: bool,
    /// An action writes this prop (a submit, a trigger): student state, though
    /// no renderer requests it.
    pub written_by_action: bool,
    /// A renderer reads this prop.
    pub rendered: bool,
    /// No write to this prop ever lands, whatever its attribute is written
    /// as: which props take a change at all is the type's (ATTRIBUTES,
    /// Tier 3; a math's `format`, #5337). Held as by a literal `fixed`.
    pub takes_no_change: bool,
    /// Beside a located type's location, but no part of it (a cobweb's
    /// `numPoints`): `fixLocation` leaves it to change (INHERITANCE-1.2).
    pub no_location: bool,
    /// A grader reads this prop.
    pub score: bool,
    /// An action reads this prop.
    pub read_by_action: bool,
    /// How many consecutive cells the prop is the first of: 1, or
    /// `SAMPLES` for a curve's samples, which a renderer reads together.
    pub span: usize,
    /// For a span over 1, the prop whose nonzero value says the run is
    /// there (a function's `curve`); when it is 0, the prop is one cell.
    pub span_when: Option<u8>,
    /// The prop takes any math value, infinity included, where every other
    /// request rejects an infinite ask (a `<mathInput>`'s `value`).
    pub infinite: bool,
    /// The core's own bookkeeping, no prop an author names: a reference
    /// to it is an unknown prop, as on the current core, while actions,
    /// saved state and the core itself read and write it by position (a
    /// typed input's `immediateEdit` and `immediateBase`, #3277).
    pub private: bool,
    /// An attribute the core reads by name, not a property of the
    /// element: a reference to it names nothing (LISTS-2.3), as a
    /// collect's `maxNumber` or a repeat's `length` (#3852).
    pub unnamed: bool,
    /// A value derived from the element's other props (a math's `text`),
    /// planned only in a document that reads a prop of its name: elsewhere
    /// it is the missing value, so no element pays for it (ADR 0127).
    pub derived: bool,
    /// A flag it takes from where it sits when neither it nor its source
    /// writes it (a choice input's `inline`, its answer's): a bare extend,
    /// which sits elsewhere, takes its own, not its source's (#2995).
    pub sited: bool,
    /// Whether the prop stands for an expression, read in math as the
    /// expression rather than its value: where the expression is, and the
    /// prop whose port says, by being math, that there is one.
    pub expr: Option<ExprOf>,
    /// For a presentation setting written as a text (ADR 0089), the
    /// values it takes, lower-cased, the first its default; an entry
    /// `written=value` reads `written` as `value` (`true=medium`), and
    /// `=value` is what the attribute written bare is.
    pub choices: Option<&'static [&'static str]>,
    /// An attribute echoed as a prop of its own name (`echo(default)`,
    /// ADR 0124): what the element writes, read as the prop's type says
    /// ([`PropType`]), else this default,
    /// written as an author would write the attribute.
    pub echo: Option<&'static str>,
}

/// Where the expression a prop stands for is ([`PropDef::expr`]): a
/// `<math>`'s `value` stands for its `expr`, a response's `value` for its
/// `submitted`, and an answer's `correct` for itself, each when the prop
/// at `when` is math. Positions in the type's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExprOf {
    /// The prop holding the expression.
    pub at: u8,
    /// The prop whose port is math when there is an expression.
    pub when: u8,
}

impl PropDef {
    /// Whether it holds a setting the view draws by, so that one written
    /// with a reference is drawn as this holds it: an echo (ADR 0124), or
    /// a check-work button's label, which its planner reads.
    pub(crate) fn is_setting(&self) -> bool {
        self.echo.is_some() || self.name == "submitLabel"
    }

    /// Whether it is computed from one of the props at `positions`.
    pub(crate) fn computed_from(&self, positions: &[usize]) -> bool {
        matches!(self.from, PropFrom::Computed { args, .. } if args.iter().any(
            |&a| matches!(a, ArgFrom::Prop(k) if positions.contains(&usize::from(k)))
        ))
    }

    /// The attribute that gives the prop: `attr`, or the prop's own name.
    pub fn attr_name(&self) -> &'static str {
        self.attr.unwrap_or(self.name)
    }
}

/// How a static sequence counts its entries from what its record names
/// ([`ComponentDef::counted_entries`], ADR 0078).
#[derive(Clone, Copy)]
pub(crate) struct CountedEntries {
    /// The pieces it counts: an attribute's, as the record parsed them.
    pub(crate) pieces: fn(&crate::compile::api::Record) -> Vec<crate::compile::api::ListPiece>,
    /// Its count, from the record and how many entries the pieces make;
    /// None where only the run knows it (a `<tally>` of what is distinct),
    /// so a reference to it is one of its live entries (ADR 0129).
    pub(crate) count: fn(&crate::compile::api::Record, usize) -> Option<usize>,
}

/// What a reader's drag of a type's props means (ADR 0125, section 2),
/// declared beside the props: the core API reads it, and no consumer,
/// adapter or renderer keeps such a rule.
#[derive(Clone, Copy)]
pub struct DragDecl {
    /// The props a request on a prop asks to stay where they are, unless
    /// the same request names them: one point of a ray its other.
    pub anchors: &'static [(&'static str, &'static [&'static str])],
    /// The prop a request on a prop writes: a circle's `center` its
    /// `numericalCenter`.
    pub renames: &'static [(&'static str, &'static str)],
    /// Where the write depends on values: what the asked changes on one
    /// component write instead, or `None` to write them as asked. It reads
    /// the component's props by name.
    pub rule: Option<DragRule>,
}

/// A drag rule (ADR 0125): the asked changes on one component, and a
/// reader of its props by name, to what they write instead.
pub type DragRule = fn(&dyn Fn(&str) -> Option<Vec<f64>>, &[Asked]) -> Option<Vec<Asked>>;

/// One change a consumer asked for on a component: a prop, one item of it
/// (`index`, from 1), and its value as numbers (a point's coordinates in
/// order, a list's points one after another).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Asked {
    /// The prop asked for.
    pub prop: String,
    /// The item of it asked for, from 1; none for the whole prop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
    /// Its value, as numbers.
    pub value: Vec<f64>,
}

impl DragDecl {
    /// A type a drag of which writes what it names, holding nothing else.
    pub const NONE: DragDecl = DragDecl {
        anchors: &[],
        renames: &[],
        rule: None,
    };

    /// The props a request on `prop` anchors.
    pub fn anchors_of(&self, prop: &str) -> &'static [&'static str] {
        self.anchors
            .iter()
            .find(|(p, _)| *p == prop)
            .map_or(&[], |(_, held)| held)
    }

    /// The prop a request on `prop` writes.
    pub fn rename<'p>(&self, prop: &'p str) -> &'p str {
        self.renames
            .iter()
            .find(|(p, _)| *p == prop)
            .map_or(prop, |(_, to)| to)
    }
}

/// The part of a tabular a type is ([`ComponentType::table_part`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TablePart {
    /// `<tabular>`.
    Tabular,
    /// `<row>`.
    Row,
    /// `<cell>`.
    Cell,
    /// `<column>`.
    Column,
}
