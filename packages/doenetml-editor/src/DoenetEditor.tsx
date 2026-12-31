import React, { useMemo } from "react";
import { MathJaxContext } from "@doenet/utils/mathjax";
import { mathjaxConfig } from "@doenet/utils";
import type {
    DiagnosticRecord,
    ErrorRecord,
    ReaderStyleOverrides,
    WarningRecord,
} from "@doenet/utils";
import { directionOf, type Direction, type Translator } from "@doenet/i18n";
import { EditorViewerLazy } from "./EditorViewer/EditorViewerLazy";
import type {
    DoenetEditorHandle,
    ViewerLocation,
} from "./EditorViewer/EditorViewer";
import type { DiagnosticsSummary } from "./EditorViewer/diagnostics";
import type { DiagnosticsTabId } from "./EditorViewer/DiagnosticsResponseTabs";
import type { EditorHostProps } from "./EditorViewer/hostProps";
import {
    I18nProvider,
    useHostChromeTranslator,
    useLocaleCatalogs,
} from "./utils/i18n";
import {
    useResolvedTheme,
    type ResolvedTheme,
    type ThemeSetting,
} from "./utils/theme";

let warnedShowErrorsWarningsDeprecation = false;
let warnedInitialErrorsWarningsDeprecation = false;

// Module-level constant so the default for `initialDiagnostics` is referentially
// stable across renders (a parameter default `= []` would create a fresh array
// each render, refiring every memo/effect downstream that depends on it).
const EMPTY_INITIAL_DIAGNOSTICS: DiagnosticRecord[] = [];

/** What `DoenetEditor` gives the `frame` it draws around the editor. */
export type EditorFrameProps = React.PropsWithChildren<{
    addVirtualKeyboard: boolean;
    externalVirtualKeyboardProvided: boolean;
    theme: ResolvedTheme;
    /** The chrome's translator and direction, in the reader's language. */
    translate: Translator;
    direction: Direction;
}>;

function NoFrame({ children }: EditorFrameProps) {
    return <>{children}</>;
}

export type DoenetEditorProps = EditorHostProps & {
    doenetML: string;
    activityId?: string;
    prefixForIds?: string;
    addVirtualKeyboard?: boolean;
    externalVirtualKeyboardProvided?: boolean;
    doenetViewerUrl?: string;
    doenetImagesUrl?: string;
    /**
     * Theme for the rendered content. `"light"` / `"dark"` pin a theme;
     * `"system"` (the default) follows the user's OS/browser
     * `prefers-color-scheme` and updates live when it changes.
     */
    darkMode?: ThemeSetting;
    /**
     * BCP-47 tag for the *content's* language, e.g. `"es"` or `"es-MX"`.
     * Defaults to `"en"`. An authored `<document lang>` overrides it: the
     * author knows what language they wrote in, the host only knows what it
     * would prefer. Selects the language of prose the core computes (style
     * descriptions and the like), and sets `lang` on the rendered wrapper — an
     * accessibility win for screen-reader pronunciation independent of any
     * translation. Leave it unset and both the core and the wrapper use `en`,
     * which is the language such a document is rendered in. Changing it
     * rebuilds the document.
     */
    documentLocale?: string | null;
    /**
     * BCP-47 tag for the *chrome's* language: buttons, panel headers,
     * diagnostics. Defaults to `documentLocale`, so a fully Spanish activity is
     * fully Spanish out of the box. Set it separately when the reader's
     * language differs from the content's — a Spanish-speaking student working
     * a French physics problem.
     */
    uiLocale?: string | null;
    /**
     * FTL message catalogs keyed by locale, for a host with a translation of
     * its own. Optional: the catalog for a language DoenetML ships is loaded
     * on demand, so most hosts pass nothing. A catalog supplied here wins over
     * both the bundled and the loaded one for the same locale, which is how a
     * deployment corrects a translation.
     */
    localeResources?: Record<string, string> | null;
    /**
     * Reader (end-user) style overrides: per-styleNumber remappings of style
     * settings (colors, widths, marker/line styles) chosen by the reader —
     * e.g. colors they can better distinguish. Overrides win over everything
     * authored in the document and update live when the prop changes.
     */
    styleOverrides?: ReaderStyleOverrides | null;
    showAnswerResponseButton?: boolean;
    answerResponseCounts?: Record<string, number>;
    width?: string;
    height?: string;
    viewerLocation?: ViewerLocation | "left" | "right";
    backgroundColor?: string;
    showViewer?: boolean;
    doenetmlChangeCallback?: Function;
    immediateDoenetmlChangeCallback?: Function;
    documentStructureCallback?: Function;
    /**
     * The failure counterpart of the embedded viewer's initialization signal
     * (#1709). A host that caps how many editors boot at once releases the
     * slot on initialization; this frees it when the core cannot start.
     */
    coreStartFailedCallback?: Function;
    diagnosticsSummaryCallback?: (
        diagnosticsSummary: DiagnosticsSummary,
        doenetML: string,
    ) => void;
    id?: string;
    readOnly?: boolean;
    showFormatter?: boolean;
    showDiagnostics?: boolean;
    showErrorsWarnings?: boolean;
    showResponses?: boolean;
    showHelp?: boolean;
    border?: string;
    initialDiagnostics?: DiagnosticRecord[];
    initialErrors?: ErrorRecord[];
    initialWarnings?: WarningRecord[];
    fetchExternalDoenetML?: (arg: string) => Promise<string>;
    /**
     * Base URL for the documentation links in context help and diagnostics.
     * Defaults to this line's docs, `https://docs.doenet.org/0.8`.
     */
    docsURL?: string;
    /**
     * URL of the MathJax script to load when the page does not already provide
     * MathJax. Defaults to the version Doenet is tested against. Ignored when a
     * host-provided MathJax engine or script is detected. See `DoenetViewer`.
     */
    mathjaxUrl?: string;
    /**
     * Force reuse of a host-provided MathJax instead of ever loading Doenet's
     * own copy. See `DoenetViewer` for details.
     */
    useExistingMathjax?: boolean;
    /**
     * Controls which tab the diagnostics/responses/help panel opens to at
     * mount. Three forms:
     *  - prop omitted (`undefined`): default — panel opens on the help tab
     *    (or the first available tab if `showHelp` is false).
     *  - a specific tab id: panel opens on that tab. If the tab is disabled,
     *    falls back to the default with a `console.warn`.
     *  - `null`: panel mounts closed.
     * Reactive changes after mount are ignored — use the imperative ref handle
     * (`openDiagnosticsTab` / `closeDiagnosticsPanel`) for runtime control.
     */
    initialOpenTab?: DiagnosticsTabId | null;
    /**
     * Drawn around the editor, inside its language and theme, with the
     * keyboard props as they were given: where a package mounts a virtual
     * keyboard of its own (`@doenet/doenetml-legacy`'s). Pass a stable component.
     */
    frame?: React.ComponentType<EditorFrameProps>;
};

/**
 * The DoenetML editor, around the viewer it is given.
 */
export const DoenetEditor = React.forwardRef<
    DoenetEditorHandle,
    DoenetEditorProps
>(function DoenetEditor(
    {
        doenetML,
        activityId = "a",
        prefixForIds = "",
        addVirtualKeyboard = true,
        externalVirtualKeyboardProvided = false,
        doenetViewerUrl,
        doenetImagesUrl,
        darkMode = "system",
        documentLocale,
        uiLocale,
        localeResources,
        styleOverrides,
        showAnswerResponseButton = false,
        answerResponseCounts = {},
        width,
        height,
        viewerLocation,
        backgroundColor,
        showViewer,
        doenetmlChangeCallback,
        immediateDoenetmlChangeCallback,
        documentStructureCallback,
        coreStartFailedCallback,
        diagnosticsSummaryCallback,
        id,
        readOnly = false,
        showFormatter = true,
        showDiagnostics,
        showErrorsWarnings,
        showResponses = true,
        showHelp = true,
        border = "1px solid",
        initialDiagnostics = EMPTY_INITIAL_DIAGNOSTICS,
        initialErrors,
        initialWarnings,
        fetchExternalDoenetML,
        docsURL,
        initialOpenTab,
        mathjaxUrl,
        useExistingMathjax = false,
        viewerComponent,
        getLanguageServerCore,
        doenetmlVersion,
        frame: Frame = NoFrame,
    },
    ref,
) {
    const resolvedTheme = useResolvedTheme(darkMode);
    // As in `DoenetViewer`: props only here, authored `<document lang>` in the
    // nested provider the viewer mounts.
    const availableCatalogs = useLocaleCatalogs(
        [uiLocale, documentLocale],
        localeResources,
    );
    const { translate: translateChrome, locale: hostUiLocale } =
        useHostChromeTranslator(uiLocale, documentLocale, availableCatalogs);
    // The reader's writing direction. Needed twice: once as an attribute on
    // the wrapper below, once handed to the keyboard tray, which renders into
    // its own root and inherits nothing.
    const hostUiDirection = directionOf(hostUiLocale);

    const normalizedShowDiagnostics =
        showDiagnostics ?? showErrorsWarnings ?? true;

    if (
        showDiagnostics === undefined &&
        showErrorsWarnings !== undefined &&
        !warnedShowErrorsWarningsDeprecation
    ) {
        warnedShowErrorsWarningsDeprecation = true;
        console.warn(
            "DoenetEditor: showErrorsWarnings is deprecated. Use showDiagnostics instead.",
        );
    }

    if (
        (initialErrors !== undefined || initialWarnings !== undefined) &&
        !warnedInitialErrorsWarningsDeprecation
    ) {
        warnedInitialErrorsWarningsDeprecation = true;
        console.warn(
            "DoenetEditor: initialErrors and initialWarnings are deprecated. Use initialDiagnostics instead.",
        );
    }

    // Memoized so the array reference is stable across re-renders unless one
    // of the inputs actually changes. Without this, every re-render of
    // `DoenetEditor` would hand `EditorViewer` a fresh array, refiring its
    // diagnostics-summary effect on every parent render.
    const normalizedInitialDiagnostics = useMemo(
        () => [
            ...initialDiagnostics,
            ...(initialErrors ?? []),
            ...(initialWarnings ?? []),
        ],
        [initialDiagnostics, initialErrors, initialWarnings],
    );

    const editor = (
        <EditorViewerLazy
            ref={ref}
            doenetML={doenetML}
            activityId={activityId}
            prefixForIds={prefixForIds}
            doenetViewerUrl={doenetViewerUrl}
            doenetImagesUrl={doenetImagesUrl}
            darkMode={resolvedTheme}
            documentLocale={documentLocale}
            uiLocale={uiLocale}
            localeResources={availableCatalogs}
            styleOverrides={styleOverrides}
            showAnswerResponseButton={showAnswerResponseButton}
            answerResponseCounts={answerResponseCounts}
            width={width}
            height={height}
            viewerLocation={viewerLocation}
            showViewer={showViewer}
            doenetmlChangeCallback={doenetmlChangeCallback}
            immediateDoenetmlChangeCallback={immediateDoenetmlChangeCallback}
            documentStructureCallback={documentStructureCallback}
            coreStartFailedCallback={coreStartFailedCallback}
            diagnosticsSummaryCallback={diagnosticsSummaryCallback}
            id={id}
            readOnly={readOnly}
            showFormatter={showFormatter}
            showDiagnostics={normalizedShowDiagnostics}
            showResponses={showResponses}
            showHelp={showHelp}
            addVirtualKeyboard={addVirtualKeyboard}
            border={border}
            initialDiagnostics={normalizedInitialDiagnostics}
            fetchExternalDoenetML={fetchExternalDoenetML}
            docsURL={docsURL}
            initialOpenTab={initialOpenTab}
            viewerComponent={viewerComponent}
            getLanguageServerCore={getLanguageServerCore}
            doenetmlVersion={doenetmlVersion}
        />
    );

    return (
        <MathJaxContext
            config={mathjaxConfig}
            version={4}
            src={mathjaxUrl}
            useExistingMathJax={useExistingMathjax}
        >
            {/* The whole editor — toolbar, tabs, variant selector,
                    diagnostics panel, context help — is chrome in the reader's
                    language, and none of it is inside any `.doenet-viewer`.
                    `display: contents` generates no box but both attributes
                    still inherit, which is exactly what is wanted here. */}
            <div
                data-theme={resolvedTheme}
                lang={hostUiLocale}
                dir={hostUiDirection}
                style={{ display: "contents" }}
            >
                <I18nProvider translate={translateChrome} locale={hostUiLocale}>
                    <Frame
                        addVirtualKeyboard={addVirtualKeyboard}
                        externalVirtualKeyboardProvided={
                            externalVirtualKeyboardProvided
                        }
                        theme={resolvedTheme}
                        translate={translateChrome}
                        direction={hostUiDirection}
                    >
                        {editor}
                    </Frame>
                </I18nProvider>
            </div>
        </MathJaxContext>
    );
});
