/**
 * A range in the DoenetML source, as the parser reports it: the start and end
 * of a node, each as a 1-based line and column plus a 0-based offset.
 *
 * Kept in a module of its own, apart from `DocViewer.tsx`, so that a type
 * which names it (the editor's `EditorEmbeddedViewerProps`, say) does not
 * pull in the viewer's implementation. `DocViewer.tsx` re-exports it.
 */
export type SourcePosition = {
    start: { line: number; column: number; offset: number };
    end: { line: number; column: number; offset: number };
};
