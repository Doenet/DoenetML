use std::sync::Arc;

use thiserror::Error;

/// The [`Error::BadMath`] reason of a reference in math to several values.
pub(crate) const NOT_ONE_CELL: &str = "a reference inside math must name one cell";
/// The [`Error::BadMath`] reason of a reference in math whose values differ
/// in shape.
pub(crate) const MIXED_SHAPES: &str = "a reference inside math names values of different shapes";
/// The [`Error::BadMath`] reason of a number written where a point is read.
pub(crate) const NO_POINT: &str = "a number is no point";
/// The [`Error::BadMath`] reason of an entry of a point list that is no pair.
pub(crate) const NO_PAIR: &str = "a point list's entry is a pair, `(a, b)`";
/// The [`Error::BadMath`] reason of a point written as no tuple.
pub(crate) const NO_TUPLE: &str = "expected a tuple like (x, y)";

/// An error the core reports.
#[derive(Clone, Error)]
pub enum Error {
    /// The DAST JSON handed to the core does not parse or has the wrong shape.
    #[error("invalid DAST JSON: {0}")]
    Json(#[source] Arc<serde_json::Error>),
    /// The bytes handed to the core are malformed binary DAST, or are not UTF-8.
    #[error("invalid binary DAST: {0}")]
    WireFormat(String),
    /// The source uses a tag (or `<division type>`) this core has no component for.
    #[error("Invalid component type: `<{0}>`")]
    UnsupportedTag(String),
    /// A retired tag: a typed list's, which `<list>` replaced (LISTS-1.8),
    /// or `<asList>`, which `<group displayWithCommas>` replaced (LISTS-1.1).
    #[error("<{tag}> is no longer a tag: write {written}")]
    RetiredTag {
        /// The tag as written.
        tag: String,
        /// What to write instead.
        written: String,
    },
    /// An element carries an attribute that nothing in the core reads, and that
    /// is not presentation.
    #[error(
        "attribute '{attr}' is not supported on <{tag}> in this core: nothing reads it, so the tag is made without it"
    )]
    UnsupportedAttribute {
        /// The element's tag.
        tag: String,
        /// The attribute nothing reads.
        attr: String,
    },
    /// An `<award>` or a `<choice>` made with `extend` or `copyWithState`:
    /// it records the submissions of the answer or the choice input
    /// holding it, so only a copy writes it again (ANSWERS-2.2).
    #[error(
        "<{tag}> records the submissions of the <{owner}> holding it, so it can't be made with {how}; use copy to write it again here: <{tag} copy=\"{written}\"/>"
    )]
    ExtendAwardOrChoice {
        /// Its tag.
        tag: String,
        /// The tag of what holds it.
        owner: String,
        /// `extend` or `copyWithState`.
        how: String,
        /// The reference it extends, as written.
        written: String,
    },
    /// An `extend` of a `<module>` writes an attribute the module declares:
    /// an extend shows the same module, so it can't give the module
    /// different content (REFERENCES-1.9, ADR 0117).
    #[error(
        "an extend of '${referent}' shows the same module, so it can't change '{attr}'; to make the module with a different '{attr}', use copy"
    )]
    ExtendModuleAttribute {
        /// The referent, as written.
        referent: String,
        /// The declared attribute the extend writes.
        attr: String,
    },
    /// An `extend` of a `<choiceInput>` writes choices of its own: it
    /// shares its selection with its referent, which has no such choice
    /// (REFERENCES-1.9).
    #[error(
        "choices written inside an extend of '{referent}' would be new choices, but an extend shares its selection with '{referent}', which has no such choice; to offer more choices, use copy"
    )]
    ExtendChoiceInputChoices {
        /// The referent, as written.
        referent: String,
    },
    /// An `extend` of a `<choiceInput>` writes `shuffleOrder`: it counts
    /// its choices in the order its referent shows them (REFERENCES-1.9).
    #[error(
        "an extend of '{referent}' shares its selection with it, which counts the choices in the order '{referent}' shows them, so it can't change shuffleOrder; to show the choices in a different order, use copy"
    )]
    ExtendChoiceInputShuffleOrder {
        /// The referent, as written.
        referent: String,
    },
    /// An `extend` writes an attribute that decides what its referent
    /// makes (a repeat's `for`): an extend is the same thing again, so it
    /// can't make other content (REFERENCES-1.9).
    #[error(
        "this extend of '{referent}' writes `{attribute}`, which decides what the <{tag}> holds, but an extend is the same <{tag}> again; remove `{attribute}`{shown}, or use copy to make a new <{tag}> from '{referent}'",
        shown = if tag == "angle" { ", or use inDegrees to show its measure in degrees" } else { "" }
    )]
    ExtendAttributeChangesContent {
        /// The attribute written.
        attribute: String,
        /// The referent, as written.
        referent: String,
        /// The extend's tag.
        tag: String,
        /// For a `<list>`'s `type`: whether the referent is a `<list>`
        /// written as one, no extend itself, where `type` can be written.
        source_is_list: Option<bool>,
    },
    /// An `extend` of a value writes children: the value is made from its
    /// content, so new content would make a different value, which an
    /// extend, the same thing again, can't be (REFERENCES-1.9).
    #[error("{}", match written {
        Some(written) => format!("Children written inside an `extend` of a `<{tag}>` would change what it holds, but an extend is the same `<{tag}>` as `{referent}`. To make a new `<{tag}>` from `{referent}` and more, write `<{tag}>{referent}{written}</{tag}>`."),
        None => format!("this extend of '{referent}' has content of its own, but an extend is the same <{tag}> again, and one made with other content would be another; remove the content, or use copy to make a new <{tag}> from '{referent}'"),
    })]
    ExtendChildrenChangeContent {
        /// The referent, as written.
        referent: String,
        /// The extend's tag.
        tag: String,
        /// What is written in it, where it is text and references, which
        /// a new value may hold beside the referent.
        written: Option<String>,
    },
    /// An `extend` writes only a `<label>`, a `<shortDescription>` or a
    /// `<description>` that its tag takes no such child for: it can't be
    /// given one, so it is removed (REFERENCES-1.9, #5037).
    #[error(
        "this extend of '{referent}' writes {children}, which a <{tag}> takes none of; remove it"
    )]
    ExtendPresentationNotTaken {
        /// The referent, as written.
        referent: String,
        /// The extend's tag.
        tag: String,
        /// The tags written, as `<label>, <description>`.
        children: String,
    },
    /// An element carries an attribute its tag doesn't have in the
    /// language, the schema's list of its attributes (DIAGNOSTICS-2.8,
    /// #3080): the tag is made without it. One that differs only in case
    /// from one the tag has suggests it.
    #[error("invalid attribute '{attr}' for a component of type <{tag}>{}", suggestion.as_ref().map_or(String::new(), |s| format!(": did you mean '{s}'?")))]
    InvalidAttribute {
        /// The element's tag.
        tag: String,
        /// The attribute written.
        attr: String,
        /// The tag's attribute it differs from only in case.
        suggestion: Option<String>,
    },
    /// A `<module>`, or a copy of one, writes an attribute that is neither
    /// one of its own nor one its `<moduleAttributes>` declares
    /// (DIAGNOSTICS-2.8, ADR 0117).
    #[error(
        "invalid attribute \"{attr}\" for a component of type <module>: the module declares no attribute of that name"
    )]
    UndeclaredModuleAttribute {
        /// The attribute written.
        attr: String,
    },
    /// A `<module>`'s attribute whose reference is the attribute's own name
    /// (`xmin="$xmin"`): it would read the component it gives the content
    /// of, so it is ignored (NAMES-1.5, ADR 0117).
    #[error(
        "the `{attr}` attribute of this module refers to the module's own `{attr}`, so its value would depend on itself; the attribute is ignored"
    )]
    ModuleAttributeReadsItself {
        /// The attribute written.
        attr: String,
    },
    /// A reference's name matches several components visible where it stands.
    #[error("reference '${0}' is ambiguous: several components with that name are visible")]
    AmbiguousName(String),
    /// A reference names no component visible from where it stands.
    #[error("unknown reference '${0}'")]
    UnknownName(String),
    /// A reference `$name.prop` names a prop the component's type does not have.
    #[error("component '{name}' has no prop '{prop}'{}", names_nothing(name, prop))]
    UnknownProp {
        /// The component the reference names.
        name: String,
        /// The prop it lacks.
        prop: String,
        /// The component's tag.
        tag: String,
    },
    /// `$name.prop` on a collection (a repeat's iterations, a collect's
    /// components) naming a prop of its items, not its own: a property
    /// after a collection is the collection's own (LISTS-2.3), so it names
    /// nothing, and the message suggests an item or the count.
    #[error(
        "'{name}' is a collection, which has no prop '{prop}'{}: a property after a collection is the collection's own. Name an item, as `{suggestion}`, or the count, `${name}.numItems`.",
        names_nothing(name, prop)
    )]
    CollectionHasNoProp {
        /// The collection the reference names.
        name: String,
        /// Its tag.
        tag: String,
        /// What the reference writes after it, the prop it lacks first
        /// (`P.x` of `$r.P.x`).
        prop: String,
        /// The reference to an item it suggests, written whole: the
        /// collection as written, an index, and the rest in the item's
        /// spelling (`$r[1].P.x`, LISTS-2.3, #5139).
        suggestion: String,
    },
    /// A reference path goes past `$name.prop` (or past what an index allows).
    #[error("reference path '${0}' is too deep; only $name and $name.prop are supported")]
    PathTooDeep(String),
    /// A reference, as an item of a `<list>`, a `<sort>` or a `<shuffle>`,
    /// to a repeat whose iterations each hold a collection: its items would
    /// be lists (LISTS-2.11).
    #[error(
        "{0} would make a list of lists, which aren't supported yet: each of its iterations holds a list. Write the values without the inner list."
    )]
    RepeatOfLists(String),
    /// A collect of lists named whole where its items are read one by one, as
    /// a `<sort>`'s, a `<sum>`'s or a repeat's (LISTS-2.11, REPEATS-2.1).
    #[error(
        "{0} would make a list of lists, which aren't supported yet: each component it gathers is a list. Name one by its index, as `{1}[1]`, or gather the values by their own type."
    )]
    CollectOfLists(String, String),
    /// A select of several named whole in a list, whose picks each hold a
    /// list (`cells-list-of-lists`, LISTS-2.11). The reference shows the
    /// blank.
    #[error(
        "Lists of lists aren't supported yet: each option {0} picks holds a list, so its picks can't be items of the list. Name one pick by its index for that list's items."
    )]
    SelectOfLists(String),
    /// An extend of an `<answer>` writes an attribute that decides what it
    /// records or how it grades (`doenet-e0083`, REFERENCES-1.9).
    #[error(
        "an extend of an <answer> is the same answer: it can't write '{attr}', which decides how it grades; use copy for an answer of its own"
    )]
    ExtendAnswerGrading {
        /// The attribute written.
        attr: String,
    },
    /// An extend of an `<answer>` writes children (`doenet-e0084`,
    /// REFERENCES-1.9).
    #[error(
        "an extend of an <answer> is the same answer: it can't add children; use copy for an answer of its own"
    )]
    ExtendAnswerChildren,
    /// A `<repeat for>` whose items are of more than one type
    /// (`doenet-e0081`, REPEATS-2.1): the repeat has no items.
    #[error("the items of <repeat for> are of more than one type: {kinds}")]
    RepeatForTypes {
        /// The types its items have, as named for an author.
        kinds: String,
    },
    /// The cases of a `<conditionalContent>` an answer records a response
    /// of hold components of several types (CHOICES-1.5, TYPES-2.2).
    #[error(
        "the cases of this <conditionalContent> hold {kinds}, so the response an answer records of it would change its type with the case shown"
    )]
    ResponseTypesInCases {
        /// The types its cases hold, as named for an author.
        kinds: String,
        /// The conditional, as written, the error is marked at.
        mark: crate::dast::NodeId,
    },
    /// A bare `$name` is read as a value, but its type has no default prop.
    #[error("'{0}' has no default prop, so a bare reference to it cannot supply a value")]
    NoDefaultProp(String),
    /// Lists of different lengths a name every branch of a choice
    /// declares, read whole or by index. Those in `cap` get a live length
    /// in the next compile, which what stands for them follows (ADR 0143);
    /// the error itself where one can't have one.
    #[error(
        "unsupported: lists of different lengths{} in the branches, read whole or by index: name each case's list, or give them the same number of items",
        if name.is_empty() { String::new() } else { format!(" named '{name}'") }
    )]
    BranchListsDiffer {
        /// The name.
        name: String,
        /// The lists, none where one can't have a live length.
        cap: Vec<crate::dast::NodeId>,
    },
    /// Lists an index only the run knows names one of (`$c[$i]`), of
    /// different lengths, or a collect gathers beside one of a live length:
    /// those in `cap` get a live length in the next compile (ADR 0143), and
    /// `otherwise` is the error where they have one already, or can't.
    #[error("{otherwise}")]
    NeedLiveLists {
        /// The lists, none where one can't have a live length.
        cap: Vec<crate::dast::NodeId>,
        /// What is reported where the next compile can't help.
        otherwise: Box<Error>,
    },
    /// Elements that read the first items of collections the DoenetML gives
    /// more, each with how many: the next compile has each read them all.
    /// Never reported.
    #[error("collections of more items than what reads them was compiled for")]
    MoreItems(Vec<(crate::dast::NodeId, u32)>),
    /// References past the entries a math is written with that nothing can
    /// give one: the next compile has each an error where it reads it
    /// (#5341). Never reported.
    #[error("references that can never give anything")]
    NeverGiven(Vec<crate::dast::NodeId>),
    /// A reference, written as `shown`, is read where one value is and
    /// names a component with none (a list of groups, a `<circle>`): a
    /// type mismatch, a warning at it and the blank in its place
    /// (VALUES-1.4, #3163).
    #[error(
        "{shown} is {what}, which has no value {reader} can read, so it is a blank here. To read a property of it, or of a component in it, name that and write {shown}.name"
    )]
    NoValueToRead {
        /// The reference, where the warning is.
        mark: crate::dast::NodeId,
        /// It as written.
        shown: String,
        /// What it names, with an article ("a `<circle>`").
        what: String,
        /// What reads it ("a `<math>`").
        reader: String,
    },
    /// A reference to a boolean as a number a selection reads (its
    /// `numToSelect`): no number (VALUES-1.4), so the selection selects
    /// nothing; marked at the reference (#5426).
    #[error(
        "`{shown}` is true or false, not a number, so it is a blank here. To count it as 1 or 0, write `<number convertBoolean>{shown}</number>` outside this attribute, give it a name, and refer to it here."
    )]
    BooleanAsCount {
        /// The reference as written.
        shown: String,
    },
    /// A reference copies a component whose type cannot be copied.
    #[error("cannot copy a <{0}>")]
    UncopyableType(String),
    /// An element's `extend` names a component of another type that the
    /// build cannot make one of the element's type: a conversion REFERENCES-2.2
    /// allows that it does not run yet, or a pair only the build sees.
    #[error("{}", not_made_from(referent, referent_type, component_type))]
    ExtendTypeMismatch {
        /// The `extend` reference.
        referent: String,
        /// The tag of the component it names.
        referent_type: String,
        /// The tag of the extending element.
        component_type: String,
    },
    /// An extend of, or a reference to, a case, an else or an option, which
    /// is no component of its own (`doenet-e0061`, REFERENCES-1.9).
    #[error(
        "`<{tag}>` is part of a `<{parent}>`, and means something only there, so it can't be extended."
    )]
    PartOfAChoice {
        /// The part's tag.
        tag: String,
        /// The tag it is part of.
        parent: &'static str,
    },
    /// An element's `extend` names a component no chain of relations makes
    /// one of the element's type (ADR 0076 §3): which relation is missing,
    /// and the form that works (DIAGNOSTICS-2.3).
    #[error(
        "cannot extend a <{referent_type}> (extend=\"${referent}\") as a <{component_type}>: a <{referent_type}> is not a <{component_type}>, and nothing it stands in as or converts to is one{hint}"
    )]
    ExtendNotA {
        /// The `extend` reference.
        referent: String,
        /// The tag of the component it names.
        referent_type: String,
        /// The tag of the extending element.
        component_type: String,
        /// The form that works, after `. `, or empty.
        hint: String,
    },
    /// An element of one value extends a property that is a list, whatever
    /// its count (`doenet-e0064`, LISTS-1.3).
    #[error(
        "`<{component_type}>` can't be made from `${referent}` (a {kind}): that is a list, and a `<{component_type}>` is one thing. Name one entry by its index, as in `${referent}[1]`."
    )]
    ExtendsSeveral {
        /// The `extend` reference.
        referent: String,
        /// The tag of the collection it names, in code marks, or
        /// "property".
        kind: String,
        /// The tag of the extending element.
        component_type: String,
    },
    /// An input's `extend` names a value: an input is not its value (REFERENCES-2.2,
    /// REFERENCES-2.2; the principles' `doenet-e0062`).
    #[error(
        "a <{component_type}> cannot be made from a <{referent_type}> (extend=\"${referent}\"): an input is not the value it holds. To edit ${referent}, write <{component_type} bindValueTo=\"${referent}\"/>; to start from its value, write <{component_type} prefill=\"${referent}\"/>"
    )]
    InputFromValue {
        /// The `extend` reference.
        referent: String,
        /// The tag of the value it names.
        referent_type: String,
        /// The input's tag.
        component_type: String,
    },
    /// A reference names a component boxed by an error of its own, so the reader
    /// is boxed too (ADR 0027).
    #[error("'${0}' names a component with an error of its own, so this cannot be planned from it")]
    BoxedReferent(String),
    /// A reference given whole to a prop takes its value as it is, and its
    /// type is a text where the prop's is not, or the other way round: a
    /// `<textInput bindValueTo="$n"/>` of a number (ADR 0076 §4, ADR 0105).
    /// What a conversion would make of it is not run there.
    #[error(
        "`${referent}` is {have}, and the `{prop}` of a <{tag}> takes {want}: it is not converted here, so it is refused"
    )]
    ValueDoesNotFit {
        /// The reference, as written.
        referent: String,
        /// Its type, in an author's words ("a `<number>`").
        have: Box<str>,
        /// Whether that is a list, where the prop takes one value.
        list: bool,
        /// Whether the prop takes a text.
        wants_text: bool,
        /// The prop it is given to.
        prop: &'static str,
        /// The tag of the component whose prop that is.
        tag: &'static str,
        /// The prop's type, in an author's words.
        want: Box<str>,
    },
    /// A reference supplies a prop with a different number of cells than the prop
    /// takes.
    #[error(
        "prop '{prop}' of <{component_type}> expects {expected} cell(s) but the reference supplies {got}"
    )]
    ArityMismatch {
        /// The tag of the component whose prop is supplied.
        component_type: String,
        /// The prop.
        prop: String,
        /// The cells the prop takes.
        expected: usize,
        /// The cells the reference supplies.
        got: usize,
    },
    /// An index right after an answer's record of several responses, which
    /// are reached by name (ANSWERS-1.2): it names nothing.
    #[error(
        "'${path}' indexes an answer's responses, a record reached by name: name the input, as $a.{record}.mi"
    )]
    ResponsesByIndex {
        /// The path, without its `$`.
        path: String,
        /// The record's name (`submittedResponses`).
        record: String,
    },
    /// An attribute that takes a number holds no number (text that is no
    /// number, a blank) or a number out of its range; one that takes a
    /// reference holds something else.
    #[error("attribute '{attr}' cannot be '{text}': it takes a number or a reference")]
    BadValue {
        /// The attribute.
        attr: String,
        /// Its text, or the value it came to.
        text: String,
    },
    /// An attribute that needs a value is written empty (`<repeat for="">`):
    /// an error at the tag, which makes nothing (DIAGNOSTICS-2.8).
    #[error(
        "The `{attr}` attribute is empty, and it needs a value. Write one, as `{attr}=\"…\"`, or remove the attribute."
    )]
    EmptyAttribute {
        /// The attribute.
        attr: String,
    },
    /// An attribute that takes a reference holds a value written in place
    /// (`bindValueTo="3"`).
    #[error("attribute '{attr}' cannot be '{text}': it takes a reference, such as `$x`")]
    BadReference {
        /// The attribute.
        attr: String,
        /// Its text.
        text: String,
    },
    /// An attribute that takes a count, a number not below 0, holds one
    /// below it, or one that takes letters holds something else: the
    /// element is made as if it were not written (DIAGNOSTICS-2.8, #3798).
    #[error("{attr}=\"{text}\" is not {wanted}{}", wanted.outcome(attr))]
    BadParameter {
        /// The attribute.
        attr: String,
        /// Its text, as written.
        text: String,
        /// What it takes.
        wanted: Wanted,
    },
    /// An attribute that takes one of a few keywords holds another: the
    /// element is made as if it were not written (DIAGNOSTICS-2.8).
    #[error(
        "{attr}=\"{text}\" is not one of the values {attr} takes ({allowed}), so the tag is made as if {attr} were not written"
    )]
    BadKeyword {
        /// The attribute.
        attr: String,
        /// Its text, as written.
        text: String,
        /// The keywords it takes.
        allowed: String,
    },
    /// A `<clampNumber>` or `<clampFunction>` whose `lowerValue` is above its
    /// `upperValue`, as the DoenetML shows them (written as numbers, or their
    /// defaults 0 and 1): no value is between them, so it is not made
    /// (clampNumber.impossible, clampFunction.impossible, DIAGNOSTICS-1.2).
    #[error("<{tag}> lowerValue={lower} is above upperValue={upper}, so no value is between them")]
    ClampEmptyRange {
        /// Its tag.
        tag: &'static str,
        /// Its lower bound, as a number.
        lower: String,
        /// Its upper bound, as a number.
        upper: String,
    },
    /// A `<wrapNumberPeriodic>` or `<wrapFunctionPeriodic>` whose
    /// `lowerValue` is not below its `upperValue`, as the DoenetML shows
    /// them: no period to wrap into, so it is not made
    /// (wrapNumberPeriodic.impossible, wrapFunctionPeriodic.impossible,
    /// DIAGNOSTICS-1.2).
    #[error(
        "<{tag}> lowerValue={lower} is not below upperValue={upper}, so nothing can be wrapped between them"
    )]
    WrapEmptyRange {
        /// Its tag.
        tag: &'static str,
        /// Its lower bound, as a number.
        lower: String,
        /// Its upper bound, as a number.
        upper: String,
    },
    /// A slider whose literal `from` is above its literal `to`: it takes
    /// no value, so it is not made (#4261, DIAGNOSTICS-1.2).
    #[error("<slider> from=\"{from}\" is above to=\"{to}\", so it takes no value")]
    SliderEmptyRange {
        /// Its `from`, as a number.
        from: String,
        /// Its `to`, as a number.
        to: String,
    },
    /// An attribute that takes a literal number holds text that is no
    /// number: the element is made as if it were not written
    /// (DIAGNOSTICS-2.8).
    #[error("Invalid value `{text}` for attribute `{attr}`, ignoring it")]
    BadNumber {
        /// The attribute, as written.
        attr: String,
        /// Its text, as written.
        text: String,
    },
    /// A function's variable written as what is no symbol (`variables="2"`):
    /// the variable is as if not written (DIAGNOSTICS-2.8).
    #[error("Invalid value of a variable: `{text}` (in `{attr}`)")]
    BadVariable {
        /// The attribute, as written.
        attr: String,
        /// The entry, as written.
        text: String,
    },
    /// A `domain` written as what is not the intervals it takes: the
    /// function is made as if it were not written (DIAGNOSTICS-2.8).
    #[error("{message}")]
    BadDomain {
        /// The attribute, as written.
        attr: String,
        /// What is wrong, and what the function is made with.
        message: String,
    },
    /// A style attribute holds a value it can't take (a marker shape
    /// that is none, an opacity past 1, text that is no color): the
    /// style keeps its own value (DIAGNOSTICS-2.8).
    #[error(
        "{attr}=\"{text}\" can't be read: {attr} takes {takes}, so the style's own {attr} is used"
    )]
    BadStyleValue {
        /// The attribute, as written.
        attr: String,
        /// Its text, as written.
        text: String,
        /// What it takes.
        takes: String,
    },
    /// A size that can't be read or is negative (`width="abc"`): the
    /// element is made as if it were not written (textInput.size,
    /// DIAGNOSTICS-2.8).
    #[error(
        "{attr}=\"{text}\" is no size: a size is a number of pixels (`300px` or `300`), a percentage (`50%`), or a length in `in`, `cm`, `mm`, `pt` or `em`, and not negative; the default is used"
    )]
    BadSize {
        /// The attribute.
        attr: String,
        /// Its text, as written.
        text: String,
    },
    /// A side by side's width or margin that is no percentage, a length
    /// included: read as not written (`sideBySide.widths`, #5284).
    #[error(
        "{attr}=\"{text}\" is no percentage: {attr} takes percentages, such as `40%`, so the tag is made as if {attr} were not written"
    )]
    BadPercentage {
        /// The attribute.
        attr: String,
        /// Its text, as written.
        text: String,
    },
    /// Values depend on each other in a loop, at load or in a later build.
    #[error("Circular dependency involving component '{0}'.")]
    Cycle(String),
    /// [`Error::Cycle`], marked at each reference written on the loop and
    /// boxing each component on it (NAMES-1.7, DIAGNOSTICS-2.4, 2.5).
    #[error("Circular dependency involving component '{label}'.")]
    CycleAt {
        /// The component the cycle is named by.
        label: String,
        /// The references' macro nodes, each an error.
        marks: Vec<crate::dast::NodeId>,
        /// The other components on the loop, boxed with the one it names.
        boxes: Vec<crate::dast::NodeId>,
    },
    /// A reference's index has a form the core cannot plan.
    #[error(
        "index in '${0}' is not supported: a repeat, collect or point list takes a literal integer, an iteration index name (plus or minus a literal) or one reference to a cell; a point's coordinates and a list's points take a literal integer or one reference to a cell"
    )]
    DynamicIndex(String),
    /// A reference's index is not a number. One that is a number but names
    /// no entry reads the missing value instead (ADR 0041).
    #[error("'${0}' names nothing: an index is a number, or a reference to one")]
    BadIndex(String),
    /// A literal index below 1 (DIAGNOSTICS-2.7).
    #[error("'${0}' names nothing: an index counts from 1")]
    IndexBelowOne(String),
    /// A literal index past an end the DoenetML fixes (DIAGNOSTICS-2.7).
    #[error("'${0}' names nothing: the index is past the end")]
    IndexPastEnd(String),
    /// A coordinate by its name, past the ones the DoenetML gives a point
    /// (`$P.z` of `<point name="P">(1,2)</point>`): it names nothing.
    #[error("'${written}' names nothing: the last coordinate there is number {dims}")]
    NoCoordinate {
        /// The reference, as written without its `$`.
        written: String,
        /// How many coordinates there are.
        dims: usize,
    },
    /// A reference indexes a component that is neither a repeat nor a collect.
    #[error(
        "'${0}' is indexed where there are no entries: only a list, a point or a vector, a math holding several, a repeat, a collect or a select can be indexed"
    )]
    NotIndexable(String),
    /// An index after a component that makes nothing to select
    /// (`$sec[2]` of a `<section>`, NAMES-1.3, #3045).
    #[error(
        "`{reference}`: an index cannot select anything in this `<{tag}>`. An index selects among what a component makes, such as the entries of a list or the iterations of a repeat, not among the children of a component. To refer to a child, give it a name and write that name after a `.`."
    )]
    IndexSelectsNothing {
        /// The reference, as written.
        reference: String,
        /// The tag of what it indexes.
        tag: String,
    },
    /// A sort of a group holding several components, which has nothing to
    /// be compared by (LISTS-2.5).
    #[error(
        "`<{component}>` can't compare a `<group>` of {count} components. To sort its components, sort a `<collect>` of them (`<collect componentType=\"{first}\" from=\"$g\"/>` of a group `g`), or write them in the `<{component}>` without the group."
    )]
    SortOfGroup {
        /// The sort's tag.
        component: String,
        /// How many components the group holds.
        count: usize,
        /// The tag of the first of them.
        first: String,
    },
    /// An index into a wrapper holding several components: a group
    /// (`$g[2]`), or an iteration of a repeat (`$r[1][2]`). It has no
    /// entries, so the index names nothing, an error that says to name the
    /// component (LISTS-2.4, DIAGNOSTICS-2.7, #3811, #4713).
    #[error(
        "'${written}' names nothing: {} `<{tag}>` holds {count} components, and an index does not pick one of them. Name the component you mean, as in '${}.{}'", if *.iteration { "an iteration of the" } else { "the" }, before_index(.written), .child.as_deref().unwrap_or("x")
    )]
    IndexIntoSeveral {
        /// The reference as written.
        written: String,
        /// The tag of the group, or of the repeat an iteration of which it
        /// is.
        tag: String,
        /// Whether an iteration of a repeat holds them.
        iteration: bool,
        /// How many components it holds.
        count: usize,
        /// The name of the one the index would pick: none where that has
        /// none.
        child: Option<String>,
    },
    /// An index on a component whose entries are reached through a prop
    /// (`$s[1]` of a spreadsheet, whose cells are `$s.cells`): it names
    /// nothing, a warning (NAMES-1.3, `doenet-w0182`).
    #[error(
        "'${0}' indexes a <{1}>, whose entries are reached through '{2}': write '${3}.{2}[…]'; it names nothing"
    )]
    IndexThroughProp(String, String, String, String),
    /// A literal index that names none of the entries its referent is
    /// written with: the reference can never give anything (DIAGNOSTICS-2.7; a
    /// well-formedness check, ADR 0105 §3).
    #[error("'${display}[{entry}]' can never give anything: {referent} {has}")]
    NoEntry {
        /// The reference as written, before the index.
        display: String,
        /// The entry it asks for.
        entry: i64,
        /// What it indexes, as written.
        referent: String,
        /// How many entries that has.
        has: Holds,
    },
    /// A reference names one iteration of a repeat whose template has several
    /// component children, without naming which.
    #[error("'${0}' names an iteration with {1} component children, so it needs a child name")]
    AmbiguousIteration(String, usize),
    /// Several errors about one element, each at its own attribute, the
    /// element boxed once (DIAGNOSTICS-2.3: each is reported where it is
    /// written). Never empty; it reads as its first.
    #[error("{}", .0[0])]
    Several(Vec<Error>),
    /// A `<functionIterates>` that can make no iterates (no `numIterates`,
    /// no `function`), or whose function and initial value disagree in
    /// size (#4299): it is built all the same, with no iterates or blank
    /// ones (DIAGNOSTICS-2.8).
    #[error("{message}")]
    IteratesCannot {
        /// What is wrong.
        message: String,
        /// The values of the entry's message.
        args: Vec<(&'static str, String)>,
    },
    /// A `<functionIterates>` whose function has as many inputs as outputs
    /// it doesn't: `doenet-w0056`, as an error (#4299).
    #[error(
        "the function has {inputs} inputs and {outputs} outputs, so it can't be iterated: each iterate is a blank"
    )]
    IteratesSizes {
        /// The function's inputs.
        inputs: usize,
        /// Its outputs.
        outputs: usize,
    },
    /// `error`, about attribute `attr` of the element it is reported at:
    /// a viewer marks that attribute (DIAGNOSTICS-1.1). Its code and its
    /// message are `error`'s.
    #[error("{error}")]
    AtAttr {
        /// The attribute's name, as written.
        attr: String,
        /// What is wrong with it.
        error: Box<Error>,
    },
    /// `error`, which boxes the element it fails in but is marked at the
    /// node inside it that causes it: a reference that names nothing
    /// (DIAGNOSTICS-2.7), an input that is all a value tag holds
    /// (REFERENCES-1.11).
    #[error("{error}")]
    AtNode {
        /// The node it is marked at.
        mark: crate::dast::NodeId,
        /// What is wrong there.
        error: Box<Error>,
    },
    /// A `<collect>`'s `componentType` is not a known tag.
    #[error("{}", collect_type_unknown(.0))]
    BadCollectType(String),
    /// A `<collect>` lacks its `from` reference or its `componentType`.
    #[error("A `<collect>` needs a `from` reference and a `componentType`.")]
    BadCollect,
    /// A `<callAction>` names an action its target's tag does not have,
    /// where the DoenetML decides the tag: an action that can never act
    /// (ACTIONS-1.5).
    #[error(
        "Cannot call {action} on component `{reference}`: a <{tag}> has no action of that name"
    )]
    NoSuchAction {
        /// The action named.
        action: String,
        /// The target, as the author wrote it.
        reference: String,
        /// The target's tag.
        tag: String,
    },
    /// Math text in the source, or typed into a `<mathInput>`, does not parse or
    /// has the wrong number of entries.
    #[error("cannot parse math '{text}': {reason}")]
    BadMath {
        /// The math text.
        text: String,
        /// Why it does not parse.
        reason: String,
    },
    /// `$$s` with no inputs after it: `$$` calls a function at the inputs in
    /// the parentheses after it, so one with none evaluates nothing
    /// (NAMES-1.3, #5118). Holds the reference as written.
    #[error(
        "'{0}' evaluates nothing: $$ calls a function at the inputs in parentheses after it, as $$f(2); a value is named with one $"
    )]
    EvaluatesNothing(String),
    /// The source (or saved state) uses something this core does not implement,
    /// such as a tuple too long or a `<selectFromSequence>` of letters.
    #[error("unsupported: {0}")]
    Unsupported(String),
    /// As [`Unsupported`](Self::Unsupported), one an author meets often
    /// enough that its catalog entry advises: `reason` picks the advice.
    #[error("unsupported: {message}")]
    UnsupportedFor {
        /// The branch of the entry `not-supported-yet`.
        reason: &'static str,
        /// What is refused, in the core's words.
        message: String,
    },
    /// As [`Banned`](Self::Banned), with the branch of the entry
    /// `not-allowed-here` that advises.
    #[error("not allowed: {message}")]
    BannedFor {
        /// The branch of the entry.
        reason: &'static str,
        /// What is refused, in the core's words.
        message: String,
    },
    /// A `<select>` without replacement that is to pick more than it has.
    #[error(
        "numToSelect={wanted} is more than the {options} options of a <select> without replacement"
    )]
    TooFewOptions {
        /// How many it is to pick.
        wanted: usize,
        /// How many options it has.
        options: usize,
    },
    /// A point's constraint or attraction written with no object
    /// (`<constrainTo/>`): an error at it, and the point is made without
    /// it (DIAGNOSTICS-2.5, #4240).
    #[error(
        "`<{0}>` has no object to constrain the point to, so it is left out. Write the object in it, such as `<{0}>$line</{0}>`."
    )]
    NoConstraintObject(String),
    /// An item of a list, a sort or a shuffle that would make a list of
    /// lists (`cells-list-of-lists`, LISTS-2.11): a `<group>` holding a list
    /// or a collection, or a `<group>` of several where the entries are
    /// values. The item shows the blank.
    #[error(
        "Lists of lists aren't supported yet: this `<group>` holds several values, so it can't be one item of the list. Write the list, or the values, without the `<group>`."
    )]
    ListOfLists,
    /// A conditional among a list's items, a case of which holds several
    /// values (`cells-list-of-lists`, LISTS-2.4, LISTS-2.11). The item shows
    /// the blank.
    #[error(
        "Lists of lists aren't supported yet: a case of this `<conditionalContent>` holds several values, so it can't be one item of the list. Write them in a `<list>` in the case."
    )]
    CaseOfSeveral,
    /// One iteration of a repeat whose iterations each hold several
    /// values, named among a list's items (`cells-list-of-lists`,
    /// LISTS-2.4, LISTS-2.11). The item shows the blank.
    #[error(
        "Lists of lists aren't supported yet: this iteration holds several values, so it can't be one item of the list. Write the iteration's values in a `<list>`, or name one of them."
    )]
    IterationOfSeveral,
    /// An input written as an item of a list, a sort or an operator, which
    /// reads its children as values (`doenet-e0100`, REFERENCES-1.11): an
    /// input is shown where it is written. The item shows the blank.
    #[error(
        "This `<{input}>` is an input, which is shown where it is written, but the `<{tag}>` it is written in {}. Write the `<{input}>` outside the `<{tag}>` with a name, such as `<{input} name=\"x\"/>`, and put `$x`, its value, in the `<{tag}>`.",
        input_unusable(tag).1
    )]
    InputNotShown {
        /// The input's tag.
        input: String,
        /// The tag it is written in.
        tag: String,
    },
    /// A `copy` read as a value whose source holds an input (`doenet-e0100`,
    /// REFERENCES-1.11, COPIES-1.1): the input is a new one written there.
    #[error(
        "This `<{copy_tag} {attribute}>` pastes its source's `<{input}>` here as a new input, which is shown where it is written, but the `<{tag}>` it is in {}. To use the input's value there, put a reference to the input, such as `$x` for a `<{input} name=\"x\"/>`, in place of the copy.",
        input_unusable(tag).1
    )]
    PastedInputNotShown {
        /// The input's tag.
        input: String,
        /// The tag that reads the copy.
        tag: String,
        /// The copy's tag.
        copy_tag: String,
        /// `copy` or `copyWithState`, as written.
        attribute: &'static str,
    },
    /// A comma outside brackets in a type's one math value, its content or
    /// an attribute (`doenet-e0098`, LISTS-1.7): the message says what to write
    /// instead (`one_value::comma_message`).
    #[error("{0}")]
    MathCommas(String),
    /// Places that each take their type from the next, in a cycle (ADR
    /// 0076 §4): the chain.
    #[error("The type of this depends on itself, so it can't be decided. It depends on: {0}")]
    TypeCycle(String),
    /// A cell of a spreadsheet by its address, read before the
    /// spreadsheet's grid is made (a container copy, `<cell
    /// extend="$s.cells[2][1]"/>`): tried again once the grids are made,
    /// and refused as unsupported if still not known.
    #[error("{0}")]
    NoGridYet(String),
    /// A field of an answer's responses naming none of them
    /// (`doenet-e0101`, ANSWERS-1.2).
    #[error("'${0}' names no response of the answer: name an input it records")]
    NoResponse(String),
    /// An answer's one response named where it has several
    /// (`doenet-e0102`, ANSWERS-1.2).
    #[error(
        "'${0}' names the one response of an answer that has several: name the input, as $a.submittedResponses.mi"
    )]
    SeveralResponses(String),
    /// A place whose chain of "same as" places ends at types that are no
    /// one type (ADR 0076 §4): the chain and the types.
    #[error("{chain}, which are of more than one type ({types}): give them one type")]
    TypeChainSeveral {
        /// The chain, as an author reads it.
        chain: String,
        /// The types at its end.
        types: String,
    },
    /// A `<list>`, `<sort>` or `<shuffle>` whose items share no type
    /// (`doenet-e0076`, LISTS-2.5).
    #[error("a <{tag}> of items of more than one type: {kinds}")]
    ListKindsMix {
        /// The element's tag.
        tag: String,
        /// The types its items have, as named for an author.
        kinds: String,
        /// The values that fill the code's message, where they are known:
        /// boxed, as most are none.
        args: Box<Vec<(&'static str, String)>>,
    },
    /// A `<list type>` naming no type of list (`doenet-e0099`).
    #[error("{}", list_type_unknown(.0))]
    ListTypeUnknown(String),
    /// An action whose target can never take a change, as the DoenetML
    /// alone shows: fixed, or computed with no way back (#4120,
    /// ACTIONS-1.2): an error at load, boxing the action.
    #[error(
        "this <{tag}> can never act: its target{} can never take a change (it is fixed, or computed with no way back, as a sum of two values or a <sort>'s values are)",
        target.as_ref().map(|t| format!(" `{t}`")).unwrap_or_default()
    )]
    ActionNeverActs {
        /// The action's tag.
        tag: String,
        /// Its target as written (`$l`), when it writes one.
        target: Option<String>,
    },
    /// An `<atom>`'s or an `<ion>`'s `symbol` or `atomicNumber` that names
    /// no element of the periodic table (#5521): an error at the
    /// attribute, boxing the tag (DIAGNOSTICS-2.8).
    #[error(
        "`{attr}=\"{text}\"` names no element of the periodic table, so the <{tag}> is of none. Write an element's symbol, such as `Cl`, or its atomic number, a whole number from 1 to 118."
    )]
    NoElement {
        /// The tag.
        tag: String,
        /// The attribute.
        attr: String,
        /// What it holds, as written.
        text: String,
    },
    /// A tag written without an attribute it can't work without
    /// (DIAGNOSTICS-2.1, #5235): an error at the tag, boxing it.
    #[error("<{tag}> needs `{attr}`: {why}")]
    MissingAttribute {
        /// The tag.
        tag: String,
        /// The attribute it needs.
        attr: String,
        /// What it can't do without it.
        why: String,
    },
    /// An action the DoenetML shows can never act, for the reason given
    /// (#4120, ACTIONS-1.3, ACTIONS-1.6): an error at load, boxing it.
    #[error("this <{tag}> can never act: {why}")]
    ActionCannotAct {
        /// The action's tag.
        tag: &'static str,
        /// Why it can't, and what to write instead.
        why: String,
        /// The `reason` of the entry's message.
        reason: &'static str,
        /// The entry's other values.
        args: Vec<(&'static str, String)>,
    },
    /// An `<updateValue type>` that disagrees with its target's type
    /// (`doenet-e0096`): the target's is used.
    #[error(
        "This `<updateValue>` has `type=\"{written}\"`, but its `target` is a `<{target_tag}>`, so `newValue` is read as a `{ty}`. The `type` is ignored: remove it."
    )]
    UpdateValueTypeDisagrees {
        /// The `type` as written, trimmed.
        written: String,
        /// The tag the target is written with.
        target_tag: String,
        /// The target's type, which `newValue` is read as.
        ty: String,
    },
    /// A select's options name a variant in a number of options other than
    /// it picks (`doenet-e0032`, ADR 0085).
    #[error(
        "Invalid variant name for select.  Variant name {variant} appears in {options} options but number to select is {num_to_select}."
    )]
    SelectVariantOptionCount {
        /// The variant name, as the options write it.
        variant: String,
        /// How many options name it.
        options: usize,
        /// How many options the select picks.
        num_to_select: u32,
    },
    /// Some of a select's options name the variants they are picked for,
    /// and none names this one of the section's (`doenet-e0033`, ADR 0085).
    #[error(
        "Some variants are specified for select but no options are specified for possible variant name: {0}."
    )]
    SelectVariantWithoutOptions(String),
    /// A select's option names a variant the section does not have
    /// (`doenet-e0034`, ADR 0085).
    #[error("Variant name {0} that is specified for select is not a possible variant name.")]
    SelectVariantNotPossible(String),
    /// Saved state handed to the core was written by another minor
    /// release of the core, or a later patch of its own; an earlier patch's
    /// or its own restores (ADR 0148).
    #[error(
        "saved state from core release {saved}, of another minor release or a later patch, cannot be restored by release {core}"
    )]
    OtherRelease {
        /// The release that wrote the state.
        saved: String,
        /// This core's release.
        core: String,
    },
    /// An attribute read as written when the document loads holds a
    /// reference (`sortByProp="$p"`, `selectMultiple="$b"`): an error at the
    /// attribute (ATTRIBUTES-1.2, TYPES-2.5).
    #[error(
        "The attribute `{attr}` can't be written with a reference: it is read when the document loads, before references are. Write its value as text."
    )]
    AttributeWrittenAsReference {
        /// The attribute, as declared.
        attr: String,
    },
    /// The source uses a form the core forbids by design, such as copying a whole
    /// `<select>` or an index after an interface name.
    #[error("not allowed: {0}")]
    Banned(String),
    /// The document would be larger than the core builds: more components
    /// or cells than its size budget (`limits::MAX_COMPONENTS`,
    /// `limits::MAX_CELLS`), from a repeat of many iterations, at load or
    /// at a count a student asks for. The message names the repeat and the
    /// size.
    #[error("{0}")]
    TooLarge(String),
    /// A graph's minimum and maximum written equal, on axis `x`, `y` or
    /// `both`: no range to draw, an error at the graph, a box in its place
    /// (graph.crossed-bounds, DIAGNOSTICS-2.1, #4079). Or a
    /// `<subsetOfRealsInput>`'s ends, for `line`.
    #[error("{} equal: there is {} to draw", match *.0 { "line" => "this input's `xMin` and `xMax` are", "x" => "this `<graph>`'s `xMin` and `xMax` are", "y" => "this `<graph>`'s `yMin` and `yMax` are", _ => "this `<graph>`'s `xMin` and `xMax`, and its `yMin` and `yMax`, are" }, if *.0 == "line" { "no line" } else { "no range" })]
    GraphBoundsEqual(&'static str),
    /// A build after the load hit an error the load's checks should have caught
    /// (a core bug).
    #[error(
        "a build after the load found an error the load did not report, which the core must never let happen: {0}"
    )]
    Unchecked(String),
    /// Compiling planned an element it then cannot build (a core bug).
    #[error("the core planned an element it cannot build (a core bug): {0}")]
    Internal(String),
    /// A reference reached a container copy whose clones outlining has not
    /// made yet. Never reported, but as a core bug.
    #[error("a container copy's clones were read before outlining made them (a core bug)")]
    AwaitsClones {
        /// The template that holds the container copy.
        template: u32,
        /// The container copy's element in that template.
        elem: u32,
    },
    /// A load-time choice reads a value a student can change (ADR 0037):
    /// with what it reaches, `doenet-e0070` at the attribute (CHOICES-2.3),
    /// as the current core words it.
    #[error("{}", choice_not_constant(.0))]
    ChoiceNotConstant(Box<ChoiceNotConstant>),
    /// A `<selectFromSequence>` whose literal sequence holds fewer values
    /// than it selects (`doenet-e0036`, as the current core words it,
    /// CORE-REQUESTS row 98).
    #[error("Cannot select {need} values from a sequence of length {length}.")]
    SelectTooFewValues {
        /// How many it selects.
        need: f64,
        /// How many values the sequence holds.
        length: f64,
    },
    /// A parameter of a load-time choice whose range the load can't
    /// analyse (`$a^2`): `doenet-e0074` at the attribute, quoting `part`,
    /// what it can't analyse (CHOICES-2.6, #3163).
    #[error(
        "`{attr}` of `<{tag}>` reads {}, which DoenetML can't analyse to show that the selection can always be made. A parameter can be a literal; a reference to one value another random selection selects, a repeat's index or value, a module attribute, or a `<number>`, `<integer>` or `<math>` of these; and these combined with `+`, `-`, `*`, `/`, `min`, `max`, `abs`, `floor`, `ceil` and `round`.",
        match within.as_deref() {
            Some((reference, tag)) => format!("`{reference}`, a `<{tag}>` holding `{part}`"),
            None => format!("`{part}`"),
        }
    )]
    ChoiceNotAnalysable {
        /// The choice's tag.
        tag: String,
        /// The parameter's attribute.
        attr: String,
        /// What it can't analyse, as written.
        part: String,
        /// The `<number>` or `<math>` that is in, where it is in one: the
        /// reference to it, as written, and its tag.
        within: Option<Box<(String, String)>>,
    },
    /// A load-time choice whose parameter reads a text another selection
    /// picks, which is no number for some pick: it can't be made in every
    /// variant, an error at the choice (CHOICES-2.5, #5426).
    #[error("<{tag}> can't always select as written: when {when}, `{attr}` isn't a number")]
    ChoiceNotANumber {
        /// The choice's tag.
        tag: String,
        /// The parameter.
        attr: String,
        /// The pick that makes it no number, such as "`$x` = x".
        when: String,
    },
    /// A load-time choice that some draw or some scope could not make
    /// (ADR 0014, ADR 0037).
    #[error("<{tag}>: {reason}")]
    ChoiceDomain {
        /// The choice's tag.
        tag: String,
        /// Why the choice cannot be made.
        reason: String,
        /// The values of its parameters for which it can't be shown to be
        /// made, such as "`from` ∈ [1, 3], `to` = 5", in no language.
        when: String,
        /// Where every parameter is one number, how many values it has to
        /// select from, and how many it selects.
        left: Option<(f64, f64)>,
    },
    /// A sampler's or a selection's parameters, written as literals,
    /// describe no distribution: an error at the attribute that makes
    /// them so, or at the tag for a required one left out; what it draws
    /// and its moments are blanks (DIAGNOSTICS-2.1, 2.2, 2.5; #3938).
    #[error("{message}")]
    UnusableParameters {
        /// The current core's code for the situation.
        code: &'static str,
        /// The attribute at fault, when it is written.
        attr: Option<String>,
        /// What is wrong, and what the parameters must be.
        message: String,
        /// The values that fill the code's message, each as `message`
        /// writes it (`not-set` for a parameter not written, as the
        /// current core sends it).
        args: Vec<(&'static str, String)>,
    },
    /// A `copyWithState` writes an attribute a draw depends on (ADR 0056):
    /// it keeps its referent's random choices, so it cannot draw again.
    #[error(
        "copyWithState keeps the random choices of '${referent}', so it cannot give `{attr}`, which decides them; use copy to draw again"
    )]
    CopyWithStateRedraws {
        /// The referent, as written.
        referent: String,
        /// The attribute written.
        attr: String,
    },
    /// A `copyWithState` adds children a draw chooses among (ADR 0056).
    #[error(
        "copyWithState keeps the random choices of '${referent}', so it cannot add options to choose among; use copy to draw again"
    )]
    CopyWithStateAddsOptions {
        /// The referent, as written.
        referent: String,
    },
    /// A reference names, through a `<select>` or `<conditionalContent>`,
    /// a name some branch lacks (`doenet-e0093`, CHOICES-1.5): an error at
    /// the reference.
    #[error("`{written}` can't be used: {reason}")]
    NameMissingInBranch {
        /// The reference, as written (`$cc.x[1].value`).
        written: Box<str>,
        /// The choice, as labelled for authors.
        choice: String,
        /// The interface name.
        name: String,
        /// Which branch lacks it, and why that is an error, as the current
        /// core says it.
        /// A `Box<str>`, as `written` is, to keep every `Error` short
        /// (`an_error_is_no_longer_than_104_bytes`).
        reason: Box<str>,
        /// The reference, as written, the error is marked at.
        mark: crate::dast::NodeId,
        /// The values that fill the code's message, where they are known:
        /// boxed, as most are none.
        args: Box<Vec<(&'static str, String)>>,
    },
    /// A reference that reads an answer's responses, whose types what is
    /// written doesn't decide: of more than one type, in places known only
    /// as the document runs (`doenet-e0091`, TYPES-2.3): an error at the
    /// reference.
    #[error(
        "`{written}` reads an `<answer>`'s responses, but which response is of which type isn't decided by what is written: they are of more than one type, and how many there are, or in what order, is known only once the document runs. Read the input or component that gives the response instead, or give the responses one type."
    )]
    ResponseTypesUndecided {
        /// The reference, as written (`$ans`).
        written: String,
        /// The reference, as written, the error is marked at.
        mark: crate::dast::NodeId,
    },
    /// A reference names, through a `<select>` or `<conditionalContent>`,
    /// a name whose type differs between branches (`doenet-e0094`,
    /// CHOICES-1.5): an error at the reference.
    #[error("`{written}` can't be used: {reason}")]
    NameTypeChangesWithBranch {
        /// The reference, as written (`$cc.x[1].value`).
        written: Box<str>,
        /// The choice, as labelled for authors.
        choice: String,
        /// The interface name.
        name: String,
        /// Which branches give it which types, and why that is an error.
        /// A `Box<str>`, as `written` is, to keep every `Error` short
        /// (`an_error_is_no_longer_than_104_bytes`).
        reason: Box<str>,
        /// The reference, as written, the error is marked at.
        mark: crate::dast::NodeId,
        /// The values that fill the code's message, where they are known:
        /// boxed, as most are none.
        args: Box<Vec<(&'static str, String)>>,
    },
    /// A tag that makes its content itself (a `<repeat>`) made from what
    /// a choice shows, which is no one such tag written in the source
    /// (`doenet-e0071`, #3840, #4584).
    #[error(
        "A `<{tag}>` makes its content itself, so it can be made only from another `<{tag}>`, and `{written}` isn't one. To show it as it is, write `{written}`."
    )]
    OnlyFromItsTag {
        /// The tag made (`repeat`).
        tag: String,
        /// The reference, as written (`$cc[1]`).
        written: String,
    },
    /// An index after a `<conditionalContent>` whose cases do not each
    /// hold one component of one type (`doenet-e0095`, CHOICES-1.8): an
    /// error at the reference, decided at load whatever is shown.
    #[error("`{written}` can't be used: {reason}")]
    IndexIntoBranches {
        /// Its code: `doenet-e0095`, or `doenet-w0191` for a property or an
        /// index after what several components may stand in.
        code: &'static str,
        /// The reference, as written (`$cc[2]`).
        written: String,
        /// Which cases hold what, and what to do.
        reason: String,
        /// The reference, as written, the error is marked at.
        mark: crate::dast::NodeId,
        /// The values that fill the code's message, where they are known:
        /// boxed, as most are none.
        args: Box<Vec<(&'static str, String)>>,
    },
    /// A property after a `<group>` or an iteration that holds several
    /// components, which stands for none of them (LISTS-2.4, #4514).
    #[error("`{written}` names nothing: {reason}")]
    PropertyAfterSeveral {
        /// The reference, as written (`$g.x`).
        written: String,
        /// How many components it holds, and what to write.
        reason: String,
        /// The values that fill the code's message, as the current core
        /// sends them.
        args: Vec<(&'static str, String)>,
    },
    /// A reference uses an interface name of a `<select>` or
    /// `<conditionalContent>` that not every branch has, with one type.
    #[error("'{name}' is not in the branch interface of '{choice}': {reason}")]
    NotInInterface {
        /// The choice, as labelled for authors.
        choice: String,
        /// The interface name.
        name: String,
        /// Which branch lacks it, or gives it another type.
        reason: String,
        /// Whether every branch has it, with types that differ
        /// (`doenet-e0094`), rather than a branch lacking it
        /// (`doenet-e0093`).
        types_differ: bool,
        /// The values that fill the code's message but the reference,
        /// where they are known: boxed, as most are none.
        args: Box<Vec<(&'static str, String)>>,
    },
}

/// Its message, as shown: only a panic on an `Err` prints it. A derived one
/// would be 8 kB of the wasm.
impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

/// The core's result type, failing with [`enum@Error`].
pub type Result<T> = std::result::Result<T, Error>;

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Error {
        Error::Json(Arc::new(e))
    }
}

/// What an attribute takes that was given something else
/// ([`Error::BadParameter`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    /// A number not below 0.
    NotNegative,
    /// A number above 0.
    Positive,
    /// Letters, as a sequence of them starts or ends with.
    Letters,
    /// A whole number from the first to the second.
    Whole(usize, usize),
    /// A row's or a column's place.
    Place,
    /// The step of a sequence of letters.
    LetterStep,
    /// The length of a sequence of letters from one to another.
    LetterLength,
    /// Points whose coordinates are numbers.
    Points,
    /// One symbol, with or without a subscript.
    Symbol,
    /// The number of outputs a function's formula gives.
    Outputs(usize),
}

impl Wanted {
    /// What becomes of the element whose attribute `attr` it isn't.
    fn outcome(self, attr: &str) -> String {
        match self {
            Wanted::Symbol => String::new(),
            Wanted::Points => ", so the entries that aren't are ignored".into(),
            _ => format!(", so the tag is made as if {attr} were not written"),
        }
    }

    /// Its name in the message's entry.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Wanted::NotNegative => "notNegative",
            Wanted::Positive => "positive",
            Wanted::Letters => "letters",
            Wanted::Whole(..) => "whole",
            Wanted::Place => "place",
            Wanted::LetterStep => "letterStep",
            Wanted::LetterLength => "letterLength",
            Wanted::Points => "points",
            Wanted::Symbol => "symbol",
            Wanted::Outputs(_) => "outputs",
        }
    }
}

impl std::fmt::Display for Wanted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Wanted::NotNegative => "a number 0 or more",
            Wanted::Positive => "a number above 0",
            Wanted::Letters => "letters, such as `a` or `AB`",
            Wanted::Whole(least, most) => {
                return write!(f, "a whole number from {least} to {most}");
            }
            Wanted::Symbol => "one symbol, such as x or x_1",
            Wanted::Points => "a list of points whose coordinates are numbers",
            Wanted::Outputs(n) => return write!(f, "the number of its formula's outputs, {n}"),
            Wanted::Place => "a whole number from 1, or letters (A is 1)",
            Wanted::LetterStep => "a whole number other than 0, once rounded",
            Wanted::LetterLength => "a length that a whole step makes from `from` to `to`",
        })
    }
}

/// Why an input in `<tag>` can't be used (`doenet-e0100`,
/// REFERENCES-1.11): the branch of the catalog entry's `reason`, and its
/// words. Only an inline choice input's `<choice>` shows none.
pub(crate) fn input_unusable(tag: &str) -> (&'static str, &'static str) {
    match tag {
        "label" | "title" | "shortDescription" => (
            "names",
            "names something in a few words, so an input in it has no meaning",
        ),
        "ref" => (
            "link",
            "is the text of a link, clicked as a whole, so an input in it can't be used",
        ),
        "choice" => (
            "choice",
            "is a choice of an inline `<choiceInput>`, shown as text in its menu, so it can't show an input",
        ),
        _ => ("notShown", "doesn't show its children"),
    }
}

/// What [`Error::ChoiceNotConstant`] says, boxed to keep [`enum@Error`] small.
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceNotConstant {
    /// The choice's tag.
    pub tag: String,
    /// The attribute that makes the choice.
    pub attr: String,
    /// The attribute's text.
    pub text: String,
    /// What it reads that a student can change.
    pub reason: String,
    /// The reference in the attribute that reaches it, as written.
    pub reference: String,
    /// The tag of what it reaches that changes, when known.
    pub changeable: Option<String>,
    /// Whether that is a sampler, which draws again.
    pub sampler: bool,
}

/// The message of [`Error::ChoiceNotConstant`]: as `doenet-e0070` words it
/// when what changes is known, else with the reason.
fn choice_not_constant(c: &ChoiceNotConstant) -> String {
    let ChoiceNotConstant {
        tag,
        attr,
        text,
        reason,
        reference,
        changeable,
        sampler,
    } = c;
    let sampler = *sampler;
    const FROM: &str = "What a random selection chooses from must come from what the author wrote: literals, other random selections (not samplers), content that can't change, and a repeat's `indexName`.";
    match changeable.as_deref() {
        Some(c) if sampler => format!(
            "`{attr}` of `<{tag}>` reads `{reference}`, which reaches a `<{c}>`, a sampler, which draws again when what it reads changes or when it is resampled. {FROM}"
        ),
        Some(c) => format!(
            "`{attr}` of `<{tag}>` reads `{reference}`, which reaches a `<{c}>` that a reader can change. {FROM}"
        ),
        None => format!(
            "<{tag} {attr}=\"{text}\">: a load-time choice may read only values no student can change, and {reason}"
        ),
    }
}

/// Why a `<made>` can't be made from `$referent`, a `<from>`, and what to
/// write (DIAGNOSTICS-2.3): a group or a paragraph is no kind of value, so
/// it holds the reference.
fn not_made_from(referent: &str, from: &str, made: &str) -> String {
    use crate::components::ComponentType;
    use crate::components::types::TypeKind;
    let of = |ty: ComponentType, kind| ty.typing().is_some_and(|t| t.kind == kind);
    let value = ComponentType::from_tag(from).is_some_and(|t| of(t, TypeKind::Value));
    let holds = match ComponentType::from_tag(made) {
        Some(ty) if ty.plays(crate::components::Role::Group) => {
            format!(" To put it in a group, write `<{made}>${referent}</{made}>`.")
        }
        Some(ty) if value && crate::components::has_no_place_in_a_graph(ty) => {
            format!(" To show it in one, write `<{made}>${referent}</{made}>`.")
        }
        Some(ty) if of(ty, TypeKind::Content) => String::new(),
        _ => {
            return format!(
                "cannot extend a <{from}> (extend=\"${referent}\") as a <{made}>: a <{from}> is not a <{made}>, and this core cannot make one of it yet"
            );
        }
    };
    format!(
        "A `<{made}>` can't be made from `${referent}`, a `<{from}>`: a `<{from}>` keeps its kind when a tag is made from it.{holds} To show it as it is, write `${referent}`."
    )
}

/// Reference `written` before its last index.
pub(crate) fn before_index(written: &str) -> &str {
    written.rfind('[').map_or(written, |at| &written[..at])
}

/// How many things something an index reads into holds
/// ([`Error::NoEntry`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    /// It is one value.
    OneValue,
    /// Entries it is written with.
    Entries(usize),
    /// Items of a list or a collect.
    Items(usize),
    /// Iterations a repeat makes.
    Iterations(usize),
    /// Picks a select makes.
    Picks(usize),
}

impl Holds {
    /// How many.
    pub(crate) fn count(self) -> usize {
        match self {
            Holds::OneValue => 0,
            Holds::Entries(n) | Holds::Items(n) | Holds::Iterations(n) | Holds::Picks(n) => n,
        }
    }
}

impl std::fmt::Display for Holds {
    /// "has 2 entries", "makes no iterations".
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (verb, one, many) = match self {
            Holds::OneValue => return f.write_str("is one value, with no entries"),
            Holds::Entries(_) => ("has", "entry", "entries"),
            Holds::Items(_) => ("has", "item", "items"),
            Holds::Iterations(_) => ("makes", "iteration", "iterations"),
            Holds::Picks(_) => ("makes", "pick", "picks"),
        };
        match self.count() {
            0 => write!(f, "{verb} no {many}"),
            1 => write!(f, "{verb} 1 {one}"),
            n => write!(f, "{verb} {n} {many}"),
        }
    }
}

/// `, so `$name.prop` names nothing`, quoting the reference as written,
/// for a name an author wrote (DIAGNOSTICS-2.3); nothing for a component
/// with none (`<collect>#14`).
fn names_nothing(name: &str, prop: &str) -> String {
    let written = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-' || c == '.');
    if written {
        format!(", so `${name}.{prop}` names nothing")
    } else {
        String::new()
    }
}

/// The tag meant by `written`, no type a collect gathers.
pub(crate) fn collect_type_meant(written: &str) -> Option<&'static str> {
    written.eq_ignore_ascii_case("integer").then_some("number")
}

/// The message of [`Error::BadCollectType`] for `written`.
fn collect_type_unknown(written: &str) -> String {
    match collect_type_meant(written) {
        Some(meant) => format!(
            "A `<collect>` gathers no `{written}`s: write `componentType=\"{meant}\"`. Integers, numbers and maths are one type."
        ),
        None => format!("<collect> componentType '{written}' is not a known tag"),
    }
}

/// The message of [`Error::ListTypeUnknown`] for `written`: the types there
/// are, and the one meant where the tag tells (LISTS-2.8, DIAGNOSTICS-2.3).
fn list_type_unknown(written: &str) -> String {
    use crate::components::{ComponentType, types::TypeKind};
    let content = ComponentType::from_tag(written)
        .and_then(|ty| ty.typing())
        .is_some_and(|ty| ty.kind == TypeKind::Content);
    let meant = if written.eq_ignore_ascii_case("integer") {
        " Write `type=\"number\"`: integers, numbers and maths are one type."
    } else if content {
        " Write `type=\"content\"`: all content is one type."
    } else {
        ""
    };
    format!(
        "`type=\"{written}\"` names no type of list: a `<list>`'s `type` is one of \"math\", \"number\", \"text\", \"boolean\" and \"content\", or the tag of an object, such as `point` or `atom`.{meant} It is ignored, and the list's type is decided from what it holds."
    )
}

#[cfg(test)]
mod tests {
    /// An `Error` is as long as its longest variant, and a load holds many
    /// (about ten for each element of the perf gate's `refs` cases), so 8
    /// bytes more in one variant is 80 more for each element at the load's
    /// peak. A variant with more to say keeps it in a `Box` (or a
    /// `Box<str>` for a text that is not changed once made).
    #[test]
    fn an_error_is_no_longer_than_104_bytes() {
        assert!(
            std::mem::size_of::<super::Error>() <= 104,
            "Error is {} bytes",
            std::mem::size_of::<super::Error>()
        );
    }
}
