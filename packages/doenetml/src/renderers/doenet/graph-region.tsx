import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import {
    isPoints,
    refresh,
    useGraphObjects,
} from "./jsxgraph/use-graph-objects";
import { look, LINE_COLOR } from "./jsxgraph/look";
import type { GraphLabelProps } from "./jsxgraph/label";
import type { StyleProps } from "./jsxgraph/style";

type RegionData = {
    props: GraphLabelProps &
        StyleProps & {
            /** Its outline, closed: along one function, back along the other
             * (or the x-axis). Empty when it has no functions to be between. */
            numericalOutline: [number, number][];
        };
};

/**
 * A region between two functions' graphs, or between one and the x-axis
 * (`<regionBetweenCurves>`, `<regionBetweenCurveXAxis>`): its outline
 * shaded, as the current viewer draws it. It is not dragged.
 */
export const RegionInGraph: BasicComponent<RegionData> = ({ node, htmlId }) => {
    const board = React.useContext(GraphContext);

    const anchor = useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ numericalOutline }) => isPoints(numericalOutline),
        create: (board) => {
            const region: JSG.Curve = board.create("curve", [[], []], {
                ...look.line(),
                fillOpacity: 0.3,
                highlightFillOpacity: 0.3,
                highlight: false,
                fixed: true,
            });
            return { objects: [region], region };
        },
        update: ({ region }, { numericalOutline }) => {
            region.dataX = numericalOutline.map(([x]) => x);
            region.dataY = numericalOutline.map(([, y]) => y);
            refresh(region);
        },
        // Its outline and its shading in its style (#2922).
        style: ({ region }) => ({
            stroke: [region],
            fill: [region],
            filled: true,
        }),
        label: {
            of: (made) => made.region,
            kind: "outline",
            color: LINE_COLOR,
        },
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} ref={anchor} />;
};
