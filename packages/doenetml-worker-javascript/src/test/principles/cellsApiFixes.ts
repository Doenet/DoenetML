/**
 * The cases the cells core fails and passes through the core API
 * (`cellsApi`, ADR 0120's migration step 4), on purpose: the API keeps a
 * principle the cells worker's path breaks. `cases.test.ts` judges
 * `cellsApi` by the cells core's expected failures (`judgedAs`), except
 * for a case listed here, which must pass on `cellsApi`.
 *
 * An entry is keyed by the case's file and name, as `cases.test.ts` names
 * them, and names the issue of the cells core's marker (`ref`) and why the
 * API passes. It is wrong, and its test fails, when the case stops passing
 * on `cellsApi`, when the cells core's marker is gone or names another
 * issue, or when no case has its key. When the adapter becomes the cells
 * `HeadlessCore` (migration step 7), the cells marker goes, and this list
 * with it.
 */
import type { NamedFailure } from "./namedFailures";

export type CellsApiFix = { ref: string; why: string };

/**
 * The cases the cells core passes and fails through the core API: the
 * API's own gaps, where the cells worker's path keeps a principle the API
 * doesn't yet. `cases.test.ts` judges `cellsApi` by the entry here, as an
 * expected failure (`ref`, `reason`, `fails`), in place of the cells core's
 * list. An entry is keyed as `CELLS_API_FIXES` is, and is wrong, and its
 * test fails, when the case passes on `cellsApi` or fails in a way `fails`
 * doesn't name, or when no case has its key. It goes when the API closes
 * the gap.
 */
export const CELLS_API_GAPS: Record<string, NamedFailure> = {
    "tags/vector.md: vectors written from each other's parts": {
        ref: "#3369",
        reason: "a drag of one end of a vector written with its tail and displacement keeps the displacement, not the other end",
        fails: ["renders v: head is", "renders w: head is"],
    },
    "tags/vector.md: an end dragged alone keeps the other end, in a vector written with its displacement":
        {
            ref: "#3369",
            reason: "a drag of one end of a vector written with its displacement keeps the displacement, not the other end",
            fails: [
                "renders td: head is",
                "renders hd: tail is",
                "$td.displacement is",
                "$hd.displacement is",
            ],
        },
};

export const CELLS_API_FIXES: Record<string, CellsApiFix> = {
    "principles/interaction.md: a drag never leaves a value that isn't a number":
        {
            ref: "#3163",
            why: "a request on a held cell is refused whole, so the segment's drag through the fixed point A moves nothing, where the bridge's point group moves B",
        },
};

/** The key of a case in `CELLS_API_FIXES`. */
export function fixKey(file: string, name: string): string {
    return `${file}: ${name}`;
}
