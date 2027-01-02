/**
 * How a case is run on one core: the steps a reader takes, as the actions
 * each core's renderer sends (`DRIVERS`), and the checks after the load and
 * after each step (`check`). Shared by the case runner (`./cases.test.ts`),
 * which runs the cases of the spec files, and the docs-example runner
 * (`../docsExamples/docsExamples.ts`), which runs the expectations of the
 * docs examples, so that both check the same way on both cores. The cells
 * core is run through the core API (`../utils/headless-cores.ts`).
 *
 * What a check reads is what `HeadlessCore` gives any caller: the flat DAST
 * a renderer would hold (`getFlatDast`, turned into `shows` by `./shows.ts`,
 * the same function for both cores), the diagnostics (`getDiagnostics`,
 * each marked by its source position; the accessibility ones only where a
 * case asks, `accessibility`), what one drawn component shows
 * (`showsOf`: its element's part of the flat DAST, by `./shows.ts`), what
 * one component renders (`renders`: its element's props, described the
 * same way for every core, by `./graphics.ts` in a graph and for a graph
 * itself, by `./correctness.ts` outside one; a spreadsheet's, by
 * `./spreadsheets.ts`; a chart's, by `./charts.ts`; a graph's that
 * PreFigure draws, by `./prefigureGraphs.ts`), and what a
 * reference is, written where the document doesn't have it: each reference
 * check is declared to the core at the load (`references`) and read with
 * `showReference`, its value compared by `./values.ts`. A reload saves the state
 * (`serializeState`) and creates a new core from it; a load creates a new
 * core with no saved state, from the case's DoenetML or the one the step
 * gives. A wait moves the core's own clock (`advanceTime`), so an animation
 * steps by the times the case gives and not by how long the test takes.
 * A reader's style overrides are the host's: each core is created with
 * those the case gives, or the last a `setStyleOverrides` step set
 * (`styleOverrides`), and that step is the core's `setStyleOverrides`.
 * The host's language is the case's `locale`, with its translations.
 *
 * On the cells core, each variant ends with a save and reload round trip
 * (`roundTrip`, exit criterion 4): the state saved after the last step
 * taken (the last before one that threw, if one did),
 * loaded into a new core, gives the same flat DAST and saves the same
 * state again. An edit typed and not entered is entered at the reload
 * (SAVING-2.4), so a variant that ends with one is compared after its
 * input is left.
 */
import type {
    HeadlessAction,
    HeadlessCore,
    HeadlessCoreFactory,
    HeadlessCoreOptions,
    HeadlessFlatDast,
    HeadlessFlatDastElement,
} from "@doenet/utils";
import { headlessFactory, type CoreName } from "../utils/headless-cores";
import {
    canonicalShows,
    shows,
    showsMatch,
    showsOf,
    showsOfElement,
    UnboundDiffers,
} from "./shows";
import { chartFailures, isChartCheck } from "./charts";
import { isPrefigureCheck, prefigureFailures } from "./prefigureGraphs";
import {
    describeSpreadsheet,
    isSpreadsheetCheck,
    spreadsheetFailures,
} from "./spreadsheets";
import {
    adaptedInGraphs,
    aKind,
    describe as describeDrawn,
    describeGraph,
    elementInGraph,
    placeInGraph,
    rendersDifferences,
} from "./graphics";
import {
    accessibilityInSource,
    CORE_FAULT,
    diagnosticsInSource,
    type InjectedSource,
    type ReferenceSite,
} from "./referenceChecks";
import { describeMade, describeValue, valueMatches } from "./values";
import { describeCorrectness, elementDrawn } from "./correctness";
import { descriptionOf } from "./descriptions";
import { SECTIONING, SOLUTIONS } from "./divisions";
import {
    describeOrbitalDiagram,
    orbitalDiagramDifferences,
} from "./orbitalDiagrams";
import {
    describeStatisticsTable,
    statisticsTableDifferences,
} from "./statisticsTables";
import { TABLE_KINDS, describeTableLike, tableDifferences } from "./tables";
import {
    CLICK_TARGETS,
    drawnFieldsFailures,
    isDrawnInGraph,
    splitDrawnFields,
} from "./drawnFields";
import {
    inputBox,
    resizeAction,
    BOXED_INPUTS,
    RESIZE_STEPS,
    type InputBox,
    type Resize,
} from "./inputBoxes";
import { splitTextStyle, textStyleFailures } from "./textStyles";
import { resolveName } from "./drawnPaths";
import {
    expectedDiagnostics,
    type Case,
    type CaseStyleOverrides,
    type DragPart,
    type ExpectedAccessibility,
    type ExpectedDiagnostic,
    type Expectation,
    type Step,
} from "./specCases";
import { catalogsFor } from "../utils/test-core";

/** What running a case needs: its document, what must hold after the load,
 * its steps and its variants. A spec file's case has these (`Case`), and so
 * has a docs example with its expectation, the document taken from the
 * example. */
export type RunnableCase = Pick<
    Case,
    | "doenetML"
    | "expect"
    | "steps"
    | "variants"
    | "flags"
    | "styleOverrides"
    | "locale"
>;

/** A step that acts on one component, which it names. */
type ComponentStep = Exclude<
    Step,
    { do: "reload" | "load" | "wait" | "setStyleOverrides" }
>;

/** One whose actions depend on the step alone, not on what is drawn: any
 * but a press of a size control (`resizeAction`). */
type SentStep = Exclude<ComponentStep, { do: Resize }>;

// ---- The cores ---------------------------------------------------------------

/** The action a button sends when clicked, the same on both cores: an
 * `<updateValue>`'s `updateValue`, a `<callAction>`'s `callAction`, a
 * `<triggerSet>`'s `triggerActions`; a point's `pointClicked`; a shape's,
 * as the JavaScript renderers send it (`polygon.tsx`, `lineSegment.tsx`,
 * `polyline.tsx`, `line.tsx`, `circle.tsx`): `polygonClicked` for a polygon
 * and each kind drawn by its renderer, `lineSegmentClicked`,
 * `polylineClicked`, `lineClicked`, `circleClicked`; that of what is drawn
 * as a button around its content (`CLICK_TARGETS`), `textClicked`,
 * `numberClicked`, `labelClicked`, `imageClicked`. A line's renderer
 * sends `switchLine` first only when the line is `switchable`, which only
 * an `<equilibriumLine>` is, so a `<line>`'s click is `lineClicked`
 * alone. The cells prototype's renderers send the same names
 * (`sendClicked`, `_click-target.tsx`). */
function clickAction(componentType: string): string {
    switch (componentType) {
        case "updateValue":
            return "updateValue";
        case "callAction":
            return "callAction";
        case "triggerSet":
            return "triggerActions";
        case "point":
            return "pointClicked";
        case "polygon":
        case "triangle":
        case "rectangle":
        case "regularPolygon":
            return "polygonClicked";
        case "lineSegment":
            return "lineSegmentClicked";
        case "polyline":
            return "polylineClicked";
        case "line":
            return "lineClicked";
        case "circle":
            return "circleClicked";
        case "text":
        case "number":
        case "label":
        case "image":
            return `${componentType}Clicked`;
        default:
            throw Error(`no click for a <${componentType}>`);
    }
}

/** What a click on an equilibrium object sends first: the switch of its
 * stability (`point.tsx`, `line.tsx`, `curve.tsx`), which the renderers send
 * only while it is `switchable`. The step sends it always: the core, not the
 * step, refuses it for one that isn't, as it refuses a drag. The point's
 * renderer and the line's then send the click itself; a curve's step sends
 * the switch alone, as the cells core has no click on an
 * `<equilibriumCurve>` to pass on. */
const SWITCHES: Record<string, { switch: string; click?: string }> = {
    equilibriumPoint: { switch: "switchPoint", click: "pointClicked" },
    equilibriumLine: { switch: "switchLine", click: "lineClicked" },
    equilibriumCurve: { switch: "switchCurve" },
};

/** A click step's actions. A component a core refused (`_error`, an
 * error box with no button) takes none: a reader's click on the box does
 * nothing, so a case may click an action it expects boxed, and its
 * expectations after the step are checked as after any other. */
function clickActions(
    componentIdx: number,
    componentType: string,
): HeadlessAction[] {
    if (componentType === "_error") {
        return [];
    }
    if (componentType in SWITCHES) {
        const { switch: actionName, click } = SWITCHES[componentType];
        return [
            { componentIdx, actionName, args: {} },
            ...(click
                ? [{ componentIdx, actionName: click, args: { componentIdx } }]
                : []),
        ];
    }
    return [
        {
            componentIdx,
            actionName: clickAction(componentType),
            // An object's click names the object clicked.
            args: CLICKED_OBJECTS.has(componentType) ? { componentIdx } : {},
        },
    ];
}

/** The graphical objects a click step clicks, whose click names the object
 * clicked (`{ componentIdx }`), as their renderers' clicks do: a core acts
 * on a click only with it. A button's click carries nothing. */
const CLICKED_OBJECTS = new Set([
    "point",
    "polygon",
    "triangle",
    "rectangle",
    "regularPolygon",
    "lineSegment",
    "polyline",
    "line",
    "circle",
    ...CLICK_TARGETS,
]);

/** The action the JavaScript renderer of each object a click step clicks
 * sends when a reader focuses it: presses on it, or reaches it with the
 * keyboard (`dispatchFocus` of `lineFamilyDragHandlers.ts` for a point and a
 * shape, `useAnchoredGraphDragHandler.ts` for a text, a number, a label and
 * an image, `curve.tsx`). An equilibrium object's is its renderer's, and
 * switches nothing. The cells prototype sends these names for a
 * press on a polygon's or a polyline's vertex (`graph-polygon.tsx`) and for a
 * focus of what it draws as a button outside a graph (`_click-target.tsx`),
 * and for nothing else yet (#5903): the step sends the JavaScript
 * renderer's there too, as a click step does. */
const FOCUS_ACTIONS: Record<string, string> = {
    point: "pointFocused",
    polygon: "polygonFocused",
    triangle: "polygonFocused",
    rectangle: "polygonFocused",
    regularPolygon: "polygonFocused",
    lineSegment: "lineSegmentFocused",
    polyline: "polylineFocused",
    line: "lineFocused",
    circle: "circleFocused",
    text: "textFocused",
    number: "numberFocused",
    label: "labelFocused",
    image: "imageFocused",
    equilibriumPoint: "pointFocused",
    equilibriumLine: "lineFocused",
    equilibriumCurve: "curveFocused",
};

/** A focus step's action, the same on both cores, which names the object
 * focused as a click does. A button has none: its focus sends the core
 * nothing. An error box takes none, as it takes no click. */
function focusActions(
    componentIdx: number,
    componentType: string,
): HeadlessAction[] {
    if (componentType === "_error") {
        return [];
    }
    const actionName = FOCUS_ACTIONS[componentType];
    if (actionName === undefined) {
        throw Error(`no focus for a <${componentType}>`);
    }
    return [{ componentIdx, actionName, args: { componentIdx } }];
}

/** What `coreName`'s renderer sends when a reader opens (`open`) or closes
 * a solution, a hint or a collapsible division by its heading: on the
 * JavaScript core `revealSolution`/`closeSolution`, `revealHint`/
 * `closeHint`, `revealSection`/`closeSection` (`solution.tsx`, `hint.tsx`,
 * `section.tsx`); on the cells core the same, but a hint's `toggle` with
 * the state it is toggled to (the prototype's `hint.tsx`). */
function disclose(
    coreName: CoreName,
    componentIdx: number,
    componentType: string,
    open: boolean,
): HeadlessAction[] {
    let actionName: string;
    let args: Record<string, unknown> = {};
    if (!SOLUTIONS.has(componentType) && componentType !== "hint") {
        // A division, by the tag written (`section`, `aside`) or as the
        // cells core names it.
        if (!SECTIONING.has(componentType) && componentType !== "section") {
            throw Error(
                `no ${open ? "open" : "close"} for a <${componentType}>: only a solution, a hint or a collapsible division opens and closes`,
            );
        }
    }
    if (SOLUTIONS.has(componentType)) {
        actionName = open ? "revealSolution" : "closeSolution";
    } else if (componentType === "hint") {
        if (coreName === "cells") {
            actionName = "toggle";
            args = { open };
        } else {
            actionName = open ? "revealHint" : "closeHint";
        }
    } else {
        actionName = open ? "revealSection" : "closeSection";
    }
    return [{ componentIdx, actionName, args }];
}

/** What a text input's renderer sends on both cores: the text typed, then
 * its commit. */
function typeText(componentIdx: number, value: string): HeadlessAction[] {
    return [
        {
            componentIdx,
            actionName: "updateImmediateValue",
            args: { text: value },
        },
        { componentIdx, actionName: "updateValue" },
    ];
}

/** A text typed into a text input and not entered (no blur, no Enter), the
 * same on both cores. */
function editText(componentIdx: number, value: string): HeadlessAction[] {
    return [
        {
            componentIdx,
            actionName: "updateImmediateValue",
            args: { text: value },
        },
    ];
}

/** A math typed into a math input and entered: the LaTeX its editor
 * holds, then Enter, as the renderer sends them on both cores
 * (`updateRawValue`, then `updateValue`). */
function typeMath(componentIdx: number, value: string): HeadlessAction[] {
    return [
        ...editMath(componentIdx, value),
        { componentIdx, actionName: "updateValue" },
    ];
}

/** A reader typing `value` into the cell at row `row` and column `col`,
 * both from 1, of a spreadsheet, and leaving it: the change its renderer
 * (Handsontable) sends, `[row, col, previous, value]` with row and column
 * from 0, and `null` for a cleared cell. The previous value isn't read by
 * the core, so it is sent as `null`. */
function typeCell(
    componentIdx: number,
    row: number,
    col: number,
    value: string,
): HeadlessAction[] {
    return [
        {
            componentIdx,
            actionName: "onChange",
            args: {
                changes: [
                    [row - 1, col - 1, null, value === "" ? null : value],
                ],
            },
        },
    ];
}

/** The row and column of the cell at `address` (`B3`), both from 1. */
export function cellPlace(address: string): { row: number; col: number } {
    const match = /^([A-Z]+)([1-9][0-9]*)$/.exec(address);
    if (!match)
        throw Error(`${JSON.stringify(address)} is not a cell's address`);
    let col = 0;
    for (const letter of match[1]) col = col * 26 + (letter.charCodeAt(0) - 64);
    return { row: Number(match[2]), col };
}

/** A keystroke in a math input's editor: the LaTeX it now holds, with no
 * Enter, as the renderer sends it on both cores (`updateRawValue`). */
function editMath(componentIdx: number, value: string): HeadlessAction[] {
    return [
        {
            componentIdx,
            actionName: "updateRawValue",
            args: { rawRendererValue: value },
        },
    ];
}

/** What a vector's renderer (`vector.tsx`) sends at the end of a drag of
 * `part`: a handle's drag gives that end alone (`headcoords` or
 * `tailcoords`), the arrow's gives both. */
function vectorDragArgs(
    part: DragPart,
    to: number[] | number[][],
): Record<string, unknown> {
    switch (part) {
        case "head":
            return { headcoords: to };
        case "tail":
            return { tailcoords: to };
        case "whole": {
            const [tail, head] = to as number[][];
            if (!Array.isArray(tail) || !Array.isArray(head)) {
                throw Error(
                    "a whole vector is dragged to its tail and head, [[x1, y1], [x2, y2]]",
                );
            }
            return { tailcoords: tail, headcoords: head };
        }
    }
}

/** The kinds drawn by the polygon's renderer (`polygon.tsx`), whose drag
 * it sends as `movePolygon`, and the polyline's (`polyline.tsx`), which
 * sends `movePolyline`: each with `pointCoords`, every vertex's
 * coordinates for a whole drag, or, for one vertex's, that vertex's alone
 * keyed by its index (from 0). */
const VERTEX_DRAGS: Record<string, string> = {
    polygon: "movePolygon",
    triangle: "movePolygon",
    rectangle: "movePolygon",
    regularPolygon: "movePolygon",
    polyline: "movePolyline",
};

/** The kind an equilibrium object is dragged as: the point's renderer drags
 * an equilibrium point, the line's an equilibrium line. */
const DRAGGED_AS: Record<string, string> = {
    equilibriumPoint: "point",
    equilibriumLine: "line",
};

/** What a drag of something placed at an anchor sends, the same on both
 * cores: its move, with where its anchor ends (`x`, `y`). */
const ANCHOR_DRAGS: Record<string, string> = {
    text: "moveText",
    label: "moveLabel",
    number: "moveNumber",
    integer: "moveNumber",
    math: "moveMath",
    m: "moveMath",
    me: "moveMath",
    men: "moveMath",
    md: "moveMath",
    mdn: "moveMath",
    textInput: "moveInput",
    mathInput: "moveInput",
    booleanInput: "moveInput",
    updateValue: "moveButton",
    callAction: "moveButton",
    triggerSet: "moveButton",
    image: "moveImage",
};

/** A drag of a graphical object, released where it ends: the action each
 * core's renderer sends at the end of the drag, the same on both cores but
 * for a point's (`movePoint` in the JavaScript core, `move` in the cells
 * core). `to` is where it ends: a point's coordinates, a vector's head or
 * tail (or both, for the whole vector, `part`), a circle's center, a
 * line's or a segment's two points, or a polygon's or a polyline's
 * vertices, every one. A vector has parts to drag (`head`, `tail`,
 * `whole`); a polygon, a polyline and a segment have numbered ones, its
 * vertices or endpoints from 1, each dragged alone to `to`, `[x, y]`.
 *
 * A point's drag may pass through `path` on its way to `to`, in one drag
 * from press to release: the moves each core's renderer sends while the
 * pointer moves (`inProgress`, for each place of `path`), then the one it
 * sends at the end. The JavaScript renderer (`point.tsx`) sends a
 * transient move at each place the pointer reaches, `to` included, and
 * at the release the last one again, not transient (`atRelease`); the
 * cells prototype's (`graph-point.tsx`) sends a `move` for each place, and
 * nothing more when the pointer is let go. */
function drag(
    pointAction: string,
    inProgress: (at: number[]) => Record<string, unknown>,
    atRelease: boolean,
    named = false,
): (
    componentIdx: number,
    componentType: string,
    to: number[] | number[][],
    part: DragPart | number | [number, number] | undefined,
    path?: number[][],
) => HeadlessAction[] {
    const released = dragReleased(pointAction);
    return (componentIdx, writtenType, to, part, path) => {
        const componentType = DRAGGED_AS[writtenType] ?? writtenType;
        if (path === undefined) {
            return released(componentIdx, componentType, to, part);
        }
        if (componentType !== "point") {
            throw Error(
                `a drag passes through a path only for a point, not a <${componentType}>`,
            );
        }
        if (
            !Array.isArray(path) ||
            path.length === 0 ||
            path.some((at) => !isPoint(at) || at.length !== 2)
        ) {
            throw Error(
                "a drag's path is a list of the places it passes through, [[x1, y1], [x2, y2], …]",
            );
        }
        const actions: HeadlessAction[] = [
            ...(atRelease ? [...path, to as number[]] : path).map((at) => ({
                componentIdx,
                actionName: pointAction,
                args: inProgress(at),
            })),
            ...released(componentIdx, componentType, to, part),
        ];
        // The cells core's drag identity (ADR 0120, A20): every move of
        // the drag names it, and the release ends it.
        if (named) {
            const id = ++dragCount;
            actions.forEach((action, k) => {
                action.args = {
                    ...action.args,
                    drag: k === actions.length - 1 ? { id, end: true } : { id },
                };
            });
        }
        return actions;
    };
}

/** How many drags the cells core's actions have named: each its own id. */
let dragCount = 0;

/** A drag released at `to`, with no path: the one action each core's
 * renderer sends at the end of it (`drag`). */
function dragReleased(
    pointAction: string,
): (
    componentIdx: number,
    componentType: string,
    to: number[] | number[][],
    part: DragPart | number | [number, number] | undefined,
) => HeadlessAction[] {
    return (componentIdx, componentType, to, part) => {
        if (componentType === "curve") {
            return curveDrag(componentIdx, to, part);
        }
        if (componentType === "cobwebPolyline") {
            return cobwebDrag(componentIdx, to, part);
        }
        const numbered =
            componentType in VERTEX_DRAGS || componentType === "lineSegment";
        if (
            part !== undefined &&
            !(componentType === "vector" && typeof part === "string") &&
            !(numbered && typeof part === "number")
        ) {
            throw Error(`a <${componentType}> has no part ${part} to drag`);
        }
        if (typeof part === "number") {
            if (!isPoint(to)) {
                throw Error(
                    `one vertex or endpoint is dragged to a point, [x, y]`,
                );
            }
            if (componentType === "lineSegment") {
                if (part > 2) {
                    throw Error(`a <lineSegment> has no endpoint ${part}`);
                }
                // `lineSegment.tsx`'s endpoint handle sends its end alone.
                return [
                    {
                        componentIdx,
                        actionName: "moveLineSegment",
                        args: { [`point${part}coords`]: to },
                    },
                ];
            }
            // The vertex handle's release sends the vertex by its index,
            // from 0, and names it (`sourceDetails`).
            return [
                {
                    componentIdx,
                    actionName: VERTEX_DRAGS[componentType],
                    args: {
                        pointCoords: { [part - 1]: to },
                        sourceDetails: { vertex: part - 1 },
                    },
                },
            ];
        }
        if (componentType in ANCHOR_DRAGS) {
            if (!isPoint(to)) {
                throw Error(
                    `a <${componentType}> is dragged by its anchor to a point, [x, y]`,
                );
            }
            return [
                {
                    componentIdx,
                    actionName: ANCHOR_DRAGS[componentType],
                    args: { x: to[0], y: to[1] },
                },
            ];
        }
        if (componentType === "circle" && !isPoint(to)) {
            throw Error("a circle is dragged by its center to a point, [x, y]");
        }
        if (
            (componentType === "line" ||
                componentType === "lineSegment" ||
                componentType === "ray") &&
            !(to.length === 2 && to.every((p) => isPoint(p)))
        ) {
            throw Error(
                `a whole <${componentType}> is dragged to its two points, [[x1, y1], [x2, y2]]`,
            );
        }
        const [first, second] = to as number[][];
        // A circle's: its center. The JavaScript renderer (`circle.tsx`)
        // sends with it the radius and the angles of the points it passes
        // through as they were when the drag began, which the core reads
        // from its own state when they aren't sent, and finds the same
        // there, with no pointer between; the cells prototype's
        // (`graph-circle.tsx`) sends the center alone. A circle given by
        // points it passes through moves them with its center, each at the
        // same angle and distance: the whole circle moves as its center
        // does.
        const args: Record<string, unknown> =
            componentType === "point"
                ? { x: to[0], y: to[1] }
                : componentType === "vector"
                  ? vectorDragArgs(part ?? "head", to)
                  : componentType === "circle"
                    ? { center: to }
                    : componentType === "line" ||
                        componentType === "lineSegment"
                      ? { point1coords: first, point2coords: second }
                      : componentType === "ray"
                        ? // `ray.tsx` sends both of its points: a reader
                          // drags a ray whole, with no handle at either.
                          { endpointcoords: first, throughcoords: second }
                        : componentType in VERTEX_DRAGS
                          ? { pointCoords: wholeShape(to) }
                          : {};
        const actionName =
            componentType === "point"
                ? pointAction
                : componentType === "line"
                  ? "moveLine"
                  : componentType === "lineSegment"
                    ? "moveLineSegment"
                    : componentType === "ray"
                      ? "moveRay"
                      : componentType === "vector"
                        ? "moveVector"
                        : componentType === "circle"
                          ? "moveCircle"
                          : VERTEX_DRAGS[componentType];
        if (!actionName) throw Error(`no drag for a <${componentType}>`);
        return [{ componentIdx, actionName, args }];
    };
}

/** A drag of a curve through points, released: of one of those points, by
 * its number from 1, or of a control of one, `[point, side]`, the side 1
 * toward the previous point and 2 toward the next. The renderer
 * (`curve.tsx`) sends a control's drag as the vector from its point to where
 * its handle is let go, `to`. The curve itself has no handle. */
function curveDrag(
    componentIdx: number,
    to: number[] | number[][],
    part: DragPart | number | [number, number] | undefined,
): HeadlessAction[] {
    if (!isPoint(to)) {
        throw Error(
            "a curve's point is dragged to a point, [x, y], and a control of it until its vector is [x, y]",
        );
    }
    if (typeof part === "number") {
        return [
            {
                componentIdx,
                actionName: "moveThroughPoint",
                args: { throughPoint: to, throughPointInd: part - 1 },
            },
        ];
    }
    if (Array.isArray(part)) {
        return [
            {
                componentIdx,
                actionName: "moveControlVector",
                args: {
                    controlVector: to,
                    controlVectorInds: [part[0] - 1, part[1] - 1],
                },
            },
        ];
    }
    throw Error(
        "a <curve> is dragged by a part: the number of a point it goes through, or [point, side], a control of one",
    );
}

/** A drag of a cobweb's vertex, by its number from 1, released: its renderer
 * (`cobwebPolyline.tsx`) sends the vertex by its index, from 0, as a
 * polyline's does. It has no drag of the whole. */
function cobwebDrag(
    componentIdx: number,
    to: number[] | number[][],
    part: DragPart | number | [number, number] | undefined,
): HeadlessAction[] {
    if (typeof part !== "number") {
        throw Error(
            "a <cobwebPolyline> is dragged by a vertex, its part a number, from 1",
        );
    }
    if (!isPoint(to)) {
        throw Error("a cobweb's vertex is dragged to a point, [x, y]");
    }
    return [
        {
            componentIdx,
            actionName: "movePolyline",
            args: {
                pointCoords: { [part - 1]: to },
                sourceDetails: { vertex: part - 1 },
            },
        },
    ];
}

/** Whether `to` is one point, `[x, y]` (or `[x, y, z]`), of numbers. */
function isPoint(to: unknown): to is number[] {
    return (
        Array.isArray(to) &&
        to.length >= 2 &&
        to.every((c) => typeof c === "number")
    );
}

/** A whole shape's vertices, every one, as its renderer sends them: a
 * list of points. */
function wholeShape(to: number[] | number[][]): number[][] {
    if (!Array.isArray(to) || to.some((v) => !isPoint(v))) {
        throw Error(
            "a whole shape is dragged to its vertices, every one, [[x1, y1], [x2, y2], …]",
        );
    }
    return to as number[][];
}

/** A choice made in a choice input: the places, as shown, of the choices
 * selected now, which the renderer sends whole, the same on both cores. */
function choose(componentIdx: number, places: number[]): HeadlessAction[] {
    return [
        {
            componentIdx,
            actionName: "updateSelectedIndices",
            args: { selectedIndices: places },
        },
    ];
}

/** The element a core draws for `componentIdx` in `flatDast`, if any: a
 * `HeadlessCore`'s flat DAST, whose elements are a list, or the cells
 * bridge's, whose elements are an object keyed by id. */
function drawnElement(
    flatDast: { elements: unknown },
    componentIdx: number,
): { name: string; props: Record<string, unknown> } | null {
    for (const e of Object.values(
        (flatDast.elements ?? {}) as Record<string, any>,
    )) {
        if (e?.type === "element" && e.data?.id === componentIdx) {
            return { name: e.name, props: e.data.props ?? {} };
        }
    }
    return null;
}

/**
 * The places, from 1, of the choices the `choose` step `step` selects in
 * the choice input `componentIdx`, in the order its renderer sends them,
 * read from what the input draws (its `choiceTexts`, in the order shown,
 * which `shuffleOrder` changes) and nothing of a core's own: by `index`,
 * the places themselves; by `text`, the place of the one choice shown with
 * each text, spaces around it ignored. The renderer sends every choice
 * selected now, so the step's list is the whole selection: a list of
 * checkboxes sends the places in increasing order, an inline dropdown in
 * the order they were picked, the order given. Throws, as a reader couldn't
 * make the choice, for a place past the choices, a text no choice shows or
 * one that several show (choose those by index), a choice named twice, a
 * hidden choice, or more or fewer than one choice in an input that selects
 * one. A disabled choice is sent, and so is the selection the input already
 * has, which a renderer sends neither of: the core, not the step, refuses
 * the one and finds no change in the other.
 */
export async function chosenPlaces(
    core: HeadlessCore,
    componentIdx: number,
    componentType: string,
    step: Extract<Step, { do: "choose" }>,
): Promise<number[]> {
    return placesChosenIn(
        await core.getFlatDast(),
        componentIdx,
        componentType,
        step,
    );
}

/** `chosenPlaces`, read from the flat DAST `flatDast` a core sent: what a
 * test that drives the cells bridge itself (`visibility.test.ts`) passes to `stepActions` for a `choose` step. */
export function placesChosenIn(
    flatDast: { elements: unknown },
    componentIdx: number,
    componentType: string,
    step: Extract<Step, { do: "choose" }>,
): number[] {
    if (componentType !== "choiceInput") {
        throw Error(
            `"${step.name}" is a <${componentType}>: a choose step chooses in a choice input`,
        );
    }
    const element = drawnElement(flatDast, componentIdx);
    const props = element?.props ?? {};
    const texts = props.choiceTexts;
    if (!Array.isArray(texts)) {
        throw Error(
            `the choice input "${step.name}" draws no choices (it is hidden, or inside something hidden)`,
        );
    }
    const hidden = Array.isArray(props.choicesHidden)
        ? props.choicesHidden
        : [];
    let places: number[];
    if (step.index !== undefined) {
        places = [step.index].flat();
        for (const place of places) {
            if (place > texts.length) {
                throw Error(
                    `the choice input "${step.name}" shows ${texts.length} choices: it has no choice ${place}`,
                );
            }
        }
    } else {
        places = [step.text ?? []].flat().map((text) => {
            const shownWith = texts.flatMap((shown, i) =>
                String(shown).trim() === text.trim() ? [i + 1] : [],
            );
            if (shownWith.length !== 1) {
                throw Error(
                    shownWith.length === 0
                        ? `no choice of "${step.name}" shows ${JSON.stringify(text)}: it shows ${JSON.stringify(texts)}`
                        : `${shownWith.length} choices of "${step.name}" show ${JSON.stringify(text)}: choose by index`,
                );
            }
            return shownWith[0];
        });
    }
    if (new Set(places).size !== places.length) {
        throw Error(`a choose step names each choice of "${step.name}" once`);
    }
    const hiddenPlace = places.find((place) => hidden[place - 1] === true);
    if (hiddenPlace !== undefined) {
        throw Error(
            `choice ${hiddenPlace} of "${step.name}" is hidden: a reader can't choose it`,
        );
    }
    if (props.selectMultiple !== true && places.length !== 1) {
        throw Error(
            `the choice input "${step.name}" selects one choice: a choose step names one`,
        );
    }
    return props.inline === true ? places : [...places].sort((a, b) => a - b);
}

/** The components with a check-work button of their own, which submits
 * only them (`submitAnswer`): an answer, and the tags graded as one. A
 * component a core refused (`_error`, an error box with no button) is sent
 * `submitAnswer` too, as every component was before a container's button
 * could be clicked: its failure line is unchanged. */
const SUBMITS_ITSELF = new Set([
    "answer",
    "pretzel",
    "matching",
    "cardSort",
    "_error",
]);

/** A check-work button, the same on both cores: an answer's, a pretzel's,
 * a matching's or a card sort's own (`submitAnswer`), or, for any other
 * component, the button of a container with section-wide check work
 * (`submitAllAnswers`), which submits every answer in it. */
function submitAnswer(
    componentIdx: number,
    componentType: string,
): HeadlessAction[] {
    const actionName = SUBMITS_ITSELF.has(componentType)
        ? "submitAnswer"
        : "submitAllAnswers";
    return [{ componentIdx, actionName, args: {} }];
}

/** A reader's pan or zoom of a graph, as each core's renderer sends it
 * when the graph's bounds change: the new bounds, under the core's own
 * action name (`changeAxisLimits` in the JavaScript core, from
 * `JSXGraphRenderer.tsx`; `changeBoundingBox` in the cells core, from the
 * prototype's `graph.tsx`). */
function navigate(
    actionName: string,
): (
    componentIdx: number,
    componentType: string,
    to: [number, number, number, number],
) => HeadlessAction[] {
    return (componentIdx, componentType, to) => {
        if (componentType !== "graph") {
            throw Error(`a <${componentType}> is not a graph to navigate`);
        }
        const [xMin, xMax, yMin, yMax] = to;
        return [{ componentIdx, actionName, args: { xMin, xMax, yMin, yMax } }];
    };
}

/** What each core's renderer sends for a step: the actions of the inputs
 * the cases drive. A math input takes the LaTeX its editor holds, then
 * Enter, on both. */
const DRIVERS: Record<
    CoreName,
    {
        typeMath(componentIdx: number, value: string): HeadlessAction[];
        editMath(componentIdx: number, value: string): HeadlessAction[];
        typeText(componentIdx: number, value: string): HeadlessAction[];
        editText(componentIdx: number, value: string): HeadlessAction[];
        setBoolean(componentIdx: number, value: boolean): HeadlessAction[];
        typeCell(
            componentIdx: number,
            row: number,
            col: number,
            value: string,
        ): HeadlessAction[];
        click(componentIdx: number, componentType: string): HeadlessAction[];
        submit(componentIdx: number, componentType: string): HeadlessAction[];
        drag(
            componentIdx: number,
            componentType: string,
            to: number[] | number[][],
            part: DragPart | number | [number, number] | undefined,
            path?: number[][],
        ): HeadlessAction[];
        navigate(
            componentIdx: number,
            componentType: string,
            to: [number, number, number, number],
        ): HeadlessAction[];
    }
> = {
    js: {
        typeMath: typeMath,
        editMath: editMath,
        typeText: typeText,
        editText: editText,
        setBoolean: (componentIdx, value) => [
            {
                componentIdx,
                actionName: "updateBoolean",
                args: { boolean: value },
            },
        ],
        click: clickActions,
        submit: submitAnswer,
        typeCell: typeCell,
        drag: drag(
            "movePoint",
            ([x, y]) => ({
                x,
                y,
                transient: true,
                skippable: true,
            }),
            true,
        ),
        navigate: navigate("changeAxisLimits"),
    },
    cells: {
        typeMath: typeMath,
        editMath: editMath,
        typeText: typeText,
        editText: editText,
        setBoolean: (componentIdx, value) => [
            {
                componentIdx,
                actionName: "updateBoolean",
                args: { boolean: value },
            },
        ],
        click: clickActions,
        submit: submitAnswer,
        typeCell: typeCell,
        drag: drag("move", ([x, y]) => ({ x, y }), false, true),
        navigate: navigate("changeBoundingBox"),
    },
};

/** The actions `coreName`'s renderer sends for `step`, a step that acts on
 * the element `componentIdx` of type `componentType` (not `load`,
 * `reload` or `wait`); for a `choose` step, with the places it selects
 * (`chosenPlaces`, `placesChosenIn`), which it must be given: without them
 * it throws, rather than send a selection of none. */
export function stepActions(
    coreName: CoreName,
    step: SentStep,
    componentIdx: number,
    componentType: string,
    places?: number[],
): HeadlessAction[] {
    const driver = DRIVERS[coreName];
    switch (step.do) {
        case "choose":
            if (places === undefined) {
                throw Error(
                    `a choose step in "${step.name}" needs the places it chooses (chosenPlaces)`,
                );
            }
            return choose(componentIdx, places);
        case "typeMath":
            return driver.typeMath(componentIdx, step.value);
        case "typeText":
            return driver.typeText(componentIdx, step.value);
        case "editText":
            return driver.editText(componentIdx, step.value);
        case "editMath":
            return driver.editMath(componentIdx, step.value);
        case "setBoolean":
            return driver.setBoolean(componentIdx, step.value);
        case "typeCell": {
            const { row, col } = cellPlace(step.cell);
            return driver.typeCell(componentIdx, row, col, step.value);
        }
        case "slide":
            // What each core's slider sends when its handle is let go.
            if (componentType !== "slider") {
                throw Error(`a <${componentType}> has no handle to slide`);
            }
            return [
                {
                    componentIdx,
                    actionName: "changeValue",
                    args: { value: step.to },
                },
            ];
        case "turnPage":
            // What the two buttons of a `<paginatorControls>` send its
            // paginator: the page they lead to.
            if (componentType !== "paginator") {
                throw Error(`a <${componentType}> has no pages to turn`);
            }
            return [
                {
                    componentIdx,
                    actionName: "setPage",
                    args: { number: step.to },
                },
            ];
        case "submit":
            return driver.submit(componentIdx, componentType);
        case "drag":
            return driver.drag(
                componentIdx,
                componentType,
                step.to,
                step.part,
                step.path,
            );
        case "click":
            return driver.click(componentIdx, componentType);
        case "focus":
            return focusActions(componentIdx, componentType);
        case "navigate":
            return driver.navigate(componentIdx, componentType, step.to);
        case "open":
        case "close":
            return disclose(
                coreName,
                componentIdx,
                componentType,
                step.do === "open",
            );
    }
}

// ---- Checks -----------------------------------------------------------------

/** What fails of `expectation` now, as sentences; none when it holds. */
async function check(
    core: HeadlessCore,
    doenetML: string,
    injected: InjectedSource,
    expectation: Expectation,
    when: string,
    bound: Map<string, string>,
): Promise<string[]> {
    const failures: string[] = [];
    // Whether `got` shows `expected`; a `«≠a»` whose `«a»` isn't bound,
    // since the check that binds it failed, is a failure of its own.
    function matches(expected: string, got: string, what: string): boolean {
        try {
            return showsMatch(expected, got, bound);
        } catch (e) {
            if (!(e instanceof UnboundDiffers)) throw e;
            failures.push(
                `${when}: ${what} ${JSON.stringify(got)}: «≠${e.name}» can't be checked, since the check that binds «${e.name}» failed`,
            );
            return true;
        }
    }
    if (expectation.shows !== undefined) {
        const got = shows(await core.getFlatDast());
        if (!matches(expectation.shows, got, "shows")) {
            failures.push(
                `${when}: shows ${JSON.stringify(got)}, expected ${JSON.stringify(expectation.shows)}`,
            );
        }
    }
    // What one drawn component shows.
    if (expectation.showsOf !== undefined) {
        const flatDast = await core.getFlatDast();
        for (const s of expectation.showsOf) {
            const resolved = await resolveName(core, s.name);
            if (resolved.status === "failed") {
                failures.push(`${when}: showsOf ${s.name}: ${resolved.why}`);
                continue;
            }
            const got = showsOf(flatDast, resolved.component.componentIdx);
            if (got === null) {
                failures.push(
                    `${when}: showsOf ${s.name}: no element is drawn for it (it is in a <setup>, hidden or inside something hidden, or it draws only its children, as a <group> does), so it shows nothing to check`,
                );
            } else if (!matches(s.shows, got, `${s.name} shows`)) {
                failures.push(
                    `${when}: ${s.name} shows ${JSON.stringify(got)}, expected ${JSON.stringify(s.shows)}`,
                );
            }
        }
    }
    // What one component renders: drawn in a graph, and a graph itself, the
    // fields of its description (`./graphics.ts`) the case names; outside
    // one, a tabular's or a table's drawing (`./tables.ts`), or how it shows
    // a submission's correctness (`./correctness.ts`).
    if (expectation.renders !== undefined) {
        const flatDast = await core.getFlatDast();
        for (const [name, checked] of Object.entries(expectation.renders)) {
            const resolved = await resolveName(core, name);
            if (resolved.status === "failed") {
                failures.push(`${when}: renders ${name}: ${resolved.why}`);
                continue;
            }
            const idx = resolved.component.componentIdx;
            // The fields read on their own (`./drawnFields.ts`), and a text's
            // colors (`./textStyles.ts`), apart from the rest.
            const { drawn, rest } = splitDrawnFields(checked);
            const { textStyle, rest: want } = splitTextStyle(rest);
            if (drawn) {
                for (const f of drawnFieldsFailures(flatDast, idx, drawn)) {
                    failures.push(`${when}: renders ${name}: ${f}`);
                }
                if (Object.keys(rest).length === 0) continue;
            }
            if (textStyle) {
                for (const f of textStyleFailures(flatDast, idx, textStyle)) {
                    failures.push(`${when}: renders ${name}: ${f}`);
                }
                if (Object.keys(want).length === 0) continue;
            }
            // A check of a spreadsheet (`kind: spreadsheet`): what it
            // draws (`./spreadsheets.ts`).
            if (isSpreadsheetCheck(want)) {
                for (const difference of spreadsheetFailures(
                    flatDast,
                    idx,
                    want,
                )) {
                    failures.push(`${when}: renders ${name}: ${difference}`);
                }
                continue;
            }
            // A check of a chart's drawing (`kind: chart`, `./charts.ts`).
            if (isChartCheck(want)) {
                for (const difference of chartFailures(flatDast, idx, want)) {
                    failures.push(`${when}: renders ${name}: ${difference}`);
                }
                continue;
            }
            // A check of a graph drawn by PreFigure (`kind: prefigure`,
            // `./prefigureGraphs.ts`).
            if (isPrefigureCheck(want)) {
                for (const difference of prefigureFailures(
                    flatDast,
                    idx,
                    want,
                )) {
                    failures.push(`${when}: renders ${name}: ${difference}`);
                }
                continue;
            }
            let place = placeInGraph(flatDast, idx);
            // A component the JavaScript core draws in a graph through an
            // element of its own (a `<function>`'s curve), whose id isn't
            // the component's: the element its flat DAST records as adapted
            // from it (`adaptedInGraphs`).
            if (place === null) {
                const adapted = adaptedInGraphs(flatDast, idx);
                if (adapted.length > 1) {
                    failures.push(
                        `${when}: renders ${name}: ${adapted.length} elements in the graphs are drawn for it, which a check of one can't choose between`,
                    );
                    continue;
                }
                place = adapted[0] ?? null;
            }
            const element = place?.element ?? null;
            // Outside a graph, how it shows a submission's correctness.
            const outside =
                element === null ? elementDrawn(flatDast, idx) : null;
            // A tabular or a table: what it draws (`./tables.ts`).
            const table =
                outside && TABLE_KINDS.has(outside.name)
                    ? describeTableLike(flatDast, outside)
                    : null;
            if (table) {
                for (const difference of tableDifferences(want, table)) {
                    failures.push(`${when}: renders ${name}: ${difference}`);
                }
                continue;
            }
            // An orbital diagram: its rows (`./orbitalDiagrams.ts`).
            const diagram = outside ? describeOrbitalDiagram(outside) : null;
            if (diagram) {
                for (const difference of orbitalDiagramDifferences(
                    want,
                    diagram,
                )) {
                    failures.push(`${when}: renders ${name}: ${difference}`);
                }
                continue;
            }
            // A statistics table: its columns (`./statisticsTables.ts`).
            const statistics = outside
                ? describeStatisticsTable(outside)
                : null;
            if (statistics) {
                for (const difference of statisticsTableDifferences(
                    want,
                    statistics,
                )) {
                    failures.push(`${when}: renders ${name}: ${difference}`);
                }
                continue;
            }
            const described = element
                ? describeDrawn(
                      element,
                      () => showsOfElement(flatDast, idx),
                      place?.graph,
                  )
                : outside?.name === "graph"
                  ? describeGraph(
                        outside.data?.props ?? {},
                        descriptionOf(flatDast, outside, showsOfElement),
                    )
                  : outside
                    ? describeCorrectness(flatDast, outside, showsOfElement)
                    : null;
            if (described === null) {
                failures.push(
                    outside
                        ? `${when}: renders ${name}: it is drawn as ${aKind(outside.name)} outside a graph, which has no description yet`
                        : `${when}: renders ${name}: it is not drawn (it is hidden, or inside something hidden)`,
                );
                continue;
            }
            for (const difference of rendersDifferences(want, described)) {
                failures.push(`${when}: renders ${name}: ${difference}`);
            }
        }
    }
    // What a reference is where the document doesn't have it, asked of the
    // core (`showReference`), the reference declared at the load: its
    // exact value.
    for (const r of expectation.references ?? []) {
        const what = `${when}: ${r.ref}${r.at ? ` at ${r.at}` : ""}`;
        const made = (await core.showReference(r.ref, r.at)).value;
        if (!valueMatches(r.value, made)) {
            failures.push(
                `${what} is ${describeMade(made)}, expected ${describeValue(r.value)}`,
            );
        }
    }
    // The document's variants, as a host is told of them.
    const { numVariants, variantNames, variant } = expectation;
    if (numVariants !== undefined && core.numVariants !== numVariants) {
        failures.push(
            `${when}: the document has ${core.numVariants} variants, expected ${numVariants}`,
        );
    }
    if (
        variantNames !== undefined &&
        JSON.stringify(core.variantNames) !== JSON.stringify(variantNames)
    ) {
        failures.push(
            `${when}: the variants are named ${JSON.stringify(core.variantNames)}, expected ${JSON.stringify(variantNames)}`,
        );
    }
    if (variant !== undefined) {
        const loaded =
            typeof variant === "string"
                ? core.variantNames[core.variantIndex - 1]
                : core.variantIndex;
        if (loaded !== variant) {
            failures.push(
                `${when}: variant ${JSON.stringify(loaded)} is loaded, expected ${JSON.stringify(variant)}`,
            );
        }
    }
    const unmatched = await diagnosticsInSource(core, doenetML, injected);
    const missing: ExpectedDiagnostic[] = [];
    for (const want of expectation.diagnostics ?? []) {
        // A diagnostic's `code` is a note of today's code: not compared.
        const i = unmatched.findIndex(
            (got) =>
                got.code !== CORE_FAULT &&
                got.level === want.level &&
                got.marks === want.marks &&
                (want.quotes ?? []).every((q) => got.message.includes(q)),
        );
        if (i === -1) missing.push(want);
        else unmatched.splice(i, 1);
    }
    for (const want of missing) {
        failures.push(
            `${when}: no ${want.level} at ${JSON.stringify(want.marks)}${want.quotes ? ` quoting ${JSON.stringify(want.quotes)}` : ""}`,
        );
    }
    for (const got of unmatched) {
        failures.push(
            `${when}: unexpected ${got.level} ${got.code} at ${JSON.stringify(got.marks)}: ${got.message}`,
        );
    }
    // Accessibility diagnostics only where the case asks: then every one,
    // by its level and the text it marks (its code is a note).
    if (expectation.accessibility !== undefined) {
        const reported = await accessibilityInSource(core, doenetML, injected);
        const notFound: ExpectedAccessibility[] = [];
        for (const want of expectation.accessibility) {
            const i = reported.findIndex(
                (got) => got.level === want.level && got.marks === want.marks,
            );
            if (i === -1) notFound.push(want);
            else reported.splice(i, 1);
        }
        for (const want of notFound) {
            failures.push(
                `${when}: no accessibility level ${want.level} at ${JSON.stringify(want.marks)}`,
            );
        }
        for (const got of reported) {
            failures.push(
                `${when}: unexpected accessibility level ${got.level} ${got.code} at ${JSON.stringify(got.marks)}: ${got.message}`,
            );
        }
    }
    return failures;
}

/** What differs on `core`, loaded from `savedState`, from the core that
 * saved it, whose flat DAST was `before`: its flat DAST, element by
 * element, and the state it saves (exit criterion 4). */
export async function roundTrip(
    core: HeadlessCore,
    before: HeadlessFlatDast,
    savedState: unknown,
    when: string,
): Promise<string[]> {
    const failures: string[] = [];
    const after = await core.getFlatDast();
    const [was, now] = [drawnTree(before), drawnTree(after)];
    const difference = firstDifference(was, now, "the document");
    if (difference) failures.push(`${when}: ${difference}`);
    // Whether the save was made by a submission (`onSubmission`) says what
    // made the report, not what the document holds: a reload made by no
    // submission saves it false.
    const state = (s: unknown) =>
        s && typeof s === "object"
            ? JSON.stringify({ ...(s as object), onSubmission: undefined })
            : JSON.stringify(s);
    const again = await core.serializeState();
    if (state(again) !== state(savedState)) {
        failures.push(
            `${when}: it saves ${JSON.stringify(again)}, was saved as ${JSON.stringify(savedState)}`,
        );
    }
    return failures;
}

/** What a document draws, as a renderer walks it from the root: each
 * element with its name and props and what it holds, its ids left out (a
 * reload may number them anew). A section's title isn't among its children:
 * its `title` is the id of the title's element (`titleOf`), which is walked
 * before them. */
type Drawn = string | { element: string; props: unknown; children: Drawn[] };

function drawnTree(flat: HeadlessFlatDast): Drawn[] {
    const seen = new Set<number>();
    const walk = (children: unknown[]): Drawn[] =>
        children.flatMap((child): Drawn[] => {
            if (typeof child === "string") return [child];
            const id = (child as { id?: number } | null)?.id;
            if (id === undefined || seen.has(id)) return [];
            const e = flat.elements[id];
            if (!e) return [];
            seen.add(id);
            if (e.type === "error") {
                return [{ element: "error", props: e.message, children: [] }];
            }
            const title = titleOf(e.data.props);
            return [
                {
                    element: e.name,
                    props: withoutIds(e.data.props),
                    children: walk([
                        ...(title === null ? [] : [{ id: title }]),
                        ...(e.children ?? []),
                    ]),
                },
            ];
        });
    return walk(flat.children ?? []);
}

/** The id of the element of a section's, a table's, a hint's or a document's
 * title, or null: the JavaScript core sends some titles as text. */
function titleOf(props: unknown): number | null {
    const title = (props as { title?: unknown } | null | undefined)?.title;
    return typeof title === "number" ? title : null;
}

/** `props` without those that hold another element's id (a label's
 * `labelElementId`, a `title` by its id), which a reload may number anew, as
 * it does the elements' own. */
function withoutIds(props: unknown): unknown {
    if (!props || typeof props !== "object") return props;
    return Object.fromEntries(
        Object.entries(props).filter(
            ([key]) =>
                !key.endsWith("ElementId") &&
                !(key === "title" && titleOf(props) !== null),
        ),
    );
}

/** Where `now` first differs from `was`, both drawn at `where`, or null. */
function firstDifference(
    was: Drawn[],
    now: Drawn[],
    where: string,
): string | null {
    for (let i = 0; i < Math.max(was.length, now.length); i++) {
        const [a, b] = [was[i], now[i]];
        if (JSON.stringify(a) === JSON.stringify(b)) continue;
        const at = `${where}'s child ${i + 1}`;
        if (
            typeof a === "object" &&
            typeof b === "object" &&
            a.element === b.element &&
            JSON.stringify(a.props) === JSON.stringify(b.props)
        ) {
            return firstDifference(
                a.children,
                b.children,
                `<${a.element}> (${at})`,
            );
        }
        return `${at} is ${b === undefined ? "gone" : JSON.stringify(b)}, was ${a === undefined ? "absent" : JSON.stringify(a)}`;
    }
    return null;
}

/** The component a step names, from the document's root, or among what a
 * graph draws (`g/point[2]`, `./drawnPaths.ts`). */
async function resolve(
    core: HeadlessCore,
    name: string,
): Promise<{ componentIdx: number; componentType: string }> {
    if (!name.includes("/")) {
        const resolved = await core.resolvePath(name);
        if (resolved.status !== "resolved") {
            throw Error(`"${name}" does not resolve: ${resolved.status}`);
        }
        return resolved.component;
    }
    const drawn = await resolveName(core, name);
    if (drawn.status === "failed") throw Error(`"${name}": ${drawn.why}`);
    const { component, graphIdx } = drawn;
    // The cells core takes an action on a component it has given out, by a
    // path or as a child, as this one is given out by the graph. An entry of a
    // list is no component on the JavaScript core, and is no child there. One
    // not found among the children isn't an error here: the action itself then
    // says that the core has no such component. A core that throws as its
    // children are read does fail the step.
    if (graphIdx !== undefined) {
        await isBelow(core, graphIdx, component.componentIdx);
    }
    return component;
}

/** Throws unless `to` is where a reader's drag of the whole vector
 * `componentIdx` can end: its renderer moves the arrow rigidly, so the
 * tail and head it sends keep the displacement drawn now. A vector not
 * drawn, or drawn at a coordinate that isn't a number, isn't checked. */
async function checkRigid(
    core: HeadlessCore,
    componentIdx: number,
    to: number[] | number[][],
): Promise<void> {
    const element = elementInGraph(await core.getFlatDast(), componentIdx);
    if (!element) return;
    const drawn = describeDrawn(element);
    if (drawn.kind !== "vector" || !("tail" in drawn)) return;
    const [toTail, toHead] = to as number[][];
    if (!Array.isArray(toTail) || !Array.isArray(toHead)) return;
    const { tail, head } = drawn;
    if (
        tail.length !== toTail.length ||
        head.length !== toHead.length ||
        [...tail, ...head].some((c) => c === null)
    ) {
        return;
    }
    const moved = (i: number) => [toTail[i] - tail[i]!, toHead[i] - head[i]!];
    if (
        tail.some((_, i) => {
            const [byTail, byHead] = moved(i);
            return (
                Math.abs(byTail - byHead) >
                1e-9 * Math.max(1, Math.abs(byTail), Math.abs(byHead))
            );
        })
    ) {
        throw Error(
            `a whole vector is dragged rigidly: from tail ${JSON.stringify(tail)} and head ${JSON.stringify(head)}, its tail and head can't end at ${JSON.stringify(to)}`,
        );
    }
}

/** Throws unless a drag of the whole shape `componentIdx` (a polygon or
 * one of its kinds, a polyline, a segment, a line, a ray) to `to` is one its
 * renderer can send: as a vector's (`checkRigid`), the renderer moves every
 * vertex or endpoint drawn (a line's two points, a ray's endpoint and the
 * point it goes through) by the same amount and
 * sends each, so `to` has one point per vertex, each moved as the first
 * is. A shape not drawn, or drawn with a coordinate that isn't a number,
 * isn't checked. */
async function checkTranslation(
    core: HeadlessCore,
    componentIdx: number,
    to: number[] | number[][],
): Promise<void> {
    const element = elementInGraph(await core.getFlatDast(), componentIdx);
    if (!element) return;
    const drawn = describeDrawn(element);
    const from =
        "vertices" in drawn
            ? drawn.vertices
            : "endpoints" in drawn
              ? drawn.endpoints
              : drawn.kind === "line"
                ? drawn.points
                : drawn.kind === "ray"
                  ? [drawn.endpoint, drawn.through]
                  : undefined;
    if (!from || !Array.isArray(to) || !to.every((v) => isPoint(v))) return;
    const points = to as number[][];
    const what =
        "endpoints" in drawn
            ? "endpoints"
            : drawn.kind === "line" || drawn.kind === "ray"
              ? "points"
              : "vertices";
    if (points.length !== from.length) {
        throw Error(
            `a whole <${drawn.kind}> drawn with ${from.length} ${what} is dragged to ${from.length} points, not ${points.length}`,
        );
    }
    if (
        from.some(
            (v, i) =>
                v.some((c) => c === null) || v.length !== points[i].length,
        )
    ) {
        return;
    }
    const by = (i: number, j: number) => points[i][j] - from[i][j]!;
    if (
        points.some((v, i) =>
            v.some(
                (_, j) =>
                    Math.abs(by(i, j) - by(0, j)) >
                    1e-9 * Math.max(1, Math.abs(by(i, j)), Math.abs(by(0, j))),
            ),
        )
    ) {
        throw Error(
            `a whole <${drawn.kind}> is dragged rigidly: from ${JSON.stringify(from)}, its ${what} can't end at ${JSON.stringify(to)}`,
        );
    }
}

/** Throws unless the shape `componentIdx` is drawn with a vertex
 * `vertex` (from 1) for a reader to drag: its renderer draws a handle on
 * each vertex it draws, and none beyond. A shape not drawn isn't checked. */
async function checkVertex(
    core: HeadlessCore,
    componentIdx: number,
    vertex: number,
): Promise<void> {
    const element = elementInGraph(await core.getFlatDast(), componentIdx);
    if (!element) return;
    const drawn = describeDrawn(element);
    if (!("vertices" in drawn)) return;
    if (vertex > drawn.vertices.length) {
        throw Error(
            `a <${drawn.kind}> drawn with ${drawn.vertices.length} vertices has no vertex ${vertex} to drag`,
        );
    }
    // A cobweb draws a handle on its last vertex alone.
    if (drawn.kind === "cobwebPolyline" && vertex !== drawn.vertices.length) {
        throw Error(
            `a <cobwebPolyline> drawn with ${drawn.vertices.length} vertices has a handle on the last alone, not on vertex ${vertex}`,
        );
    }
}

/** Throws unless the curve `componentIdx` is drawn with the handle `part`
 * names (`curveDrag`): a point it goes through, or a control of one that a
 * reader can drag (`controlHandles`). A curve not drawn isn't checked. */
async function checkCurveHandle(
    core: HeadlessCore,
    componentIdx: number,
    part: DragPart | number | [number, number] | undefined,
): Promise<void> {
    const element = elementInGraph(await core.getFlatDast(), componentIdx);
    if (!element) return;
    const drawn = describeDrawn(element);
    if (!("handles" in drawn)) return;
    const { handles } = drawn;
    if (!handles) {
        throw Error("a curve that isn't drawn through points has none to drag");
    }
    const point = Array.isArray(part) ? part[0] : part;
    if (typeof point === "number" && point > handles.length) {
        throw Error(
            `a curve drawn through ${handles.length} points has no point ${point} to drag`,
        );
    }
    if (Array.isArray(part)) {
        const side = part[1] === 1 ? "previous" : "next";
        const handle = handles[part[0] - 1];
        if (handle !== "both" && handle !== side) {
            throw Error(
                `point ${part[0]} of the curve is drawn with no handle for its control toward the ${side} point (its handles: ${handle})`,
            );
        }
    }
}

/** The steps that type into, set or choose in an input: on an `<answer>`, they act
 * on the answer's own input (`answersOwnInput`). */
const TYPED_INTO = new Set<string>([
    "typeMath",
    "editMath",
    "typeText",
    "editText",
    "setBoolean",
    "choose",
    ...RESIZE_STEPS,
]);

/** The one input inside the answer `answerIdx`: the input the answer adds,
 * which has no name, or the one written in it, found among the answer's
 * children and theirs (`getChildren`, on both cores). An input's own
 * children (a choice input's choices) aren't looked into. Throws when the
 * answer has no input, or more than one, which a step can't choose
 * between. */
export async function answersOwnInput(
    core: HeadlessCore,
    answerIdx: number,
    name: string,
): Promise<{ componentIdx: number; componentType: string }> {
    const inputs: { componentIdx: number; componentType: string }[] = [];
    const seen = new Set<number>([answerIdx]);
    const walk = async (componentIdx: number) => {
        for (const child of await core.getChildren(componentIdx)) {
            if (seen.has(child.componentIdx)) continue;
            seen.add(child.componentIdx);
            if (/Input$/.test(child.componentType)) {
                inputs.push(child);
            } else {
                await walk(child.componentIdx);
            }
        }
    };
    await walk(answerIdx);
    if (inputs.length !== 1) {
        throw Error(
            `the answer "${name}" has ${inputs.length === 0 ? "no input" : `${inputs.length} inputs`}: a step into its own input needs exactly one`,
        );
    }
    return inputs[0];
}

/** Reach the component `target` from `from` by reading children
 * (`getChildren`), as `answersOwnInput` reaches an answer's input: a core may
 * take an action only on a component a path or a children read named to it,
 * as the cells core's does, and one found in the flat DAST wasn't. Throws
 * when it isn't below `from`. */
async function reachByChildren(
    core: HeadlessCore,
    from: number,
    target: number,
): Promise<void> {
    if (!(await isBelow(core, from, target))) {
        throw Error(`component ${target} isn't below component ${from}`);
    }
}

/** Whether `target` is below `from`, found by reading children. */
async function isBelow(
    core: HeadlessCore,
    from: number,
    target: number,
): Promise<boolean> {
    const seen = new Set<number>([from]);
    const toRead = [from];
    for (let next = toRead.pop(); next !== undefined; next = toRead.pop()) {
        for (const { componentIdx } of await core.getChildren(next)) {
            if (componentIdx === target) return true;
            if (seen.has(componentIdx)) continue;
            seen.add(componentIdx);
            toRead.push(componentIdx);
        }
    }
    return false;
}

/** The input `componentIdx` as drawn, for a step into one of its boxes or a
 * press of its size controls; `null` when it isn't. No viewer draws a
 * matrix input or a fraction input in a graph, though the cells core sends
 * one there. */
function inputDrawn(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
): HeadlessFlatDastElement | null {
    const input = elementDrawn(flatDast, componentIdx);
    return input !== null &&
        BOXED_INPUTS.has(input.name) &&
        elementInGraph(flatDast, componentIdx) !== null
        ? null
        : input;
}

/** The component of the box `box` of the input `componentIdx`, which the
 * step calls `name`, given out as the input's child (`reachByChildren`).
 * Throws where a reader finds no such box. */
async function reachBox(
    core: HeadlessCore,
    componentIdx: number,
    name: string,
    box: InputBox,
): Promise<number> {
    const flatDast = await core.getFlatDast();
    const input = inputDrawn(flatDast, componentIdx);
    const boxIdx = inputBox(flatDast, input, name, box);
    await reachByChildren(core, componentIdx, boxIdx);
    return boxIdx;
}

/** The box of the pretzel `componentIdx` drawn beside the statement that
 * shows `beside` (read as `shows` is, whitespace ignored): the boxes have no
 * names, and which place a problem is drawn at is drawn at random, so a
 * step finds its box as a reader does. The JavaScript core sends a pretzel's
 * children in the order drawn, each problem's answer, box (a `textInput`)
 * and statement; the cells core names them by element id in `places`.
 * Throws when it is no pretzel drawn now, or when no box, or more than one,
 * is beside such a statement. */
export function pretzelBox(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
    componentType: string,
    name: string,
    beside: string,
): { componentIdx: number; componentType: string } {
    if (componentType !== "pretzel") {
        throw Error(
            `"${name}" is a <${componentType}>: only a pretzel has boxes beside statements`,
        );
    }
    const pretzel = elementDrawn(flatDast, componentIdx);
    if (pretzel === null) {
        throw Error(`can't type into "${name}": it isn't drawn`);
    }
    const elementAt = (id: unknown): HeadlessFlatDastElement | null => {
        const element = typeof id === "number" ? flatDast.elements[id] : null;
        return element?.type === "element"
            ? (element as HeadlessFlatDastElement)
            : null;
    };
    const boxes: { box: HeadlessFlatDastElement; statement: number }[] = [];
    const places = (pretzel.data?.props as Record<string, unknown> | undefined)
        ?.places;
    if (Array.isArray(places)) {
        for (const { response, statement } of places) {
            const box = elementAt(response);
            if (box !== null && typeof statement === "number") {
                boxes.push({ box, statement });
            }
        }
    } else {
        const ids = pretzel.children.flatMap((c) =>
            typeof c === "string" ? [] : [c.id],
        );
        for (const [i, id] of ids.entries()) {
            const box = elementAt(id);
            if (box?.name === "textInput" && i + 1 < ids.length) {
                boxes.push({ box, statement: ids[i + 1] });
            }
        }
    }
    const found = boxes.filter(
        ({ statement }) =>
            canonicalShows(showsOfElement(flatDast, statement)) ===
            canonicalShows(beside),
    );
    if (found.length !== 1) {
        throw Error(
            `the pretzel "${name}" draws ${found.length === 0 ? "no box" : `${found.length} boxes`} beside a statement that shows ${JSON.stringify(beside)}`,
        );
    }
    const { box } = found[0];
    return { componentIdx: box.data!.id, componentType: box.name };
}

/** Throw unless `componentIdx` is a spreadsheet drawn now as a grid, and
 * `cell` is a cell of it drawn (in the grid, not in a hidden row or
 * column), one a reader could click into. Whether the core takes an edit to a cell drawn
 * fixed is the core's to decide, as a drag of a fixed point is: the step
 * sends it, and the case checks what is drawn after it. */
async function checkTypeable(
    core: HeadlessCore,
    componentIdx: number,
    componentType: string,
    name: string,
    cell: string,
): Promise<void> {
    if (componentType !== "spreadsheet") {
        throw Error(
            `can't type into a cell of "${name}": a <${componentType}> is not a spreadsheet`,
        );
    }
    const flatDast = await core.getFlatDast();
    const element = elementDrawn(flatDast, componentIdx);
    if (element === null) {
        throw Error(`can't type into "${name}": it isn't drawn`);
    }
    const drawn =
        element.name === "spreadsheet"
            ? describeSpreadsheet(flatDast, element)
            : null;
    if (drawn === null) {
        throw Error(
            `can't type into "${name}": it isn't drawn as a spreadsheet's grid`,
        );
    }
    const { row, col } = cellPlace(cell);
    if (
        row > drawn.numRows ||
        col > drawn.numColumns ||
        drawn.hiddenRows.includes(row) ||
        drawn.hiddenColumns.includes(col)
    ) {
        throw Error(
            `can't type into ${cell} of "${name}": the cell isn't drawn`,
        );
    }
}

/** Throw unless a reader could make the click `step` names on what
 * `componentIdx` draws now: a division's heading is a button only when it
 * is collapsible, a solution whose `canBeClosed` is false ignores a click
 * that would close it, a hint the host hides isn't drawn, and a click
 * toggles, so it opens only what is closed and closes only what is open
 * (`division.tsx`, `section.tsx`, `solution.tsx`, `hint.tsx`, in both
 * viewers). */
async function checkDisclosable(
    core: HeadlessCore,
    componentIdx: number,
    what: "open" | "close",
    name: string,
): Promise<void> {
    const element = elementDrawn(await core.getFlatDast(), componentIdx);
    if (element === null) {
        throw Error(`can't ${what} "${name}": it isn't drawn`);
    }
    const props = (element.data?.props ?? {}) as Record<string, unknown>;
    if (SECTIONING.has(element.name) && props.collapsible !== true) {
        throw Error(
            `can't ${what} "${name}": a division that isn't collapsible has no heading to click`,
        );
    }
    if (
        SOLUTIONS.has(element.name) &&
        what === "close" &&
        props.canBeClosed === false
    ) {
        throw Error(`can't close "${name}": the solution can't be closed`);
    }
    if (element.name === "hint" && props.showHints === false) {
        throw Error(`can't ${what} "${name}": the host hides hints`);
    }
    // A reader's click toggles: on an open one it closes it, and on a
    // closed one it opens it.
    const isOpen = SECTIONING.has(element.name)
        ? props.open !== false
        : props.open === true;
    if (isOpen === (what === "open")) {
        throw Error(
            `can't ${what} "${name}": it is ${isOpen ? "open" : "closed"} already, and a click would ${isOpen ? "close" : "open"} it`,
        );
    }
}

/** Take `step`, one that acts on a component (not a `reload`, a
 * `load` or a `wait`), on `core`, as `coreName`'s renderer would. With `checkDrag`,
 * a drag of a whole vector or shape must be one its renderer can send
 * (`checkRigid`, `checkTranslation`), and a drag of one vertex must name
 * a vertex drawn (`checkVertex`), and a typed cell must be in a drawn
 * spreadsheet (`checkTypeable`); a run leaves them out once the core has
 * drawn something the case didn't claim, from which the case's step isn't
 * one a reader can make. */
export async function takeStep(
    core: HeadlessCore,
    coreName: CoreName,
    step: ComponentStep,
    checkDrag = true,
): Promise<void> {
    let { componentIdx: idx, componentType } = await resolve(core, step.name);
    if (componentType === "answer" && TYPED_INTO.has(step.do)) {
        ({ componentIdx: idx, componentType } = await answersOwnInput(
            core,
            idx,
            step.name,
        ));
    }
    if (RESIZE_STEPS.has(step.do)) {
        const input = inputDrawn(await core.getFlatDast(), idx);
        await core.dispatchAction(
            resizeAction(input, idx, step.name, step.do as Resize),
        );
        return;
    }
    if ("box" in step && step.box !== undefined) {
        idx = await reachBox(core, idx, step.name, step.box);
    } else if (
        (step.do === "typeMath" || step.do === "editMath") &&
        BOXED_INPUTS.has(componentType)
    ) {
        throw Error(
            `"${step.name}" is a <${componentType}>: a step that types into it needs a box`,
        );
    }
    if (step.do === "typeText" && step.beside !== undefined) {
        const pretzel = idx;
        ({ componentIdx: idx, componentType } = pretzelBox(
            await core.getFlatDast(),
            pretzel,
            componentType,
            step.name,
            step.beside,
        ));
        await reachByChildren(core, pretzel, idx);
    }
    if (
        checkDrag &&
        step.do === "drag" &&
        componentType === "vector" &&
        step.part === "whole"
    ) {
        await checkRigid(core, idx, step.to);
    }
    if (
        checkDrag &&
        step.do === "drag" &&
        step.part === undefined &&
        (componentType in VERTEX_DRAGS ||
            componentType === "lineSegment" ||
            componentType === "line" ||
            componentType === "equilibriumLine" ||
            componentType === "ray")
    ) {
        await checkTranslation(core, idx, step.to);
    }
    if (checkDrag && step.do === "drag" && typeof step.part === "number") {
        await checkVertex(core, idx, step.part);
    }
    if (checkDrag && step.do === "drag" && componentType === "curve") {
        await checkCurveHandle(core, idx, step.part);
    }
    if (step.do === "open" || step.do === "close") {
        await checkDisclosable(core, idx, step.do, step.name);
    }
    if (checkDrag && step.do === "click" && CLICK_TARGETS.has(componentType)) {
        // A reader can click it only where it is drawn as a button.
        const [problem] = drawnFieldsFailures(await core.getFlatDast(), idx, {
            clickable: true,
        });
        if (problem) {
            throw Error(`no click on the ${componentType}: ${problem}`);
        }
    }
    if (
        checkDrag &&
        step.do === "focus" &&
        CLICK_TARGETS.has(componentType) &&
        !isDrawnInGraph(await core.getFlatDast(), idx)
    ) {
        // The JavaScript renderer sends the focus of one only in a graph.
        throw Error(
            `no focus on the ${componentType}: it isn't drawn in a graph`,
        );
    }
    if (checkDrag && step.do === "typeCell") {
        await checkTypeable(core, idx, componentType, step.name, step.cell);
    }
    const places =
        step.do === "choose"
            ? await chosenPlaces(core, idx, componentType, step)
            : undefined;
    const actions = stepActions(
        coreName,
        step as SentStep,
        idx,
        componentType,
        places,
    );
    for (const action of actions) {
        await core.dispatchAction(action);
    }
}

/** Let `ms` milliseconds pass on `core`'s own clock. */
export async function wait(
    core: HeadlessCore,
    coreName: CoreName,
    ms: number,
): Promise<void> {
    if (!core.capabilities.clock || !core.advanceTime) {
        throw Error(`the ${coreName} core has no clock, so a case can't wait`);
    }
    await core.advanceTime(ms);
}

/** The seed of a case's `load`-th load in variant `variant` (ADR 0120,
 * A11): fixed, so the same case draws the same on every run, and another
 * for each load, so a new load still draws again (#3011). A core that
 * draws otherwise ignores it. A case with no variant loads variant 1. */
export function loadSeed(variant: number | undefined, load: number): number {
    return (variant ?? 1) * 1000 + load;
}

/** A new core of `coreName`, made by `made` with `options`, drawn with the
 * reader's style overrides `styleOverrides`, the host's, when there are
 * any. A core that doesn't draw them (`capabilities.styleOverrides`) is
 * let go, and this throws: a case with them can't run on it. It has the
 * host's language `locale`, English when there is none, and the
 * translations for it and for each `lang` the document writes. */
export async function createCore(
    made: HeadlessCoreFactory,
    coreName: CoreName,
    options: HeadlessCoreOptions,
    styleOverrides: CaseStyleOverrides | null | undefined,
    locale?: string,
): Promise<HeadlessCore> {
    const resources = catalogsFor(locale, options.doenetML);
    const core = await made.create({
        ...options,
        ...(styleOverrides ? { styleOverrides } : {}),
        ...(locale !== undefined || Object.keys(resources).length > 0
            ? { localeData: { locale: locale ?? "en", resources } }
            : {}),
    });
    if (styleOverrides && !core.capabilities.styleOverrides) {
        await core.terminate();
        throw Error(
            `the ${coreName} core takes no reader's style overrides, so a case can't load with them`,
        );
    }
    return core;
}

/** Give `core` the reader's style overrides `styleOverrides` (`null`
 * clears them), as a host gives a viewer new ones. */
export async function setStyleOverrides(
    core: HeadlessCore,
    coreName: CoreName,
    styleOverrides: CaseStyleOverrides | null,
): Promise<void> {
    if (!core.capabilities.styleOverrides || !core.setStyleOverrides) {
        throw Error(
            `the ${coreName} core takes no reader's style overrides, so a case can't change them`,
        );
    }
    await core.setStyleOverrides(styleOverrides);
}

/** Leave each input named in `edited`, one with an edit typed and not
 * entered, as a renderer does: its `updateValue`, with nothing typed. An
 * input that doesn't resolve now (one withheld) can't be left, and is
 * passed over. What fails, as sentences. */
export async function enterEdits(
    core: HeadlessCore,
    edited: Iterable<{ name: string; box?: InputBox }>,
): Promise<string[]> {
    const failures: string[] = [];
    for (const { name, box } of edited) {
        let input: { componentIdx: number; componentType: string };
        try {
            input = await resolve(core, name);
            if (input.componentType === "answer") {
                input = await answersOwnInput(core, input.componentIdx, name);
            }
            if (box !== undefined) {
                input.componentIdx = await reachBox(
                    core,
                    input.componentIdx,
                    name,
                    box,
                );
            }
        } catch {
            continue;
        }
        try {
            await core.dispatchAction({
                componentIdx: input.componentIdx,
                actionName: "updateValue",
            });
        } catch (e) {
            failures.push(`leaving ${name}: ${e}`);
        }
    }
    return failures;
}

/** The inputs that may hold an edit not entered, by the name a step gave and,
 * in a matrix input or a fraction input, the box. */
export class Edits {
    private readonly inputs = new Map<
        string,
        { name: string; box?: InputBox }
    >();
    add(name: string, box?: InputBox) {
        this.inputs.set(JSON.stringify([name, box]), { name, box });
    }
    delete(name: string, box?: InputBox) {
        this.inputs.delete(JSON.stringify([name, box]));
    }
    clear() {
        this.inputs.clear();
    }
    get size() {
        return this.inputs.size;
    }
    [Symbol.iterator]() {
        return this.inputs.values();
    }
}

/** The input a click on `name` types in without entering: an
 * `<updateValue>` whose target is written `$input.immediateValue`; null for
 * anything else. */
function typedByClick(doenetML: string, name: string): string | null {
    for (const [tag] of doenetML.matchAll(/<updateValue\b[^>]*>/g)) {
        if (/\bname="([^"]*)"/.exec(tag)?.[1] !== name) continue;
        const target = /\btarget="\$(\w+)\.immediateValue"/.exec(tag);
        return target?.[1] ?? null;
    }
    return null;
}

/** The reference checks made while each DoenetML is loaded: the case's
 * from the start, then a new one at each `load` step. */
export function referenceSites(c: RunnableCase): ReferenceSite[][] {
    const segments: ReferenceSite[][] = [[...(c.expect.references ?? [])]];
    for (const step of c.steps ?? []) {
        if (step.do === "load") segments.push([]);
        segments[segments.length - 1].push(...(step.expect.references ?? []));
    }
    return segments;
}

/** `doenetML` as the core loads it: as written, the reference checks
 * declared to the core (`showReference`), not written in. */
function asWritten(doenetML: string): InjectedSource {
    return {
        doenetML,
        paths: new Map(),
        toOriginal: (offset) => offset,
        injectedStart: (offset) => offset,
    };
}

/** Every failure of `c` on `coreName`, in order; none when it passes. */
export async function runCase(
    c: RunnableCase,
    coreName: CoreName,
): Promise<string[]> {
    const made = await headlessFactory(coreName);
    const failures: string[] = [];
    for (const variant of c.variants ?? [undefined]) {
        const v = variant === undefined ? "" : ` (variant ${variant})`;
        // The failures before this variant's.
        const before = failures.length;
        // The values each `«name»` stands for, in this variant.
        const bound = new Map<string, string>();
        // The DoenetML loaded now: the case's, or a `load` step's; and that
        // DoenetML with the reference checks made while it is loaded
        // written in, which is what the core loads.
        const sites = referenceSites(c);
        let segment = 0;
        let doenetML = c.doenetML;
        let injected: InjectedSource;
        // The variant loaded now: the case's, or a `load` step's.
        let current = variant;
        // How many loads the case has made, the reloads not counted: each
        // load's seed (`loadSeed`).
        let loads = 1;
        // The reader's style overrides the host gives now: the case's, or
        // the last a `setStyleOverrides` step set.
        let overrides: CaseStyleOverrides | null | undefined = c.styleOverrides;
        let core: HeadlessCore;
        try {
            injected = asWritten(doenetML);
            core = await createCore(
                made,
                coreName,
                {
                    doenetML,
                    variantIndex: variant,
                    flags: c.flags,
                    references: sites[segment],
                    seed: loadSeed(variant, loads),
                },
                overrides,
                c.locale,
            );
        } catch (e) {
            failures.push(`does not load${v}: ${e}`);
            continue;
        }
        try {
            // A core that throws while it is read is a failure of the case,
            // as a step that throws is.
            try {
                failures.push(
                    ...(await check(
                        core,
                        doenetML,
                        injected,
                        c.expect,
                        `after the load${v}`,
                        bound,
                    )),
                );
            } catch (e) {
                failures.push(`after the load${v}: ${e}`);
                continue;
            }
            // The inputs that may hold an edit typed and not entered,
            // which a reload enters (SAVING-2.4): the round trip leaves
            // them first. Leaving one with no edit changes nothing.
            const edited = new Edits();
            // A step that writes no diagnostics has the load's.
            const diagnostics = expectedDiagnostics(c);
            for (const [i, step] of (c.steps ?? []).entries()) {
                const when = `after step ${i + 1} (${step.do})${v}`;
                if (step.do === "editMath" || step.do === "editText") {
                    edited.add(step.name, "box" in step ? step.box : undefined);
                } else if (step.do === "typeMath" || step.do === "typeText") {
                    edited.delete(
                        step.name,
                        "box" in step ? step.box : undefined,
                    );
                } else if (step.do === "click") {
                    const typedIn = typedByClick(doenetML, step.name);
                    if (typedIn !== null) edited.add(typedIn);
                } else if (step.do === "reload" || step.do === "load") {
                    edited.clear();
                }
                try {
                    if (step.do === "reload") {
                        const savedState = await core.serializeState();
                        await core.terminate();
                        core = await createCore(
                            made,
                            coreName,
                            {
                                doenetML,
                                variantIndex: current,
                                flags: c.flags,
                                savedState,
                                references: sites[segment],
                                seed: loadSeed(current, loads),
                            },
                            overrides,
                            c.locale,
                        );
                    } else if (step.do === "load") {
                        await core.terminate();
                        doenetML = step.doenetML ?? c.doenetML;
                        injected = asWritten(doenetML);
                        core = await createCore(
                            made,
                            coreName,
                            {
                                doenetML,
                                variantIndex: (current =
                                    step.variant ?? current),
                                flags: c.flags,
                                references: sites[++segment],
                                seed: loadSeed(current, ++loads),
                            },
                            overrides,
                            c.locale,
                        );
                    } else if (step.do === "wait") {
                        await wait(core, coreName, step.ms);
                    } else if (step.do === "setStyleOverrides") {
                        await setStyleOverrides(
                            core,
                            coreName,
                            step.styleOverrides,
                        );
                        overrides = step.styleOverrides;
                    } else {
                        await takeStep(
                            core,
                            coreName,
                            step,
                            failures.length === before,
                        );
                    }
                } catch (e) {
                    failures.push(`${when}: ${e}`);
                    break;
                }
                failures.push(
                    ...(await check(
                        core,
                        doenetML,
                        injected,
                        { ...step.expect, diagnostics: diagnostics[i] },
                        when,
                        bound,
                    )),
                );
            }
            // The round trip starts from the state the case ends in, or,
            // when a step threw, the state after the last step taken: a
            // step that can't be taken leaves what came before it to save
            // (exit criterion 4).
            if (coreName === "cells") {
                const when = `after a save and reload${v}`;
                try {
                    const savedState = await core.serializeState();
                    // An edit typed and not entered is entered at the
                    // reload, as leaving its input enters it (SAVING-2.4):
                    // the reload is compared with this document after each
                    // such input is left, and the state it then saves.
                    const entered = await enterEdits(core, edited);
                    const before = await core.getFlatDast();
                    const expected =
                        edited.size === 0
                            ? savedState
                            : await core.serializeState();
                    await core.terminate();
                    core = await createCore(
                        made,
                        coreName,
                        {
                            doenetML,
                            variantIndex: current,
                            flags: c.flags,
                            savedState,
                            references: sites[segment],
                            seed: loadSeed(current, loads),
                        },
                        overrides,
                        c.locale,
                    );
                    failures.push(
                        ...entered.map((e) => `${when}: ${e}`),
                        ...(await roundTrip(core, before, expected, when)),
                    );
                } catch (e) {
                    failures.push(`${when}: ${e}`);
                }
            }
        } finally {
            await core.terminate();
        }
    }
    return failures;
}
