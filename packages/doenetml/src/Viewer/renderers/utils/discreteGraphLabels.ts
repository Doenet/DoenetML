type Pixel = [number, number];

// Tried in this order; earlier sides win ties, so labels sit above their
// vertex unless something is in the way.
const SIDES = [90, 45, 135, 0, 180, -45, -135, -90].map(
    (deg) => (deg * Math.PI) / 180,
);

function distanceToSegment([px, py]: Pixel, [ax, ay]: Pixel, [bx, by]: Pixel) {
    const dx = bx - ax;
    const dy = by - ay;
    const len2 = dx * dx + dy * dy;
    const t =
        len2 === 0
            ? 0
            : Math.max(
                  0,
                  Math.min(1, ((px - ax) * dx + (py - ay) * dy) / len2),
              );
    return Math.hypot(px - ax - t * dx, py - ay - t * dy);
}

/**
 * A label offset for each vertex, in JSXGraph's label offset units (pixels,
 * y up), from the label's center to its vertex's center. Each label goes on
 * the side of its vertex that overlaps least with the edges, the other
 * vertices, and the labels placed before it.
 *
 * `vertices` are screen pixels (y down); `edges` are pairs of vertex indices.
 * `lines` are other segments to keep clear of, such as the axes, and
 * `obstacles` are other things on the board, such as tick labels, each a
 * circle in pixels.
 *
 * ponytail: label sizes are estimated from character counts and each label
 * is a circle of that size; measure the rendered text if long labels clash.
 */
export function bestLabelOffsets({
    vertices,
    edges,
    labels,
    vertexRadius,
    lines = [],
    obstacles = [],
}: {
    vertices: Pixel[];
    edges: [number, number][];
    labels: string[];
    vertexRadius: number;
    lines?: [Pixel, Pixel][];
    obstacles?: { center: Pixel; radius: number }[];
}): Pixel[] {
    const segments = [
        ...edges
            .filter(([a, b]) => vertices[a] && vertices[b])
            .map(([a, b]) => [vertices[a], vertices[b]] as [Pixel, Pixel]),
        ...lines,
    ];
    // labels already placed are obstacles for the later ones
    const placed = [...obstacles];

    return vertices.map((v, i) => {
        const halfWidth = 3.5 * (labels[i] ?? "").length + 3;
        const halfHeight = 9;
        const radius = Math.max(halfWidth, halfHeight);
        let best: { cost: number; offset: Pixel; center: Pixel } | null = null;

        for (const [k, angle] of SIDES.entries()) {
            const c = Math.cos(angle);
            const s = Math.sin(angle);
            // far enough out that the label's box clears the dot
            const r =
                vertexRadius +
                4 +
                Math.abs(c) * halfWidth +
                Math.abs(s) * halfHeight;
            const center: Pixel = [v[0] + r * c, v[1] - r * s];
            let cost = 0.01 * k;
            for (const [a, b] of segments) {
                cost += Math.max(0, radius - distanceToSegment(center, a, b));
            }
            for (const [j, w] of vertices.entries()) {
                if (j !== i) {
                    cost += Math.max(
                        0,
                        radius +
                            vertexRadius -
                            Math.hypot(center[0] - w[0], center[1] - w[1]),
                    );
                }
            }
            for (const other of placed) {
                cost += Math.max(
                    0,
                    radius +
                        other.radius -
                        Math.hypot(
                            center[0] - other.center[0],
                            center[1] - other.center[1],
                        ),
                );
            }
            if (!best || cost < best.cost) {
                best = {
                    cost,
                    center,
                    offset: [Math.round(r * c), Math.round(r * s)],
                };
            }
        }
        placed.push({ center: best!.center, radius });
        return best!.offset;
    });
}

// Where along its edge a weight may sit, as a fraction from the edge's
// start; the middle wins ties.
const ALONG = [0.5, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8];

/**
 * Where along each weighted edge to put its weight, as a fraction from the
 * edge's start: the spot that overlaps least with the other edges, the
 * vertices, the `obstacles` (such as vertex labels and tick numbers), the
 * `lines` (such as the axes), and the weights placed before it.
 *
 * `weights` give each weight's edge (an index into `edges`) and its text.
 * Everything is in screen pixels.
 */
export function bestWeightSpots({
    vertices,
    edges,
    weights,
    vertexRadius,
    lines = [],
    obstacles = [],
}: {
    vertices: Pixel[];
    edges: [Pixel, Pixel][];
    weights: { edge: number; text: string }[];
    vertexRadius: number;
    lines?: [Pixel, Pixel][];
    obstacles?: { center: Pixel; radius: number }[];
}): number[] {
    const placed = [
        ...obstacles,
        ...vertices.map((center) => ({ center, radius: vertexRadius })),
    ];
    return weights.map(({ edge, text }) => {
        const [[ax, ay], [bx, by]] = edges[edge];
        const radius = Math.max(3.5 * text.length + 5, 9);
        const others = [...edges.filter((_, j) => j !== edge), ...lines];
        let best = { cost: Infinity, t: 0.5, center: [0, 0] as Pixel };
        for (const [k, t] of ALONG.entries()) {
            const center: Pixel = [ax + t * (bx - ax), ay + t * (by - ay)];
            let cost = 0.01 * k;
            for (const [a, b] of others) {
                cost += Math.max(0, radius - distanceToSegment(center, a, b));
            }
            for (const other of placed) {
                cost += Math.max(
                    0,
                    radius +
                        other.radius -
                        Math.hypot(
                            center[0] - other.center[0],
                            center[1] - other.center[1],
                        ),
                );
            }
            if (cost < best.cost) {
                best = { cost, t, center };
            }
        }
        placed.push({ center: best.center, radius });
        return best.t;
    });
}
