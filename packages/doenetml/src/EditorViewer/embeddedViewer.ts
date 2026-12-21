import type { DiagnosticRecord, ReaderStyleOverrides } from "@doenet/utils";
import type { DoenetMLFlags } from "../flags";
import type { ResolvedTheme } from "../utils/theme";
import type { SourcePosition } from "../Viewer/sourcePosition";

/**
 * The props the editor (`EditorViewer`) hands the viewer it mounts beside the
 * code — `DocViewer` by default, or whatever component a host passes as
 * `viewerComponent` (the prototype's viewer on the cells core, for one).
 *
 * This is exactly what the editor passes today, no more: a viewer typed
 * against it can rely on every prop marked required being there. Each type is
 * one `DocViewer` accepts — `EditorViewer.tsx` checks at compile time that
 * `DocViewer` is a `React.ComponentType<EditorEmbeddedViewerProps>`, so the
 * two cannot drift apart. Where `DocViewer` takes a bare `Function`, the
 * argument is given here as `unknown` so a viewer with a narrower callback
 * type can still accept it.
 *
 * When the author presses "update", the viewer sees one of two things: a new
 * `doenetML` if the code changed, or, if only the rendered document was
 * interacted with, a remount (the editor bumps its React `key`) to start the
 * same source afresh. A viewer must handle a changed `doenetML` in place.
 *
 * This module imports types only, so naming it costs a host nothing at run
 * time and does not pull `DocViewer` in.
 */
export type EditorEmbeddedViewerProps = {
    /** The source to render: the last version the author asked to see. */
    doenetML: string;
    /**
     * The editor's flags, always all of them: correctness, feedback and hints
     * shown, solutions behind a button, no state loaded or saved, save events
     * on.
     */
    flags: DoenetMLFlags;
    activityId: string;
    /** Prefixed to every DOM id the viewer renders. */
    prefixForIds: string;
    attemptNumber: number;
    /**
     * Called with the variant the document generated, and the variants it
     * could generate, so the editor's variant picker can list them.
     */
    generatedVariantCallback: (data: unknown) => void;
    /** The variant the editor's picker has selected (1-based). */
    requestedVariantIndex: number;
    /**
     * Report the document's diagnostics, with the source they were computed
     * from, for the diagnostics panel and the squiggles in the code.
     */
    setDiagnosticsCallback: (
        diagnostics: DiagnosticRecord[],
        source: string,
    ) => void;
    /** Report the document's structure; the editor forwards it to its host. */
    documentStructureCallback: (data: unknown) => void;
    /** Called once if the viewer's core cannot be started (#1709). */
    coreStartFailedCallback?: Function;
    doenetViewerUrl?: string;
    doenetImagesUrl?: string;
    darkMode: ResolvedTheme;
    /** BCP-47 tag for the content's language; see `DocViewer`. */
    documentLocale?: string | null;
    /** BCP-47 tag for the chrome's language; see `DocViewer`. */
    uiLocale?: string | null;
    /** FTL catalogs keyed by locale, as the host passed them. */
    localeResources?: Record<string, string> | null;
    /**
     * Report the language the viewer resolved for its chrome and diagnostics
     * (an authored `<document lang>` included), so the editor's own chrome
     * and hover tooltips speak the same one.
     */
    resolvedUiLocaleCallback: (uiLocale: string) => void;
    styleOverrides?: ReaderStyleOverrides | null;
    showAnswerResponseButton: boolean;
    answerResponseCounts: Record<string, number>;
    fetchExternalDoenetML?: (arg: string) => Promise<string>;
    /** Ask the editor to scroll its code to this source offset. */
    requestScrollTo: (offset: number) => void;
    /**
     * Called when the reader Cmd/Ctrl+clicks rendered content, with the source
     * range it came from, so the editor can select it.
     */
    onSourcePositionClick: (position: SourcePosition) => void;
    /**
     * A source offset the editor asks the viewer to scroll to (from a
     * Cmd/Ctrl+click in the code), or `null` for none.
     */
    scrollToSourceOffset: number | null;
};
