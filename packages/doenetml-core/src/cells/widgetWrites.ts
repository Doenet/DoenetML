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
import type { CellsBridge } from "../../../doenetml-worker/src/cells/bridge";
import type { RefusalReason } from "@doenet/cells-core/pkg/cells_wasm.js";

/** What a request for one widget property does. */
export type WidgetWrite =
    | { kind: "cells"; pairs: [cell: number, value: number][] }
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
            write: (_bridge, _c, value) => {
                if (!Array.isArray(value)) return invalid;
                const places = value.map(place);
                return places.every((p) => p !== undefined)
                    ? {
                          kind: "act",
                          action: "updateSelectedIndices",
                          args: places as number[],
                      }
                    : invalid;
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
    section: DIVISION,
    aside: DIVISION,
    proof: DIVISION,
};

/** The widget property `prop` of type `type`, if it is one. */
export function widgetOf(type: string, prop: string): Widget | undefined {
    return WIDGETS[type]?.[prop];
}

/** The widget properties of type `type`. */
export function widgetsOf(type: string): [string, Widget][] {
    return Object.entries(WIDGETS[type] ?? {});
}
