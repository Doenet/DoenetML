/**
 * Click-to-navigate between the DoenetML source and its rendering: which
 * source range a Cmd/Ctrl+click reports, and which element a source offset
 * scrolls to. Both viewers import it from here, so both navigate alike.
 */
export * from "./utils/sourceNavigation";
export type { SourcePosition } from "./utils/sourcePosition";
