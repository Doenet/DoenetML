import React from "react";
import { CodeMirror } from "@doenet/codemirror";
import { ResizablePanelPair } from "./components/resizable-panel-pair";
import { DoenetMLWithStore } from "../DoenetML";
import { VscWarning, VscCloudDownload } from "react-icons/vsc";
import { RxUpdate } from "react-icons/rx";

import "./editor-viewer.css";
import { prettyPrint } from "@doenet/parser/pretty-printer";
import { DownloadMarkdownDropdownItem } from "./components/download-markdown";
import { Provider } from "react-redux";
import type { DoenetStore } from "../state/store";
import { useDoenetStore } from "../state/use-doenet-store";
import { DownloadPretextDropdownItem } from "./components/download-pretext";
import { DownloadInspector } from "./components/download-inspector";
import { DiagnosticsList } from "./components/diagnostics-list";
import type { DiagnosticFormatter } from "@doenet/i18n";
import { Alert } from "./components/ui/alert";
import { Button } from "./components/ui/button";
import { ButtonGroup } from "./components/ui/button-group";
import { Dropdown } from "./components/ui/dropdown";
import { isSaveShortcutKeydown, isMacPlatform } from "@doenet/utils";
import { doenetGlobalConfig } from "../global-config";
import { useT } from "../i18n";

// Injected by vite
declare const DOENETML_VERSION: string;

/**
 * The cells core's WebAssembly, served beside its worker: the editor's
 * language server resolves names and reports the core's diagnostics on it,
 * through the core API, as the viewer beside it computes the document on it.
 * `undefined` in a build with no cells core.
 */
export function cellsWasmUrl(): string | undefined {
    const workerUrl = doenetGlobalConfig.doenetCellsWorkerUrl;
    if (!workerUrl) return undefined;
    try {
        return new URL("cells_wasm_bg.wasm", workerUrl).href;
    } catch {
        return undefined;
    }
}

export type EditorViewerProps = {
    doenetML: string;
    /** Called whenever the source in the editor changes. */
    onChange?: (source: string) => void;
    /** Renders a diagnostic in the language of the editor's chrome: a
     * formatter a host makes with `@doenet/i18n`'s
     * `createDiagnosticFormatter`, from the copy of `@doenet/i18n` the rest
     * of its page uses. Without one, the worker's English is shown. */
    diagnosticFormatter?: DiagnosticFormatter;
    /** Where the viewer sits beside the code, as `DoenetEditor`'s prop:
     * after it ("end", the default) or before it ("start"), or below
     * ("bottom") or above ("top") it. */
    viewerLocation?: "start" | "end" | "top" | "bottom";
    /** Whether the Pretty Print button shows, as `DoenetEditor`'s prop
     * (shown unless false). */
    showFormatter?: boolean;
    /** The store to show the document from (`createDoenetStore`), for a
     * page that reads the document's worker or state itself, as the dev
     * page does; without one, the editor makes its own. */
    store?: DoenetStore;
};

/**
 * A component that renders a source editor and rendered doenetml side-by-side.
 */
export function EditorViewer({
    doenetML = "",
    onChange,
    diagnosticFormatter,
    viewerLocation = "end",
    showFormatter = true,
    store: givenStore,
}: EditorViewerProps) {
    // The viewer's and the diagnostics' store: one per editor.
    const t = useT();
    const store = useDoenetStore(givenStore);
    const [sourceForRender, setSourceForRender] = React.useState(doenetML);
    const [sourceInEditor, setSourceInEditor] = React.useState(doenetML);
    const [formatMode, setFormatMode] = React.useState<"doenetml" | "xml">(
        "doenetml",
    );
    const [showDownloadInspector, setShowDownloadInspector] =
        React.useState(false);
    const [fileList, setFileList] = React.useState<Record<string, string>>({});
    const [errors, setErrors] = React.useState<string[]>([]);
    const [_errorsVisible, setErrorsVisible] = React.useState(false);
    const errorsVisible = !(errors.length === 0) && _errorsVisible;
    const addError = (error: string) => {
        setErrors((errors) => [...errors, error]);
        setErrorsVisible(true);
    };

    const setFiles = (files: Record<string, string>) => {
        setFileList(files);
        setShowDownloadInspector(true);
    };

    const canRefresh = sourceInEditor !== sourceForRender;
    const updateWord = t(
        "editor-update-viewer",
        { action: "update" },
        "Update",
    );
    const shortcut = !canRefresh
        ? "none"
        : isMacPlatform()
          ? "cmd+s"
          : "ctrl+s";
    // Mirror the latest editor and rendered source in refs so `doRefresh` can
    // stay stable (i.e., with empty deps).
    const sourceInEditorRef = React.useRef(sourceInEditor);
    sourceInEditorRef.current = sourceInEditor;
    const sourceForRenderRef = React.useRef(sourceForRender);
    sourceForRenderRef.current = sourceForRender;
    const doRefresh = React.useCallback(() => {
        // No-op unless the editor source differs from the rendered source so
        // that triggering a refresh (e.g. via Ctrl/Cmd+S) when nothing has
        // changed does not clear the error list or re-render needlessly.
        if (sourceInEditorRef.current === sourceForRenderRef.current) {
            return;
        }
        setErrors([]);
        setSourceForRender(sourceInEditorRef.current);
    }, []);

    const editorViewerRef = React.useRef<HTMLDivElement>(null);
    React.useEffect(() => {
        const container = editorViewerRef.current;
        if (!container) {
            return;
        }
        const handleKeyDown = (event: KeyboardEvent) => {
            if (isSaveShortcutKeydown(event)) {
                event.preventDefault();
                event.stopPropagation();
                doRefresh();
            }
        };
        container.addEventListener("keydown", handleKeyDown);
        return () => {
            container.removeEventListener("keydown", handleKeyDown);
        };
    }, [doRefresh]);

    const doPrettyPrint = React.useCallback(() => {
        prettyPrint(sourceInEditor, {
            doenetSyntax: formatMode === "doenetml",
            tabWidth: 2,
        }).then((prettySource) => {
            setSourceInEditor(prettySource);
        });
    }, [formatMode, sourceInEditor]);

    const viewerFirst = viewerLocation === "start" || viewerLocation === "top";
    const viewerPanel = (
        <DoenetMLWithStore store={store} doenetML={sourceForRender} />
    );
    const codePanel = (
        <div className="editor-panel">
            <div className="editor-panel-codemirror">
                <CodeMirror
                    value={sourceInEditor}
                    cellsWasmUrl={cellsWasmUrl()}
                    onChange={(source) => {
                        if (source !== sourceInEditor) {
                            setSourceInEditor(source);
                            onChange?.(source);
                        }
                    }}
                />
            </div>
            <DiagnosticsList format={diagnosticFormatter} />
            <div className="editor-panel-footer">
                {showFormatter && (
                    <Dropdown>
                        <ButtonGroup>
                            <Button
                                size="sm"
                                variant="secondary"
                                onClick={doPrettyPrint}
                            >
                                {t("editor-pretty-print")}
                            </Button>
                            <Dropdown.Toggle size="sm" split />
                        </ButtonGroup>
                        <Dropdown.Menu>
                            <Dropdown.Item
                                active={formatMode === "doenetml"}
                                onClick={() => setFormatMode("doenetml")}
                            >
                                {t("editor-as-doenetml")}
                            </Dropdown.Item>
                            <Dropdown.Item
                                active={formatMode === "xml"}
                                onClick={() => setFormatMode("xml")}
                            >
                                {t("editor-as-xml")}
                            </Dropdown.Item>
                        </Dropdown.Menu>
                    </Dropdown>
                )}
                <Dropdown>
                    <Dropdown.Toggle
                        size="sm"
                        className="icon-button"
                        title={
                            canRefresh
                                ? t("editor-export-out-of-sync")
                                : t("editor-export-title")
                        }
                    >
                        {canRefresh ? <VscWarning /> : <VscCloudDownload />}{" "}
                        {t("editor-export")}
                    </Dropdown.Toggle>
                    <Dropdown.Menu>
                        <DownloadMarkdownDropdownItem
                            setFiles={setFiles}
                            setError={addError}
                        />
                        <DownloadPretextDropdownItem
                            setFiles={setFiles}
                            setError={addError}
                        />
                    </Dropdown.Menu>
                </Dropdown>
            </div>
        </div>
    );

    return (
        <Provider store={store}>
            <DownloadInspector
                fileList={fileList}
                show={showDownloadInspector}
                setShow={setShowDownloadInspector}
            />
            <div className="editor-viewer" ref={editorViewerRef} tabIndex={-1}>
                <div className="editor-viewer-header">
                    <Button
                        size="sm"
                        variant="secondary"
                        className="icon-button"
                        // As `DoenetViewer`'s editor (`ViewerControlsBar`):
                        // "Update", with its tooltip and data-test. It has
                        // no "Reset" form here: the prototype doesn't track
                        // a reader's changes to the document.
                        data-test="Viewer Update Button"
                        disabled={!canRefresh}
                        title={t(
                            "editor-update-viewer-title",
                            { word: updateWord, shortcut },
                            shortcut === "none"
                                ? `${updateWord} Viewer`
                                : `${updateWord} Viewer ${shortcut}`,
                        )}
                        onClick={doRefresh}
                    >
                        <RxUpdate /> {updateWord}
                    </Button>
                    <div>
                        {t("editor-version", { version: DOENETML_VERSION })}
                    </div>
                </div>
                {errorsVisible && (
                    <Alert
                        variant="danger"
                        onClose={() => {
                            setErrorsVisible(false);
                            setErrors([]);
                        }}
                        dismissible
                    >
                        <Alert.Heading>
                            {t("editor-errors-heading")}
                        </Alert.Heading>
                        {errors.map((error, i) => (
                            <p key={i}>{error}</p>
                        ))}
                    </Alert>
                )}
                <div className="editor-viewer-panels">
                    <ResizablePanelPair
                        direction={
                            viewerLocation === "top" ||
                            viewerLocation === "bottom"
                                ? "vertical"
                                : "horizontal"
                        }
                        panelA={viewerFirst ? viewerPanel : codePanel}
                        panelB={viewerFirst ? codePanel : viewerPanel}
                    />
                </div>
            </div>
        </Provider>
    );
}
