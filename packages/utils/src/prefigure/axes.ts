import { darkModeAxisStrokeAttr, formatNumber } from "./common";
import { cleanNumber, roundHalfToEven } from "./grid";
import { labelMarkup, THEME_AWARE_LABEL_COLOR_ATTR } from "./label";
import type { GraphBounds, GraphDependencyValues } from "./types";

/**
 * The numbers between those written along an axis, in the power of ten below
 * twice the axis' length: `label_delta` in PreFigure's `axes.py`, so that the
 * ones written here are the ones it writes itself.
 */
function labelStep(length: number): number {
    let distance = length;
    let step = 1;
    while (distance > 10) {
        distance /= 10;
        step *= 10;
    }
    while (distance <= 1) {
        distance *= 10;
        step /= 10;
    }
    const twice = roundHalfToEven(2 * distance);
    return step * (twice <= 2 ? 0.2 : twice <= 4 ? 0.5 : twice <= 11 ? 1 : 2);
}

/** One of a graph's axes: its ends in the graph, and what is drawn of it. */
type Axis = {
    /** The bounds, the first of them at the left or the bottom. */
    range: [number, number];
    /** The part drawn, the same way around; `null` for none. */
    drawn: [number, number] | null;
    name: "horizontal" | "vertical";
    label: string;
};

/** The part of an axis with bounds `range` that `portion` draws. */
function drawnPart(
    range: [number, number],
    isDisplayed: unknown,
    portion: unknown,
): [number, number] | null {
    if (!isDisplayed) {
        return null;
    }
    const cut =
        portion === "positiveOnly"
            ? (end: number) => Math.max(end, 0)
            : portion === "negativeOnly"
              ? (end: number) => Math.min(end, 0)
              : (end: number) => end;
    const [from, to] = range.map(cut);
    // A half that is all out of the graph.
    return from === to ? null : [from, to];
}

/**
 * The numbers on `axis`, each with its tick, as PreFigure writes them: none at
 * an end of the graph, or where the axes cross. PreFigure writes none on an
 * axis from a larger number to a smaller one, and spaces those of half an axis
 * for the half.
 */
function tickMarks(axis: Axis, crosses: boolean, strokeAttr: string): string {
    const [low, high] = [...axis.range].sort((a, b) => a - b);
    if (!axis.drawn || !(high > low) || !Number.isFinite(high - low)) {
        return "";
    }
    const [from, to] = [...axis.drawn].sort((a, b) => a - b);
    const step = labelStep(high - low);
    const marks: string[] = [];
    const first = Math.ceil(from / step - 1e-10);
    // About ten, but counted: one added to a large enough number is nothing.
    const count = Math.floor(to / step + 1e-10) - first + 1;
    for (let i = 0; i < Math.min(count, 20); i++) {
        const at = cleanNumber((first + i) * step);
        const isAt = (n: number) => Math.abs(at - n) < 1e-10 * step;
        if (isAt(low) || isAt(high) || (at === 0 && crosses)) {
            continue;
        }
        const text = at.toLocaleString("en-US", { maximumFractionDigits: 20 });
        marks.push(
            `<tick-mark axis="${axis.name}" location="${formatNumber(at)}"${strokeAttr} ${THEME_AWARE_LABEL_COLOR_ATTR}><m>\\text{${text}}</m></tick-mark>`,
        );
    }
    return marks.join("");
}

/**
 * The axes of a graph, or an empty string for none.
 *
 * PreFigure draws an axis whole. Half of one (`graph.half-axis`) is drawn as
 * the whole axis of coordinates over that half of the graph, with the other
 * axis apart from it.
 */
export function axesElementFromGraph({
    dependencyValues: values,
    graphBounds: [xFrom, yFrom, xTo, yTo],
    darkMode,
}: {
    dependencyValues: GraphDependencyValues;
    graphBounds: GraphBounds;
    darkMode: boolean;
}): string {
    const xLabel = labelMarkup({
        label: values.xLabel,
        labelHasLatex: values.xLabelHasLatex,
    });
    const yLabel = labelMarkup({
        label: values.yLabel,
        labelHasLatex: values.yLabelHasLatex,
    });
    const x: Axis = {
        range: [xFrom, xTo],
        drawn: drawnPart(
            [xFrom, xTo],
            values.displayXAxis,
            values.xAxisPortion,
        ),
        name: "horizontal",
        label: xLabel
            ? `<xlabel alignment="nw" ${THEME_AWARE_LABEL_COLOR_ATTR}>${xLabel}</xlabel>`
            : "",
    };
    const y: Axis = {
        range: [yFrom, yTo],
        drawn: drawnPart(
            [yFrom, yTo],
            values.displayYAxis,
            values.yAxisPortion,
        ),
        name: "vertical",
        label: yLabel
            ? `<ylabel alignment="se" ${THEME_AWARE_LABEL_COLOR_ATTR}>${yLabel}</ylabel>`
            : "",
    };
    const shown = [x, y].filter(({ drawn }) => drawn);
    const strokeAttr = darkModeAxisStrokeAttr(darkMode);
    const axesTag = (attributes: string, labels: string) =>
        labels
            ? `<axes ${attributes}${strokeAttr}>${labels}</axes>`
            : `<axes ${attributes}${strokeAttr} />`;
    const crosses = shown.length === 2;

    const isWhole = shown.every(
        ({ range, drawn }) => drawn![0] === range[0] && drawn![1] === range[1],
    );
    if (shown.length === 0) {
        return "";
    }
    if (isWhole) {
        return (
            axesTag(
                `axes="${crosses ? "all" : shown[0].name}"`,
                shown.map(({ label }) => label).join(""),
            ) +
            shown
                .filter(({ range }) => range[0] > range[1])
                .map((axis) => tickMarks(axis, crosses, strokeAttr))
                .join("")
        );
    }
    return shown
        .map((axis) => {
            const [from, to] = axis.drawn!;
            const box =
                axis === x ? [from, yFrom, to, yTo] : [xFrom, from, xTo, to];
            const bbox = `(${box.map(formatNumber).join(",")})`;
            const tag = axesTag(
                `axes="${axis.name}" decorations="no"`,
                axis.label,
            );
            // A tick is put on the axis drawn last.
            return `<coordinates bbox="${bbox}" destination="${bbox}">${tag}</coordinates>${tickMarks(axis, crosses, strokeAttr)}`;
        })
        .join("");
}
