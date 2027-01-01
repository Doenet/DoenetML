//! Each prop's author type (ADR 0076 §7): what `$x.prop` is, in words an
//! author would use, declared for every single-cell prop, combined prop
//! (`coords`) and list prop (`vertices`) of every type.
//!
//! A name that means one thing on every type (`hide`, `anchorX`,
//! `numComponents`) is declared once, in [`COMMON`]; the rest per type, in
//! one exhaustive match ([`ComponentType::declared_props`]). A list type's
//! list and its items are typed by its [`TypeDecl::ListOf`]. Like the type
//! declarations, these sit beside today's flags (`PropDef::text`,
//! `expr_of`, [`TextKind`](crate::components::TextKind), ...) until planners read them.

use super::{ComponentType, TypeDecl};
use crate::order::InOrder as _;

/// What a prop is to an author.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropType {
    /// A value of this type: a number, a math, a point.
    Is(ComponentType),
    /// Any number of entries of this type.
    ListOf(ComponentType),
    /// Given by the element's written attributes and children: a `<sort>`'s
    /// values by its items, an answer's response by its input (ANSWERS-1.3).
    ByElement,
    /// A number the core reads, where an author would name something else
    /// (a curve's kind, which the current core reads as a text; a section's
    /// tag): no author type until it is held as one.
    Code,
}

use ComponentType as C;
use PropType::*;

/// The expression props that hold a list of points as one math (a
/// function's `extrema`, a curve's `xCriticalPoints`): a math, as held,
/// but a list made of one has a point for each of its entries, as the
/// current core's (CORE-REQUESTS row 192).
pub const POINTS_AS_MATH: &[&str] = &[
    "minima",
    "maxima",
    "extrema",
    "xCriticalPoints",
    "yCriticalPoints",
    "curvatureChangePoints",
    "controlVectors",
    "controlPoints",
    // A best-fit line's.
    "data",
];

/// The props held as a number that are maths to an author, as in the
/// current core, which computes them from coordinates that are maths: a
/// `<collect>` of maths gathers a reference to one. A segment's slope is a
/// number there.
pub const MEASURES_AS_MATH: &[(C, &str)] = &[
    (C::Circle, "area"),
    (C::Line, "slope"),
    (C::Line, "xIntercept"),
    (C::Line, "yIntercept"),
    (C::Line, "coeff0"),
    (C::Line, "coeffvar1"),
    (C::Line, "coeffvar2"),
    (C::Vector, "magnitude"),
    (C::OdeSystem, "initialIndependentVariableValue"),
];

/// The names, after a point or a vector, of the math of its coordinates.
pub const COORDS_AS_MATH: &[&str] = &["coords", "displacement"];

/// The names that mean the same on every type that has them. A type's own
/// declaration of a name takes its place.
pub const COMMON: &[(&str, PropType)] = &[
    ("hide", Is(C::Boolean)),
    ("anchorX", Is(C::Number)),
    ("anchorY", Is(C::Number)),
    // Where a value is drawn in a graph, both coordinates (#2987).
    ("anchor", Is(C::Point)),
    // How a number shows (ADR 0058).
    ("displayDigits", Is(C::Integer)),
    ("displayDecimals", Is(C::Integer)),
    ("displaySmallAsZero", Is(C::Number)),
    ("padZeros", Is(C::Boolean)),
    ("avoidScientificNotation", Is(C::Boolean)),
    ("displayBlanks", Is(C::Boolean)),
    // An object's label, as text (INHERITANCE-1.9).
    ("label", Is(C::Text)),
    // What a text of a math input shows (#3603).
    ("shownText", Is(C::Text)),
    // A table's layout settings, as their words (`<tabular>`, `<row>`,
    // `<cell>`).
    ("hAlign", Is(C::Text)),
    ("vAlign", Is(C::Text)),
    ("topBorder", Is(C::Text)),
    ("startBorder", Is(C::Text)),
    ("bottomBorder", Is(C::Text)),
    ("endBorder", Is(C::Text)),
    ("header", Is(C::Boolean)),
    // Attributes read back as props (ADR 0124).
    ("actionName", Is(C::Text)),
    ("addControls", Is(C::Text)),
    ("allowImplicitIdentities", Is(C::Boolean)),
    ("allowPermutations", Is(C::Boolean)),
    ("allowDilation", Is(C::Boolean)),
    ("allowReflection", Is(C::Boolean)),
    ("allowRotation", Is(C::Boolean)),
    ("allowTranslation", Is(C::Boolean)),
    ("allowedErrorInNumbers", Is(C::Number)),
    ("allowedErrorIsAbsolute", Is(C::Boolean)),
    ("angleThreshold", Is(C::Number)),
    ("animationMode", Is(C::Text)),
    ("applyStyleToLabel", Is(C::Boolean)),
    ("asFileName", Is(C::Text)),
    ("asToggleButton", Is(C::Boolean)),
    ("authorName", Is(C::Text)),
    ("authorUrl", Is(C::Text)),
    ("bezierControlsAlwaysVisible", Is(C::Boolean)),
    ("boxAll", Is(C::Boolean)),
    ("caseInsensitiveMatch", Is(C::Boolean)),
    ("chooseReflexAngle", Is(C::Text)),
    ("colNum", Is(C::Text)),
    ("colSpan", Is(C::Integer)),
    ("controlOrder", Is(C::Integer)),
    ("controlsPosition", Is(C::Text)),
    ("createButton", Is(C::Boolean)),
    ("decorative", Is(C::Boolean)),
    ("disableAfterCorrect", Is(C::Boolean)),
    ("disableWrongChoices", Is(C::Boolean)),
    ("displayDigitsForCreditAchieved", Is(C::Integer)),
    ("displayDigitsForResponses", Is(C::Integer)),
    ("displayMode", Is(C::Text)),
    ("displayValues", Is(C::Boolean)),
    ("displayWithAngleBrackets", Is(C::Boolean)),
    ("expandOnCompare", Is(C::Boolean)),
    ("expanded", Is(C::Boolean)),
    ("extrapolateBackward", Is(C::Boolean)),
    ("extrapolateForward", Is(C::Boolean)),
    ("feedbackText", Is(C::Text)),
    ("filled", Is(C::Boolean)),
    ("focused", Is(C::Boolean)),
    ("flipFunction", Is(C::Boolean)),
    ("forceFullCheckWorkButton", Is(C::Boolean)),
    ("forceNumeric", Is(C::Boolean)),
    ("forceSmallCheckWorkButton", Is(C::Boolean)),
    ("forceSymbolic", Is(C::Boolean)),
    ("hideNaN", Is(C::Boolean)),
    ("hideOffGraphIndicators", Is(C::Boolean)),
    ("horizontalAlign", Is(C::Text)),
    ("identicalAxisScales", Is(C::Boolean)),
    ("imageName", Is(C::Text)),
    ("inDegrees", Is(C::Boolean)),
    ("includeAutoName", Is(C::Boolean)),
    ("includeAutoNameIfNoTitle", Is(C::Boolean)),
    ("includeAutoNumber", Is(C::Boolean)),
    ("includeAutoNumberIfNoTitle", Is(C::Boolean)),
    ("includeErrorInNumberExponents", Is(C::Boolean)),
    ("inline", Is(C::Boolean)),
    ("isLatex", Is(C::Boolean)),
    ("labelIsName", Is(C::Boolean)),
    ("styleNumber", Is(C::Integer)),
    ("layout", Is(C::Text)),
    ("legend", Is(C::Boolean)),
    ("legendPosition", Is(C::Text)),
    ("licenseCodes", Is(C::Text)),
    ("licenseVersion", Is(C::Text)),
    ("markers", Is(C::Boolean)),
    ("maskLabel", Is(C::Boolean)),
    ("matchBlanks", Is(C::Boolean)),
    ("nearestPointAsCurve", Is(C::Boolean)),
    ("matchByExactPositions", Is(C::Boolean)),
    ("matchCase", Is(C::Boolean)),
    ("matchExpressionWithBlanks", Is(C::Boolean)),
    ("matchPartial", Is(C::Boolean)),
    ("matchWholeWord", Is(C::Boolean)),
    ("maxIndexAsList", Is(C::Integer)),
    ("mimeType", Is(C::Text)),
    ("minIndexAsList", Is(C::Integer)),
    ("minWidth", Is(C::Text)),
    ("noAutoTitle", Is(C::Boolean)),
    ("numAwardsCredited", Is(C::Integer)),
    ("numDiscretizationPoints", Is(C::Number)),
    ("numPeriodicSetMatchesRequired", Is(C::Integer)),
    ("numSignErrorsMatched", Is(C::Number)),
    ("originalUrl", Is(C::Text)),
    ("periodic", Is(C::Boolean)),
    ("pluralForm", Is(C::Text)),
    ("positionFromAnchor", Is(C::Text)),
    ("preserveCase", Is(C::Boolean)),
    ("preserveLastChoice", Is(C::Boolean)),
    ("preserveSimilarity", Is(C::Boolean)),
    ("readOnly", Is(C::Boolean)),
    ("renderAsMath", Is(C::Boolean)),
    ("rendered", Is(C::Boolean)),
    ("renderer", Is(C::Text)),
    ("requireNumericMatches", Is(C::Boolean)),
    ("requireVariableMatches", Is(C::Boolean)),
    ("rigid", Is(C::Boolean)),
    ("rotateTickLabels", Is(C::Boolean)),
    ("rowNum", Is(C::Text)),
    ("selectMultiple", Is(C::Boolean)),
    ("showBorder", Is(C::Boolean)),
    ("showControls", Is(C::Boolean)),
    ("showCoordsWhenDragging", Is(C::Boolean)),
    ("hideOffGraphIndicator", Is(C::Boolean)),
    ("showFormatter", Is(C::Boolean)),
    ("showPreview", Is(C::Boolean)),
    ("showResults", Is(C::Boolean)),
    ("showSizeControls", Is(C::Boolean)),
    ("showTicks", Is(C::Boolean)),
    ("showValue", Is(C::Boolean)),
    ("shuffleOrder", Is(C::Boolean)),
    ("simplifyOnCompare", Is(C::Text)),
    ("splineForm", Is(C::Text)),
    ("splineTension", Is(C::Number)),
    ("switchable", Is(C::Boolean)),
    ("symbolicEquality", Is(C::Boolean)),
    ("textType", Is(C::Text)),
    ("type", Is(C::Text)),
    ("unionFromU", Is(C::Boolean)),
    ("unordered", Is(C::Boolean)),
    ("unorderedCompare", Is(C::Boolean)),
    ("xScale", Is(C::Number)),
    ("yScale", Is(C::Number)),
    // A math's attributes echoed as props (ADR 0124).
    ("expand", Is(C::Boolean)),
    ("createVectors", Is(C::Boolean)),
    ("createIntervals", Is(C::Boolean)),
    ("splitSymbols", Is(C::Boolean)),
    ("parseScientificNotation", Is(C::Boolean)),
    ("simplify", Is(C::Text)),
    ("format", Is(C::Text)),
    ("renderMode", Is(C::Text)),
    // Counts.
    ("numComponents", Is(C::Integer)),
    ("numVertices", Is(C::Integer)),
    ("numPoints", Is(C::Integer)),
    ("numVectors", Is(C::Integer)),
    ("numDimensions", Is(C::Integer)),
    ("numRows", Is(C::Integer)),
    ("numColumns", Is(C::Integer)),
    ("numMinima", Is(C::Integer)),
    ("numMaxima", Is(C::Integer)),
    ("numExtrema", Is(C::Integer)),
    ("count", Is(C::Integer)),
    // A repeat's or a list's count, as the current core names it.
    ("numItems", Is(C::Integer)),
    // A math input's entries (#2996).
    ("list", ListOf(C::Math)),
    ("matrix", Is(C::Math)),
    // How many characters a text has.
    ("numCharacters", Is(C::Integer)),
    // The most entries a list keeps.
    ("maxNumber", Is(C::Number)),
    // A section's own place among its siblings.
    ("ownNumber", Is(C::Integer)),
    // What a math assumes, and the symbols it reads as functions.
    ("assumptions", Is(C::Math)),
    ("functionSymbols", Is(C::Text)),
    // Whether a section's heading bar shows its credit, not its progress.
    ("completedColorRequiresCredit", Is(C::Boolean)),
    // A figure's caption's text; a footnote's marker.
    ("caption", Is(C::Text)),
    ("footnoteTag", Is(C::Text)),
    ("number", Is(C::Integer)),
    ("matrixSize", ListOf(C::Integer)),
    // A value's text, an expression.
    ("text", Is(C::Text)),
    ("latex", Is(C::Text)),
    ("expr", Is(C::Math)),
    // The flags that hold it, which every type has (ADR 0087).
    ("fixed", Is(C::Boolean)),
    ("fixLocation", Is(C::Boolean)),
    // Its style number, which every type has (ADR 0126).
    ("styleNumber", Is(C::Integer)),
    // Whether a drag may move it (ADR 0070).
    ("draggable", Is(C::Boolean)),
    ("verticesDraggable", Is(C::Boolean)),
    ("endpointsDraggable", Is(C::Boolean)),
    // Whether a point's constraints moved it (ADR 0080).
    ("constraintUsed", Is(C::Boolean)),
    // A graph's view, a function's or a curve's range.
    ("xmin", Is(C::Number)),
    ("xmax", Is(C::Number)),
    ("ymin", Is(C::Number)),
    ("ymax", Is(C::Number)),
    // A function's.
    ("variable", Is(C::Math)),
    ("domainMin", Is(C::Number)),
    ("domainMax", Is(C::Number)),
    ("domainMinClosed", Is(C::Boolean)),
    ("domainMaxClosed", Is(C::Boolean)),
    ("minima", Is(C::Math)),
    // A curve's analysis: lists of points, their counts, and how it is
    // extrapolated, a text; whether each point's controls are hidden.
    ("xCriticalPoints", Is(C::Math)),
    ("yCriticalPoints", Is(C::Math)),
    ("curvatureChangePoints", Is(C::Math)),
    ("controlVectors", Is(C::Math)),
    ("controlPoints", Is(C::Math)),
    ("numXCriticalPoints", Is(C::Integer)),
    ("numYCriticalPoints", Is(C::Integer)),
    ("numCurvatureChangePoints", Is(C::Integer)),
    ("extrapolateBackwardMode", Is(C::Text)),
    ("extrapolateForwardMode", Is(C::Text)),
    ("hiddenControls", ListOf(C::Boolean)),
    ("maxima", Is(C::Math)),
    ("extrema", Is(C::Math)),
    ("globalMinimum", Is(C::Math)),
    ("globalInfimum", Is(C::Math)),
    ("globalMaximum", Is(C::Math)),
    ("globalSupremum", Is(C::Math)),
    ("globalMinimumLocation", Is(C::Number)),
    ("globalMinimumValue", Is(C::Number)),
    ("globalInfimumLocation", Is(C::Number)),
    ("globalInfimumValue", Is(C::Number)),
    ("globalMaximumLocation", Is(C::Number)),
    ("globalMaximumValue", Is(C::Number)),
    ("globalSupremumLocation", Is(C::Number)),
    ("globalSupremumValue", Is(C::Number)),
    // A renderer's run of sampled values, read together.
    ("curve", Code),
    ("samples", Code),
    ("samplesX", Code),
    // Coordinates and measures of a shape.
    ("x", Is(C::Number)),
    ("y", Is(C::Number)),
    ("z", Is(C::Number)),
    // A point's or a vector's fourth coordinate (#4315).
    ("x4", Is(C::Number)),
    ("x1", Is(C::Number)),
    ("y1", Is(C::Number)),
    ("x2", Is(C::Number)),
    ("y2", Is(C::Number)),
    ("x3", Is(C::Number)),
    ("y3", Is(C::Number)),
    ("cx", Is(C::Number)),
    ("cy", Is(C::Number)),
    ("coords", Is(C::Point)),
    // A point's or a vector's coordinates, as a list (#2989).
    ("xs", ListOf(C::Math)),
    // A shape's third coordinates in space, a tuple (ADR 0137).
    ("inSpace", Is(C::Math)),
    ("center", Is(C::Point)),
    ("slope", Is(C::Number)),
    ("xIntercept", Is(C::Number)),
    ("yIntercept", Is(C::Number)),
    ("coeffvar1", Is(C::Number)),
    ("coeffvar2", Is(C::Number)),
    ("coeff0", Is(C::Number)),
    ("length", Is(C::Number)),
    ("area", Is(C::Number)),
    ("perimeter", Is(C::Number)),
    ("stable", Is(C::Boolean)),
    // Bounds an operator holds a value between.
    ("lowerValue", Is(C::Number)),
    ("upperValue", Is(C::Number)),
    // Scoring (ADR 0044's aggregates).
    ("credit", Is(C::Number)),
    ("weight", Is(C::Number)),
    ("creditAchieved", Is(C::Number)),
    // Where a label sits, a setting written as a text (ADR 0089).
    ("labelPosition", Is(C::Text)),
    ("percentCreditAchieved", Is(C::Number)),
    ("creditAchievedForProgress", Is(C::Number)),
    // Numbering and presentation of a division (ADR 0054).
    ("includeParentNumber", Is(C::Boolean)),
    ("aggregateScores", Is(C::Boolean)),
    ("asList", Is(C::Boolean)),
    ("open", Is(C::Boolean)),
    ("boxed", Is(C::Boolean)),
    // A random draw's parameters.
    ("mean", Is(C::Number)),
    ("variance", Is(C::Number)),
    ("standardDeviation", Is(C::Number)),
    // An action's condition.
    ("triggerWhen", Is(C::Boolean)),
    // A matrix input's.
    ("prefill", Is(C::Math)),
    ("defaultEntry", Is(C::Math)),
    // A fraction input's boxes' prefills.
    ("prefillNumerator", Is(C::Math)),
    ("prefillDenominator", Is(C::Math)),
    ("bound", Is(C::Math)),
    // Section-wide check work (ADR 0097): a container's and an answer's.
    ("sectionWideCheckWork", Is(C::Boolean)),
    ("numSubmissions", Is(C::Integer)),
    ("maxNumAttempts", Is(C::Number)),
    ("numAttemptsLeft", Is(C::Number)),
    ("suppressAnswerSubmitButtons", Is(C::Boolean)),
    ("createSubmitAllButton", Is(C::Boolean)),
    ("justSubmitted", Is(C::Boolean)),
    ("disabled", Is(C::Boolean)),
    // Whether it takes no more input: an answer out of submissions, a
    // circuit's first box (ADR 0122).
    ("closed", Is(C::Boolean)),
    ("delegateCheckWork", Is(C::Boolean)),
    ("delegateCheckWorkToAncestor", Is(C::Boolean)),
    ("delegateCheckWorkToInput", Is(C::Boolean)),
    ("creditAchievedForCheckWork", Is(C::Number)),
    ("locale", Is(C::Text)),
    // Whether an answer, or the answers in a container, show correctness
    // and color their inputs (answer.show-correctness,
    // answer.color-correctness), and the `colorCorrectness` written.
    ("showCorrectness", Is(C::Boolean)),
    ("colorCorrectness", Is(C::Boolean)),
    ("colorCorrectnessWritten", Is(C::Boolean)),
    // What a check-work button says (answer.submit-label).
    ("submitLabel", Is(C::Text)),
];

/// The type of `name` in [`COMMON`]: looked up in a sorted copy, as
/// every reference's and planner's prop is (the table holds a few hundred).
fn common(name: &str) -> Option<PropType> {
    static SORTED: std::sync::OnceLock<Vec<(&'static str, PropType)>> = std::sync::OnceLock::new();
    let sorted = SORTED.get_or_init(|| {
        let mut v = COMMON.to_vec();
        // The first of a name, as `find` read it.
        // By length first, which settles most comparisons of the search
        // without reading the names.
        v.order_by_key(|&(n, _)| (n.len(), n));
        v.dedup_by_key(|&mut (n, _)| n);
        v
    });
    sorted
        .binary_search_by(|&(n, _)| n.len().cmp(&name.len()).then_with(|| n.cmp(name)))
        .ok()
        .map(|i| sorted[i].1)
}

impl ComponentType {
    /// Whether the prop `name` is a whole number (an integer, such as a
    /// count, `numItems`): shown as one, by none of its owner's display
    /// settings (#4562).
    pub fn prop_is_integer(self, name: &str) -> bool {
        self.prop_type(name) == Some(Is(ComponentType::Integer))
    }

    /// Whether an entry of the prop `name`, a list of tuples held as one
    /// value, names its first coordinates `x`, `y` and `z` too, as the
    /// current core's `indexAliases` do: `$eig.eigenvectors[1].x` is
    /// `$eig.eigenvectors[1][1]` (CORE-REQUESTS row 161).
    pub fn entries_name_coords(self, name: &str) -> bool {
        matches!(
            (self, self.canonical_prop(name)),
            (C::EigenDecomposition, "eigenvectors")
        )
    }

    /// The type of the prop `name` (any spelling a reference accepts): the
    /// type's own declaration, its list's, then [`COMMON`]'s. `None` for a
    /// name the type has no declaration of.
    pub fn prop_type(self, name: &str) -> Option<PropType> {
        let name = self.canonical_prop(name);
        if let Some(&(_, t)) = self.declared_props().iter().find(|(n, _)| *n == name) {
            return Some(t);
        }
        if let Some(list) = self.list() {
            let of_list = || match self.type_decl() {
                TypeDecl::ListOf(entry) => Some(ListOf(entry)),
                TypeDecl::ByElement => Some(ByElement),
                _ => None,
            };
            if list.names.contains(&name) {
                return of_list();
            }
            // An item (`vertex3`) is an entry of the list.
            if name
                .strip_prefix(list.item)
                .is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
            {
                let names = list.names.iter();
                let declared = names
                    .filter_map(|n| self.declared_props().iter().find(|(d, _)| d == n))
                    .map(|&(_, t)| t)
                    .next();
                return match declared.or_else(of_list) {
                    Some(ListOf(entry)) => Some(Is(entry)),
                    Some(ByElement) => Some(ByElement),
                    _ => None,
                };
            }
        }
        // An attribute echoed where a reference reads it (ADR 0124, 0127)
        // holds what its row reads it as, whatever the props of that name
        // elsewhere hold (a matrix input's `prefill` is math, a boolean
        // input's a flag).
        if let Some(echo) = crate::components::derived::echo_named(self, name) {
            return Some(Is(if echo.boolean() {
                C::Boolean
            } else if echo.text() {
                C::Text
            } else {
                C::Number
            }));
        }
        // A derived prop (ADR 0127) holds what its operator makes.
        if let Some(t) = crate::components::derived::derived_type(self, name) {
            return Some(t);
        }
        common(name)
    }

    /// The types of the type's own props, where [`COMMON`] does not say or
    /// says otherwise.
    pub const fn declared_props(self) -> &'static [(&'static str, PropType)] {
        use ComponentType::*;
        match self {
            Document => &[("title", Is(Text))],
            Tabular => &[("width", Is(Text)), ("height", Is(Text))],
            Col => &[("width", Is(Text))],
            // An `<m>`'s LaTeX read as math (#3163).
            InlineMath => &[("math", Is(Math))],
            // An `<me>`'s, an `<md>`'s, likewise, where math reads it (#3666).
            DisplayMath => &[("math", Is(Math))],
            P
            | Error
            | Setup
            | LooseOption
            | StyleDefinition
            | FeedbackDefinition
            | Module
            | ModuleAttributes
            | StylePalette
            | StyleDefinitions
            | VariantControl
            | List
            | ListItem
            | NumberedDisplayMath
            | Stack
            | Row
            | Em
            | Alert
            | Term
            | Q
            | Sq
            | C
            | Attr
            | Span
            | Tag
            | Tagc
            | Tage
            | Ndash
            | Mdash
            | Nbsp
            | Ellipsis
            | Lq
            | Rq
            | Lsq
            | Rsq
            | Br
            | Hr
            | Div
            | Pre
            | BlockQuote
            | Ol
            | Solution
            // markup-text group
            | Delete
            | Insert
            | GivenAnswer
            | Description
            | Annotations
            | CellBlock
            | Introduction
            | Conclusion
            | Statement
            | Caption
            | Footnote
            | PostponeRenderContainer
            | Pretext
            | Article
            | Book
            | Page
            | CascadeMessage
            | Group
            | Select
            | RepeatForTypedSequence
            | Point
            | Endpoint
            | EquilibriumPoint
            | ConstrainToAngles
            | AttractToAngles => &[],
            BezierControls => &[("alwaysVisible", Is(Boolean))],
            ControlVectors => &[("direction", Is(Text)), ("pointNumber", Is(Number))],
            // parsons group
            Parsons => &[
                ("numBlocks", Is(Integer)),
                ("numBlocksNeeded", Is(Integer)),
                ("numBlocksInSolution", Is(Integer)),
                ("shuffle", Is(Boolean)),
                ("indentationGraded", Is(Boolean)),
                ("maxIndent", Is(Integer)),
                ("solutionTooShort", Is(Boolean)),
                ("solutionTooLong", Is(Boolean)),
                ("correct", Is(Boolean)),
                ("partialCredit", Is(Number)),
                ("valueChanged", Is(Boolean)),
                ("initialOrder", ListOf(Integer)),
                ("solutionOrder", ListOf(Integer)),
                ("solutionIndents", ListOf(Integer)),
            ],
            Block => &[
                ("indent", Is(Integer)),
                ("distractor", Is(Boolean)),
                ("solutionRow", Is(Integer)),
                ("solutionIndent", Is(Integer)),
            ],
            AnyOrder => &[],
            Pretzel => &[
                ("numProblems", Is(Integer)),
                ("numSubmittedResponses", Is(Integer)),
                ("mode", Is(Text)),
                ("maxNumColumns", Is(Integer)),
                ("creditAchievedIfSubmit", Is(Number)),
                ("numIncorrectSubmissions", Is(Integer)),
                ("responseHasBeenSubmitted", Is(Boolean)),
                ("handGraded", Is(Boolean)),
                ("responded", Is(Boolean)),
                ("problemOrder", ListOf(Integer)),
                ("answerProblems", ListOf(Integer)),
                ("currentResponses", ListOf(Text)),
                ("submittedResponses", ListOf(Text)),
            ],
            // Lower-cased (`upperright`).
            Legend => &[("position", Is(Text))],
            Matching => &[
                ("numPremises", Is(Integer)),
                ("numSubmittedResponses", Is(Integer)),
                ("numResponses", Is(Integer)),
                ("activePremises", Is(Integer)),
                ("activeResponses", Is(Integer)),
                ("responseOrder", Is(Math)),
                ("allowMultipleMatches", Is(Boolean)),
                ("showItemFeedback", Is(Boolean)),
                ("itemFeedback", Is(Math)),
                ("numItemFeedback", Is(Integer)),
                ("premisesLabel", Is(Text)),
                ("responsesLabel", Is(Text)),
                ("creditAchievedIfSubmit", Is(Number)),
                ("numIncorrectSubmissions", Is(Integer)),
                ("responseHasBeenSubmitted", Is(Boolean)),
                ("handGraded", Is(Boolean)),
                ("responded", Is(Boolean)),
                ("premiseOrder", ListOf(Integer)),
                ("matchState", ListOf(Integer)),
                ("currentResponses", ListOf(Math)),
                ("submittedResponses", ListOf(Math)),
                ("currentState", ListOf(Integer)),
                ("submittedState", ListOf(Integer)),
            ],
            CardSort => &[
                ("numPremises", Is(Integer)),
                ("numSubmittedResponses", Is(Integer)),
                ("responseOrder", Is(Math)),
                ("activeCards", Is(Integer)),
                ("numResponses", Is(Integer)),
                ("showNumPiles", Is(Boolean)),
                ("numKeyPiles", Is(Integer)),
                ("numPilesMade", Is(Integer)),
                ("showItemFeedback", Is(Boolean)),
                ("itemFeedback", Is(Math)),
                ("numItemFeedback", Is(Integer)),
                ("premisesLabel", Is(Text)),
                ("responsesLabel", Is(Text)),
                ("creditAchievedIfSubmit", Is(Number)),
                ("numIncorrectSubmissions", Is(Integer)),
                ("responseHasBeenSubmitted", Is(Boolean)),
                ("handGraded", Is(Boolean)),
                ("responded", Is(Boolean)),
                ("premiseOrder", ListOf(Integer)),
                ("matchState", ListOf(Integer)),
                ("currentResponses", ListOf(Integer)),
                ("submittedResponses", ListOf(Integer)),
            ],
            Premise | MatchResponse | Match | Card | Pile => &[],
            PretzelArranger => &[("mode", Is(Text))],
            PretzelProblem => &[("isDistractor", Is(Boolean)), ("response", Is(Text))],
            PretzelResponse => &[("value", Is(Text))],
            Image => &[
                ("licenseNames", Is(Text)),
                ("licenseUrls", Is(Text)),
                ("size", Is(Text)),
                ("width", Is(Text)),
                ("rotate", Is(Number)),
                ("source", Is(Text)),
                ("aspectRatio", Is(Number)),
            ],
            Video => &[
                ("size", Is(Text)),
                ("width", Is(Text)),
                ("aspectRatio", Is(Number)),
                ("youtube", Is(Text)),
                ("source", Is(Text)),
                // What its player reports (#3002).
                ("stateCode", Is(Integer)),
                ("state", Is(Text)),
                ("time", Is(Number)),
                ("duration", Is(Number)),
                ("secondsWatched", Is(Number)),
                ("fractionWatched", Is(Number)),
                ("segments", ListOf(Number)),
            ],

            Graph => &[
                // Settings written as a text (ADR 0089, ADR 0100).
                ("xLabelPosition", Is(Text)),
                ("yLabelPosition", Is(Text)),
                ("yLabelAlignment", Is(Text)),
                // Its axis labels' text (#3000).
                ("xLabel", Is(Text)),
                ("xTickScaleFactor", Is(Math)),
                ("yTickScaleFactor", Is(Math)),
                ("yLabel", Is(Text)),
                ("aspectRatio", Is(Number)),
                ("size", Is(Text)),
                ("width", Is(Text)),
                ("displayXAxis", Is(Boolean)),
                ("displayYAxis", Is(Boolean)),
                ("displayXAxisTicks", Is(Boolean)),
                ("displayYAxisTicks", Is(Boolean)),
                ("displayXAxisTickLabels", Is(Boolean)),
                ("displayYAxisTickLabels", Is(Boolean)),
                ("showNavigation", Is(Boolean)),
                ("fixAxes", Is(Boolean)),
                // A grid's two spacings (ADR 0100).
                ("xGridSpacing", Is(Number)),
                ("yGridSpacing", Is(Number)),
            ],
            StickyGroup => &[
                ("threshold", Is(Number)),
                ("relativeToGraphScales", Is(Boolean)),
            ],
            Section => &[
                // Its tag's index among the section tags, which names its
                // title's word.
                ("label", Code),
                ("listItem", Is(Boolean)),
                ("sectionNumber", Is(Text)),
                ("title", Is(Text)),
                ("collapsible", Is(Boolean)),
                ("openState", Is(Boolean)),
                ("notCollapsible", Is(Boolean)),
            ],
            Aside => &[
                ("label", Code),
                ("sectionNumber", Is(Text)),
                ("title", Is(Text)),
                ("collapsible", Is(Boolean)),
                ("openState", Is(Boolean)),
                ("notCollapsible", Is(Boolean)),
            ],
            Proof => &[
                ("collapsible", Is(Boolean)),
                ("openState", Is(Boolean)),
                ("notCollapsible", Is(Boolean)),
                // Always the missing value: a proof takes no number.
                ("sectionNumber", Is(Text)),
                ("title", Is(Text)),
            ],
            Cascade => &[
                ("numCompleted", Is(Integer)),
                ("revealAll", Is(Boolean)),
                ("hideFutureSections", Is(Boolean)),
            ],
            Label => &[("value", Is(Text)), ("hasLatex", Is(Boolean))],
            ShortDescription => &[("value", Is(Text))],
            // markup-text group (ADR 0119).
            Annotation => &[
                ("speech", Is(Text)),
                ("sonify", Is(Boolean)),
                ("circular", Is(Boolean)),
            ],
            DisplayDoenetML => &[("value", Is(Text))],
            ComponentSize => &[("value", Is(Number)), ("isAbsolute", Is(Boolean))],
            Lorem => &[
                ("minSentencesPerParagraph", Is(Number)),
                ("maxSentencesPerParagraph", Is(Number)),
                ("minWordsPerSentence", Is(Number)),
                ("maxWordsPerSentence", Is(Number)),
                ("generateParagraphs", Is(Number)),
                ("generateSentences", Is(Number)),
                ("generateWords", Is(Number)),
                // 0 a word, 1 a sentence, 2 a paragraph.
                ("unit", Code),
                ("seed", Code),
            ],
            Title => &[("value", Is(Text))],
            Hint => &[("title", Is(Text))],
            // Its layout as resolved, in percent of the row (#3001).
            SideBySide | SbsGroup => &[
                ("widths", ListOf(Number)),
                ("vAligns", ListOf(Text)),
                ("margins", ListOf(Number)),
                ("margin1", Is(Number)),
                ("margin2", Is(Number)),
                ("gapWidth", Is(Number)),
                ("absoluteMeasurements", Is(Boolean)),
            ],
            AxisLabel => &[("value", Is(Text)), ("hasLatex", Is(Boolean))],
            // Its content read as math, and whether its row is a header.
            Cell => &[
                // Its text in a blank cell: text, not an input's math.
                ("prefill", Is(Text)),
                ("math", Is(Math)),
                ("number", Is(Number)),
                ("inHeader", Is(Boolean)),
            ],
            // Its grid's size, as written and as placed, and its layout
            // (ADR 0134).
            Spreadsheet => &[
                ("minNumRows", Is(Integer)),
                ("minNumColumns", Is(Integer)),
                ("width", Is(Text)),
                ("height", Is(Text)),
                ("rowHeaders", Is(Boolean)),
                ("columnHeaders", Is(Boolean)),
                ("fixedRowsTop", Is(Integer)),
                ("fixedColumnsLeft", Is(Integer)),
                ("hiddenRows", Is(Math)),
                ("hiddenColumns", Is(Math)),
            ],
            // Where a link goes and what it shows.
            Ref => &[
                ("url", Is(Text)),
                ("linkText", Is(Text)),
                ("activityId", Is(Text)),
                ("activityUrlPostfix", Is(Text)),
            ],

            // The values.
            Number => &[("value", Is(Number))],
            Integer => &[("valuePreRound", Is(Number)), ("value", Is(Integer))],
            IntComma => &[
                ("value", Is(Text)),
                ("math", Is(Math)),
                ("number", Is(Number)),
            ],
            // A math written as a tuple's entries (ADR 0064 §1).
            Math | Coords => &[
                ("value", Is(Math)),
                ("entries", ListOf(Math)),
                // Its value as a number, and whether it is one (#3646).
                ("number", Is(Math)),
                ("isNumber", Is(Boolean)),
                ("isNumeric", Is(Boolean)),
            ],
            Interval => &[("value", Is(Math))],
            // inputs-ode group
            RightHandSide => &[
                ("value", Is(Math)),
                ("entries", ListOf(Math)),
                ("number", Is(Math)),
                ("isNumber", Is(Boolean)),
                ("isNumeric", Is(Boolean)),
            ],
            CodeEditor => &[
                ("value", Is(Text)),
                ("immediateValue", Is(Text)),
                ("valueChanged", Is(Boolean)),
                ("immediateValueChanged", Is(Boolean)),
                ("resultsLocation", Is(Text)),
                ("initialOpenTab", Is(Text)),
                ("prefill", Is(Text)),
                ("width", Is(Text)),
                ("height", Is(Text)),
            ],
            SubsetOfRealsInput => &[
                ("width", Is(Text)),
                ("height", Is(Text)),
                ("xLabel", Is(Text)),
                ("subsetValue", Is(SubsetOfReals)),
                ("subsetEntered", Is(Math)),
                ("points", Is(Math)),
                ("pointsClosed", Is(Math)),
                ("intervals", Is(Math)),
                ("isolatedPoints", Is(Math)),
                ("additionalPoints", Is(Math)),
                ("xMin", Is(Number)),
                ("xMax", Is(Number)),
                ("dx", Is(Number)),
            ],
            OdeSystem => &[
                // Whether it numbers its equations, not the count COMMON
                // says `number` is.
                ("number", Is(Boolean)),
                ("numbered", Is(Boolean)),
                ("equationNumber", Is(Integer)),
                ("equationTag", Is(Text)),
                ("independentVariable", Is(Math)),
                ("initialIndependentVariableValue", Is(Number)),
                ("chunkSize", Is(Number)),
                ("tolerance", Is(Number)),
                ("maxIterations", Is(Number)),
                ("hideInitialCondition", Is(Boolean)),
                ("numericalSolution", Is(Math)),
                ("rhs", Is(Math)),
                ("initialCondition", Is(Math)),
                ("numericalSolutions", ListOf(Math)),
                ("rhss", ListOf(Math)),
                ("initialConditions", ListOf(Math)),
                ("variables", ListOf(Math)),
            ],
            Text => &[
                ("value", Is(Text)),
                // What it reads as (#2988): its characters, words and list
                // items counted, and the math it is.
                ("numWords", Is(Integer)),
                ("numListItems", Is(Integer)),
                ("math", Is(Math)),
                ("number", Is(Number)),
            ],
            // Its LaTeX, that read as math, and what it reads as (#2866).
            Latex => &[
                ("value", Is(Text)),
                ("numWords", Is(Integer)),
                ("numListItems", Is(Integer)),
                ("math", Is(Math)),
                ("number", Is(Number)),
            ],
            Boolean => &[("value", Is(Boolean))],
            When => &[("value", Is(Boolean)), ("fractionSatisfied", Is(Number))],
            Pluralize => &[
                ("value", Is(Text)),
                ("basedOnNumber", Is(Number)),
                ("math", Is(Math)),
                ("number", Is(Number)),
            ],
            // A part of a math and its top operator (ADR 0104).
            ExtractMath => &[
                ("value", Is(Math)),
                ("operandNumber", Is(Number)),
                ("argumentNumber", Is(Number)),
            ],
            ExtractMathOperator => &[
                ("value", Is(Text)),
                ("math", Is(Math)),
                ("number", Is(Number)),
            ],
            // math-operators group
            SolveEquations => &[
                ("solutions", Is(Math)),
                ("numSolutions", Is(Integer)),
                ("minVar", Is(Number)),
                ("maxVar", Is(Number)),
            ],
            EigenDecomposition => &[
                ("eigenvalues", Is(Math)),
                ("eigenvectors", Is(Math)),
                ("numEigenvectors", Is(Integer)),
            ],
            HasSameFactoring => &[("value", Is(Boolean))],
            Substitute => &[("value", Is(Math))],
            SubstituteText => &[("value", Is(Text))],
            MatchesPattern => &[
                ("value", Is(Boolean)),
                ("patternMatches", Is(Math)),
                ("numMatches", Is(Integer)),
                ("excludeMatches", Is(Math)),
            ],
            ConvertSetToList => &[("value", Is(Math))],
            Iterates => &[("original", Is(Math))],
            Split | TextPieces => &[("original", Is(Text)), ("by", Is(Number))],
            Series => &[
                ("values", ListOf(Number)),
                ("numbers", ListOf(Number)),
                ("x", ListOf(Number)),
                ("minimum", Is(Number)),
                ("quartile1", Is(Number)),
                ("median", Is(Number)),
                ("quartile3", Is(Number)),
                ("maximum", Is(Number)),
                // Held as one math, a list of its outliers (#2960).
                ("outliers", Is(Math)),
            ],
            Evaluate => &[
                ("applied", Code),
                ("function", Is(Function)),
                ("input", Is(Math)),
                ("value", Is(Math)),
                ("formula", Is(Math)),
            ],
            ClampNumber => &[
                ("unclamped", Is(Number)),
                ("atLeastLower", Is(Number)),
                ("value", Is(Number)),
            ],
            WrapNumberPeriodic => &[("operand", Is(Number)), ("value", Is(Number))],
            Abs | Sign | Floor | Ceil => &[("operand", Is(Math)), ("value", Is(Math))],
            Round => &[
                ("operand", Is(Math)),
                ("numDecimals", Is(Integer)),
                ("numDigits", Is(Integer)),
                ("value", Is(Math)),
            ],
            SetSmallToZero => &[
                ("operand", Is(Math)),
                ("threshold", Is(Number)),
                ("value", Is(Math)),
            ],
            Sum | Product | Mean | Median | Min | Max | Mod | Gcd | Lcm | Count => {
                &[("value", Is(Math))]
            }
            Variance | StandardDeviation => &[("population", Is(Boolean)), ("value", Is(Math))],
            And | Or | Xor | Iff | Implies => &[("value", Is(Boolean))],
            Not => &[("operand", Is(Boolean)), ("value", Is(Boolean))],
            IsInteger => &[("operand", Is(Number)), ("value", Is(Boolean))],
            IsBlank => &[("value", Is(Boolean))],
            IsNumber => &[("operand", Is(Math)), ("value", Is(Boolean))],
            IsBetween => &[
                ("limits", Is(Text)),
                ("operand", Is(Number)),
                ("strict", Is(Boolean)),
                ("value", Is(Boolean)),
            ],
            ArgMin | ArgMax | IndexOf | SearchSorted => &[("value", Is(Integer))],
            Matrix => &[("value", Is(Math))],
            SubsetOfReals => &[
                ("value", Is(Math)),
                ("points", Is(Math)),
                ("pointsClosed", Is(Math)),
                ("intervals", Is(Math)),
                ("isolatedPoints", Is(Math)),
            ],
            // A math held as a tuple (ADR 0064 §1).
            Tuple => &[
                ("n", Is(Integer)),
                ("x5", Is(Number)),
                ("x6", Is(Number)),
                ("x7", Is(Number)),
                ("x8", Is(Number)),
                ("coords", Is(Math)),
                ("value", Is(Math)),
            ],
            MathValue => &[("value", Is(Math))],
            // `tails`: a vector list's entries' tails, unnamed (#4850).
            OverValueMathList | OverValueNumberList | OverValuePointList | OverValueVectorList => &[("value", Is(Math)), ("tails", Is(Math))],
            OverValueTextList => &[("written", Is(Text))],
            OverValueBooleanList => &[("written", Is(Text)), ("trueWord", Is(Text))],

            // The inputs.
            NumberInput => &[("value", Is(Number))],
            Slider => &[
                ("from", Is(Number)),
                ("to", Is(Number)),
                ("step", Is(Number)),
                ("preliminaryValue", Is(Number)),
                ("span", Is(Number)),
                ("spanSteps", Is(Number)),
                ("spanStepsEps", Is(Number)),
                ("maxIndex", Is(Integer)),
                ("offset", Is(Number)),
                ("rawIndex", Is(Number)),
                ("roundedIndex", Is(Integer)),
                ("nonNegIndex", Is(Integer)),
                ("clampedIndex", Is(Integer)),
                ("index", Is(Integer)),
                ("scaled", Is(Number)),
                ("items", ListOf(Number)),
                ("value", Is(Number)),
                // Its sizes, as written (slider.drawn).
                ("width", Is(Text)),
                ("height", Is(Text)),
            ],
            ItemSlider => &[
                ("preliminaryValue", Is(Number)),
                ("index", Is(Integer)),
                ("value", Is(Number)),
                ("items", ListOf(Number)),
                ("width", Is(Text)),
                ("height", Is(Text)),
            ],
            TextSlider => &[
                ("preliminaryValue", Is(Text)),
                ("index", Is(Integer)),
                ("value", Is(Text)),
                ("items", ListOf(Text)),
                ("width", Is(Text)),
                ("height", Is(Text)),
            ],
            // Whether a student changed it (ADR 0094).
            BooleanInput => &[("value", Is(Boolean)), ("valueChanged", Is(Boolean))],
            TextInput => &[
                ("value", Is(Text)),
                ("prefill", Is(Text)),
                ("immediateValue", Is(Text)),
                ("valueChanged", Is(Boolean)),
                ("immediateValueChanged", Is(Boolean)),
                // What its value reads as (#2988).
                ("numWords", Is(Integer)),
                ("numListItems", Is(Integer)),
                ("width", Is(Text)),
                ("height", Is(Text)),
            ],
            MathInput => &[
                ("value", Is(Math)),
                ("immediateValue", Is(Math)),
                ("x", Is(Math)),
                ("y", Is(Math)),
                ("z", Is(Math)),
                ("vector", Is(Math)),
                ("valueChanged", Is(Boolean)),
                ("immediateValueChanged", Is(Boolean)),
                ("rawRendererValue", Is(Text)),
            ],
            MatrixInputCell | FractionInputPart => {
                &[("value", Is(Math)), ("immediateValue", Is(Math))]
            }
            FractionInput => &[
                ("value", Is(Math)),
                ("numerator", Is(Math)),
                ("denominator", Is(Math)),
                ("valueChanged", Is(Boolean)),
                ("immediateValue", Is(Math)),
                ("immediateValueChanged", Is(Boolean)),
                ("minComponentWidth", Is(Text)),
            ],
            MatrixInput | BoundMatrixInput => &[
                ("value", Is(Math)),
                ("valueChanged", Is(Boolean)),
                ("immediateValue", Is(Math)),
                ("immediateValueChanged", Is(Boolean)),
                ("minComponentWidth", Is(Text)),
            ],
            MatrixInputRow | SpreadsheetGrid => &[],
            // Its places' texts, as the grid's formulas read them (#2970).
            SpreadsheetRow => &[("packedTexts", Is(Text))],
            // A place of a spreadsheet's grid, read as a cell (ADR 0134).
            SpreadsheetPlace => &[
                ("math", Is(Math)),
                ("number", Is(Number)),
                ("evaluated", Is(Text)),
                ("evaluatedNumber", Is(Number)),
                ("pointX", Is(Number)),
                ("pointY", Is(Number)),
                ("point", Is(Point)),
            ],
            BoundMatrixInputRow => &[("rowIndex", Is(Integer))],
            ChoiceInput => &[
                ("choiceOrder", ListOf(Integer)),
                ("preliminaryIndex", Is(Integer)),
                ("selectedIndex", Is(Integer)),
                ("selectedChoice", Is(Integer)),
                ("submittedChoice", Is(Integer)),
                ("selectedValue", Is(Text)),
                ("valueChanged", Is(Boolean)),
                ("numSelectedIndices", Is(Integer)),
                ("selectedIndices", ListOf(Integer)),
                ("selectedValues", ListOf(Text)),
                ("choiceTexts", ListOf(Text)),
                ("choiceMaths", ListOf(Math)),
                ("numChoices", Is(Integer)),
                // Its submitted choice's feedbacks (#2993).
                ("feedbacks", Is(Text)),
                ("numFeedbacks", Is(Integer)),
            ],
            // As a choice input of texts, its values maths (#3731).
            MathChoiceInput => &[
                ("choiceOrder", ListOf(Integer)),
                ("preliminaryIndex", Is(Integer)),
                ("selectedIndex", Is(Integer)),
                ("selectedChoice", Is(Integer)),
                ("submittedChoice", Is(Integer)),
                ("selectedValue", Is(Math)),
                ("valueChanged", Is(Boolean)),
                ("numSelectedIndices", Is(Integer)),
                ("selectedIndices", ListOf(Integer)),
                ("selectedValues", ListOf(Math)),
                ("choiceTexts", ListOf(Text)),
                ("choiceMaths", ListOf(Math)),
                ("numChoices", Is(Integer)),
                // Its submitted choice's feedbacks (#2993).
                ("feedbacks", Is(Text)),
                ("numFeedbacks", Is(Integer)),
            ],
            Choice => &[
                ("math", Is(Math)),
                ("selected", Is(Boolean)),
                ("selectedRank", Is(Integer)),
                ("submittedRank", Is(Integer)),
                ("submitted", Is(Boolean)),
                // Its feedbacks, while submitted (#2993).
                ("feedbacks", Is(Text)),
                ("numFeedbacks", Is(Integer)),
            ],
            Angle => &[
                ("radians", Is(Math)),
                ("degrees", Is(Math)),
                ("radiansExpr", Is(Math)),
                ("degreesExpr", Is(Math)),
                ("points", ListOf(Point)),
                // Its arc's radius and whether a right angle shows as a
                // square (ADR 0107).
                ("radius", Is(Math)),
                ("radiusExpr", Is(Math)),
                ("emphasizeRightAngle", Is(Boolean)),
            ],

            // Answers and actions.
            Answer => &[
                // What the answer's input decides (ANSWERS-1.3).
                ("response", ByElement),
                ("correct", ByElement),
                ("submitted", ByElement),
                // A hand-graded answer's flag and whether it was answered
                // (ADR 0098).
                ("handGraded", Is(Boolean)),
                ("responded", Is(Boolean)),
                ("responseHasBeenSubmitted", Is(Boolean)),
                // Whether it colors each input by its own credit (ADR 0077).
                ("colorInputsSeparately", Is(Boolean)),
                ("numSubmittedResponses", Is(Integer)),
                ("numResponses", Is(Integer)),
                // `creditByAttempt` (#3760).
                ("numIncorrectSubmissions", Is(Integer)),
                ("creditFactorUsed", Is(Number)),
                // A list response, live and as submitted: the places a
                // `<choiceInput selectMultiple>` chose (ADR 0077, amended).
                ("responseIndices", ListOf(Integer)),
                ("submittedIndices", ListOf(Integer)),
                ("responseTexts", ListOf(Text)),
                ("submittedTexts", ListOf(Text)),
                // Its awards' feedbacks (the structure-pages group).
                ("feedback", Is(Text)),
                ("numFeedbacks", Is(Integer)),
                ("feedbacks", Is(Text)),
            ],
            Response => &[
                ("response", ByElement),
                ("submitted", ByElement),
                ("value", ByElement),
                // A list of texts marked isResponse, its entries live and
                // as submitted (#3668).
                ("responseEntries", ListOf(Text)),
                ("submittedEntries", ListOf(Text)),
                ("responseFlags", ListOf(Boolean)),
                ("submittedFlags", ListOf(Boolean)),
            ],
            Award => &[
                ("awarded", Is(Boolean)),
                ("fractionSatisfied", Is(Number)),
                // Its feedbacks (the structure-pages group).
                ("feedback", Is(Text)),
                ("numFeedbacks", Is(Integer)),
                ("feedbacks", Is(Text)),
            ],
            UpdateValue => &[
                // The reference it writes, and a value of its type (ACTIONS-1.3).
                ("target", Code),
                ("newValue", ByElement),
                ("targetExpr", Code),
            ],
            TriggerSet | CallAction => &[],

            // Shapes.
            // A math, as the current core makes each (CORE-REQUESTS row
            // 117).
            Circle => &[
                ("radius", Is(Math)),
                ("diameter", Is(Math)),
                ("circumference", Is(Math)),
                ("centerX", Is(Number)),
                ("centerY", Is(Number)),
                ("numThroughPoints", Is(Integer)),
                ("numericalCenter", Is(Point)),
                ("throughPoints", ListOf(Point)),
                // A curve's parameter range, none of a circle's.
                ("parMin", Is(Number)),
                ("parMax", Is(Number)),
            ],
            BestFitLine => &[
                ("data", Is(Math)),
                ("points", ListOf(Point)),
                // `y = m x + k`, and its variables as a line's.
                ("equation", Is(Math)),
                ("variables", ListOf(Math)),
            ],
            Line => &[
                ("basedOnDirection", Is(Boolean)),
                // Its equation (REFERENCES-2.2).
                ("equation", Is(Math)),
                ("points", ListOf(Point)),
                ("endpoints", ListOf(Point)),
                // Its equation's variables, `x` and `y` unless written.
                ("variables", ListOf(Math)),
            ],
            EquilibriumLine => &[
                ("basedOnDirection", Is(Boolean)),
                ("equation", Is(Math)),
                ("points", ListOf(Point)),
                ("endpoints", ListOf(Point)),
                // A line's (`Line`).
                ("variables", ListOf(Math)),
            ],
            LineSegment => &[
                // A math, as the current core makes it (CORE-REQUESTS row
                // 117; lineSegment.md's length of a symbolic endpoint).
                ("length", Is(Math)),
                ("mx", Is(Number)),
                ("my", Is(Number)),
                ("basedOnSlopeOrMidpoint", Is(Boolean)),
                ("midpoint", Is(Point)),
                ("endpoint1", Is(Point)),
                ("endpoint2", Is(Point)),
                ("points", ListOf(Point)),
                ("endpoints", ListOf(Point)),
            ],
            Ray => &[
                ("endpointX", Is(Number)),
                ("endpointY", Is(Number)),
                ("throughX", Is(Number)),
                ("throughY", Is(Number)),
                ("directionX", Is(Number)),
                ("directionY", Is(Number)),
                ("endpoint", Is(Point)),
                ("through", Is(Point)),
                ("direction", Is(Vector)),
            ],
            Vector => &[
                // What a drag may move (ADR 0070).
                ("headDraggable", Is(Boolean)),
                ("tailDraggable", Is(Boolean)),
                ("tailX", Is(Number)),
                ("tailY", Is(Number)),
                ("headX", Is(Number)),
                ("headY", Is(Number)),
                ("tailZ", Is(Number)),
                ("headZ", Is(Number)),
                ("tailX4", Is(Number)),
                ("headX4", Is(Number)),
                ("magnitude", Is(Number)),
                ("tail", Is(Point)),
                ("head", Is(Point)),
                ("displacement", Is(Vector)),
            ],
            Polygon | Polyline | Triangle => &[
                ("vertices", ListOf(Point)),
            ],
            // Its vertices are the iterations' points (ADR 0075).
            PolylineOverIterations | PolygonOverIterations => &[("vertices", Is(Math))],
            // Its points' values, as a collect's are (#5629).
            PointListOverIterations => &[("values", Is(Math))],
            ConsiderAsResponses => &[("numResponses", Is(Integer))],
            Rectangle => &[
                ("width", Is(Number)),
                ("height", Is(Number)),
                ("vertices", ListOf(Point)),
            ],
            // Its vertices are its iterations' points (ADR 0091); its
            // center and first vertex the frame they turn in.
            RegularPolygon => &[
                ("circumradius", Is(Number)),
                ("inradius", Is(Number)),
                ("sideLength", Is(Number)),
                ("firstVertexX", Is(Number)),
                ("firstVertexY", Is(Number)),
            ],
            Parabola => &[
                ("a", Is(Number)),
                ("b", Is(Number)),
                ("c", Is(Number)),
                ("vertexX", Is(Number)),
                ("vertexY", Is(Number)),
                ("vertex", Is(Point)),
                ("throughPoints", ListOf(Point)),
                ("equation", Is(Math)),
                ("parMin", Is(Number)),
                ("parMax", Is(Number)),
            ],
            Curve | EquilibriumCurve => &[
                // `function`, `parameterization` or `bezier`, as the
                // current core names a curve's kind.
                ("curveType", Is(Text)),
                ("parMin", Is(Number)),
                ("parMax", Is(Number)),
                ("parametric", Is(Boolean)),
                // A function's graph's expression (ADR 0087).
                ("functionExpr", Is(Math)),
                // Whether its graph is flipped, the variable its children
                // take, a parametric curve's second coordinate's function
                // (ADR 0092).
                ("variableForChild", Is(Math)),
                // A spline's form and tension, as written (ADR 0100).
                ("functionExpr2", Is(Math)),
                ("variable2", Is(Math)),
                ("domainMin2", Is(Number)),
                ("domainMax2", Is(Number)),
                ("domainMinClosed2", Is(Boolean)),
                ("domainMaxClosed2", Is(Boolean)),
                ("evalExpr", Code),
                ("throughPoints", ListOf(Point)),
                ("through", ListOf(Point)),
                // Its points' control directions, control vectors and
                // control points (ADR 0091).
                ("controlDirectionWords", ListOf(Text)),
                ("previousControls", ListOf(Point)),
                ("nextControls", ListOf(Point)),
                ("previousControlPoints", ListOf(Point)),
                ("nextControlPoints", ListOf(Point)),
            ],
            PointListEntry => &[],
            // How it evaluates, as a `<function>`'s (#2866).
            PiecewiseFunction => &[
                ("symbolic", Is(Boolean)),
                ("numInputs", Is(Integer)),
                ("numOutputs", Is(Integer)),
                ("variablesExpr", Code),
                ("evalExpr", Code),
            ],
            // How its function evaluates, as a `<function>`'s (#2866).
            ClampFunction | WrapFunctionPeriodic => &[
                ("symbolic", Is(Boolean)),
                ("symbolicExpr", Code),
                ("evalExpr", Code),
                ("numInputs", Is(Integer)),
                ("numOutputs", Is(Integer)),
            ],
            // A field's function and lattice (ADR 0092).
            SlopeField | VectorField => &[
                ("haveFunction", Is(Boolean)),
                ("variablesExpr", Code),
                ("numInputs", Is(Integer)),
                ("numOutputs", Is(Integer)),
                // An interval per input, as a function's.
                ("domain", ListOf(Math)),
                ("dx", Is(Number)),
                ("dy", Is(Number)),
                ("xoffset", Is(Number)),
                ("yoffset", Is(Number)),
                ("markLength", Is(Number)),
                ("maxMarks", Is(Integer)),
                ("normalize", Is(Boolean)),
            ],
            Function | Derivative => &[
                // Its variables, one math each (#5184).
                ("variables", ListOf(Math)),
                // An interpolated function's pieces as one value, for a
                // reader.
                ("pieces", Code),
                // How it evaluates (ADR 0081).
                ("symbolic", Is(Boolean)),
                ("symbolicExpr", Code),
                ("substitutePost", Code),
                ("evalExpr", Code),
                ("numInputs", Is(Integer)),
                ("numOutputs", Is(Integer)),
                ("variablesExpr", Code),
                ("multiExpr", Code),
                ("domainsExpr", Code),
                // An interval per variable, as the current core's.
                ("domain", ListOf(Math)),
            ],

            // Lists and structure.
            ConditionalContent => &[
                ("choice", Is(Integer)),
                ("liveChoice", Is(Integer)),
                ("updatesWith", Is(Boolean)),
                ("notChosen", Is(Boolean)),
                ("hideWritten", Is(Boolean)),
                ("hidden", Is(Boolean)),
            ],
            Collect => &[("values", Is(Math))],
            RepeatFor => &[("values", Is(Math)), ("products", Is(Math))],
            Case => &[("active", Is(Boolean))],
            AddedChildren => &[("numAdded", Is(Integer))],
            CaseCondition => &[("conditionSatisfied", Is(Boolean))],
            FunctionIterates => &[
                ("numIterates", Is(Integer)),
                ("numIteratesRounded", Is(Integer)),
                ("numIteratesClamped", Is(Integer)),
                ("initialValue", Is(Math)),
                ("initialEntry1", Is(Number)),
                ("initialEntry2", Is(Number)),
                ("initialEntry3", Is(Number)),
                ("initialEntry4", Is(Number)),
                ("initialEntry5", Is(Number)),
                ("initialEntry6", Is(Number)),
                ("initialEntry7", Is(Number)),
                ("initialEntry8", Is(Number)),
                // Its lists of iterates, each a math holding a list.
                ("iterates", Is(Math)),
                ("allIteratesWithInitial", Is(Math)),
                ("numItemsWithInitial", Is(Integer)),
                ("finalIterate", Is(Math)),
            ],
            StructuralSequence
            | StructuralLetterSequence
            | StructuralMathSequence
            | RepeatForSequence
            | RepeatForLetterSequence
            | RepeatForMathSequence => &[
                // Numbers, letters or maths, by its `type` (ADR 0074).
                ("from", ByElement),
                ("step", ByElement),
                ("exclude1", ByElement),
                ("exclude2", ByElement),
                ("exclude3", ByElement),
                ("exclude4", ByElement),
                ("exclude5", ByElement),
                ("exclude6", ByElement),
                ("exclude7", ByElement),
                ("exclude8", ByElement),
                ("exclude9", ByElement),
                ("exclude10", ByElement),
                ("lowercase", Is(Boolean)),
                // The list of its iterations' values, as a repeat's (#4176),
                // and of their products.
                ("values", Is(Math)),
                ("products", Is(Math)),
            ],
            SelectFromSequence => &[("value", ByElement)],
            // The order its items are shown in (ADR 0053), and the order a
            // reader's drag holds a sort's at (ADR 0120 A20).
            Sort | Shuffle => &[
                ("componentOrder", ListOf(Integer)),
                ("pinnedOrder", ListOf(Integer)),
                ("inOrderOfComponents", Is(Boolean)),
            ],
            Intersection | CappedPointList => &[],
            // Whether it compares in any order (LISTS-2.3).
            NumberList | TextList | BooleanList => &[],
            MathList => &[],
            CappedNumberList | CappedTextList | CappedBooleanList | CappedMathList | IndexOfList => {
                &[]
            }
            Sequence | PointList | VectorList
            | CumulativeSum | CumulativeProduct | CumulativeMin | CumulativeMax | Differences
            | SelectPrimeNumbers | SamplePrimeNumbers | IntervalList | MatrixRow | MatrixColumn
            | UntypedList => &[],
            SortIndices => &[],
            // The cut points `bins` lists, held as one math, a list
            // (#2960).
            BinCounts => &[("binEdges", Is(Math))],
            // Its number among the document's equations, as text (ADR
            // 0044, amended), and whether a row is numbered.
            NumberedEquation => &[("equationNumber", Is(Integer)), ("equationTag", Is(Text))],
            MathRow => &[
                ("numbered", Is(Boolean)),
                ("equationNumber", Is(Integer)),
                ("equationTag", Is(Text)),
            ],
            // Its place among the figures and tables as text, and its
            // name, "Figure 2" (#3001); a table's title.
            Figure => &[
                ("figureEnumeration", Is(Text)),
                ("figureName", Is(Text)),
            ],
            Table => &[
                ("tableEnumeration", Is(Text)),
                ("tableName", Is(Text)),
                ("title", Is(Text)),
            ],
            // How many items it holds (LISTS-2.5): `numItems`, as COMMON.
            ItemList => &[],
            // What it counts into, of its `type` (ADR 0078).
            Tally => &[("categories", ByElement)],
            SampleMultivariateRandomNumber => &[
                // Each category's mean and variance (ADR 0086).
                ("means", ListOf(Number)),
                ("variances", ListOf(Number)),
                ("numCategories", Is(Integer)),
                ("numTotal", Is(Integer)),
                ("numDraws", Is(Integer)),
                ("numInCategories", Is(Text)),
            ],
            SummaryStatistics => &[
                ("statisticsToDisplay", Is(Text)),
                ("stdev", Is(Number)),
                ("stderr", Is(Number)),
                ("minimum", Is(Number)),
                ("quartile1", Is(Number)),
                ("median", Is(Number)),
                ("quartile3", Is(Number)),
                ("maximum", Is(Number)),
                ("range", Is(Number)),
                ("sum", Is(Number)),
                // Which statistics it shows, as bits.
                ("statisticsShown", Code),
            ],
            // The parameters of the distribution it draws from, those it
            // has (ADR 0079).
            SelectRandomNumbers | SampleRandomNumbers => &[
                ("means", Is(Text)),
                ("standardDeviations", Is(Text)),
                ("variances", Is(Text)),
                ("weights", Is(Text)),
                ("from", Is(Number)),
                ("to", Is(Number)),
                ("step", Is(Number)),
                ("logMean", Is(Number)),
                ("logStandardDeviation", Is(Number)),
                ("logVariance", Is(Number)),
                ("numTotal", Is(Integer)),
                ("numSuccesses", Is(Integer)),
                ("numDraws", Is(Integer)),
                ("numTrials", Is(Integer)),
                ("probability", Is(Number)),
            ],

            // chemistry group
            Atom => &[
                ("atomicNumber", Is(Integer)),
                ("symbol", Is(Text)),
                ("name", Is(Text)),
                ("group", Is(Integer)),
                ("atomicMass", Is(Number)),
                ("phaseAtSTP", Is(Text)),
                ("chargeOfCommonIon", Is(Integer)),
                ("metalCategory", Is(Text)),
                ("groupName", Is(Text)),
                ("period", Is(Integer)),
                ("ionizationEnergy", Is(Number)),
                ("meltingPoint", Is(Number)),
                ("boilingPoint", Is(Number)),
                ("atomicRadius", Is(Integer)),
                ("density", Is(Number)),
                ("electronegativity", Is(Number)),
                ("electronConfiguration", Is(ElectronConfiguration)),
                ("orbitalDiagram", Is(OrbitalDiagram)),
                ("math", Is(Math)),
            ],
            Ion => &[
                ("atomicNumber", Is(Integer)),
                ("charge", Is(Integer)),
                ("symbol", Is(Text)),
                ("name", Is(Text)),
                ("group", Is(Integer)),
                ("metalCategory", Is(Text)),
                ("groupName", Is(Text)),
                ("period", Is(Integer)),
                ("math", Is(Math)),
            ],
            IonicCompound => &[("math", Is(Math))],
            ElectronConfiguration => &[("value", Is(Math))],
            OrbitalDiagram => &[("value", Is(Text))],
            OrbitalDiagramInput => &[
                ("value", Is(OrbitalDiagram)),
                ("rows", Is(OrbitalDiagram)),
                ("selectedRowIndex", Is(Integer)),
                ("selectedBoxIndex", Is(Integer)),
                ("entered", Is(Boolean)),
                // What it holds, rows of a label and packed boxes.
                ("grid", Code),
            ],
            // structure-pages group
            Paginator => &[
                ("numPages", Is(Integer)),
                ("currentPage", Is(Integer)),
                ("pageStored", Is(Number)),
                ("atMostLast", Is(Number)),
            ],
            PaginatorControls => &[
                ("numPages", Is(Integer)),
                ("currentPage", Is(Integer)),
                ("previousLabel", Is(Text)),
                ("nextLabel", Is(Text)),
                ("pageLabel", Is(Text)),
                ("disabledDirectly", Is(Boolean)),
            ],
            AnimateFromSequence => &[
                ("value", ByElement),
                ("selectedIndex", Is(Integer)),
                ("numValues", Is(Integer)),
                ("animationOn", Is(Boolean)),
                ("animationInterval", Is(Number)),
                ("lastStepAt", Is(Number)),
                ("allowAdjustmentsWhileRunning", Is(Boolean)),
                ("target", Code),
                ("from", Is(Number)),
                ("step", Is(Number)),
                ("exclude1", Is(Number)),
                ("exclude2", Is(Number)),
                ("exclude3", Is(Number)),
                ("exclude4", Is(Number)),
                ("exclude5", Is(Number)),
                ("exclude6", Is(Number)),
                ("exclude7", Is(Number)),
                ("exclude8", Is(Number)),
                ("exclude9", Is(Number)),
                ("exclude10", Is(Number)),
                ("exclude11", Is(Number)),
                ("exclude12", Is(Number)),
                ("exclude13", Is(Number)),
                ("exclude14", Is(Number)),
                ("exclude15", Is(Number)),
                ("exclude16", Is(Number)),
                ("exclude17", Is(Number)),
                ("exclude18", Is(Number)),
                ("exclude19", Is(Number)),
                ("exclude20", Is(Number)),
                ("exclude21", Is(Number)),
                ("exclude22", Is(Number)),
                ("exclude23", Is(Number)),
                ("exclude24", Is(Number)),
                ("exclude25", Is(Number)),
                ("exclude26", Is(Number)),
                ("exclude27", Is(Number)),
                ("exclude28", Is(Number)),
                ("exclude29", Is(Number)),
                ("exclude30", Is(Number)),
                ("indexStored", Is(Number)),
                ("zeroBased", Is(Number)),
                ("quotient", Is(Number)),
                ("laps", Is(Number)),
                ("multiple", Is(Number)),
                ("entry", Is(Number)),
                ("letters", Is(Boolean)),
                ("lowercase", Is(Boolean)),
                ("hasTarget", Is(Boolean)),
                ("direction", Code),
                ("currentAnimationDirection", Is(Text)),
            ],
            // regions-geometry group
            // Where named in its point, its attributes read back (CORE-REQUESTS
            // row 198).
            AttractTo => &[
                ("threshold", Is(Number)),
                ("relativeToGraphScales", Is(Boolean)),
            ],
            AttractToGrid => &[
                ("dx", Is(Number)),
                ("dy", Is(Number)),
                ("xOffset", Is(Number)),
                ("yOffset", Is(Number)),
                ("xThreshold", Is(Number)),
                ("yThreshold", Is(Number)),
                ("includeGridlines", Is(Boolean)),
                ("dz", Is(Number)),
                ("zOffset", Is(Number)),
                ("zThreshold", Is(Number)),
            ],
            ConstrainTo | ConstrainToInterior => &[("relativeToGraphScales", Is(Boolean))],
            ConstrainToGrid => &[
                ("dx", Is(Number)),
                ("dy", Is(Number)),
                ("dz", Is(Number)),
                ("xOffset", Is(Number)),
                ("yOffset", Is(Number)),
                ("zOffset", Is(Number)),
            ],
            ConstrainToGraph => &[("buffer", Is(Number))],
            AttractToConstraint => &[("threshold", Is(Number))],
            ConstraintUnion => &[],
            RegionBetweenCurves => &[
                ("boundaryValue1", Is(Number)),
                ("boundaryValue2", Is(Number)),
                ("boundaryValues", ListOf(Number)),
                ("function1", Code),
                ("variable1", Code),
                ("domainMin1", Is(Number)),
                ("domainMax1", Is(Number)),
                ("domainMinClosed1", Is(Boolean)),
                ("domainMaxClosed1", Is(Boolean)),
                ("flipFunctions", Is(Boolean)),
                ("haveFunctions", Is(Boolean)),
                ("function2", Code),
                ("variable2", Code),
                ("domainMin2", Is(Number)),
                ("domainMax2", Is(Number)),
                ("domainMinClosed2", Is(Boolean)),
                ("domainMaxClosed2", Is(Boolean)),
                // A renderer's run of sampled values, read together.
                ("samples1", Code),
                ("samples2", Code),
            ],
            RegionBetweenCurveXAxis => &[
                ("boundaryValue1", Is(Number)),
                ("boundaryValue2", Is(Number)),
                ("boundaryValues", ListOf(Number)),
                ("function1", Code),
                ("variable1", Code),
                ("domainMin1", Is(Number)),
                ("domainMax1", Is(Number)),
                ("domainMinClosed1", Is(Boolean)),
                ("domainMaxClosed1", Is(Boolean)),
                ("haveFunction", Is(Boolean)),
                // A renderer's run of sampled values, read together.
                ("samples1", Code),
            ],
            RegionHalfPlane => &[
                ("horizontal", Is(Boolean)),
                ("boundaryValue", Is(Number)),
                ("greaterThan", Is(Boolean)),
            ],
            PeriodicSet => &[
                ("value", Is(Math)),
                ("offsets", Is(Math)),
                ("numOffsets", Is(Integer)),
                ("period", Is(Math)),
                ("minIndex", Is(Number)),
                ("maxIndex", Is(Number)),
                ("redundantOffsets", Is(Boolean)),
                ("asList", Is(Math)),
            ],
            Chart => &[
                ("aspectRatio", Is(Number)),
                ("barWidth", Is(Number)),
                ("title", Is(Text)),
                ("categories", ListOf(Text)),
                ("size", Is(Text)),
                ("width", Is(Number)),
                ("values", ListOf(Number)),
                ("numValues", Is(Integer)),
                ("numSeries", Is(Integer)),
                ("showLegend", Is(Boolean)),
                ("xLabel", Is(Text)),
                ("yLabel", Is(Text)),
                // Its `closed` attribute read back (ADR 0124): which end
                // of its bins is closed, not COMMON's boolean.
                ("closed", Is(Text)),
                // What its drawing chooses (#2960): the extents of its
                // axes, and a histogram's cut points and counts, each
                // held as one math, a list.
                ("xMin", Is(Number)),
                ("yMin", Is(Number)),
                ("xMax", Is(Number)),
                ("yMax", Is(Number)),
                ("binEdges", Is(Math)),
                ("binCounts", Is(Math)),
            ],
            CobwebPolyline => &[
                ("vertices", ListOf(Point)),
                ("attractThreshold", Is(Number)),
                ("lockToSolution", Is(Boolean)),
                ("numIterationsRequired", Is(Integer)),
                ("initialPointX1", Is(Number)),
                ("initialPointX2", Is(Number)),
                ("initialPoint", Is(Point)),
                ("numGradedVertices", Is(Integer)),
                ("numCorrectVertices", Is(Integer)),
                ("fractionCorrectVertices", Is(Number)),
                ("numGradedVerticesAdjusted", Is(Integer)),
                ("fractionCorrectVerticesAdjusted", Is(Number)),
                ("numIterateValues", Is(Integer)),
                ("correctVertices", ListOf(Boolean)),
                ("iterateValues", ListOf(Number)),
            ],
            Pegboard => &[
                ("dx", Is(Number)),
                ("dy", Is(Number)),
                ("xOffset", Is(Number)),
                ("yOffset", Is(Number)),
            ],

            #[cfg(test)]
            TestValue => &[("value", Is(Number)), ("double", Is(Number))],
            #[cfg(test)]
            TestShape => &[("a", Is(Number)), ("b", Is(Number)), ("sum", Is(Number))],
            #[cfg(test)]
            TestList => &[("points", ListOf(Point))],
        }
    }
}

impl PropType {
    /// Whether a value of this type is a number (an integer is one): what
    /// reads a text as the number it writes (REFERENCES-2.2; ADR 0064 §3).
    pub(crate) fn is_number(self) -> bool {
        matches!(self, Is(t) if super::is_a(t, C::Number))
    }

    /// Whether a value of this type is true or false.
    pub(crate) fn is_boolean(self) -> bool {
        matches!(self, Is(t) if super::is_a(t, C::Boolean))
    }

    /// The type of `[k]` on a value of this type (ADR 0076 §6): an entry of
    /// a list; a coordinate of a point or a vector; an entry of a math,
    /// itself a math. `None` for a type with no entries (a scalar index is
    /// an error at load, DIAGNOSTICS-2.7).
    pub fn entry(self) -> Option<PropType> {
        match self {
            ListOf(t) => Some(Is(t)),
            ByElement => Some(ByElement),
            Code => None,
            Is(t) if super::is_a(t, C::Point) || super::is_a(t, C::Vector) => Some(Is(C::Number)),
            Is(t) if super::is_a(t, C::Math) && !super::is_a(t, C::Number) => Some(Is(C::Math)),
            Is(_) => None,
        }
    }

    /// Whether planning's reading of a reference of this type
    /// (`ValueKind`, read off how the prop is held) is one the type allows
    /// (ADR 0076 §9): a text held as text; a math, a number or a boolean
    /// in a number cell or as an expression; a point or a vector as its
    /// coordinates; a list as a list. A code, and a type the element
    /// decides, may be held as anything.
    pub(crate) fn allows(self, kind: crate::compile::api::ValueKind) -> bool {
        use super::is_a;
        use crate::compile::api::ValueKind as K;
        match self {
            Code | ByElement => true,
            ListOf(_) => matches!(kind, K::List | K::Point),
            Is(t) => match kind {
                K::Text => is_a(t, C::Text),
                K::Boolean => is_a(t, C::Boolean),
                K::Math => is_a(t, C::Math),
                // A number cell: a number, a math held as one, a boolean
                // held as 0 or 1.
                K::Number => is_a(t, C::Math) || is_a(t, C::Boolean),
                K::Point => is_a(t, C::Point) || is_a(t, C::Vector),
                K::List => false,
            },
        }
    }
}

impl crate::components::EntryKind {
    /// The type of an entry of this kind, when the kind is one type.
    pub fn author_type(self) -> Option<PropType> {
        use crate::components::EntryKind as E;
        match self {
            E::Number => Some(Is(C::Number)),
            E::Text => Some(Is(C::Text)),
            E::Boolean => Some(Is(C::Boolean)),
            E::Math => Some(Is(C::Math)),
            E::Point => Some(Is(C::Point)),
            E::Any => None,
        }
    }
}

impl ComponentType {
    /// The type of the prop `sel` selects on the type: by its name, or a
    /// coordinate of an item of its list.
    pub fn sel_type(self, sel: crate::components::PropSel) -> Option<PropType> {
        use crate::components::{PropAt, PropSel};
        match sel {
            PropSel::At(PropAt::Coord(..)) => Some(Is(C::Number)),
            _ => self.prop_type(&self.sel_name(sel)),
        }
    }
}

impl PropType {
    /// What planning reads a reference of this type as (`ValueKind`), from
    /// the type alone (ADR 0076, Migration step 5): a text, a boolean, a
    /// point or vector's coordinates, a number, a math, a list. `None` for
    /// an object, and for a type the element decides.
    pub(crate) fn value_kind(self) -> Option<crate::compile::api::ValueKind> {
        // Asked of every reference, and a type's answer walks what it is
        // a, so each type's is found once.
        static OF_TYPE: std::sync::OnceLock<
            [Option<crate::compile::api::ValueKind>; C::ALL.len()],
        > = std::sync::OnceLock::new();
        match self {
            Is(t) => OF_TYPE
                .get_or_init(|| std::array::from_fn(|i| Is(C::ALL[i]).finds_value_kind()))
                [t as usize],
            _ => self.finds_value_kind(),
        }
    }

    /// [`Self::value_kind`], worked out from the types' declarations.
    pub(super) fn finds_value_kind(self) -> Option<crate::compile::api::ValueKind> {
        use super::is_a;
        use crate::compile::api::ValueKind as K;
        match self {
            // What the core makes of an element the author named
            // otherwise (`mathValue`) is of the kind of what it presents.
            Is(t) if let super::TypeDecl::Presents(other) = t.type_decl() => {
                Is(other).finds_value_kind()
            }
            Is(t) if is_a(t, C::Text) => Some(K::Text),
            Is(t) if is_a(t, C::Boolean) => Some(K::Boolean),
            Is(t) if is_a(t, C::Point) || is_a(t, C::Vector) => Some(K::Point),
            Is(t) if is_a(t, C::Number) => Some(K::Number),
            Is(t) if is_a(t, C::Math) => Some(K::Math),
            Is(_) | ByElement => None,
            ListOf(_) => Some(K::List),
            Code => Some(K::Number),
        }
    }
}

impl PropType {
    /// Whether a value of this type is one number: a `<number>`, an
    /// `<integer>`. A text given whole where one is wanted is read as the
    /// number it writes, as a `<number>` of the text reads it (#4346).
    pub fn wants_number(self) -> bool {
        matches!(self, Is(t) if super::is_a(t, C::Number))
    }

    /// Whether a value of this type is held as a string id (ADR 0076 §9,
    /// each type's representations): `Some(true)` for a text,
    /// `Some(false)` for every other type an author names, `None` for a
    /// code or a type the element decides, which may be held either way.
    pub fn held_as_text(self) -> Option<bool> {
        match self {
            Is(t) => Some(super::is_a(t, C::Text)),
            ListOf(t) => Some(super::is_a(t, C::Text)),
            ByElement | Code => None,
        }
    }
}
