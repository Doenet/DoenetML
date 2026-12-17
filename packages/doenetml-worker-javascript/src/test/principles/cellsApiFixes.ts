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
    "principles/interaction.md: a whole vector with a fixed end doesn't move": {
        ref: "#3369",
        reason: "a whole drag writes the head where the tail, written from a fixed point, is refused, so the vector deforms",
        fails: [
            "after step 1 (drag): renders B: coords is",
            "after step 1 (drag): renders v: head is",
        ],
    },
    "tags/vector.md: vectors written from each other's parts": {
        ref: "#3369",
        reason: "a drag of one end of a vector written with its tail and displacement keeps the displacement, not the other end",
        fails: ["renders v: head is", "renders w: head is"],
    },
    "tags/vector.md: a tail dragged alone keeps the head, but a point that extends the tail of a vector written with its displacement moves it whole":
        {
            ref: "#3369",
            reason: "a drag of the tail of a vector written with its displacement keeps the displacement, not the head",
            fails: ["after step 1 (drag): renders vd: head is"],
        },
    "tags/vector.md: an end dragged alone keeps the other end, in a vector written with its displacement":
        {
            ref: "#3369",
            reason: "a drag of one end of a vector written with its displacement keeps the displacement, not the other end",
            fails: [
                "renders d: head is",
                "$d.displacement is",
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
    "principles/references.md: a math from a conditionalContent whose every branch holds one math":
        {
            ref: "#3163",
            why: "the API's flat DAST is the core's own (ADR 0120, step 5), which reads only what the core renders, where the bridge reads the hidden branch's math.hide",
        },
    "tags/vector.md: a part written from another of the vector's own parts follows it":
        {
            ref: "#3433",
            why: "a request on the head writes the head, which is the tail, where the bridge's drag is refused",
        },
    "tags/vector.md: an end of a vector written from its own displacement moves when dragged":
        {
            ref: "#3443",
            why: "a request on the tail writes the tail, and the displacement with it, where the bridge's drag is refused",
        },
    "tags/vector.md: a whole vector with a constrained end moves by where that end lands":
        {
            ref: "#3434",
            why: "a drag of the tail alone writes the tail and nothing else, where the bridge moves the head by the constraint's correction",
        },
};

/** The key of a case in `CELLS_API_FIXES`. */
export function fixKey(file: string, name: string): string {
    return `${file}: ${name}`;
}
