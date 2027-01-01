/**
 * Fields of what a few components draw that no description of a whole
 * component holds, as the cases check them (`renders` in
 * `docs/principles/README.md`, "Fields read on their own"). Each is one
 * thing a reader sees or can use, read from the props both cores send the
 * component's renderer, with the condition the renderers put on them, and
 * may be named beside a component's other fields, in a graph and outside
 * one. Both cores' renderers read the same props, spelled alike unless said
 * here.
 *
 * Each field is read by `FIELDS`: the kinds that have it, the form of the
 * value a case writes, and its reading from the element drawn.
 */
import {
    DEFAULT_MATH_INPUT_FUNCTION_NAMES,
    type HeadlessFlatDast,
} from "@doenet/utils";
import { SECTIONING } from "./divisions";
import { textStyleOf } from "./textStyles";

/** An element of the flat DAST, or an error in its place. */
type Drawn = {
    type: string;
    name?: string;
    children?: (string | { id: number })[];
    data?: {
        id?: number;
        props?: Record<string, any>;
        position?: { start?: { line?: number }; end?: { line?: number } };
    };
};

type Field = {
    /** The elements that draw it, by name; any, when not given. */
    kinds?: Set<string>;
    /** What a case writes for it, for the message of a wrong form. */
    form: string;
    /** Whether a case's value has the form. */
    isForm: (value: unknown) => boolean;
    /** Whether only what is in a graph draws it. */
    inGraph?: boolean;
    /** What is drawn; `undefined` when the core sends nothing it can be read
     * from. `around` is what the element is in, the outermost first. */
    read: (
        props: Record<string, any>,
        element: Drawn,
        flatDast: HeadlessFlatDast,
        around: Drawn[],
    ) => unknown;
    /** Whether what is drawn is what a case writes; else, whether the two
     * are written alike. */
    same?: (want: any, got: any) => boolean;
};

/** An error's box: the JavaScript core's `_error` element, the cells core's
 * element of the type `error`, which has no name. */
const ERROR = "_error";
const kindOf = (element: Drawn) =>
    element.type === "error" ? ERROR : (element.name ?? "");

const isBoolean = (v: unknown) => typeof v === "boolean";
const isText = (v: unknown) => typeof v === "string" && v !== "";
const isCount = (v: unknown) => Number.isInteger(v) && (v as number) >= 0;
const isListOf = (is: (v: unknown) => boolean) => (v: unknown) =>
    Array.isArray(v) && v.every(is);

const isInGraph = (around: Drawn[]) => around.some((e) => e.name === "graph");

/** What is drawn as a button around its content when a click on it fires
 * something, and plain otherwise. */
export const CLICK_TARGETS = new Set(["text", "number", "label", "image"]);

/** What is drawn filled, in a graph: always a region and an angle, the others
 * only with `filled`. */
const FILLED = new Set([
    "angle",
    "circle",
    "polygon",
    "triangle",
    "rectangle",
    "regularPolygon",
    "regionBetweenCurves",
    "regionBetweenCurveXAxis",
    "regionHalfPlane",
]);

/** The patterns the viewers draw over a fill (`FILL_PATTERN_DEFS` in
 * `fillPatterns.ts`, which `drawnFields.test.ts` checks this against): a
 * style's `fillStyle` that is none of them is drawn solid. */
export const FILL_PATTERNS = new Set([
    "horizontal",
    "vertical",
    "diagonal",
    "backdiagonal",
    "dots",
    "diamonds",
]);

/** A color is compared without case. */
const sameColor = (want: string, got: string) =>
    want.toLowerCase() === String(got).toLowerCase();

const MATHS = new Set(["m", "me", "men", "md", "mdn"]);
const BUTTONS = new Set(["updateValue", "callAction", "triggerSet"]);

/** Whether a text or a label has no words to name a button by. */
function isBlank(props: Record<string, any>, element: Drawn): boolean {
    const words = props.text ?? props.value;
    if (typeof words === "string") return words.trim() === "";
    // The cells core sends a label's words as its children alone.
    return (element.children ?? []).every(
        (c) => typeof c === "string" && c.trim() === "",
    );
}

/** What is drawn as a control, or holds one: a link, an input, a button. */
const CONTROL =
    /^(ref|choice|answer|slider|\w*Input|updateValue|callAction|triggerSet)$/;

/** Whether `element` holds a control, at any depth. */
function holdsControl(element: Drawn, flatDast: HeadlessFlatDast): boolean {
    return childrenDrawn(element, flatDast).some(
        (e) => CONTROL.test(e.name ?? "") || holdsControl(e, flatDast),
    );
}

/** Whether what is in `around` is in a control: a link, a choice, an input's
 * or a button's label, or a title that opens and closes what it heads. */
function isInControl(around: Drawn[]): boolean {
    return around.some(
        (e, i) =>
            CONTROL.test(e.name ?? "") ||
            (e.name === "title" &&
                (around[i - 1]?.name === "hint" ||
                    around[i - 1]?.data?.props?.collapsible === true)),
    );
}

/** Whether a click on it fires something. In a graph, something waits on a
 * click of it and it isn't `fixed`. Outside one, it is then drawn as a button
 * around its content (`ClickTargetButton`, `_click-target.tsx`), if the button
 * would have a name (words that aren't blank, or an image drawn, with a
 * short description and not `decorative`) and wouldn't hold a control or be in
 * one. */
function isClickable(
    props: Record<string, any>,
    element: Drawn,
    flatDast: HeadlessFlatDast,
    around: Drawn[],
) {
    if (props.clickTarget === undefined) return undefined;
    if (props.clickTarget !== true || props.fixed === true) return false;
    const isImage = element.name === "image";
    if (
        isImage &&
        !props.imageId &&
        /^\s*(doenet:.*)?$/is.test(props.source ?? "")
    )
        return false;
    if (!isImage && element.name !== "number" && isBlank(props, element)) {
        return false;
    }
    if (isInGraph(around)) return true;
    if (isImage && (props.decorative === true || !props.shortDescription)) {
        return false;
    }
    // The cells core's viewer draws a number with no value as a blank alone.
    if (element.name === "number" && props.text === "\uff3f") return false;
    return !isInControl(around) && !holdsControl(element, flatDast);
}

/** Where a link leads: a web address as written; `#` and the id of the
 * element it scrolls to, its name; `doenet:` and another activity's id, with
 * what follows the id. The JavaScript core sends the id of the element
 * (`targetRendererId`), the cells core its index (`targetId`). Null where it
 * leads nowhere: the core sends none of these. */
function linkOf(
    props: Record<string, any>,
    _element: Drawn,
    flatDast: HeadlessFlatDast,
): string | null | undefined {
    if (props.targetRendererId) return `#${props.targetRendererId}`;
    if (typeof props.targetId === "number") {
        const target = (flatDast.elements as any)[props.targetId];
        const id = target?.data?.htmlId;
        return id === undefined ? undefined : `#${id}`;
    }
    if (props.activityId) {
        return `doenet:${props.activityId}${props.activityUrlPostfix ?? ""}`;
    }
    return props.url ? props.url : null;
}

/** Where the number of a list item is: `top`, at the top of the item, which
 * starts with a block that has no first line of text (a graph, an image, a
 * tabular, …), or `firstLine`, on the item's first line of text, where a
 * browser draws it (`firstChildListItemAlignment`: `flex-start`, else
 * `baseline` or `none`). */
function markerAt(
    props: Record<string, any>,
    element: Drawn,
): string | undefined {
    if (element.name !== "li" && props.isListItem !== true) return undefined;
    if (typeof props.firstChildListItemAlignment !== "string") return undefined;
    return props.firstChildListItemAlignment === "flex-start"
        ? "top"
        : "firstLine";
}

/** A CSS length, `200px` or `30%`. */
function width(sent: unknown): string | null {
    const { size, isAbsolute } = (sent ?? {}) as Record<string, unknown>;
    return typeof size === "number"
        ? `${size}${isAbsolute ? "px" : "%"}`
        : null;
}

/** The parts each kind has controls for when its core sends none, as the
 * viewer reads it (`normalize…ControlsMode` in `graphControls/model.ts`):
 * the JavaScript core sends none for an entry of a list. */
const CONTROLS_UNSENT: Record<string, string> = {
    point: "both",
    vector: "displacement",
    lineSegment: "endpoints",
    circle: "centerandradius",
    regularPolygon: "centerandradius",
    polygon: "center",
    triangle: "center",
    rectangle: "centerwidthandheight",
};

/** The controls a graph adds beside it for what is in it, each its kind and
 * which of its parts it controls (`circle center`, `point both`), in the
 * order drawn: at the `n`th place, the lowest `controlOrder` from 1 to `n`
 * left, else the next with none, else the lowest left
 * (`sortGraphControlsForDisplay` in `graphControls/model.ts`). */
export function controlsDrawn(sent: unknown): string[] | undefined {
    if (!Array.isArray(sent)) return undefined;
    const left = sent.map((c) => ({
        order: Number(c?.controlOrder ?? 0),
        drawn: `${c?.controlType} ${c?.addControls ?? CONTROLS_UNSENT[c?.controlType]}`,
    }));
    const drawn: string[] = [];
    const lowest = (from: typeof left) =>
        from.reduce<(typeof left)[number] | undefined>(
            (a, b) => (a && a.order <= b.order ? a : b),
            undefined,
        );
    while (left.length > 0) {
        const n = drawn.length + 1;
        const next =
            lowest(left.filter((c) => c.order >= 1 && c.order <= n)) ??
            left.find((c) => c.order === 0) ??
            lowest(left)!;
        left.splice(left.indexOf(next), 1);
        drawn.push(next.drawn);
    }
    return drawn;
}

/** What is drawn as a control, a picture or a box, not as a value among the
 * words: what is in one isn't listed. */
const NOT_VALUES =
    /^(graph|chart|image|video|answer|slider|\w*Input|prefigure)$/;

/** How a value is set, for a reader: as `text`, or typeset as math,
 * `inline` in the line, `display` on a line of its own, `numbered` there with
 * a number, or `aligned`, a display of several rows. `null` for what is no
 * value: a container, a button. */
function setAs(element: Drawn): string | null {
    const props = element.data?.props ?? {};
    if (typeof (props.latex ?? props.coordsLatex) === "string") {
        return props.renderMode === "align"
            ? "aligned"
            : (props.renderMode ?? "inline");
    }
    if (props.renderAsMath === true) return "inline";
    // A container can send its text too (a `<cell>`), beside what it holds,
    // and empty when it holds nothing.
    return element.name === "text" ||
        element.name === "boolean" ||
        (typeof props.text === "string" &&
            props.text !== "" &&
            !element.children?.length)
        ? "text"
        : null;
}

/** One value a component draws: how it is set, the color it is drawn in, and
 * whether it is drawn as a button. */
type ValueDrawn = {
    as: string;
    textColor?: string;
    textColorDarkMode?: string;
    clickable?: boolean;
};
const VALUE_FIELDS = new Set([
    "as",
    "textColor",
    "textColorDarkMode",
    "clickable",
]);

/** What is drawn in `element`, in the order drawn: its children, after the
 * title or the label it names by its element's id, which is sent apart from
 * them (a division's title, from both cores; a button's label, from the cells
 * core). */
function childrenDrawn(element: Drawn, flatDast: HeadlessFlatDast): Drawn[] {
    const ids = (element.children ?? []).flatMap((c) =>
        typeof c === "string" ? [] : [c.id],
    );
    const apart = [
        element.data?.props?.title,
        element.data?.props?.labelElementId,
    ].filter((id) => typeof id === "number" && !ids.includes(id));
    return [...apart, ...ids]
        .map((id) => (flatDast.elements as any)[id] as Drawn | undefined)
        .filter((e): e is Drawn => e !== undefined);
}

/** Each value drawn in `element`, in the order drawn, with a name or not:
 * the entries of a list, what a reference draws, a value written there. */
function valuesDrawn(
    element: Drawn,
    flatDast: HeadlessFlatDast,
    around: Drawn[],
): ValueDrawn[] {
    const props = element.data?.props ?? {};
    if (props.hidden === true) return [];
    const as = setAs(element);
    if (as !== null) {
        const style = textStyleOf(flatDast, (e) => (e as Drawn) === element);
        const clickable = isClickable(props, element, flatDast, around);
        return [
            {
                as,
                ...(style && typeof style === "object"
                    ? {
                          textColor: style.textColor,
                          textColorDarkMode: style.textColorDarkMode,
                      }
                    : {}),
                ...(clickable === undefined ? {} : { clickable }),
            },
        ];
    }
    return childrenDrawn(element, flatDast).flatMap((inner) =>
        inner.type === "element" && !NOT_VALUES.test(inner.name ?? "")
            ? valuesDrawn(inner, flatDast, [...around, element])
            : [],
    );
}

/** Whether what a case writes for a value, a word or its fields, is what is
 * drawn: only the fields written are compared. */
function sameValueDrawn(want: unknown, got: ValueDrawn): boolean {
    if (typeof want === "string") return want === got.as;
    return Object.entries(want as Record<string, unknown>).every(
        ([field, value]) =>
            String(value).toLowerCase() ===
            String(got[field as keyof ValueDrawn]).toLowerCase(),
    );
}

/** How many feedbacks are drawn in `element`, each in its box. */
function feedbacksDrawn(element: Drawn, flatDast: HeadlessFlatDast): number {
    return childrenDrawn(element, flatDast)
        .filter((e) => e.data?.props?.hidden !== true)
        .reduce(
            (n, e) =>
                n +
                (e.name === "feedback" ? 1 : 0) +
                feedbacksDrawn(e, flatDast),
            0,
        );
}

const FIELDS: Record<string, Field> = {
    values: {
        form: "a list of values, each text, inline, display, numbered or aligned, or a mapping of its as, textColor, textColorDarkMode and clickable",
        isForm: isListOf(
            (v) =>
                isText(v) ||
                (typeof v === "object" &&
                    v !== null &&
                    !Array.isArray(v) &&
                    Object.keys(v).every((k) => VALUE_FIELDS.has(k))),
        ),
        read: (_props, element, flatDast, around) =>
            valuesDrawn(element, flatDast, around),
        same: (want: unknown[], got: ValueDrawn[]) =>
            want.length === got.length &&
            want.every((w, i) => sameValueDrawn(w, got[i])),
    },
    clickable: {
        kinds: CLICK_TARGETS,
        form: "true or false",
        isForm: isBoolean,
        read: isClickable,
    },
    link: {
        kinds: new Set(["ref"]),
        form: "an address, or # and the name of what it leads to, or null where it leads nowhere",
        isForm: (value) => value === null || isText(value),
        read: linkOf,
    },
    // How many inputs are drawn as boxes in the math.
    inputsDrawn: {
        kinds: MATHS,
        form: "a number of inputs",
        isForm: isCount,
        // The cells core sends none for a math with no input. An aligned
        // display draws its rows, and counts the inputs in them.
        read: (props) => {
            if (typeof props.latex !== "string") return undefined;
            const inputs =
                props.embeddedInputComponentIndices ?? props.embeddedInputs;
            return Array.isArray(inputs) ? inputs.length : 0;
        },
    },
    // How many feedbacks are drawn in it, whatever shows them.
    feedbacksDrawn: {
        form: "a number of feedbacks",
        isForm: isCount,
        read: (_props, element, flatDast) => feedbacksDrawn(element, flatDast),
    },
    // Whether the input's editor turns each name into a function name as it
    // is typed: the names the core sends, else the editor's default ones.
    functionNames: {
        kinds: new Set(["mathInput", "_mathListInput"]),
        form: "a mapping of names, each true or false",
        isForm: (v) =>
            typeof v === "object" &&
            v !== null &&
            !Array.isArray(v) &&
            Object.keys(v).length > 0 &&
            Object.values(v).every(isBoolean),
        read: (props) =>
            props.effectiveFunctionNames ?? DEFAULT_MATH_INPUT_FUNCTION_NAMES,
        same: (want: Record<string, boolean>, got: string[]) =>
            Object.entries(want).every(([n, is]) => got.includes(n) === is),
    },
    markerAt: {
        // A division is an item too, in one whose parts are a list.
        kinds: new Set(["li", ...SECTIONING]),
        form: "firstLine or top",
        isForm: (v) => v === "firstLine" || v === "top",
        read: markerAt,
    },
    columnWidths: {
        kinds: new Set(["spreadsheet"]),
        form: 'a list of widths, each like "200px" or "30%", or null',
        isForm: isListOf((v) => v === null || isText(v)),
        // To the last column with a width: the rest have none.
        read: (props) => {
            if (!Array.isArray(props.columnWidths)) return undefined;
            const widths = props.columnWidths.map(width);
            while (widths.length > 0 && widths[widths.length - 1] === null) {
                widths.pop();
            }
            return widths;
        },
    },
    controls: {
        kinds: new Set(["graph"]),
        form: 'a list of controls, each like "point both"',
        isForm: isListOf(isText),
        read: (props) => controlsDrawn(props.graphicalDescendantsForControls),
    },
    // The page a paginator's controls say it is on, of how many.
    page: {
        kinds: new Set(["paginatorControls"]),
        form: "two numbers, the page and how many there are",
        isForm: (v) => isListOf(isCount)(v) && (v as unknown[]).length === 2,
        read: (props) =>
            typeof props.currentPage === "number"
                ? [props.currentPage, props.numPages]
                : undefined,
    },
    // Whether a reader can close it, once open.
    canBeClosed: {
        kinds: new Set(["solution"]),
        form: "true or false",
        isForm: isBoolean,
        read: (props) => props.canBeClosed,
    },
    // The language a nested document is marked as being in, when it isn't the
    // one around it: `null` for none marked.
    markedLang: {
        kinds: new Set(["document"]),
        form: "a language's code, or null",
        isForm: (v) => v === null || isText(v),
        read: (props) => props.renderedLang,
    },
    // What a shape is filled with: `solid`, or the pattern drawn over its
    // fill (`none` for one that isn't filled), and how opaque the pattern is.
    fillPattern: {
        kinds: FILLED,
        inGraph: true,
        form: "the name of a pattern, or solid",
        isForm: isText,
        read: (props, element) => {
            if (
                props.filled !== true &&
                !/^(region|angle)/.test(element.name ?? "")
            ) {
                return "none";
            }
            const pattern = props.selectedStyle?.fillStyle;
            return FILL_PATTERNS.has(pattern) ? pattern : "solid";
        },
    },
    fillPatternOpacity: {
        kinds: FILLED,
        inGraph: true,
        form: "a number",
        isForm: (v) => typeof v === "number",
        read: (props) => props.selectedStyle?.fillPatternOpacity,
    },
    // The lines of the document an error box says its error is on, the first
    // and the last ("Found on line 2.", "Found on lines 2–4.").
    foundOn: {
        kinds: new Set([ERROR]),
        form: "two line numbers, the first and the last",
        isForm: (v) => isListOf(isCount)(v) && (v as unknown[]).length === 2,
        // The JavaScript core sends the lines, the cells core the error's
        // place, from which its viewer takes them.
        read: (props, element) => {
            const { rangeArgs } = props;
            const place = element.data?.position;
            const [first, last] =
                element.type === "error"
                    ? [
                          place?.start?.line,
                          place?.end?.line ?? place?.start?.line,
                      ]
                    : [rangeArgs?.startLine, rangeArgs?.endLine];
            return first === undefined
                ? undefined
                : [Number(first), Number(last)];
        },
    },
    // The file uploaded to Doenet that an image draws, `null` for one from
    // elsewhere.
    imageId: {
        kinds: new Set(["image"]),
        form: "an id, or null",
        isForm: (v) => v === null || isText(v),
        read: (props) => props.imageId,
    },
    // In both themes: no viewer reads the style's `highContrastColorDarkMode`.
    buttonColor: {
        kinds: BUTTONS,
        form: 'a color, written as a string ("#D4042D", "black")',
        isForm: isText,
        read: (props) => props.selectedStyle?.highContrastColor,
        same: sameColor,
    },
};

/** The fields a `renders` check may name for these. */
export const DRAWN_FIELDS = new Set(Object.keys(FIELDS));

/** The fields of `want` read here, `null` for none, and the rest. */
export function splitDrawnFields(want: Record<string, unknown>): {
    drawn: Record<string, unknown> | null;
    rest: Record<string, unknown>;
} {
    const drawn: Record<string, unknown> = {};
    const rest: Record<string, unknown> = {};
    for (const [field, value] of Object.entries(want)) {
        (DRAWN_FIELDS.has(field) ? drawn : rest)[field] = value;
    }
    return { drawn: Object.keys(drawn).length > 0 ? drawn : null, rest };
}

/** What is wrong with the form of the values of these fields. */
export function drawnFieldsProblems(drawn: Record<string, unknown>): string[] {
    return Object.entries(drawn)
        .filter(([field, value]) => !FIELDS[field].isForm(value))
        .map(([field]) => `${field} is not ${FIELDS[field].form}`);
}

/** The element drawn for the component `idx`, in a graph or not, after what it
 * is in, the outermost first; `null` for none, or one hidden or in something
 * hidden. */
function pathTo(flatDast: HeadlessFlatDast, idx: number): Drawn[] | null {
    const search = (elements: Drawn[]): Drawn[] | null => {
        for (const element of elements) {
            if (element.data?.props?.hidden === true) continue;
            if (element.data?.id === idx) return [element];
            const inside = search(childrenDrawn(element, flatDast));
            if (inside) return [element, ...inside];
        }
        return null;
    };
    return search(childrenDrawn(flatDast as unknown as Drawn, flatDast));
}

/** Whether the component `idx` is drawn now, in a graph. */
export function isDrawnInGraph(flatDast: HeadlessFlatDast, idx: number) {
    return isInGraph(pathTo(flatDast, idx)?.slice(0, -1) ?? []);
}

/** Each way what the component `idx` draws differs from `drawn`, as a
 * sentence, or why it can't be checked. */
export function drawnFieldsFailures(
    flatDast: HeadlessFlatDast,
    idx: number,
    drawn: Record<string, unknown>,
): string[] {
    const path = pathTo(flatDast, idx);
    if (!path) {
        return ["it is not drawn (it is hidden, or inside something hidden)"];
    }
    const element = path[path.length - 1];
    const around = path.slice(0, -1);
    const failures: string[] = [];
    for (const [field, want] of Object.entries(drawn)) {
        const { kinds, inGraph, read, same: sameAs } = FIELDS[field];
        if (kinds && !kinds.has(kindOf(element))) {
            failures.push(
                `${kindOf(element) === ERROR ? "an error" : `a <${element.name}>`} has no ${field}`,
            );
            continue;
        }
        if (inGraph && !isInGraph(around)) {
            failures.push(
                `a <${element.name}> outside a graph has no ${field}`,
            );
            continue;
        }
        const got = read(element.data?.props ?? {}, element, flatDast, around);
        const same =
            got !== undefined &&
            (sameAs
                ? sameAs(want, got)
                : JSON.stringify(got) === JSON.stringify(want));
        if (!same) {
            failures.push(
                `${field} is ${got === undefined ? "not sent" : JSON.stringify(got)}, expected ${JSON.stringify(want)}`,
            );
        }
    }
    return failures;
}
