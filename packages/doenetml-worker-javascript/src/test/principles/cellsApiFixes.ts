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
export type CellsApiFix = { ref: string; why: string };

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
};

/** The key of a case in `CELLS_API_FIXES`. */
export function fixKey(file: string, name: string): string {
    return `${file}: ${name}`;
}
