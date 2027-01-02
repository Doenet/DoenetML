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
import {
    passesThroughDifferences,
    type CurveHeights,
    type CurvePath,
} from "./graphics";
import { isMarkList, marksDifferences, type FieldMarks } from "./fields";
import {
    DividesByZero,
    lengthOf,
    NoValue,
    readFunction,
    type DefinedFunction,
    type FormulaValue,
} from "./pythonFormulas";

type Pair = [number, number];

/** One object the graph draws. */
export type PrefigureObject = {
    kind: string;
    /** Where a point or a text is. */
    at?: Pair;
    /** A text's words, its math in `\(…\)`. */
    text?: string;
    /** The label of a point or of anything else that has one, `""` with
     * none. */
    label?: string;
    /** The color of its label's words. */
    labelColor?: string;
    /** Which part of a line, a segment or a vector its label is near, of what
     * the graph shows of it: its `left` end, its `middle` or its `right` end;
     * of an upright one, its `bottom` or its `top` end; `outside` for a label
     * out of the graph. `null` with no label. */
    labelNear?: string | null;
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
    /** A shape's line: how wide it is, in pixels, and `solid`, `dashed` or
     * `dotted`. */
    lineWidth?: number;
    lineStyle?: string;
    /** Two points a line goes through; the ends of a segment, or of what a
     * graph shows of a ray. */
    through?: Pair[];
    ends?: Pair[];
    tail?: Pair;
    head?: Pair;
    center?: Pair;
    radius?: number;
    vertices?: Pair[];
    /** An angle's point, and the directions of its sides, in degrees
     * counterclockwise from the right: it is drawn from the first to the
     * second. */
    vertex?: Pair;
    arc?: Pair;
    /** Where a curve goes, as `./graphics.ts` compares it. */
    passesThrough?: CurveHeights | CurvePath;
    /** What a region covers at an `x`: from one height to another, `null`
     * for nothing. */
    covers?: (x: number) => Pair | null;
    /** What a field draws at a point: a slope field's mark, as its slope, or
     * a vector field's arrow, as how many pixels it goes to the right and up;
     * `null` for none. */
    marks?: FieldMarks;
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

const isPairs = (v: unknown) => Array.isArray(v) && v.every(isPair);
/** A list of `[x, …]`, `size` long, each after the `x` a number or `null`. */
const isPlaces = (size: number) => (v: unknown) =>
    Array.isArray(v) &&
    v.every(
        (place) =>
            Array.isArray(place) &&
            place.length === size &&
            isNumber(place[0]) &&
            place.every((n) => n === null || isNumber(n)),
    );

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
    labelNear: (v) => v === null || isText(v),
    labelColor: isText,
    lineWidth: isNumber,
    lineStyle: isText,
    through: isPairs,
    ends: isPairs,
    tail: isPair,
    head: isPair,
    center: isPair,
    radius: isNumber,
    vertices: isPairs,
    vertex: isPair,
    arc: isPair,
    passesThrough: isPlaces(2),
    covers: isPlaces(3),
    marks: isMarkList,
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

/** A tag of the drawing taken out of coordinates of its own, and which of the
 * graph's axes those turn over. */
type Placed = { tag: Tag; mirrored: [boolean, boolean] };

/** `tag`, or the one tag in it where it is coordinates over the whole of a
 * graph with `bounds`, with an axis of the graph turned over or both. */
function placedIn(tag: Tag, bounds: number[]): Placed {
    if (tag.name !== "coordinates") return { tag, mirrored: [false, false] };
    const own = numbersIn(tag.attributes.bbox);
    const mirrored = [0, 1].map((i) => {
        const [from, to, first, last] = [bounds, own].flatMap((box) => [
            box[i],
            box[i + 2],
        ]);
        const turned = first === -from && last === -to;
        if (!turned && (first !== from || last !== to)) {
            throw Error(`coordinates ${written(own)} in ${written(bounds)}`);
        }
        return turned;
    }) as Placed["mirrored"];
    const [inside, ...others] = tagsOf(tag);
    if (!inside || others.length > 0 || Object.keys(tag.attributes).length > 1)
        throw Error("coordinates of more than one tag");
    return { tag: inside, mirrored };
}

/** What is drawn of a graph's two axes: how much of each, `null` for none, and
 * their labels. */
type Axes = { portions: (string | null)[]; labels: string[] };

/** Take the tags that draw the axes of a graph with `bounds` off the front of
 * `tags`. Half of an axis is all of the one of coordinates over that half. */
function takeAxes(tags: Tag[], bounds: number[]): Axes {
    const names = ["horizontal", "vertical"];
    const axes: Axes = { portions: [null, null], labels: ["", ""] };
    const add = (i: number, portion: string, tag: Tag) => {
        if (axes.portions[i] !== null) throw Error("an axis drawn twice");
        axes.portions[i] = portion;
        axes.labels[i] = textOf(childNamed(tag, ["xlabel", "ylabel"][i]));
    };
    const numbered = new Set<string>();
    for (; ; tags.shift()) {
        const tag = tags[0];
        if (tag?.name === "axes") {
            const { axes: shown } = tag.attributes;
            names.forEach((name, i) => {
                if (shown === "all" || shown === name) add(i, "full", tag);
            });
        } else if (
            tag?.name === "coordinates" &&
            tagsOf(tag)[0]?.name === "axes"
        ) {
            const [own, over] = [
                tag.attributes.bbox,
                tag.attributes.destination,
            ].map(numbersIn);
            const inside = tagsOf(tag)[0];
            const i = names.indexOf(inside.attributes.axes);
            const [from, to] = [bounds[i], bounds[i + 2]];
            const boxOf = (ends: number[]) =>
                written(bounds.map((n, j) => (j % 2 === i ? ends[j >> 1] : n)));
            const portion = [
                ["full", (n: number) => n] as const,
                ["positiveOnly", (n: number) => Math.max(n, 0)] as const,
                ["negativeOnly", (n: number) => Math.min(n, 0)] as const,
            ].find(([, cut]) => boxOf([cut(from), cut(to)]) === written(own));
            if (
                !portion ||
                written(own) !== written(over) ||
                tagsOf(tag).length > 1
            ) {
                throw Error(`an axis over ${written(own)}`);
            }
            add(i, portion[0], inside);
        } else if (tag?.name === "tick-mark") {
            // A number is on its axis, at its place.
            const i = names.indexOf(tag.attributes.axis);
            const at = numbersIn(tag.attributes.location)[0];
            const text = /^\\\(\\text\{(.*)\}\\\)$/.exec(textOf(tag))?.[1];
            const ends = [bounds[i], bounds[i + 2]];
            const portion = axes.portions[i];
            if (
                !portion ||
                Number(text?.replaceAll(",", "")) !== at ||
                at < Math.min(...ends) ||
                at > Math.max(...ends) ||
                (portion === "positiveOnly" && at < 0) ||
                (portion === "negativeOnly" && at > 0) ||
                numbered.has(`${i} ${at}`)
            ) {
                throw Error(`the number ${text} at ${at} of an axis`);
            }
            numbered.add(`${i} ${at}`);
        } else {
            return axes;
        }
    }
}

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

/** The points of `((1,2),(3,4))`. */
function pointsIn(value: string | undefined): Pair[] {
    const all = numbersIn(value);
    return all.flatMap((n, i) => (i % 2 ? [] : [[n, all[i + 1]] as Pair]));
}

const DASHES: Record<string, string> = { "9 9": "dashed", "4 4": "dotted" };

/** How much of a segment is in the graph, as the parts of the way from its
 * first end where that starts and stops, `null` for none of it. */
function inView(
    [start, end]: Pair[],
    { xRange, yRange }: Drawing,
): Pair | null {
    let [from, to] = [0, 1];
    for (const [i, range] of [xRange, yRange].entries()) {
        const [low, high] = [Math.min(...range), Math.max(...range)];
        const run = end[i] - start[i];
        if (run === 0) {
            if (start[i] < low || start[i] > high) return null;
            continue;
        }
        const [a, b] = [(low - start[i]) / run, (high - start[i]) / run];
        from = Math.max(from, Math.min(a, b));
        to = Math.min(to, Math.max(a, b));
    }
    return from <= to ? [from, to] : null;
}

/** Which part of a line in the graph a label is near, `along` of 1 of the way
 * between its ends, of which the graph shows `view`: `outside` for a label
 * that isn't there. */
function partOf([start, end]: Pair[], along: number, view: Pair): string {
    const upright = start[0] === end[0];
    const [first, last] = upright ? ["bottom", "top"] : ["left", "right"];
    const length = view[1] - view[0];
    const part = (along - view[0]) / length;
    // One that is only a point, or only touches the graph, is all its middle.
    if (length === 0 || Number.isNaN(along)) return "middle";
    if (part < -1e-6 || part > 1 + 1e-6) return "outside";
    return part < 0.35 ? first : part > 0.65 ? last : "middle";
}

/** A line's label, where it has one: its words, whether it is above the line
 * or below it, and the part of the line it is near. */
function lineLabelOf(tag: Tag, ends: Pair[], drawing: Drawing) {
    const label = textOf(tag);
    if (label === "") return { label, side: null, labelNear: null };
    const { alignment, infinite, color } = tag.attributes;
    const [start, end] = ends;
    // PreFigure writes it along the line, from its first end to its second:
    // from left to right, or up.
    const [across, up] = [0, 1].map(
        (i) =>
            (end[i] - start[i]) *
            Math.sign(
                (i === 0 ? drawing.xRange : drawing.yRange)[1] -
                    (i === 0 ? drawing.xRange : drawing.yRange)[0],
            ),
    );
    if (across < 0 || (across === 0 && up < 0)) {
        throw Error(`the label ${label} is upside down`);
    }
    const along = numbersIn(tag.attributes["label-location"])[0] ?? 0.5;
    // Of a line, PreFigure takes it along the part in the graph.
    const view: Pair | null =
        infinite === "yes" ? [0, 1] : inView(ends, drawing);
    return {
        label,
        labelColor: colorIn(color),
        side: aboveOrBelow(alignment),
        labelNear: view === null ? "outside" : partOf(ends, along, view),
    };
}

/** Whether a line's label is above it or below it, whichever way along it the
 * label leans. */
function aboveOrBelow(alignment: string | undefined): string {
    const side = sideOf(alignment);
    if (side === "top" || side.startsWith("upper")) return "top";
    if (side === "bottom" || side.startsWith("lower")) return "bottom";
    throw Error(`a line's label aligned "${alignment}"`);
}

/** A curve while its pieces are read: each piece's points, or its height at
 * an `x`. */
type Piece = {
    from: number;
    to: number;
    at: (t: number) => FormulaValue;
    isPath: boolean;
};

/** `value()`, or `null` where a function in it has no value. */
function valueOr<T>(value: () => T): T | null {
    try {
        return value();
    } catch (e) {
        if (e instanceof NoValue) return null;
        throw e;
    }
}

/** An error for a formula with no value at a place PreFigure 0.7.6 works it
 * out at with nothing to catch that: it stops there, so that nothing after it
 * is drawn either. */
const stops = (what: string, at: number | string) =>
    Error(`PreFigure draws nothing from ${what} on: no value at ${at}`);

/** Where a curve in `pieces` goes: its height at each `x`, or, for pieces
 * that aren't functions of `x`, the points along them. */
function wayOf(
    pieces: Piece[],
    { xRange: [left, right], yRange, turnedUp }: Drawing,
): CurveHeights | CurvePath {
    if (!pieces[0].isPath) {
        // One that comes to a complex number is lost from there on, so that
        // one that starts at one is lost whole.
        const drawn = pieces.map(({ from, to, at }) => {
            const [start, end] = [
                from === -1e300 ? left : from,
                to === 1e300 ? right : to,
            ];
            const steps = Array.from(
                { length: 101 },
                (_, i) => start + ((end - start) * i) / 100,
            );
            const lost = steps.findIndex((x) =>
                Number.isNaN(valueOr(() => at(x)) as number),
            );
            return { from, to: lost < 0 ? to : steps[lost - 1], at };
        });
        return (x) => {
            // Up an axis with its bounds reversed, PreFigure 0.7.6 draws none,
            // unless its coordinates turn that axis over.
            if (yRange[0] > yRange[1] !== Boolean(turnedUp)) return null;
            if (x < Math.min(left, right) || x > Math.max(left, right)) {
                return null;
            }
            for (const { from, to, at } of drawn) {
                // One of no length draws nothing.
                if (from < to && from <= x && x <= to) {
                    const y = valueOr(() => at(x)) as number;
                    if (Number.isFinite(y)) return turnedUp ? -y : y;
                }
            }
            return null;
        };
    }
    if (turnedUp) throw Error("a <parametric-curve> in coordinates of its own");
    return pieces.flatMap(({ from, to, at }) => {
        // It adds up its steps, so that the last may be past the end.
        let t = from;
        for (let i = 0; i <= 100; i++) {
            const point = valueOr(() => at(t)) as Pair | null;
            if (!point?.every(Number.isFinite)) throw stops("a curve", t);
            t += (to - from) / 100;
        }
        return [
            null,
            ...Array.from({ length: 2001 }, (_, i) =>
                valueOr(() => at(from + ((to - from) * i) / 2000) as Pair),
            ),
        ];
    });
}

/** What a region between `edges` covers at each `x` from `from` to `to`. */
function coveredBy(
    [first, second]: Piece["at"][],
    from: number,
    to: number,
): (x: number) => Pair | null {
    // PreFigure goes along the first edge and back along the second, adding
    // up its steps, so that the last may be past the end.
    const step = (to - from) / 100;
    const heights: number[] = [];
    let x = from;
    const height = (edge: Piece["at"]) => {
        const value = valueOr(() => edge(x));
        if (value === null) throw stops("a region", x);
        heights.push(value as number);
    };
    for (let i = 0; i <= 100; i++) {
        height(first);
        x += step;
    }
    for (let i = 0; i <= 100; i++) {
        x -= step;
        height(second);
    }
    const isDrawn = heights.every(Number.isFinite);
    return (x) => {
        if (!isDrawn || !(from <= x && x <= to)) return null;
        const [a, b] = [first(x) as number, second(x) as number];
        return [Math.min(a, b), Math.max(a, b)];
    };
}

/** The numbers PreFigure comes to from the first of a field's `(first, step,
 * last)`, adding steps until it is past the last. They drift from the lattice
 * as it adds, unless the field's function rounds them back to it. */
function steppedThrough([first, step, last]: number[]): number[] {
    const count = Math.floor((last - first) / step) + 1;
    if (!(step > 0 && count >= 1 && count <= 1e6)) {
        throw Error(`a field's marks at ${written([first, step, last])}`);
    }
    const numbers: number[] = [];
    for (let n = first; n <= last; n += step) {
        // One too large for the step to change it, it adds to forever.
        if (n + step === n) throw Error(`a field's marks from ${n} by ${step}`);
        numbers.push(n);
    }
    return numbers;
}

/** What a field draws at each point, by its tag: PreFigure stops at a point
 * where its function has no value, as at a region. */
function marksOf({ name, attributes }: Tag, drawing: Drawing): FieldMarks {
    const f = drawing.defined.get(attributes.function);
    if (!f) throw Error(`a field of ${attributes.function}, not defined`);
    const spacings = numbersIn(attributes.spacings);
    const across = steppedThrough(spacings.slice(0, 3));
    const up = steppedThrough(spacings.slice(3));
    const isSlope = name === "slope-field";
    const drawn = across.map((x) =>
        up.map((y) => {
            const value = valueOr(() => {
                try {
                    return f(x, y);
                } catch (e) {
                    if (isSlope && e instanceof DividesByZero) return Infinity;
                    throw e;
                }
            });
            if (value === null) throw stops("a field", written([x, y]));
            return value;
        }),
    );
    const valueAt = (x: number, y: number) => {
        const [i, j] = [
            across.findIndex((n) => Math.abs(n - x) <= 1e-6 * spacings[1]),
            up.findIndex((n) => Math.abs(n - y) <= 1e-6 * spacings[4]),
        ];
        return i < 0 || j < 0 ? null : drawn[i][j];
    };
    if (isSlope) {
        return (x, y) => {
            const slope = valueAt(x, y) as number | null;
            return Number.isNaN(slope) ? null : slope;
        };
    }
    const scale = numbersIn(attributes.scale)[0];
    const { exponent } = attributes;
    if (exponent !== undefined && exponent !== "0") {
        throw Error(`a field's arrows scaled by a power, ${exponent}`);
    }
    // PreFigure draws none this short, or too long for it to square, and stops
    // at a field with no others.
    const isDrawn = (length: number) => length >= 1e-10 && length < Infinity;
    if (!drawn.flat().some((vector) => isDrawn(lengthOf(vector as Pair)))) {
        throw Error(
            "PreFigure draws nothing from a field on: it has no vector that isn't 0",
        );
    }
    return (x, y) => {
        const vector = valueAt(x, y) as Pair | null;
        const length = vector ? lengthOf(vector) : 0;
        if (!vector || !isDrawn(length)) return null;
        const by = exponent === "0" ? scale / length : scale;
        const [right, above] = vector.map((n, i) => n * by * drawing.unit[i]);
        return Math.hypot(right, above) < 2 ? null : [right, above];
    };
}

/** What the drawing's tags are read with: the functions defined before them,
 * and what the graph shows. */
type Drawing = {
    defined: Map<string, DefinedFunction>;
    xRange: Pair;
    yRange: Pair;
    /** Whether the tag is read in coordinates with the y-axis turned over. */
    turnedUp?: boolean;
    /** Pixels to the right and up for a unit of each axis. */
    unit: Pair;
};

/** What one tag of the drawing draws: an object, or `null` for what draws
 * nothing itself. */
function objectOf(tag: Tag, drawing: Drawing): PrefigureObject | null {
    const { name, attributes } = tag;
    const number = (key: string) =>
        attributes[key] === undefined
            ? undefined
            : numbersIn(attributes[key])[0];
    if (name === "label") {
        return {
            kind: "text",
            at: pairIn(attributes.anchor ?? attributes.p),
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
            ...(label === "" ? {} : { labelColor: colorIn(attributes.color) }),
        };
    }

    const { dash } = attributes;
    if (dash !== undefined && DASHES[dash] === undefined) {
        throw Error(`a line dashed "${dash}"`);
    }
    const line = {
        color: attributes.stroke,
        opacity: number("stroke-opacity"),
        lineWidth: number("thickness"),
        lineStyle: dash === undefined ? "solid" : DASHES[dash],
    };
    // A line or a curve has no inside, though the converter gives some a fill.
    const noFill = { fillColor: null, fillOpacity: null, fillStyle: null };
    if (name === "line") {
        const ends = pointsIn(attributes.endpoints);
        const infinite = attributes.infinite === "yes";
        return {
            kind: infinite ? "line" : "lineSegment",
            [infinite ? "through" : "ends"]: ends,
            ...line,
            ...noFill,
            ...lineLabelOf(tag, ends, drawing),
        };
    }
    if (name === "vector") {
        const tail = pairIn(attributes.tail);
        const [x, y] = pairIn(attributes.v);
        const head: Pair = [tail[0] + x, tail[1] + y];
        return {
            kind: "vector",
            tail,
            head,
            ...line,
            ...noFill,
            label: "",
            side: null,
            labelNear: null,
        };
    }
    if (name === "group" || name === "graph" || name === "parametric-curve") {
        const pieces = name === "group" ? tagsOf(tag) : [tag];
        // An object that draws nothing, such as a vector with no width.
        if (pieces.length === 0) return null;
        const alike = pieces.map((piece) => {
            const {
                at,
                function: _,
                domain,
                spacings,
                ...style
            } = piece.attributes;
            return written([piece.name, style]);
        });
        if (new Set(alike).size !== 1) {
            throw Error(`a group of pieces that aren't alike: ${alike}`);
        }
        if (name === "group") {
            const [{ name: kind, attributes: first }] = pieces;
            if (kind === "slope-field" || kind === "vector-field") {
                // Its marks in parts, each of some of the lattice.
                const parts = pieces.map((piece) => marksOf(piece, drawing));
                return {
                    ...objectOf(pieces[0], drawing)!,
                    marks: (x, y) =>
                        parts.reduce<ReturnType<FieldMarks>>(
                            (mark, part) => mark ?? part(x, y),
                            null,
                        ),
                };
            }
            if (kind === "area-between-curves") {
                // A region in parts, one beside another.
                const parts = pieces.map((piece) => objectOf(piece, drawing)!);
                return {
                    ...parts[0],
                    covers: (x) =>
                        parts.reduce<Pair | null>(
                            (covered, part) => covered ?? part.covers!(x),
                            null,
                        ),
                };
            }
            if (kind !== "graph" && kind !== "parametric-curve") {
                throw Error(`a group of <${kind}>s`);
            }
            const { at, ...style } = first;
            const drawn = objectOf(
                { name: kind, attributes: style, children: [] },
                drawing,
            );
            return {
                ...drawn!,
                passesThrough: wayOf(pieces.map(pieceOf), drawing),
            };
        }
        return {
            kind: "curve",
            ...line,
            ...noFill,
            passesThrough: wayOf([pieceOf(tag)], drawing),
        };
    }

    if (name === "slope-field" || name === "vector-field") {
        return {
            kind: name === "slope-field" ? "slopeField" : "vectorField",
            marks: marksOf(tag, drawing),
            // Of its style, PreFigure draws a field's marks in no more.
            color: attributes.stroke,
            lineWidth: number("thickness"),
            opacity: 1,
            lineStyle: "solid",
            ...noFill,
        };
    }

    const { fill } = attributes;
    const pattern = attributes["fill-pattern"];
    const shape = {
        ...line,
        fillColor: fill ?? null,
        fillOpacity: fill === undefined ? null : number("fill-opacity"),
        fillStyle:
            fill === undefined
                ? null
                : pattern === undefined
                  ? "solid"
                  : (PATTERNS[pattern] ?? pattern),
    };
    if (name === "circle") {
        const center = pairIn(attributes.center);
        return { kind: "circle", center, radius: number("radius"), ...shape };
    }
    if (name === "polygon") {
        const kind = attributes.closed === "yes" ? "polygon" : "polyline";
        return { kind, vertices: pointsIn(attributes.points), ...shape };
    }
    if (name === "arc") {
        if (attributes.sector !== "yes") {
            throw Error("an angle is drawn as its rim alone");
        }
        const [first, vertex, second] = pointsIn(attributes.points);
        const direction = ([x, y]: Pair) => {
            const turn = Math.atan2(y - vertex[1], x - vertex[0]) / Math.PI;
            return Number(((turn * 180 + 360) % 360).toPrecision(12));
        };
        return {
            kind: "angle",
            vertex,
            arc: [direction(first), direction(second)],
            radius: number("radius"),
            ...shape,
            label: "",
        };
    }
    if (name === "area-between-curves") {
        const [from, to] = numbersIn(attributes.domain);
        const edges = [attributes.function1, attributes.function2].map((f) => {
            const edge = drawing.defined.get(f);
            if (!edge) throw Error(`a region of ${f}, which isn't defined`);
            return edge;
        });
        return {
            kind: "regionBetweenCurves",
            covers: coveredBy(edges, from, to),
            ...shape,
        };
    }
    throw Error(`the graph draws a <${name}>, which isn't described yet`);
}

function pieceOf({ name, attributes }: Tag): Piece {
    // One with no end goes on to the edge of the graph, or past it.
    const [from, to] = numbersIn(
        attributes.domain?.replace(/\binf\b/g, "1e300"),
    );
    const { at } = readFunction(attributes.function);
    // Read once here, so that one PreFigure can't read is an error.
    valueOr(() => at(0));
    return { from, to, at, isPath: name === "parametric-curve" };
}

/** Give `object` the label drawn beside it, a vector's or an angle's. */
function addLabel(object: PrefigureObject, tag: Tag, drawing: Drawing) {
    object.label = textOf(tag);
    object.labelColor = colorIn(tag.attributes.color);
    if (object.kind === "angle") return;
    const ends = [object.tail!, object.head!].sort(
        (a, b) => a[0] - b[0] || a[1] - b[1],
    );
    const [[x0, y0], [x1, y1]] = ends;
    const [x, y] = pairIn(tag.attributes.p);
    const [dx, dy] = [x1 - x0, y1 - y0];
    const along = ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy);
    object.side = aboveOrBelow(tag.attributes.alignment);
    const view = inView(ends, drawing);
    object.labelNear = view ? partOf(ends, along, view) : "outside";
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
    // With none, PreFigure centers it.
    const side = word === "center" || word === "" ? "center" : SIDES[word];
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
    const bounds = [xMin, yMin, xMax, yMax];
    const all = tagsOf(drawing);
    const isGrid = (tag: Tag | undefined) =>
        tag?.name === "grid" ||
        (tag?.name === "coordinates" && tagsOf(tag)[0]?.name === "grid");
    const grid = isGrid(all[0]) ? placedIn(all.shift()!, bounds) : undefined;
    const gridTag = grid?.tag;
    const axes = takeAxes(all, bounds);
    const tags = all.map((tag) => placedIn(tag, bounds));
    if (tags.some(({ tag }) => tag.name === "grid" || tag.name === "axes")) {
        throw Error("the grid or the axes are drawn over something");
    }
    const [xPortion, yPortion] = axes.portions;
    const spacings = numbersIn(gridTag?.attributes.spacings);
    /** The grid's spacing on an axis, by its place. */
    const spacingOn = (i: 0 | 1) => {
        const [first, step, last] = spacings.slice(3 * i, 3 * i + 3);
        const range = i === 0 ? xRange : yRange;
        // PreFigure draws no line across an axis that goes down.
        if (range[0] > range[1] !== grid!.mirrored[i]) return null;
        return spacingOf(
            grid!.mirrored[i] ? [-last, step, -first] : [first, step, last],
            range,
        );
    };
    const isUp = [xRange, yRange].every(
        ([from, to], i) => from > to === grid?.mirrored[i],
    );
    if (grid && spacings.length === 0 && !isUp) {
        throw Error("PreFigure leaves out lines of a grid on a reversed axis");
    }

    const draws: PrefigureObject[] = [];
    /** Each name's object, by its number, `null` for one that draws nothing. */
    const numberOf = new Map<string, number | null>();
    let lastIsEmpty = false;
    const defined: Drawing["defined"] = new Map();
    const unit: Pair = [across / (xMax - xMin), up / (yMax - yMin)];
    const drawn: Drawing = { defined, xRange, yRange, unit };
    for (const { tag, mirrored } of tags) {
        if (tag.name === "definition") {
            const { name, at } = readFunction(textOf(tag), defined);
            defined.set(name, at);
            continue;
        }
        const handle: string | undefined = tag.attributes.at;
        // A label with no name of its own is the last object's, but for one
        // whose object draws nothing.
        const last = draws[draws.length - 1];
        if (
            tag.name === "label" &&
            handle === undefined &&
            (last?.kind === "vector" || last?.kind === "angle") &&
            last.label === "" &&
            !lastIsEmpty
        ) {
            addLabel(last, tag, drawn);
            continue;
        }
        const [turnedOver, turnedUp] = mirrored;
        const object = objectOf(tag, { ...drawn, turnedUp });
        if (turnedOver || (turnedUp && object?.kind !== "curve")) {
            throw Error(`a <${tag.name}> in coordinates of its own`);
        }
        if (object) draws.push(object);
        lastIsEmpty = object === null;
        if (handle === undefined) continue;
        if (numberOf.has(handle)) throw Error(`two objects called ${handle}`);
        numberOf.set(handle, object ? draws.length : null);
    }

    function spokenOf(tag: Tag): PrefigureSpoken {
        const { ref, text, speech, sonify, circular } = tag.attributes;
        const number = numberOf.get(ref);
        if (number === undefined && !/^(figure|annotation_\d+)$/.test(ref)) {
            throw Error(`an annotation of ${ref}, which isn't drawn`);
        }
        return {
            about: ref === "figure" ? "graph" : (number ?? null),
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
        xAxis: xPortion !== null,
        yAxis: yPortion !== null,
        ...(xPortion ? { xAxisPortion: xPortion } : {}),
        ...(yPortion ? { yAxisPortion: yPortion } : {}),
        xLabel: axes.labels[0],
        yLabel: axes.labels[1],
        grid:
            gridTag === undefined
                ? "none"
                : spacings.length === 0
                  ? "medium"
                  : [spacingOn(0), spacingOn(1)],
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

/** Whether two pairs of points are on one line. */
function sameLine(want: Pair[], [[x0, y0], [x1, y1]]: Pair[]): boolean {
    const [dx, dy] = [x1 - x0, y1 - y0];
    if (dx === 0 && dy === 0) return false;
    return want.every(([x, y]) => {
        const away = (x - x0) * dy - (y - y0) * dx;
        return Math.abs(away) <= 1e-9 * Math.max(1, dx * dx + dy * dy);
    });
}

/** How what a region covers differs from `want`, each `[x, low, high]`, or
 * `[x, null, null]` for nothing there. */
function coversDifferences(
    where: string,
    want: [number, ...unknown[]][],
    covers: (x: number) => Pair | null,
): string[] {
    return want.flatMap(([x, ...heights]) => {
        const covered = covers(x) ?? [null, null];
        return same("covers", heights, covered)
            ? []
            : [differs(`${where}.covers at x = ${x}`, covered, heights)];
    });
}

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
            const object = got[i];
            const drawn = object[field as keyof PrefigureObject];
            const where = `draws[${i + 1}]`;
            if (field === "passesThrough" && object.passesThrough) {
                return passesThroughDifferences(
                    value,
                    object.passesThrough,
                ).map((difference) => `${where}.${difference}`);
            }
            if (field === "covers" && object.covers) {
                return coversDifferences(where, value as any, object.covers);
            }
            if (field === "marks" && object.marks) {
                return marksDifferences(value, object.marks).map(
                    (difference) => `${where}.${difference}`,
                );
            }
            if (field === "through" && object.through) {
                return sameLine(value as Pair[], object.through)
                    ? []
                    : [differs(`${where}.${field}`, drawn, value)];
            }
            if (field === "ends" && object.ends) {
                const [a, b] = value as Pair[];
                return same(field, [a, b], drawn) || same(field, [b, a], drawn)
                    ? []
                    : [differs(`${where}.${field}`, drawn, value)];
            }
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
