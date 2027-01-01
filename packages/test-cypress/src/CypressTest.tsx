import React, { useState, useEffect, useMemo, useRef } from "react";
import {
    DoenetEditor,
    DoenetViewer,
    type DoenetEditorHandle,
} from "@doenet/doenetml";
import { Button } from "@doenet/ui-components";

import { defaultUsePrototype } from "./viewer-choice";

// Lazy-load the prototype renderer so its stylesheet (which starts with a
// Tailwind preflight reset) is only applied when a spec actually renders the
// prototype. A static import would leak that global CSS into the
// `@doenet/doenetml` viewer used by the existing specs and change their layout.
//
// That stylesheet has `@font-face` rules of its own for Open Sans, which hide
// the faces the page already loaded. MathJax sizes an expression once, to the
// text around it when it typesets it, so load the new faces before anything is
// drawn: math typeset before they arrive stays too small. Only the new ones:
// by then the page may hold MathJax's faces, dozens that no text needs.
async function loadPrototypeRenderer() {
    const before = new Set(document.fonts);
    const module = await import("./PrototypeRenderer");
    await Promise.allSettled(
        [...document.fonts]
            .filter((face) => !before.has(face))
            .map((face) => face.load()),
    );
    return module;
}
const PrototypeViewer = React.lazy(loadPrototypeRenderer);
const PrototypeEditor = React.lazy(async () => ({
    default: (await loadPrototypeRenderer()).PrototypeEditor,
}));

// A spec posts its document once the page has loaded, which can be before React
// has drawn `CypressTest` and so before anything handles it: the document was
// then lost, and the page stayed empty. What comes that early is kept, and
// posted again once the page handles messages.
const earlyMessages: unknown[] = [];
function keepEarlyMessage(e: MessageEvent) {
    if (!window.onmessage) {
        earlyMessages.push(e.data);
    }
}
window.addEventListener("message", keepEarlyMessage);

export function CypressTest() {
    const defaultTestSettings: {
        updateNumber: number;
        attemptNumber: number;
        controlsVisible: boolean;
        showCorrectness: boolean;
        readOnly: boolean;
        showFeedback: boolean;
        showHints: boolean;
        allowLoadState: boolean;
        allowSaveState: boolean;
        saveRendererState: boolean;
        hostKeepsState: boolean;
        allowSaveEvents: boolean;
        autoSubmit: boolean;
        render: boolean;
        darkMode: "light" | "dark";
        showEditor: boolean;
        viewerLocation: "start" | "end" | "bottom" | "top";
        includeVariantSelector: boolean;
    } = {
        updateNumber: 0,
        attemptNumber: 1,
        controlsVisible: false,
        showCorrectness: true,
        readOnly: false,
        showFeedback: true,
        showHints: true,
        allowLoadState: false,
        allowSaveState: false,
        saveRendererState: false,
        hostKeepsState: false,
        allowSaveEvents: false,
        autoSubmit: false,
        render: true,
        darkMode: "light",
        showEditor: false,
        viewerLocation: "end",
        includeVariantSelector: false,
    };

    //@ts-ignore
    let testSettings = JSON.parse(localStorage.getItem("test settings"));
    if (!testSettings) {
        testSettings = defaultTestSettings;
        localStorage.setItem(
            "test settings",
            JSON.stringify(defaultTestSettings),
        );
    }

    const [
        {
            doenetMLstring,
            attemptNumber,
            externalDoenetMLs,
            answerResponseCounts,
            doenetImagesUrl,
            usePrototype,
            initialState,
        },
        setBaseState,
    ] = useState<{
        doenetMLstring: string | null;
        attemptNumber: number;
        externalDoenetMLs: Record<string, string>;
        answerResponseCounts?: Record<string, number>;
        doenetImagesUrl?: string;
        usePrototype?: boolean;
        initialState?: Record<string, any>;
    }>({
        doenetMLstring: null,
        attemptNumber: testSettings.attemptNumber,
        externalDoenetMLs: {},
        usePrototype: defaultUsePrototype(),
    });

    const [updateNumber, setUpdateNumber] = useState(testSettings.updateNumber);
    const [controlsVisible, setControlsVisible] = useState(
        testSettings.controlsVisible,
    );
    const [showCorrectness, setShowCorrectness] = useState(
        testSettings.showCorrectness,
    );
    const [readOnly, setReadOnly] = useState(testSettings.readOnly);
    const [showFeedback, setShowFeedback] = useState(testSettings.showFeedback);
    const [showHints, setShowHints] = useState(testSettings.showHints);

    const [darkMode, setDarkMode] = useState(testSettings.darkMode);

    const [allowLoadState, setAllowLoadState] = useState(
        testSettings.allowLoadState,
    );
    const [allowSaveState, setAllowSaveState] = useState(
        testSettings.allowSaveState,
    );
    const [saveRendererState, setSaveRendererState] = useState(
        testSettings.saveRendererState,
    );
    // Whether this page keeps the state the viewer reports, through a
    // reload too, and gives it back, as a host does.
    const [hostKeepsState, setHostKeepsState] = useState(
        testSettings.hostKeepsState,
    );
    const [allowSaveEvents, setAllowSaveEvents] = useState(
        testSettings.allowSaveEvents,
    );
    const [autoSubmit, setAutoSubmit] = useState(testSettings.autoSubmit);
    const [render, setRender] = useState(testSettings.render);

    const [showEditor, setShowEditor] = useState(testSettings.showEditor);
    const [viewerLocation, setViewerLocation] = useState(
        testSettings.viewerLocation,
    );
    const [includeVariantSelector, setIncludeVariantSelector] = useState(
        testSettings.includeVariantSelector,
    );
    // For Cypress tests of click-to-navigate: set via `scrollToSourceOffset`
    // in a postMessage to scroll the viewer to that source character offset.
    const [scrollToSourceOffset, setScrollToSourceOffset] = useState<
        number | null
    >(null);
    // Locale settings a spec can drive without reloading, so a test can show
    // that `uiLocale` retranslates the chrome in place while `documentLocale`
    // rebuilds the core.
    const [documentLocale, setDocumentLocale] = useState<string | null>(null);
    const [uiLocale, setUiLocale] = useState<string | null>(null);
    // Props for the editor alone (`initialOpenTab`, `showHelp`, …), as a
    // component spec mounts it with, posted as `editorProps` with the
    // `doenetML` the editor is mounted for: the editor reads some of them
    // only at mount. None until a spec posts them.
    const [editorProps, setEditorProps] = useState<Record<string, unknown>>({});
    // Lets a spec take the virtual keyboard away, as a host embedding the
    // viewer without one does.
    const [addVirtualKeyboard, setAddVirtualKeyboard] = useState(true);
    const diagnosticsSummaryRef = useRef<Record<string, number> | null>(null);
    const diagnosticsSummaryCallsRef = useRef<
        { summary: Record<string, number>; doenetML: string }[]
    >([]);
    // The editor's handle, so a spec can call it as a host does
    // (`updateRenderedView`, `openDiagnosticsTab`, `closeDiagnosticsPanel`).
    const editorRef = useRef<DoenetEditorHandle>(null);

    useEffect(() => {
        (window as any).returnDiagnosticsSummaryCallbackValue = (): Record<
            string,
            number
        > | null => {
            return diagnosticsSummaryRef.current;
        };
        (window as any).returnDiagnosticsSummaryCallbackCalls = (): {
            summary: Record<string, number>;
            doenetML: string;
        }[] => {
            return diagnosticsSummaryCallsRef.current.slice();
        };
        (window as any).updateRenderedView = () =>
            editorRef.current?.updateRenderedView();
        (window as any).openDiagnosticsTab = (tab: string) =>
            editorRef.current?.openDiagnosticsTab(tab as any);
        (window as any).closeDiagnosticsPanel = () =>
            editorRef.current?.closeDiagnosticsPanel();
        return () => {
            delete (window as any).returnDiagnosticsSummaryCallbackValue;
            delete (window as any).returnDiagnosticsSummaryCallbackCalls;
            delete (window as any).updateRenderedView;
            delete (window as any).openDiagnosticsTab;
            delete (window as any).closeDiagnosticsPanel;
        };
    }, []);

    // Reset diagnostics tracking when new DoenetML is posted to avoid stale values
    useEffect(() => {
        window.removeEventListener("message", keepEarlyMessage);
        for (const data of earlyMessages.splice(0)) {
            window.postMessage(data, "*");
        }
    }, []);

    useEffect(() => {
        diagnosticsSummaryRef.current = null;
        diagnosticsSummaryCallsRef.current = [];
    }, [doenetMLstring]);

    const solutionDisplayMode = "button" as const;

    // requestedVariantIndex is undefined by default so that viewer
    // will use attemptNumber for variant
    // unless get a message (from cypress) to select a particular variant
    let requestedVariantIndex = useRef(undefined);

    //For Cypress Test Use
    window.onmessage = (e) => {
        let newDoenetMLstring: string | null = null;
        let newAttemptNumber = attemptNumber;
        let newExternalDoenetMLs: Record<string, string> = {};
        let newAnswerResponseCounts: Record<string, number> | undefined =
            undefined;
        let newDoenetImagesUrl: string | undefined = undefined;
        // A saved state to load, as a host passes back the last
        // `state` its `reportScoreAndStateCallback` (or, with none, the
        // page's `SPLICE.reportScoreAndState` message) gave it. Only for
        // this message's document: a later one without it starts afresh.
        let newInitialState: Record<string, any> | undefined = undefined;
        // Keep the selected renderer sticky across incremental messages (e.g. a
        // later message that only changes `attemptNumber` or re-sends
        // `doenetML`): default to the current values and only override when the
        // message explicitly includes these fields.
        let newUsePrototype: boolean | undefined = usePrototype;

        if (e.data.doenetML !== undefined) {
            newDoenetMLstring = e.data.doenetML;
        }

        if (e.data.darkMode !== undefined) {
            setDarkMode(e.data.darkMode);
            testSettings.darkMode = e.data.darkMode;
            localStorage.setItem("test settings", JSON.stringify(testSettings));
        }

        if (e.data.requestedVariantIndex !== undefined) {
            requestedVariantIndex.current = e.data.requestedVariantIndex;
        }
        if (e.data.attemptNumber !== undefined) {
            newAttemptNumber = e.data.attemptNumber;
            testSettings.attemptNumber = newAttemptNumber;
            localStorage.setItem("test settings", JSON.stringify(testSettings));
        }

        if (e.data.externalDoenetMLs !== undefined) {
            newExternalDoenetMLs = e.data.externalDoenetMLs;
        }

        if (e.data.answerResponseCounts !== undefined) {
            newAnswerResponseCounts = e.data.answerResponseCounts;
        }

        if (e.data.doenetImagesUrl !== undefined) {
            newDoenetImagesUrl = e.data.doenetImagesUrl;
        }

        if (e.data.usePrototype !== undefined) {
            newUsePrototype = e.data.usePrototype;
        }

        if (e.data.initialState !== undefined) {
            newInitialState = e.data.initialState;
        }

        if (e.data.scrollToSourceOffset !== undefined) {
            setScrollToSourceOffset(e.data.scrollToSourceOffset);
        }

        if (e.data.documentLocale !== undefined) {
            setDocumentLocale(e.data.documentLocale);
        }

        if (e.data.uiLocale !== undefined) {
            setUiLocale(e.data.uiLocale);
        }

        if (e.data.editorProps !== undefined) {
            setEditorProps(e.data.editorProps);
        }

        if (e.data.addVirtualKeyboard !== undefined) {
            setAddVirtualKeyboard(e.data.addVirtualKeyboard);
        }

        // don't do anything if receive a message from another source (like the youtube player)
        if (
            typeof newDoenetMLstring === "string" ||
            newAttemptNumber !== attemptNumber
        ) {
            setBaseState({
                doenetMLstring: newDoenetMLstring,
                attemptNumber: newAttemptNumber,
                externalDoenetMLs: newExternalDoenetMLs,
                answerResponseCounts: newAnswerResponseCounts,
                doenetImagesUrl: newDoenetImagesUrl,
                usePrototype: newUsePrototype,
                initialState: newInitialState,
            });
        }
    };

    // Kept per attempt and document, in the page's `localStorage`, which
    // Cypress clears before each test. Read once per load of a document:
    // what is reported after that is for the next one.
    const keptStateKey = `kept state|${attemptNumber}|${doenetMLstring}`;
    const keptState = useMemo(() => {
        const kept = hostKeepsState && localStorage.getItem(keptStateKey);
        return kept ? JSON.parse(kept) : undefined;
    }, [hostKeepsState, keptStateKey, updateNumber]);

    let controls: React.JSX.Element | null = null;
    let buttonText = "show";
    if (controlsVisible) {
        buttonText = "hide";
        controls = (
            <div style={{ padding: "8px" }}>
                <div>
                    <button
                        id="testRunner_resetControls"
                        onClick={() => {
                            localStorage.setItem(
                                "test settings",
                                JSON.stringify(defaultTestSettings),
                            );
                            location.pathname = "/test";
                        }}
                    >
                        Reset
                    </button>
                </div>
                <hr />
                <div>
                    <label>
                        Attempt Number: {attemptNumber}{" "}
                        <button
                            id="testRunner_newAttempt"
                            onClick={() => {
                                testSettings.attemptNumber =
                                    testSettings.attemptNumber + 1;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setBaseState((was) => {
                                    let newObj = { ...was };
                                    newObj.attemptNumber++;
                                    return newObj;
                                });
                            }}
                        >
                            New Attempt
                        </button>{" "}
                        <button
                            onClick={() => {
                                testSettings.attemptNumber = 1;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setBaseState((was) => {
                                    let newObj = { ...was };
                                    newObj.attemptNumber = 1;
                                    return newObj;
                                });
                            }}
                        >
                            Reset Attempt Number
                        </button>
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_showCorrectness"
                            type="checkbox"
                            checked={showCorrectness}
                            onChange={() => {
                                testSettings.showCorrectness =
                                    !testSettings.showCorrectness;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setShowCorrectness((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Show Correctness
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_readOnly"
                            type="checkbox"
                            checked={readOnly}
                            onChange={() => {
                                testSettings.readOnly = !testSettings.readOnly;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setReadOnly((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Read Only
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_showFeedback"
                            type="checkbox"
                            checked={showFeedback}
                            onChange={() => {
                                testSettings.showFeedback =
                                    !testSettings.showFeedback;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setShowFeedback((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Show Feedback
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_showHints"
                            type="checkbox"
                            checked={showHints}
                            onChange={() => {
                                testSettings.showHints =
                                    !testSettings.showHints;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setShowHints((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Show Hints
                    </label>
                </div>
                <hr />
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_allowLoadState"
                            type="checkbox"
                            checked={allowLoadState}
                            onChange={() => {
                                testSettings.allowLoadState =
                                    !testSettings.allowLoadState;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setAllowLoadState((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Allow Load Page State
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_allowSaveState"
                            type="checkbox"
                            checked={allowSaveState}
                            onChange={() => {
                                testSettings.allowSaveState =
                                    !testSettings.allowSaveState;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setAllowSaveState((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Allow Save Page State
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_saveRendererState"
                            type="checkbox"
                            checked={saveRendererState}
                            onChange={() => {
                                testSettings.saveRendererState =
                                    !testSettings.saveRendererState;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setSaveRendererState((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Allow Save Page State
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_hostKeepsState"
                            type="checkbox"
                            checked={hostKeepsState}
                            onChange={() => {
                                testSettings.hostKeepsState =
                                    !testSettings.hostKeepsState;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setHostKeepsState((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Keep Reported State, as a Host
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_allowSaveEvents"
                            type="checkbox"
                            checked={allowSaveEvents}
                            onChange={() => {
                                testSettings.allowSaveEvents =
                                    !testSettings.allowSaveEvents;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setAllowSaveEvents((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Allow Save Events
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_autoSubmit"
                            type="checkbox"
                            checked={autoSubmit}
                            onChange={() => {
                                testSettings.autoSubmit =
                                    !testSettings.autoSubmit;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setAutoSubmit((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Auto Submit Answers
                    </label>
                </div>
                <hr />
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_render"
                            type="checkbox"
                            checked={render}
                            onChange={() => {
                                testSettings.render = !testSettings.render;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setRender((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Render
                    </label>
                </div>
                <hr />
                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_darkMode"
                            type="checkbox"
                            checked={darkMode === "dark"}
                            onChange={() => {
                                setDarkMode(
                                    darkMode === "dark" ? "light" : "dark",
                                );
                            }}
                        />
                        Dark Mode
                    </label>
                </div>

                <div>
                    <label>
                        {" "}
                        <input
                            id="testRunner_showEditor"
                            type="checkbox"
                            checked={showEditor}
                            onChange={() => {
                                testSettings.showEditor =
                                    !testSettings.showEditor;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setShowEditor((was: boolean) => !was);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                        Show Editor
                    </label>
                </div>
                <div>
                    <label>
                        Viewer location{" "}
                        <select
                            id="testRunner_viewerLocation"
                            value={viewerLocation}
                            onChange={(e) => {
                                testSettings.viewerLocation = e.target.value;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setViewerLocation(e.target.value);
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        >
                            <option value="end">end</option>
                            <option value="start">start</option>
                            <option value="top">top</option>
                            <option value="bottom">bottom</option>
                        </select>
                    </label>
                </div>
                <div>
                    <label>
                        Include Variant Selector{" "}
                        <input
                            id="testRunner_includeVariantSelector"
                            type="checkbox"
                            checked={includeVariantSelector}
                            onChange={() => {
                                testSettings.includeVariantSelector =
                                    !testSettings.includeVariantSelector;
                                localStorage.setItem(
                                    "test settings",
                                    JSON.stringify(testSettings),
                                );
                                setIncludeVariantSelector(
                                    (was: boolean) => !was,
                                );
                                setUpdateNumber((was: number) => was + 1);
                            }}
                        />
                    </label>
                </div>
            </div>
        );
    }

    /**
     * A mock function for retrieving DoenetML source from a URI,
     * using the URI `doenet:[code]`.
     */
    function fetchExternalDoenetML(sourceUri: string) {
        return new Promise<string>((resolve, reject) => {
            setTimeout(() => {
                const match = sourceUri.match(/^doenet:(\w+)/);

                if (match) {
                    const doenetML = externalDoenetMLs[match[1]];

                    if (doenetML) {
                        return resolve(doenetML);
                    }
                }
                reject(`DoenetML for "${sourceUri}" not found.`);
            });
        });
    }

    let editorOrViewer: React.JSX.Element | null = null;

    if (typeof doenetMLstring === "string") {
        // The editor: with the prototype, the same legacy editor around
        // the prototype's viewer (its `DoenetEditor`, #3967).
        const EditorComponent = usePrototype ? PrototypeEditor : DoenetEditor;
        const editor = (
            <EditorComponent
                ref={editorRef}
                key={"doenetml" + updateNumber}
                doenetML={doenetMLstring}
                addVirtualKeyboard={true}
                height="calc(100vh - 94px)"
                width="100%"
                viewerLocation={viewerLocation}
                fetchExternalDoenetML={fetchExternalDoenetML}
                showAnswerResponseButton={answerResponseCounts !== undefined}
                answerResponseCounts={answerResponseCounts}
                doenetImagesUrl={doenetImagesUrl}
                readOnly={readOnly}
                darkMode={darkMode}
                documentLocale={documentLocale}
                uiLocale={uiLocale}
                {...editorProps}
                diagnosticsSummaryCallback={(
                    nextDiagnosticsSummary: Record<string, number>,
                    nextDoenetML: string,
                ) => {
                    diagnosticsSummaryRef.current = nextDiagnosticsSummary;
                    diagnosticsSummaryCallsRef.current.push({
                        summary: nextDiagnosticsSummary,
                        doenetML: nextDoenetML,
                    });
                }}
            />
        );
        // What the viewer is given, by the old viewer and the prototype
        // alike, so a spec run on either viewer drives the same props.
        const viewerProps = {
            doenetML: doenetMLstring,
            flags: {
                showCorrectness,
                readOnly,
                solutionDisplayMode,
                showFeedback,
                showHints,
                allowLoadState: allowLoadState || hostKeepsState,
                allowSaveState: allowSaveState || hostKeepsState,
                saveRendererState,
                allowSaveEvents,
                autoSubmit,
            },
            attemptNumber,
            // `null` when the page keeps the state and has none yet: nothing is
            // saved, so the viewer needn't ask a host and wait for its answer.
            initialState:
                initialState ??
                keptState ??
                (hostKeepsState ? null : undefined),
            // The last report, and at `pagehide` one still held back, reach
            // a callback before the page is gone, as a message would not.
            reportScoreAndStateCallback: hostKeepsState
                ? ({ state }: { state: unknown }) =>
                      localStorage.setItem(keptStateKey, JSON.stringify(state))
                : undefined,
            requestedVariantIndex: requestedVariantIndex.current,
            documentStructureCallback: (args: unknown) => {
                if (typeof args === "object" && args !== null) {
                    window.postMessage({
                        ...args,
                        messageType: "documentStructure",
                    });
                }
            },
            onSourcePositionClick: (position: unknown) => {
                window.postMessage({
                    position,
                    messageType: "sourcePositionClick",
                });
            },
            scrollToSourceOffset,
            activityId: "activityIdFromCypress",
            darkMode,
            fetchExternalDoenetML,
            showAnswerResponseButton: answerResponseCounts !== undefined,
            answerResponseCounts,
            includeVariantSelector,
            doenetImagesUrl,
            addVirtualKeyboard,
            documentLocale,
            uiLocale,
        };
        const viewer = usePrototype ? (
            // The prototype renderers are driven by the FlatDast format,
            // backed by the cells core in its own `cells-worker.js`. It
            // takes every prop above, and `render` (#2918).
            <React.Suspense fallback={null}>
                <PrototypeViewer
                    key={"prototype" + updateNumber}
                    {...viewerProps}
                    render={render}
                />
            </React.Suspense>
        ) : (
            <DoenetViewer
                key={"activityViewer" + updateNumber}
                {...viewerProps}
                render={render}
            />
        );

        editorOrViewer = showEditor ? (
            <React.Suspense fallback={null}>{editor}</React.Suspense>
        ) : (
            viewer
        );
    }

    return (
        <div
            style={{
                backgroundColor: "var(--canvas)",
                color: "var(--canvasText)",
            }}
            data-theme={darkMode}
        >
            <div
                style={{
                    backgroundColor: "var(--mainGray)",
                    marginBottom: "12px",
                    padding: "8px",
                }}
            >
                <h3>
                    <div style={{ display: "flex" }}>
                        Test DoenetML for Cypress
                        <Button
                            id="testRunner_toggleControls"
                            onClick={() =>
                                setControlsVisible((was: boolean) => !was)
                            }
                            value={buttonText + " controls"}
                            style={{ marginLeft: "12px" }}
                        />
                    </div>
                </h3>
                {controls}
            </div>
            {editorOrViewer}
        </div>
    );
}
