//! The actions the current core gives each tag, by its components'
//! `this.actions` (packages/doenetml-worker-javascript/src/components, with
//! the classes they extend), and the ones every component has. A
//! `<callAction>` naming one of these that the cells core lacks is a gap
//! of this core, a warning; naming one the tag has in neither core is an
//! author's error (ACTIONS-1.5). Generated from those sources on
//! 2026-12-22; add a row by hand when the current core gains an action.

/// The actions every component of the current core has.
pub(crate) const EVERY_TAG: &[&str] = &["copyDoenetMLToClipboard"];

/// Each tag's own actions in the current core, by tag.
pub(crate) const BY_TAG: &[(&str, &[&str])] = &[
    (
        "DiscreteSimulationResultList",
        &["onChange", "recordVisibilityChange"],
    ),
    ("_dynamicChildren", &["addChildren", "deleteChildren"]),
    (
        "_fractionInputComponent",
        &["focusChanged", "updateRawValue", "updateValue"],
    ),
    ("_input", &["focusChanged"]),
    (
        "_listIndexOperator",
        &["mathClicked", "mathFocused", "moveMath"],
    ),
    ("_matchingItem", &["recordVisibilityChange"]),
    (
        "_mathListInput",
        &["focusChanged", "moveInput", "updateRawValue", "updateValue"],
    ),
    ("_mathOperator", &["mathClicked", "mathFocused", "moveMath"]),
    (
        "_mathOperatorOneInput",
        &["mathClicked", "mathFocused", "moveMath"],
    ),
    (
        "_matrixComponentInput",
        &["focusChanged", "updateRawValue", "updateValue"],
    ),
    (
        "_repeatPointList",
        &["movePoint", "pointClicked", "pointFocused", "switchPoint"],
    ),
    ("_variableName", &["mathClicked", "mathFocused", "moveMath"]),
    (
        "animateFromSequence",
        &[
            "advanceAnimation",
            "changedAnimationOn",
            "startAnimation",
            "stopAnimation",
            "toggleAnimation",
        ],
    ),
    ("answer", &["submitAnswer"]),
    (
        "bestFitLine",
        &["lineClicked", "lineFocused", "moveLine", "switchLine"],
    ),
    ("blockQuote", &["recordVisibilityChange"]),
    (
        "booleanInput",
        &["focusChanged", "moveInput", "updateBoolean"],
    ),
    (
        "callAction",
        &["callAction", "callActionIfTriggerNewlyTrue", "moveButton"],
    ),
    ("caption", &["recordVisibilityChange"]),
    ("card", &["recordVisibilityChange"]),
    (
        "cardSort",
        &[
            "clearMatches",
            "recordVisibilityChange",
            "setMatch",
            "setMatchWith",
            "submitAnswer",
        ],
    ),
    ("cascade", &["recordVisibilityChange"]),
    ("chart", &["recordVisibilityChange"]),
    ("choiceInput", &["focusChanged", "updateSelectedIndices"]),
    (
        "circle",
        &[
            "changeRadius",
            "changeVectorControlDirection",
            "circleClicked",
            "circleFocused",
            "curveClicked",
            "curveFocused",
            "moveCircle",
            "moveControlVector",
            "moveThroughPoint",
            "switchCurve",
        ],
    ),
    (
        "cobwebPolyline",
        &[
            "finalizePolylinePosition",
            "movePolyline",
            "movePolylineCenter",
            "polylineClicked",
            "polylineFocused",
            "reflectPolyline",
        ],
    ),
    (
        "codeEditor",
        &[
            "recordVisibilityChange",
            "updateImmediateValue",
            "updateValue",
        ],
    ),
    ("coords", &["mathClicked", "mathFocused", "moveMath"]),
    (
        "curve",
        &[
            "changeVectorControlDirection",
            "curveClicked",
            "curveFocused",
            "moveControlVector",
            "moveThroughPoint",
            "switchCurve",
        ],
    ),
    ("description", &["recordVisibilityChange"]),
    (
        "discreteSimulationResultPolyline",
        &[
            "finalizePolylinePosition",
            "movePolyline",
            "polylineClicked",
            "polylineFocused",
        ],
    ),
    ("document", &["recordVisibilityChange", "submitAllAnswers"]),
    (
        "electronConfiguration",
        &["mathClicked", "mathFocused", "moveMath"],
    ),
    ("embed", &["recordVisibilityChange"]),
    (
        "endpoint",
        &["movePoint", "pointClicked", "pointFocused", "switchPoint"],
    ),
    (
        "equilibriumCurve",
        &[
            "changeVectorControlDirection",
            "curveClicked",
            "curveFocused",
            "moveControlVector",
            "moveThroughPoint",
            "switchCurve",
        ],
    ),
    (
        "equilibriumLine",
        &["lineClicked", "lineFocused", "moveLine", "switchLine"],
    ),
    (
        "equilibriumPoint",
        &["movePoint", "pointClicked", "pointFocused", "switchPoint"],
    ),
    ("evaluate", &["mathClicked", "mathFocused", "moveMath"]),
    ("feedback", &["recordVisibilityChange", "updateHide"]),
    ("figure", &["recordVisibilityChange"]),
    (
        "graph",
        &[
            "addChildren",
            "changeAxisLimits",
            "deleteChildren",
            "recordVisibilityChange",
        ],
    ),
    (
        "hint",
        &["closeHint", "recordVisibilityChange", "revealHint"],
    ),
    (
        "image",
        &[
            "imageClicked",
            "imageFocused",
            "moveImage",
            "recordVisibilityChange",
        ],
    ),
    ("intComma", &["moveText", "textClicked", "textFocused"]),
    ("integer", &["moveNumber", "numberClicked", "numberFocused"]),
    ("interval", &["mathClicked", "mathFocused", "moveMath"]),
    ("label", &["labelClicked", "labelFocused", "moveLabel"]),
    (
        "line",
        &["lineClicked", "lineFocused", "moveLine", "switchLine"],
    ),
    (
        "lineSegment",
        &[
            "lineSegmentClicked",
            "lineSegmentFocused",
            "moveLineSegment",
            "moveLineSegmentSinglePoint",
        ],
    ),
    (
        "matching",
        &[
            "clearMatches",
            "recordVisibilityChange",
            "setMatch",
            "submitAnswer",
        ],
    ),
    ("math", &["mathClicked", "mathFocused", "moveMath"]),
    (
        "mathInput",
        &["focusChanged", "moveInput", "updateRawValue", "updateValue"],
    ),
    ("matrix", &["mathClicked", "mathFocused", "moveMath"]),
    ("number", &["moveNumber", "numberClicked", "numberFocused"]),
    ("orbitalDiagram", &["recordVisibilityChange"]),
    (
        "orbitalDiagramInput",
        &[
            "addBox",
            "addDownArrow",
            "addRow",
            "addUpArrow",
            "recordVisibilityChange",
            "removeArrow",
            "removeBox",
            "removeRow",
            "selectBox",
            "selectRow",
            "updateRowText",
        ],
    ),
    ("p", &["recordVisibilityChange", "submitAllAnswers"]),
    (
        "parabola",
        &[
            "changeVectorControlDirection",
            "curveClicked",
            "curveFocused",
            "moveControlVector",
            "moveThroughPoint",
            "switchCurve",
        ],
    ),
    ("parsons", &["focusChanged", "updateArrangement"]),
    ("periodicSet", &["mathClicked", "mathFocused", "moveMath"]),
    ("pluralize", &["moveText", "textClicked", "textFocused"]),
    (
        "point",
        &["movePoint", "pointClicked", "pointFocused", "switchPoint"],
    ),
    (
        "pointList",
        &["movePoint", "pointClicked", "pointFocused", "switchPoint"],
    ),
    (
        "polygon",
        &[
            "finalizePolylinePosition",
            "movePolygon",
            "movePolygonCenter",
            "movePolyline",
            "movePolylineCenter",
            "polygonClicked",
            "polygonFocused",
            "polylineClicked",
            "polylineFocused",
            "reflectPolygon",
            "reflectPolyline",
        ],
    ),
    (
        "polyline",
        &[
            "finalizePolylinePosition",
            "movePolyline",
            "movePolylineCenter",
            "polylineClicked",
            "polylineFocused",
            "reflectPolyline",
        ],
    ),
    ("premise", &["recordVisibilityChange"]),
    ("pretzel", &["recordVisibilityChange", "submitAnswer"]),
    ("ray", &["moveRay", "rayClicked", "rayFocused"]),
    (
        "rectangle",
        &[
            "changeHeight",
            "changeWidth",
            "finalizePolylinePosition",
            "movePolygon",
            "movePolygonCenter",
            "movePolyline",
            "movePolylineCenter",
            "moveRectangleCenter",
            "polygonClicked",
            "polygonFocused",
            "polylineClicked",
            "polylineFocused",
            "reflectPolygon",
            "reflectPolyline",
        ],
    ),
    ("ref", &["navigateToTarget"]),
    (
        "regularPolygon",
        &[
            "changeRadius",
            "finalizePolylinePosition",
            "movePolygon",
            "movePolygonCenter",
            "movePolyline",
            "movePolylineCenter",
            "polygonClicked",
            "polygonFocused",
            "polylineClicked",
            "polylineFocused",
            "reflectPolygon",
            "reflectPolyline",
        ],
    ),
    ("response", &["recordVisibilityChange"]),
    ("sampleMultivariateRandomNumber", &["resample"]),
    ("samplePrimeNumbers", &["resample"]),
    ("sampleRandomNumbers", &["resample"]),
    // Not `resample`, which the current core gives it through the sampler
    // it extends: a selection is made once (sampleRandomNumbers.select-no-resample).
    ("slider", &["changeValue"]),
    (
        "spreadsheet",
        &[
            "addChildren",
            "deleteChildren",
            "onChange",
            "recordVisibilityChange",
        ],
    ),
    ("stickyGroup", &["addChildren", "deleteChildren"]),
    ("subsetOfReals", &["mathClicked", "mathFocused", "moveMath"]),
    (
        "subsetOfRealsInput",
        &[
            "addPoint",
            "clear",
            "deletePoint",
            "movePoint",
            "recordVisibilityChange",
            "setToR",
            "toggleInterval",
            "togglePoint",
        ],
    ),
    ("summaryStatistics", &["recordVisibilityChange"]),
    ("table", &["recordVisibilityChange"]),
    (
        "tabular",
        &["addChildren", "deleteChildren", "recordVisibilityChange"],
    ),
    ("text", &["moveText", "textClicked", "textFocused"]),
    (
        "textInput",
        &[
            "focusChanged",
            "moveInput",
            "updateImmediateValue",
            "updateValue",
        ],
    ),
    (
        "triangle",
        &[
            "finalizePolylinePosition",
            "movePolygon",
            "movePolygonCenter",
            "movePolyline",
            "movePolylineCenter",
            "moveTriangleCenter",
            "polygonClicked",
            "polygonFocused",
            "polylineClicked",
            "polylineFocused",
            "reflectPolygon",
            "reflectPolyline",
        ],
    ),
    (
        "triggerSet",
        &[
            "moveButton",
            "triggerActions",
            "triggerActionsIfTriggerNewlyTrue",
        ],
    ),
    (
        "updateValue",
        &["moveButton", "updateValue", "updateValueIfTriggerNewlyTrue"],
    ),
    (
        "vector",
        &[
            "moveVector",
            "moveVectorSinglePoint",
            "vectorClicked",
            "vectorFocused",
        ],
    ),
    (
        "vectorList",
        &[
            "moveVector",
            "moveVectorSinglePoint",
            "vectorClicked",
            "vectorFocused",
        ],
    ),
    (
        "video",
        &[
            "pauseVideo",
            "playVideo",
            "recordVideoCompleted",
            "recordVideoPaused",
            "recordVideoReady",
            "recordVideoSkipped",
            "recordVideoSourceChanged",
            "recordVideoStarted",
            "recordVideoWatched",
            "recordVisibilityChange",
            "setTime",
        ],
    ),
];

/// Whether the current core gives a `<tag>` the action `name`.
pub(crate) fn has(tag: &str, name: &str) -> bool {
    EVERY_TAG.iter().any(|a| a.eq_ignore_ascii_case(name))
        || BY_TAG
            .iter()
            .find(|(t, _)| t.eq_ignore_ascii_case(tag))
            .is_some_and(|(_, acts)| acts.iter().any(|a| a.eq_ignore_ascii_case(name)))
}
