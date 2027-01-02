/**
 * What a document shows, as the principle cases write it (`shows` in
 * `docs/principles/README.md`, "Cases"), computed from the flat DAST a core
 * gives its renderers (`HeadlessCore.getFlatDast`). The same function for
 * every core: what it reads is what a renderer reads.
 *
 * - Text is as written. A value shows its text, `＿` for a blank. An
 *   operator (`<variance>`, `<and>`, `<pluralize>`) is a value, and so is
 *   a function (`<function>`, `<derivative>`), drawn as its formula, and
 *   any other element drawn as math (`<interval>`, `<atom>`, a `<line>`
 *   outside a graph).
 * - A list the JavaScript core wraps as one element (`asList`, around a
 *   composite's items) shows its children with `, ` between them, as its
 *   renderer draws them; the cells core sends those commas as text.
 * - An input shows its value in brackets: `[2]`, `[]` when empty, `[true]`.
 *   A choice input shows the texts of the choices selected, in the order
 *   it sends them, with `, ` between them (`[dog]`, `[cat, dog]`), and `[]`
 *   with none: its choices themselves aren't shown.
 * - A `<graph>` shows as `[graph: ` the kinds it draws, in document order,
 *   with `, ` between them `]` (`[graph: point, point, circle]`, `[graph:]`
 *   when it draws nothing), from the elements `./graphics.ts` finds drawn
 *   in it. A `[graph]` written in a case matches any graph
 *   (`showsMatch`).
 * - A `<pretzel>` shows its problems in the order drawn, each as the answer
 *   beside it, its box and its statement.
 * - Any other `<answer>` shows as `[answer]`.
 * - An error box shows as `⟦` its code `⟧` (`⟦e0104⟧`), or `⟦⟧` when the
 *   flat DAST does not name it; `canonicalShows` compares every box as `⟦⟧`.
 * - A box drawn inside a value, an input, a graph or an answer shows right
 *   after it, since none of them shows a box among its own content.
 * - A `<table>` whose `title` prop names an element (the cells core's: its
 *   renderer draws that element in its heading) shows it first, then its
 *   content.
 * - A `<feedback>` shows its own text, the `feedbackText` its renderer
 *   draws before its children (a feedback made from an award's or a
 *   choice's `feedbackText` or `feedbackCodes`), then its children.
 * - What is not drawn (hidden, a `<setup>`) shows nothing.
 * - A value sent with nothing to draw (no `latex`, `text` or `value`) is a
 *   blank, `＿`.
 */
import { SOLUTIONS } from "./divisions";
import type {
    HeadlessFlatDast,
    HeadlessFlatDastContent,
    HeadlessFlatDastElement,
    HeadlessFlatDastError,
} from "@doenet/utils";
import { drawnInGraph, kindOf } from "./graphics";

const BLANK = "＿";

/** Elements drawn as one piece: what they show, then the boxes of the
 * errors inside them. A graph is too, listing what it draws. Any other
 * element shows its children in its place. */
const OPAQUE = new Set(["answer"]);

/** Elements that show a value: its text, from the props a renderer draws.
 * An operator is one (`<variance>`, `<and>`, `<pluralize>`): the cores name
 * its element by its tag and send its value as a math's, a boolean's or a
 * text's. A function is one too (`<function>`, `<derivative>`), sent as a
 * math is: its formula (the cells core sends a `<function>` with none,
 * #3645, so it is a blank). Every element the prototype's renderer map
 * draws in text as a value (a math, a number, a boolean, a text, an angle
 * or a point) is here, or in `NOT_VALUES` (`shows.test.ts` checks it). */
export const VALUES = new Set([
    "math",
    "matrix",
    "m",
    "me",
    "men",
    "md",
    "mdn",
    "number",
    "integer",
    "angle",
    "text",
    "latex",
    // DoenetML shown as text (the cells core sends it as a `text`).
    "displayDoenetML",
    "boolean",
    "vector",
    "point",
    "coords",
    // Operators whose value is a math or a number.
    "sum",
    "product",
    "mean",
    "median",
    "variance",
    "standardDeviation",
    "count",
    "min",
    "max",
    "argMin",
    "argMax",
    "indexOf",
    "searchSorted",
    "round",
    "ceil",
    "floor",
    "abs",
    "sign",
    "mod",
    "gcd",
    "lcm",
    "clampNumber",
    "wrapNumberPeriodic",
    "setSmallToZero",
    "convertSetToList",
    "extractMath",
    "evaluate",
    // Functions, and operators whose value is a function, drawn as a
    // formula.
    "function",
    "piecewiseFunction",
    "derivative",
    "clampFunction",
    "wrapFunctionPeriodic",
    // Other math: an interval, a set of reals, and the math an element is
    // written as (a line outside a graph is its equation, a substitute
    // over math is its result, a system of ODEs is its equations and a
    // right-hand side its formula).
    "interval",
    "subsetOfReals",
    "line",
    "substitute",
    "odeSystem",
    "rightHandSide",
    // A variable's name, as the JavaScript core sends each entry of a line's
    // or a function's `variables` (its renderer is a math's).
    "_variableName",
    // Chemistry, drawn as math notation.
    "atom",
    "ion",
    "ionicCompound",
    "electronConfiguration",
    // Operators whose value is a boolean.
    "and",
    "or",
    "not",
    "xor",
    "implies",
    "iff",
    "isInteger",
    "isNumber",
    "isBetween",
    "isBlank",
    "matchesPattern",
    "hasSameFactoring",
    // Operators whose value is a text.
    "pluralize",
    "intComma",
    "extractMathOperator",
]);

/** Elements the prototype's renderer map draws in text as a value that
 * `shows` deliberately does not read as one, each with why. None now. */
export const NOT_VALUES = new Map<string, string>();

/** Elements drawn as a button with a label. */
const BUTTONS = new Set(["callAction", "triggerSet", "updateValue"]);

/** Elements that draw nothing. */
const NOT_DRAWN = new Set(["setup"]);

/** The characters both viewers draw for an element with no content of its
 * own (the JavaScript viewer's `mdash.tsx`, …; the prototype's
 * `renderAs` in `renderers.ts`). A line break is a line break, which a
 * comparison of what shows ignores as it ignores spaces. */
const CHARACTERS = new Map<string, string>([
    ["mdash", "—"],
    ["ndash", "–"],
    ["nbsp", "\u00a0"],
    ["ellipsis", "…"],
    ["lq", "“"],
    ["rq", "”"],
    ["lsq", "‘"],
    ["rsq", "’"],
    ["br", "\n"],
]);

/** The components drawn through this reading's own path (not as a value,
 * an input or a graph) that take a `<description>`, which they draw
 * closed. */
const TAKES_DESCRIPTION = new Set([
    "image",
    "video",
    "chart",
    "cardSort",
    "matching",
    "parsons",
]);

/** The marks both viewers draw around an element's content (`q.tsx`,
 * `sq.tsx` in each). */
const QUOTES = new Map<string, [string, string]>([
    ["q", ["“", "”"]],
    ["sq", ["‘", "’"]],
]);

type Element = HeadlessFlatDastElement | HeadlessFlatDastError;

/** The text form of LaTeX a renderer typesets: its blank as `＿`, its
 * spacing and `\left`/`\right` dropped (only as delimiter sizing, so
 * `\rightarrow` and `\leftarrow` stay apart). A blank is `＿`, or
 * underscores (`\_\_`), or the line the JavaScript core draws for an empty
 * input written in typeset math (`\underline{\hspace{2em}}`, `MATH_BLANK_LATEX`
 * in `@doenet/utils`, which an author may also write, of any width), where
 * the cells core writes `＿`; and a blank alone in `\text{}` (`\text{ ＿ }`,
 * as both cores write an empty input embedded there). */
export function latexToText(latex: string): string {
    return (
        latex
            .replace(/\\underline\{\s*\\hspace\{[^{}]*\}\s*\}/g, BLANK)
            // A blank alone in `\text{}`, as either core writes one.
            .replace(/\\text\{\s*＿\s*\}/g, BLANK)
            .replace(/\\(?:left|right)(?![a-zA-Z])/g, "")
            .replace(/\\[,;: !]/g, " ")
            .replace(/\\_/g, "_")
            .replace(/_{2,}/g, BLANK)
            .replace(/\\(?:cdot|times)/g, " ")
            .replace(/\s+/g, " ")
            .trim()
    );
}

/** What `flatDast` shows, as one line of text. */
export function shows(flatDast: HeadlessFlatDast): string {
    return renderer(flatDast).document();
}

/**
 * What the component `componentIdx` shows where it is drawn in `flatDast`:
 * the `shows` of the element whose `data.id` it is, read the same way as
 * the whole document. `null` if the document draws no such element: none
 * was made for it (in a `<setup>`), it is hidden or inside something
 * hidden or not drawn, or it draws only its children (a `<group>`). A
 * component inside a graph is read from the props its element is sent
 * with, which the cores don't send alike (the cells core sends a point's
 * `x` and `y` only, read as a blank).
 */
export function showsOf(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
): string | null {
    return renderer(flatDast).component(componentIdx);
}

/** What the element `id` of `flatDast` (its id in `elements`, not its
 * component's) shows, read as the whole document is: what a tabular's
 * cell or a table's title draws (`./tables.ts`). */
export function showsOfElement(flatDast: HeadlessFlatDast, id: number): string {
    return renderer(flatDast).element(id);
}

/** The `shows` of a flat DAST: of the whole document, of one drawn
 * component, or of one element. */
function renderer(flatDast: HeadlessFlatDast) {
    const elementOf = (child: HeadlessFlatDastContent): Element | null =>
        typeof child === "string"
            ? null
            : ((flatDast.elements[child.id] ?? null) as Element | null);

    function isError(element: Element): boolean {
        return (
            element.type === "error" ||
            (element.type === "element" && element.name === "_error")
        );
    }

    function propsOf(element: Element): Record<string, any> {
        return (element.data?.props as Record<string, any> | undefined) ?? {};
    }

    /** An error's own box, when it draws one. */
    function box(element: Element): string {
        const props = propsOf(element);
        if (element.type === "error") {
            // An error that only keeps its children draws no box of its own.
            if (element.message === "" && (element.children ?? []).length > 0)
                return "";
            const code = (element as any).code ?? (element as any).error_code;
            return `⟦${code ? String(code).replace(/^doenet-/, "") : ""}⟧`;
        }
        // An `_error` that only repeats a child's error draws none.
        if (props.showMessage === false) return "";
        const code = props.code;
        return `⟦${code ? String(code).replace(/^doenet-/, "") : ""}⟧`;
    }

    /** The boxes of the errors inside an element drawn as one piece. */
    function boxesInside(element: Element): string {
        let out = "";
        for (const child of element.children ?? []) {
            const inner = elementOf(child);
            if (!inner || propsOf(inner).hidden === true) continue;
            if (isError(inner)) out += box(inner);
            out += boxesInside(inner);
        }
        return out;
    }

    function valueText(element: HeadlessFlatDastElement): string | null {
        const props = propsOf(element);
        if (typeof props.latex === "string") return latexToText(props.latex);
        if (typeof props.text === "string") return props.text;
        if (typeof props.coordsLatex === "string")
            return latexToText(props.coordsLatex);
        if (["string", "number", "boolean"].includes(typeof props.value))
            return String(props.value);
        return null;
    }

    function inputText(element: HeadlessFlatDastElement): string {
        const props = propsOf(element);
        let value: unknown;
        if (element.name === "booleanInput") {
            value = props.value ?? props.immediateValue;
        } else if (
            element.name === "choiceInput" &&
            Array.isArray(props.choiceTexts) &&
            Array.isArray(props.selectedIndices)
        ) {
            const texts = props.choiceTexts as unknown[];
            value = (props.selectedIndices as unknown[])
                .map((place) => String(texts[Number(place) - 1] ?? "").trim())
                .join(", ");
        } else if (
            element.name === "mathInput" &&
            typeof props.rawRendererValue === "string"
        ) {
            // What its renderer draws the box from, in both cores.
            value = latexToText(props.rawRendererValue);
        } else if (typeof props.text === "string") {
            value = props.text;
        } else if (typeof props.rawRendererValue === "string") {
            value = latexToText(props.rawRendererValue);
        } else {
            value = props.immediateValue ?? props.value ?? "";
        }
        const text = String(value);
        return `[${text === BLANK ? "" : text}]`;
    }

    function render(child: HeadlessFlatDastContent): string {
        if (typeof child === "string") return child;
        const element = elementOf(child);
        if (!element) return "";
        const props = propsOf(element);
        if (props.hidden === true) return "";
        if (isError(element)) {
            return box(element) + (element.children ?? []).map(render).join("");
        }
        const el = element as HeadlessFlatDastElement;
        if (NOT_DRAWN.has(el.name)) return "";
        // What a reference to nothing is made as (the JavaScript core's
        // `_missing`), drawn as a blank.
        if (el.name === "_missing") return BLANK;
        if (el.name === "graph") {
            // A graph's description is drawn closed, apart from what it
            // draws (`GraphFrame.tsx`): not one of its kinds.
            const kinds = drawnInGraph(flatDast, el)
                .map(kindOf)
                .filter((k) => k !== "description");
            const listed = kinds.length > 0 ? ` ${kinds.join(", ")}` : "";
            return `[graph:${listed}]${boxesInside(el)}`;
        }
        const places = placesOf(el);
        if (places) return places.map(render).join("");
        if (OPAQUE.has(el.name)) return `[${el.name}]${boxesInside(el)}`;
        // A pretzel's box is a text input on the JavaScript core, and an
        // element of its own on the cells core.
        if (el.name.endsWith("Input") || el.name === "_pretzelResponse")
            return inputText(el) + boxesInside(el);
        if (VALUES.has(el.name)) {
            // A value sent with nothing to draw is a blank: the JavaScript
            // core sends a blank (its `_blank` renderer) with only `hidden`.
            return (valueText(el) ?? BLANK) + boxesInside(el);
        }
        // The prototype's `as-list.tsx` puts `, ` between every two
        // children, whatever each draws.
        if (el.name === "asList") return el.children.map(render).join(", ");
        // A component that takes a description draws it closed, a
        // disclosure the reader opens (the JavaScript viewer's
        // `utils/Description.tsx`; the prototype draws none): its content
        // isn't shown. A description anywhere else is drawn as written.
        if (TAKES_DESCRIPTION.has(el.name)) {
            return (
                titleOf(el) +
                el.children
                    .filter(
                        (c) =>
                            typeof c === "string" ||
                            elementOf(c)?.type !== "element" ||
                            (elementOf(c) as HeadlessFlatDastElement).name !==
                                "description",
                    )
                    .map(render)
                    .join("")
            );
        }
        // A figure draws its content, then its caption: its name ("Figure
        // 1: " with a caption, else "Figure 1") and its caption element,
        // else its `caption` text (`figure.tsx` in both viewers).
        if (el.name === "figure") {
            const captionId =
                typeof props.captionChild === "number"
                    ? props.captionChild
                    : null;
            const name = props.suppressFigureNameInCaption
                ? ""
                : captionId !== null
                  ? (props.figureNamePrefix ?? "")
                  : (props.figureName ?? "");
            const caption =
                captionId !== null
                    ? render({ id: captionId, annotation: "original" })
                    : typeof props.caption === "string"
                      ? props.caption
                      : "";
            return (
                el.children
                    .filter((c) => typeof c === "string" || c.id !== captionId)
                    .map(render)
                    .join("") +
                name +
                caption
            );
        }
        // A footnote draws its marker, `[1]`, its text shown on demand
        // (`footnote.tsx` in both viewers; with no tag, the prototype's draws
        // `[*]`).
        if (el.name === "footnote") {
            return `[${typeof props.footnoteTag === "string" && props.footnoteTag !== "" ? props.footnoteTag : "*"}]`;
        }
        // A ref with no content draws its link text (`ref.tsx` in the
        // JavaScript viewer; the prototype's draws only its children). The
        // JavaScript core sends no children for content that is all hidden,
        // and its link text then holds that content's text. With
        // `createButton`, `ref.tsx` draws the link text even with children,
        // which isn't read here.
        if (el.name === "ref" && el.children.length === 0) {
            return typeof props.linkText === "string" ? props.linkText : "";
        }
        const character = CHARACTERS.get(el.name);
        if (character !== undefined) return character;
        const quotes = QUOTES.get(el.name);
        if (quotes !== undefined) {
            return quotes[0] + el.children.map(render).join("") + quotes[1];
        }
        // A hint draws its title in its heading, and its content only
        // while it is open (`hint.tsx`, in both viewers): closed, only its
        // title, which both cores send as a child (the cells core names it
        // by `title`, the JavaScript core by `titleChildName`).
        if (el.name === "hint") {
            // Drawn by neither viewer when the host hides hints.
            if (props.showHints === false) return "";
            const titleId =
                typeof props.title === "number"
                    ? props.title
                    : typeof props.titleChildName === "number"
                      ? props.titleChildName
                      : null;
            const title =
                titleId === null
                    ? ""
                    : render({ id: titleId, annotation: "original" });
            if (props.open !== true) return title;
            // Open, its title in its heading first, then the rest.
            return (
                title +
                el.children
                    .filter((c) => typeof c === "string" || c.id !== titleId)
                    .map(render)
                    .join("")
            );
        }
        // A solution draws its content only while it is open
        // (`solution.tsx`, in both viewers), though a core may still send
        // it after a close.
        if (SOLUTIONS.has(el.name) && props.open !== true) return "";
        // A collapsible division draws its content only while it is open
        // (`section.tsx`; the prototype's `division.tsx`, a `<details>`):
        // closed, only its title.
        if (props.collapsible === true && props.open === false) {
            const titleId =
                typeof props.title === "number"
                    ? props.title
                    : typeof props.titleChildName === "number"
                      ? props.titleChildName
                      : null;
            return titleId === null
                ? ""
                : render({ id: titleId, annotation: "original" });
        }
        // A table's renderer draws the title element its `title` prop names
        // in its heading, before its content.
        if (
            el.name === "table" &&
            typeof props.title === "number" &&
            flatDast.elements[props.title]
        ) {
            return (
                render({ id: props.title }) + el.children.map(render).join("")
            );
        }
        // A feedback's renderer draws its `feedbackText` before its children.
        if (el.name === "feedback" && typeof props.feedbackText === "string") {
            return props.feedbackText + el.children.map(render).join("");
        }
        // A slider sent with no children draws its label from its props.
        if (el.name === "slider" && el.children.length === 0) {
            return sliderLabel(el);
        }
        const fromValue = labelValue(el);
        if (fromValue !== null) return fromValue;
        return titleOf(el) + buttonLabel(el) + el.children.map(render).join("");
    }

    /** What a `<pretzel>` of the cells core draws, in the order drawn: for
     * each problem, the answer beside it, its box and its statement. That
     * core names them by element id in `places`, a `null` for one a problem
     * lacks; the JavaScript core sends them as children, so this is `null`,
     * as it is for any other element. */
    function placesOf(element: Element): HeadlessFlatDastContent[] | null {
        const { places } = propsOf(element);
        if (
            element.type !== "element" ||
            (element as HeadlessFlatDastElement).name !== "pretzel" ||
            !Array.isArray(places)
        ) {
            return null;
        }
        return (places as Record<string, number | null>[])
            .flatMap((place) => [place.answer, place.response, place.statement])
            .filter((id) => typeof id === "number")
            .map((id) => ({ id, annotation: "original" }));
    }

    /** The title an element names by its element's id (`props.title`, a
     * division's or a table's, which their renderers draw first), when
     * that element isn't among its children: both cores send a section's
     * title so; the JavaScript core sends a `<part>`'s as a child. */
    function titleOf(el: HeadlessFlatDastElement): string {
        const id = propsOf(el).title;
        if (typeof id !== "number") return "";
        const isChild = el.children.some(
            (c) => typeof c !== "string" && c.id === id,
        );
        return isChild ? "" : render({ id, annotation: "original" });
    }

    /** A button's label, as the cells core sends it: a `label` prop, with
     * math between `\(` and `\)` when `labelHasLatex` holds, and no
     * `<label>` child, which the JavaScript core sends instead. */
    function buttonLabel(el: HeadlessFlatDastElement): string {
        const props = propsOf(el);
        if (!BUTTONS.has(el.name) || typeof props.label !== "string") return "";
        const hasLabelChild = el.children.some((c) => {
            const child = elementOf(c);
            return child?.type === "element" && child.name === "label";
        });
        if (hasLabelChild) return "";
        return labelDrawn(props, props.label);
    }

    /** A slider's label, as the cells core sends it: no children, and a
     * `label` prop (with `labelElementId`) that the page draws, math
     * between `\(` and `\)` when `labelHasLatex` holds. The JavaScript
     * core sends a `<label>` child instead, drawn as a child. */
    function sliderLabel(el: HeadlessFlatDastElement): string {
        const props = propsOf(el);
        if (typeof props.label !== "string") return "";
        return labelDrawn(props, props.label);
    }

    /** A button's or a slider's label as its renderer draws it: the
     * `<label>` element `labelElementId` names, its markup kept
     * (`ownLabel`, `_button.tsx`), else the text `label`. */
    function labelDrawn(props: Record<string, unknown>, label: string): string {
        const id = props.labelElementId;
        return typeof id === "number" &&
            flatDast.elements[id] &&
            label.trim() !== ""
            ? render({ id, annotation: "original" })
            : typesetText(label, props.labelHasLatex === true);
    }

    /** A text as its renderer draws it: with `hasLatex`, its math between
     * `\(` and `\)` read as math. */
    function typesetText(text: string, hasLatex: boolean): string {
        return hasLatex
            ? text
                  .split(/\\\(|\\\)/)
                  .map((part: string, i: number) =>
                      i % 2 === 1 ? latexToText(part) : part,
                  )
                  .join("")
            : text;
    }

    /** A `<label>` with nothing to draw in its children (the JavaScript
     * core's `$l.value` in a `<p>`, a new label made from the text) is
     * drawn from its `value`, as `label.tsx` draws it, math in `\(` `\)`
     * when `hasLatex` holds; `null` for one whose children are drawn. */
    function labelValue(el: HeadlessFlatDastElement): string | null {
        const props = propsOf(el);
        if (el.name !== "label" || typeof props.value !== "string") return null;
        if (el.children.some((c) => c !== "")) return null;
        return typesetText(props.value, props.hasLatex === true);
    }

    /** The id in `elements` of the element drawn for `componentIdx`,
     * found from the root through what is drawn. */
    function drawnId(
        children: HeadlessFlatDastContent[],
        componentIdx: number,
    ): number | null {
        for (const child of children) {
            if (typeof child === "string") continue;
            const element = elementOf(child);
            if (!element || propsOf(element).hidden === true) continue;
            if (
                element.type === "element" &&
                NOT_DRAWN.has((element as HeadlessFlatDastElement).name)
            ) {
                continue;
            }
            if (element.data?.id === componentIdx) return child.id;
            // A title drawn first though sent apart (`titleOf`).
            const title = propsOf(element).title;
            if (
                typeof title === "number" &&
                !(element.children ?? []).some(
                    (c) => typeof c !== "string" && c.id === title,
                )
            ) {
                const inTitle = drawnId(
                    [{ id: title, annotation: "original" }],
                    componentIdx,
                );
                if (inTitle !== null) return inTitle;
            }
            const inside = drawnId(
                placesOf(element) ?? element.children ?? [],
                componentIdx,
            );
            if (inside !== null) return inside;
        }
        return null;
    }

    return {
        document: () => flatDast.children.map(render).join(""),
        element: (id: number) => render({ id, annotation: "original" }),
        component(componentIdx: number): string | null {
            const id = drawnId(flatDast.children, componentIdx);
            return id === null ? null : render({ id });
        },
    };
}

/** What `shows` compares: whitespace aside (but a no-break space, which
 * `<nbsp/>` draws), commas kept, and a box as `⟦⟧`, whatever code it
 * names. */
export function canonicalShows(s: string): string {
    // A no-break space is drawn as one: kept, unlike other whitespace.
    // Braces around one letter after words in typeset math (`\text{if } {s}`)
    // change nothing that is drawn.
    return s
        .replace(/[^\S\u00a0]+/g, "")
        .replace(/⟦[^⟧]*⟧/g, "⟦⟧")
        .replace(/(\\text\{[^{}]*\})\{([A-Za-z])\}/g, "$1$2");
}

/** Thrown by `showsMatch` for a `«≠name»` whose `name` nothing has bound:
 * a case that never writes `«name»` before it (which reading the case
 * refuses), or one whose check that binds it failed. */
export class UnboundDiffers extends Error {
    constructor(readonly name: string) {
        super(`«≠${name}» names «${name}», which nothing before it binds`);
    }
}

/** A graph whose contents a case doesn't check, as it writes it. */
const ANY_GRAPH = "[graph]";

/** Whether `got` shows what `expected` states, each `«name»` in it standing
 * for any text: the text bound to that name in `bound` if there is one, and
 * otherwise the same text wherever it appears, which is then bound. Both
 * are compared as `canonicalShows` gives them, so a bound text keeps its
 * commas, but it never starts or ends with one. A `«≠name»` stands for any
 * text, under the same rules, but the one bound to `name`, and binds
 * nothing: any split of `got` in which it differs from `name`'s text
 * matches. Throws when `name` isn't bound
 * (`bound`, or earlier in `expected`). A `[graph]` in `expected` stands for
 * any graph, whatever it draws (`[graph: point, circle]`). */
export function showsMatch(
    expected: string,
    got: string,
    bound: Map<string, string>,
): boolean {
    const want = canonicalShows(expected);
    const have = canonicalShows(got);
    const parts = want.split(/«(≠?\w+)»/u);
    if (parts.length === 1 && !want.includes(ANY_GRAPH)) return want === have;
    function escape(t: string) {
        return t.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    }
    // The case's text, a `[graph]` in it matching any graph's listing.
    function written(t: string) {
        return t.split(ANY_GRAPH).map(escape).join("\\[graph(?::[^\\]]*)?\\]");
    }
    const seen = new Set<string>();
    // What a «name» matches: never starting or ending with a comma, so a
    // comma written next to it is checked, not absorbed into its value. It
    // can still stand for several values and the commas between.
    const ANY = "[^,](?:.*?[^,])?";
    // How many `«≠name»` there are so far: each names a group of its own.
    let differs = 0;
    let pattern = "";
    for (const [i, part] of parts.entries()) {
        if (i % 2 === 0) pattern += written(part);
        else if (part.startsWith("≠")) {
            const name = part.slice(1);
            // What `name` stands for: bound before, or earlier in this
            // text.
            const other = bound.has(name)
                ? escape(canonicalShows(bound.get(name)!))
                : seen.has(name)
                  ? `\\k<${name}>`
                  : null;
            if (other === null) throw new UnboundDiffers(name);
            // Any text but `other`: one that doesn't start with it, or one
            // that does and doesn't end where it does (the rest of the
            // text after `other`, `rest`, isn't what follows it). Written
            // in the pattern, so that any split of the text that makes it
            // differ is found.
            const rest = `$rest${differs++}`;
            pattern += `(?:(?!${other})${ANY}|(?=${other}(?<${rest}>.*)$)${ANY}(?!\\k<${rest}>$))`;
        } else if (bound.has(part)) pattern += escape(bound.get(part)!);
        else if (seen.has(part)) pattern += `\\k<${part}>`;
        else {
            seen.add(part);
            pattern += `(?<${part}>${ANY})`;
        }
    }
    const match = new RegExp(`^${pattern}$`, "u").exec(have);
    if (!match) return false;
    for (const name of seen) bound.set(name, match.groups![name]);
    return true;
}
