/**
 * What a `<chart>` draws, as the cases check it (`renders` with
 * `kind: chart`, in `docs/principles/README.md`, "Cases"): one description,
 * the same for every core, in the chart's own coordinates and words.
 *
 * A chart is drawn by PreFigure from a diagram in XML. The JavaScript core
 * sends the diagram (`prefigureXML`); the cells core sends what the chart
 * holds, and the prototype's renderer makes the diagram from it
 * (`_prefigure-xml.ts`) with the converter the JavaScript core uses too
 * (`@doenet/utils/prefigure`), as `diagramOf` does here. So both cores'
 * charts are read from a diagram, and a description never says how the
 * diagram is written: not its tags and handles, nor what is measured in
 * pixels, its margins and where in them the legend and the labels go.
 */
import { createTranslator } from "@doenet/i18n";
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";
import { graphToPrefigure } from "@doenet/utils/prefigure";
import { cssSize, elementDrawn } from "./correctness";
import {
    describeShortDescription,
    descriptionOf,
    shortDescriptionOf,
} from "./descriptions";
import { showsOfElement } from "./shows";

type Pair = [number, number];

/** A bar, or a histogram's: what it covers of each axis. */
export type ChartBar = { x: Pair; y: Pair; color?: string };
export type ChartPoint = { at: Pair; color?: string };
/** A line, by the points it is drawn through, in order; it is cut off at the
 * edges of the chart. */
export type ChartLine = { through: Pair[]; color?: string };
/** A pie's slice, from one direction to another, in degrees clockwise from
 * the top. */
export type ChartSlice = { from: number; to: number; color?: string };
/** A box plot's box over the position `over`: what of the vertical axis its
 * box covers, and its box and whiskers together (each `null` when all of it
 * is past the axis' ends), the median, and the outliers drawn. */
export type ChartBox = {
    over: number;
    box: Pair | null;
    median: number | null;
    whiskers: Pair | null;
    outliers: number[];
    color?: string;
};
/** A number, or a slice's name, written beside a mark. */
export type ChartPrinted = { text: string; at: Pair; side: string };
export type ChartLegend = {
    /** `outsideright`, `outsidebottom`, or the corner it is drawn in. */
    position: string;
    entries: { swatch: string; label: string; color?: string }[];
};
/** What a screen reader says at a mark, or at a series, with its marks. */
export type ChartSpoken = string | { series: string; marks: string[] };

export type ChartDescription = {
    kind: "chart";
    /** Whether anything is drawn: with no type it can draw, nothing is, and
     * the fields after `aspectRatio` aren't there. */
    drawn: boolean;
    description: string;
    shortDescription: string | undefined;
    decorative?: boolean;
    width: string | undefined;
    aspectRatio: number | null;
    title?: string;
    /** What the axes run between, their names, and the numbers and the names
     * along them, `null` for an axis with none; a pie has no axes, so `null`
     * for all. Where the axes cross, PreFigure leaves the number out. */
    xRange?: Pair | null;
    yRange?: Pair | null;
    xLabel?: string | null;
    yLabel?: string | null;
    xNumbers?: number[] | null;
    yNumbers?: number[] | null;
    /** The name at each position 1, 2, 3, … of the horizontal axis. */
    xNames?: string[] | null;
    bars?: ChartBar[];
    points?: ChartPoint[];
    lines?: ChartLine[];
    slices?: ChartSlice[];
    boxes?: ChartBox[];
    printed?: ChartPrinted[];
    legend?: ChartLegend | null;
    spoken?: ChartSpoken[];
};

const PAIR_FIELDS = new Set(["xRange", "yRange"]);
const TEXT_FIELDS = new Set(["title", "xLabel", "yLabel"]);
const PLAIN_FIELDS = new Set([
    "kind",
    "drawn",
    "description",
    "shortDescription",
    "decorative",
    "width",
    "aspectRatio",
]);
const LIST_FIELDS = new Set(["xNumbers", "yNumbers", "xNames"]);
/** The lists of marks, each entry compared by the fields a case names. */
const MARK_FIELDS: Record<string, string[]> = {
    bars: ["x", "y", "color"],
    points: ["at", "color"],
    lines: ["through", "color"],
    slices: ["from", "to", "color"],
    boxes: ["over", "box", "median", "whiskers", "outliers", "color"],
    printed: ["text", "at", "side"],
};
const ENTRY_FIELDS = ["swatch", "label", "color"];

/** The fields a `renders` check of a chart (`kind: chart`) may name. */
export const CHART_FIELDS = new Set([
    ...PLAIN_FIELDS,
    ...PAIR_FIELDS,
    ...TEXT_FIELDS,
    ...LIST_FIELDS,
    ...Object.keys(MARK_FIELDS),
    "legend",
    "spoken",
]);

/** Whether `want`, a `renders` check, is of a chart's drawing: it says
 * `kind: chart`. (Without it, only its descriptions are checked, by
 * `./correctness.ts`.) */
export function isChartCheck(want: unknown): boolean {
    return (want as Record<string, unknown> | null)?.kind === "chart";
}

// ---- The diagram ------------------------------------------------------------

export type Tag = {
    name: string;
    attributes: Record<string, string>;
    children: (Tag | string)[];
};

const ENTITIES: Record<string, string> = {
    amp: "&",
    lt: "<",
    gt: ">",
    quot: '"',
    apos: "'",
};
const unescape = (text: string) =>
    text.replace(/&(\w+);/g, (whole, name) => ENTITIES[name] ?? whole);

/** A diagram's XML as a tree. The converter writes it, so it has only tags,
 * attributes in double quotes, text and XML's five entities. */
export function parseDiagram(xml: string): Tag {
    const top: Tag = { name: "", attributes: {}, children: [] };
    const open = [top];
    for (const [, close, name, attributes, empty, text] of xml.matchAll(
        /<(\/?)([\w-]+)((?:\s+[\w-]+="[^"]*")*)\s*(\/?)>|([^<]+|<)/g,
    )) {
        const parent = open[open.length - 1];
        if (text !== undefined) {
            if (text === "<") throw Error(`a "<" that opens no tag: ${xml}`);
            parent.children.push(unescape(text));
        } else if (close) {
            if (open.length < 2 || parent.name !== name) {
                throw Error(`</${name}> closes <${parent.name}>: ${xml}`);
            }
            open.pop();
        } else {
            const tag: Tag = { name, attributes: {}, children: [] };
            for (const [, key, value] of attributes.matchAll(
                /([\w-]+)="([^"]*)"/g,
            )) {
                tag.attributes[key] = unescape(value);
            }
            parent.children.push(tag);
            if (!empty) open.push(tag);
        }
    }
    const root = top.children[0];
    if (open.length > 1 || top.children.length !== 1 || !isTag(root)) {
        throw Error(`not one diagram: ${xml}`);
    }
    return root;
}

export const isTag = (child: Tag | string): child is Tag =>
    typeof child !== "string";
export const tagsOf = (tag: Tag) => tag.children.filter(isTag);
export const childNamed = (tag: Tag | undefined, name: string) =>
    tag && tagsOf(tag).find((child) => child.name === name);

/** The text of a label: its math in `\(…\)`, as a graph's labels are. */
export function textOf(tag: Tag | undefined): string {
    return (tag?.children ?? [])
        .map((child) =>
            isTag(child)
                ? child.name === "m"
                    ? `\\(${textOf(child)}\\)`
                    : textOf(child)
                : child,
        )
        .join("");
}

/** The numbers of `(1,2)` or `[(1,2),(3,4)]`, in order. One that isn't a
 * number is an error: PreFigure can't draw it. */
export function numbersIn(value: string | undefined): number[] {
    const numbers = (value ?? "").split(/[[\](),\s]+/).filter((s) => s !== "");
    return numbers.map((s) => {
        const n = Number(s);
        if (!Number.isFinite(n)) {
            throw Error(`the diagram has "${s}" for a number, in ${value}`);
        }
        return n;
    });
}
export const pairIn = (value: string | undefined) =>
    numbersIn(value).slice(0, 2) as Pair;

/** The numbers along an axis that runs between `ends`, from the run
 * `(first,step,last)`: PreFigure spaces them evenly from the first to the
 * last, in the whole number of steps nearest to that, so a step the converter
 * has rounded still ends at the last. It leaves out one past an end, by
 * however little. */
function runOf(value: string | undefined, ends: Pair): number[] | null {
    if (value === undefined) return null;
    const [first, step, last] = numbersIn(value);
    const steps = Math.round((last - first) / step);
    if (!(steps >= 0 && steps < 1000)) {
        throw Error(`an axis numbered in ${steps} steps`);
    }
    return Array.from({ length: steps + 1 }, (_, i) =>
        i === steps ? last : first + (i * (last - first)) / steps,
    )
        .filter((n) => ends[0] <= n && n <= ends[1])
        .map((n) => Number(n.toPrecision(12)));
}

/** The side of its place a label is written on, in the words of
 * `positionFromAnchor`. */
export const SIDES: Record<string, string> = {
    north: "top",
    northeast: "upperright",
    east: "right",
    southeast: "lowerright",
    south: "bottom",
    southwest: "lowerleft",
    west: "left",
    northwest: "upperleft",
};

const LEGEND_CORNERS: Record<string, string> = {
    sw: "upperright",
    se: "upperleft",
    nw: "lowerright",
    ne: "lowerleft",
};

/** What `[from, to]` covers of `range`, `null` for nothing of it. */
function within([from, to]: Pair, range: Pair): Pair | null {
    const cut: Pair = [Math.max(from, range[0]), Math.min(to, range[1])];
    return cut[0] <= cut[1] ? cut : null;
}

const MARKS = new Set(["rectangle", "point", "polygon", "arc"]);

/** The color a mark is seen in: its fill, or a line's stroke. */
function colorOf(mark: Tag): string | undefined {
    const { fill, stroke } = mark.attributes;
    return mark.name === "polygon" ? stroke : (fill ?? stroke);
}

/** A box while it is read: how wide it is, and the end of a whisker whose
 * short line across it is still to come. */
type DrawnBox = ChartBox & {
    box: Pair;
    whiskers: Pair;
    width: number;
    uncapped: number | null;
};

/** Add to `box`, the last one drawn, a line drawn after it: its median, a
 * whisker, or the short line across a whisker's end. Any other is an error,
 * and so is one drawn before its box, which would be painted over it. */
function addLine(
    box: DrawnBox | undefined,
    [fromX, fromY]: Pair,
    [toX, toY]: Pair,
) {
    if (!box || Math.abs((fromX + toX) / 2 - box.over) > 1e-9) {
        throw Error("a line of a box plot isn't in the middle of a box");
    }
    const [bottom, top] = box.box;
    const near = (a: number, b: number) =>
        Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(bottom), Math.abs(top));
    const length = toX - fromX;
    if (fromX === toX && box.uncapped !== null) {
        throw Error("a whisker has no line across its end");
    }
    if (fromX === toX && toY > fromY && near(fromY, top)) {
        box.whiskers[1] = box.uncapped = toY;
    } else if (fromX === toX && toY < fromY && near(fromY, bottom)) {
        box.whiskers[0] = box.uncapped = toY;
    } else if (fromY === toY && Math.abs(length - box.width) < 1e-9) {
        box.median = fromY;
    } else if (
        fromY === toY &&
        fromY === box.uncapped &&
        length > 0 &&
        length < box.width
    ) {
        box.uncapped = null;
    } else {
        throw Error("a line of a box is no median, whisker or whisker's end");
    }
}

/** What the diagram `xml` of a chart draws. */
export function describeDiagram(
    xml: string,
): Omit<
    ChartDescription,
    | "kind"
    | "drawn"
    | "description"
    | "shortDescription"
    | "decorative"
    | "width"
    | "aspectRatio"
> {
    const diagram = parseDiagram(xml);
    const drawing = childNamed(diagram, "coordinates")!;
    const [xMin, yMin, xMax, yMax] = numbersIn(drawing.attributes.bbox);
    const x: Pair = [xMin, xMax];
    const y: Pair = [yMin, yMax];
    const axes = childNamed(drawing, "axes");
    if (!(xMin < xMax && yMin < yMax)) {
        throw Error(`an axis of no length: ${drawing.attributes.bbox}`);
    }
    if (!Number.isFinite(xMax - xMin) || !Number.isFinite(yMax - yMin)) {
        throw Error(`an axis too long to draw: ${drawing.attributes.bbox}`);
    }
    // Else PreFigure numbers both axes itself.
    if (axes && axes.attributes.decorations !== "no") {
        throw Error("its axes have numbers of PreFigure's own");
    }

    const bars: ChartBar[] = [];
    const points: ChartPoint[] = [];
    const lines: ChartLine[] = [];
    const slices: ChartSlice[] = [];
    // Only a box plot has straight lines: its medians and its whiskers.
    const isBoxPlot = xml.includes("<line ");
    const boxes: DrawnBox[] = [];
    const names: string[] = [];
    const marks = new Map<string, Tag>();
    let printed: ChartPrinted[] = [];
    let title = "";
    const caption = textOf(childNamed(diagram, "caption"));

    function draw(tag: Tag) {
        const { name, attributes } = tag;
        const color = colorOf(tag);
        if (MARKS.has(name)) marks.set(attributes.at, tag);
        if (name === "group") {
            tagsOf(tag).forEach(draw);
        } else if (name === "rectangle") {
            const [left, bottom] = pairIn(attributes["lower-left"]);
            const [width, height] = pairIn(attributes.dimensions);
            if (!Number.isFinite(left + width + (bottom + height))) {
                throw Error("a bar ends past the largest number");
            }
            const across = within([left, left + width], x);
            const up = within([bottom, bottom + height], y);
            if (attributes.cliptobbox !== "yes") {
                throw Error("a bar isn't cut off at the edges of its chart");
            }
            if (isBoxPlot) {
                const box: Pair = [bottom, bottom + height];
                boxes.push({
                    over: Number((left + width / 2).toPrecision(12)),
                    box,
                    median: null,
                    whiskers: [...box],
                    outliers: [],
                    color,
                    width,
                    uncapped: null,
                });
                return;
            }
            // One that lies past an edge isn't seen.
            if (!across || !up) return;
            bars.push({ x: across, y: up, color });
            // Nor is what was printed where this bar is now painted.
            printed = printed.filter(
                ({ at }) =>
                    !within([at[0], at[0]], across) ||
                    !within([at[1], at[1]], up),
            );
        } else if (name === "line") {
            if (attributes.cliptobbox !== "yes" || attributes.fill) {
                throw Error("a line of a box is filled, or isn't cut off");
            }
            addLine(
                boxes[boxes.length - 1],
                pairIn(attributes.p1),
                pairIn(attributes.p2),
            );
        } else if (name === "point") {
            // The converter leaves out one past an edge.
            if (attributes.cliptobbox === "yes") {
                throw Error("a point near an edge of its chart is cut off");
            }
            const at = pairIn(attributes.p);
            if (!isBoxPlot) {
                points.push({ at, color });
                return;
            }
            const box = boxes[boxes.length - 1];
            if (at[0] !== box?.over) throw Error("an outlier over no box");
            box.outliers.push(at[1]);
        } else if (name === "polygon") {
            if (attributes.closed !== "no" || attributes.fill !== undefined) {
                throw Error("a line is drawn as a closed or a filled shape");
            }
            if (attributes.cliptobbox !== "yes") {
                throw Error("a line isn't cut off at the edges of its chart");
            }
            const all = numbersIn(attributes.points);
            const through = all.flatMap((n, i) =>
                i % 2 ? [] : [[n, all[i + 1]] as Pair],
            );
            lines.push({ through, color });
        } else if (name === "arc") {
            if (attributes.sector !== "yes") {
                throw Error("a slice is drawn as its rim alone");
            }
            const { center, radius } = attributes;
            if (center !== "(0,0)" || radius !== "1" || !(xMax >= 1)) {
                throw Error("a slice isn't of the one circle, all of it seen");
            }
            // Measured the other way round, from the right.
            const [from, to] = numbersIn(attributes.range);
            slices.push({ from: 90 - from, to: 90 - to, color });
        } else if (name === "tick-mark") {
            const at = Number(attributes.location);
            if (at !== names.length + 1) {
                throw Error(`a name at ${at}, after ${names.length} names`);
            }
            names.push(textOf(tag));
        } else if (name === "label") {
            const text = textOf(tag);
            const at = pairIn(attributes.anchor);
            // The title is written large above the drawing, and is its
            // caption too.
            if (attributes.scale !== undefined && text === caption) {
                title = text;
                return;
            }
            printed.push({
                text,
                at,
                side: SIDES[attributes.alignment] ?? attributes.alignment,
            });
        } else if (name !== "axes" && name !== "legend") {
            throw Error(`a chart draws a <${name}>, which isn't described yet`);
        }
    }
    tagsOf(drawing).forEach(draw);

    if (boxes.some((box) => box.uncapped !== null)) {
        throw Error("a whisker has no line across its end");
    }

    // A pie is a circle only where a unit is as long across as up.
    if (slices.length > 0) {
        const [width, height] = pairIn(diagram.attributes.dimensions);
        const stretch = width / (xMax - xMin) / (height / (yMax - yMin));
        if (Math.abs(stretch - 1) > 1e-6) {
            throw Error(
                `the pie isn't round: ${stretch} times as wide as tall`,
            );
        }
    }

    const legend = childNamed(drawing, "legend");
    return {
        title,
        xRange: axes ? x : null,
        yRange: axes ? y : null,
        xLabel: axes ? textOf(childNamed(axes, "xlabel")) : null,
        yLabel: axes ? textOf(childNamed(axes, "ylabel")) : null,
        xNumbers: runOf(axes?.attributes.hlabels, x),
        yNumbers: runOf(axes?.attributes.vlabels, y),
        xNames: names.length > 0 ? names : null,
        bars,
        points,
        lines,
        slices,
        boxes: boxes
            .map(({ width, uncapped, ...box }) => ({
                ...box,
                box: within(box.box, y),
                median:
                    box.median !== null && within([box.median, box.median], y)
                        ? box.median
                        : null,
                whiskers: within(box.whiskers, y),
            }))
            // One past the axis' ends isn't seen.
            .filter((box) => box.whiskers || box.outliers.length > 0),
        printed,
        legend: legend ? legendOf(legend, xMin, marks) : null,
        spoken: spokenOf(diagram),
    };
}

/** A legend: where it is, and its entries, each with the swatch PreFigure
 * draws for the mark it stands for. */
function legendOf(
    legend: Tag,
    left: number,
    marks: Map<string, Tag>,
): ChartLegend {
    const { alignment, anchor } = legend.attributes;
    const [x] = pairIn(anchor);
    return {
        position:
            alignment === "s"
                ? "outsidebottom"
                : // Both hang to the lower right of where they are anchored: the
                  // plot's upper left corner itself, or its right edge, from
                  // where a wide one is pulled back, even past the left edge.
                  alignment === "se" && x !== left
                  ? "outsideright"
                  : LEGEND_CORNERS[alignment],
        entries: tagsOf(legend).map((item) => {
            const mark = marks.get(item.attributes.ref);
            if (!mark) {
                throw Error(`a legend entry for no mark: ${textOf(item)}`);
            }
            return {
                swatch: mark.name === "polygon" ? "line" : "rectangle",
                label: textOf(item),
                color: colorOf(mark),
            };
        }),
    };
}

/** Throw unless the diagram is as large as the chart it is drawn in, `width`
 * pixels across, and says the chart's short description where a screen
 * reader starts. */
function checkDiagram(
    xml: string,
    width: unknown,
    aspectRatio: number,
    shortDescription: string | undefined,
) {
    const diagram = parseDiagram(xml);
    const [across, up] = pairIn(diagram.attributes.dimensions);
    const [left, bottom, right, top] = numbersIn(diagram.attributes.margins);
    const near = (a: number, b: number) =>
        !Number.isFinite(b) || Math.abs(a - b) <= 1e-6 * Math.max(1, b);
    if (
        typeof width === "number" &&
        !(
            near(across + left + right, width) &&
            near(up + bottom + top, width / aspectRatio)
        )
    ) {
        throw Error(
            `the diagram isn't as large as its chart: ${across + left + right} by ${up + bottom + top}`,
        );
    }
    const figure = childNamed(childNamed(diagram, "annotations"), "annotation");
    const said = shortDescriptionOf({
        shortDescription: figure?.attributes.text ?? "",
    });
    if (said !== (shortDescription ?? "")) {
        throw Error(`the diagram's own description is ${written(said)}`);
    }
}

/** What a screen reader says as a reader steps through the marks: each mark,
 * under its series where the chart has several. (What it says at the chart
 * itself is its short description.) */
function spokenOf(diagram: Tag): ChartSpoken[] {
    const figure = childNamed(childNamed(diagram, "annotations"), "annotation");
    return tagsOf(figure!).map((spoken) => {
        const { ref, text } = spoken.attributes;
        return ref.startsWith("series-")
            ? {
                  series: text,
                  marks: tagsOf(spoken).map((mark) => mark.attributes.text),
              }
            : text;
    });
}

// ---- A chart ----------------------------------------------------------------

/** The diagram a chart, or a graph PreFigure draws (`./prefigureGraphs.ts`),
 * is drawn from, `null` for one that draws nothing, and
 * whether a screen reader can step through its marks. */
export function diagramOf(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
): { xml: string | null; hasAuthorAnnotations: boolean } {
    const props = element.data?.props as any;
    if ("prefigureXML" in props) {
        return {
            xml: props.prefigureXML,
            hasAuthorAnnotations: props.hasAuthorAnnotations === true,
        };
    }
    return graphToPrefigure(
        {
            elements: flatDast.elements as any,
            graphId: element.data!.id,
            darkMode: false,
        },
        {
            // In English, as a case loads no translations.
            translate: createTranslator(["en"], {}),
        },
    );
}

/** What `element`, a `<chart>`'s, draws. */
export function describeChart(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
): ChartDescription {
    const props = (element.data?.props ?? {}) as Record<string, any>;
    const { xml, hasAuthorAnnotations } = diagramOf(flatDast, element);
    const ratio = Number(props.aspectRatio);
    if (xml !== null) {
        checkDiagram(xml, props.width?.size, ratio, shortDescriptionOf(props));
    }
    return {
        kind: "chart",
        drawn: xml !== null,
        description: descriptionOf(flatDast, element, showsOfElement),
        ...describeShortDescription("chart", props),
        width: cssSize(props.width),
        aspectRatio: Number.isFinite(ratio) ? ratio : null,
        ...(xml === null ? {} : describeDiagram(xml)),
        ...(xml === null || hasAuthorAnnotations ? {} : { spoken: [] }),
    };
}

// ---- The comparison ---------------------------------------------------------

/** Whether `got` is `want`: numbers to within 1e-9 (1e-9 of their size, for
 * one larger than 1), a color in any letter case, lists entry by entry. */
export function same(field: string, want: unknown, got: unknown): boolean {
    if (typeof want === "number" && typeof got === "number") {
        return Math.abs(want - got) <= 1e-9 * Math.max(1, Math.abs(want));
    }
    if (Array.isArray(want) && Array.isArray(got)) {
        return (
            want.length === got.length &&
            want.every((w, i) => same(field, w, got[i]))
        );
    }
    if (field === "color" && typeof got === "string") {
        return String(want).toLowerCase() === got.toLowerCase();
    }
    if (typeof want === "object" && want !== null) {
        return JSON.stringify(want) === JSON.stringify(got);
    }
    return want === got;
}

export const written = (value: unknown) => JSON.stringify(value) ?? "not sent";

/** How the list `got` differs from `want`: first how many there are, then
 * each entry, in the fields `want` writes for it. */
function listDifferences(
    where: string,
    want: Record<string, unknown>[],
    got: Record<string, unknown>[],
): string[] {
    if (want.length !== got.length) {
        return [
            `${where}: ${got.length} drawn (${written(got)}), expected ${want.length}`,
        ];
    }
    return want.flatMap((entry, i) =>
        Object.entries(entry)
            .filter(([field, value]) => !same(field, value, got[i][field]))
            .map(
                ([field, value]) =>
                    `${where}[${i + 1}].${field} is ${written(got[i][field])}, expected ${written(value)}`,
            ),
    );
}

/** How a chart's description differs from the fields `want` names. */
export function chartDifferences(
    want: Record<string, unknown>,
    got: ChartDescription,
): string[] {
    const differences: string[] = [];
    for (const [field, value] of Object.entries(want)) {
        const drawn = (got as Record<string, unknown>)[field];
        if (!got.drawn && !PLAIN_FIELDS.has(field)) {
            differences.push(`the chart draws nothing, so no ${field}`);
        } else if (field in MARK_FIELDS) {
            differences.push(
                ...listDifferences(field, value as any, drawn as any),
            );
        } else if (field === "legend" && value !== null && drawn !== null) {
            const { entries, ...rest } = value as Record<string, unknown>;
            const legend = drawn as ChartLegend;
            if ("position" in rest && rest.position !== legend.position) {
                differences.push(
                    `legend.position is ${written(legend.position)}, expected ${written(rest.position)}`,
                );
            }
            if (entries !== undefined) {
                differences.push(
                    ...listDifferences(
                        "legend.entries",
                        entries as any,
                        legend.entries,
                    ),
                );
            }
        } else if (!same(field, value, drawn)) {
            differences.push(
                `${field} is ${written(drawn)}, expected ${written(value)}`,
            );
        }
    }
    return differences;
}

/** How what is drawn for the component `componentIdx` differs from `want`, a
 * check of a chart. */
export function chartFailures(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
    want: Record<string, unknown>,
): string[] {
    const element = elementDrawn(flatDast, componentIdx);
    if (element === null) {
        return [`it is not drawn (it is hidden, or inside something hidden)`];
    }
    if (element.name !== "chart") {
        return [`it is drawn as a <${element.name}>, expected a chart`];
    }
    let described: ChartDescription;
    try {
        described = describeChart(flatDast, element);
    } catch (e) {
        return [`its drawing can't be read: ${(e as Error).message}`];
    }
    return chartDifferences(want, described);
}

// ---- The form of a check ----------------------------------------------------

export const isNumber = (v: unknown) => typeof v === "number";
export const isText = (v: unknown) => typeof v === "string";
export const isPair = (v: unknown) =>
    Array.isArray(v) && v.length === 2 && v.every(isNumber);
export const isMapping = (v: unknown): v is Record<string, unknown> =>
    typeof v === "object" && v !== null && !Array.isArray(v);

/** Whether `value` is the form a mark's field `field` is written in. */
function isMarkValue(field: string, value: unknown): boolean {
    if (field === "from" || field === "to" || field === "over") {
        return isNumber(value);
    }
    if (field === "median") return value === null || isNumber(value);
    if (field === "box" || field === "whiskers") {
        return value === null || isPair(value);
    }
    if (field === "outliers") {
        return Array.isArray(value) && value.every(isNumber);
    }
    if (field === "through") return Array.isArray(value) && value.every(isPair);
    if (field === "x" || field === "y" || field === "at") return isPair(value);
    return isText(value);
}

/** What is wrong with a list of marks or entries, each a mapping of
 * `fields`. */
function listProblems(
    where: string,
    fields: string[],
    value: unknown,
): string[] {
    if (!Array.isArray(value) || !value.every(isMapping)) {
        return [`${where} is not a list of mappings`];
    }
    return value.flatMap((entry, i) =>
        Object.entries(entry).flatMap(([field, v]) =>
            !fields.includes(field)
                ? [`${where}[${i + 1}]: unknown field "${field}"`]
                : isMarkValue(field, v)
                  ? []
                  : [
                        `${where}[${i + 1}].${field} is not what it is written as`,
                    ],
        ),
    );
}

/** What is wrong with the form of the fields `fields` of a `renders` check
 * of a chart, as sentences. */
export function chartFieldsProblems(fields: Record<string, unknown>): string[] {
    return Object.entries(fields).flatMap(([field, value]) => {
        if (!CHART_FIELDS.has(field)) {
            return [`unknown field "${field}" of a chart`];
        }
        if (field in MARK_FIELDS) {
            return listProblems(field, MARK_FIELDS[field], value);
        }
        if (PAIR_FIELDS.has(field)) {
            return value === null || isPair(value)
                ? []
                : [`${field} is not two numbers, or null`];
        }
        if (LIST_FIELDS.has(field)) {
            const each = field === "xNames" ? isText : isNumber;
            return value === null || (Array.isArray(value) && value.every(each))
                ? []
                : [
                      `${field} is not a list of ${field === "xNames" ? `texts (quote a number: "1")` : "numbers"}, or null`,
                  ];
        }
        if (TEXT_FIELDS.has(field)) {
            return isText(value) || (value === null && field !== "title")
                ? []
                : [`${field} is not a text`];
        }
        if (field === "legend" && value !== null) {
            if (!isMapping(value)) return ["legend is not a mapping, or null"];
            return Object.entries(value).flatMap(([key, v]) =>
                key === "entries"
                    ? listProblems("legend.entries", ENTRY_FIELDS, v)
                    : key !== "position"
                      ? [`legend: unknown field "${key}"`]
                      : isText(v)
                        ? []
                        : ["legend.position is not a text"],
            );
        }
        if (field === "spoken") {
            return Array.isArray(value) &&
                value.every(
                    (s) =>
                        isText(s) ||
                        (isMapping(s) &&
                            Object.keys(s).join() === "series,marks" &&
                            isText(s.series) &&
                            Array.isArray(s.marks) &&
                            s.marks.every(isText)),
                )
                ? []
                : [
                      `spoken is not a list of texts, or of { series, marks } with several series`,
                  ];
        }
        return [];
    });
}
