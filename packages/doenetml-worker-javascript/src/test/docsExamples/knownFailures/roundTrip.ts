// The docs examples the cells core is known to fail (`./cells.ts`) whose
// save and reload, run all the same (`../docsExamples.ts`, exit criterion
// 4), gives another document, by `exampleKey`. Each entry names the issue
// and how the reload differs. A listed example whose reload comes back the
// same fails its test, so the entry is removed.
import type { KnownFailure } from "./knownFailure";

export const ROUND_TRIP_KNOWN_FAILURES: Record<string, KnownFailure> = {};
