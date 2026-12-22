import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import {
    darkModeSelector,
    renderingOnServerSelector,
} from "../../state/redux-slices/global";
import { doenetGlobalConfig } from "../../global-config";
import {
    ResizableCollapsiblePanelPair,
    ResizablePanelPair,
    UiButton,
} from "@doenet/ui-components";
import { useTabStore } from "@ariakit/react";
import { nanInfinityReviver, type DiagnosticRecord } from "@doenet/utils";
import { prettyPrint } from "@doenet/parser/pretty-printer";
import type { LSP } from "@doenet/codemirror";
import type { HelpContent } from "@doenet/lsp-tools";
import {
    AccessibilityStatusButton,
    EmptyHelpPanel,
    CodeEditorFooter,
    CodeEditorTabPanels,
    diagnosticsByTab,
    formatResponse,
    type CodeEditorTabId,
    type SubmittedResponse,
} from "./_code-editor-panels";
import { isMacPlatform, isSaveShortcutKeydown } from "@doenet/utils";
import { RxUpdate } from "react-icons/rx";
import { BsExclamationTriangleFill } from "react-icons/bs";
import VariantSelect from "./_variant-select";
import { useT } from "../../i18n";
import "./code-editor.css";
import "./code-editor-help.css";
import { useElementId } from "../utils";

// The editor is loaded when a document first draws one, so a document
// without one does not load it.
const CodeMirror = React.lazy(() =>
    import("@doenet/codemirror").then((m) => ({ default: m.CodeMirror })),
);
// Context help, with the schema it describes tags from, is loaded when
// it is first shown.
const ContextHelpPanel = React.lazy(() =>
    import("./_context-help-panel").then((m) => ({
        default: m.ContextHelpPanel,
    })),
);
const TAB_IDS: CodeEditorTabId[] = [
    "errors",
    "warnings",
    "info",
    "accessibility",
    "responses",
    "help",
];
/** Where the current viewer's documentation lives (`DEFAULT_DOCS_URL`). */
const DOCS_URL = "https://docs.doenet.org/0.8";
const HELP_NONE: HelpContent = { kind: "none" };
// The results are a document of their own, drawn by `DoenetML` in a store
// of its own; loaded with the first code editor that shows them.
const DoenetML = React.lazy(() =>
    import("../../DoenetML").then((m) => ({ default: m.DoenetML })),
);

type CodeEditorData = {
    props: {
        /** The edit in progress, else the value. */
        immediateValue: string;
        /** The committed value. */
        value: string;
        /** CSS sizes. */
        width: string;
        height: string;
        readOnly: boolean;
        /** Whether the author asked for the DoenetML's results beside it. */
        showResults: boolean;
        showFormatter: boolean;
        resultsLocation: "bottom" | "top" | "start" | "end" | "left" | "right";
        /** The tab the panel opens on: `first` (context help), `none`
         * (closed) or a tab's name. Not sent by the cells core yet
         * (#2923), so `first`. */
        initialOpenTab?: string;
    };
};

/** How long typing pauses before the edit is committed, as the current
 * viewer's editor waits. */
const COMMIT_DELAY_MS = 3000;

/**
 * CodeEditor: a DoenetML editor (`@doenet/codemirror`). Each change is the
 * edit in progress (`updateImmediateValue`); it is committed
 * (`updateValue`) when the editor loses focus or typing pauses for three
 * seconds, as the current viewer does. Drawn in the current viewer's
 * editor frame and with its stylesheet: an editor panel, and with
 * `showResults` a viewer panel beside it (`resultsLocation`), in a
 * resizable pair. The viewer draws the source as of its Update button
 * (or Cmd/Ctrl+S) as a document of its own, with its own store and worker,
 * its ids prefixed by the editor's (`<id>::`).
 */
export const CodeEditor: BasicComponent<CodeEditorData> = ({
    node,
    htmlId,
}) => {
    const dispatch = useAppDispatch();
    const onServer = useAppSelector(renderingOnServerSelector);
    const darkMode = useAppSelector(darkModeSelector);
    const {
        immediateValue,
        width,
        height,
        readOnly,
        showResults,
        resultsLocation,
        showFormatter,
        initialOpenTab = "first",
    } = node.data.props;
    const id = node.data.id;

    // What the editor holds: the core's edit, unless it is one the student
    // typed (the core's answer to a keystroke may arrive after the next),
    // which the editor already shows or has moved past.
    const [text, setText] = React.useState(immediateValue);
    const sent = React.useRef(immediateValue);
    const typed = React.useRef(new Set<string>());
    React.useEffect(() => {
        if (typed.current.has(immediateValue)) {
            if (immediateValue === sent.current) typed.current.clear();
            return;
        }
        typed.current.clear();
        sent.current = immediateValue;
        setText(immediateValue);
    }, [immediateValue]);

    const timer = React.useRef<number | null>(null);
    const pending = React.useRef(false);
    const commit = React.useCallback(() => {
        if (timer.current !== null) {
            window.clearTimeout(timer.current);
            timer.current = null;
        }
        if (!pending.current) return;
        pending.current = false;
        const action: Action = {
            component: "codeEditor",
            componentIdx: id,
            actionName: "updateValue",
            args: {},
        };
        dispatch(coreActions.dispatchAction(action));
    }, [dispatch, id]);
    React.useEffect(() => commit, [commit]);

    const onChange = React.useCallback(
        (source: string) => {
            if (source === sent.current) return;
            sent.current = source;
            typed.current.add(source);
            setText(source);
            pending.current = true;
            const action: Action = {
                component: "codeEditor",
                componentIdx: id,
                actionName: "updateImmediateValue",
                args: { text: source },
            };
            dispatch(coreActions.dispatchAction(action));
            if (timer.current !== null) window.clearTimeout(timer.current);
            timer.current = window.setTimeout(commit, COMMIT_DELAY_MS);
        },
        [dispatch, id, commit],
    );

    // The source the viewer draws: the editor's, as of the last Update, as
    // the current viewer's editor does it.
    const [viewerSource, setViewerSource] = React.useState(immediateValue);
    const codeChanged = text !== viewerSource;
    // Whether the reader has done something in the viewer since it was
    // drawn, which Reset undoes by drawing it again; and the answers they
    // submitted there. Both from the events the viewer's document sends
    // (`SPLICE.sendEvent`), as the current viewer's editor learns them.
    const [documentInteracted, setDocumentInteracted] = React.useState(false);
    const [viewerResetNum, setViewerResetNum] = React.useState(0);
    const [responses, setResponses] = React.useState<SubmittedResponse[]>([]);
    // Its id, and its results document's: one of its own when it has no
    // `htmlId`, so two editors' results don't share their ids or messages.
    const elementId = useElementId(htmlId);
    const activityId = elementId;
    React.useEffect(() => {
        function listener(event: MessageEvent) {
            if (event.data?.subject !== "SPLICE.sendEvent") return;
            const data = event.data.data;
            if (data?.activityId !== activityId) return;
            if (data.verb !== "experienced" && data.verb !== "isVisible") {
                setDocumentInteracted(true);
            }
            if (data.verb !== "submitted") return;
            const answerId = JSON.parse(data.object).rootName;
            if (!answerId) return;
            const result = JSON.parse(data.result, nanInfinityReviver);
            const { response, componentTypes } = result;
            if (
                response === undefined ||
                componentTypes === undefined ||
                response.length !== componentTypes.length
            ) {
                return;
            }
            setResponses((was) => [
                ...was,
                {
                    answerId,
                    response: formatResponse(
                        response,
                        componentTypes,
                        result.responseSources,
                    ),
                    creditAchieved: result.creditAchieved,
                    submittedAt: new Date().toLocaleTimeString(),
                },
            ]);
        }
        window.addEventListener("message", listener);
        return () => window.removeEventListener("message", listener);
    }, [activityId]);
    // The viewer's variants: the one it drew (from 1) and all it could,
    // which the variant picker shows when there is more than one.
    const [variants, setVariants] = React.useState<{
        index: number;
        allPossibleVariants: string[];
    }>({ index: 1, allPossibleVariants: [] });
    const onGeneratedVariant = React.useCallback(
        (x: { variantInfo: unknown; allPossibleVariants: unknown }) => {
            const all = x.allPossibleVariants;
            const index = (x.variantInfo as { index?: unknown } | null)?.index;
            if (!Array.isArray(all) || typeof index !== "number") return;
            setVariants((was) =>
                was.index === index &&
                was.allPossibleVariants.length === all.length &&
                all.every((v, i) => v === was.allPossibleVariants[i])
                    ? was
                    : { index, allPossibleVariants: all },
            );
        },
        [],
    );

    const updateViewer = React.useCallback(() => {
        if (!codeChanged && !documentInteracted) return;
        setDocumentInteracted(false);
        setResponses([]);
        if (codeChanged) {
            setViewerSource(text);
            commit();
        } else {
            setViewerResetNum((n) => n + 1);
        }
    }, [codeChanged, documentInteracted, text, commit]);
    const t = useT();
    const updateAction = codeChanged ? "update" : "reset";
    const updateWord = t(
        "editor-update-viewer",
        { action: updateAction },
        codeChanged ? "Update" : "Reset",
    );
    const shortcut = isMacPlatform() ? "cmd+s" : "ctrl+s";
    // Cmd/Ctrl+S in the editor updates the viewer, as the current viewer's.
    const onKeyDown = (event: React.KeyboardEvent) => {
        if (showResults && codeChanged && isSaveShortcutKeydown(event)) {
            event.preventDefault();
            updateViewer();
        }
    };

    // The tab panels below the editor: open on context help, as the
    // current viewer's are; a footer tab toggles its panel.
    const openTab = TAB_IDS.includes(initialOpenTab as CodeEditorTabId)
        ? (initialOpenTab as CodeEditorTabId)
        : null;
    const tabStore = useTabStore({
        // A tab that does not show (responses without the results)
        // falls back to the first, as in the current viewer.
        defaultSelectedId:
            openTab === "responses" && !showResults
                ? "help"
                : (openTab ?? "help"),
    });
    const selectedTabId = tabStore.useState("selectedId");
    const [panelIsOpen, setPanelIsOpen] = React.useState(
        initialOpenTab !== "none",
    );
    const activateTab = React.useCallback(
        (tabId: CodeEditorTabId) => {
            if (panelIsOpen && selectedTabId === tabId) {
                setPanelIsOpen(false);
                return;
            }
            tabStore.setSelectedId(tabId);
            setPanelIsOpen(true);
        },
        [panelIsOpen, selectedTabId, tabStore],
    );
    const [showInfoAnnotations, setShowInfoAnnotations] = React.useState(false);
    const [showAccessibilityAnnotations, setShowAccessibilityAnnotations] =
        React.useState(true);
    // The diagnostics of the document the viewer draws.
    const [diagnostics, setDiagnostics] = React.useState<DiagnosticRecord[]>(
        [],
    );
    const byTab = React.useMemo(
        () => diagnosticsByTab(diagnostics),
        [diagnostics],
    );
    // Context help for the cursor, asked of the editor's language server
    // while its tab shows, as the current viewer's editor does.
    const languageServer = React.useRef<{
        lsp: LSP;
        documentUri: string;
    } | null>(null);
    const [helpContent, setHelpContent] =
        React.useState<HelpContent>(HELP_NONE);
    const helpIsVisible = panelIsOpen && selectedTabId === "help";
    const helpIsVisibleRef = React.useRef(helpIsVisible);
    helpIsVisibleRef.current = helpIsVisible;
    const helpRequest = React.useRef(0);
    const cursorTimer = React.useRef<number | undefined>(undefined);
    const lastCursor = React.useRef<number | null>(null);
    const requestHelp = React.useCallback(async (offset: number) => {
        const mine = ++helpRequest.current;
        const server = languageServer.current;
        if (!server) return;
        try {
            const result = await server.lsp.requestContextHelp(
                server.documentUri,
                offset,
            );
            if (mine !== helpRequest.current || !helpIsVisibleRef.current) {
                return;
            }
            setHelpContent(result);
        } catch (err) {
            if (mine !== helpRequest.current) return;
            console.warn("contextHelp request failed", err);
            setHelpContent(HELP_NONE);
        }
    }, []);
    const onCursorChange = React.useCallback(
        (selection: { main: { head: number } }) => {
            const offset = selection.main.head;
            lastCursor.current = offset;
            window.clearTimeout(cursorTimer.current);
            if (!helpIsVisibleRef.current) return;
            cursorTimer.current = window.setTimeout(
                () => void requestHelp(offset),
                150,
            );
        },
        [requestHelp],
    );
    // Shown again, the help catches up with the cursor.
    React.useEffect(() => {
        if (helpIsVisible && lastCursor.current !== null) {
            void requestHelp(lastCursor.current);
        }
        if (!helpIsVisible) {
            window.clearTimeout(cursorTimer.current);
            helpRequest.current += 1;
        }
    }, [helpIsVisible, requestHelp]);
    React.useEffect(() => () => window.clearTimeout(cursorTimer.current), []);
    const help = (
        <React.Suspense fallback={<EmptyHelpPanel />}>
            <ContextHelpPanel content={helpContent} docsURL={DOCS_URL} />
        </React.Suspense>
    );

    const onFormat = (asDoenetML: boolean) => {
        prettyPrint(text, { doenetSyntax: asDoenetML, tabWidth: 2 })
            .then((printed) => onChange(printed))
            .catch((err) => console.error("codeEditor: format failed", err));
    };

    const plain = (
        <pre className="code-editor-plain" style={{ height: "100%" }}>
            {text}
        </pre>
    );
    const codeMirror = onServer ? (
        plain
    ) : (
        // The current viewer's wrapper, where it catches Cmd/Ctrl+click.
        <div style={{ display: "contents" }}>
            <React.Suspense fallback={plain}>
                <CodeMirror
                    value={text}
                    onChange={onChange}
                    onBlur={commit}
                    onCursorChange={onCursorChange}
                    languageServerRef={languageServer}
                    readOnly={readOnly}
                    darkMode={darkMode ? "dark" : "light"}
                    doenetWorkerUrl={doenetGlobalConfig.doenetWorkerUrl}
                />
            </React.Suspense>
        </div>
    );
    const editorPanel = (
        <div className="editor-panel" id={htmlId} onKeyDown={onKeyDown}>
            <div className="editor-and-collapsible-panel">
                <ResizableCollapsiblePanelPair
                    mainPanel={codeMirror}
                    subPanel={
                        <CodeEditorTabPanels
                            store={tabStore}
                            isOpen={panelIsOpen}
                            showResponses={showResults}
                            diagnostics={byTab}
                            showInfoAnnotations={showInfoAnnotations}
                            setShowInfoAnnotations={setShowInfoAnnotations}
                            showAccessibilityAnnotations={
                                showAccessibilityAnnotations
                            }
                            setShowAccessibilityAnnotations={
                                setShowAccessibilityAnnotations
                            }
                            help={help}
                            submittedResponses={responses}
                        />
                    }
                    isOpen={panelIsOpen}
                    setIsOpen={setPanelIsOpen}
                    defaultSize={25}
                    collapsedSize={10}
                />
            </div>
            <CodeEditorFooter
                store={tabStore}
                isOpen={panelIsOpen}
                activateTab={activateTab}
                showResponses={showResults}
                showFormatter={showFormatter && !readOnly}
                diagnostics={byTab}
                submittedResponsesCount={responses.length}
                onFormat={onFormat}
            />
        </div>
    );
    const theme = darkMode ? "dark" : "light";
    const border = "1px solid";

    if (!showResults || onServer) {
        return (
            <div>
                <div data-theme={theme} style={{ display: "contents" }}>
                    <div
                        style={{
                            display: "flex",
                            width,
                            height,
                            border,
                            boxSizing: "border-box",
                        }}
                    >
                        {editorPanel}
                    </div>
                </div>
            </div>
        );
    }

    const viewerPanel = (
        <div className="viewer-panel" id={`${htmlId}-viewer-panel`}>
            <div className="viewer-controls" id={`${htmlId}-viewer-controls`}>
                {!readOnly && (
                    <UiButton
                        data-test="Viewer Update Button"
                        disabled={!codeChanged && !documentInteracted}
                        title={t(
                            "editor-update-viewer-title",
                            {
                                word: updateWord,
                                shortcut: codeChanged ? shortcut : "none",
                            },
                            codeChanged
                                ? `${updateWord} Viewer ${shortcut}`
                                : `${updateWord} Viewer`,
                        )}
                        onClick={updateViewer}
                    >
                        <RxUpdate /> {updateWord}{" "}
                        {codeChanged ? (
                            <BsExclamationTriangleFill
                                fontSize="18px"
                                color="var(--mainBlue)"
                            />
                        ) : undefined}
                    </UiButton>
                )}
                {variants.allPossibleVariants.length > 1 && (
                    <VariantSelect
                        darkMode={theme}
                        array={variants.allPossibleVariants}
                        syncIndex={variants.index}
                        onChange={(index: number) =>
                            setVariants((was) => ({ ...was, index: index + 1 }))
                        }
                    />
                )}
                <AccessibilityStatusButton
                    diagnostics={byTab}
                    isReportOpen={
                        panelIsOpen && selectedTabId === "accessibility"
                    }
                    onToggle={() => activateTab("accessibility")}
                />
            </div>
            <div className="viewer" id={`${htmlId}-viewer`} tabIndex={-1}>
                <React.Suspense fallback={null}>
                    <DoenetML
                        key={viewerResetNum}
                        doenetML={viewerSource}
                        activityId={activityId}
                        prefixForIds={`${elementId}::`}
                        darkMode={theme}
                        setDiagnosticsCallback={setDiagnostics}
                        requestedVariantIndex={variants.index}
                        generatedVariantCallback={onGeneratedVariant}
                    />
                </React.Suspense>
            </div>
        </div>
    );
    const location =
        resultsLocation === "left"
            ? "start"
            : resultsLocation === "right"
              ? "end"
              : resultsLocation;
    const viewerFirst = location === "start" || location === "top";

    return (
        <div>
            <div data-theme={theme} style={{ display: "contents" }}>
                <ResizablePanelPair
                    panelA={viewerFirst ? viewerPanel : editorPanel}
                    panelB={viewerFirst ? editorPanel : viewerPanel}
                    preferredDirection={
                        location === "bottom" || location === "top"
                            ? "vertical"
                            : "horizontal"
                    }
                    width={width}
                    height={height}
                    border={border}
                />
            </div>
        </div>
    );
};
