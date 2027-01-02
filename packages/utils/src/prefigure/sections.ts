/**
 * The parts of a curve or a region that PreFigure can draw (#5673, #5678).
 *
 * PreFigure 0.7.6 samples a function's graph (`graph.py`), a curve of two
 * functions (`parametric_curve.py`) and a region (`area.py`) each in its own
 * way. A graph is broken from the first sample that is `nan` on. The other two
 * stop the whole diagram where a function raises, and a curve of two functions
 * is refined until its points are 5 pixels apart, which across a pole never
 * ends. So each is walked here as PreFigure walks it, and one PreFigure would
 * lose is cut into the parts where its functions have a value, and which it
 * can walk.
 */
import type { GraphBounds, GraphDimensions, Point } from "./types";

/** A function's value where PreFigure evaluates it: `null` where that raises,
 * `NaN` for a value that is no real number. */
export type SampledFunction = (t: number) => number | null;

export interface Section {
    min: number;
    max: number;
}

/** How many steps PreFigure takes along each of the three (its `N`). */
const STEPS = 100;
/** How finely a function is looked at for where it has a value. */
const SAMPLES = 1000;

function isDefined(value: number | null): value is number {
    return value !== null && Number.isFinite(value);
}

/**
 * Between `good`, where `isGood`, and `bad`, where it isn't: the last number
 * on the way that is good, the shortest written there is.
 */
function lastGood(
    isGood: (t: number) => boolean,
    good: number,
    bad: number,
    span: number,
): number {
    for (let i = 0; i < 60; i++) {
        const middle = (good + bad) / 2;
        if (middle === good || middle === bad) break;
        if (isGood(middle)) good = middle;
        else bad = middle;
    }
    const near = (t: number) => Math.abs(t - good) <= 1e-9 * span;
    for (const t of [0, ...[6, 9, 12].map((n) => +good.toPrecision(n))]) {
        if (near(t) && isGood(t)) return t;
    }
    return good;
}

/**
 * Where a function that is good at only a point less comes back at once: the
 * two parts stop this much of the whole short of the point. Nearer to it, a
 * value such as `(1 - cos(x))/x^2` is all rounding.
 */
const HOLE_MARGIN = 1e-5;

/** The parts of `[min, max]` where `isGood`. */
function goodSections(
    isGood: (t: number) => boolean,
    { min, max }: Section,
): Section[] {
    const span = max - min;
    const at = (i: number) =>
        i === SAMPLES ? max : min + (span * i) / SAMPLES;
    const sections: Section[] = [];
    let start: number | null = null;
    for (let i = 0; i <= SAMPLES; i++) {
        if (isGood(at(i))) {
            start ??= i === 0 ? min : lastGood(isGood, at(i), at(i - 1), span);
            if (i === SAMPLES) sections.push({ min: start, max });
        } else if (start !== null) {
            sections.push({
                min: start,
                max: lastGood(isGood, at(i - 1), at(i), span),
            });
            start = null;
        }
    }
    return clearOfHoles(sections, span);
}

function clearOfHoles(sections: Section[], span: number): Section[] {
    const margin = HOLE_MARGIN * span;
    return sections
        .map(({ min, max }, i) => ({
            min:
                i > 0 && min - sections[i - 1].max < margin
                    ? min + margin
                    : min,
            max:
                i + 1 < sections.length && sections[i + 1].min - max < margin
                    ? max - margin
                    : max,
        }))
        .filter(({ min, max }) => min < max);
}

/**
 * The parts of `domain` to draw a function's graph on, or null for all of it
 * as it is. PreFigure passes over a sample whose evaluation raises or that is
 * infinite, but one that is `nan` breaks the path from there on.
 */
export function graphSections(
    f: SampledFunction,
    domain: Section,
    depth = 0,
): Section[] | null {
    const span = domain.max - domain.min;
    if (!(span > 0) || !Number.isFinite(span)) return null;
    const step = span / STEPS;
    let isBroken = false;
    for (let i = 0; i <= STEPS && !isBroken; i++) {
        const y = f(i === STEPS ? domain.max : domain.min + i * step);
        isBroken = y !== null && Number.isNaN(y);
    }
    if (!isBroken || depth > 3) return null;
    return goodSections((x) => isDefined(f(x)), domain).flatMap(
        (section) => graphSections(f, section, depth + 1) ?? [section],
    );
}

/** `section`, its ends moved in by as little as lets PreFigure walk it, whose
 * added-up steps can go past them; null when none does. */
function walkable(
    canWalk: (section: Section) => boolean,
    section: Section,
): Section | null {
    if (canWalk(section)) return section;
    const { min, max } = section;
    const size = Math.max(Math.abs(min), Math.abs(max));
    for (let by = 1e-15; by < 1e-6; by *= 4) {
        const moved = { min: min + by * size, max: max - by * size };
        if (moved.min < moved.max && canWalk(moved)) return moved;
    }
    return null;
}

/**
 * The parts of `domain` to draw a region between two functions on, or null for
 * all of it as it is. PreFigure adds up its steps along the first function and
 * takes them off again along the second.
 */
export function regionSections(
    [first, second]: [SampledFunction, SampledFunction],
    domain: Section,
): Section[] | null {
    const canWalk = ({ min, max }: Section) => {
        const step = (max - min) / STEPS;
        let x = min;
        for (let i = 0; i <= STEPS; i++) {
            if (!isDefined(first(x))) return false;
            x += step;
        }
        for (let i = 0; i <= STEPS; i++) {
            x -= step;
            if (!isDefined(second(x))) return false;
        }
        return true;
    };
    if (canWalk(domain)) return null;
    return goodSections(
        (x) => isDefined(first(x)) && isDefined(second(x)),
        domain,
    ).flatMap((section) => walkable(canWalk, section) ?? []);
}

/** What the graph shows, to measure a curve's steps in pixels. */
interface View {
    bounds: GraphBounds;
    dimensions: GraphDimensions;
}

/** The distance apart PreFigure brings a curve's points to, in pixels. */
const SEPARATION = 5;
/** The most points PreFigure is given to work out for one curve: about as
 * many as a second or two of its time. */
const MAX_STEPS = 20_000;
/** How many times a step is halved before the curve is taken to jump. */
const MAX_HALVINGS = 40;

/**
 * The parts of `domain` to draw a curve of two functions on: null for all of
 * it as it is, and `isWhole` false where some that is in the graph can't be
 * drawn.
 */
export function parametricSections(
    [fx, fy]: [SampledFunction, SampledFunction],
    domain: Section,
    { bounds, dimensions }: View,
): { sections: Section[]; isWhole: boolean } | null {
    const [xMin, yMin, xMax, yMax] = bounds;
    const unit = [dimensions[0] / (xMax - xMin), dimensions[1] / (yMax - yMin)];
    if (
        !(domain.min < domain.max) ||
        !Number.isFinite(domain.max - domain.min) ||
        !unit.every(Number.isFinite)
    ) {
        return null;
    }
    // In pixels, from the graph's corner; null where it has no value.
    const at = (t: number): Point | null => {
        const [x, y] = [fx(t), fy(t)];
        return isDefined(x) && isDefined(y)
            ? [(x - xMin) * unit[0], (y - yMin) * unit[1]]
            : null;
    };
    const isNear = (p: Point, q: Point) =>
        Math.hypot(p[0] - q[0], p[1] - q[1]) < SEPARATION;

    const canWalk = ({ min, max }: Section) => {
        const step = (max - min) / STEPS;
        let left = MAX_STEPS;
        const takeStep = (t: number, dt: number, p: Point): boolean => {
            left -= 1;
            const q = at(t + dt);
            if (q === null || left < 0) return false;
            if (isNear(p, q)) return true;
            const half = dt / 2;
            if (!takeStep(t, half, p)) return false;
            const middle = at(t + half);
            return middle !== null && takeStep(t + half, half, middle);
        };
        let t = min;
        for (let i = 0; i < STEPS; i++) {
            const p = at(t);
            if (p === null || !takeStep(t, step, p)) return false;
            t += step;
        }
        return true;
    };
    if (canWalk(domain)) return null;

    // Where it is in the graph or within the graph's size of it: the rest,
    // which nobody sees, can be too long to draw.
    const [width, height] = dimensions;
    /** Which sides of that it is past, as bits; 0 for none. */
    const past = ([x, y]: Point) =>
        (x < -width ? 1 : x > 2 * width ? 2 : 0) +
        (y < -height ? 4 : y > 2 * height ? 8 : 0);
    const isIn = (p: Point | null): p is Point => p !== null && past(p) === 0;

    const found: { t: number; isIn: boolean }[] = [];
    let left = MAX_STEPS;
    const look = (
        t: number,
        p: Point | null,
        u: number,
        q: Point | null,
        halvings: number,
    ) => {
        left -= 1;
        if (left < 0) return;
        const isApart =
            isIn(p) && isIn(q)
                ? !isNear(p, q)
                : isIn(p) || isIn(q)
                  ? true
                  : // Neither is in: it may come in between them, surely so
                    // near a pole, where they are past opposite sides.
                    halvings < 3 ||
                    (p !== null && q !== null && (past(p) & past(q)) === 0);
        const middle = (t + u) / 2;
        if (isApart && halvings < MAX_HALVINGS && t < middle && middle < u) {
            const m = at(middle);
            look(t, p, middle, m, halvings + 1);
            look(middle, m, u, q, halvings + 1);
        } else {
            found.push({ t: u, isIn: isIn(q) });
        }
    };
    const span = domain.max - domain.min;
    let [t, p] = [domain.min, at(domain.min)];
    found.push({ t, isIn: isIn(p) });
    for (let i = 1; i <= STEPS; i++) {
        const u = i === STEPS ? domain.max : domain.min + (span * i) / STEPS;
        const q = at(u);
        look(t, p, u, q, 0);
        [t, p] = [u, q];
    }
    if (left < 0) return { sections: [], isWhole: false };

    const rough: Section[] = [];
    let start: number | null = null;
    const isInAt = (t: number) => isIn(at(t));
    for (const [i, { t, isIn: isHere }] of found.entries()) {
        if (isHere) {
            start ??= i === 0 ? t : lastGood(isInAt, t, found[i - 1].t, span);
            if (i === found.length - 1) rough.push({ min: start, max: t });
        } else if (start !== null) {
            rough.push({
                min: start,
                max: lastGood(isInAt, found[i - 1].t, t, span),
            });
            start = null;
        }
    }
    const sections = clearOfHoles(
        rough.filter(({ min, max }) => min < max),
        span,
    ).map((section) => walkable(canWalk, section));
    return {
        sections: sections.filter((s): s is Section => s !== null),
        isWhole: sections.every((s) => s !== null),
    };
}
