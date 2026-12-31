/**
 * The flags a host sets on a DoenetML viewer.
 *
 * Moved here from `packages/doenetml-legacy/src/flags.ts`, which re-exports them, so
 * that every package can read the viewer's defaults (ADR 0120, migration
 * step 1). The core API takes only the flags that change how a document is
 * presented (`Flags` in `@doenet/doenetml-core`); the rest are the host's
 * wrapper's, and `autoSubmit` and `maxNumAttempts`, which change credit, are
 * the API's attempt options.
 */
export type DoenetMLFlags = {
    showCorrectness: boolean;
    readOnly: boolean;
    solutionDisplayMode:
        "button" | "buttonRequirePermission" | "displayed" | "none";
    showFeedback: boolean;
    showHints: boolean;
    allowLoadState: boolean;
    allowSaveState: boolean;
    saveRendererState: boolean;
    allowLocalState: boolean;
    allowSaveEvents: boolean;
    messageParent: boolean;
    autoSubmit: boolean;
    /**
     * A cap the host sets on how many times each answer can be submitted,
     * without editing the document. The author's `maxNumAttempts` still
     * applies when it is smaller; inside a `sectionWideCheckWork` container
     * the cap applies to that container's check-work button. `null` (the
     * default) means no cap. `null` rather than `Infinity` because flags are
     * sent to the iframe wrapper as JSON, which turns `Infinity` into `null`.
     */
    maxNumAttempts: number | null;
};

export const defaultFlags: DoenetMLFlags = {
    showCorrectness: true,
    readOnly: false,
    solutionDisplayMode: "button",
    showFeedback: true,
    showHints: true,
    allowLoadState: true,
    allowSaveState: true,
    saveRendererState: false,
    allowLocalState: false,
    allowSaveEvents: true,
    messageParent: false,
    autoSubmit: false,
    maxNumAttempts: null,
};
