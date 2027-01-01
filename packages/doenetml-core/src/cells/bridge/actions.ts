/**
 * Renderer actions, resolved for the cells core (ADR 0020): each one the
 * prototype's component renderers send becomes requests, a point group, or a
 * core action (`submit`, `trigger`, or one by name). The core never sees a
 * renderer action.
 */
import {
    CONTROL_DIRECTIONS,
    cobwebVertexCells,
    parsonsAuthoredPlace,
    vertexCells,
} from "./items";
import { CellsTable } from "./table";
import { readProperty } from "./properties";

export type Effect =
    | { kind: "none" }
    | { kind: "request"; pairs: [cell: number, value: number][] }
    /** Points moved together (ADR 0006): `[xCell, x, yCell, y]` flattened
     * into pairs, as `Core.request_points` takes them. */
    | { kind: "points"; pairs: [cell: number, value: number][] }
    | { kind: "submit"; answer: number }
    | { kind: "trigger"; component: number }
    /** A core action by name (ADR 0040), such as a click a button waits
     * on (ADR 0042). */
    | { kind: "act"; component: number; action: string; args?: number[] };

/** The expression a math input makes of the LaTeX its editor holds
 * (#3359): parsed by the core with the input's options, and the blank
 * when it does not parse, as the current core makes it. One code path
 * for a keystroke here and for the core API's math given as LaTeX
 * (#3597). */
export function parseTypedLatex(
    core: { parse_math_latex_for(input: number, latex: string): number },
    c: number,
    latex: string,
): number {
    try {
        return core.parse_math_latex_for(c, latex);
    } catch {
        return core.parse_math_latex_for(c, "");
    }
}

/** The number what is typed into math input `c` bound to a number is: the
 * LaTeX its editor holds, read with the input's options (`\\frac{3}{4}` is
 * 0.75), as the core reads a math's text as a number (CORE-REQUESTS row
 * 173, VALUES-2.8); NaN for what is no real number, blank included. */
export function numberTyped(
    core: {
        parse_math_latex_for(input: number, latex: string): number;
        handle_text(h: number): string;
        number_of_text(text: string): number;
    },
    c: number,
    typed: string,
): number {
    if (typed.trim() === "") return NaN;
    let handle = NaN;
    try {
        handle = core.parse_math_latex_for(c, typed);
    } catch {
        // LaTeX that does not parse is no number.
    }
    return Number.isNaN(handle)
        ? core.number_of_text(typed)
        : core.number_of_text(core.handle_text(handle));
}

type Resolver = (
    table: CellsTable,
    component: number,
    args: Record<string, any>,
) => Effect;

/** The cell of a prop the action writes; a renderer action naming a prop its
 * component does not have is a bridge bug. */
function cellOf(table: CellsTable, c: number, prop: string): number {
    const cell = table.cell(c, prop);
    if (cell === undefined) {
        throw Error(
            `the cells bridge: <${table.componentType(c)}> has no prop ${prop}`,
        );
    }
    return cell;
}

type Point = [x: number, y: number];

/** The cells of the points an action moves, `[xCell, yCell]` each, with the
 * coordinates it moves them to: one point alone is a request, several are a
 * point group (ADR 0006). */
function movePoints(moves: [Point, Point][]): Effect {
    const pairs = moves.flatMap(
        ([[cx, cy], [x, y]]) =>
            [
                [cx, x],
                [cy, y],
            ] as [number, number][],
    );
    return { kind: moves.length > 1 ? "points" : "request", pairs };
}

/** The vertices `pointCoords` names (`{index: [x, y]}`), as moves of
 * `vertexCells[index]`. */
function vertexMoves(
    vertexCells: Point[],
    pointCoords: Record<string, Point>,
): [Point, Point][] {
    return Object.entries(pointCoords).flatMap(([i, at]) =>
        vertexCells[Number(i)] ? [[vertexCells[Number(i)], at]] : [],
    ) as [Point, Point][];
}

/** The cells of `c`'s vertices, `[xCell, yCell]` each: its list's, or
 * the points of the repeat it is over (ADR 0075). */
function listPoints(table: CellsTable, c: number): Point[] {
    return vertexCells(table, c);
}

/** Both of a two-point shape's points, `[xProp, yProp, coords]` each, as one
 * point group: one the action does not move is asked for where it is. */
function moveBoth(
    table: CellsTable,
    c: number,
    ...ends: [x: string, y: string, at: Point | undefined][]
): Effect {
    const moves = ends.map(([xp, yp, at]): [Point, Point] => {
        const cells: Point = [cellOf(table, c, xp), cellOf(table, c, yp)];
        return [cells, at ?? [table.value(cells[0]), table.value(cells[1])]];
    });
    return movePoints(moves);
}

/** A point's drag, which its `draggable` may forbid (ADR 0070): then it
 * changes nothing, as the current core's movePoint. */
const movePoint: Resolver = (t, c, { x, y }) =>
    allows(t, c, "draggable")
        ? {
              kind: "points",
              pairs: [
                  [cellOf(t, c, "x"), x],
                  [cellOf(t, c, "y"), y],
              ],
          }
        : { kind: "none" };

/** The cells of a curve's named sequence `name`, one per through point
 * (ADR 0091), or its through points' (`throughPoints`, two each). */
function curveCells(table: CellsTable, c: number, name: string): number[] {
    return Array.from(table.core.prop_cells(c, name));
}

/** A curve's through point dragged, as the current core's
 * moveThroughPoint (`throughPointInd` its 0-based index, `throughPoint`
 * where to). */
const moveThroughPoint: Resolver = (
    t,
    c,
    { throughPointInd, throughPoint },
) => {
    const cells = curveCells(t, c, "throughPoints");
    const k = Number(throughPointInd);
    const at: Point | undefined =
        2 * k + 1 < cells.length ? [cells[2 * k], cells[2 * k + 1]] : undefined;
    return at && throughPoint
        ? movePoints([[at, [throughPoint[0], throughPoint[1]]]])
        : { kind: "none" };
};

/** A curve's control vector dragged, as the current core's
 * moveControlVector (`controlVectorInds` its through point and side, 0
 * toward the previous point and 1 toward the next, `controlVector` where
 * to): the core writes what gives it, as the point's direction says, and
 * drops a drag of a side the spline gives (ADR 0091). */
const moveControlVector: Resolver = (
    t,
    c,
    { controlVectorInds, controlVector },
) => {
    const [k, side] = (controlVectorInds ?? []).map(Number);
    // Each side a list of points, x then y (ADR 0091).
    const cells = curveCells(
        t,
        c,
        side === 0 ? "previousControls" : "nextControls",
    );
    const [x, y] = [cells[2 * k], cells[2 * k + 1]];
    return x !== undefined && y !== undefined && controlVector
        ? movePoints([
              [
                  [x, y],
                  [controlVector[0], controlVector[1]],
              ],
          ])
        : { kind: "none" };
};

/** A through point's control direction changed, as the current core's
 * changeVectorControlDirection (`throughPointInd`, `direction` by name):
 * state the core keeps, unless the curve has no `<bezierControls>`. */
const changeVectorControlDirection: Resolver = (
    t,
    c,
    { throughPointInd, direction },
) => {
    const cell = curveCells(t, c, "vectorControlDirections")[
        Number(throughPointInd)
    ];
    const code = CONTROL_DIRECTIONS.indexOf(String(direction).toLowerCase());
    return cell !== undefined && code >= 0
        ? { kind: "request", pairs: [[cell, code]] }
        : { kind: "none" };
};

/** A whole-line drag, as the current core's moveLine: a line given by a
 * direction moves by its first point only. */
const moveLine: Resolver = draggable((t, c, { point1coords, point2coords }) => {
    const p1: Point = [cellOf(t, c, "x1"), cellOf(t, c, "y1")];
    const p2: Point = [cellOf(t, c, "x2"), cellOf(t, c, "y2")];
    const direction = t.value(cellOf(t, c, "basedOnDirection")) === 1;
    return movePoints(
        direction
            ? [[p1, point1coords]]
            : [
                  [p1, point1coords],
                  [p2, point2coords],
              ],
    );
});

/** A click that flips the 0/1 prop `prop` while the element is `switchable`,
 * written or by a reference (ATTRIBUTES-1.2), as the current core's
 * switchPoint and switchLine. */
function switchFlag(prop: string): Resolver {
    return (t, c) => {
        const switchable = t.attrThrough(c, "switchable");
        if (switchable === null || switchable.trim().toLowerCase() === "false")
            return { kind: "none" };
        const cell = cellOf(t, c, prop);
        return {
            kind: "request",
            pairs: [[cell, t.value(cell) === 1 ? 0 : 1]],
        };
    };
}

/** Whether `c`'s 0/1 prop `prop` lets a drag move it (ADR 0070): the core
 * computes the flag and holds nothing by it; a type without the prop is
 * draggable. */
function allows(t: CellsTable, c: number, prop: string): boolean {
    const cell = t.cell(c, prop);
    return cell === undefined || t.value(cell) !== 0;
}

/** Whether `c` has a prop `prop` and it is neither 0 nor missing. */
function isTrue(t: CellsTable, c: number, prop: string): boolean {
    const cell = t.cell(c, prop);
    return cell !== undefined && t.value(cell) > 0;
}

/** A drag of a shape with one flag (a line's, a ray's, a circle's, a
 * curve's `draggable`, ADR 0070): nothing while the flag is false. */
function draggable(resolver: Resolver): Resolver {
    return (t, c, args) =>
        allows(t, c, "draggable") ? resolver(t, c, args) : { kind: "none" };
}

/** A shape's drag, gated as the current core's move actions gate it: one
 * part dragged (a vertex) needs `parts` (`verticesDraggable`), more than
 * one (the whole shape) `draggable`; a drag the flag forbids changes
 * nothing. `count` is how many parts the drag moves. */
function gated(
    parts: string,
    count: (args: Record<string, any>) => number,
    resolver: Resolver,
): Resolver {
    return (t, c, args) =>
        allows(t, c, count(args) === 1 ? parts : "draggable")
            ? resolver(t, c, args)
            : { kind: "none" };
}

/** A shape's reflection: the core's own action (polygon.reflect,
 * polyline.reflect), which mirrors the vertices across the vertical line
 * through their mean, through a rigid shape's inputs too, and refuses
 * while `allowReflection` is false. Each vertex asked for here would run
 * a rigid shape's drag instead, which fits a rigid motion, and a mirror
 * is none. */
function reflect(action: "reflectPolygon" | "reflectPolyline"): Resolver {
    return (_t, c) => ({ kind: "act", component: c, action });
}

/** A polygon's drag: as many parts as `pointCoords` names. */
function polygonDrag(resolver: Resolver): Resolver {
    return gated(
        "verticesDraggable",
        ({ pointCoords }) => Object.keys(pointCoords ?? {}).length,
        resolver,
    );
}

/** What follows other components and does not move, as in the current
 * core (a best-fit line): a drag changes nothing. */
const fixed: Resolver = () => ({ kind: "none" });

/** An action the core has nothing to do for yet. */
const nothing: Resolver = () => ({ kind: "none" });

/** A video's core action `action`, its arguments the renderer's named
 * `names`, in that order; one missing or not a number is NaN, which the
 * core reads as not known. */
function videoAction(action: string, names: string[]): Resolver {
    return (_t, c, args) => ({
        kind: "act",
        component: c,
        action,
        args: names.map((n) => {
            const v = args?.[n];
            return typeof v === "number" ? v : NaN;
        }),
    });
}

/** Keyed by component type, then action name. */
/** A division a reader opens and closes (ADR 0084): its own open state,
 * which shows while it is collapsible. */
const DIVISION: Record<string, Resolver> = {
    revealSection: (t, c) => ({
        kind: "request",
        pairs: [[cellOf(t, c, "openState"), 1]],
    }),
    closeSection: (t, c) => ({
        kind: "request",
        pairs: [[cellOf(t, c, "openState"), 0]],
    }),
};

/** Whether math input `c` is bound to a number: its expression holds a
 * number, and what is typed is requested on its value as a number. One
 * bound to a math that is constant, a formula with nothing to change it,
 * is not: its expression holds a math, and its edit is typed as any math
 * input's (#3627). The core API asks it too. */
export function boundToNumber(t: CellsTable, c: number): boolean {
    return t.core.cell_holds(cellOf(t, c, "expr")) !== "math";
}

/**
 * A box of a matrix or a fraction input, drawn as a math input, so typed
 * into as one: LaTeX typed (`updateRawValue`) is the box's edit, which the
 * core keeps apart from its value (#5820), and Enter (`updateValue` with no
 * text) enters it. Text written into it (`updateValue` with `text`) is
 * entered as a math input's.
 */
const MATH_BOX: Record<"updateRawValue" | "updateValue", Resolver> = {
    updateRawValue: (t, c, args) =>
        RENDERER_ACTIONS.mathInput.updateRawValue(t, c, args),
    updateValue: (t, c, args) => {
        if (args.text !== undefined) {
            return RENDERER_ACTIONS.mathInput.updateValue(t, c, args);
        }
        t._typedLatex.delete(c);
        t.core.view_type_latex(c, undefined, NaN, NaN);
        return { kind: "act", component: c, action: "updateValue" };
    },
};

export const RENDERER_ACTIONS: Record<string, Record<string, Resolver>> = {
    // A click or a focus changes nothing of a point: the core's action of
    // that name, which a button may wait on (ADR 0042). The prototype's
    // point renderer does not send them yet.
    point: {
        move: movePoint,
        ...coreActs(["pointClicked", "pointFocused"]),
    },
    graph: {
        changeBoundingBox: (t, c, { xMin, xMax, yMin, yMax }) => ({
            kind: "request",
            pairs: [
                [cellOf(t, c, "xmin"), xMin],
                [cellOf(t, c, "xmax"), xMax],
                [cellOf(t, c, "ymin"), yMin],
                [cellOf(t, c, "ymax"), yMax],
            ],
        }),
    },
    // The edit being typed, as a typed text (ADR 0121), and its entry
    // (Enter, or leaving the input): the core keeps the edit apart from
    // the value until it is entered (#3277).
    textInput: {
        updateImmediateValue: (t, c, { text }) => ({
            kind: "act",
            component: c,
            action: "updateImmediateValue",
            args: [t.core.typed_text(String(text))],
        }),
        updateValue: (_t, c) => ({
            kind: "act",
            component: c,
            action: "updateValue",
        }),
    },
    // What a reader typed into a spreadsheet's grid: Handsontable's
    // changes, `[row, column, before, after]` each, from 0, as the current
    // core's `onChange` takes them; a cleared cell is the empty text. The
    // core writes each place's text (ADR 0134).
    spreadsheet: {
        onChange: (t, c, { changes }) => {
            if (!Array.isArray(changes)) return { kind: "none" };
            const args: number[] = [];
            for (const change of changes) {
                if (!Array.isArray(change)) continue;
                const [row, col, , value] = change;
                if (typeof row !== "number" || typeof col !== "number") {
                    continue;
                }
                const text =
                    value === null || value === undefined ? "" : String(value);
                args.push(row, col, t.core.typed_text(text));
            }
            return args.length
                ? { kind: "act", component: c, action: "onChange", args }
                : { kind: "none" };
        },
    },
    booleanInput: {
        updateBoolean: (t, c, { boolean }) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "value"), boolean ? 1 : 0]],
        }),
    },
    choiceInput: {
        // The core's action sets the choice, or each choice's flag of an
        // input that selects several (ADR 0077, amended), refuses a
        // disabled choice, and marks it changed. The choice it has, chosen
        // again, is no change and fires nothing (#3726).
        updateSelectedIndices: (t, c, { selectedIndices }) => {
            const places = (selectedIndices as unknown[]).map(Number);
            return chosenAgain(t, c, places)
                ? { kind: "none" }
                : {
                      kind: "act",
                      component: c,
                      action: "updateSelectedIndices",
                      args: places,
                  };
        },
    },
    line: { moveLine },
    // A whole-segment drag sends both endpoints; an endpoint's drag, one.
    lineSegment: {
        moveLineSegment: gated(
            "endpointsDraggable",
            ({ point1coords, point2coords }) =>
                Number(!!point1coords) + Number(!!point2coords),
            (t, c, { point1coords, point2coords }) => {
                // Placed by a midpoint, slope or length, an end dragged
                // alone holds the other where it is, as the current core's
                // moveLineSegment does.
                if (t.value(cellOf(t, c, "basedOnSlopeOrMidpoint")) === 1) {
                    return moveBoth(
                        t,
                        c,
                        ["x1", "y1", point1coords],
                        ["x2", "y2", point2coords],
                    );
                }
                const moves: [Point, Point][] = [];
                if (point1coords) {
                    moves.push([
                        [cellOf(t, c, "x1"), cellOf(t, c, "y1")],
                        point1coords,
                    ]);
                }
                if (point2coords) {
                    moves.push([
                        [cellOf(t, c, "x2"), cellOf(t, c, "y2")],
                        point2coords,
                    ]);
                }
                return movePoints(moves);
            },
        ),
    },
    // The center; the inverse carries the through points along.
    circle: {
        moveCircle: draggable((t, c, { center }) =>
            movePoints([[[cellOf(t, c, "cx"), cellOf(t, c, "cy")], center]]),
        ),
    },
    polygon: {
        movePolygon: polygonDrag((t, c, { pointCoords }) =>
            movePoints(vertexMoves(listPoints(t, c), pointCoords)),
        ),
        reflectPolygon: reflect("reflectPolygon"),
    },
    // A polygon that is not closed (ADR 0075).
    polyline: {
        movePolyline: polygonDrag((t, c, { pointCoords }) =>
            movePoints(vertexMoves(listPoints(t, c), pointCoords)),
        ),
        reflectPolyline: reflect("reflectPolyline"),
    },
    // A ray's and a vector's drag asks for both points, the one not dragged
    // where it is, as the current core's moveRay and moveVector keep it.
    ray: {
        moveRay: draggable((t, c, { endpointcoords, throughcoords }) =>
            moveBoth(
                t,
                c,
                ["endpointX", "endpointY", endpointcoords],
                ["throughX", "throughY", throughcoords],
            ),
        ),
    },
    // What a drag may move (ADR 0070): both ends need `draggable`, one
    // its own flag, as the current core's moveVector.
    vector: {
        moveVector: (t, c, args) => {
            const { tailcoords, headcoords } = args;
            const flag =
                tailcoords && headcoords
                    ? "draggable"
                    : headcoords
                      ? "headDraggable"
                      : "tailDraggable";
            return allows(t, c, flag)
                ? moveBoth(
                      t,
                      c,
                      ["tailX", "tailY", tailcoords],
                      ["headX", "headY", headcoords],
                  )
                : { kind: "none" };
        },
    },
    // A rectangle's corner drag holds the opposite corner, as the current
    // core's movePolygon does; a whole drag moves every vertex.
    rectangle: {
        movePolygon: polygonDrag((t, c, { pointCoords }) => {
            const vertices = listPoints(t, c);
            const moves = vertexMoves(vertices, pointCoords);
            const dragged = Object.keys(pointCoords).map(Number);
            if (dragged.length === 1 && vertices.length === 4) {
                const [cx, cy] = vertices[(dragged[0] + 2) % 4];
                moves.push([
                    [cx, cy],
                    [t.value(cx), t.value(cy)],
                ]);
            }
            return movePoints(moves);
        }),
    },
    // A vertex drag turns and scales it about its center (the core's
    // inverse). Its vertices are its iterations' points (ADR 0091), each
    // inverted alone, so a drag of several asks for what the current
    // core's movePolygon sets from them: the center, the mean of every
    // vertex (one not dragged where it is), and the first vertex dragged.
    regularPolygon: {
        movePolygon: polygonDrag((t, c, { pointCoords }) => {
            const vertices = listPoints(t, c);
            const moves = vertexMoves(vertices, pointCoords);
            if (moves.length <= 1) {
                return movePoints(moves);
            }
            let [sx, sy] = [0, 0];
            vertices.forEach(([xc, yc], i) => {
                const at = (pointCoords as Record<string, Point>)[i];
                sx += at ? at[0] : t.value(xc);
                sy += at ? at[1] : t.value(yc);
            });
            const n = vertices.length;
            return movePoints([
                [
                    [cellOf(t, c, "cx"), cellOf(t, c, "cy")],
                    [sx / n, sy / n],
                ],
                moves[0],
            ]);
        }),
    },
    // A vertex drag moves that vertex; a whole drag moves all three, as a
    // polygon's.
    triangle: {
        movePolygon: polygonDrag((t, c, { pointCoords }) =>
            movePoints(vertexMoves(listPoints(t, c), pointCoords)),
        ),
        reflectPolygon: reflect("reflectPolygon"),
    },
    // The core snaps and clamps (ADR 0003): a slider of values written in
    // it takes the value on what it is moved to, which its value is the
    // nearest item to, or the text it is (`write_prop`, slider.items).
    slider: {
        changeValue: (t, c, { value }) => {
            const cell = cellOf(t, c, t.core.write_prop(c, "value"));
            // A slider of texts takes a text.
            const written =
                t.core.cell_holds(cell) === "text"
                    ? t.core.typed_text(String(value))
                    : Number(value);
            return { kind: "request", pairs: [[cell, written]] };
        },
    },
    numberInput: {
        updateValue: (t, c, { value }) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "value"), value ?? NaN]],
        }),
    },
    // Typed text is parsed in the core and the expression requested, on
    // the input's own expression or, bound, on the one it is bound to (an
    // entry of a math list, a symbolic math, a subset). A mathInput bound
    // to a number stays numeric: its expression is a constant, and the
    // number is requested on its value.
    mathInput: {
        // A keystroke in MathQuill (#3359): the LaTeX as typed, parsed by
        // the core with the input's options, is the input's edit (#3277).
        // LaTeX that does not parse is the blank, as on the current core.
        updateRawValue: (t, c, { rawRendererValue }) => {
            const latex = String(rawRendererValue ?? "");
            const base = t.value(cellOf(t, c, "expr"));
            const handle = parseTypedLatex(t.core, c, latex);
            t._typedLatex.set(c, { latex, handle, base });
            // The core's view shows it too (ADR 0120, step 5), and the
            // core saves it with the edit, so a reload shows the field as
            // typed (CORE-REQUESTS row 92).
            t.core.view_type_latex(c, latex, handle, base);
            return {
                kind: "act",
                component: c,
                action: "updateImmediateValue",
                args: [handle, t.core.typed_text(latex)],
            };
        },
        updateValue: (t, c, { text }) => {
            // No text (a renderer's Enter or blur): a math input's edit
            // typed is entered, as a textInput's is (#3277), as a number by
            // one bound to a number (#3460); a box (a matrix input's, a
            // fraction input's) enters its own (`MATH_BOX`).
            if (text === undefined) {
                if (t.componentType(c) !== "mathInput") return { kind: "none" };
                t._typedLatex.delete(c);
                // The box keeps what was typed once it is entered
                // (mathInput.box, #3630), its numbers rounded, as the
                // core saved it with the edit (CORE-REQUESTS row 92):
                // the view stops drawing it as being typed.
                t.core.view_type_latex(c, undefined, NaN, NaN);
                return { kind: "act", component: c, action: "updateValue" };
            }
            const blank = String(text).trim() === "";
            const expr = cellOf(t, c, "expr");
            if (boundToNumber(t, c)) {
                const n = blank ? NaN : numberTyped(t.core, c, String(text));
                if (!blank && Number.isNaN(n)) return { kind: "none" };
                return { kind: "request", pairs: [[cellOf(t, c, "value"), n]] };
            }
            let handle = NaN;
            if (!blank) {
                try {
                    handle = t.core.parse_math_for(c, String(text));
                } catch {
                    // Text that does not parse changes nothing; the renderer
                    // keeps what was typed.
                    return { kind: "none" };
                }
            }
            return { kind: "request", pairs: [[expr, handle]] };
        },
    },
    hint: {
        toggle: (t, c, { open }) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "open"), open ? 1 : 0]],
        }),
        // The current core's renderer's names for opening and closing it.
        revealHint: (t, c) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "open"), 1]],
        }),
        closeHint: (t, c) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "open"), 0]],
        }),
    },
    answer: {
        // A reader's press (`ifChanged`) submits nothing while the answer is
        // as it was submitted, when there is no button to press
        // (answer.resubmit). Asked here, where actions come in order, not
        // of what the page last drew: an entry still on its way is
        // submitted, not lost. Without it, a host's, it always submits.
        submitAnswer: (t, c, { ifChanged }) =>
            ifChanged &&
            isTrue(t, c, "justSubmitted") &&
            isTrue(t, c, "numSubmissions")
                ? { kind: "none" }
                : { kind: "submit", answer: c },
    },
    solution: {
        revealSolution: (t, c) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "open"), 1]],
        }),
        closeSolution: (t, c) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "open"), 0]],
        }),
    },
    // A video's player reports what it does (the current core's
    // `Video.js`): the core keeps its state, time, duration and the
    // segments watched (CORE-REQUESTS row 66), each the core action of
    // that name with its arguments in the core's order. The worker also
    // records the events the current core records for them
    // (`actionEvent`, `./events.ts`).
    video: {
        recordVideoReady: videoAction("recordVideoReady", ["duration"]),
        recordVideoStarted: videoAction("recordVideoStarted", [
            "beginTime",
            "duration",
        ]),
        recordVideoWatched: videoAction("recordVideoWatched", [
            "beginTime",
            "endTime",
            "duration",
        ]),
        recordVideoPaused: videoAction("recordVideoPaused", [
            "endTime",
            "duration",
        ]),
        recordVideoSkipped: videoAction("recordVideoSkipped", [
            "beginTime",
            "endTime",
            "duration",
        ]),
        recordVideoCompleted: videoAction("recordVideoCompleted", ["duration"]),
        recordVideoSourceChanged: videoAction("recordVideoSourceChanged", []),
        setTime: videoAction("setTime", ["time"]),
        playVideo: videoAction("playVideo", []),
        pauseVideo: videoAction("pauseVideo", []),
    },
    triggerSet: {
        triggerActions: (_t, c) => ({ kind: "trigger", component: c }),
    },
    // A division a reader opens and closes (ADR 0084).
    section: DIVISION,
    aside: DIVISION,
    proof: DIVISION,
    // Derived geometry: what the renderers of the shapes they are drawn as
    // send. An equilibrium point or line and an endpoint move as a point
    // or a line does, and switch their flag on the current core's switch
    // actions, which the prototype's renderers do not send yet.
    bestFitLine: { moveLine: fixed },
    equilibriumPoint: { move: movePoint, switchPoint: switchFlag("stable") },
    endpoint: { move: movePoint, switchPoint: switchFlag("open") },
    equilibriumLine: { moveLine, switchLine: switchFlag("stable") },
    // A button calling another component's action: the core's `trigger`.
    callAction: {
        callAction: (_t, c) => ({ kind: "trigger", component: c }),
    },
    // A button setting another component's value, alone: the same press.
    updateValue: {
        updateValue: (_t, c) => ({ kind: "trigger", component: c }),
    },
    // A curve's through point dragged (ADR 0049), as the current core's
    // moveThroughPoint; an equilibrium curve switches its flag too.
    // Its Bézier controls dragged and their directions changed (ADR 0091).
    // Neither while its `draggable` is false (ADR 0070).
    curve: {
        moveThroughPoint: draggable(moveThroughPoint),
        moveControlVector: draggable(moveControlVector),
        changeVectorControlDirection,
    },
    equilibriumCurve: {
        moveThroughPoint: draggable(moveThroughPoint),
        moveControlVector: draggable(moveControlVector),
        changeVectorControlDirection,
        switchCurve: switchFlag("stable"),
    },
    // A fraction input's box (ADR 0045): typed into as a math input.
    // Its boxes are drawn as math inputs, so they take what a math input's
    // field sends: LaTeX as typed, entered on Enter (`MATH_BOX`).
    _fractionInputComponent: {
        updateRawValue: (t, c, args) => MATH_BOX.updateRawValue(t, c, args),
        updateValue: (t, c, args) => MATH_BOX.updateValue(t, c, args),
    },
    // A matrix input's size controls (ADR 0045), as the current core's
    // actions: a request on its size, which rebuilds the grid; and its
    // boxes, typed into as math inputs.
    matrixInput: {
        updateNumRows: (t, c, { numRows }) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "numRows"), Number(numRows)]],
        }),
        updateNumColumns: (t, c, { numColumns }) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "numColumns"), Number(numColumns)]],
        }),
    },
    // A matrix input's box: text written into it, as a math input's
    // (`updateValue` with `text`); or LaTeX typed into it, its edit until
    // Enter (`updateValue` with none), which enters it (`MATH_BOX`).
    _matrixComponentInput: {
        updateRawValue: (t, c, args) => MATH_BOX.updateRawValue(t, c, args),
        updateValue: (t, c, args) => MATH_BOX.updateValue(t, c, args),
    },
    // A click on or a focus of a text, a number, a math, a label or an image: the
    // core's action of that name, which a button may wait on (ADR 0092).
    text: coreActs(["textClicked", "textFocused"]),
    number: coreActs(["numberClicked", "numberFocused"]),
    math: coreActs(["mathClicked", "mathFocused"]),
    label: coreActs(["labelClicked", "labelFocused"]),
    image: coreActs(["imageClicked", "imageFocused"]),
    // markup-text group
    // A solution named "Answer", revealed and closed as a solution is.
    givenAnswer: {
        revealSolution: (t, c) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "open"), 1]],
        }),
        closeSolution: (t, c) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "open"), 0]],
        }),
    },
    // chemistry group
    // An orbital diagram input's actions are the core's: a row's label
    // passed as a typed text (ADR 0121), a selection as its index.
    orbitalDiagramInput: {
        ...coreActs([
            "addRow",
            "removeRow",
            "addBox",
            "removeBox",
            "addUpArrow",
            "addDownArrow",
            "removeArrow",
        ]),
        updateRowText: (t, c, { newValue }) => ({
            kind: "act",
            component: c,
            action: "updateRowText",
            args: [t.core.typed_text(String(newValue ?? ""))],
        }),
        selectRow: (_t, c, { index }) => ({
            kind: "act",
            component: c,
            action: "selectRow",
            args: [Number(index)],
        }),
        selectBox: (_t, c, { index }) => ({
            kind: "act",
            component: c,
            action: "selectBox",
            args: [Number(index)],
        }),
    },
    // inputs viewer group
    // A number line's actions are the core's, which write the subset as an
    // expression (ADR 0118): a point by its place among the points shown
    // (`pointInd`) and where it goes (`value`), an interval by its place
    // among those shown (`intervalInd`).
    subsetOfRealsInput: {
        ...coreActs(["clear", "setToR"]),
        addPoint: (_t, c, { value }) => ({
            kind: "act",
            component: c,
            action: "addPoint",
            args: [Number(value)],
        }),
        deletePoint: (_t, c, { pointInd }) => ({
            kind: "act",
            component: c,
            action: "deletePoint",
            args: [Number(pointInd)],
        }),
        movePoint: (_t, c, { pointInd, value }) => ({
            kind: "act",
            component: c,
            action: "movePoint",
            args: [Number(pointInd), Number(value)],
        }),
        togglePoint: (_t, c, { pointInd }) => ({
            kind: "act",
            component: c,
            action: "togglePoint",
            args: [Number(pointInd)],
        }),
        toggleInterval: (_t, c, { intervalInd }) => ({
            kind: "act",
            component: c,
            action: "toggleInterval",
            args: [Number(intervalInd)],
        }),
    },
    // A code editor's edit in progress, passed as a typed text (ADR 0121),
    // and its commit (ADR 0118).
    codeEditor: {
        updateImmediateValue: (t, c, { text }) => ({
            kind: "act",
            component: c,
            action: "updateImmediateValue",
            args: [t.core.typed_text(String(text ?? ""))],
        }),
        updateValue: (_t, c) => ({
            kind: "act",
            component: c,
            action: "updateValue",
        }),
    },
    // pretzel viewer group
    // A pretzel's button: the core's `submitAnswer`, which takes the
    // credit its problems' responses earn.
    pretzel: {
        submitAnswer: (_t, c) => ({
            kind: "act",
            component: c,
            action: "submitAnswer",
        }),
    },
    // A pretzel problem's box, typed into as a text input: every
    // keystroke is the value.
    _pretzelResponse: {
        updateImmediateValue: (t, c, { text }) => ({
            kind: "request",
            pairs: [[cellOf(t, c, "value"), t.core.typed_text(String(text))]],
        }),
        updateValue: () => ({ kind: "none" }),
    },
    // parsons viewer group
    // A student's arrangement of the solution column, as the current
    // core's `updateArrangement` takes it: the core's action of that name,
    // its rows then as many indents. Rows and indents of different lengths
    // are no arrangement, and change nothing, as there.
    parsons: {
        // The renderer names a block by its place as shown, which the
        // contract sends in place of where it was written (#3307); the
        // core's arrangement names it by the latter.
        updateArrangement: (t, c, { order, indents }) => {
            if (
                !Array.isArray(order) ||
                !Array.isArray(indents) ||
                order.length !== indents.length
            ) {
                return { kind: "none" };
            }
            const authored = parsonsAuthoredPlace(t, c);
            return {
                kind: "act",
                component: c,
                action: "updateArrangement",
                args: [
                    ...order.map((p) => authored(Number(p))),
                    ...indents.map(Number),
                ],
            };
        },
    },
    // A match set or cleared, and Check Work (#3349). The renderer names a
    // premise and a response by their places shown; the core's `setMatch`
    // by their places written, which the matching's `premiseOrder` and
    // `responseOrder` give for each place shown, so no renderer learns the
    // order written.
    matching: {
        setMatch: (t, c, { premiseSlot, responseSlot, matched }) => {
            const premise = writtenPlace(
                matchingOrders(t, c).premises,
                premiseSlot,
            );
            const response = writtenPlace(
                matchingOrders(t, c).responses,
                responseSlot,
            );
            if (premise === undefined || response === undefined) {
                return { kind: "none" };
            }
            return {
                kind: "act",
                component: c,
                action: "setMatch",
                args: [premise, response, matched === false ? 0 : 1],
            };
        },
        clearMatches: (_t, c) => ({
            kind: "act",
            component: c,
            action: "clearMatches",
        }),
        submitAnswer: (_t, c) => ({
            kind: "act",
            component: c,
            action: "submitAnswer",
        }),
    },
    // A card sort's cards put in piles (CORE-REQUESTS row 101): a card
    // named by its place shown, as a matching's premise, read back
    // through `premiseOrder`; a pile by its number, or "new" (0 to the
    // core's `setMatch`).
    cardSort: {
        setMatch: (t, c, { premiseSlot, pile, matched }) => {
            const card = writtenPlace(
                matchingOrders(t, c).premises,
                premiseSlot,
            );
            if (card === undefined) {
                return { kind: "none" };
            }
            if (matched === false) {
                return {
                    kind: "act",
                    component: c,
                    action: "setMatch",
                    args: [card, 0, 0],
                };
            }
            const to = pile === "new" ? 0 : Number(pile);
            if (
                !Number.isInteger(to) ||
                to < 0 ||
                (to === 0 && pile !== "new")
            ) {
                return { kind: "none" };
            }
            return {
                kind: "act",
                component: c,
                action: "setMatch",
                args: [card, to, 1],
            };
        },
        setMatchWith: (t, c, { premiseSlot, ontoPremiseSlot }) => {
            const order = matchingOrders(t, c).premises;
            const card = writtenPlace(order, premiseSlot);
            const onto = writtenPlace(order, ontoPremiseSlot);
            if (card === undefined || onto === undefined) {
                return { kind: "none" };
            }
            return {
                kind: "act",
                component: c,
                action: "setMatchWith",
                args: [card, onto],
            };
        },
        clearMatches: (_t, c) => ({
            kind: "act",
            component: c,
            action: "clearMatches",
        }),
        submitAnswer: (_t, c) => ({
            kind: "act",
            component: c,
            action: "submitAnswer",
        }),
    },
    // structure viewer group
    // A paginator's page, turned by the core's `setPage` (`number` the
    // page, from 1), on the paginator or through its controls.
    paginator: { setPage: setPage },
    paginatorControls: { setPage: setPage },
    // An animation turned on and off, and stepped by its renderer's clock
    // (ADR 0116).
    animateFromSequence: coreActs([
        "startAnimation",
        "stopAnimation",
        "toggleAnimation",
        "advanceAnimation",
    ]),
    // graph-regions viewer group
    // A cobweb vertex's drag (the current core's `movePolyline`, which its
    // `draggable` and `verticesDraggable` gate): the vertex asked for where
    // it was dropped, which the core attracts to where it belongs.
    cobwebPolyline: {
        movePolyline: (t, c, { pointCoords }) =>
            allows(t, c, "draggable") && allows(t, c, "verticesDraggable")
                ? movePoints(
                      vertexMoves(cobwebVertexCells(t, c), pointCoords ?? {}),
                  )
                : { kind: "none" },
    },
};

// A click on or a focus of a graph object (#3346): the core's action of
// that name, which a button may wait on (`triggerWhenObjectsClicked`, ADR
// 0042). A triangle, a rectangle and a regular polygon are polygons to it.
for (const [type, name] of [
    ["line", "line"],
    ["lineSegment", "lineSegment"],
    ["ray", "ray"],
    ["vector", "vector"],
    ["circle", "circle"],
    ["polygon", "polygon"],
    ["triangle", "polygon"],
    ["rectangle", "polygon"],
    ["regularPolygon", "polygon"],
    ["polyline", "polyline"],
    ["curve", "curve"],
    // What a graph draws as a curve.
    ["function", "curve"],
    ["piecewiseFunction", "curve"],
    ["derivative", "curve"],
    ["clampFunction", "curve"],
    ["wrapFunctionPeriodic", "curve"],
    ["parabola", "curve"],
    // Drawn by the point's, the line's and the curve's renderers.
    ["endpoint", "point"],
    ["equilibriumPoint", "point"],
    ["bestFitLine", "line"],
    ["equilibriumLine", "line"],
    ["equilibriumCurve", "curve"],
]) {
    RENDERER_ACTIONS[type] = {
        ...RENDERER_ACTIONS[type],
        ...coreActs([`${name}Clicked`, `${name}Focused`]),
    };
}

// The graph's controls (the panel that moves each object by its numbers)
// name their moves their own way: each is the drag of the same object, so
// it is drawn and refused as a drag is. A size (a regular polygon's radius,
// a rectangle's width or height) moves its vertices about its center,
// which every polygon keeps live where it renders.
{
    const resolve =
        (type: string, action: string): Resolver =>
        (t, c, args) =>
            RENDERER_ACTIONS[type][action](t, c, args);
    const vertices = (t: CellsTable, c: number): Point[] =>
        listPoints(t, c).map(([x, y]) => [t.value(x), t.value(y)]);
    const centerOf = (vs: Point[]): Point => [
        vs.reduce((a, v) => a + v[0], 0) / vs.length,
        vs.reduce((a, v) => a + v[1], 0) / vs.length,
    ];
    /** Every vertex of polygon `c` placed by `place`, as one drag. */
    const placeVertices =
        (
            type: string,
            place: (
                v: Point,
                center: Point,
                args: Record<string, any>,
            ) => Point,
        ): Resolver =>
        (t, c, args) => {
            const vs = vertices(t, c);
            if (vs.length === 0) return { kind: "none" };
            const center = centerOf(vs);
            const pointCoords = Object.fromEntries(
                vs.map((v, i) => [i, place(v, center, args)]),
            );
            return RENDERER_ACTIONS[type].movePolygon(t, c, { pointCoords });
        };
    const finite = (x: unknown) => typeof x === "number" && Number.isFinite(x);
    const recentered = (
        [x, y]: Point,
        [cx, cy]: Point,
        { center }: Record<string, any>,
    ): Point =>
        Array.isArray(center) && finite(center[0]) && finite(center[1])
            ? [x + center[0] - cx, y + center[1] - cy]
            : [x, y];
    for (const type of ["polygon", "triangle", "rectangle", "regularPolygon"]) {
        RENDERER_ACTIONS[type] = {
            ...RENDERER_ACTIONS[type],
            movePolygonCenter: placeVertices(type, recentered),
        };
    }
    RENDERER_ACTIONS.triangle.moveTriangleCenter = placeVertices(
        "triangle",
        recentered,
    );
    RENDERER_ACTIONS.rectangle.moveRectangleCenter = placeVertices(
        "rectangle",
        recentered,
    );
    // A rectangle's width or height: each vertex as far from the center
    // as half of it, on its own side.
    const sized =
        (axis: 0 | 1, key: "width" | "height") =>
        (v: Point, center: Point, args: Record<string, any>): Point => {
            const size = args[key];
            if (!finite(size) || size < 0) return v;
            const out: Point = [v[0], v[1]];
            const side = v[axis] >= center[axis] ? 1 : -1;
            out[axis] = center[axis] + (side * size) / 2;
            return out;
        };
    RENDERER_ACTIONS.rectangle.changeWidth = placeVertices(
        "rectangle",
        sized(0, "width"),
    );
    RENDERER_ACTIONS.rectangle.changeHeight = placeVertices(
        "rectangle",
        sized(1, "height"),
    );
    // A regular polygon's radius: its vertices scaled about its center. As
    // the current core's changeRadius (`Math.max(1e-15, radius)`), one taken
    // to 0, or below, keeps a size: the core takes no two vertices in one
    // place. It is the least that keeps them apart beside the center, a few
    // steps of a double, so that it is shown as 0 (`displaySmallAsZero`,
    // 1e-14) where the center is no further out than a graph's usual ones.
    // The angle is lost at that size, so the bridge keeps which way the
    // vertices were for when it grows (#5282). Where it doesn't know (a
    // state restored at 0), the first is to the right of the center.
    const directions = new WeakMap<CellsTable, Map<number, Point[]>>();
    RENDERER_ACTIONS.regularPolygon.changeRadius = (t, c, { radius }) => {
        const vs = vertices(t, c);
        if (!finite(radius) || vs.length === 0) return { kind: "none" };
        const [cx, cy] = centerOf(vs);
        const n = vs.length;
        const r0 = Math.hypot(vs[0][0] - cx, vs[0][1] - cy);
        const size = Math.max(1, Math.abs(cx), Math.abs(cy));
        const least =
            (4 * Number.EPSILON * size) / Math.sin(Math.PI / Math.max(n, 2));
        if (!directions.has(t)) directions.set(t, new Map());
        const kept = directions.get(t)!;
        let ways: Point[];
        if (r0 > 1000 * least) {
            ways = vs.map(([x, y]) => [(x - cx) / r0, (y - cy) / r0]);
            kept.set(c, ways);
        } else {
            const before = kept.get(c);
            ways =
                before?.length === n
                    ? before
                    : vs.map((_, i) => [
                          Math.cos((2 * Math.PI * i) / n),
                          Math.sin((2 * Math.PI * i) / n),
                      ]);
        }
        const r = Math.max(least, radius);
        return RENDERER_ACTIONS.regularPolygon.movePolygon(t, c, {
            pointCoords: Object.fromEntries(
                ways.map(([dx, dy], i) => [i, [cx + dx * r, cy + dy * r]]),
            ),
        });
    };
    // A circle's radius, from its graph control: a request on `radius`,
    // which the core marks interactive (CORE-REQUESTS row 30). As the
    // current core's changeRadius, one that is no finite number changes
    // nothing; a negative one is 0.
    RENDERER_ACTIONS.circle.changeRadius = (t, c, { radius }) =>
        finite(radius)
            ? {
                  kind: "request",
                  pairs: [[cellOf(t, c, "radius"), Math.max(0, radius)]],
              }
            : { kind: "none" };
    RENDERER_ACTIONS.point.movePoint = resolve("point", "move");
    RENDERER_ACTIONS.lineSegment.moveLineSegmentSinglePoint = (
        t,
        c,
        { x, y, pointRole },
    ) =>
        RENDERER_ACTIONS.lineSegment.moveLineSegment(t, c, {
            [pointRole === "endpoint2" ? "point2coords" : "point1coords"]: [
                x,
                y,
            ],
        });
    // A vector's head, its tail, or its displacement (the head where the
    // tail plus it is).
    RENDERER_ACTIONS.vector.moveVectorSinglePoint = (
        t,
        c,
        { x, y, pointRole },
    ) => {
        if (pointRole === "tail") {
            return RENDERER_ACTIONS.vector.moveVector(t, c, {
                tailcoords: [x, y],
            });
        }
        const [tx, ty] =
            pointRole === "displacement"
                ? [
                      t.value(cellOf(t, c, "tailX")),
                      t.value(cellOf(t, c, "tailY")),
                  ]
                : [0, 0];
        return RENDERER_ACTIONS.vector.moveVector(t, c, {
            headcoords: [tx + x, ty + y],
        });
    };
}

/** A paginator's `setPage`, the page `number` asks for. */
function setPage(
    _t: CellsTable,
    c: number,
    { number }: Record<string, any>,
): Effect {
    return {
        kind: "act",
        component: c,
        action: "setPage",
        args: [Number(number)],
    };
}

// The reader's focus entering or leaving an input: its `focused` (#3677). A
// box of a fraction or a matrix has none of its own: the input it is in is
// focused while any of its boxes is, as in the current core.
const focusChanged: Resolver = (t, c, { focused }) => {
    let input: number | null = c;
    if (BOX_TYPES.has(t.componentType(c))) {
        do {
            input = t.parent(input);
        } while (
            input !== null &&
            !["fractionInput", "matrixInput"].includes(t.componentType(input))
        );
    }
    return input === null || t.cell(input, "focused") === undefined
        ? { kind: "none" }
        : {
              kind: "act",
              component: input,
              action: "focusChanged",
              args: [focused ? 1 : 0],
          };
};
const BOX_TYPES = new Set(["_fractionInputComponent", "_matrixComponentInput"]);
for (const type of [
    "textInput",
    "mathInput",
    "booleanInput",
    "choiceInput",
    ...BOX_TYPES,
]) {
    RENDERER_ACTIONS[type] = { ...RENDERER_ACTIONS[type], focusChanged };
}

// A container's button submitting every answer it holds (ADR 0097): the
// core's action of that name.
for (const type of [
    "document",
    "section",
    "aside",
    "proof",
    "p",
    "div",
    "span",
    "ol",
    "ul",
    "li",
]) {
    RENDERER_ACTIONS[type] = {
        ...RENDERER_ACTIONS[type],
        submitAllAnswers: (_t, c) => ({
            kind: "act",
            component: c,
            action: "submitAllAnswers",
        }),
    };
}

/** Renderer actions that are the core's actions of the same names. A click
 * or a focus takes the id of the pointer's gesture, a number, where it has
 * one: what waits on several objects under the pointer is pressed once
 * (#3346). */
function coreActs(names: string[]): Record<string, Resolver> {
    return Object.fromEntries(
        names.map((action) => [
            action,
            (_t: CellsTable, c: number, { gestureId }): Effect => ({
                kind: "act",
                component: c,
                action,
                ...(typeof gestureId === "number" &&
                /(Clicked|Focused)$/.test(action)
                    ? { args: [gestureId] }
                    : {}),
            }),
        ]),
    );
}

/** A value's drag in a graph, as the current core's `moveText`, `moveMath`,
 * `moveNumber` and `moveImage`: its anchor, a point (`anchorX`,
 * `anchorY`), for every type that has one. */
export const ANCHOR_MOVES = new Set([
    "moveText",
    "moveMath",
    "moveNumber",
    "moveImage",
    // A label's, an input's and a button's, by the names their renderers
    // send (`label.tsx`, the inputs', the buttons').
    "moveLabel",
    "moveInput",
    "moveButton",
]);

function moveAnchor(
    t: CellsTable,
    c: number,
    { x, y }: Record<string, any>,
): Effect {
    return {
        kind: "points",
        pairs: [
            [cellOf(t, c, "anchorX"), x],
            [cellOf(t, c, "anchorY"), y],
        ],
    };
}

/** What a renderer action does to the cells core, or null when the table
 * has no entry for it. */
export function resolveRendererAction(
    table: CellsTable,
    component: number,
    actionName: string,
    args: Record<string, any>,
): Effect | null {
    // What a reader has on screen is the viewer's and the host's to
    // record (the current core sends it on as an event); no cell of the
    // document follows it, so it changes nothing here.
    if (actionName === "recordVisibilityChange") return { kind: "none" };
    const resolver =
        RENDERER_ACTIONS[table.componentType(component)]?.[actionName] ??
        (ANCHOR_MOVES.has(actionName) &&
        table.cell(component, "anchorX") !== undefined
            ? moveAnchor
            : undefined);
    if (!resolver) return null;
    return withValueChanged(table, component, resolver(table, component, args));
}

/** Whether `places` (from 1, as shown) are the one choice that choice
 * input `c` has already, chosen again. */
export function chosenAgain(
    table: CellsTable,
    c: number,
    places: number[],
): boolean {
    return (
        table.value(cellOf(table, c, "selectMultiple")) !== 1 &&
        places.length === 1 &&
        places[0] === table.value(cellOf(table, c, "selectedIndex"))
    );
}

/** A student's write to an input marks it changed (ADR 0094): the
 * `valueChanged` of the input written, or of the input that owns the box
 * written (a matrix input's, a fraction input's), is requested 1 along
 * with the value. An entry of the value it has already is no change, and
 * leaves it as it was (#3612). */
export function withValueChanged(
    table: CellsTable,
    component: number,
    effect: Effect,
): Effect {
    if (effect.kind !== "request") return effect;
    if (effect.pairs.every(([cell, v]) => Object.is(table.value(cell), v))) {
        return effect;
    }
    for (
        let c: number | null = component, up = 0;
        c !== null && up < 3;
        c = table.parent(c), up++
    ) {
        const cell = table.cell(c, "valueChanged");
        if (cell !== undefined) {
            return { kind: "request", pairs: [...effect.pairs, [cell, 1]] };
        }
    }
    return effect;
}

/** The place written (from 1) of what a matching shows at `slot` (from 1),
 * by `order`, its place written for each place shown; none for a slot out
 * of range or an order not known. */
export function writtenPlace(
    order: number[] | null,
    slot: unknown,
): number | undefined {
    const k = Number(slot);
    if (!order || !Number.isInteger(k) || k < 1 || k > order.length) {
        return undefined;
    }
    const place = order[k - 1];
    return Number.isInteger(place) && place >= 1 ? place : undefined;
}

/** A matching's places written for its places shown: its premises' from
 * its `premiseOrder` (its first named sequence), its responses' from its
 * `responseOrder` (a list). A matching that does not shuffle shows them as
 * written; one whose `responseOrder` the document does not compute (no
 * renderer reads it) has responses of no known order. */
export function matchingOrders(
    t: CellsTable,
    c: number,
): { premises: number[] | null; responses: number[] | null } {
    const premises = Array.from(t.core.prop_cells(c, "premiseOrder")).map(
        (cell) => t.value(cell),
    );
    const num = (prop: string) => {
        const cell = t.cell(c, prop);
        return cell === undefined ? NaN : t.value(cell);
    };
    const m = num("numResponses");
    const asWritten =
        num("shuffleOrder") === 0 && Number.isInteger(m) && m > 0
            ? Array.from({ length: m }, (_, i) => i + 1)
            : null;
    const read = readProperty(t.core, t, c, "responseOrder", {
        type: "numberList",
        isArray: false,
    });
    const entries = (Array.isArray(read) ? read : [read])
        .flatMap((x) => (typeof x === "string" ? x.split(",") : [x]))
        .map((x) => Number(x));
    const responses =
        entries.length === m &&
        entries.every((x) => Number.isInteger(x) && x >= 1)
            ? entries
            : asWritten;
    return {
        premises: premises.every((x) => Number.isInteger(x) && x >= 1)
            ? premises
            : null,
        responses,
    };
}
