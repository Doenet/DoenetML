//! The actions the current core gives each tag, by its components'
//! `this.actions` (packages/doenetml-worker-javascript/src/components, with
//! the classes they extend), and the ones every component has. A
//! `<callAction>` naming one of these that the cells core lacks is a gap
//! of this core, a warning; naming one the tag has in neither core is an
//! author's error (ACTIONS-1.5). A component is measured on screen where
//! its tag has `recordVisibilityChange` (`Document::records_visibility`).
//! The current core's test src/test/cells/currentActions.test.ts holds the
//! table to its classes, and writes it again when they change.

/// The actions every component of the current core has.
pub(crate) const EVERY_TAG: &[&str] = &["copyDoenetMLToClipboard"];

/// Each tag's actions in the current core: tags that have the same, then
/// those actions, each separated by a space.
pub(crate) const BY_TAGS: &[(&str, &str)] = &[
    (
        "DiscreteSimulationResultList",
        "onChange recordVisibilityChange",
    ),
    (
        "abs argMax argMin ceil clampNumber convertSetToList coords count \
         electronConfiguration evaluate extractMath floor gcd interval intervalList lcm m \
         math mathList matrix matrixColumn matrixRow max md mdn me mean median men min \
         mod mrow periodicSet product rightHandSide round setSmallToZero sign \
         standardDeviation subsetOfReals sum tupleList variance wrapNumberPeriodic",
        "mathClicked mathFocused moveMath",
    ),
    (
        "activity aside definition example exercise exercises externalContent note \
         objectives paragraphs part problem problems proof question section \
         standinForFutureLayoutTag subsection subsubsection task theorem",
        "addChildren closeSection deleteChildren recordVisibilityChange revealSection \
         submitAllAnswers",
    ),
    (
        "animateFromSequence",
        "advanceAnimation changedAnimationOn startAnimation stopAnimation toggleAnimation",
    ),
    ("answer", "submitAnswer"),
    (
        "bestFitLine equilibriumLine line",
        "lineClicked lineFocused moveLine switchLine",
    ),
    (
        "blockQuote caption card cascade chart description displayDoenetML embed figure \
         orbitalDiagram pre premise response sbsGroup sideBySide stack summaryStatistics \
         table",
        "recordVisibilityChange",
    ),
    ("booleanInput", "focusChanged moveInput updateBoolean"),
    (
        "callAction",
        "callAction callActionIfTriggerNewlyTrue moveButton",
    ),
    (
        "cardSort",
        "clearMatches recordVisibilityChange setMatch setMatchWith submitAnswer",
    ),
    (
        "cascadeMessage conclusion div document introduction li ol p statement ul",
        "recordVisibilityChange submitAllAnswers",
    ),
    ("choiceInput", "focusChanged updateSelectedIndices"),
    (
        "circle",
        "changeRadius changeVectorControlDirection circleClicked circleFocused \
         curveClicked curveFocused moveCircle moveControlVector moveThroughPoint \
         switchCurve",
    ),
    (
        "cobwebPolyline polyline",
        "finalizePolylinePosition movePolyline movePolylineCenter polylineClicked \
         polylineFocused reflectPolyline",
    ),
    (
        "codeEditor",
        "recordVisibilityChange updateImmediateValue updateValue",
    ),
    (
        "controlVectors vector vectorList",
        "moveVector moveVectorSinglePoint vectorClicked vectorFocused",
    ),
    (
        "curve equilibriumCurve parabola",
        "changeVectorControlDirection curveClicked curveFocused moveControlVector \
         moveThroughPoint switchCurve",
    ),
    (
        "discreteSimulationResultPolyline",
        "finalizePolylinePosition movePolyline polylineClicked polylineFocused",
    ),
    (
        "endpoint equilibriumPoint point pointList",
        "movePoint pointClicked pointFocused switchPoint",
    ),
    (
        "extractMathOperator h intComma latex pluralize text textList topic",
        "moveText textClicked textFocused",
    ),
    ("feedback", "recordVisibilityChange updateHide"),
    ("fractionInput", "focusChanged"),
    (
        "givenAnswer solution",
        "closeSolution recordVisibilityChange revealSolution",
    ),
    (
        "graph",
        "addChildren changeAxisLimits deleteChildren recordVisibilityChange",
    ),
    ("hint", "closeHint recordVisibilityChange revealHint"),
    (
        "image",
        "imageClicked imageFocused moveImage recordVisibilityChange",
    ),
    (
        "integer number numberList",
        "moveNumber numberClicked numberFocused",
    ),
    ("label xLabel yLabel", "labelClicked labelFocused moveLabel"),
    (
        "lineSegment",
        "lineSegmentClicked lineSegmentFocused moveLineSegment moveLineSegmentSinglePoint",
    ),
    (
        "matching",
        "clearMatches recordVisibilityChange setMatch submitAnswer",
    ),
    (
        "mathInput",
        "focusChanged moveInput updateRawValue updateValue",
    ),
    ("matrixInput", "focusChanged updateNumColumns updateNumRows"),
    (
        "orbitalDiagramInput",
        "addBox addDownArrow addRow addUpArrow recordVisibilityChange removeArrow \
         removeBox removeRow selectBox selectRow updateRowText",
    ),
    ("paginator", "recordVisibilityChange setPage"),
    ("parsons", "focusChanged updateArrangement"),
    (
        "polygon",
        "finalizePolylinePosition movePolygon movePolygonCenter movePolyline \
         movePolylineCenter polygonClicked polygonFocused polylineClicked polylineFocused \
         reflectPolygon reflectPolyline",
    ),
    ("pretzel", "recordVisibilityChange submitAnswer"),
    ("ray", "moveRay rayClicked rayFocused"),
    (
        "rectangle",
        "changeHeight changeWidth finalizePolylinePosition movePolygon movePolygonCenter \
         movePolyline movePolylineCenter moveRectangleCenter polygonClicked \
         polygonFocused polylineClicked polylineFocused reflectPolygon reflectPolyline",
    ),
    ("ref", "navigateToTarget"),
    (
        "regularPolygon",
        "changeRadius finalizePolylinePosition movePolygon movePolygonCenter movePolyline \
         movePolylineCenter polygonClicked polygonFocused polylineClicked polylineFocused \
         reflectPolygon reflectPolyline",
    ),
    (
        "sampleMultivariateRandomNumber samplePrimeNumbers sampleRandomNumbers",
        "resample",
    ),
    ("slider", "changeValue"),
    ("span", "submitAllAnswers"),
    (
        "spreadsheet",
        "addChildren deleteChildren onChange recordVisibilityChange",
    ),
    ("stickyGroup", "addChildren deleteChildren"),
    (
        "subsetOfRealsInput",
        "addPoint clear deletePoint movePoint recordVisibilityChange setToR \
         toggleInterval togglePoint",
    ),
    (
        "tabular",
        "addChildren deleteChildren recordVisibilityChange",
    ),
    (
        "textInput",
        "focusChanged moveInput updateImmediateValue updateValue",
    ),
    (
        "triangle",
        "finalizePolylinePosition movePolygon movePolygonCenter movePolyline \
         movePolylineCenter moveTriangleCenter polygonClicked polygonFocused \
         polylineClicked polylineFocused reflectPolygon reflectPolyline",
    ),
    (
        "triggerSet",
        "moveButton triggerActions triggerActionsIfTriggerNewlyTrue",
    ),
    (
        "updateValue",
        "moveButton updateValue updateValueIfTriggerNewlyTrue",
    ),
    (
        "video",
        "pauseVideo playVideo recordVideoCompleted recordVideoPaused recordVideoReady \
         recordVideoSkipped recordVideoSourceChanged recordVideoStarted \
         recordVideoWatched recordVisibilityChange setTime",
    ),
];

/// Whether the current core gives a `<tag>` the action `name`.
pub(crate) fn has(tag: &str, name: &str) -> bool {
    let holds = |words: &str, word: &str| words.split(' ').any(|w| w.eq_ignore_ascii_case(word));
    EVERY_TAG.iter().any(|a| a.eq_ignore_ascii_case(name))
        || (BY_TAGS.iter()).any(|(tags, acts)| holds(tags, tag) && holds(acts, name))
}
