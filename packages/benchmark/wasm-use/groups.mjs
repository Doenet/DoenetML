/** How `./report.mjs` groups functions and documents. */

const any =
    (...names) =>
    (tags) =>
        tags.some((t) => names.includes(t));

/** The features a document may have, each by its tags or its source. A
 * function can be given to one that holds another (a graph, its curves);
 * the report takes the one it is run most closely with. */
export const FEATURES = [
    ["graphs", any("graph")],
    ["points", any("point")],
    [
        "lines, segments, vectors",
        any("line", "lineSegment", "ray", "vector", "angle", "bestFitLine"),
    ],
    ["circles", any("circle")],
    [
        "polygons and polylines",
        any("polygon", "polyline", "triangle", "rectangle", "regularPolygon"),
    ],
    [
        "curves and functions",
        any(
            "function",
            "curve",
            "derivative",
            "piecewiseFunction",
            "parabola",
            "clampFunction",
            "wrapFunctionPeriodic",
            "functionIterates",
            "bezierControls",
            "cobwebPolyline",
        ),
    ],
    [
        "differential equations and fields",
        any("odeSystem", "slopeField", "vectorField"),
    ],
    [
        "constraints and attractors",
        (tags) => tags.some((t) => /^(constrain|attract|constraint)/.test(t)),
    ],
    ["intersections", any("intersection")],
    ["regions", (tags) => tags.some((t) => t.startsWith("region"))],
    [
        "PreFigure and annotations",
        (tags, source) =>
            tags.includes("annotations") || /prefigure/i.test(source),
    ],
    ["answers", any("answer")],
    [
        "awards and conditions",
        any("award", "when", "case", "considerAsResponses"),
    ],
    ["math inputs", any("mathInput", "answer")],
    ["matrix inputs", any("matrixInput")],
    ["text inputs and code editors", any("textInput", "codeEditor")],
    ["choice inputs", any("choiceInput", "choice")],
    ["boolean inputs", any("booleanInput")],
    ["sliders", any("slider")],
    ["fraction inputs", any("fractionInput")],
    ["number lines", any("subsetOfRealsInput", "subsetOfReals", "periodicSet")],
    ["typeset math", any("m", "me", "men", "md", "mdn", "math", "mrow")],
    ["math", any("math")],
    ["matrices", any("matrix", "eigenDecomposition")],
    [
        "solving and substituting",
        any(
            "solveEquations",
            "substitute",
            "evaluate",
            "extractMath",
            "hasSameFactoring",
            "matchesPattern",
            "split",
        ),
    ],
    [
        "statistics",
        any(
            "chart",
            "summaryStatistics",
            "tally",
            "binCounts",
            "mean",
            "median",
            "variance",
            "standardDeviation",
            "cumulativeSum",
        ),
    ],
    [
        "sums, sorts and other operators",
        any(
            "sum",
            "product",
            "sort",
            "sortIndices",
            "max",
            "min",
            "mod",
            "abs",
            "round",
            "gcd",
            "lcm",
            "count",
            "argMax",
            "argMin",
            "indexOf",
            "searchSorted",
            "differences",
            "cumulativeProduct",
            "cumulativeMax",
            "cumulativeMin",
            "shuffle",
        ),
    ],
    ["lists", any("list", "asList", "sequence")],
    ["tables", any("table", "tabular")],
    ["spreadsheets", any("spreadsheet")],
    [
        "chemistry",
        any(
            "atom",
            "ion",
            "ionicCompound",
            "orbitalDiagram",
            "orbitalDiagramInput",
            "electronConfiguration",
        ),
    ],
    [
        "random draws and variants",
        (tags, source) =>
            tags.some((t) => /^(sample|select)/.test(t)) ||
            tags.includes("variantControl") ||
            /shuffleOrder/.test(source),
    ],
    ["repeats", any("repeat", "repeatForSequence", "collect", "group", "case")],
    [
        "animations and buttons",
        any("animateFromSequence", "callAction", "updateValue", "triggerSet"),
    ],
    [
        "matching, sorting and puzzles",
        any("matching", "cardSort", "parsons", "pretzel"),
    ],
    [
        "sections and cascades",
        any("division", "problem", "exercise", "cascade", "aside", "paginator"),
    ],
    ["pegboards", any("pegboard")],
    ["modules and copies", any("module")],
    ["videos and images", any("video", "image", "figure")],
    ["styles", any("styleDefinition", "stylePalette")],
    ["references in text", any("ref", "footnote")],
    ["documents with an error", (_tags, _source, r) => r.errors > 0],
];

const strip = (name = "") => name.replace(/\[[0-9a-f]{12,}\]/g, "");

/** The module a function is from, by its name. A library's generic function
 * is given to the first module of ours among its types. */
export function moduleOf(full) {
    const name = strip(full);
    const ours = name.match(/cells_core::([a-z_]+)(?:::([a-z_]+)(?=::))?/);
    if (ours) {
        const [, top, sub] = ours;
        return ["compile", "components", "sym", "view"].includes(top) && sub
            ? `${top}/${sub}`
            : top;
    }
    if (/math_expressions::/.test(name)) return "math-expressions";
    if (/num_bigint|num_rational|num_complex|num_traits|libm/.test(name))
        return "number libraries";
    if (/serde/.test(name)) return "JSON (serde)";
    if (/cells_wasm|wasm_bindgen|^core_/.test(name)) return "the wasm binding";
    return "standard library, no module named";
}

/** What a function that nothing ran looks to be, by its name. */
export function kindOfUnused(full) {
    const name = strip(full);
    if (
        / as core::fmt::Debug>|DebugStruct|DebugTuple|DebugList|fmt::builders/.test(
            name,
        )
    )
        return "debug formatting (reached from panics' messages)";
    if (
        /panic|unwrap_failed|expect_failed|slice_index|handle_error|assert_failed|backtrace|process::abort/.test(
            name,
        )
    )
        return "panics";
    if (/Error\b|error::/.test(name)) return "errors";
    if (/drop_glue|drop_in_place|as core::ops::drop::Drop/.test(name))
        return "drops (of values no document made)";
    if (/ as core::fmt::/.test(name)) return "other formatting";
    if (/multivalue shim|^core_|wasm_bindgen|^analysis|^__/.test(name))
        return "exports and the binding";
    if (
        /^(<\[|<alloc|<core|core::|alloc::|<hashbrown|hashbrown|<std|std::|byn)/.test(
            name,
        )
    )
        return "a library's generic function, copied for a type";
    if (/math_expressions/.test(name)) return "math-expressions' own";
    return "the core's own";
}
