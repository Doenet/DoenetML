import { BasicComponent } from "../types";
import {
    TwoPointSegmentConfig,
    TwoPointSegmentProps,
    useTwoPointSegment,
} from "./_two-point-segment";

type LineSegmentProps = TwoPointSegmentProps & {
    /** Whether a drag may move one endpoint; true when a core does
     * not say. */
    endpointsDraggable?: boolean;
};

const LINE_SEGMENT: TwoPointSegmentConfig<LineSegmentProps> = {
    actionName: "moveLineSegment",
    coordsArgs: ["point1coords", "point2coords"],
    endpointsDraggable: ({ endpointsDraggable }) => [
        endpointsDraggable,
        endpointsDraggable,
    ],
};

/**
 * A line segment. Dragging the segment moves both endpoints; dragging an
 * endpoint moves that one, each only where the core's flags allow it.
 */
export const LineSegmentInGraph: BasicComponent<{
    props: LineSegmentProps;
}> = ({ node }) => {
    useTwoPointSegment(node, LINE_SEGMENT);
    return null;
};
