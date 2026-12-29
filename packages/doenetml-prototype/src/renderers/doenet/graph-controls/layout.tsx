import React from "react";
import GraphControlsRoot from "./GraphControlsRoot";
import { type GraphControlItem, normalizeGraphControlsMode } from "./model";
import { useAppDispatch } from "../../../state/hooks";
import { coreActions } from "../../../state/redux-slices/core";

/**
 * What a graph sends for its controls panel (#3345, #2985): the mode, where
 * the panel goes, and one entry per graphical descendant with controls, as
 * the JavaScript core's `graphicalDescendantsForControls`.
 */
export type GraphControlsProps = {
    addControls?: string;
    controlsPosition?: string;
    graphicalDescendantsForControls?: GraphControlItem[];
};

type ControlsPosition = "bottom" | "left" | "right" | "top";

// As `DoenetViewer`'s graph.
const MIN_GRAPH_WIDTH_FOR_SIDE_LAYOUT_PX = 280;
const SIDE_SLIDER_COLUMN_WIDTH_PX = 220;
const SIDE_LAYOUT_GAP_PX = 12;
const MIN_SIDE_LAYOUT_WIDTH_PX =
    MIN_GRAPH_WIDTH_FOR_SIDE_LAYOUT_PX +
    SIDE_SLIDER_COLUMN_WIDTH_PX +
    SIDE_LAYOUT_GAP_PX;

function normalizeControlsPosition(value: unknown): ControlsPosition {
    if (
        value === "bottom" ||
        value === "left" ||
        value === "right" ||
        value === "top"
    ) {
        return value;
    }
    return "left";
}

/** Whether a graph with `props` draws a controls panel. */
export function hasGraphControls(props: GraphControlsProps): boolean {
    return (
        normalizeGraphControlsMode(props.addControls) !== "none" &&
        Array.isArray(props.graphicalDescendantsForControls) &&
        props.graphicalDescendantsForControls.length > 0
    );
}

/** The width of `ref`'s element, followed as it changes; `null` until
 * measured (on a server). */
export function useAvailableWidth(
    ref: React.RefObject<HTMLElement | null>,
): number | null {
    const [width, setWidth] = React.useState<number | null>(null);
    React.useEffect(() => {
        const el = ref.current;
        if (!el) return;
        const update = () => setWidth(el.clientWidth);
        update();
        if (typeof ResizeObserver === "undefined") {
            window.addEventListener("resize", update);
            return () => window.removeEventListener("resize", update);
        }
        const observer = new ResizeObserver(update);
        observer.observe(el);
        return () => observer.disconnect();
    }, [ref]);
    return width;
}

/**
 * The graph `content` (its board and what is drawn in it) beside its
 * controls panel, laid out as `DoenetViewer`'s graph lays them out: the
 * panel on the side asked for, moved above or below the graph when there
 * is no room beside it. Just `content` when the graph has no controls.
 */
export function GraphWithControls({
    htmlId,
    props,
    availableWidth,
    children,
}: {
    htmlId: string;
    props: GraphControlsProps;
    availableWidth: number | null;
    children: React.ReactNode;
}) {
    const dispatch = useAppDispatch();
    const callAction = React.useCallback(
        async ({ action, args }: Record<string, any>) => {
            await dispatch(
                coreActions.dispatchAction({
                    component: "graph",
                    actionName: action.actionName,
                    componentIdx: action.componentIdx,
                    args: args ?? {},
                } as any),
            );
        },
        [dispatch],
    );

    if (!hasGraphControls(props)) {
        return <>{children}</>;
    }

    const requested = normalizeControlsPosition(props.controlsPosition);
    const canUseSideLayout =
        availableWidth === null || availableWidth >= MIN_SIDE_LAYOUT_WIDTH_PX;
    const position: ControlsPosition =
        requested === "left" && !canUseSideLayout
            ? "top"
            : requested === "right" && !canUseSideLayout
              ? "bottom"
              : requested;
    const side = position === "left" || position === "right";
    const controlsFirst = position === "top" || position === "left";

    const layoutStyle: React.CSSProperties = {
        display: "flex",
        flexDirection: side ? "row" : "column",
        alignItems: side ? "flex-start" : "stretch",
        gap: `${SIDE_LAYOUT_GAP_PX}px`,
        width: "100%",
        minWidth: 0,
    };
    const graphSectionStyle: React.CSSProperties = {
        order: controlsFirst ? 2 : 1,
        flex: side ? "1 1 auto" : undefined,
        width: side ? undefined : "100%",
        minWidth: side ? `${MIN_GRAPH_WIDTH_FOR_SIDE_LAYOUT_PX}px` : 0,
    };
    const controlsSectionStyle: React.CSSProperties = {
        order: controlsFirst ? 1 : 2,
        width: side ? `${SIDE_SLIDER_COLUMN_WIDTH_PX}px` : "100%",
        maxWidth: side ? `${SIDE_SLIDER_COLUMN_WIDTH_PX}px` : undefined,
        minWidth: 0,
    };

    return (
        <div style={layoutStyle}>
            <div style={graphSectionStyle}>{children}</div>
            <div style={controlsSectionStyle}>
                <GraphControlsRoot
                    id={`${htmlId}-controls`}
                    SVs={props as any}
                    callAction={callAction}
                />
            </div>
        </div>
    );
}
