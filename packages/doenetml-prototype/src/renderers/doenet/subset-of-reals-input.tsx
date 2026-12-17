import React from "react";
import {
    numberLineEdit,
    type NumberLine,
    type NumberLineEdit,
} from "@doenet/doenetml-core";
import { BasicComponent } from "../types";
import { useAppSelector } from "../../state/hooks";
import { useCore } from "./_core";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { InputLabelProps, processLabelWithMath } from "./_labeled-input";
import "./subset-of-reals-input.css";

type PointDisplayed = { value: number; inSubset: boolean };
type IntervalDisplayed = { left: number; right: number; inSubset: boolean };

type SubsetOfRealsInputData = {
    props: InputLabelProps & {
        /** The points the line shows, ascending, which the actions index. */
        pointsDisplayed: PointDisplayed[];
        /** The interval left of each shown point and right of the last. */
        intervalsDisplayed: IntervalDisplayed[];
        xMin: number;
        xMax: number;
        /** Whether the controls are hidden and the line takes no input. */
        fixed: boolean;
        /** The line as the core holds it, which an edit is formed from. */
        line?: NumberLine;
    };
};

type Mode = "add" | "toggle" | "move";

const MODES: [Mode, string][] = [
    ["add", "Add/Remove points"],
    ["toggle", "Toggle points and intervals"],
    ["move", "Move points"],
];

// The drawing's coordinates: the line runs between the arrowheads at
// LINE_START and LINE_END; xMin and xMax sit at FIRST_TICK and LAST_TICK,
// as the current viewer lays out -10 and 10.
const WIDTH = 808;
const HEIGHT = 80;
const AXIS_Y = 40;
const LINE_START = 20;
const LINE_END = 780;
const FIRST_TICK = 40;
const LAST_TICK = 760;
/** How near, in drawing units, a press must be to grab a point. */
const HIT_TOLERANCE = 8;

/** A step between labeled ticks giving at most about 20 of them: 1, 2 or 5
 * times a power of ten. */
function tickStep(span: number): number {
    if (!(span > 0) || !Number.isFinite(span)) return 1;
    const raw = span / 20;
    const power = 10 ** Math.floor(Math.log10(raw));
    for (const m of [1, 2, 5, 10]) {
        if (m * power >= raw) return m * power;
    }
    return 10 * power;
}

/**
 * SubsetOfRealsInput: a number line on which a student marks a subset of
 * the reals, as the current viewer draws one. In "add/remove" mode a click
 * adds a point or removes the one clicked; in "toggle" mode a click takes
 * a point or the interval clicked into the subset or out of it; in "move"
 * mode a point is dragged. "Clear" empties it, "R" makes it the whole line.
 * Each edit is formed whole by `numberLineEdit` (ADR 0120: the renderer
 * computes the edited value), which rounds a point to `dx` and holds it
 * between `xMin` and `xMax`, and is requested of the core.
 */
export const SubsetOfRealsInput: BasicComponent<SubsetOfRealsInputData> = ({
    node,
    htmlId,
}) => {
    const core = useCore();
    const onServer = useAppSelector(renderingOnServerSelector);
    const {
        label,
        labelHasLatex,
        shortDescription,
        pointsDisplayed = [],
        intervalsDisplayed = [],
        fixed,
    } = node.data.props;
    const xMin = Number.isFinite(node.data.props.xMin)
        ? node.data.props.xMin
        : -10;
    const xMax =
        Number.isFinite(node.data.props.xMax) && node.data.props.xMax > xMin
            ? node.data.props.xMax
            : xMin + 20;
    const [mode, setMode] = React.useState<Mode>("add");
    const grabbed = React.useRef<number | null>(null);
    const svgRef = React.useRef<SVGSVGElement | null>(null);
    const labelId = htmlId ? `${htmlId}-label` : undefined;
    const hasLabel = !!label?.trim();

    /** Ask for the line after `edit`: its subset and its additional
     * points, whole. */
    const send = (edit: NumberLineEdit) => {
        const line = node.data.props.line;
        const value = line && numberLineEdit(line, edit);
        if (!value) return;
        const component = node.data.id;
        core.request([
            { component, prop: "subsetValue", value: value.subsetValue },
            {
                component,
                prop: "additionalPoints",
                value: value.additionalPoints,
            },
        ]);
    };

    const toPosition = (x: number) =>
        FIRST_TICK + ((x - xMin) / (xMax - xMin)) * (LAST_TICK - FIRST_TICK);
    const toValue = (position: number) =>
        xMin +
        ((position - FIRST_TICK) / (LAST_TICK - FIRST_TICK)) * (xMax - xMin);

    /** Where a pointer event is, in drawing units. */
    const positionOf = (e: React.PointerEvent) => {
        const box = svgRef.current?.getBoundingClientRect();
        if (!box || box.width === 0) return 0;
        return ((e.clientX - box.left) / box.width) * WIDTH;
    };

    /** The shown point within reach of `position`, if any. */
    const pointAt = (position: number) => {
        const i = pointsDisplayed.findIndex(
            (p) => Math.abs(toPosition(p.value) - position) < HIT_TOLERANCE,
        );
        return i === -1 ? null : i;
    };

    const onPointerDown = (e: React.PointerEvent) => {
        if (fixed) return;
        grabbed.current = pointAt(positionOf(e));
        if (grabbed.current !== null && mode === "move") {
            (e.target as Element).setPointerCapture?.(e.pointerId);
        }
    };

    const onPointerMove = (e: React.PointerEvent) => {
        if (fixed || mode !== "move" || grabbed.current === null) return;
        send({
            kind: "movePoint",
            pointInd: grabbed.current,
            value: toValue(positionOf(e)),
        });
    };

    const onPointerUp = (e: React.PointerEvent) => {
        if (fixed) return;
        const position = positionOf(e);
        const value = toValue(position);
        const point = grabbed.current;
        grabbed.current = null;
        if (mode === "move") {
            if (point !== null) {
                send({ kind: "movePoint", pointInd: point, value });
            }
        } else if (mode === "add") {
            if (point !== null) {
                send({ kind: "deletePoint", pointInd: point });
            } else {
                send({ kind: "addPoint", value });
            }
        } else if (point !== null) {
            send({ kind: "togglePoint", pointInd: point });
        } else {
            // The interval clicked: as many as the points left of it.
            const intervalInd = pointsDisplayed.filter(
                (p) => p.value < value,
            ).length;
            send({ kind: "toggleInterval", intervalInd });
        }
    };

    // The axis: its ticks and their labels.
    const step = tickStep(xMax - xMin);
    const ticks: React.ReactNode[] = [];
    const first = Math.ceil(xMin / step - 1e-9);
    const last = Math.floor(xMax / step + 1e-9);
    for (let k = first; k <= last; k++) {
        const x = Number((k * step).toPrecision(12));
        const at = toPosition(x);
        ticks.push(
            <g key={k}>
                <line
                    x1={at}
                    y1={AXIS_Y - 5}
                    x2={at}
                    y2={AXIS_Y + 5}
                    className="subset-axis"
                    strokeWidth={1}
                />
                <text x={at} y={AXIS_Y + 26} className="subset-tick-label">
                    {x}
                </text>
            </g>,
        );
    }

    // The intervals in the subset, drawn thick, with an arrowhead where
    // one runs off the line.
    const intervals: React.ReactNode[] = [];
    intervalsDisplayed.forEach((iv, i) => {
        if (!iv.inSubset || iv.right < iv.left) return;
        let lo = toPosition(iv.left);
        let hi = toPosition(iv.right);
        if (lo < LINE_START + 18) {
            lo = LINE_START;
            intervals.push(
                <polygon
                    key={`lo${i}`}
                    points={`5,${AXIS_Y} 20,${AXIS_Y + 10} 20,${AXIS_Y - 10}`}
                    className="subset-in"
                />,
            );
        }
        if (hi > LINE_END - 2) {
            hi = LINE_END + 2;
            intervals.push(
                <polygon
                    key={`hi${i}`}
                    points={`795,${AXIS_Y} 780,${AXIS_Y + 10} 780,${AXIS_Y - 10}`}
                    className="subset-in"
                />,
            );
        }
        if (hi > lo) {
            intervals.push(
                <line
                    key={`iv${i}`}
                    x1={lo}
                    y1={AXIS_Y}
                    x2={hi}
                    y2={AXIS_Y}
                    className="subset-in"
                    strokeWidth={8}
                />,
            );
        }
    });

    const points = pointsDisplayed.map((p, i) => (
        <circle
            key={i}
            cx={toPosition(p.value)}
            cy={AXIS_Y}
            r={6}
            className={p.inSubset ? "subset-point-closed" : "subset-point-open"}
            strokeWidth={1}
        />
    ));

    const description = describe(pointsDisplayed, intervalsDisplayed);

    const controls =
        fixed || onServer ? null : (
            <div className="subset-of-reals-input-controls">
                <span
                    className="subset-of-reals-input-modes"
                    role="group"
                    aria-label="Mode"
                >
                    {MODES.map(([m, text]) => (
                        <button
                            key={m}
                            type="button"
                            aria-pressed={mode === m}
                            className={mode === m ? "selected" : undefined}
                            onClick={() => setMode(m)}
                        >
                            {text}
                        </button>
                    ))}
                </span>
                <span className="subset-of-reals-input-actions">
                    <button
                        type="button"
                        onClick={() => send({ kind: "clear" })}
                    >
                        Clear
                    </button>
                    <button
                        type="button"
                        aria-label="All real numbers"
                        onClick={() => send({ kind: "setToR" })}
                    >
                        ℝ
                    </button>
                </span>
            </div>
        );

    return (
        <div className="subset-of-reals-input" id={htmlId}>
            {hasLabel ? (
                <div className="input-label" id={labelId}>
                    {processLabelWithMath(label, labelHasLatex)}
                </div>
            ) : null}
            {/* A number line runs left to right in every language. */}
            <div dir="ltr">
                {controls}
                <svg
                    ref={svgRef}
                    viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
                    width={WIDTH}
                    height={HEIGHT}
                    role="img"
                    aria-labelledby={hasLabel ? labelId : undefined}
                    aria-label={hasLabel ? undefined : shortDescription}
                    aria-description={description}
                    onPointerDown={onPointerDown}
                    onPointerMove={onPointerMove}
                    onPointerUp={onPointerUp}
                    onPointerLeave={(e) => {
                        if (mode === "move" && grabbed.current !== null) {
                            onPointerUp(e);
                        }
                    }}
                >
                    <polygon
                        points={`5,${AXIS_Y} 20,${AXIS_Y + 10} 20,${AXIS_Y - 10}`}
                        className="subset-axis-head"
                    />
                    <polygon
                        points={`795,${AXIS_Y} 780,${AXIS_Y + 10} 780,${AXIS_Y - 10}`}
                        className="subset-axis-head"
                    />
                    {intervals}
                    {ticks}
                    <line
                        x1={LINE_START}
                        y1={AXIS_Y}
                        x2={LINE_END}
                        y2={AXIS_Y}
                        className="subset-axis"
                        strokeWidth={2}
                    />
                    {points}
                </svg>
            </div>
        </div>
    );
};

/** The subset in words, for a screen reader: its intervals and points. */
function describe(
    points: PointDisplayed[],
    intervals: IntervalDisplayed[],
): string {
    const number = (x: number) =>
        x === Infinity
            ? "infinity"
            : x === -Infinity
              ? "minus infinity"
              : String(x);
    const parts: string[] = [];
    intervals.forEach((iv, i) => {
        if (iv.inSubset) {
            parts.push(`from ${number(iv.left)} to ${number(iv.right)}`);
        }
        const p = points[i];
        if (p?.inSubset) parts.push(`the point ${number(p.value)}`);
    });
    return parts.length === 0
        ? "The empty set"
        : `The subset: ${parts.join(", ")}`;
}
