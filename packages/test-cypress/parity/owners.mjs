/**
 * Who owns the differences a renderer shows: the stream of #2862's work on
 * the prototype viewer, and the issue that tracks its parity. The report's
 * ranking names the owner of each renderer, and the CI lock's known
 * differences (`lock/known.json`) default to the issue named here.
 *
 * Streams: Y2 page layout and text (after V), H inputs and answers, P2 graph layout,
 * interaction, emphasis and alerts (after P), G graph objects, W renderers the
 * prototype lacks, Y2 tables, layout containers and sections, K keyboard and
 * UI strings, Z accessibility.
 * Rows marked core are inline values and text markup, whose markup X matched:
 * what they still show is the values the core computes.
 */

const TABLE = [
    [
        "H",
        3348,
        [
            "mathInput",
            "award",
            "considerAsResponses",
            "slider",
            "label",
            "callAction",
            "updateValue",
            "triggerSet",
            "matrixInput",
        ],
    ],
    ["P2", 3345, ["graph", "board"]],
    // G: text and boolean inputs (Cells: textInput, choiceInput and
    // booleanInput, the full attribute and prop set)
    ["G", 2995, ["textInput", "booleanInput"]],
    [
        "G",
        2921,
        [
            "point",
            "circle",
            "line",
            "lineSegment",
            "ray",
            "vector",
            "polygon",
            "polyline",
            "triangle",
            "rectangle",
            "regularPolygon",
            "parabola",
            "angle",
            "legend",
            "endpoint",
            "equilibriumPoint",
            "equilibriumLine",
            "equilibriumCurve",
            "intervalAtX",
        ],
    ],
    [
        "G",
        2922,
        [
            "curve",
            "function",
            "region",
            "regionBetweenCurves",
            "regionHalfPlane",
            "cobwebPolyline",
            "chart",
            "slopeField",
            "vectorField",
            "bezierControls",
        ],
    ],
    ["W", 2920, ["image", "video", "embed"]],
    [
        "W",
        2923,
        [
            "spreadsheet",
            "subsetOfRealsInput",
            "codeEditor",
            "codeViewer",
            "orbitalDiagramInput",
            "orbitalDiagram",
        ],
    ],
    [
        "W",
        2924,
        [
            "paginator",
            "paginatorControls",
            "parsons",
            "pretzelArranger",
            "pegboard",
        ],
    ],
    ["W", 3349, ["matchTask", "cardSort"]],
    // W: choice and fraction inputs, under the general look issue
    ["W", 3960, ["choiceInput", "choice", "fractionInput"]],
    // W: an answer and its feedback (Cells: answer UI and record attributes
    // and props); H keeps the inputs, labels and the check-work button
    ["W", 2991, ["answer", "feedback"]],
    // Y2 has no umbrella issue yet: the general look issue until it does
    [
        "Y2",
        3960,
        [
            "tabular",
            "table",
            "row",
            "cell",
            "sideBySide",
            "sbsGroup",
            "stack",
            "figure",
            "ul",
            "ol",
            "li",
            "blockQuote",
            // sections: the comparison names every sectioning tag `division`
            "division",
            "section",
            "subsection",
            "subsubsection",
            "problem",
            "exercise",
            "example",
            "aside",
        ],
    ],
    // inline values and text markup: X matched their markup and is done, so
    // what these rows still show is the values the core computes (#4042)
    [
        "core",
        3960,
        [
            "number",
            "math",
            "m",
            "me",
            "md",
            "men",
            "text",
            "c",
            "term",
            "strong",
            "q",
            "sq",
            "code",
            "tag",
            "tage",
            "tagc",
            "attr",
            "kbd",
        ],
    ],
    // P2: emphasis and alerts (from X; a <term> is drawn as an alert)
    ["P2", 3960, ["alert", "em"]],
    ["Y2", 3350, ["hint", "footnote", "ref"]],
    // a description the cells core never sends to its image, graph or input
    ["Y2", 4134, ["description"]],
    ["Y2", 3998, ["_error", "_missing"]],
];

const BY_COMPONENT = new Map();
for (const [stream, issue, comps] of TABLE) {
    for (const c of comps) BY_COMPONENT.set(c, { stream, issue });
}

/** The page frame, base styles, the document, paragraphs, titles and
 * headings, footnotes and errors are Y2's (they were V's, now finished),
 * under #3960, as is any renderer the table doesn't name. */
const DEFAULT = { stream: "Y2", issue: 3960 };

/** `{ stream, issue }` for a component type (or `(page)`, `document`). */
export function ownerOf(comp) {
    return BY_COMPONENT.get(comp) ?? DEFAULT;
}
