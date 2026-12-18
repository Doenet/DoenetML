import React from "react";
import type * as JSG from "jsxgraph";
import { useCoreAction } from "../../utils/use-core-action";
import { GraphContext } from "./graph";
import {
    finite,
    isPoints,
    refresh,
    setCoords,
    setFixed,
    setVisible,
    useGraphObjects,
    xy,
} from "./jsxgraph/use-graph-objects";
import { look } from "./jsxgraph/look";

/** The props every segment between two points has. */
export type TwoPointSegmentProps = {
    /** The segment's two endpoints, the first then the second. */
    numericalEndpoints: [[number, number], [number, number]];
    /** Whether a drag may move the whole segment (ADR 0070); true when a
     * core does not say. */
    draggable?: boolean;
};

/** How one kind of two-point segment differs from another. */
export type TwoPointSegmentConfig<P extends TwoPointSegmentProps> = {
    /** The action a drag sends. */
    actionName: string;
    /** The names of the args that carry the first and the second
     * endpoint's coordinates. */
    coordsArgs: [first: string, second: string];
    /** Whether a drag may move the first and the second endpoint on its
     * own; true when a core does not say. */
    endpointsDraggable: (
        props: P,
    ) => [first: boolean | undefined, second: boolean | undefined];
    /** Whether the endpoints are made fixed as the props they are made
     * with say (`update` sets it again on every render). */
    fixedAtCreation?: boolean;
    /** Whether the segment ends in an arrow at the second endpoint. */
    lastArrow?: boolean;
};

/**
 * A segment between two points. Dragging the segment moves both
 * endpoints; dragging an endpoint moves that one, each only where the
 * core's flags allow it.
 */
export function useTwoPointSegment<P extends TwoPointSegmentProps>(
    node: { name: string; data: { id: number; props: P } },
    config: TwoPointSegmentConfig<P>,
) {
    const board = React.useContext(GraphContext);
    const sendAction = useCoreAction(node);

    useGraphObjects(board, node.data.props, {
        ready: ({ numericalEndpoints }) => isPoints(numericalEndpoints, 2),
        create: (board, props, resync) => {
            const [firstDraggable, secondDraggable] =
                config.endpointsDraggable(props);
            const first: JSG.Point = board.create(
                "point",
                [0, 0],
                config.fixedAtCreation
                    ? { ...look.vertex(), fixed: !firstDraggable }
                    : look.vertex(),
            );
            const second: JSG.Point = board.create(
                "point",
                [1, 0],
                config.fixedAtCreation
                    ? { ...look.vertex(), fixed: !secondDraggable }
                    : look.vertex(),
            );
            const segment: JSG.Segment = board.create(
                "segment",
                [first, second],
                config.lastArrow
                    ? { ...look.line(), lastArrow: true }
                    : look.line(),
            );
            const [firstArg, secondArg] = config.coordsArgs;
            const move = (args: Record<string, [number, number]>) => {
                sendAction(config.actionName, args);
            };
            segment.on("drag", () =>
                move({ [firstArg]: xy(first), [secondArg]: xy(second) }),
            );
            first.on("drag", () => move({ [firstArg]: xy(first) }));
            second.on("drag", () => move({ [secondArg]: xy(second) }));
            const objects = [segment, first, second];
            for (const o of objects) {
                o.on("up", resync);
            }
            return { objects, segment, first, second };
        },
        update: ({ segment, first, second }, props) => {
            const {
                numericalEndpoints: [[x1, y1], [x2, y2]],
                draggable,
            } = props;
            const [firstDraggable, secondDraggable] =
                config.endpointsDraggable(props);
            setFixed(segment, draggable === false);
            setFixed(first, firstDraggable === false);
            setFixed(second, secondDraggable === false);
            const ok = finite(x1, y1, x2, y2);
            for (const o of [segment, first, second]) {
                setVisible(o, ok);
            }
            setCoords(first, x1, y1);
            setCoords(second, x2, y2);
            refresh(segment);
        },
    });
}
