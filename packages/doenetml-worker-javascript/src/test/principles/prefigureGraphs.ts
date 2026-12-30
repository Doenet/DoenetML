/**
 * What a `<graph renderer="prefigure">` draws, as the cases check it
 * (`renders` with `kind: prefigure`, in `docs/principles/README.md`,
 * "Cases"): one description, the same for both cores, in the graph's own
 * coordinates and words.
 *
 * PreFigure draws such a graph from a diagram in XML, which each core's
 * graph is made into by the same converter, as a chart is (`./charts.ts`,
 * whose reader of a diagram this uses). The description never says how the
 * diagram is written, its tags and handles.
 */
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";
import {
    childNamed,
    diagramOf,
    isMapping,
    isNumber,
    isPair,
    isText,
    numbersIn,
    pairIn,
    parseDiagram,
    same,
    SIDES,
    tagsOf,
    textOf,
    written,
    type Tag,
} from "./charts";
import { elementDrawn } from "./correctness";

type Pair = [number, number];

/** One object the graph draws. */
export type PrefigureObject = {
    kind: string;
    /** Where a point or a text is. */
    at?: Pair;
    /** A text's words, its math in `\(…\)`. */
    text?: string;
    /** A point's label, `""` with none. */
    label?: string;
    /** The side of `at` a text, or a point's label, is on (`null` for a point
     * with no label), in the words of `positionFromAnchor`. */
    side?: string | null;
    /** A point's marker, in the words of `markerStyle`, and its size. */
    marker?: string;
    size?: number;
    /** Whether a point's marker is drawn filled. */
    filled?: boolean;
    /** The color of a point's marker, a text's words or a shape's line. */
    color?: string;
    /** How opaque a point's marker or a shape's line is. */
    opacity?: number;
    /** What a shape is filled with, `null` with no fill: its color, how
     * opaque it is, and its pattern, in the words of `fillStyle`. */
    fillColor?: string | null;
    fillOpacity?: number | null;
    fillStyle?: string | null;
};

/** What a screen reader says at one step of a graph's annotations. */
export type PrefigureSpoken = {
    /** What is highlighted: `graph`, the number of an object in `draws`, or
     * `null` for nothing. */
    about: "graph" | number | null;
    text: string;
    /** What is said instead, or as more detail, where it is asked for. */
    speech: string | null;
    /** Whether it can be heard as a sound. */
    sonify: boolean;
    /** Whether going past its last part leads back to its first. */
    circular: boolean;
    parts: PrefigureSpoken[];
};

export type PrefigureDescription = {
    kind: "prefigure";
    width: string;
    aspectRatio: number;
    xRange: Pair;
    yRange: Pair;
    xAxis: boolean;
    yAxis: boolean;
    /** How much of an axis that is drawn is, in the words of
     * `displayXAxis`: `full`, as PreFigure draws no half yet. */
    xAxisPortion?: string;
    yAxisPortion?: string;
    /** Each axis' label, `""` with none. */
    xLabel: string;
    yLabel: string;
    /** `none`, `medium` (the spacing PreFigure picks), or the spacings across
     * and up, `null` for one with no line in the graph. */
    grid: "none" | "medium" | [number | null, number | null];
    draws: PrefigureObject[];
    spoken: PrefigureSpoken | null;
};

const OBJECT_FIELDS: Record<string, (value: unknown) => boolean> = {
    kind: isText,
    at: isPair,
    text: isText,
    label: isText,
    side: (v) => v === null || isText(v),
    marker: isText,
    size: isNumber,
    filled: (v) => typeof v === "boolean",
    color: isText,
    opacity: isNumber,
    fillColor: (v) => v === null || isText(v),
    fillOpacity: (v) => v === null || isNumber(v),
    fillStyle: (v) => v === null || isText(v),
};

const SPOKEN_FIELDS: Record<string, (value: unknown) => boolean> = {
    about: (v) => v === null || v === "graph" || isNumber(v),
    text: isText,
    speech: (v) => v === null || isText(v),
    sonify: (v) => typeof v === "boolean",
    circular: (v) => typeof v === "boolean",
};

const FIELDS: Record<string, (value: unknown) => boolean> = {
    kind: isText,
    width: isText,
    aspectRatio: isNumber,
    xRange: isPair,
    yRange: isPair,
    xAxis: (v) => typeof v === "boolean",
    yAxis: (v) => typeof v === "boolean",
    xAxisPortion: isText,
    yAxisPortion: isText,
    xLabel: isText,
    yLabel: isText,
    grid: (v) =>
        v === "none" ||
        v === "medium" ||
        (Array.isArray(v) &&
            v.length === 2 &&
            v.every((n) => n === null || isNumber(n))),
};

/** Whether `want`, a `renders` check, is of what PreFigure draws. */
export function isPrefigureCheck(want: unknown): boolean {
    return (want as Record<string, unknown> | null)?.kind === "prefigure";
}

// ---- The diagram ------------------------------------------------------------

/** The markers and the fills PreFigure draws under another name. */
const MARKERS: Record<string, string> = { box: "square" };
const PATTERNS: Record<string, string> = { dot: "dots", diamond: "diamonds" };

/** A color as a reader sees it in the light theme, where the page's text is
 * black. */
const colorIn = (color: string | undefined) =>
    color === "currentColor" ? "black" : color;

/** One spacing of a grid between `ends`, from its `(first,step,last)`, the
 * multiples of the step that are within the ends; `null` when none is. Lines
 * anywhere else are an error. */
function spacingOf([first, step, last]: number[], ends: Pair): number | null {
    const [from, to] = [Math.min(...ends), Math.max(...ends)];
    const near = (a: number, b: number) => Math.abs(a - b) <= 1e-6 * step;
    const start = Math.ceil(from / step - 1e-6) * step;
    const end = Math.floor(to / step + 1e-6) * step;
    if (!(step > 0)) throw Error(`a grid spaced ${step} apart`);
    if (start > end) {
        if (from <= last && first <= to) {
            throw Error(
                `a grid line at ${first} isn't at a multiple of ${step}`,
            );
        }
        return null;
    }
    if (!near(first, start) || !near(last, end)) {
        throw Error(
            `grid lines ${step} apart from ${first} to ${last}, not at every multiple between ${from} and ${to}`,
        );
    }
    return step;
}

/** What one tag of the drawing draws: an object, or `null` for what draws
 * nothing itself. */
function objectOf(tag: Tag): PrefigureObject | null {
    const { name, attributes } = tag;
    const number = (key: string) =>
        attributes[key] === undefined
            ? undefined
            : numbersIn(attributes[key])[0];
    if (name === "group") {
        // An object drawn in pieces, such as a curve.
        const pieces = tagsOf(tag).map(objectOf);
        if (new Set(pieces.map((piece) => written(piece))).size !== 1) {
            throw Error(
                `a group of pieces that aren't alike: ${written(pieces)}`,
            );
        }
        return pieces[0];
    }
    if (name === "label") {
        return {
            kind: "text",
            at: pairIn(attributes.anchor),
            text: textOf(tag),
            side: sideOf(attributes.alignment),
            color: colorIn(attributes.color),
        };
    }
    if (name === "point") {
        const marker = MARKERS[attributes.style] ?? attributes.style;
        const label = textOf(tag);
        const { fill, stroke } = attributes;
        if (
            fill !== undefined &&
            (fill !== stroke ||
                attributes["fill-opacity"] !== attributes["stroke-opacity"])
        ) {
            throw Error("a point's inside isn't as its outline");
        }
        return {
            kind: "point",
            at: pairIn(attributes.p),
            marker,
            size: number("size"),
            // A cross and a plus have no inside.
            filled:
                attributes.fill !== undefined &&
                marker !== "cross" &&
                marker !== "plus",
            color: stroke,
            opacity: number("stroke-opacity"),
            label,
            side: label === "" ? null : sideOf(attributes.alignment),
        };
    }
    const kind =
        name === "polygon"
            ? attributes.closed === "yes"
                ? "polygon"
                : "polyline"
            : name === "graph" || name === "parametric-curve"
              ? "curve"
              : name === "circle"
                ? "circle"
                : name === "line" && attributes.infinite !== "no"
                  ? "line"
                  : null;
    if (kind === null) {
        throw Error(`the graph draws a <${name}>, which isn't described yet`);
    }
    // A line has no inside, though the converter gives it a fill.
    const fill = kind === "line" ? undefined : attributes.fill;
    const pattern = attributes["fill-pattern"];
    return {
        kind,
        color: attributes.stroke,
        opacity: number("stroke-opacity"),
        fillColor: fill ?? null,
        fillOpacity: fill === undefined ? null : number("fill-opacity"),
        fillStyle:
            fill === undefined
                ? null
                : pattern === undefined
                  ? "solid"
                  : (PATTERNS[pattern] ?? pattern),
    };
}

/** An alignment as a side: PreFigure takes a compass point, whole or as its
 * letters. */
function sideOf(alignment: string | undefined): string {
    const letters: Record<string, string> = {
        n: "north",
        s: "south",
        e: "east",
        w: "west",
        c: "center",
    };
    const word = (alignment ?? "").replace(/^[nsewc]{1,2}$/, (short) =>
        [...short].map((letter) => letters[letter]).join(""),
    );
    const side = word === "center" ? word : SIDES[word];
    if (side === undefined) throw Error(`a label aligned "${alignment}"`);
    return side;
}

/** What the diagram `xml` of a graph draws. */
export function describePrefigureDiagram(xml: string): PrefigureDescription {
    const diagram = parseDiagram(xml);
    const [across, up] = pairIn(diagram.attributes.dimensions);
    if (!(across > 0 && up > 0)) {
        throw Error(`a drawing ${across} by ${up}`);
    }
    const drawing = childNamed(diagram, "coordinates")!;
    const [xMin, yMin, xMax, yMax] = numbersIn(drawing.attributes.bbox);
    const xRange: Pair = [xMin, xMax];
    const yRange: Pair = [yMin, yMax];

    // What is drawn later is painted over what is before it: the grid is
    // behind the axes, and both behind every object.
    const tags = tagsOf(drawing);
    const gridTag = tags[0]?.name === "grid" ? tags.shift() : undefined;
    const axes = tags[0]?.name === "axes" ? tags.shift() : undefined;
    if (tags.some(({ name }) => name === "grid" || name === "axes")) {
        throw Error("the grid or the axes are drawn over something");
    }
    const shown = axes?.attributes.axes;
    const xAxis = shown === "all" || shown === "horizontal";
    const yAxis = shown === "all" || shown === "vertical";
    const spacings = numbersIn(gridTag?.attributes.spacings);

    const draws: PrefigureObject[] = [];
    const numberOf = new Map<string, number>();
    for (const tag of tags) {
        const object = objectOf(tag);
        if (object) draws.push(object);
        const handle = tag.attributes.at;
        if (numberOf.has(handle)) throw Error(`two objects called ${handle}`);
        numberOf.set(handle, draws.length);
    }

    function spokenOf(tag: Tag): PrefigureSpoken {
        const { ref, text, speech, sonify, circular } = tag.attributes;
        const number = numberOf.get(ref);
        if (number === undefined && !/^(figure|annotation_\d+)$/.test(ref)) {
            throw Error(`an annotation of ${ref}, which isn't drawn`);
        }
        return {
            about: number ?? (ref === "figure" ? "graph" : null),
            text,
            speech: speech ?? null,
            sonify: sonify === "yes",
            circular: circular === "yes",
            parts: tagsOf(tag).map(spokenOf),
        };
    }
    // A screen reader starts at the first annotation at the top, and goes
    // through its parts; no key leads to another at the top.
    const [first] = tagsOf(childNamed(diagram, "annotations")!).map(spokenOf);

    return {
        kind: "prefigure",
        width: `${across}px`,
        aspectRatio: across / up,
        xRange,
        yRange,
        xAxis,
        yAxis,
        ...(xAxis ? { xAxisPortion: "full" } : {}),
        ...(yAxis ? { yAxisPortion: "full" } : {}),
        xLabel: textOf(childNamed(axes, "xlabel")),
        yLabel: textOf(childNamed(axes, "ylabel")),
        grid:
            gridTag === undefined
                ? "none"
                : spacings.length === 0
                  ? "medium"
                  : [
                        spacingOf(spacings.slice(0, 3), xRange),
                        spacingOf(spacings.slice(3), yRange),
                    ],
        draws,
        spoken: first ?? null,
    };
}

// ---- The comparison ---------------------------------------------------------

/** `text` with the spaces that change nothing left out of its math: all but
 * those in `\text{…}`, one written `\ `, and the one that ends a command
 * before a letter (`\alpha x`). */
function tidy(text: string): string {
    return text.replace(/\\\(.*?\\\)/gs, (math) =>
        math.replace(
            /(\\(?:text\w*|mbox)\{[^{}]*\}|\\[^a-zA-Z])|(\\[a-zA-Z]+)\s+(?=[a-zA-Z])|\\[a-zA-Z]+|\s+/g,
            (whole, kept, command) =>
                kept ?? (command ? `${command} ` : whole.trim()),
        ),
    );
}

function sameField(field: string, want: unknown, got: unknown): boolean {
    if (field.toLowerCase().endsWith("color")) {
        return (
            want === got ||
            String(want).toLowerCase() === String(got).toLowerCase()
        );
    }
    if (typeof want === "string" && typeof got === "string") {
        return tidy(want) === tidy(got);
    }
    return same(field, want, got);
}

const differs = (where: string, got: unknown, want: unknown) =>
    `${where} is ${written(got)}, expected ${written(want)}`;

function objectDifferences(
    want: Record<string, unknown>[],
    got: PrefigureObject[],
): string[] {
    if (want.length !== got.length) {
        return [
            `draws: ${got.length} drawn (${got.map(({ kind }) => kind).join(", ")}), expected ${want.length}`,
        ];
    }
    return want.flatMap((entry, i) =>
        Object.entries(entry).flatMap(([field, value]) => {
            const drawn = got[i][field as keyof PrefigureObject];
            return sameField(field, value, drawn)
                ? []
                : [differs(`draws[${i + 1}].${field}`, drawn, value)];
        }),
    );
}

function spokenDifferences(
    where: string,
    want: Record<string, unknown> | null,
    got: PrefigureSpoken | null,
): string[] {
    if (want === null || got === null) {
        return want === got ? [] : [differs(where, got && got.text, want)];
    }
    const { parts, ...rest } = want;
    const differences = Object.entries(rest).flatMap(([field, value]) => {
        const said = got[field as keyof PrefigureSpoken];
        return sameField(field, value, said)
            ? []
            : [differs(`${where}.${field}`, said, value)];
    });
    if (parts === undefined) return differences;
    const wanted = parts as Record<string, unknown>[];
    if (wanted.length !== got.parts.length) {
        return [
            ...differences,
            `${where}.parts: ${got.parts.length} said (${written(got.parts.map(({ text }) => text))}), expected ${wanted.length}`,
        ];
    }
    return [
        ...differences,
        ...wanted.flatMap((part, i) =>
            spokenDifferences(`${where}.parts[${i + 1}]`, part, got.parts[i]),
        ),
    ];
}

/** How what PreFigure draws differs from the fields `want` names. */
export function prefigureDifferences(
    want: Record<string, unknown>,
    got: PrefigureDescription,
): string[] {
    return Object.entries(want).flatMap(([field, value]) => {
        if (field === "draws")
            return objectDifferences(value as any, got.draws);
        if (field === "spoken") {
            return spokenDifferences(field, value as any, got.spoken);
        }
        const drawn = got[field as keyof PrefigureDescription];
        return sameField(field, value, drawn)
            ? []
            : [differs(field, drawn, value)];
    });
}

/** How what PreFigure draws for the component `componentIdx` differs from
 * `want`. */
export function prefigureFailures(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
    want: Record<string, unknown>,
): string[] {
    const element: HeadlessFlatDastElement | null = elementDrawn(
        flatDast,
        componentIdx,
    );
    if (element === null) {
        return [`it is not drawn (it is hidden, or inside something hidden)`];
    }
    if (element.name !== "graph") {
        return [`it is drawn as a <${element.name}>, expected a graph`];
    }
    if ((element.data?.props as any)?.renderer !== "prefigure") {
        return [`it is not drawn by PreFigure`];
    }
    let described: PrefigureDescription;
    try {
        const { xml } = diagramOf(flatDast, element);
        if (xml === null) return [`PreFigure draws nothing for it`];
        described = describePrefigureDiagram(xml);
    } catch (e) {
        return [`its drawing can't be read: ${(e as Error).message}`];
    }
    return prefigureDifferences(want, described);
}

// ---- The form of a check ----------------------------------------------------

function fieldProblems(
    where: string,
    fields: Record<string, (value: unknown) => boolean>,
    value: Record<string, unknown>,
): string[] {
    return Object.entries(value).flatMap(([field, v]) =>
        !Object.hasOwn(fields, field)
            ? [`${where}unknown field "${field}"`]
            : fields[field](v)
              ? []
              : [`${where}${field} is not what it is written as`],
    );
}

function spokenProblems(where: string, value: unknown): string[] {
    if (!isMapping(value)) return [`${where} is not a mapping`];
    const { parts, ...rest } = value;
    return [
        ...fieldProblems(`${where}: `, SPOKEN_FIELDS, rest),
        ...(parts === undefined
            ? []
            : Array.isArray(parts)
              ? parts.flatMap((part, i) =>
                    spokenProblems(`${where}.parts[${i + 1}]`, part),
                )
              : [`${where}.parts is not a list`]),
    ];
}

/** What is wrong with the form of the fields of a `renders` check of a graph
 * PreFigure draws, as sentences. */
export function prefigureFieldsProblems(
    fields: Record<string, unknown>,
): string[] {
    const { draws, spoken, ...rest } = fields;
    return [
        ...fieldProblems("", FIELDS, rest),
        ...(draws === undefined
            ? []
            : !Array.isArray(draws) || !draws.every(isMapping)
              ? ["draws is not a list of mappings"]
              : draws.flatMap((entry, i) =>
                    fieldProblems(`draws[${i + 1}]: `, OBJECT_FIELDS, entry),
                )),
        ...(spoken === undefined || spoken === null
            ? []
            : spokenProblems("spoken", spoken)),
    ];
}
