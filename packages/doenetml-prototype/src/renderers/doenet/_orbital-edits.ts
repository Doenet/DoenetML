import type { OrbitalRow } from "./orbital-diagram";

/**
 * The edits an orbital diagram input's buttons make, as the edited whole
 * diagram the core API is asked for (ADR 0120's table): each as the
 * current core's action of its name does it, on the selected row (else
 * the top one) and the selected box (else the last one). The core
 * validates the diagram it is asked for; these only form it.
 */

/** A diagram's state: its rows, the first (the bottom one as drawn)
 * first, and its selection (each from 1; 0 for none). */
export type OrbitalState = {
    rows: OrbitalRow[];
    selectedRowIndex: number;
    selectedBoxIndex: number;
};

/** The most rows, boxes in a row and arrows in a box a diagram holds. */
const MAX_ROWS = 20;
const MAX_BOXES = 17;
const MAX_ARROWS = 3;

export type OrbitalEdit =
    | "addRow"
    | "removeRow"
    | "addBox"
    | "removeBox"
    | "addUpArrow"
    | "addDownArrow"
    | "removeArrow";

/** The row an edit changes, by its place in `rows` from 0: the selected
 * one, else the last (the top one as drawn). */
function activeRow({ rows, selectedRowIndex }: OrbitalState): number {
    return selectedRowIndex === 0
        ? rows.length - 1
        : Math.min(selectedRowIndex - 1, rows.length - 1);
}

/** The box an edit of the active row changes, from 0: the selected one,
 * else the last; none past the row's boxes. */
function activeBox(s: OrbitalState): number | undefined {
    const n = s.rows[activeRow(s)].boxes.length;
    if (s.selectedBoxIndex === 0) return n > 0 ? n - 1 : undefined;
    return s.selectedBoxIndex <= n ? s.selectedBoxIndex - 1 : undefined;
}

/** A copy of the rows, deep enough to edit one. */
function copy(rows: OrbitalRow[]): OrbitalRow[] {
    return rows.map((r) => ({
        orbitalText: r.orbitalText,
        boxes: [...r.boxes],
    }));
}

/** The state after `edit`. */
export function orbitalEdit(s: OrbitalState, edit: OrbitalEdit): OrbitalState {
    const rows = copy(s.rows);
    const k = activeRow(s);
    switch (edit) {
        case "addRow":
            if (rows.length < MAX_ROWS) {
                rows.push({ orbitalText: "", boxes: [] });
            }
            return { rows, selectedRowIndex: 0, selectedBoxIndex: 0 };
        case "removeRow":
            if (rows.length > 1) rows.splice(k, 1);
            return { rows, selectedRowIndex: 0, selectedBoxIndex: 0 };
        case "addBox":
            if (rows[k].boxes.length < MAX_BOXES) rows[k].boxes.push("");
            return {
                rows,
                selectedRowIndex: s.selectedRowIndex,
                selectedBoxIndex:
                    s.selectedRowIndex !== 0 ? 0 : s.selectedBoxIndex,
            };
        case "removeBox": {
            const b = activeBox(s);
            if (b !== undefined) rows[k].boxes.splice(b, 1);
            return {
                rows,
                selectedRowIndex: s.selectedRowIndex,
                selectedBoxIndex: 0,
            };
        }
        default: {
            const b = activeBox(s);
            if (b === undefined) return s;
            const arrows = rows[k].boxes[b];
            rows[k].boxes[b] =
                edit === "removeArrow"
                    ? arrows.slice(0, -1)
                    : arrows.length < MAX_ARROWS
                      ? arrows + (edit === "addUpArrow" ? "U" : "D")
                      : arrows;
            return { ...s, rows };
        }
    }
}

/** The state after the active row is named `text`. */
export function orbitalRename(s: OrbitalState, text: string): OrbitalState {
    const rows = copy(s.rows);
    rows[activeRow(s)].orbitalText = text;
    return { ...s, rows };
}
