import { BasicComponent } from "../types";
import {
    TwoPointSegmentConfig,
    TwoPointSegmentProps,
    useTwoPointSegment,
} from "./_two-point-segment";

/** A vector's endpoints are its tail, then its head. */
type VectorProps = TwoPointSegmentProps & {
    headDraggable: boolean;
    tailDraggable: boolean;
};

const VECTOR: TwoPointSegmentConfig<VectorProps> = {
    actionName: "moveVector",
    coordsArgs: ["tailcoords", "headcoords"],
    endpointsDraggable: ({ tailDraggable, headDraggable }) => [
        tailDraggable,
        headDraggable,
    ],
    fixedAtCreation: true,
    lastArrow: true,
};

/**
 * A vector: an arrow from its tail to its head. Dragging the arrow moves
 * both; dragging an end moves that one, when it may be dragged.
 */
export const VectorInGraph: BasicComponent<{ props: VectorProps }> = ({
    node,
}) => {
    useTwoPointSegment(node, VECTOR);
    return null;
};
