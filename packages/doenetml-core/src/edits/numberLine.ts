/**
 * A number line's edits (`<subsetOfRealsInput>`), as whole values (ADR
 * 0120, Decision 4: "the renderer computes the edited subset"). A viewer
 * calls `numberLineEdit` with the line it draws and the edit a reader
 * made, and requests what it returns: the subset as math text
 * (`subsetValue`) and the points it shows that are no end of it
 * (`additionalPoints`). The core parses, validates and normalizes both.
 *
 * Each edit is the cells core's action of its name
 * (`subset_of_reals_input.rs`), itself the current core's
 * `SubsetOfRealsInput.js`: a point placed between `xMin` and `xMax`,
 * rounded to `dx`; a deleted point's intervals joined or shortened; a
 * point toggled out of the subset still shown. They live in the API
 * package, beside the core, so no viewer keeps the rules (the user's
 * "keep details within the API").
 */

/** What a number line holds: the subset's points, each in it or not
 * (the ends of its intervals and its isolated points), its intervals
 * (open, ends ascending, possibly infinite: an infinite end may come as
 * `null`, as JSON carries it), the points it shows that are no end of
 * the subset, and where a point may go. */
export type NumberLine = {
    points: { value: number; inSubset: boolean }[];
    intervals: [lo: number | null, hi: number | null][];
    additionalPoints: number[];
    dx: number;
    xMin: number;
    xMax: number;
};

/** A point the line shows: its value, whether it is in the subset, and
 * its place among the additional points when it is one. */
export type ShownPoint = {
    value: number;
    inSubset: boolean;
    additional?: number;
};

/** An interval the line shows, between two shown points (or an end of the
 * line), and whether it is in the subset. */
export type ShownInterval = { left: number; right: number; inSubset: boolean };

/** An edit a reader makes. Point and interval places count from 0 along
 * the shown line (`numberLineShown`). */
export type NumberLineEdit =
    | { kind: "addPoint"; value: number }
    | { kind: "deletePoint"; pointInd: number }
    | { kind: "movePoint"; pointInd: number; value: number }
    | { kind: "togglePoint"; pointInd: number }
    | { kind: "toggleInterval"; intervalInd: number }
    | { kind: "clear" }
    | { kind: "setToR" };

/** What to request after an edit: the subset as math text (blank for the
 * empty set) and the additional points. */
export type NumberLineValue = {
    subsetValue: string;
    additionalPoints: number[];
};

/** The points and intervals the line shows, in order: the subset's points
 * and its additional points, and the intervals between them. */
export function numberLineShown(line: NumberLine): {
    points: ShownPoint[];
    intervals: ShownInterval[];
} {
    const additional = [...line.additionalPoints].sort((a, b) => a - b);
    const intervals_ = intervalsOf(line);
    const points: ShownPoint[] = [];
    const intervals: ShownInterval[] = [];
    let intervalInd = 0;
    let addInd = 0;
    const nextAdd = (i: number) =>
        i < additional.length ? additional[i] : Infinity;
    let lastEnd = -Infinity;
    for (const { value, inSubset: inPoint } of [
        ...line.points,
        { value: Infinity, inSubset: false },
    ]) {
        const inSubset =
            intervalInd < intervals_.length &&
            intervals_[intervalInd][0] < value;
        while (nextAdd(addInd) < value) {
            const a = nextAdd(addInd);
            if (a !== lastEnd) {
                points.push({ value: a, inSubset, additional: addInd });
                intervals.push({ left: lastEnd, right: a, inSubset });
                lastEnd = a;
            }
            addInd++;
        }
        points.push({ value, inSubset: inPoint });
        intervals.push({ left: lastEnd, right: value, inSubset });
        lastEnd = value;
        if (inSubset) intervalInd++;
    }
    points.pop();
    return { points, intervals };
}

/** The line being edited: copies of what an edit changes. */
type Line = {
    points: [value: number, inSubset: boolean][];
    intervals: [number, number][];
    additional: number[];
    dx: number;
    xMin: number;
    xMax: number;
};

/** The intervals, an end that comes as `null` infinite. */
function intervalsOf(line: NumberLine): [number, number][] {
    return line.intervals.map(([lo, hi]) => [lo ?? -Infinity, hi ?? Infinity]);
}

function lineOf(line: NumberLine): Line {
    return {
        points: line.points.map((p) => [p.value, p.inSubset]),
        intervals: intervalsOf(line),
        additional: [...line.additionalPoints].sort((a, b) => a - b),
        dx: line.dx,
        xMin: line.xMin,
        xMax: line.xMax,
    };
}

/** `x` rounded to a multiple of `dx`, halves up, as `Math.round`. */
function round(line: Line, x: number): number {
    return Math.floor(x / line.dx + 0.5) * line.dx;
}

/** `x` held between `xMin` and `xMax`, whichever is greater, then rounded. */
function place(line: Line, x: number): number {
    const lo = Math.min(line.xMin, line.xMax);
    const hi = Math.max(line.xMin, line.xMax);
    return round(line, Math.max(lo, Math.min(hi, x)));
}

const pointAt = (line: Line, x: number) =>
    line.points.findIndex(([v]) => v === x);
const endingAt = (line: Line, x: number) =>
    line.intervals.findIndex(([, hi]) => hi === x);
const startingAt = (line: Line, x: number) =>
    line.intervals.findIndex(([lo]) => lo === x);

function removeAt<T>(xs: T[], i: number | undefined) {
    if (i !== undefined && i >= 0 && i < xs.length) xs.splice(i, 1);
}

/** A number as DoenetML math text, infinities as `∞`. */
function numberText(x: number): string {
    if (x === Infinity) return "∞";
    if (x === -Infinity) return "-∞";
    return String(Number(x.toPrecision(15)));
}

/** The value to request: the union of the open intervals and the points
 * in the subset, rounded to `dx` (the core merges them into its pieces),
 * and the additional points, rounded and sorted. */
function valueOf(line: Line): NumberLineValue {
    const parts = [
        ...line.intervals.map(
            ([lo, hi]) =>
                `(${numberText(round(line, lo))}, ${numberText(round(line, hi))})`,
        ),
        ...line.points
            .filter(([, inSubset]) => inSubset)
            .map(([x]) => `{${numberText(round(line, x))}}`),
    ];
    return {
        subsetValue: parts.join(" ∪ "),
        additionalPoints: line.additional
            .map((x) => round(line, x))
            .sort((a, b) => a - b),
    };
}

/** A whole number from 0, below `n`. */
function indexBelow(i: number, n: number): number | undefined {
    return Number.isInteger(i) && i >= 0 && i < n ? i : undefined;
}

/**
 * The line after `edit`, as the values to request; none when the edit
 * changes nothing (an index that names nothing, a point already there).
 */
export function numberLineEdit(
    current: NumberLine,
    edit: NumberLineEdit,
): NumberLineValue | null {
    const line = lineOf(current);
    const { points: shown, intervals: between } = numberLineShown(current);
    switch (edit.kind) {
        case "addPoint": {
            if (!Number.isFinite(edit.value)) return null;
            const x = place(line, edit.value);
            if (line.additional.includes(x) || pointAt(line, x) !== -1) {
                return null;
            }
            if (line.intervals.some(([lo, hi]) => lo < x && hi > x)) {
                line.additional.push(x);
            } else {
                line.points.push([x, true]);
            }
            return valueOf(line);
        }
        case "deletePoint": {
            const i = indexBelow(edit.pointInd, shown.length);
            if (i === undefined) return null;
            const point = shown[i];
            if (point.additional !== undefined) {
                removeAt(line.additional, point.additional);
                return valueOf(line);
            }
            const at = pointAt(line, point.value);
            const left = endingAt(line, point.value);
            const right = startingAt(line, point.value);
            if (left !== -1 && right !== -1) {
                line.intervals[left][1] = line.intervals[right][1];
                line.intervals.splice(right, 1);
                removeAt(line.points, at);
            } else if (left !== -1) {
                const lp = i > 0 ? shown[i - 1] : undefined;
                if (lp?.additional !== undefined) {
                    line.intervals[left][1] = lp.value;
                    removeAt(line.additional, lp.additional);
                    if (at !== -1) line.points[at] = [lp.value, lp.inSubset];
                } else {
                    line.intervals.splice(left, 1);
                    removeAt(line.points, at);
                    if (lp && !lp.inSubset && endingAt(line, lp.value) === -1) {
                        line.additional.push(lp.value);
                    }
                }
            } else if (right !== -1) {
                const rp = shown[i + 1];
                if (rp?.additional !== undefined) {
                    line.intervals[right][0] = rp.value;
                    removeAt(line.additional, rp.additional);
                    if (at !== -1) line.points[at] = [rp.value, rp.inSubset];
                } else {
                    line.intervals.splice(right, 1);
                    removeAt(line.points, at);
                    if (
                        rp &&
                        !rp.inSubset &&
                        startingAt(line, rp.value) === -1
                    ) {
                        line.additional.push(rp.value);
                    }
                }
            } else {
                removeAt(line.points, at);
            }
            return valueOf(line);
        }
        case "movePoint": {
            const i = indexBelow(edit.pointInd, shown.length);
            if (i === undefined || !Number.isFinite(edit.value)) return null;
            let x = place(line, edit.value);
            if (i > 0) x = Math.max(x, shown[i - 1].value + line.dx);
            if (i + 1 < shown.length) {
                x = Math.min(x, shown[i + 1].value - line.dx);
            }
            const point = shown[i];
            if (point.additional !== undefined) {
                if (point.additional < line.additional.length) {
                    line.additional[point.additional] = x;
                }
                return valueOf(line);
            }
            const at = pointAt(line, point.value);
            const left = endingAt(line, point.value);
            const right = startingAt(line, point.value);
            if (at !== -1) line.points[at][0] = x;
            if (left !== -1) line.intervals[left][1] = x;
            if (right !== -1) line.intervals[right][0] = x;
            return valueOf(line);
        }
        case "togglePoint": {
            const i = indexBelow(edit.pointInd, shown.length);
            if (i === undefined) return null;
            const point = shown[i];
            if (point.additional !== undefined) {
                removeAt(line.additional, point.additional);
                if (point.inSubset) {
                    const k = line.intervals.findIndex(
                        ([lo, hi]) => lo < point.value && hi > point.value,
                    );
                    if (k !== -1) {
                        const [lo, hi] = line.intervals[k];
                        line.intervals.splice(
                            k,
                            1,
                            [lo, point.value],
                            [point.value, hi],
                        );
                    }
                } else {
                    line.points.push([point.value, true]);
                }
                return valueOf(line);
            }
            const at = pointAt(line, point.value);
            const left = endingAt(line, point.value);
            const right = startingAt(line, point.value);
            if (left !== -1 && right !== -1) {
                line.intervals[left][1] = line.intervals[right][1];
                line.intervals.splice(right, 1);
                removeAt(line.points, at);
                line.additional.push(point.value);
            } else if (left !== -1 || right !== -1) {
                if (at !== -1) line.points[at] = [point.value, !point.inSubset];
            } else {
                removeAt(line.points, at);
                line.additional.push(point.value);
            }
            return valueOf(line);
        }
        case "toggleInterval":
            return toggleInterval(line, shown, between, edit.intervalInd);
        case "clear":
            line.points = [];
            line.intervals = [];
            line.additional = [];
            return valueOf(line);
        case "setToR":
            line.points = [];
            line.intervals = [[-Infinity, Infinity]];
            line.additional = [];
            return valueOf(line);
    }
}

/** `toggleInterval`: the shown interval taken into the subset or out of
 * it, its ends with it. */
function toggleInterval(
    line: Line,
    shown: ShownPoint[],
    between: ShownInterval[],
    intervalInd: number,
): NumberLineValue | null {
    const i = indexBelow(intervalInd, between.length);
    if (i === undefined) return null;
    const interval = between[i];
    const leftPoint = i > 0 ? shown[i - 1] : undefined;
    const rightPoint = shown[i];
    // A point beside a removed interval that is out of the subset and ends
    // nothing else is shown as an additional point.
    const freeLeft = () => {
        if (
            leftPoint &&
            !leftPoint.inSubset &&
            endingAt(line, leftPoint.value) === -1
        ) {
            removeAt(line.points, pointAt(line, leftPoint.value));
            line.additional.push(leftPoint.value);
        }
    };
    const freeRight = () => {
        if (
            rightPoint &&
            !rightPoint.inSubset &&
            startingAt(line, rightPoint.value) === -1
        ) {
            removeAt(line.points, pointAt(line, rightPoint.value));
            line.additional.push(rightPoint.value);
        }
    };
    // Additional points dropped, by their places before the edit, removed
    // from the last so the earlier places stand.
    const drop: (number | undefined)[] = [];
    if (interval.inSubset) {
        const k = line.intervals.findIndex(
            ([lo, hi]) => lo <= interval.left && hi >= interval.right,
        );
        if (k === -1) return null;
        const [lo, hi] = line.intervals[k];
        const atLo = interval.left === lo;
        const atHi = interval.right === hi;
        if (atLo && atHi) {
            line.intervals.splice(k, 1);
            freeLeft();
            freeRight();
        } else if (atLo) {
            line.intervals[k] = [interval.right, hi];
            freeLeft();
            if (rightPoint) {
                line.points.push([rightPoint.value, true]);
                drop.push(rightPoint.additional);
            }
        } else if (atHi) {
            line.intervals[k] = [lo, interval.left];
            freeRight();
            if (leftPoint) {
                line.points.push([leftPoint.value, true]);
                drop.push(leftPoint.additional);
            }
        } else {
            line.intervals.splice(
                k,
                1,
                [lo, interval.left],
                [interval.right, hi],
            );
            for (const p of [leftPoint, rightPoint]) {
                if (p) line.points.push([p.value, true]);
            }
            drop.push(rightPoint?.additional, leftPoint?.additional);
        }
    } else {
        const left = endingAt(line, interval.left);
        const right = startingAt(line, interval.right);
        const leftIn = leftPoint?.inSubset === true;
        const rightIn = rightPoint?.inSubset === true;
        if (left === -1 && right === -1) {
            line.intervals.push([interval.left, interval.right]);
            drop.push(rightPoint?.additional, leftPoint?.additional);
        } else if (left === -1) {
            if (rightIn) {
                line.intervals[right][0] = interval.left;
                line.additional.push(interval.right);
            } else {
                line.intervals.push([interval.left, interval.right]);
            }
            drop.push(leftPoint?.additional);
        } else if (right === -1) {
            if (leftIn) {
                line.intervals[left][1] = interval.right;
                line.additional.push(interval.left);
            } else {
                line.intervals.push([interval.left, interval.right]);
            }
            drop.push(rightPoint?.additional);
        } else if (leftIn && rightIn) {
            line.intervals[left] = [
                line.intervals[left][0],
                line.intervals[right][1],
            ];
            line.intervals.splice(right, 1);
            line.additional.push(interval.left, interval.right);
        } else if (leftIn) {
            line.intervals[left][1] = interval.right;
            line.additional.push(interval.left);
        } else if (rightIn) {
            line.intervals[right][0] = interval.left;
            line.additional.push(interval.right);
        } else {
            line.intervals.push([interval.left, interval.right]);
        }
    }
    const places = drop
        .filter((k): k is number => k !== undefined)
        .sort((a, b) => b - a);
    for (const k of places) removeAt(line.additional, k);
    line.intervals.sort((a, b) => a[0] - b[0]);
    return valueOf(line);
}
