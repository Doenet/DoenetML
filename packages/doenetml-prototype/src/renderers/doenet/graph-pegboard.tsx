import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext, LAYER_OFFSETS } from "./graph";

type PegboardData = {
    props: {
        dx: number;
        dy: number;
        xOffset: number;
        yOffset: number;
    };
};

/** The most pegs drawn: a spacing small against the graph would make a
 * board too slow to move; past this none are drawn. */
const MAX_PEGS = 10000;

/** Round half away from zero, as the current viewer's (mathjs) `round`:
 * -0.5 to -1, not 0. */
function round(v: number) {
    return Math.sign(v) * Math.round(Math.abs(v));
}

/**
 * The lattice indices of the pegs the board has room for,
 * `[minX, maxX, minY, maxY]`, as the current viewer finds them: each
 * edge's fractional index stepped one peg inward, then rounded, so the
 * outermost peg is at least half a spacing clear of the border. Null when
 * the spacing names no pegs (zero, or not a number).
 */
function pegRange(
    board: JSG.Board,
    { dx, dy, xOffset, yOffset }: PegboardData["props"],
): [number, number, number, number] | null {
    const [xMin, yMax, xMax, yMin] = board.getBoundingBox();
    const x1 = (xMin - xOffset) / dx;
    const x2 = (xMax - xOffset) / dx;
    const y1 = (yMin - yOffset) / dy;
    const y2 = (yMax - yOffset) / dy;
    const range: [number, number, number, number] = [
        round(Math.min(x1, x2) + 1),
        round(Math.max(x1, x2) - 1),
        round(Math.min(y1, y2) + 1),
        round(Math.max(y1, y2) - 1),
    ];
    return range.every(Number.isFinite) ? range : null;
}

/**
 * A pegboard: small gray dots at every `(xOffset + i dx, yOffset + j dy)`
 * the graph shows, laid again as the graph is panned or zoomed, as the
 * current viewer draws it. Nothing about it moves.
 */
export const PegboardInGraph: BasicComponent<PegboardData> = ({ node }) => {
    const board = React.useContext(GraphContext);
    const { dx, dy, xOffset, yOffset } = node.data.props;

    React.useEffect(() => {
        if (!board) {
            return;
        }
        const lattice = { dx, dy, xOffset, yOffset };
        let pegs: JSG.Point[] = [];
        let drawn: string | null = null;
        const remove = () => {
            for (const peg of pegs) {
                board.removeObject(peg);
            }
            pegs = [];
        };
        const lay = () => {
            const range = pegRange(board, lattice);
            const key = range ? range.join() : "";
            // A pan shorter than a spacing leaves the same pegs on screen.
            if (key === drawn) {
                return;
            }
            drawn = key;
            remove();
            if (!range) {
                return;
            }
            const [minX, maxX, minY, maxY] = range;
            const count = (maxX - minX + 1) * (maxY - minY + 1);
            if (count <= 0 || count > MAX_PEGS) {
                return;
            }
            for (let j = minY; j <= maxY; j++) {
                for (let i = minX; i <= maxX; i++) {
                    pegs.push(
                        board.create(
                            "point",
                            [i * dx + xOffset, j * dy + yOffset],
                            {
                                name: "",
                                withLabel: false,
                                fixed: true,
                                layer: LAYER_OFFSETS.base,
                                fillColor: "darkgray",
                                strokeColor: "darkgray",
                                size: 0.1,
                                face: "circle",
                                highlight: false,
                                showInfobox: false,
                            },
                        ),
                    );
                }
            }
            board.updateRenderer();
        };
        lay();
        board.on("boundingbox", lay);
        return () => {
            board.off("boundingbox", lay);
            remove();
            board.updateRenderer();
        };
    }, [board, dx, dy, xOffset, yOffset]);

    return null;
};
