import React, {
    ReactElement,
    useCallback,
    useEffect,
    useImperativeHandle,
    useMemo,
    useRef,
    useState,
} from "react";
import { flushSync } from "react-dom";
import { ResizablePanelPair } from "@doenet/ui-components";
import { CodeMirror, LSP, EditorView, keymap } from "@doenet/codemirror";
import "@doenet/codemirror/style.css";
import { DocViewer } from "../Viewer/DocViewer";
import type { SourcePosition } from "../Viewer/sourcePosition";
import type { EditorEmbeddedViewerProps } from "./embeddedViewer";
import { DiagnosticsResponseTabContents } from "./DiagnosticsResponseTabs";
import type { DiagnosticsTabId } from "./DiagnosticsResponseTabs";
import {
    DiagnosticRecord,
    nanInfinityReviver,
    isSaveShortcutKeydown,
    type ReaderStyleOverrides,
} from "@doenet/utils";
import { nanoid } from "nanoid";
import { prettyPrint } from "@doenet/parser/pretty-printer";
import { formatResponse } from "../utils/responses";
import { ResizableCollapsiblePanelPair } from "@doenet/ui-components";
import { EditorFooter } from "./EditorFooter";
import { ViewerControlsBar } from "./ViewerControlsBar";
import "./editor-viewer.css";
import { useTabStore } from "@ariakit/react";
import type { ResolvedTheme } from "../utils/theme";
import { setVariantsFromCallback, type VariantsState } from "../utils/variants";
import { hasNavigationModifier } from "../utils/sourceNavigation";
import type { DiagnosticsSummary } from "./diagnostics";
import {
    mergeDiagnosticsByType,
    toAdditionalDiagnosticsForLsp,
} from "./diagnostics";
import type { HelpContent } from "@doenet/lsp-tools";
import { EditorSelection, type Extension } from "@codemirror/state";
import type { Completion } from "@codemirror/autocomplete";
import { doenetGlobalConfig } from "../global-config";
import type { DiagnosticArgs } from "@doenet/i18n";
import {
    I18nProvider,
    useChromeTranslator,
    useLocaleCatalogs,
    useUiLocale,
} from "../utils/i18n";
import { useDiagnosticFormatter } from "../utils/diagnostics";
import type {
    DiagnosticPresentation,
    SeverityHeadingKey,
} from "@doenet/codemirror";

const HELP_NONE: HelpContent = { kind: "none" };

// Module-level constant so the default for `initialDiagnostics` is referentially
// stable across renders. A parameter default `= []` would create a fresh array
// each render, refiring every effect/memo that depends on `initialDiagnostics`.
const EMPTY_INITIAL_DIAGNOSTICS: DiagnosticRecord[] = [];

// Click-to-navigate takes over the editor's Mod+click: CodeMirror's default
// reading of that chord — Cmd on macOS, Ctrl elsewhere — is "add another
// selection range", which would leave a stray second cursor behind after
// every navigation gesture, so the next keystroke would type in two places
// at once. Turning the chord's selection meaning off here (rather than
// undoing the extra range afterwards) keeps CodeMirror the single owner of
// the selection. The trade-off: multiple selections can no longer be made
// with the mouse; `Mod-d` (`selectNextOccurrence`) still adds them from the
// keyboard. CodeMirror reads only the highest-precedence input to this
// facet and nothing else configures it, so appending this one is enough.
const NO_MOUSE_MULTIPLE_SELECTIONS: Extension =
    EditorView.clickAddsSelectionRange.of(() => false);

/**
 * Keyboard equivalent of the editor→viewer Cmd/Ctrl+click gesture, scrolling
 * the viewer to whatever the cursor is on.
 *
 * Without it that direction would be mouse-only, unreachable to anyone
 * navigating by keyboard — the viewer→editor direction has had a keyboard
 * path (Cmd/Ctrl+Enter on a focused element) all along. `Mod-Enter` would be
 * the symmetric chord but CodeMirror's default keymap binds it to
 * `insertBlankLine`; `Mod-Alt-p` is unbound there and matches the VS Code
 * extension's default keybinding for the same action, so the two editors
 * agree on at least one way to ask.
 */
const REVEAL_IN_VIEWER_KEY = "Mod-Alt-p";

/**
 * Imperative handle exposed on the ref of `<DoenetEditor>`. Provides
 * programmatic access to editor actions that would otherwise require user
 * interaction with the UI — switching the diagnostics/responses panel, and
 * flushing pending edits to the rendered view.
 */
export type DoenetEditorHandle = {
    /**
     * Switch the diagnostics/responses panel to `tabId` and open it.
     * If `tabId` references a tab disabled by `showDiagnostics={false}` or
     * `showResponses={false}`, the call is ignored with a `console.warn`.
     */
    openDiagnosticsTab: (tabId: DiagnosticsTabId) => void;
    /** Close the diagnostics/responses panel. */
    closeDiagnosticsPanel: () => void;
    /**
     * Programmatic equivalent of clicking the editor's "Update" button: flush
     * any pending edits to the viewer so the next `diagnosticsSummaryCallback`
     * reflects the current editor buffer rather than stale state.
     *
     * Behavior mirrors the button:
     * - If the editor has unsaved edits, the viewer is re-rendered with the
     *   current source and the pending `doenetmlChangeCallback` debounce
     *   timer is cancelled. (The callback still fires indirectly via the
     *   viewer's normal change-reporting path once it parses the new
     *   source.)
     * - If the source is unchanged but the document has been interacted with,
     *   the viewer is remounted (clearing answer/work state).
     * - If neither condition holds, the call is a no-op.
     *
     * Ignored with a `console.warn` when `showViewer={false}` (no viewer to
     * update).
     */
    updateRenderedView: () => void;
};

export type ViewerLocation = "start" | "end" | "top" | "bottom";

/**
 * `left` and `right` name the sides `start` and `end` fall on in a
 * left-to-right document, which is what they have always meant here: the two
 * panels are placed in DOM order and mirror with the writing direction.
 */
export function normalizeViewerLocation(
    location: ViewerLocation | "left" | "right",
): ViewerLocation {
    if (location === "left") {
        return "start";
    }
    if (location === "right") {
        return "end";
    }
    return location;
}

type EditorViewerProps = {
    doenetML: string;
    activityId?: string;
    prefixForIds?: string;
    doenetViewerUrl?: string;
    doenetImagesUrl?: string;
    darkMode?: ResolvedTheme;
    /** BCP-47 tag for the previewed content's language. See `DoenetViewer`. */
    documentLocale?: string | null;
    /** BCP-47 tag for the chrome's language. Defaults to `documentLocale`. */
    uiLocale?: string | null;
    /**
     * FTL catalogs keyed by locale, overriding what ships. See `DoenetViewer`.
     */
    localeResources?: Record<string, string> | null;
    styleOverrides?: ReaderStyleOverrides | null;
    showAnswerResponseButton?: boolean;
    answerResponseCounts?: Record<string, number>;
    width?: string;
    height?: string;
    showViewer?: boolean;
    /**
     * Which side of the editor the viewer sits on. `start` and `end` follow
     * the writing direction: the viewer panel is laid out in DOM order, so in
     * a right-to-left document `start` is the right-hand side, the way every
     * other pane in the editor mirrors.
     *
     * `left` and `right` are the former names of `start` and `end`, still
     * accepted so hosts passing them keep the layout they had.
     */
    viewerLocation?: ViewerLocation | "left" | "right";
    doenetmlChangeCallback?: Function;
    immediateDoenetmlChangeCallback?: Function;
    documentStructureCallback?: Function;
    /**
     * Forwarded to the embedded `DocViewer` (#1709): the failure
     * counterpart of its initialization signal, so a host that schedules
     * this editor's boot can free the slot when the core cannot start.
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
    showResponses?: boolean;
    showHelp?: boolean;
    /**
     * Used by the footer to decide whether to reserve space on its right edge
     * for the virtual keyboard's open-keyboard tab. Mirrors the same prop on
     * `DoenetEditor`. Has no effect when the footer doesn't touch the
     * container's trailing edge (default `viewerLocation="end"` with the
     * viewer shown).
     */
    addVirtualKeyboard?: boolean;
    border?: string;
    initialDiagnostics?: DiagnosticRecord[];
    fetchExternalDoenetML?: (arg: string) => Promise<string>;
    docsURL?: string;
    /**
     * Controls which tab the diagnostics/responses/help panel opens to at
     * mount. Three forms:
     *  - prop omitted (`undefined`): default — panel opens on the help tab
     *    (or the first available tab if `showHelp` is false).
     *  - a specific tab id: panel opens on that tab. If the tab is disabled
     *    by `showDiagnostics`/`showResponses`/`showHelp`, falls back to the
     *    default with a `console.warn`.
     *  - `null`: panel mounts closed.
     * Reactive changes after mount are ignored — use the imperative ref handle
     * (`openDiagnosticsTab` / `closeDiagnosticsPanel`) for runtime control.
     */
    initialOpenTab?: DiagnosticsTabId | null;
    /**
     * The viewer to render the document with, beside the code. Leave it out
     * for `DocViewer`. Another component — the prototype's viewer on the cells
     * core — gets the same props (`EditorEmbeddedViewerProps`) in its place.
     */
    viewerComponent?: React.ComponentType<EditorEmbeddedViewerProps>;
};

/**
 * The viewer the editor mounts unless told otherwise. Typing it here is also
 * the compile-time check that `DocViewer` accepts every prop the editor
 * passes, with compatible types: if `EditorEmbeddedViewerProps` and
 * `DocViewer`'s props drift apart, this line stops compiling.
 */
const defaultViewerComponent: React.ComponentType<EditorEmbeddedViewerProps> =
    DocViewer;

type TabVisibilityOptions = Pick<
    EditorViewerProps,
    "showDiagnostics" | "showResponses" | "showHelp"
>;

function firstEnabledTab({
    showDiagnostics,
    showResponses,
    showHelp,
}: TabVisibilityOptions): DiagnosticsTabId | null {
    if (showHelp) return "help";
    if (showDiagnostics) return "errors";
    if (showResponses) return "responses";
    return null;
}

function isTabEnabled(
    tabId: DiagnosticsTabId,
    { showDiagnostics, showResponses, showHelp }: TabVisibilityOptions,
) {
    if (tabId === "responses") {
        return showResponses;
    }
    if (tabId === "help") {
        return showHelp;
    }
    return showDiagnostics;
}

/**
 * Where context help and diagnostics link to by default: this line's docs on
 * docs.doenet.org. Each line of DoenetML links to its own versioned path, so
 * its links keep pointing at the right docs after a newer line is released
 * (the site's root redirects to whichever line is current). Change it when a
 * new line opens on `main`; see "Opening a new line" in docs/RELEASING.md. A
 * host can override it with the `docsURL` prop.
 */
export const DEFAULT_DOCS_URL = "https://docs.doenet.org/0.8";

/**
 * Combined DoenetML editor/viewer shell with diagnostics, responses, formatting, and variants.
 */
export const EditorViewer = React.forwardRef<
    DoenetEditorHandle,
    EditorViewerProps
>(function EditorViewer(
    {
        doenetML: initialDoenetML,
        activityId: specifiedActivityId,
        prefixForIds = "",
        doenetViewerUrl,
        doenetImagesUrl,
        darkMode = "light",
        documentLocale,
        uiLocale,
        localeResources,
        styleOverrides,
        showAnswerResponseButton = false,
        answerResponseCounts = {},
        width = "100%",
        height = "500px",
        showViewer = true,
        viewerLocation = "end",
        doenetmlChangeCallback,
        immediateDoenetmlChangeCallback,
        documentStructureCallback,
        coreStartFailedCallback,
        diagnosticsSummaryCallback,
        id: specifiedId,
        readOnly = false,
        showFormatter = true,
        showDiagnostics = true,
        showResponses = true,
        showHelp = true,
        addVirtualKeyboard = false,
        border = "1px solid",
        initialDiagnostics = EMPTY_INITIAL_DIAGNOSTICS,
        fetchExternalDoenetML,
        docsURL = DEFAULT_DOCS_URL,
        initialOpenTab,
        viewerComponent: Viewer = defaultViewerComponent,
    },
    ref,
) {
    if (readOnly) {
        showFormatter = false;
    }
    if (!showViewer) {
        showResponses = false;
    }

    const lspRef = useRef<{ lsp: LSP; documentUri: string }>(null);
    const [id, setId] = useState(specifiedId ?? "editor-" + nanoid(5));
    const [activityId, setActivityId] = useState(specifiedActivityId ?? id);

    const [codeChanged, setCodeChanged] = useState(false);
    const panelLocation = normalizeViewerLocation(viewerLocation);

    const [documentInteracted, setDocumentInteracted] = useState(false);
    // Which of the two states the button is in, not the word it shows. The
    // word is translated at render, so a language change mid-session cannot
    // leave the previous language's word sitting in state (#1580).
    const [updateAction, setUpdateAction] = useState<"reset" | "update">(
        "reset",
    );

    const codeChangedRef = useRef(false); //To keep value up to date in the code mirror function
    codeChangedRef.current = codeChanged;
    const documentInteractedRef = useRef(false); //To keep value up to date in the code mirror function
    documentInteractedRef.current = documentInteracted;

    const [viewerDoenetML, setViewerDoenetML] = useState(initialDoenetML);
    const lastReportedDoenetML = useRef(initialDoenetML);
    const editorDoenetMLRef = useRef(initialDoenetML);
    const [editorDoenetML, setEditorDoenetML] = useState(initialDoenetML);

    const updateValueTimer = useRef<number | null>(null);

    const viewerContainer = useRef<HTMLDivElement>(null);

    const [viewerResetNum, setViewerResetNum] = useState(0);

    const [variants, setVariants] = useState<VariantsState>({
        index: 1,
        numVariants: 1,
        allPossibleVariants: ["a"],
    });
    const tabVisibility = { showDiagnostics, showResponses, showHelp };

    // Resolve `initialOpenTab` once at mount:
    //  - `null`               → panel closed at mount
    //  - a specific tab id    → open on that tab (or fall back to default with
    //                            a warning if the tab is disabled)
    //  - `undefined` (omitted) → default: help (or first available tab)
    // The warning is emitted from an effect below so the initializer stays pure
    // (StrictMode double-invokes useState initializers in dev).
    const [{ resolvedInitialOpenTab, initialOpenTabWarning }] = useState<{
        resolvedInitialOpenTab: DiagnosticsTabId | null;
        initialOpenTabWarning: string | null;
    }>(() => {
        if (initialOpenTab === null) {
            return {
                resolvedInitialOpenTab: null,
                initialOpenTabWarning: null,
            };
        }
        if (initialOpenTab === undefined) {
            return {
                resolvedInitialOpenTab: firstEnabledTab(tabVisibility),
                initialOpenTabWarning: null,
            };
        }
        if (!isTabEnabled(initialOpenTab, tabVisibility)) {
            return {
                resolvedInitialOpenTab: firstEnabledTab(tabVisibility),
                initialOpenTabWarning: `DoenetEditor: initialOpenTab="${initialOpenTab}" is not enabled (showDiagnostics=${showDiagnostics}, showResponses=${showResponses}, showHelp=${showHelp}); falling back to default.`,
            };
        }
        return {
            resolvedInitialOpenTab: initialOpenTab,
            initialOpenTabWarning: null,
        };
    });

    useEffect(() => {
        if (initialOpenTabWarning) {
            console.warn(initialOpenTabWarning);
        }
    }, [initialOpenTabWarning]);

    const [infoPanelIsOpen, setInfoPanelIsOpen] = useState(
        resolvedInitialOpenTab !== null,
    );

    const [diagnostics, setDiagnostics] = useState<DiagnosticRecord[]>([]);
    // Snapshot of the DoenetML the viewer was rendering when it last reported
    // diagnostics, captured at callback time so a later edit/save can't make
    // the source disagree with the diagnostics it produced.
    const [diagnosticsSource, setDiagnosticsSource] = useState(initialDoenetML);
    // Track whether we've received diagnostics from the viewer at least once.
    // This is used to gate when we call the diagnosticsSummaryCallback to avoid sending
    // just the initial diagnostics on load, which would be misleading since that
    // does not include most of the diagnostics, which are generated by the viewer.
    const [receivedDiagnosticsFromViewer, setReceivedDiagnosticsFromViewer] =
        useState(false);
    const [showInfoAnnotations, setShowInfoAnnotations] = useState(false);
    const [showAccessibilityAnnotations, setShowAccessibilityAnnotations] =
        useState(true);

    const [helpContent, setHelpContent] = useState<HelpContent>(HELP_NONE);
    const cursorDebounceTimer = useRef<number | undefined>(undefined);
    // Tracks the last cursor offset reported by CodeMirror, so the help
    // compute can be deferred until the help tab is actually visible
    // (and then re-run for the up-to-date cursor position when it opens).
    const lastCursorOffsetRef = useRef<number | null>(null);
    // Mirror of `infoPanelIsOpen && selectedTabId === "help"` accessible from
    // the stable `onCursorChange` callback without re-binding it on every
    // visibility change.
    const helpIsVisibleRef = useRef(false);
    // The currently-highlighted autocomplete row, mirrored from CodeMirror's
    // `selectedCompletion(state)`. When non-null, the help panel reflects this
    // row instead of the cursor position. Tracked as a ref (not state) so the
    // stable cursor handler can early-return without re-binding.
    const selectedCompletionRef = useRef<Completion | null>(null);
    // Monotonic counter for help RPCs.  Every cursor/completion change bumps
    // it; only responses whose captured ID still matches `current` commit
    // their `HelpContent` to state.  Drops stale responses without needing
    // JSON-RPC cancellation (issue #1086 / Option 4).
    const helpRequestIdRef = useRef(0);

    // Click-to-navigate: the underlying CodeMirror `EditorView`, populated
    // once it mounts, so a Cmd/Ctrl+click in the viewer can imperatively
    // move the editor's cursor/selection, and a Cmd/Ctrl+click in the
    // editor can be resolved to a source offset that the viewer scrolls to
    // (via `scrollToSourceOffset`).
    const editorViewRef = useRef<EditorView | null>(null);
    const [scrollToSourceOffset, setScrollToSourceOffset] = useState<
        number | null
    >(null);

    // Wall-clock time of the most recent source-change reset.  Used by
    // `runHelpRequest` to retry on a brief delay if a help RPC arrives
    // before the LSP server has finished processing the source update.
    // The `textDocument/didChange` notification is fire-and-forget, so
    // `lspPlugin.updateDocument` can return before `documentInfo.get(uri)`
    // is populated server-side — under CI load that race is wide enough to
    // surface as a flaky `{kind: "none"}` response.  Outside the post-update
    // window (3s) we don't retry: a non-stale NONE is a real "no help here"
    // answer, not a sync race.
    const lastSourceResetAtRef = useRef(0);
    const helpRetryTimerRef = useRef<number | undefined>(undefined);

    // When all tabs are disabled, the panel pair isn't rendered, so the
    // store's selectedId is unobservable — `undefined` is fine.
    const tabStore = useTabStore({
        defaultSelectedId:
            resolvedInitialOpenTab ??
            firstEnabledTab(tabVisibility) ??
            undefined,
    });
    const selectedTabId = tabStore.useState("selectedId");
    const isAccessibilityReportOpen =
        infoPanelIsOpen && selectedTabId === "accessibility";

    /**
     * Toggle behavior shared by the footer icons and the viewer-controls
     * accessibility status button: clicking the currently-selected tab while
     * the panel is open closes it; any other click selects the tab and opens.
     *
     * `tabStore.setSelectedId(tabId)` is redundant when this fires from an
     * ariakit `<Tab>` click (the Tab's internal handler has already updated
     * the store), but it covers the "panel was closed, reopen on this tab"
     * branch and the call from ViewerControlsBar's accessibility button, both
     * of which need to select the tab explicitly.
     */
    const activateTab = useCallback(
        (tabId: DiagnosticsTabId) => {
            if (infoPanelIsOpen && selectedTabId === tabId) {
                setInfoPanelIsOpen(false);
                return;
            }
            tabStore.setSelectedId(tabId);
            setInfoPanelIsOpen(true);
        },
        [infoPanelIsOpen, selectedTabId, tabStore],
    );

    const toggleAccessibilityReport = useCallback(
        () => activateTab("accessibility"),
        [activateTab],
    );

    // Shared between the viewer-controls button and the imperative
    // `updateRenderedView()` ref method. Reads via refs and early-returns when
    // nothing has changed so the programmatic call is a true no-op (no
    // spurious `setResponses([])` re-render). When source is unchanged but the
    // rendered document has been interacted with, this remounts the viewer to
    // clear that interaction state. The Ctrl/Cmd-S shortcut reuses this helper
    // only when `codeChangedRef.current` is true so the shortcut mirrors
    // "Update", not "Reset".
    const updateViewer = useCallback(() => {
        if (!codeChangedRef.current && !documentInteractedRef.current) {
            return;
        }

        setDocumentInteracted(false);
        setResponses([]);

        if (codeChangedRef.current) {
            setViewerDoenetML(editorDoenetMLRef.current);
            window.clearTimeout(updateValueTimer.current ?? undefined);
            if (lastReportedDoenetML.current !== editorDoenetMLRef.current) {
                lastReportedDoenetML.current = editorDoenetMLRef.current;
                if (!showViewer) {
                    doenetmlChangeCallbackRef.current?.(
                        editorDoenetMLRef.current,
                    );
                }
            }
            setCodeChanged(false);
            updateValueTimer.current = null;
        } else {
            // documentInteractedRef.current is true here (the early-return
            // above excludes the both-false case).
            setViewerResetNum((n) => n + 1);
        }
    }, [showViewer]);

    useImperativeHandle(
        ref,
        () => ({
            openDiagnosticsTab(tabId: DiagnosticsTabId) {
                if (!isTabEnabled(tabId, tabVisibility)) {
                    console.warn(
                        `DoenetEditor: openDiagnosticsTab("${tabId}") ignored — tab is not enabled (showDiagnostics=${showDiagnostics}, showResponses=${showResponses}, showHelp=${showHelp}).`,
                    );
                    return;
                }
                tabStore.setSelectedId(tabId);
                setInfoPanelIsOpen(true);
            },
            closeDiagnosticsPanel() {
                setInfoPanelIsOpen(false);
            },
            updateRenderedView() {
                if (!showViewer) {
                    console.warn(
                        "DoenetEditor: updateRenderedView() ignored — showViewer is false; nothing to update.",
                    );
                    return;
                }
                updateViewer();
            },
        }),
        [
            tabStore,
            showDiagnostics,
            showResponses,
            showHelp,
            showViewer,
            updateViewer,
        ],
    );

    /** Receives diagnostics from DocViewer and stores them for panel/LSP sync. */
    function setDiagnosticsCallback(
        newDiagnostics: DiagnosticRecord[],
        source: string,
    ) {
        setDiagnostics(newDiagnostics);
        setDiagnosticsSource(source);
        setReceivedDiagnosticsFromViewer(true);
    }

    // The language the whole editor speaks — the footer, the diagnostics
    // panel, the variant picker, the hover over a squiggle, all of it.
    //
    // That language is whichever one the viewer below resolved, not the one
    // the surrounding host chrome uses. The panel lists diagnostics that were
    // rendered down there, where an authored `<document lang>` is known, and
    // the hover renders the same diagnostics a second time — so binding only
    // those to it would leave "Line #2" in English beside a Spanish message.
    // One scope for the editor, decided once (#1580): a footer in one language
    // above a panel in another reads worse than either choice on its own.
    //
    // Until the source has been parsed there is nothing to report, so the
    // props-only answer the surrounding chrome uses stands in.
    const [viewerUiLocale, setViewerUiLocale] = useState<string | null>(null);
    const hostUiLocale = useUiLocale();
    const editorLocale = viewerUiLocale ?? hostUiLocale;
    // `editorLocale` can be a language the props never named — the viewer
    // reports it back after parsing an authored `<document lang>` — so the
    // catalog for it is loaded here rather than only at the props. The load is
    // shared with the viewer's, which asked for the same tag.
    const availableCatalogs = useLocaleCatalogs(
        [editorLocale],
        localeResources,
    );
    // Bound to `translate` on purpose: `lint:i18n` only recognizes call sites
    // through a translator named `t` or `translate`, so the keys reached below
    // would otherwise read as orphans.
    const translate = useChromeTranslator(editorLocale, availableCatalogs);
    const formatDiagnostic = useDiagnosticFormatter(translate, editorLocale);

    const accessibilityHeadings = useMemo(
        () => ({
            level1: translate(
                "accessibility-heading-level-1",
                undefined,
                "WCAG AA Accessibility Violation",
            ),
            level2: translate(
                "accessibility-heading-level-2",
                undefined,
                "Accessibility alert",
            ),
        }),
        [translate],
    );

    const severityHeadings = useMemo<Record<SeverityHeadingKey, string>>(
        () => ({
            error: translate("diagnostic-heading-error", undefined, "Error"),
            warning: translate(
                "diagnostic-heading-warning",
                undefined,
                "Warning",
            ),
            information: translate(
                "diagnostic-heading-information",
                undefined,
                "Info",
            ),
            hint: translate("diagnostic-heading-hint", undefined, "Hint"),
        }),
        [translate],
    );

    // What the editor says about a diagnostic: the message and, above it, the
    // severity word. Rebuilt whenever the translator behind it is, which is
    // how a language settled after the editor was already up reaches the
    // tooltips — `CodeMirror` reads this through a ref and redraws the
    // diagnostics on screen rather than rebuilding its extension set, so a
    // new object costs nothing beyond that redraw.
    const diagnosticPresentation = useMemo<DiagnosticPresentation>(
        () => ({
            formatMessage: ({ message, code, args }) =>
                formatDiagnostic({
                    message,
                    // The LSP allows a numeric `code`; a Doenet diagnostic
                    // code is always a string, and anything else names no
                    // catalog message, so it is dropped rather than coerced
                    // into a lookup that cannot succeed.
                    code: typeof code === "string" ? code : undefined,
                    args: args as DiagnosticArgs | undefined,
                }),
            severityHeading: (severity) => severityHeadings[severity],
        }),
        [formatDiagnostic, severityHeadings],
    );

    // The accessibility headings travel to the language server rather than
    // being asked for at draw time, because they arrive as each diagnostic's
    // `source`. So a language change has to resend them, which the dependency
    // on `accessibilityHeadings` below does.
    useEffect(() => {
        const additionalDiagnostics = toAdditionalDiagnosticsForLsp({
            diagnostics: [...initialDiagnostics, ...diagnostics],
            showInfoAnnotations,
            showAccessibilityAnnotations,
            accessibilityHeadings,
        });

        lspRef.current?.lsp.sendAdditionalDiagnostics(
            lspRef.current.documentUri,
            additionalDiagnostics,
        );
    }, [
        initialDiagnostics,
        diagnostics,
        showInfoAnnotations,
        showAccessibilityAnnotations,
        accessibilityHeadings,
    ]);

    const {
        warnings: warningsObjs,
        errors: errorsObjs,
        infos: infoObjs,
        accessibility: accessibilityObjs,
        warningsCount,
        errorsCount,
        infosCount,
        accessibilityLevel1Count,
        accessibilityLevel2Count,
    } = useMemo(
        () =>
            mergeDiagnosticsByType({
                initialDiagnostics,
                diagnostics,
            }),
        [initialDiagnostics, diagnostics],
    );

    // Hold consumer-supplied callbacks in refs so inline-callback identity
    // churn (the common case) doesn't invalidate the `useCallback`/`useEffect`
    // deps below — which would otherwise re-identify `useImperativeHandle`'s
    // output on every parent render. Sync happens at render time (not in a
    // `useEffect`) so `*Ref.current` always holds the latest prop, even if a
    // callback fires from a parent `useLayoutEffect` between commit and
    // effect flush; this also lets the unmount cleanup (empty-dep `useEffect`
    // below) read the latest value rather than a stale closure.
    const diagnosticsSummaryCallbackRef = useRef(diagnosticsSummaryCallback);
    diagnosticsSummaryCallbackRef.current = diagnosticsSummaryCallback;
    const doenetmlChangeCallbackRef = useRef(doenetmlChangeCallback);
    doenetmlChangeCallbackRef.current = doenetmlChangeCallback;
    const immediateDoenetmlChangeCallbackRef = useRef(
        immediateDoenetmlChangeCallback,
    );
    immediateDoenetmlChangeCallbackRef.current =
        immediateDoenetmlChangeCallback;
    const documentStructureCallbackRef = useRef(documentStructureCallback);
    documentStructureCallbackRef.current = documentStructureCallback;

    useEffect(() => {
        // On initial load of the editor, don't call `diagnosticsSummaryCallback`
        // until the viewer has sent diagnostics so avoid sending just the initial diagnostics.
        // We do not need to reset `receivedDiagnosticsFromViewer`, as this guard is just
        // needed to avoid calling `diagnosticsSummaryCallback` on the initial load of the editor.
        if (!receivedDiagnosticsFromViewer) {
            return;
        }

        diagnosticsSummaryCallbackRef.current?.(
            {
                warningsCount,
                errorsCount,
                infosCount,
                accessibilityLevel1Count,
                accessibilityLevel2Count,
            },
            diagnosticsSource,
        );
        // Fire once per viewer-generated `diagnostics` change rather than per
        // count change — the consumer should treat this as an event, not a memoized value.
        // `initialDiagnostics` is intentionally excluded from the deps: those are
        // owned by the parent, which already knows the source they were computed
        // against, so re-firing on their identity change would only emit a
        // `diagnosticsSource` paired with viewer-generated diagnostics that didn't
        // actually change.
    }, [diagnostics, receivedDiagnosticsFromViewer, diagnosticsSource]);

    const [responses, setResponses] = useState<
        {
            answerId: string;
            response: ReactElement;
            creditAchieved: number;
            submittedAt: string;
        }[]
    >([]);

    useEffect(() => setResponses([]), [initialDoenetML]);

    useEffect(() => {
        function submittedResponseListener(event: any) {
            if (event.data.subject == "SPLICE.sendEvent") {
                const data = event.data.data;
                if (data.activityId !== activityId) {
                    return;
                }

                if (data.verb !== "experienced" && data.verb !== "isVisible") {
                    setDocumentInteracted(true);
                    if (!codeChangedRef.current) {
                        setUpdateAction("reset");
                    }
                }
                if (data.verb === "submitted") {
                    const object = JSON.parse(data.object);
                    const answerId = object.rootName;

                    if (answerId) {
                        const result = JSON.parse(
                            data.result,
                            nanInfinityReviver,
                        );
                        const answerCreditAchieved = result.creditAchieved;
                        const response: unknown[] | undefined = result.response;
                        const componentTypes: string[] | undefined =
                            result.componentTypes;

                        if (
                            response !== undefined &&
                            componentTypes !== undefined &&
                            response.length === componentTypes.length
                        ) {
                            const responseElement = formatResponse(
                                response,
                                componentTypes,
                                result.responseSources,
                            );

                            setResponses((was) => {
                                const arr = [...was];
                                arr.push({
                                    answerId,
                                    response: responseElement,
                                    creditAchieved: answerCreditAchieved,
                                    submittedAt:
                                        new Date().toLocaleTimeString(),
                                });
                                return arr;
                            });
                        }
                    }
                }
            }
        }

        addEventListener("message", submittedResponseListener);

        return () => {
            removeEventListener("message", submittedResponseListener);
        };
    }, [activityId]);

    useEffect(() => {
        editorDoenetMLRef.current = initialDoenetML;
        setEditorDoenetML(initialDoenetML);
        // Cancel any in-flight cursor debounce so a pending callback can't
        // fire a help RPC with a stale offset against the new source.  The
        // LSP-side source is kept in sync via the CodeMirror plugin's normal
        // `updateDocument` path; no local completer to refresh.
        window.clearTimeout(cursorDebounceTimer.current);
        window.clearTimeout(helpRetryTimerRef.current);
        // Bump the request ID so any in-flight help RPC's response is
        // dropped on arrival rather than overwriting the reset state.
        helpRequestIdRef.current += 1;
        setHelpContent(HELP_NONE);
        // Record so `runHelpRequest` can retry once on a NONE result that
        // landed during the LSP-server's post-update sync window.
        lastSourceResetAtRef.current = Date.now();
    }, [initialDoenetML]);

    // call documentStructure callback followed by doenetmlChangeCallback
    // so that one can have access to the document structure before a
    // save in response to doenetmlChangeCallback
    const documentStructureThenChangeCallback = useCallback((obj: unknown) => {
        documentStructureCallbackRef.current?.(obj);
        doenetmlChangeCallbackRef.current?.(editorDoenetMLRef.current);
    }, []);

    const onEditorChange = useCallback((value: string) => {
        if (editorDoenetMLRef.current !== value) {
            editorDoenetMLRef.current = value;
            // The LSP-side `AutoCompleter` is kept in sync by the CodeMirror
            // plugin's `updateDocument` path; no local completer to refresh
            // here (issue #1086 / Option 4).

            if (!codeChangedRef.current) {
                setCodeChanged(true);
                setUpdateAction("update");
            }

            immediateDoenetmlChangeCallbackRef.current?.(value);

            // Debounce update value at 3 seconds
            clearTimeout(updateValueTimer.current ?? undefined);

            //TODO: when you try to leave the page before it saved you will lose work
            //so prompt the user on page leave
            updateValueTimer.current = window.setTimeout(function () {
                if (
                    lastReportedDoenetML.current !== editorDoenetMLRef.current
                ) {
                    lastReportedDoenetML.current = editorDoenetMLRef.current;
                    doenetmlChangeCallbackRef.current?.(
                        editorDoenetMLRef.current,
                    );
                }
                updateValueTimer.current = null;
            }, 3000); //3 seconds
        }
    }, []);

    const onBlur = useCallback(() => {
        window.clearTimeout(updateValueTimer.current ?? undefined);
        if (lastReportedDoenetML.current !== editorDoenetMLRef.current) {
            lastReportedDoenetML.current = editorDoenetMLRef.current;
            doenetmlChangeCallbackRef.current?.(editorDoenetMLRef.current);
        }
        updateValueTimer.current = null;
    }, []);

    // Help-RPC plumbing.  Every send bumps `helpRequestIdRef` and captures
    // its own ID; the response only commits to state if the captured ID is
    // still current and the help tab is still visible.  Newest-request-wins
    // ordering, no JSON-RPC cancellation needed (issue #1086 / Option 4).
    //
    // The two flavours (cursor-driven and completion-driven) share the
    // ID/visibility/error guards via `runHelpRequest` — only the underlying
    // RPC call differs.  Keeping the guards in one place means a fix in
    // either dimension (e.g. revising stale-drop policy) doesn't have to
    // be mirrored.
    const runHelpRequest = useCallback(
        async (
            warnLabel: string,
            rpc: (bundle: {
                lsp: LSP;
                documentUri: string;
            }) => Promise<HelpContent>,
        ) => {
            const myId = ++helpRequestIdRef.current;
            const bundle = lspRef.current;
            if (!bundle) {
                // Symmetry with the post-await branches: only commit
                // state when the help panel is actually visible.  An
                // invisible panel already shows HELP_NONE, and the
                // visibility-becomes-visible effect will re-fetch on its
                // own when the panel opens.
                if (helpIsVisibleRef.current) setHelpContent(HELP_NONE);
                return;
            }
            try {
                const result = await rpc(bundle);
                if (myId !== helpRequestIdRef.current) return;
                if (!helpIsVisibleRef.current) return;
                setHelpContent(result);
                // If we got NONE within the post-source-change window, the
                // server's `documents.onDidChangeContent` handler may not
                // have finished registering the new source yet (`didChange`
                // is fire-and-forget; the editor's `lspPlugin.setValue`
                // returns before the server's `documentInfo` map is
                // populated). Schedule a retry. A real cursor change or new
                // source reset will bump `helpRequestIdRef` and invalidate
                // this retry chain. The 3-second budget is generous enough
                // for slow CI runners; in healthy local runs the first
                // request lands a real answer and we never enter this
                // branch.
                if (
                    result.kind === "none" &&
                    Date.now() - lastSourceResetAtRef.current < 3000
                ) {
                    const retryId = myId;
                    window.clearTimeout(helpRetryTimerRef.current);
                    helpRetryTimerRef.current = window.setTimeout(() => {
                        if (retryId !== helpRequestIdRef.current) return;
                        if (!helpIsVisibleRef.current) return;
                        void runHelpRequest(warnLabel, rpc);
                    }, 400);
                }
            } catch (err) {
                if (myId !== helpRequestIdRef.current) return;
                console.warn(`${warnLabel} request failed`, err);
                if (!helpIsVisibleRef.current) return;
                setHelpContent(HELP_NONE);
            }
        },
        [],
    );

    const requestHelpForCursor = useCallback(
        (offset: number) =>
            runHelpRequest("contextHelp", (bundle) =>
                bundle.lsp.requestContextHelp(bundle.documentUri, offset),
            ),
        [runHelpRequest],
    );

    const requestHelpForCompletion = useCallback(
        (offset: number, completion: Completion) =>
            runHelpRequest("contextHelpForCompletion", (bundle) =>
                bundle.lsp.requestContextHelpForCompletion(
                    bundle.documentUri,
                    offset,
                    { label: completion.label, type: completion.type },
                ),
            ),
        [runHelpRequest],
    );

    const onCursorChange = useCallback(
        (selection: EditorSelection) => {
            const offset = selection.main.head;
            lastCursorOffsetRef.current = offset;

            window.clearTimeout(cursorDebounceTimer.current);
            // Skip the RPC when no one's looking — the help-becoming-visible
            // effect below will compute on demand for the current cursor.
            if (!helpIsVisibleRef.current) return;
            // Completion-driven help wins while the autocomplete popup is open.
            // The completion change handler is authoritative; don't overwrite
            // or schedule a debounced overwrite from the cursor.
            if (selectedCompletionRef.current) return;
            cursorDebounceTimer.current = window.setTimeout(() => {
                void requestHelpForCursor(offset);
            }, 150);
        },
        [requestHelpForCursor],
    );

    // Fires when the highlighted autocomplete option changes (including
    // popup open/close).  No debounce — arrow-key navigation in the popup
    // should surface its docs immediately.
    const onSelectedCompletionChange = useCallback(
        (completion: Completion | null) => {
            selectedCompletionRef.current = completion;
            if (!helpIsVisibleRef.current) return;
            // Cancel any pending cursor-debounce so it doesn't fire after
            // and clobber the completion-driven help.
            window.clearTimeout(cursorDebounceTimer.current);
            const offset = lastCursorOffsetRef.current;
            if (offset == null) return;
            if (completion) {
                void requestHelpForCompletion(offset, completion);
            } else {
                // Popup closed — revert to cursor-based help for the current
                // position.  No debounce: this is a discrete transition, not
                // a stream of cursor moves.
                void requestHelpForCursor(offset);
            }
        },
        [requestHelpForCursor, requestHelpForCompletion],
    );

    // Track help-tab visibility and (a) keep the ref synced for onCursorChange,
    // (b) compute help immediately when the tab becomes visible so the user
    // doesn't see a stale/empty panel, (c) reset to NONE when it hides so the
    // panel doesn't flash old content on next open.
    useEffect(() => {
        const visible = infoPanelIsOpen && selectedTabId === "help";
        helpIsVisibleRef.current = visible;
        if (!visible) {
            // Cancel any in-flight debounced compute scheduled while help was
            // visible — otherwise it would fire after we set HELP_NONE here
            // and repopulate state for an invisible panel (flashing on next
            // open).
            window.clearTimeout(cursorDebounceTimer.current);
            // Bump the request ID so any in-flight RPC's response is dropped
            // when it resolves (the visibility guard also drops it, but this
            // makes the intent explicit).
            helpRequestIdRef.current += 1;
            setHelpContent(HELP_NONE);
            return;
        }
        const offset = lastCursorOffsetRef.current;
        if (offset == null) return;
        const completion = selectedCompletionRef.current;
        if (completion) {
            void requestHelpForCompletion(offset, completion);
        } else {
            void requestHelpForCursor(offset);
        }
    }, [
        infoPanelIsOpen,
        selectedTabId,
        requestHelpForCursor,
        requestHelpForCompletion,
    ]);

    useEffect(() => {
        const handleEditorKeyDown = (event: KeyboardEvent) => {
            if (isSaveShortcutKeydown(event)) {
                event.preventDefault();
                event.stopPropagation();
                // Ctrl/Cmd-S mirrors "Update", not "Reset": still suppress the
                // browser save dialog, but only flush pending source edits.
                if (codeChangedRef.current) {
                    updateViewer();
                }
            }
        };

        let codeEditorContainer = document.getElementById(id);
        let viewerPanelContainer = viewerContainer.current;
        if (showViewer) {
            codeEditorContainer?.addEventListener(
                "keydown",
                handleEditorKeyDown,
            );
            // Also listen on the viewer panel so the shortcut works when focus
            // is in the rendered document. The viewer container has
            // tabIndex={-1}, so clicking non-focusable content (e.g. plain
            // text) keeps focus within it rather than falling back to
            // document.body, which would bypass this listener.
            viewerPanelContainer?.addEventListener(
                "keydown",
                handleEditorKeyDown,
            );
        }

        return () => {
            codeEditorContainer?.removeEventListener(
                "keydown",
                handleEditorKeyDown,
            );
            viewerPanelContainer?.removeEventListener(
                "keydown",
                handleEditorKeyDown,
            );
        };
    }, [showViewer, id, updateViewer]);

    useEffect(() => {
        return () => {
            if (updateValueTimer.current !== null) {
                window.clearTimeout(updateValueTimer.current);
                if (
                    lastReportedDoenetML.current !== editorDoenetMLRef.current
                ) {
                    lastReportedDoenetML.current = editorDoenetMLRef.current;
                    // Routed through the ref mirror so the *latest* callback
                    // fires at unmount, not whichever one was passed on
                    // initial render. (The empty dep array would otherwise
                    // capture a stale closure.)
                    doenetmlChangeCallbackRef.current?.(
                        editorDoenetMLRef.current,
                    );
                }
            }
            // Cancel pending help-debounce and post-source-change retry so
            // their callbacks can't fire setHelpContent on the unmounted
            // component.
            window.clearTimeout(cursorDebounceTimer.current);
            window.clearTimeout(helpRetryTimerRef.current);
        };
    }, []);

    // `scrollToSourceOffset` is a one-shot request, not a lasting position:
    // clear it once the viewer has acted on it — a child's effects flush
    // before its parent's, so `DocViewer` has already seen this value — so
    // that repeating the gesture on the same spot (after scrolling the
    // viewer away by hand, say) scrolls back instead of being swallowed as
    // an unchanged state value.
    useEffect(() => {
        if (scrollToSourceOffset != null) {
            setScrollToSourceOffset(null);
        }
    }, [scrollToSourceOffset]);

    /**
     * The two pieces of the editor→viewer gesture that have to reach inside
     * CodeMirror: the keyboard equivalent of the Cmd/Ctrl+click, and the
     * suppression of CodeMirror's own reading of that modifier as "add
     * another selection range".
     *
     * Built once: `extraExtensions` feeds a `React.memo`'d component, so a
     * fresh array each render would rebuild the editor's extensions every
     * time. The empty dep list is honest — the only value captured is
     * `setScrollToSourceOffset`, whose identity React guarantees.
     */
    const editorExtensions = useMemo<Extension[]>(
        () => [
            NO_MOUSE_MULTIPLE_SELECTIONS,
            keymap.of([
                {
                    key: REVEAL_IN_VIEWER_KEY,
                    run: (view) => {
                        setScrollToSourceOffset(view.state.selection.main.head);
                        // Handled, so CodeMirror stops here and the chord
                        // never reaches the browser.
                        return true;
                    },
                },
            ]),
        ],
        [],
    );

    /**
     * Editor→viewer navigation: Cmd/Ctrl+click on a spot in the editor
     * scrolls the viewer to the element rendered from that source offset —
     * the same explicit go-to-definition-style gesture the viewer uses in
     * the other direction, so plain clicks and typing never move the
     * viewer.
     *
     * Bound to a `display: contents` wrapper (so it stays out of layout)
     * rather than to the `EditorView`'s DOM: the view is only available
     * through a ref that CodeMirror fills in imperatively, with no render
     * to hang a listener-attaching effect off. Listening in the capture
     * phase keeps the click visible even if something inside CodeMirror
     * stops its propagation; the offset comes from the pointer
     * coordinates, so it doesn't matter whether CodeMirror has already
     * moved the cursor. `posAtCoords` clips to the content area, so clicks
     * past the end of a line or in the gutter still resolve; its `null`
     * return is reserved for cases a click can't produce.
     *
     * The click's effect on the editor's own selection is left entirely to
     * CodeMirror — `NO_MOUSE_MULTIPLE_SELECTIONS` is what makes that a
     * plain cursor move rather than an added range.
     */
    function handleEditorClickCapture(e: React.MouseEvent) {
        if (!hasNavigationModifier(e)) {
            return;
        }
        const view = editorViewRef.current;
        if (!view) {
            return;
        }
        const pos = view.posAtCoords({ x: e.clientX, y: e.clientY });
        if (pos == null) {
            return;
        }
        setScrollToSourceOffset(pos);
    }

    const codeMirror = (
        <div
            style={{ display: "contents" }}
            onClickCapture={handleEditorClickCapture}
        >
            <CodeMirror
                value={editorDoenetML}
                readOnly={readOnly}
                onBlur={onBlur}
                onChange={onEditorChange}
                onCursorChange={onCursorChange}
                onSelectedCompletionChange={onSelectedCompletionChange}
                languageServerRef={lspRef}
                editorViewRef={editorViewRef}
                doenetWorkerUrl={doenetGlobalConfig.doenetWorkerUrl}
                darkMode={darkMode}
                diagnosticPresentation={diagnosticPresentation}
                extraExtensions={editorExtensions}
            />
        </div>
    );

    const editorAndCollapsiblePanel =
        showDiagnostics || showResponses || showHelp ? (
            <ResizableCollapsiblePanelPair
                mainPanel={codeMirror}
                subPanel={
                    <DiagnosticsResponseTabContents
                        store={tabStore}
                        warnings={warningsObjs}
                        errors={errorsObjs}
                        infos={infoObjs}
                        accessibility={accessibilityObjs}
                        submittedResponses={responses}
                        isOpen={infoPanelIsOpen}
                        showDiagnostics={showDiagnostics}
                        showResponses={showResponses}
                        showHelp={showHelp}
                        showInfoAnnotations={showInfoAnnotations}
                        setShowInfoAnnotations={setShowInfoAnnotations}
                        showAccessibilityAnnotations={
                            showAccessibilityAnnotations
                        }
                        setShowAccessibilityAnnotations={
                            setShowAccessibilityAnnotations
                        }
                        helpContent={helpContent}
                        docsURL={docsURL}
                    />
                }
                isOpen={infoPanelIsOpen}
                setIsOpen={setInfoPanelIsOpen}
                defaultSize={25}
                collapsedSize={10}
            />
        ) : (
            codeMirror
        );

    const editorPanel = (
        <div className="editor-panel" id={id}>
            <div className="editor-and-collapsible-panel">
                {editorAndCollapsiblePanel}
            </div>
            <EditorFooter
                store={tabStore}
                isOpen={infoPanelIsOpen}
                activateTab={activateTab}
                showDiagnostics={showDiagnostics}
                showResponses={showResponses}
                showHelp={showHelp}
                showFormatter={showFormatter}
                reserveKeyboardButtonSpace={
                    addVirtualKeyboard &&
                    (!showViewer ||
                        panelLocation === "start" ||
                        panelLocation === "top")
                }
                diagnosticsSummary={{
                    warningsCount,
                    errorsCount,
                    infosCount,
                    accessibilityLevel1Count,
                    accessibilityLevel2Count,
                }}
                submittedResponsesCount={responses.length}
                onFormat={async (asDoenetML) => {
                    const currentBuffer = editorDoenetMLRef.current;
                    const printed = await prettyPrint(currentBuffer, {
                        doenetSyntax: asDoenetML,
                        tabWidth: 2,
                    });
                    onEditorChange(printed);
                    // CodeMirror's `value` prop is controlled by
                    // `editorDoenetML`. If the user undid a previous format
                    // (e.g. Ctrl+Z), the React state still holds the
                    // already-formatted string while the buffer holds the
                    // pre-format text. A naïve `setEditorDoenetML(printed)`
                    // would then be an `Object.is` no-op and CodeMirror
                    // would never see a new value. Flushing an intermediate
                    // sync to `currentBuffer` guarantees the next setter
                    // dispatches a real value change.
                    if (printed !== currentBuffer) {
                        flushSync(() => setEditorDoenetML(currentBuffer));
                    }
                    setEditorDoenetML(printed);
                }}
            />
        </div>
    );

    if (!showViewer) {
        return (
            <div data-theme={darkMode} style={{ display: "contents" }}>
                <div
                    style={{
                        display: "flex",
                        width: width,
                        height: height,
                        border: border,
                        boxSizing: "border-box",
                    }}
                >
                    {editorPanel}
                </div>
            </div>
        );
    }

    /** Scroll callback passed to viewer content so deep links align below the control row. */
    function requestScrollTo(offset: number) {
        if (viewerContainer.current) {
            viewerContainer.current.scrollTo({
                top: offset - 40,
                behavior: "smooth",
            });
        }
    }

    /**
     * Click-to-navigate: move the code editor's cursor/selection to a
     * rendered element's source position and scroll it to the center of the
     * editor's viewport (falling back to as-centered-as-possible near the
     * start/end of the document). Plain `scrollIntoView: true` on the
     * transaction only scrolls the minimum distance needed, landing the
     * line at whichever edge (top or bottom) it happened to enter from —
     * `EditorView.scrollIntoView`'s `y: "center"` effect is what actually
     * centers it.
     */
    function handleSourcePositionClick(position: SourcePosition) {
        const view = editorViewRef.current;
        if (!view) {
            return;
        }
        // The position indexes into the last-compiled source
        // (`viewerDoenetML`), but the editor may hold newer, shorter text —
        // the viewer only recompiles on an explicit update. Clamp so the
        // dispatch below can't throw a selection-out-of-range error.
        const offset = Math.min(position.start.offset, view.state.doc.length);
        view.dispatch({
            selection: EditorSelection.cursor(offset),
            effects: EditorView.scrollIntoView(offset, {
                y: "center",
            }),
        });
    }

    const viewerPanel = (
        <div className="viewer-panel" id={id + "-viewer-panel"}>
            <ViewerControlsBar
                id={id}
                readOnly={readOnly}
                codeChanged={codeChanged}
                documentInteracted={documentInteracted}
                updateAction={updateAction}
                onUpdateViewer={updateViewer}
                variants={variants}
                setVariants={setVariants}
                showDiagnostics={showDiagnostics}
                accessibilityLevel1Count={accessibilityLevel1Count}
                accessibilityLevel2Count={accessibilityLevel2Count}
                isAccessibilityReportOpen={isAccessibilityReportOpen}
                onToggleAccessibilityReport={toggleAccessibilityReport}
                darkMode={darkMode}
            />
            <div
                className="viewer"
                id={id + "-viewer"}
                ref={viewerContainer}
                tabIndex={-1}
            >
                <Viewer
                    doenetML={viewerDoenetML}
                    flags={{
                        showCorrectness: true,
                        solutionDisplayMode: "button",
                        showFeedback: true,
                        showHints: true,
                        autoSubmit: false,
                        allowLoadState: false,
                        allowSaveState: false,
                        saveRendererState: false,
                        allowLocalState: false,
                        allowSaveEvents: true,
                        messageParent: false,
                        readOnly: false,
                        maxNumAttempts: null,
                    }}
                    activityId={activityId}
                    key={viewerResetNum}
                    prefixForIds={prefixForIds}
                    attemptNumber={1}
                    generatedVariantCallback={(x: any) => {
                        setVariantsFromCallback(x, variants, setVariants);
                    }}
                    requestedVariantIndex={variants.index}
                    setDiagnosticsCallback={setDiagnosticsCallback}
                    documentStructureCallback={
                        documentStructureThenChangeCallback
                    }
                    coreStartFailedCallback={coreStartFailedCallback}
                    doenetViewerUrl={doenetViewerUrl}
                    doenetImagesUrl={doenetImagesUrl}
                    darkMode={darkMode}
                    documentLocale={documentLocale}
                    uiLocale={uiLocale}
                    // The prop, not the merged `availableCatalogs`: the viewer
                    // is where `editorLocale` came from, so feeding catalogs
                    // loaded for it back in would be a loop. The viewer runs
                    // `useLocaleCatalogs` itself, and both calls share one
                    // request, so nothing is fetched twice.
                    localeResources={localeResources}
                    resolvedUiLocaleCallback={setViewerUiLocale}
                    styleOverrides={styleOverrides}
                    showAnswerResponseButton={showAnswerResponseButton}
                    answerResponseCounts={answerResponseCounts}
                    fetchExternalDoenetML={fetchExternalDoenetML}
                    requestScrollTo={requestScrollTo}
                    onSourcePositionClick={handleSourcePositionClick}
                    scrollToSourceOffset={scrollToSourceOffset}
                />
            </div>
        </div>
    );

    const viewerFirst = panelLocation === "start" || panelLocation === "top";

    return (
        // A third provider, between the one `doenetml.tsx` mounts from the
        // props and the one `DocViewer` mounts once it has parsed the source.
        // Everything the editor draws reads `editorLocale` from here; the
        // viewer nests its own inside and wins for the document itself, which
        // is the same split as before — the two only ever differ while the
        // first parse is still in flight.
        <I18nProvider translate={translate} locale={editorLocale}>
            <div data-theme={darkMode} style={{ display: "contents" }}>
                <ResizablePanelPair
                    panelA={viewerFirst ? viewerPanel : editorPanel}
                    panelB={viewerFirst ? editorPanel : viewerPanel}
                    preferredDirection={
                        panelLocation === "bottom" || panelLocation === "top"
                            ? "vertical"
                            : "horizontal"
                    }
                    width={width}
                    height={height}
                    border={border}
                />
            </div>
        </I18nProvider>
    );
});
