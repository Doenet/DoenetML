/**
 * What the cells core is known not to send after a change, for
 * `./cellsUpdates.ts`: each case, by its file and name, with the
 * kinds of what a page misses (a property, `children`, or `new element`).
 * Take out what is fixed; add nothing: a new miss is a fault to fix.
 */
export const KNOWN_MISSED: Record<string, string[]> = {};
