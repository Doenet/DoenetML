export type ParsonsBlock = {
    indent: number;
    distractor: boolean;
    /** Id of the enclosing `<anyOrder>`, or `null` if not in one. */
    group: number | null;
};

/**
 * Whether a student's arrangement solves a Parsons problem.
 *
 * `order` holds 1-based block indices (into `blocks`) from top to bottom of the
 * solution column; `indents` holds the student's indent for each entry.
 *
 * Correct means: exactly the non-distractor blocks, each once, in authored
 * order, where the blocks of each `<anyOrder>` group must be contiguous but may
 * appear in any order among themselves; indents must match when graded.
 */
export function isParsonsSolutionCorrect({
    blocks,
    order,
    indents,
    indentationGraded,
}: {
    blocks: ParsonsBlock[];
    order: number[];
    indents: number[];
    indentationGraded: boolean;
}): boolean {
    // Expected segments: each anyOrder group is one segment, other blocks are singletons.
    const segments: number[][] = [];
    blocks.forEach((block, i) => {
        if (block.distractor) {
            return;
        }
        const last = segments[segments.length - 1];
        const lastGroup = last ? blocks[last[0] - 1].group : null;
        if (block.group !== null && block.group === lastGroup) {
            last.push(i + 1);
        } else {
            segments.push([i + 1]);
        }
    });

    const numExpected = segments.reduce((n, s) => n + s.length, 0);
    // A problem with no solution blocks is an authoring error, not a problem
    // that an empty arrangement solves.
    if (
        numExpected === 0 ||
        order.length !== numExpected ||
        indents.length !== order.length
    ) {
        return false;
    }

    let pos = 0;
    for (const segment of segments) {
        const slice = order.slice(pos, pos + segment.length);
        if (!segment.every((ind) => slice.includes(ind))) {
            return false;
        }
        pos += segment.length;
    }

    return (
        !indentationGraded ||
        order.every((ind, i) => indents[i] === blocks[ind - 1].indent)
    );
}

/**
 * Partial credit, from 0 to 1, for a student's arrangement.
 *
 * Finds the longest run of solution blocks that are in the right order
 * relative to each other (they need not be next to each other). Each counts
 * one block, or half a block at the wrong indent when indentation is graded.
 * Each distractor in the solution takes off one block. The total is divided by
 * the number of blocks in a correct solution.
 *
 * It is 1 exactly when `isParsonsSolutionCorrect` is true.
 */
export function parsonsPartialCredit({
    blocks,
    order,
    indents,
    indentationGraded,
}: {
    blocks: ParsonsBlock[];
    order: number[];
    indents: number[];
    indentationGraded: boolean;
}): number {
    // The position of each solution block's segment: an anyOrder group is one
    // segment, so its blocks share a position and may come in any order.
    const segmentOf: (number | undefined)[] = [];
    let numSegments = 0;
    let numNeeded = 0;
    let lastGroup: number | null = null;
    blocks.forEach((block, i) => {
        if (block.distractor) {
            return;
        }
        if (block.group === null || block.group !== lastGroup) {
            numSegments++;
        }
        lastGroup = block.group;
        segmentOf[i + 1] = numSegments;
        numNeeded++;
    });
    if (numNeeded === 0) {
        return 0;
    }

    const seen = new Set<number>();
    const placed: { segment: number; score: number }[] = [];
    let numDistractors = 0;
    order.forEach((ind, i) => {
        const block = blocks[ind - 1];
        if (!block || seen.has(ind)) {
            return;
        }
        seen.add(ind);
        if (block.distractor) {
            numDistractors++;
            return;
        }
        const indentRight = !indentationGraded || indents[i] === block.indent;
        placed.push({ segment: segmentOf[ind]!, score: indentRight ? 1 : 0.5 });
    });

    // Heaviest run with segments in non-decreasing order.
    // ponytail: O(n²), fine for the handful of blocks in a Parsons problem.
    const best = placed.map((p) => p.score);
    placed.forEach((p, i) => {
        for (let j = 0; j < i; j++) {
            if (placed[j].segment <= p.segment) {
                best[i] = Math.max(best[i], best[j] + p.score);
            }
        }
    });
    const score = Math.max(0, ...best) - numDistractors;
    return Math.min(1, Math.max(0, score / numNeeded));
}
