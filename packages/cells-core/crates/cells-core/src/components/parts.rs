//! What is a part of what, of the types a wrapper may hold: what the pass
//! that writes wrapped parts out (`dast/wrapped_items.rs`) asks of a tag.

use super::ComponentType;

/// A tag that stands for what it gives, in its place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wrapper {
    Group,
    Module,
    Repeat,
    Conditional,
    Select,
    /// A case or an option.
    Branch,
}

impl Wrapper {
    pub(crate) fn of(tag: &str) -> Option<Wrapper> {
        Some(match tag {
            "group" => Wrapper::Group,
            "module" => Wrapper::Module,
            "repeat" | "repeatForSequence" => Wrapper::Repeat,
            "conditionalContent" => Wrapper::Conditional,
            "select" => Wrapper::Select,
            "case" | "else" | "option" => Wrapper::Branch,
            _ => return None,
        })
    }

    /// Whether it shows one or some of its branches.
    pub(crate) fn chooses(self) -> bool {
        matches!(self, Wrapper::Conditional | Wrapper::Select)
    }
}

/// What only ever is a part of the element it is in.
pub(crate) const PARTS: [&str; 35] = [
    "label",
    "title",
    "shortDescription",
    "description",
    "xLabel",
    "yLabel",
    "caption",
    "when",
    "award",
    "choice",
    "block",
    "anyOrder",
    "card",
    "pile",
    "match",
    "premise",
    "response",
    "considerAsResponses",
    "series",
    "rightHandSide",
    "bezierControls",
    "controlVectors",
    "ion",
    "atom",
    "page",
    "constrainTo",
    "constrainToGrid",
    "constrainToInterior",
    "constrainToGraph",
    "constrainToAngles",
    "attractTo",
    "attractToGrid",
    "attractToAngles",
    "column",
    "feedbackDefinition",
];

/// Parts that are text alone: a bare reference to one is one.
pub(crate) const TEXTS: [&str; 6] = [
    "label",
    "title",
    "shortDescription",
    "description",
    "xLabel",
    "yLabel",
];

/// The inputs whose short description reads no pick.
pub(crate) const READ_NO_PICK: [&str; 3] =
    ["orbitalDiagramInput", "subsetOfRealsInput", "fractionInput"];

/// The values one of which an element may look for.
pub(crate) const VALUES: [&str; 4] = ["math", "text", "number", "boolean"];

/// What else an element of `tag` looks for among its children. What reads
/// its content as it is written there (a `<text>`, a `<list>`, a `<math>`)
/// looks for nothing.
pub(crate) fn looks_for(tag: &str) -> &'static [&'static str] {
    match tag {
        "triggerSet" => &["updateValue", "callAction"],
        "answer" | "award" | "when" | "mathInput" | "textInput" => &VALUES,
        "function"
        | "derivative"
        | "extractMathOperator"
        | "substitute"
        | "solveEquations"
        | "subsetOfReals"
        | "slopeField"
        | "vectorField" => &["math", "number", "function"],
        "piecewiseFunction" | "regionBetweenCurves" => &["function"],
        "intersection" | "constrainTo" | "attractTo" => &[
            "line",
            "ray",
            "lineSegment",
            "circle",
            "polygon",
            "polyline",
            "curve",
            "function",
            "point",
        ],
        "select" => &["option"],
        "curve" => &["function"],
        "slider" => &VALUES,
        "matrix" => &["row"],
        "row" | "column" => &["math", "number"],
        _ => &[],
    }
}

/// Whether an element of `tag` may have a part `part`: what lists or computes
/// reads one as content, a blank.
pub(crate) fn has_part(tag: &str, part: &str) -> bool {
    if matches!(part, "atom" | "ion") {
        // Elsewhere one is a value: a group of several is one item of a
        // sort (LISTS-2.5).
        return matches!(tag, "ion" | "ionicCompound");
    }
    if !TEXTS.contains(&part)
        || matches!(
            tag,
            "graph"
                | "matching"
                | "cardSort"
                | "parsons"
                | "hint"
                | "solution"
                | "li"
                | "ol"
                | "ul"
                | "series"
                | "chart"
                | "legend"
                | "answer"
                | "triggerSet"
                | "angle"
                | "orbitalDiagramInput"
        )
    {
        return true;
    }
    let Some(ty) = ComponentType::from_tag(tag) else {
        return false;
    };
    let has = |p: &str| ty.prop_index(p).is_some();
    (ty.is_graphical() || TEXTS.iter().any(|t| has(t))) && (ty.is_input() || !has("value"))
}

/// Whether an element of `tag` reads what a reference in it names as its
/// content.
pub(crate) fn reads_references(tag: &str) -> bool {
    matches!(
        tag,
        "point" | "curve" | "vector" | "function" | "label" | "line" | "angle"
    )
}

/// The parts an element of `tag` does not find in some wrappers that stay one
/// as what they hold may change, and those wrappers.
pub(crate) fn not_found(tag: &str) -> Option<(&'static [&'static str], &'static [Wrapper])> {
    Some(match tag {
        "curve" => (
            &["bezierControls", "function"],
            &[Wrapper::Conditional, Wrapper::Repeat],
        ),
        "derivative" | "extractMath" | "extractMathOperator" => {
            (&["function", "math"], &[Wrapper::Repeat])
        }
        "odeSystem" => (
            &["rightHandSide"],
            &[Wrapper::Conditional, Wrapper::Select, Wrapper::Repeat],
        ),
        _ if READ_NO_PICK.contains(&tag) => (&["shortDescription"], &[Wrapper::Select]),
        _ => return None,
    })
}

/// Whether planning takes a copy of a `tag` where it is.
pub(crate) fn is_copied_when_planned(tag: &str) -> bool {
    !matches!(
        tag,
        "title"
            | "when"
            | "response"
            | "ion"
            | "atom"
            | "controlVectors"
            | "bezierControls"
            | "column"
    ) && !tag.starts_with("constrainTo")
        && !tag.starts_with("attractTo")
}
