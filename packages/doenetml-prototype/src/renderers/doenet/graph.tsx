import React from "react";
import { type DrawnLabel, syncAxisLabel } from "./jsxgraph/label";
import {
    type GraphDisplay,
    displayOf,
    noAxes,
    syncAxes,
} from "./jsxgraph/axes";
import {
    VscChevronDown,
    VscChevronLeft,
    VscChevronRight,
    VscChevronUp,
    VscScreenNormal,
    VscTarget,
    VscZoomIn,
    VscZoomOut,
} from "react-icons/vsc";
import * as JSG from "jsxgraph";
import { JSXGraph } from "jsxgraph";
import { BasicComponent } from "../types";
import "./graph.css";
import { Toolbar, ToolbarItem } from "@ariakit/react";
import { Element } from "../element";
import { Action, GraphPropsInText } from "@doenet/doenetml-worker";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { arrayEq } from "../../utils/array";
import { useT } from "../../i18n";

(window as any).JSG = JSG;

export const GraphContext = React.createContext<JSG.Board | null>(null);

/**
 * Where a graph's HTML controls go: the inputs placed in it, drawn over the
 * board's corner until a core sends where each is anchored. Null on the
 * server and before the graph mounts, when they are not drawn.
 */
export const GraphControlsContext = React.createContext<HTMLElement | null>(
    null,
);

/**
 * Which layer each type of element is to be drawn on. These layers determine what shows up on top of what.
 *
 *  NOTE: there can be at most 10 different layer offsets,
 *  given that the DoenetML layer is multiplied by 10 and added to these offsets
 */
export const LAYER_OFFSETS = {
    base: 0,
    image: 1,
    line: 2,
    vertex: 3,
    controlPoint: 4,
    point: 5,
    text: 6,
};

type GraphData = {
    props: GraphPropsInText & GraphDisplay & GraphLayout & AxisLabels;
};

/** Its axes' labels (#3344): their text, `""` for none, whether it holds
 * LaTeX, and where each sits; the current core's names. */
type AxisLabels = {
    xLabel?: string;
    xLabelHasLatex?: boolean;
    xLabelPosition?: string;
    yLabel?: string;
    yLabelHasLatex?: boolean;
    yLabelPosition?: string;
    yLabelAlignment?: string;
};

/** How a graph is laid out and what it lets a student do (#3345), as the
 * graph sends it; a graph sent without them is laid out as before. */
type GraphLayout = {
    /** Its width: pixels when `isAbsolute`, else a percent of the line. */
    width?: { size: number; isAbsolute: boolean };
    /** Width over height. */
    aspectRatio?: number;
    /** `left`, `center` or `right`, when it is a block. */
    horizontalAlign?: string;
    /** `block`, or `inline` in the line of text. */
    displayMode?: string;
    showBorder?: boolean;
    showNavigation?: boolean;
    /** A pan or a zoom is refused. */
    fixAxes?: boolean;
};

/** The style of a graph's box: its width, its ratio and its border. */
export function graphBoxStyle(props: GraphLayout): React.CSSProperties {
    const style: React.CSSProperties = {};
    const width = props.width;
    if (width && Number.isFinite(width.size) && width.size > 0) {
        style.width = width.isAbsolute ? `${width.size}px` : `${width.size}%`;
    }
    if (
        props.aspectRatio !== undefined &&
        Number.isFinite(props.aspectRatio) &&
        props.aspectRatio > 0
    ) {
        style.aspectRatio = String(props.aspectRatio);
    }
    if (props.showBorder === false) {
        style.borderStyle = "none";
    }
    return style;
}

/** The class of the box around a graph: in the line of text, or a block
 * aligned left, center or right. */
export function graphPlacementClass(props: GraphLayout): string {
    if (props.displayMode === "inline") {
        return "graph-placement graph-inline";
    }
    const align = ["left", "center", "right"].includes(
        props.horizontalAlign ?? "",
    )
        ? props.horizontalAlign
        : "center";
    return `graph-placement graph-block graph-${align}`;
}
type BoundingBox = [x1: number, y1: number, x2: number, y2: number];

export const Graph: BasicComponent<GraphData> = ({ node, htmlId }) => {
    const boardId = "jsxgraph-board-" + node.data.id;
    const boardRef = React.useRef<HTMLDivElement>(null);
    const [board, setBoard] = React.useState<JSG.Board | null>(null);
    const previousBoundingBox = React.useRef<BoundingBox | null>(null);
    const [controls, setControls] = React.useState<HTMLDivElement | null>(null);

    const dispatch = useAppDispatch();
    const fixAxes = Boolean(node.data.props.fixAxes);

    React.useLayoutEffect(() => {
        if (!boardRef.current) {
            return;
        }

        const boundingBox: BoundingBox = [
            node.data.props.xMin,
            node.data.props.yMax,
            node.data.props.xMax,
            node.data.props.yMin,
        ];
        previousBoundingBox.current = boundingBox;

        const board = JSXGraph.initBoard(boardRef.current, {
            axis: false,
            grid: false,
            showNavigation: false,
            showCopyright: false,
            boundingBox: boundingBox,
            // A graph whose axes are fixed is neither panned nor zoomed.
            pan: { enabled: !fixAxes, needShift: false },
            zoom: { wheel: !fixAxes, needShift: true },
            // Sometimes needed to keep the board from continually expanding
            resize: { enabled: false, throttle: 100 },
            renderer: "svg",
        });
        board.options.text.display = "internal";

        board.on("boundingbox", () => {
            const newBoundingBox = board.getBoundingBox();
            const [xMin, yMax, xMax, yMin] = newBoundingBox;

            // look for a change in bounding box that isn't due to round-off error
            const xScale = Math.abs(xMax - xMin);
            const yScale = Math.abs(yMax - yMin);
            const diffs = newBoundingBox.map((v, i) =>
                Math.abs(v - (previousBoundingBox.current?.[i] ?? 0)),
            );
            const eps = 1e-12;
            if (
                diffs[0] / xScale > eps ||
                diffs[1] / yScale > eps ||
                diffs[2] / xScale > eps ||
                diffs[3] / yScale > eps
            ) {
                previousBoundingBox.current = newBoundingBox;

                const action: Action = {
                    component: "graph",
                    actionName: "changeBoundingBox",
                    componentIdx: node.data.id,
                    args: { xMin, xMax, yMin, yMax },
                };
                dispatch(coreActions.dispatchAction(action));
            }
        });

        setBoard(board);

        return () => {
            board.off("boundingbox");
        };
    }, [boardRef]);

    const boundingBox: BoundingBox = [
        node.data.props.xMin,
        node.data.props.yMax,
        node.data.props.xMax,
        node.data.props.yMin,
    ];

    if (
        board &&
        (!previousBoundingBox.current ||
            !arrayEq(boundingBox, previousBoundingBox.current))
    ) {
        board.setBoundingBox(boundingBox);
        // seem to need to call fullUpdate to get the ticks correct
        board.fullUpdate();

        previousBoundingBox.current = boundingBox;
    }

    const props = node.data.props;

    // Its axes and grid (#3345): each axis made, remade or removed as what
    // it shows changes, and a grid of its own spacings.
    const drawnAxes = React.useRef(noAxes());
    const display = displayOf(props);
    const displayKey = JSON.stringify(display);
    // Its axes' labels, drawn on the axes as they are now, and drawn
    // again on an axis made anew.
    const xDrawn = React.useRef<DrawnLabel & { on?: unknown }>({ key: null });
    const yDrawn = React.useRef<DrawnLabel & { on?: unknown }>({ key: null });
    const labelsKey = JSON.stringify([
        props.xLabel,
        props.xLabelHasLatex,
        props.xLabelPosition,
        props.yLabel,
        props.yLabelHasLatex,
        props.yLabelPosition,
        props.yLabelAlignment,
    ]);
    React.useEffect(() => {
        if (!board) return;
        syncAxes(board, drawnAxes.current, display);
        const { x, y } = drawnAxes.current;
        for (const [axis, drawn, label] of [
            [
                x,
                xDrawn.current,
                {
                    text: props.xLabel ?? "",
                    hasLatex: Boolean(props.xLabelHasLatex),
                    position: props.xLabelPosition,
                },
            ],
            [
                y,
                yDrawn.current,
                {
                    text: props.yLabel ?? "",
                    hasLatex: Boolean(props.yLabelHasLatex),
                    position: props.yLabelPosition,
                    alignment: props.yLabelAlignment,
                },
            ],
        ] as const) {
            if (drawn.on !== axis) {
                drawn.on = axis;
                drawn.key = null;
            }
            if (axis) {
                syncAxisLabel(axis, drawn, axis === x ? "x" : "y", label);
            }
        }
        board.fullUpdate();
    }, [board, displayKey, labelsKey]);

    // Whether a pan or a zoom is refused, as it changes.
    React.useEffect(() => {
        if (!board) return;
        const attr = (board as any).attr;
        if (attr?.pan) attr.pan.enabled = !fixAxes;
        if (attr?.zoom) attr.zoom.wheel = !fixAxes;
    }, [board, fixAxes]);

    const elementChildrenIds = React.useMemo(
        () =>
            node.children
                .filter((n) => typeof n === "object" && "id" in n)
                .map((n) => (n as any).id) as number[],
        [node.children],
    );

    // Navigation buttons, unless they are turned off or the axes are fixed.
    const showNavigation = (props.showNavigation ?? true) && !fixAxes;

    return (
        <div className={graphPlacementClass(props)}>
            <div
                className="graph-container"
                id={htmlId}
                style={graphBoxStyle(props)}
            >
                <div
                    className="jsxgraph-container"
                    id={boardId}
                    ref={boardRef}
                ></div>
                <div className="graph-controls" ref={setControls}></div>
                <GraphContext.Provider value={board}>
                    <GraphControlsContext.Provider value={controls}>
                        {elementChildrenIds.map((id) => (
                            <Element key={id} id={id} constraint="graph" />
                        ))}
                    </GraphControlsContext.Provider>
                </GraphContext.Provider>
                {showNavigation && <NavButtons board={board} />}
            </div>
        </div>
    );
};

function NavButtons({ board }: { board: JSG.Board | null }) {
    const t = useT();
    if (!board) {
        return null;
    }
    return (
        <div className="jsxgraph-nav-buttons">
            <Toolbar className="toolbar grouped-buttons">
                <ToolbarItem
                    className="button"
                    title={t("graph-zoom-out", undefined, "Zoom Out")}
                    onClick={() => {
                        board.zoomOut();
                    }}
                >
                    <VscZoomOut />
                </ToolbarItem>
                <ToolbarItem
                    className="button"
                    title={t("graph-reset-zoom", undefined, "Reset Zoom")}
                    onClick={() => {
                        board.zoom100();
                    }}
                >
                    <VscScreenNormal />
                </ToolbarItem>
                <ToolbarItem
                    className="button"
                    title={t("graph-zoom-in", undefined, "Zoom In")}
                    onClick={() => {
                        board.zoomIn();
                    }}
                >
                    <VscZoomIn />
                </ToolbarItem>
            </Toolbar>
            <Toolbar className="toolbar pan-buttons">
                <ToolbarItem
                    className="button west"
                    title={t("graph-pan-left", undefined, "Pan Left")}
                    onClick={() => {
                        board.clickLeftArrow();
                    }}
                >
                    <VscChevronLeft />
                </ToolbarItem>
                <ToolbarItem
                    className="button east"
                    title={t("graph-pan-right", undefined, "Pan Right")}
                    onClick={() => {
                        board.clickRightArrow();
                    }}
                >
                    <VscChevronRight />
                </ToolbarItem>
                <ToolbarItem
                    className="button north"
                    title={t("graph-pan-down", undefined, "Pan Down")}
                    onClick={() => {
                        board.clickDownArrow();
                    }}
                >
                    <VscChevronUp />
                </ToolbarItem>
                <ToolbarItem
                    className="button south"
                    title={t("graph-pan-up", undefined, "Pan Up")}
                    onClick={() => {
                        board.clickUpArrow();
                    }}
                >
                    <VscChevronDown />
                </ToolbarItem>
                <ToolbarItem
                    className="button center"
                    title={t("graph-center", undefined, "Center")}
                    onClick={() => {
                        const [xMin, yMax, xMax, yMin] = board.getBoundingBox();
                        const width = xMax - xMin;
                        const height = yMax - yMin;

                        board.setBoundingBox([
                            -width / 2,
                            height / 2,
                            width / 2,
                            -height / 2,
                        ]);
                    }}
                >
                    <VscTarget />
                </ToolbarItem>
            </Toolbar>
        </div>
    );
}
