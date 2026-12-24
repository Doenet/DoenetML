/**
 * What the JS core knows of component types that the cells view does not
 * send, taken from the JS core's component classes (#2925): which types are
 * graphical (`_graphical`), whose unconverted descendants a graph reports
 * unsupported (`doenet-w0084`), and the text type each text-like graph
 * child is drawn as (`graphTextType`). Generated from
 * `createComponentInfoObjects()`; regenerate them if those classes change,
 * until the JS core is removed.
 */

/** The types that inherit from `_graphical`. */
export const GRAPHICAL_TYPES = new Set([
    "angle",
    "bestFitLine",
    "circle",
    "cobwebPolyline",
    "curve",
    "discreteSimulationResultPolyline",
    "endpoint",
    "equilibriumCurve",
    "equilibriumLine",
    "equilibriumPoint",
    "legend",
    "line",
    "lineSegment",
    "parabola",
    "pegboard",
    "point",
    "polygon",
    "polyline",
    "ray",
    "rectangle",
    "regionBetweenCurveXAxis",
    "regionBetweenCurves",
    "regionHalfPlane",
    "regularPolygon",
    "slopeField",
    "stickyGroup",
    "triangle",
    "vector",
    "vectorField",
]);

/**
 * The text type (`GRAPH_TEXT_CONTENT_VARIABLES`) each text-like graph child
 * is drawn as: its own, or the one it inherits from. The axis labels
 * (`xLabel`, `yLabel`), which `graphTextType` also names, are the graph's
 * own and drawn as its axes'.
 */
export const GRAPH_TEXT_TYPES: Record<string, string> = {
    abs: "math",
    argMax: "math",
    argMin: "math",
    ceil: "math",
    clampNumber: "math",
    convertSetToList: "math",
    coords: "math",
    count: "math",
    electronConfiguration: "math",
    evaluate: "math",
    extractMath: "math",
    extractMathOperator: "text",
    floor: "math",
    gcd: "math",
    h: "text",
    intComma: "text",
    integer: "number",
    interval: "math",
    label: "label",
    latex: "text",
    lcm: "math",
    m: "m",
    math: "math",
    matrix: "math",
    max: "math",
    md: "md",
    mdn: "md",
    me: "m",
    mean: "math",
    median: "math",
    men: "m",
    min: "math",
    mod: "math",
    mrow: "m",
    number: "number",
    pluralize: "text",
    product: "math",
    rightHandSide: "math",
    round: "math",
    setSmallToZero: "math",
    sign: "math",
    standardDeviation: "math",
    subsetOfReals: "math",
    sum: "math",
    text: "text",
    topic: "text",
    variance: "math",
    wrapNumberPeriodic: "math",
};
