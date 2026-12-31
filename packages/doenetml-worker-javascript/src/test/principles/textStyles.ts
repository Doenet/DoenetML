/**
 * The colors a text is drawn in, as the cases check them (`renders` in
 * `docs/principles/README.md`): `textColor` and `textColorDarkMode`, the
 * color of its words in the light and the dark theme, and
 * `backgroundColor` and `backgroundColorDarkMode`, the color drawn behind
 * them (`none` when none is), the same for every core, made from the style
 * each core sends in its flat DAST.
 *
 * A color is read as the renderers draw it:
 * - from the element's own style, where its renderer reads one
 *   (`TEXT_STYLE_READERS`: a renderer outside a graph that calls
 *   `textRendererStyle`, one in a graph that calls `resolveTextColor`);
 * - else from the nearest enclosing element whose color is read so, as CSS
 *   inherits it (outside a graph only: a graph's board draws each text on
 *   its own), but not past a footnote, an error or a `<prefigure>`, whose
 *   renderers draw their content in the page's color
 *   (`PAGE_COLOR_RENDERERS`);
 * - else the page's text, `var(--canvasText)`, written as style 0's colors,
 *   `black` and `white` (`PAGE`).
 *
 * The background is the element's own, else `none`: a background isn't
 * inherited in CSS, it is drawn behind the children.
 *
 * Which renderer draws an element is its kind's (`RENDERER_OF`, the
 * JavaScript core's `rendererType`); the cells core sends the same element
 * names, and a style where one is written on what it draws or around it
 * (#4227).
 *
 * Not described (the check fails saying so): what an input, a button or an
 * answer draws, and anything inside one (their renderers draw a label's and
 * a choice's words in colors of their own: `CONTROL_RENDERERS`); words
 * drawn in a link's color, inside a `<ref>`; a graph, and a graphical
 * object in a graph, whose colors are its `style`'s.
 */
import type {
    HeadlessFlatDast,
    HeadlessFlatDastContent,
    HeadlessFlatDastElement,
} from "@doenet/utils";

/** The fields a `renders` check may name for a text's colors. */
export const TEXT_STYLE_FIELDS = new Set([
    "textColor",
    "textColorDarkMode",
    "backgroundColor",
    "backgroundColorDarkMode",
]);

/**
 * The renderers that draw an element's words in a style the core sends
 * it, each with the props it reads, the first sent winning. This is the
 * one list the reading depends on; `textStyles.test.ts` checks it against
 * the renderers' sources (`packages/doenetml-legacy/src/Viewer/renderers`).
 *
 * - `outside`: outside a graph, the renderers that call
 *   `textRendererStyle`. `math` and the graphical objects drawn as math
 *   outside a graph (`point`, `line`, `vector`, `angle`) read
 *   `textStyleWhereDrawn` first: a function or a point drawn as text is in
 *   its container's text color (INHERITANCE-1.5). A boolean and the
 *   containers (a paragraph, a division, a section, an alert, an emphasis)
 *   read the style where one is sent: their own words are in it, and, as
 *   CSS inherits it, what they hold (INHERITANCE-1.13, #4227).
 * - `inGraph`: in a graph, the renderers that call `resolveTextColor` for
 *   a text they draw on the board, but `legend`, whose labels' text color
 *   the `<legend>` spec leaves open (`docs/tags/legend.md`, Open items).
 */
export const TEXT_STYLE_READERS: {
    outside: Record<string, string[]>;
    inGraph: Record<string, string[]>;
} = {
    outside: {
        text: ["selectedStyle"],
        number: ["selectedStyle"],
        label: ["selectedStyle"],
        boolean: ["selectedStyle"],
        p: ["selectedStyle"],
        section: ["selectedStyle"],
        containerBlock: ["selectedStyle"],
        containerInline: ["selectedStyle"],
        alert: ["selectedStyle"],
        em: ["selectedStyle"],
        math: ["textStyleWhereDrawn", "selectedStyle"],
        point: ["textStyleWhereDrawn", "selectedStyle"],
        line: ["textStyleWhereDrawn", "selectedStyle"],
        vector: ["textStyleWhereDrawn", "selectedStyle"],
        angle: ["textStyleWhereDrawn", "selectedStyle"],
    },
    inGraph: {
        text: ["selectedStyle"],
        number: ["selectedStyle"],
        label: ["selectedStyle"],
        math: ["selectedStyle"],
    },
};

/** The renderers that draw a label or a choice inside them in colors of
 * their own (they set `InputLabelContext` or the choice input's context, or
 * draw a label with `useRenderedLabel`): what they draw isn't described. */
export const CONTROL_RENDERERS = new Set([
    "answer",
    "booleanInput",
    "button",
    "choiceInput",
    "fractionInput",
    "mathInput",
    "matrixInput",
    "orbitalDiagramInput",
    "slider",
    "subsetOfRealsInput",
    "textInput",
]);

/** The renderers that draw their content in the page's text color
 * (`color: var(--canvasText)`), whatever encloses them. */
export const PAGE_COLOR_RENDERERS = new Set([
    "_error",
    "footnote",
    "prefigure",
]);

/** The renderer that draws its words in the link color
 * (`var(--linkText)`), or, as a button, in a button's: not described. */
export const LINK_RENDERER = "ref";

/** The element names drawn by a renderer of another name, by renderer: the
 * JavaScript core's `rendererType` of each kind whose renderer the reading
 * names (`textStyles.test.ts` checks it against the core's classes). An
 * element not listed is drawn by the renderer of its own name. */
export const DRAWN_BY: Record<string, string[]> = {
    text: [
        "topic",
        "extractMathOperator",
        "h",
        "displayDoenetML",
        "textList",
        "intComma",
        "pluralize",
        "latex",
        "componentSize",
    ],
    math: [
        "rightHandSide",
        "matrixRow",
        "matrixColumn",
        "m",
        "me",
        "men",
        "md",
        "mdn",
        "mrow",
        "sum",
        "product",
        "clampNumber",
        "wrapNumberPeriodic",
        "round",
        "setSmallToZero",
        "convertSetToList",
        "ceil",
        "floor",
        "abs",
        "sign",
        "mean",
        "median",
        "variance",
        "standardDeviation",
        "count",
        "min",
        "max",
        "mod",
        "gcd",
        "lcm",
        "extractMath",
        "cumulativeSum",
        "cumulativeProduct",
        "cumulativeMin",
        "cumulativeMax",
        "differences",
        "argMin",
        "argMax",
        "indexOf",
        "searchSorted",
        "clampFunction",
        "wrapFunctionPeriodic",
        "derivative",
        "odeSystem",
        "atom",
        "ion",
        "ionicCompound",
        "electronConfiguration",
        "mathList",
        "tupleList",
        "coords",
        "function",
        "piecewiseFunction",
        "interval",
        "_repeatValueList",
        "evaluate",
        "functionIterates",
        "subsetOfReals",
        "matrix",
        "intervalList",
        "_mathOperator",
        "_mathOperatorOneInput",
        "_functionOperator",
        "_variableNameList",
        "_variableName",
    ],
    number: [
        "tally",
        "binCounts",
        "numberList",
        "_collectList",
        "integer",
        "sequence",
        "_repeatValues",
        "_repeatIndices",
        "selectFromSequence",
        "selectRandomNumbers",
        "sampleRandomNumbers",
        "sampleMultivariateRandomNumber",
        "selectPrimeNumbers",
        "samplePrimeNumbers",
        "_sortList",
        "sortIndices",
        "_shuffleList",
    ],
    label: ["xLabel", "yLabel"],
    boolean: [
        "_booleanOperator",
        "_booleanOperatorOfMath",
        "and",
        "booleanList",
        "hasSameFactoring",
        "iff",
        "implies",
        "isBetween",
        "isBlank",
        "isInteger",
        "isNumber",
        "matchesPattern",
        "not",
        "or",
        "xor",
    ],
    p: ["cascadeMessage"],
    section: [
        "activity",
        "aside",
        "definition",
        "document",
        "example",
        "exercise",
        "exercises",
        "externalContent",
        "note",
        "objectives",
        "paragraphs",
        "part",
        "problem",
        "problems",
        "proof",
        "question",
        "standinForFutureLayoutTag",
        "subsection",
        "subsubsection",
        "task",
        "theorem",
    ],
    containerBlock: [
        "_matchingItem",
        "card",
        "cascade",
        "column",
        "conclusion",
        "description",
        "div",
        "introduction",
        "page",
        "paginator",
        "premise",
        "response",
        "sbsGroup",
        "stack",
        "statement",
    ],
    containerInline: [
        "_lineListComponent",
        "_textOrInline",
        "bezierControls",
        "block",
        "caption",
        "choice",
        "span",
        "stickyGroup",
        "title",
    ],
    alert: ["term"],
    point: ["equilibriumPoint", "_repeatPointList", "endpoint", "pointList"],
    line: ["equilibriumLine", "bestFitLine"],
    vector: ["controlVectors", "vectorList"],
    mathInput: [
        "_matrixComponentInput",
        "_fractionInputComponent",
        "_mathListInput",
    ],
    button: ["updateValue", "callAction", "triggerSet"],
};

const RENDERER_BY_NAME = new Map<string, string>(
    Object.entries(DRAWN_BY).flatMap(([renderer, names]) =>
        names.map((name) => [name, renderer] as [string, string]),
    ),
);

/**
 * The element names the cells core sends that no JavaScript component has,
 * each with the renderer that draws it: a `<section>` is sent as a
 * `division` (cells-core `view/elements.rs`), drawn as the JavaScript
 * core's `section` (#4227).
 */
const CELLS_ELEMENT_NAMES: Record<string, string> = {
    division: "section",
};

/** The renderer that draws an element named `name`. */
export function rendererOf(name: string): string {
    return RENDERER_BY_NAME.get(name) ?? CELLS_ELEMENT_NAMES[name] ?? name;
}

/** The page's text, `var(--canvasText)`: style 0's colors. */
export const PAGE = { textColor: "black", textColorDarkMode: "white" };

export type TextStyle = {
    textColor: string;
    textColorDarkMode: string;
    backgroundColor: string;
    backgroundColorDarkMode: string;
};

type Element = HeadlessFlatDastElement;

function propsOf(element: Element): Record<string, any> {
    return (element.data?.props as Record<string, any> | undefined) ?? {};
}

/** The elements from the root to the first drawn that `isIt`, through
 * what isn't hidden; `null` if none is drawn. A title an element names by
 * its element's id (`props.title`, a division's, which both cores send
 * apart from its children) is drawn inside that element, as its renderer
 * draws its heading (as `./shows.ts` reads it). */
function pathTo(
    flatDast: HeadlessFlatDast,
    isIt: (element: Element) => boolean,
) {
    function search(children: HeadlessFlatDastContent[]): Element[] | null {
        for (const child of children) {
            if (typeof child === "string") continue;
            const element = flatDast.elements[child.id] as Element | undefined;
            if (!element || element.type !== "element") continue;
            if (propsOf(element).hidden === true) continue;
            if (isIt(element)) return [element];
            const title = propsOf(element).title;
            const titleApart =
                typeof title === "number" &&
                !(element.children ?? []).some(
                    (c) => typeof c !== "string" && c.id === title,
                );
            const inside = search([
                ...(titleApart
                    ? [{ id: title, annotation: "original" as const }]
                    : []),
                ...(element.children ?? []),
            ]);
            if (inside) return [element, ...inside];
        }
        return null;
    }
    return search(flatDast.children);
}

/** The style the renderer of `element` reads from what is sent it, the
 * first of `props` sent; `null` when it reads none or none is sent. */
function styleRead(
    element: Element,
    props: string[] | undefined,
): Record<string, any> | null {
    for (const prop of props ?? []) {
        const style = propsOf(element)[prop];
        if (style && typeof style === "object") return style;
    }
    return null;
}

/** A background as drawn: `none` for none (`""`, not sent). */
function background(color: unknown): string {
    return typeof color === "string" && color !== "" ? color : "none";
}

function aName(name: string): string {
    return `${/^[aeiou]/i.test(name) ? "an" : "a"} <${name}>`;
}

/**
 * The colors the component `componentIdx` is drawn in, or, as a sentence,
 * why they aren't described; `null` when no element is drawn for it.
 */
export function describeTextStyle(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
): TextStyle | string | null {
    // A graphical object in text is drawn by the JavaScript core through a
    // math of its own, whose element records the object it was adapted from.
    return (
        textStyleOf(flatDast, (element) => element.data?.id === componentIdx) ??
        textStyleOf(
            flatDast,
            (element) =>
                (element.data as { adapted_from?: number } | undefined)
                    ?.adapted_from === componentIdx,
        )
    );
}

/** The same, of the first element drawn that `isIt`. */
export function textStyleOf(
    flatDast: HeadlessFlatDast,
    isIt: (element: Element) => boolean,
): TextStyle | string | null {
    const path = pathTo(flatDast, isIt);
    if (path === null) return null;
    const target = path[path.length - 1];
    let colors: { textColor: string; textColorDarkMode: string } | "link" =
        PAGE;
    let own: Record<string, any> | null = null;
    let inGraph = false;
    for (const element of path) {
        const renderer = rendererOf(element.name);
        const isTarget = element === target;
        if (
            CONTROL_RENDERERS.has(renderer) ||
            (renderer === LINK_RENDERER && propsOf(element).createButton)
        ) {
            return `it is drawn ${isTarget ? "as" : "inside"} ${aName(element.name)}, which draws its words in colors of its own: no text colors are described`;
        }
        if (inGraph) {
            if (!isTarget) continue;
            if (!(renderer in TEXT_STYLE_READERS.inGraph)) {
                return `it is drawn in a graph as ${aName(element.name)}: only a text, a math, a number or a label in a graph has text colors (a graphical object's are its style's)`;
            }
            own = styleRead(element, TEXT_STYLE_READERS.inGraph[renderer]);
            colors = own ?? PAGE;
            break;
        }
        if (element.name === "graph") {
            if (isTarget) {
                return "it is a graph, which draws no text of its own: check what is drawn in it";
            }
            inGraph = true;
            continue;
        }
        if (PAGE_COLOR_RENDERERS.has(renderer)) colors = PAGE;
        if (renderer === LINK_RENDERER) colors = "link";
        const style = styleRead(element, TEXT_STYLE_READERS.outside[renderer]);
        if (style) colors = style as typeof PAGE;
        if (isTarget) own = style;
    }
    if (colors === "link") {
        return "it is drawn in a link's color, inside a <ref>: no text colors are described";
    }
    return {
        textColor: colors.textColor,
        textColorDarkMode: colors.textColorDarkMode,
        backgroundColor: background(own?.backgroundColor),
        backgroundColorDarkMode: background(own?.backgroundColorDarkMode),
    };
}

/** A `renders` check split into its text colors, `null` when it names
 * none, and the rest. */
export function splitTextStyle(want: Record<string, unknown>): {
    textStyle: Record<string, unknown> | null;
    rest: Record<string, unknown>;
} {
    const textStyle: Record<string, unknown> = {};
    const rest: Record<string, unknown> = {};
    for (const [field, value] of Object.entries(want)) {
        if (TEXT_STYLE_FIELDS.has(field)) textStyle[field] = value;
        else rest[field] = value;
    }
    return {
        textStyle: Object.keys(textStyle).length > 0 ? textStyle : null,
        rest,
    };
}

/** What is wrong with the form of a check's text colors: each a color,
 * written as a string. */
export function textStyleProblems(textStyle: Record<string, unknown>) {
    return Object.entries(textStyle)
        .filter(([, value]) => typeof value !== "string" || value === "")
        .map(
            ([field]) =>
                `${field} is not a color, written as a string ("#D4042D", "black", "none")`,
        );
}

/**
 * How the colors the component `componentIdx` is drawn in differ from
 * `want`, each as a sentence (`textColor is "black", expected "#D4042D"`),
 * a color compared without case; or why they can't be checked.
 */
export function textStyleFailures(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
    want: Record<string, unknown>,
): string[] {
    const got = describeTextStyle(flatDast, componentIdx);
    if (got === null) {
        return ["it is not drawn (it is hidden, or inside something hidden)"];
    }
    if (typeof got === "string") return [got];
    const failures: string[] = [];
    for (const [field, value] of Object.entries(want)) {
        const drawn = got[field as keyof TextStyle];
        if (String(value).toLowerCase() !== drawn.toLowerCase()) {
            failures.push(
                `${field} is ${JSON.stringify(drawn)}, expected ${JSON.stringify(value)}`,
            );
        }
    }
    return failures;
}
