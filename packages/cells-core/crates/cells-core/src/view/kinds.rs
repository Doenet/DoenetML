//! How each component type stands in the flat DAST: as its children, as a
//! list of them, as a block, or not at all. The bridge's sets
//! (`contracts.ts`), by tag, looked up once per type.

use std::sync::OnceLock;

use crate::components::ComponentType;

/// Stands as its children, spliced into its parent's.
pub(crate) const TRANSPARENT: u8 = 1;
/// Shows what it produces as a list, items separated by commas, unless
/// `asList="false"` (LISTS-1.1); a `group` is a list only with `asList`.
pub(crate) const LIST_LIKE: u8 = 2;
/// A list whose items are the children of one scope (an iteration, a
/// pick) rather than single children.
pub(crate) const PER_SCOPE: u8 = 4;
/// Cannot sit in a list: one among a list's items turns the commas off.
pub(crate) const BLOCK: u8 = 8;
/// Has no view of its own.
pub(crate) const OMITTED: u8 = 16;
/// Stands as its children, but in text (out of a graph, a table, a
/// side-by-side or an input) in a span of its own carrying its id, as
/// DoenetViewer draws a list or a composite (`<span id="nl"><span
/// id="nl:1">…</span>, …</span>`): the user's decision on #4042.
pub(crate) const WRAPPED: u8 = 32;
/// Colors its words with its style where one is written on it or around
/// it (#4227): a value drawn in text whose contract sends no style.
pub(crate) const TEXT_STYLED: u8 = 64;
/// Cannot sit in a list either, but may draw a `<label>` of its own, which
/// a [`BLOCK`] does not: a slider, a shape.
pub(crate) const UNLISTED: u8 = 128;

/// The kinds of type `ty`, as bits.
pub(crate) fn kinds(ty: ComponentType) -> u8 {
    static BY_TYPE: OnceLock<Vec<u8>> = OnceLock::new();
    let table =
        BY_TYPE.get_or_init(|| ComponentType::ALL.iter().map(|t| of_tag(t.tag())).collect());
    table.get(ty as usize).copied().unwrap_or(0)
}

pub(crate) fn is(ty: ComponentType, kind: u8) -> bool {
    kinds(ty) & kind != 0
}

/// Whether a component of type `ty` shows its items separated by commas
/// (LISTS-1.1) unless `asList` says otherwise: the list-like tags, and a
/// `<list>` of components, whose tag is a group's.
pub(crate) fn shows_items(ty: ComponentType) -> bool {
    is(ty, LIST_LIKE) || ty.plays(crate::components::Role::ItemList)
}

fn of_tag(tag: &str) -> u8 {
    let mut k = 0;
    if TRANSPARENT_TAGS.contains(&tag) {
        k |= TRANSPARENT;
    }
    if LIST_LIKE_TAGS.contains(&tag) {
        k |= LIST_LIKE;
    }
    if matches!(
        tag,
        "repeat" | "repeatForSequence" | "select" | "_addedChildren"
    ) {
        k |= PER_SCOPE;
    }
    if BLOCK_TAGS.contains(&tag) {
        k |= BLOCK;
    }
    if UNLISTED_TAGS.contains(&tag) {
        k |= UNLISTED;
    }
    if OMITTED_TAGS.contains(&tag) {
        k |= OMITTED;
    }
    if WRAPPED_TAGS.contains(&tag) {
        k |= WRAPPED;
    }
    if TEXT_STYLED_TAGS.contains(&tag) {
        k |= TEXT_STYLED;
    }
    k
}

/// The types drawn in a style's text colors (#4227) beside those whose
/// contract sends them (a text, a math, a number, a label): a function,
/// a point, a vector, a line or an angle drawn as text, which the math
/// renderer draws; a boolean; and the
/// containers, whose own words are in their style and, as CSS inherits
/// it, what they hold (INHERITANCE-1.13): a paragraph, a division, a
/// span, an alert, an emphasis and a section of each kind.
const TEXT_STYLED_TAGS: &[&str] = &[
    "function",
    // And the other graphical objects drawn as text outside a graph: a
    // point's coordinates, a vector, a line's equation, an angle
    // (INHERITANCE-1.13).
    "point",
    "vector",
    "line",
    "angle",
    "boolean",
    "p",
    "div",
    "span",
    "alert",
    "term",
    "em",
    "section",
    "subsection",
    "subsubsection",
    "aside",
    "activity",
    "definition",
    "example",
    "exercise",
    "exercises",
    "note",
    "objectives",
    "paragraphs",
    "part",
    "problem",
    "problems",
    "proof",
    "question",
    "task",
    "theorem",
];

/// The lists and composites drawn in a span of their own: all that stand
/// as their children but a label, a case, a postponed container, a sticky
/// group, a spreadsheet's cell block, an `asList` and a module, which
/// DoenetViewer draws as their children alone.
const WRAPPED_TAGS: &[&str] = &[
    "repeat",
    "repeatForSequence",
    "collect",
    "group",
    "select",
    "conditionalContent",
    "pointList",
    "vectorList",
    "numberList",
    "textList",
    "booleanList",
    "mathList",
    "matrixRow",
    "matrixColumn",
    "cumulativeSum",
    "cumulativeProduct",
    "cumulativeMin",
    "cumulativeMax",
    "differences",
    "sort",
    "shuffle",
    "sequence",
    "selectRandomNumbers",
    "sampleRandomNumbers",
    "selectPrimeNumbers",
    "samplePrimeNumbers",
    "intervalList",
    "selectFromSequence",
    "intersection",
    "sampleMultivariateRandomNumber",
    "sortIndices",
    "tally",
    "binCounts",
    "split",
    "_textPieces",
    "_iterates",
    "functionIterates",
];

const TRANSPARENT_TAGS: &[&str] = &[
    "repeat",
    "repeatForSequence",
    // The children an adder adds, looked through as a repeat (ADR 0138).
    "_addedChildren",
    "collect",
    "group",
    // A component's label, drawn as a group's children (ADR 0075).
    "label",
    "pointList",
    "vectorList",
    "stickyGroup",
    "conditionalContent",
    "select",
    "case",
    "_postponeRenderContainer",
    "asList",
    // A list whose entries are its own (ADR 0041, decision 4) stands as
    // its rows, each drawn by its own type.
    "numberList",
    "textList",
    "booleanList",
    "mathList",
    "matrixRow",
    "matrixColumn",
    "cumulativeSum",
    "cumulativeProduct",
    "cumulativeMin",
    "cumulativeMax",
    "differences",
    "sort",
    "shuffle",
    "sequence",
    "selectRandomNumbers",
    "sampleRandomNumbers",
    "selectPrimeNumbers",
    "samplePrimeNumbers",
    "intervalList",
    "selectFromSequence",
    // A capped list (ADR 0041, decision 2).
    "intersection",
    // A multivariate sample, one number per category (ADR 0067).
    "sampleMultivariateRandomNumber",
    // The positions of a sort's operands, and counts (ADR 0078).
    "sortIndices",
    "tally",
    "binCounts",
    // A block of a spreadsheet's rows, drawn as the rows.
    "cellBlock",
    // A text's pieces, each a text.
    "split",
    "_textPieces",
    "_iterates",
    "functionIterates",
    // A module is a group, looked through as one (ADR 0117).
    "module",
];

const LIST_LIKE_TAGS: &[&str] = &[
    "repeat",
    "repeatForSequence",
    "collect",
    "select",
    "asList",
    "pointList",
    "vectorList",
    "numberList",
    "textList",
    "booleanList",
    "mathList",
    "matrixRow",
    "matrixColumn",
    "cumulativeSum",
    "cumulativeProduct",
    "cumulativeMin",
    "cumulativeMax",
    "differences",
    "sort",
    "shuffle",
    "sequence",
    "selectRandomNumbers",
    "sampleRandomNumbers",
    "selectPrimeNumbers",
    "samplePrimeNumbers",
    "intervalList",
    "selectFromSequence",
    "intersection",
    "sampleMultivariateRandomNumber",
    "sortIndices",
    "tally",
    "binCounts",
    "split",
    "_textPieces",
    "_iterates",
    "functionIterates",
];

const BLOCK_TAGS: &[&str] = &[
    "p",
    "section",
    "graph",
    "ul",
    "ol",
    "tabular",
    // A table's row and cell sit in no list: a repeat making them draws no
    // commas between them (LISTS-2.1, #3977).
    "row",
    "cell",
    // A list's item sits in no list of values: a repeat making them draws
    // no commas between them (#4126).
    "li",
    "spreadsheet",
    "sideBySide",
    "stack",
    "aside",
    "hint",
    "md",
    "men",
    "mdn",
    "div",
    "pre",
    "blockQuote",
    "hr",
    "proof",
    "solution",
    "introduction",
    "conclusion",
    "statement",
    "figure",
    "table",
    "sbsGroup",
    "pretext",
    "article",
    "book",
    "page",
    "givenAnswer",
    "subsetOfRealsInput",
    "codeEditor",
    "odeSystem",
    "chart",
];

/// Every other type the current core has as no inline component: drawn on
/// a line of its own, or nowhere but in a graph.
const UNLISTED_TAGS: &[&str] = &[
    "image",
    "video",
    "caption",
    "slider",
    "summaryStatistics",
    "orbitalDiagram",
    "orbitalDiagramInput",
    "paginator",
    "paginatorControls",
    "animateFromSequence",
    "matching",
    "cardSort",
    "pretzel",
    "cascade",
    "legend",
    "pegboard",
    "circle",
    "polygon",
    "polyline",
    "triangle",
    "rectangle",
    "regularPolygon",
    "lineSegment",
    "ray",
    "curve",
    "parabola",
    "equilibriumCurve",
    "cobwebPolyline",
    "regionBetweenCurves",
    "regionBetweenCurveXAxis",
    "regionHalfPlane",
];

const OMITTED_TAGS: &[&str] = &[
    "award",
    "when",
    "response",
    "setup",
    "_parts",
    "label",
    "shortDescription",
    // The prototype's graph draws no axis labels.
    "xLabel",
    // The values an answer records as responses (ADR 0098).
    "considerAsResponses",
    // A tabular's `<column>`: the tabular reads its settings (ADR 0089).
    "column",
    // What style numbers mean, settled at load (ADR 0084).
    "styleDefinition",
    "styleDefinitions",
    "stylePalette",
    // A document's variant settings, read at load (ADR 0085).
    "variantControl",
    "description",
    "annotations",
    "annotation",
    // A module's attributes (ADR 0117) and what a feedback code means.
    "moduleAttributes",
    "feedbackDefinition",
    "regionHalfPlane",
    // Values that render nothing (`renders: Never`).
    "solveEquations",
    "eigenDecomposition",
    "series",
    "periodicSet",
];
