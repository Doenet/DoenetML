import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext, LAYER_OFFSETS } from "./graph";
import { useAppSelector } from "../../state/hooks";
import { darkModeSelector } from "../../state/redux-slices/global";
import { LINE_COLOR } from "./jsxgraph/look";
import { boardLayer, dashOf, type SelectedStyle } from "./jsxgraph/style";
import { useRedrawOnBoxChange } from "./jsxgraph/off-graph";
import { asText } from "./_view-values";

/** One row of the legend: a label and the look of what it stands for, as
 * the JS worker's `legendElements` (a core may send only the label). */
type LegendElement = SelectedStyle & {
    swatchType?: "line" | "marker" | "rectangle" | string;
    filled?: boolean;
    label?: { value: string; hasLatex: boolean };
};

type LegendData = {
    props: {
        /** One entry per curve of the graph, in order. */
        legendElements: LegendElement[];
        /** `upperright` (the default), `upperleft`, `lowerright` or
         * `lowerleft`. */
        position?: string;
        /** Whether it is drawn on a box of the canvas's color. */
        boxed?: boolean;
        selectedStyle?: SelectedStyle;
        layer?: number;
    };
};

type Corner = [number, number];

/** What one row is drawn with. */
type Row = {
    swatch: JSG.GeometryElement;
    kind: string;
    label: JSG.Text | null;
};

/**
 * A legend, drawn on the board as `DoenetViewer`'s `legend.tsx` draws it
 * (#2921): in a corner of the graph, a row per element, each a swatch in
 * the style of what it stands for (a line, a marker or a rectangle) and its
 * label, on a box when `boxed`. Laid out from the board's limits and the
 * labels' measured widths, and again when the limits change.
 */
export const LegendInGraph: BasicComponent<LegendData> = ({ node, htmlId }) => {
    const board = React.useContext(GraphContext);
    const darkMode = useAppSelector(darkModeSelector);
    const props = node.data.props;
    const elements = Array.isArray(props.legendElements)
        ? props.legendElements
        : [];
    const position = (asText(props.position) ?? "upperright").toLowerCase();
    const boxed = props.boxed === true;
    const layer = 10 * (Number.isFinite(props.layer) ? props.layer! : 0);
    // What its rows are made of: changing it draws them anew. A label's
    // text alone is given to the text object already showing the old one
    // (below), so MathJax typesets the new label in place, as DoenetViewer's
    // legend does.
    const key = JSON.stringify([
        elements.map((e) => [
            e.swatchType ?? "line",
            e.label?.hasLatex ?? null,
        ]),
        position,
        boxed,
        layer,
    ]);
    // How they look: changing it repaints the objects already drawn, as
    // DoenetViewer's legend restyles its swatches in place (a style that
    // changes, the theme).
    const lookKey = JSON.stringify([
        elements.map((e) => ({ ...e, label: null })),
        props.selectedStyle ?? null,
        darkMode,
    ]);
    const labelsKey = JSON.stringify(elements.map((e) => e.label?.value));
    const latestElements = React.useRef(elements);
    latestElements.current = elements;

    const drawn = React.useRef<{ rows: Row[]; box: JSG.Polygon | null }>({
        rows: [],
        box: null,
    });
    const place = React.useRef<() => void>(() => {});
    // Drawn again, and so laid out again, when a pan or a zoom changes
    // the board's limits.
    useRedrawOnBoxChange(board, () => drawn.current.rows.length > 0);

    React.useEffect(() => {
        if (!board || elements.length === 0) return;
        const { textColor, boxFill, boxStroke } = legendColors(
            props.selectedStyle,
            darkMode,
        );
        const box = boxed
            ? (board.create(
                  "polygon",
                  [origin(), origin(), origin(), origin()],
                  {
                      fillColor: boxFill,
                      fillOpacity: 1,
                      fixed: true,
                      highlight: false,
                      layer: boardLayer(layer + LAYER_OFFSETS.base),
                      vertices: { visible: false },
                      borders: {
                          strokeColor: boxStroke,
                          strokeWidth: 1,
                          strokeOpacity: 1,
                          fixed: true,
                          highlight: false,
                          layer: boardLayer(layer + LAYER_OFFSETS.base),
                      },
                  },
              ) as JSG.Polygon)
            : null;
        let anyLatex = false;
        const rows: Row[] = latestElements.current.map((element) => {
            const kind = element.swatchType ?? "line";
            const swatch = makeSwatch(board, element, kind, darkMode, layer);
            let label: JSG.Text | null = null;
            if (element.label) {
                anyLatex ||= element.label.hasLatex;
                label = board.create("text", [0, 0, element.label.value], {
                    fixed: true,
                    highlight: false,
                    layer: boardLayer(layer + LAYER_OFFSETS.text),
                    strokeColor: textColor,
                    highlightStrokeColor: textColor,
                    // HTML, as DoenetViewer's legend, on one line, so its
                    // width is its own (#1750).
                    display: "html",
                    cssStyle: "white-space: nowrap",
                    ...(element.label.hasLatex
                        ? { useMathJax: true, parse: false }
                        : {}),
                }) as JSG.Text;
            }
            return { swatch, kind, label };
        });
        drawn.current = { rows, box };
        place.current = () => {
            board.updateRenderer();
            layOut(board, drawn.current, position);
            board.updateRenderer();
        };
        place.current();
        // Laid out again when a label is drawn at another size: typeset
        // by MathJax, or given a longer text (below).
        const resized =
            typeof ResizeObserver === "function"
                ? new ResizeObserver(() => place.current())
                : null;
        for (const { label } of rows) {
            const node = label?.rendNode as Element | undefined;
            if (node) resized?.observe(node);
        }
        let live = true;
        if (anyLatex) {
            // A label typeset by MathJax has its width once MathJax is up.
            const mathJax = (window as any).MathJax;
            Promise.resolve(mathJax?.startup?.promise).then(() => {
                if (live) place.current();
            });
        }
        return () => {
            live = false;
            resized?.disconnect();
            place.current = () => {};
            for (const { swatch, label } of rows) {
                board.removeObject(swatch);
                if (label) board.removeObject(label);
            }
            if (box) board.removeObject(box);
            drawn.current = { rows: [], box: null };
        };
        // `key` holds everything it is drawn from.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [board, key]);

    // A label whose text changed, in the text object that showed it.
    const shownLabels = React.useRef(labelsKey);
    React.useEffect(() => {
        if (shownLabels.current === labelsKey) return;
        shownLabels.current = labelsKey;
        const rows = drawn.current.rows;
        latestElements.current.forEach((element, i) => {
            const label = rows[i]?.label;
            if (label && element.label) label.setText(element.label.value);
        });
    }, [labelsKey]);

    // Its look, repainted on the objects already drawn.
    const shownLook = React.useRef(lookKey);
    React.useEffect(() => {
        if (shownLook.current === lookKey) return;
        shownLook.current = lookKey;
        const { rows, box } = drawn.current;
        const { textColor, boxFill, boxStroke } = legendColors(
            props.selectedStyle,
            darkMode,
        );
        if (box) {
            box.setAttribute({ fillColor: boxFill });
            for (const border of (box as any).borders as JSG.Segment[]) {
                border.setAttribute({ strokeColor: boxStroke });
            }
        }
        latestElements.current.forEach((element, i) => {
            const row = rows[i];
            if (!row) return;
            restyleSwatch(row.swatch, element, row.kind, darkMode);
            row.label?.setAttribute({
                strokeColor: textColor,
                highlightStrokeColor: textColor,
            });
        });
        board?.update();
        // `lookKey` holds everything it is painted from.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [lookKey]);

    // Laid out on each render: after a pan or a zoom (above).
    React.useEffect(() => {
        place.current();
    });

    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} />;
};

function origin(): Corner {
    return [0, 0];
}

/** The colors of a legend's box and labels: its style's, else the
 * canvas's, in the theme it is drawn in. */
function legendColors(
    selectedStyle: SelectedStyle | undefined,
    darkMode: boolean,
) {
    const pick = (light?: string, dark?: string) =>
        (darkMode ? (dark ?? light) : light) || undefined;
    const style = selectedStyle as
        | (SelectedStyle & {
              backgroundColor?: string;
              backgroundColorDarkMode?: string;
          })
        | undefined;
    return {
        textColor:
            pick(style?.textColor, style?.textColorDarkMode) ??
            "var(--canvasText)",
        boxFill:
            pick(style?.backgroundColor, style?.backgroundColorDarkMode) ??
            (darkMode ? "#121212" : "white"),
        boxStroke: darkMode ? "#6b6b6b" : "#949494",
    };
}

/** The look of a swatch of `kind` for `element`, in the theme it is drawn
 * in: what it is made with and what it is repainted with. */
function swatchLook(element: LegendElement, kind: string, darkMode: boolean) {
    const pick = (light?: string, dark?: string) =>
        darkMode ? (dark ?? light) : light;
    const stroke = {
        strokeColor:
            pick(element.lineColor, element.lineColorDarkMode) ?? LINE_COLOR,
        strokeWidth: element.lineWidth ?? 2,
        strokeOpacity: element.lineOpacity ?? 1,
        dash: dashOf(element.lineStyle),
    };
    if (kind === "marker") {
        const style = element.markerStyle ?? "circle";
        return {
            own: {
                fillColor:
                    pick(element.markerColor, element.markerColorDarkMode) ??
                    LINE_COLOR,
                fillOpacity: element.lineOpacity ?? 1,
                size: element.markerSize ?? 5,
                face: style === "triangle" ? "triangleup" : style,
            },
            borders: null,
        };
    }
    if (kind === "rectangle") {
        // Unfilled as DoenetViewer draws it: its fill made transparent,
        // so a change back paints the same object again.
        return {
            own: {
                fillColor:
                    pick(element.fillColor, element.fillColorDarkMode) ??
                    LINE_COLOR,
                fillOpacity: element.filled ? (element.fillOpacity ?? 0.3) : 0,
            },
            borders: stroke,
        };
    }
    return { own: stroke, borders: null };
}

/** Repaint a swatch drawn for `element`, as it is now. */
function restyleSwatch(
    swatch: JSG.GeometryElement,
    element: LegendElement,
    kind: string,
    darkMode: boolean,
) {
    const { own, borders } = swatchLook(element, kind, darkMode);
    swatch.setAttribute(own as JSG.GeometryElementAttributes);
    if (borders) {
        for (const border of (swatch as any).borders as JSG.Segment[]) {
            border.setAttribute(borders);
        }
    }
}

/** The swatch of one row, at the origin until it is laid out. */
function makeSwatch(
    board: JSG.Board,
    element: LegendElement,
    kind: string,
    darkMode: boolean,
    layer: number,
): JSG.GeometryElement {
    const { own, borders } = swatchLook(element, kind, darkMode);
    if (kind === "marker") {
        return board.create("point", origin(), {
            ...own,
            strokeColor: "none",
            fixed: true,
            highlight: false,
            withLabel: false,
            showInfobox: false,
            name: "",
            layer: boardLayer(layer + LAYER_OFFSETS.point),
        });
    }
    if (kind === "rectangle") {
        return board.create(
            "polygon",
            [origin(), origin(), origin(), origin()],
            {
                ...own,
                fixed: true,
                highlight: false,
                layer: boardLayer(layer + LAYER_OFFSETS.line),
                vertices: { visible: false },
                borders: {
                    ...borders,
                    fixed: true,
                    highlight: false,
                    layer: boardLayer(layer + LAYER_OFFSETS.line),
                },
            },
        );
    }
    // Its ends apart: a segment between one point has no direction.
    return board.create("segment", [origin(), [1, 0]], {
        ...own,
        fixed: true,
        highlight: false,
        layer: boardLayer(layer + LAYER_OFFSETS.line),
    });
}

/** Put the legend in its corner of the board, as `DoenetViewer`'s
 * `baseGeometry` and `positionLegend` do. */
function layOut(
    board: JSG.Board,
    { rows, box }: { rows: Row[]; box: JSG.Polygon | null },
    position: string,
) {
    let [xMin, yMax, xMax, yMin] = board.getBoundingBox();
    if (xMax < xMin) [xMin, xMax] = [xMax, xMin];
    if (yMax < yMin) [yMin, yMax] = [yMax, yMin];
    const dy = (yMax - yMin) * 0.06;
    const lineLength = (xMax - xMin) * 0.05;
    const dx = (xMax - xMin) * 0.02;
    const baseX = xMin + (xMax - xMin) * 0.05;
    const top = position.startsWith("upper")
        ? yMin + (yMax - yMin) * 0.95
        : yMin + (yMax - yMin) * 0.05 + dy * rows.length;
    const unitsPerPixel = (xMax - xMin) / board.canvasWidth;

    let textWidth = 0;
    for (const { label } of rows) {
        const width = (
            label?.rendNode as Element | undefined
        )?.getBoundingClientRect().width;
        if (width) textWidth = Math.max(textWidth, width);
    }
    textWidth *= unitsPerPixel;

    const x = position.endsWith("right")
        ? Math.max(baseX, xMax - lineLength - 3 * dx - textWidth)
        : baseX;

    if (box) {
        const left = x - dx / 2;
        const right = x + lineLength + dx + textWidth + dx / 2;
        const boxTop = top + dy / 2 + dy / 4;
        const bottom = top - (rows.length - 1) * dy - dy / 2 - dy / 4;
        movePolygon(box, [
            [left, boxTop],
            [right, boxTop],
            [right, bottom],
            [left, bottom],
        ]);
    }

    rows.forEach(({ swatch, kind, label }, i) => {
        const y = top - i * dy;
        if (kind === "marker") {
            move(swatch as JSG.Point, [x + lineLength / 2, y]);
        } else if (kind === "rectangle") {
            movePolygon(swatch as JSG.Polygon, [
                [x, y + dy / 4],
                [x + lineLength, y + dy / 4],
                [x + lineLength, y - dy / 4],
                [x, y - dy / 4],
            ]);
        } else {
            const line = swatch as JSG.Segment;
            move(line.point1, [x, y]);
            move(line.point2, [x + lineLength, y]);
            line.needsUpdate = true;
            line.update();
        }
        if (label) move(label, [x + lineLength + dx, y]);
    });
}

function move(o: JSG.Point | JSG.Text, [x, y]: Corner) {
    o.coords.setCoordinates(1 /* COORDS_BY_USER */, [1, x, y]);
    o.needsUpdate = true;
    o.update();
}

function movePolygon(polygon: JSG.Polygon, corners: Corner[]) {
    polygon.vertices.slice(0, 4).forEach((v, i) => move(v, corners[i]));
    for (const border of (polygon as any).borders as JSG.Segment[]) {
        border.needsUpdate = true;
        border.update();
    }
    polygon.needsUpdate = true;
    polygon.update();
}
