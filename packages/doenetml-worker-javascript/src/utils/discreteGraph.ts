/**
 * Graph theory on a `<discreteGraph>`: `numVertices` vertices numbered from 1,
 * and edges as pairs of vertex numbers. Connectivity ignores direction.
 */
export type Edge = [number, number];

/** Whether two edges join the same vertices (in the same order if directed). */
export function sameEdge(e: Edge, f: Edge, directed: boolean) {
    return (
        (e[0] === f[0] && e[1] === f[1]) ||
        (!directed && e[0] === f[1] && e[1] === f[0])
    );
}

/** How many edge ends touch each vertex. */
export function degrees(numVertices: number, edges: Edge[]) {
    const result = Array<number>(numVertices).fill(0);
    for (const [a, b] of edges) {
        result[a - 1]++;
        result[b - 1]++;
    }
    return result;
}

/** How many edges leave (`end` 0) or enter (`end` 1) each vertex. */
export function directedDegrees(
    numVertices: number,
    edges: Edge[],
    end: 0 | 1,
) {
    const result = Array<number>(numVertices).fill(0);
    for (const edge of edges) {
        result[edge[end] - 1]++;
    }
    return result;
}

/** The number of connected pieces, ignoring edge direction. */
export function numComponents(numVertices: number, edges: Edge[]) {
    const parent = Array.from({ length: numVertices }, (_, i) => i);
    const find = (i: number): number =>
        parent[i] === i ? i : (parent[i] = find(parent[i]));
    let count = numVertices;
    for (const [a, b] of edges) {
        const [ra, rb] = [find(a - 1), find(b - 1)];
        if (ra !== rb) {
            parent[ra] = rb;
            count--;
        }
    }
    return count;
}

/** Connected, with exactly one fewer edge than vertices (so no cycles). */
export function isTree(numVertices: number, edges: Edge[]) {
    return (
        numVertices > 0 &&
        edges.length === numVertices - 1 &&
        numComponents(numVertices, edges) === 1
    );
}

/** Whether the vertices split into two sides with every edge between them. */
export function isBipartite(numVertices: number, edges: Edge[]) {
    const neighbors: number[][] = Array.from({ length: numVertices }, () => []);
    for (const [a, b] of edges) {
        neighbors[a - 1].push(b - 1);
        neighbors[b - 1].push(a - 1);
    }
    const side = Array<number>(numVertices).fill(-1);
    for (let start = 0; start < numVertices; start++) {
        if (side[start] !== -1) {
            continue;
        }
        side[start] = 0;
        const queue = [start];
        while (queue.length > 0) {
            const v = queue.shift()!;
            for (const w of neighbors[v]) {
                if (side[w] === -1) {
                    side[w] = 1 - side[v];
                    queue.push(w);
                } else if (side[w] === side[v]) {
                    return false;
                }
            }
        }
    }
    return true;
}

/**
 * `n` points evenly spaced on a circle, starting at the top and going
 * clockwise.
 */
export function circleLayout(
    n: number,
    center: [number, number],
    radius: number,
): [number, number][] {
    return Array.from({ length: n }, (_, i) => {
        const angle = Math.PI / 2 - (2 * Math.PI * i) / n;
        return [
            center[0] + radius * Math.cos(angle),
            center[1] + radius * Math.sin(angle),
        ];
    });
}

/**
 * The edges of an adjacency matrix, each [from, to, weight] with vertices
 * numbered from 1. An entry of 1 is an edge without a weight; any other
 * nonzero number is an edge with that weight. The diagonal is ignored. A
 * symmetric matrix gives each edge once, from its upper triangle.
 */
export function edgesFromMatrix(entries: number[][]) {
    const n = entries.length;
    const nonzero = (x: number) => Number.isFinite(x) && x !== 0;
    const symmetric = entries.every((row, i) =>
        row.every((x, j) => (entries[j]?.[i] ?? 0) === x),
    );
    const edges: [number, number, number | null][] = [];
    for (let i = 0; i < n; i++) {
        for (let j = symmetric ? i + 1 : 0; j < n; j++) {
            const x = entries[i][j];
            if (i !== j && nonzero(x)) {
                edges.push([i + 1, j + 1, x === 1 ? null : x]);
            }
        }
    }
    return { edges, symmetric };
}

/**
 * The edges after vertex `v` (numbered from 1) is removed: its edges go, and
 * later vertices move down a number.
 */
export function edgesWithoutVertex<T extends unknown[]>(
    edges: [number, number, ...T][],
    v: number,
) {
    return edges
        .filter(([a, b]) => a !== v && b !== v)
        .map(
            ([a, b, ...rest]) =>
                [a > v ? a - 1 : a, b > v ? b - 1 : b, ...rest] as [
                    number,
                    number,
                    ...T,
                ],
        );
}

/**
 * A label for a new vertex: the first letter A–Z not in use, then numbers.
 * No label if no vertex has one.
 */
export function nextLabel(labels: string[]) {
    if (labels.every((l) => !l)) {
        return "";
    }
    const used = new Set(labels);
    for (let i = 0; ; i++) {
        const label = i < 26 ? String.fromCharCode(65 + i) : String(i - 25);
        if (!used.has(label)) {
            return label;
        }
    }
}
