/**
 * Click-to-navigate between the DoenetML source and its rendering, as
 * `DocViewer` does it (`utils/sourceNavigation.ts`): which source range a
 * Cmd/Ctrl+click reports, and which element a source offset scrolls to.
 * Another viewer a host mounts in the editor (`viewerComponent`) imports it
 * from here (`@doenet/doenetml/source-navigation.js`) so both viewers
 * navigate alike.
 */
export * from "./utils/sourceNavigation";
export type { SourcePosition } from "./Viewer/sourcePosition";
