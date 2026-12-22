import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { InputLabelProps, processLabelWithMath } from "./_labeled-input";
import {
    ActionButton,
    ActionButtonGroup,
    ToggleButton,
    ToggleButtonGroup,
} from "@doenet/ui-components";
import "./subset-of-reals-input.css";
import { useT, type Translator } from "../../i18n";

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
    };
};

type Mode = "add" | "toggle" | "move";

const MODES: [Mode, (t: Translator) => string][] = [
    [
        "add",
        (t) => t("subset-add-remove-points", undefined, "Add/Remove points"),
    ],
    [
        "toggle",
        (t) =>
            t(
                "subset-toggle-points-intervals",
                undefined,
                "Toggle points and intervals",
            ),
    ],
    ["move", (t) => t("subset-move-points", undefined, "Move Points")],
];

// The current viewer's drawing: xMin and xMax at FIRST_TICK and
// LAST_TICK, its hash marks HASH_STEP apart.
const WIDTH = 808;
const HEIGHT = 80;
const FIRST_TICK = 40;
const HASH_STEP = 36;
const NUM_HASH_STEPS = 20;
const LAST_TICK = FIRST_TICK + NUM_HASH_STEPS * HASH_STEP;
/** How near, in drawing units, a press must be to grab a point. */
const HIT_TOLERANCE = 8;

/**
 * SubsetOfRealsInput: a number line on which a student marks a subset of
 * the reals, as the current viewer draws one. In "add/remove" mode a click
 * adds a point or removes the one clicked; in "toggle" mode a click takes
 * a point or the interval clicked into the subset or out of it; in "move"
 * mode a point is dragged. "Clear" empties it, "R" makes it the whole line.
 * The core rounds a point to `dx` and holds it between `xMin` and `xMax`.
 */
export const SubsetOfRealsInput: BasicComponent<SubsetOfRealsInputData> = ({
    node,
    htmlId,
}) => {
    const t = useT();
    const dispatch = useAppDispatch();
    const {
        label,
        labelHasLatex,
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

    const send = (actionName: string, args: Record<string, unknown> = {}) => {
        const action: Action = {
            component: "subsetOfRealsInput",
            componentIdx: node.data.id,
            actionName,
            args,
        };
        dispatch(coreActions.dispatchAction(action));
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
        send("movePoint", {
            pointInd: grabbed.current,
            value: toValue(positionOf(e)),
            transient: true,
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
                send("movePoint", { pointInd: point, value, transient: false });
            }
        } else if (mode === "add") {
            if (point !== null) {
                send("deletePoint", { pointInd: point });
            } else {
                send("addPoint", { value });
            }
        } else if (point !== null) {
            send("togglePoint", { pointInd: point });
        } else {
            // The interval clicked: as many as the points left of it.
            const intervalInd = pointsDisplayed.filter(
                (p) => p.value < value,
            ).length;
            send("toggleInterval", { intervalInd });
        }
    };

    // The axis, as the current viewer lays it out: 21 hash marks from
    // FIRST_TICK, HASH_STEP apart, labeled from xMin to xMax (-10 to 10
    // unless the author set others).
    const hashLines: React.ReactNode[] = [];
    const labels: React.ReactNode[] = [];
    for (let k = 0; k <= NUM_HASH_STEPS; k++) {
        const x = FIRST_TICK + k * HASH_STEP;
        hashLines.push(
            <line
                key={"hash" + x}
                x1={x}
                y1="35"
                x2={x}
                y2="45"
                style={{ stroke: "var(--canvasText)", strokeWidth: "1" }}
                shapeRendering="geometricPrecision"
            />,
        );
        const value = xMin + (k * (xMax - xMin)) / NUM_HASH_STEPS;
        labels.push(
            <text
                key={"label" + x}
                x={x}
                y="66"
                textAnchor="middle"
                className="text-no-select"
            >
                {Number(value.toPrecision(12))}
            </text>,
        );
    }

    // The points, then an arrowhead where an interval runs off the line.
    const storedPoints: React.ReactNode[] = pointsDisplayed.map((pt) => {
        const xPosition = toPosition(pt.value);
        return (
            <circle
                key={`point-${xPosition}`}
                cx={xPosition}
                cy="40"
                r="6"
                stroke="var(--mainPurple)"
                strokeWidth="1"
                fill={pt.inSubset ? "var(--mainPurple)" : "var(--canvas)"}
            />
        );
    });
    // The intervals in the subset, drawn thick.
    const storedLines: React.ReactNode[] = [];
    const inSubsetStyle = {
        fill: "var(--mainPurple)",
        stroke: "var(--mainPurple)",
        strokeWidth: "1",
    };
    for (const iv of intervalsDisplayed) {
        if (iv.right < iv.left || !iv.inSubset) continue;
        const lower = toPosition(iv.left);
        const higher = toPosition(iv.right);
        let lowerLine = lower;
        let higherLine = higher;
        if (lower < 38) {
            lowerLine = 20;
            storedPoints.push(
                <polygon
                    key={`lowerIntervalPoint${lower}`}
                    points="5,40 20,50 20,30"
                    style={inSubsetStyle}
                />,
            );
        }
        if (higher > 778) {
            higherLine = 782;
            storedPoints.push(
                <polygon
                    key={`higherIntervalPoint${higher}`}
                    points="795,40 780,50 780,30"
                    style={inSubsetStyle}
                />,
            );
        }
        storedLines.push(
            <line
                key={`line${lower}-${higher}`}
                x1={lowerLine}
                y1="40"
                x2={higherLine}
                y2="40"
                style={{ stroke: "var(--mainPurple)", strokeWidth: "8" }}
            />,
        );
    }

    const controlButtons = fixed ? null : (
        <>
            <ToggleButtonGroup onClick={(i) => setMode(MODES[i][0])}>
                {MODES.map(([m, text]) => (
                    <ToggleButton key={m} value={text(t)} />
                ))}
            </ToggleButtonGroup>
            <ActionButtonGroup>
                <ActionButton
                    onClick={() => send("clear")}
                    value={t("subset-clear", undefined, "Clear")}
                />
                <ActionButton onClick={() => send("setToR")} value="R" />
            </ActionButtonGroup>
        </>
    );

    const axisStyle = {
        fill: "var(--canvasText)",
        stroke: "var(--canvasText)",
        strokeWidth: "1",
    };
    // A number line runs left to right in every language: it is notation,
    // so the whole widget is a left-to-right island; its label is prose,
    // outside it.
    return (
        <>
            {hasLabel ? (
                <div id={labelId}>
                    {processLabelWithMath(label, labelHasLatex)}
                </div>
            ) : null}
            <div
                id={htmlId}
                {...(hasLabel
                    ? { role: "group", "aria-labelledby": labelId }
                    : {})}
                dir="ltr"
                style={{ width: "fit-content", maxWidth: "100%" }}
            >
                <div style={{ display: "flex", gap: "12px" }}>
                    {controlButtons}
                </div>
                <svg
                    ref={svgRef}
                    width={WIDTH}
                    height={HEIGHT}
                    style={{ backgroundColor: "var(--canvas)" }}
                    onPointerDown={onPointerDown}
                    onPointerMove={onPointerMove}
                    onPointerUp={onPointerUp}
                    onPointerLeave={(e) => {
                        if (mode === "move" && grabbed.current !== null) {
                            onPointerUp(e);
                        }
                    }}
                >
                    <polygon points="5,40 20,50 20,30" style={axisStyle} />
                    <polygon points="795,40 780,50 780,30" style={axisStyle} />
                    {storedLines}
                    {hashLines}
                    <line
                        x1="20"
                        y1="40"
                        x2="780"
                        y2="40"
                        style={{
                            stroke: "var(--canvasText)",
                            strokeWidth: "2",
                        }}
                    />
                    {storedPoints}
                    {labels}
                </svg>
            </div>
        </>
    );
};
