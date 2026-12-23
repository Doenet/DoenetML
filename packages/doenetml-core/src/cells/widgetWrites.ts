/**
 * The widget edits a property request makes (ADR 0120, Decision 4, "Widget
 * edits become writes of the whole value"), where the property is not a
 * cell the core marks interactive under its own name: what a reader of
 * the prototype viewer types, picks, opens or turns.
 *
 * Each is the cells core's own write of it: a cell the core marks
 * interactive under another name (a division's `open` is its
 * `openState`), or the core's action that makes the edit (typing into a
 * text input is its `updateImmediateValue`, which writes the edit and
 * what it was typed over). So the meaning stays the core's; this table
 * only names it for the API, as `cells/actions.ts` did for renderer
 * actions, which it replaces.
 */
import type { CellsBridge } from "./bridge/bridge";
import { parsonsAuthoredPlace, parsonsBlocks } from "./bridge/items";
import { chosenAgain } from "./bridge/actions";
import type { RefusalReason } from "@doenet/cells-core/pkg/cells_wasm.js";

/** What a request for one widget property does. */
export type WidgetWrite =
    | {
          kind: "cells";
          pairs: [cell: number, value: number][];
          /** The cells are a point's coordinates, requested as a point
           * group (ADR 0006), so one the point is constrained by moves
           * with it. */
          points?: boolean;
      }
    | { kind: "act"; action: string; args: number[] }
    | { kind: "refused"; reason: RefusalReason };

/** A widget property: whether a consumer may request it now (with the
 * core's holds and the read-only flag checked by the caller), and the
 * write a value asks for. */
type Widget = {
    /** The prop of the component whose cells say whether it may be
     * written: writable when that prop is, and held when it is. None for
     * a property only the core's action writes (a page, an animation's
     * state), which is writable while the document is not read-only. */
    guard?: string;
    /** Only an element in a graph may be written: what a graph draws
     * there (a value's anchor). */
    inGraph?: boolean;
    write: (bridge: CellsBridge, c: number, value: unknown) => WidgetWrite;
};

const invalid: WidgetWrite = { kind: "refused", reason: "invalidValue" };

/** The one cell of prop `prop` of `c`. */
function cellOf(bridge: CellsBridge, c: number, prop: string): number {
    const [cell] = bridge.core.prop_cells(c, prop) as Uint32Array;
    return cell;
}

/** A boolean written to the cell of prop `prop`, as 1 or 0. */
function flagIn(prop: string): Widget {
    return {
        guard: prop,
        write: (bridge, c, value) =>
            typeof value === "boolean"
                ? {
                      kind: "cells",
                      pairs: [[cellOf(bridge, c, prop), value ? 1 : 0]],
                  }
                : invalid,
    };
}

/** A whole number at least 1, as a page or a place is. */
function place(value: unknown): number | undefined {
    return typeof value === "number" && Number.isInteger(value) && value >= 1
        ? value
        : undefined;
}

/** A whole number at least 0, as a place that may be none is. */
function placeOrNone(value: unknown): number | undefined {
    return typeof value === "number" && Number.isInteger(value) && value >= 0
        ? value
        : undefined;
}

/** Where a value in a graph is drawn, dragged there (the current core's
 * `moveText`, `moveMath`, `moveNumber`, `moveLabel`): its anchor, a point
 * (`anchorX`, `anchorY`), for every type that has one. Anchored at a
 * point (`anchor="$P"`), the drag moves the point. */
const ANCHOR: Widget = {
    guard: "anchorX",
    inGraph: true,
    write: (bridge, c, value) => {
        if (
            !Array.isArray(value) ||
            value.length !== 2 ||
            !value.every((v) => typeof v === "number" && Number.isFinite(v))
        ) {
            return invalid;
        }
        return {
            kind: "cells",
            pairs: [
                [cellOf(bridge, c, "anchorX"), value[0]],
                [cellOf(bridge, c, "anchorY"), value[1]],
            ],
            points: true,
        };
    },
};

/** A place a core action selects, from 1; 0 for none. */
function selects(action: string): Widget {
    return {
        write: (_bridge, _c, value) => {
            const index = placeOrNone(value);
            return index === undefined
                ? invalid
                : { kind: "act", action, args: [index] };
        },
    };
}

/** A Parsons problem's blocks, in the order written, each with the row of
 * the solution column it sits in (from 1; 0 for none) and its indent. */
function parsonsState(bridge: CellsBridge, c: number) {
    const value = (b: number, prop: string) =>
        bridge.table.value(cellOf(bridge, b, prop));
    return parsonsBlocks(bridge.table, c).map((b) => ({
        row: value(b, "solutionRow"),
        indent: value(b, "solutionIndent"),
    }));
}

/** A list of whole numbers, each at least 0. */
function places(value: unknown): number[] | undefined {
    if (!Array.isArray(value)) return undefined;
    const out = value.map(placeOrNone);
    return out.every((p) => p !== undefined) ? (out as number[]) : undefined;
}

/**
 * A student's arrangement of a Parsons problem's solution column, as the
 * core's `updateArrangement` takes it: its rows top to bottom, then as many
 * indents (the core ignores one that is no arrangement, and holds each
 * indent from 0 to `maxIndent`).
 *
 * `solutionOrder` is written in the places the blocks are shown in, from
 * 1 (0 for a row left empty), not the places they were written in, which
 * `readProperties` reads: the blocks are shuffled, and the viewer may not
 * learn the solution's order (ADR 0120, the visibility boundary). Each
 * block keeps its indent. `solutionIndents` writes the indents of the rows
 * as they are.
 */
const PARSONS: Record<string, Widget> = {
    solutionOrder: {
        write: (bridge, c, value) => {
            const shown = places(value);
            if (shown === undefined) return invalid;
            const authored = parsonsAuthoredPlace(bridge.table, c);
            const blocks = parsonsState(bridge, c);
            const order = shown.map((p) => (p === 0 ? 0 : authored(p)));
            // A place that names no block is no arrangement.
            if (order.some((k, i) => shown[i] !== 0 && k === 0)) {
                return invalid;
            }
            const indents = order.map((k) =>
                k === 0 ? 0 : blocks[k - 1].indent,
            );
            return {
                kind: "act",
                action: "updateArrangement",
                args: [...order, ...indents],
            };
        },
    },
    solutionIndents: {
        write: (bridge, c, value) => {
            if (
                !Array.isArray(value) ||
                !value.every((x) => typeof x === "number" && Number.isFinite(x))
            ) {
                return invalid;
            }
            const blocks = parsonsState(bridge, c);
            const order: number[] = value.map(() => 0);
            blocks.forEach(({ row }, k) => {
                if (row >= 1 && row <= order.length) order[row - 1] = k + 1;
            });
            return {
                kind: "act",
                action: "updateArrangement",
                args: [...order, ...(value as number[])],
            };
        },
    },
};

/** A division a reader opens and closes (ADR 0084): its `open` is its own
 * open state, which shows while it is collapsible. */
const DIVISION: Record<string, Widget> = { open: flagIn("openState") };

const WIDGETS: Record<string, Record<string, Widget>> = {
    // Typing: the edit, typed over the value it shows (#3277). Entering
    // it is a request for `value`.
    textInput: {
        immediateValue: {
            guard: "value",
            write: (bridge, _c, value) =>
                typeof value === "string"
                    ? {
                          kind: "act",
                          action: "updateImmediateValue",
                          args: [bridge.core.typed_text(value)],
                      }
                    : invalid,
        },
    },
    // The places chosen, from 1, in the order chosen: of an input that
    // selects one, the first (ADR 0077, amended); none is `[]`.
    choiceInput: {
        selectedIndices: {
            guard: "selectedIndex",
            write: (bridge, c, value) => {
                if (!Array.isArray(value)) return invalid;
                const places = value.map(place);
                if (!places.every((p) => p !== undefined)) return invalid;
                // The choice it has, chosen again, is no change (#3726).
                return chosenAgain(bridge.table, c, places as number[])
                    ? { kind: "cells", pairs: [] }
                    : {
                          kind: "act",
                          action: "updateSelectedIndices",
                          args: places as number[],
                      };
            },
        },
    },
    // The page shown, from 1, which the core holds to its pages.
    paginator: {
        currentPage: {
            write: (_bridge, _c, value) => {
                const page = place(value);
                return page === undefined
                    ? invalid
                    : { kind: "act", action: "setPage", args: [page] };
            },
        },
    },
    // Turned on from the value nearest its target's, or off (ADR 0116);
    // its steps come from `setTime`.
    animateFromSequence: {
        animationOn: {
            write: (_bridge, _c, value) =>
                typeof value === "boolean"
                    ? {
                          kind: "act",
                          action: value ? "startAnimation" : "stopAnimation",
                          args: [],
                      }
                    : invalid,
        },
    },
    // A number typed and entered; none (`null`) for an emptied input.
    // Not in the schema, which has no `numberInput`.
    numberInput: {
        value: {
            guard: "value",
            write: (bridge, c, value) =>
                value === null ||
                (typeof value === "number" && !Number.isNaN(value))
                    ? {
                          kind: "cells",
                          pairs: [[cellOf(bridge, c, "value"), value ?? NaN]],
                      }
                    : invalid,
        },
    },
    // The row and the box a student works on, which the diagram's own
    // edits act on.
    orbitalDiagramInput: {
        selectedRowIndex: selects("selectRow"),
        selectedBoxIndex: selects("selectBox"),
    },
    parsons: PARSONS,
    section: DIVISION,
    aside: DIVISION,
    proof: DIVISION,
};

/** The widget property `prop` of type `type`, if it is one. Any type
 * may have an `anchor`; one with no anchor cells is refused by its
 * guard. */
export function widgetOf(type: string, prop: string): Widget | undefined {
    return WIDGETS[type]?.[prop] ?? (prop === "anchor" ? ANCHOR : undefined);
}

/** The widget properties of type `type`, an `anchor` among them. */
export function widgetsOf(type: string): [string, Widget][] {
    return [...Object.entries(WIDGETS[type] ?? {}), ["anchor", ANCHOR]];
}
