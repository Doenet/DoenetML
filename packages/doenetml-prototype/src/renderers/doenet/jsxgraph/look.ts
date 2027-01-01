import { LAYER_OFFSETS } from "../graph";

/**
 * The one look every graph element is drawn in. Doenet's styles
 * (`styleNumber`, palettes, `layer`) are not ported yet; see ADR 0020 in
 * `packages/cells-core`.
 *
 * Each is a function: JSXGraph writes into the attributes it is given (a
 * segment sets its straightness on them), so every element gets its own.
 */
export const LINE_COLOR = "var(--mainGreen)";
export const POINT_COLOR = "var(--mainPurple)";

function stroke(color: string) {
    return {
        strokeColor: color,
        strokeOpacity: 1,
        highlightStrokeColor: color,
        highlightStrokeOpacity: 0.5,
        strokeWidth: 2,
        highlightStrokeWidth: 2,
        dash: 0,
    };
}

export const look = {
    /** A line, a segment, a circle, a curve. */
    line: () => ({
        name: "",
        ...stroke(LINE_COLOR),
        layer: LAYER_OFFSETS.line,
        // Shaded only when filled (`setFilled`).
        fillColor: LINE_COLOR,
        highlightFillColor: LINE_COLOR,
        fillOpacity: 0,
        highlightFillOpacity: 0,
    }),

    /** A polygon: its sides as a line, its area tinted. */
    polygon: () => ({
        name: "",
        layer: LAYER_OFFSETS.line,
        // Clear inside unless it is filled (`setFilled`), as DoenetViewer's.
        fillColor: LINE_COLOR,
        fillOpacity: 0,
        highlightFillColor: LINE_COLOR,
        highlightFillOpacity: 0,
        // Its sides are not lit on hover, as DoenetViewer's.
        borders: { ...look.line(), highlight: false },
        vertices: { visible: false },
        // Dragged by its area only when filled.
        hasInnerPoints: false,
    }),

    /** An angle: its arc and the sector inside it, tinted, unlabeled. */
    angle: () => ({
        name: "",
        withLabel: false,
        ...stroke(LINE_COLOR),
        // As DoenetViewer's: JSXGraph's width, not lit on hover.
        strokeWidth: 1,
        highlightStrokeWidth: 1,
        highlight: false,
        layer: LAYER_OFFSETS.line,
        fillColor: LINE_COLOR,
        fillOpacity: 0.2,
        highlightFillColor: LINE_COLOR,
        highlightFillOpacity: 0.2,
        fixed: true,
    }),

    /** A polygon that is not closed (a polyline that is a shape): its
     * sides as a line, nothing filled, dragged by its sides. */
    openPolygon: () => ({
        ...look.polygon(),
        fillOpacity: 0,
        highlightFillOpacity: 0,
        hasInnerPoints: false,
    }),

    /** A point that defines a shape, drawn as a small handle. */
    vertex: () => ({
        name: "",
        withLabel: false,
        layer: LAYER_OFFSETS.vertex,
        size: 3,
        fillColor: LINE_COLOR,
        strokeColor: LINE_COLOR,
        highlightFillColor: LINE_COLOR,
        highlightStrokeColor: LINE_COLOR,
        showInfobox: false,
    }),

    /** A point a shape needs but does not show. */
    hiddenPoint: () => ({
        visible: false,
        withLabel: false,
        showInfobox: false,
    }),

    /** A point of its own. */
    point: () => ({
        name: "",
        withLabel: false,
        ...stroke(POINT_COLOR),
        // Above lines and their handles, as `DoenetViewer`'s.
        layer: LAYER_OFFSETS.point,
    }),

    /** How a point is filled when it is drawn hollow (an open endpoint, an
     * unstable equilibrium): with the board's background. */
    hollow: () => ({
        fillColor: "var(--canvas)",
        highlightFillColor: "var(--canvas)",
    }),
};
