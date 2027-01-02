import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import { useGraphObjects } from "./jsxgraph/use-graph-objects";
import { look } from "./jsxgraph/look";
import type { StyleProps } from "./jsxgraph/style";
import {
    EvaluatedDefinition,
    FieldData,
    FieldDefinition,
    FieldSampling,
    fieldFunction,
    slopeFieldData,
    vectorFieldData,
} from "./jsxgraph/field";
import { asArray } from "./_view-values";

type FieldData_ = {
    props: StyleProps & {
        haveFunction: boolean;
        /** The field's function, one definition per output: a slope
         * field's one, a vector field's two. */
        fDefinitions: (FieldDefinition | EvaluatedDefinition)[];
        dx: number;
        dy: number;
        xoffset: number;
        yoffset: number;
        /** A mark's length in pixels. */
        markLength: number;
        maxMarks: number;
        /** A vector field's: every arrow the same length. */
        normalize?: boolean;
    };
};

/**
 * A slope field or a vector field (ADR 0092): marks on a lattice over the
 * part of the plane in view, drawn again as the graph pans or zooms. Its
 * function is evaluated here, from the formula the core sends, never the
 * worker.
 *
 * Sample code
 * -----------
 * ```
   <graph>
     <slopeField>y - x</slopeField>
     <vectorField>(-y, x)</vectorField>
   </graph>
   ```
 */
export const FieldInGraph: BasicComponent<FieldData_> = ({ node }) => {
    const board = React.useContext(GraphContext);
    const props = node.data.props;
    const { fDefinitions } = props;
    // Compiled again only when the function changes.
    const fns = React.useMemo(
        () =>
            asArray<
                typeof fDefinitions extends (infer T)[] | null | undefined
                    ? T
                    : never
            >(fDefinitions).map((d) => fieldFunction(d)),
        [JSON.stringify(fDefinitions)],
    );
    const vector = node.name === "vectorField";
    const latest = React.useRef({ props, fns });
    latest.current = { props, fns };

    const curveRef = React.useRef<JSG.Curve | null>(null);
    const draw = () => {
        const curve = curveRef.current;
        if (!curve) {
            return;
        }
        const data = fieldData(curve.board, latest.current, vector);
        curve.dataX = data.dataX;
        curve.dataY = data.dataY;
        // Not in JSXGraph's types: draws the new data arrays.
        (curve as unknown as { fullUpdate(): void }).fullUpdate();
    };

    const anchor = useGraphObjects(board, props, {
        ready: (p) => p.haveFunction && Array.isArray(p.fDefinitions),
        create: (board) => {
            const curve: JSG.Curve = board.create("curve", [[], []], {
                ...look.line(),
                strokeWidth: 1,
                fixed: true,
                highlight: false,
                withLabel: false,
            });
            curveRef.current = curve;
            return { objects: [curve] };
        },
        update: draw,
        // Its marks in its style (#2922).
        style: ({ objects }) => ({ stroke: objects }),
    });
    // Marks for the part of the plane in view, drawn again as it pans or
    // zooms.
    React.useEffect(() => {
        if (!board) {
            return;
        }
        const redraw = () => {
            draw();
            board.updateRenderer();
        };
        board.on("boundingbox", redraw);
        return () => {
            board.off("boundingbox", redraw);
            curveRef.current = null;
        };
    }, [board]);
    // Its anchor: the board draws the rest.
    return <span ref={anchor} />;
};

/** The marks for the board's current view. */
function fieldData(
    board: JSG.Board,
    {
        props,
        fns,
    }: {
        props: FieldData_["props"];
        fns: ((x: number, y: number) => number)[];
    },
    vector: boolean,
): FieldData {
    const [xMin, yMax, xMax, yMin] = board.getBoundingBox();
    const sampling: FieldSampling = {
        bounds: { xMin, xMax, yMin, yMax },
        grid: {
            dx: props.dx,
            dy: props.dy,
            xoffset: props.xoffset,
            yoffset: props.yoffset,
        },
        scale: { unitX: board.unitX, unitY: board.unitY },
        markLength: props.markLength,
        maxMarks: props.maxMarks,
    };
    if (vector) {
        const none = () => NaN;
        return vectorFieldData(
            fns[0] ?? none,
            fns[1] ?? none,
            Boolean(props.normalize),
            sampling,
        );
    }
    return slopeFieldData(fns[0] ?? (() => NaN), sampling);
}
