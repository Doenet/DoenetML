import React from "react";
import { createRoot } from "react-dom/client";
import { DoenetEditor, setCellsWorkerUrl } from "../src/index";
// The prototype's own editor, which the package does not export.
import { EditorViewer } from "../src/editor/editor-viewer";
import { createDoenetStore } from "../src/state/store";
import "./main.css";

// @ts-ignore
import doenetMLstring from "./testCode.doenet?raw";

// Beside the page, which the demos site serves from a directory of its own.
setCellsWorkerUrl(new URL("doenetml-worker/index.js", document.baseURI).href);

// Which editor the page shows: by default `DoenetEditor`, the legacy
// editor around the prototype's viewer (#3967); with `?editor=prototype`,
// the prototype's own `EditorViewer`, with the state-variables panel.
const EDITOR_MODE: "legacy" | "prototype" =
    new URLSearchParams(window.location.search).get("editor") === "prototype"
        ? "prototype"
        : "legacy";

type ThemeSetting = "system" | "light" | "dark";

// The prototype editor's store, made here so the state-variables panel can
// reach the worker of the document on the page.
const store = createDoenetStore();

const SOURCE_STORAGE_KEY = "doenetml-source";

function getInitialSource(): string {
    try {
        return localStorage.getItem(SOURCE_STORAGE_KEY) ?? doenetMLstring;
    } catch {
        return doenetMLstring;
    }
}

function saveSource(source: string) {
    try {
        localStorage.setItem(SOURCE_STORAGE_KEY, source);
    } catch {
        // Ignore localStorage failures in constrained environments.
    }
}

function resetSource() {
    try {
        localStorage.removeItem(SOURCE_STORAGE_KEY);
    } catch {
        // Ignore localStorage failures in constrained environments.
    }
}

/**
 * Every component and its values, from the worker's
 * `returnAllStateVariables` (#2948): with "every prop", the cells core
 * computes the props nothing reads too. A value with no JSON form (NaN, an
 * infinity) is written as its name.
 */
function StateVariables() {
    const [dump, setDump] = React.useState<string | null>(null);
    const [unpruned, setUnpruned] = React.useState(false);

    async function refresh() {
        const worker = store.instance.worker;
        if (!worker) {
            setDump("No core loaded yet.");
            return;
        }
        try {
            const all = await worker.returnAllStateVariables(false, unpruned);
            setDump(
                JSON.stringify(
                    all,
                    (_key, v) =>
                        typeof v === "number" && !Number.isFinite(v)
                            ? String(v)
                            : v,
                    1,
                ),
            );
        } catch (e) {
            setDump(`Could not read the state variables: ${e}`);
        }
    }

    return (
        <details className="dev-state-variables">
            <summary>State variables</summary>
            <div className="dev-state-variables-toolbar">
                <button onClick={refresh}>Refresh</button>
                <label>
                    <input
                        type="checkbox"
                        checked={unpruned}
                        onChange={(e) => setUnpruned(e.target.checked)}
                    />
                    every prop
                </label>
            </div>
            {dump !== null ? <pre>{dump}</pre> : null}
        </details>
    );
}

const root = createRoot(document.getElementById("root")!);
root.render(<App />);

function App() {
    const [initialSource] = React.useState(getInitialSource);
    const [resetKey, setResetKey] = React.useState(0);
    const [darkMode, setDarkMode] = React.useState<ThemeSetting>("system");

    function handleReset() {
        resetSource();
        setResetKey((k) => k + 1);
    }

    const doenetML = resetKey === 0 ? initialSource : doenetMLstring;
    const otherMode =
        EDITOR_MODE === "prototype"
            ? { href: "?", label: "Legacy editor" }
            : { href: "?editor=prototype", label: "Prototype editor" };

    return (
        <div className="dev-app">
            <div className="dev-core-toolbar">
                <span className="dev-core-toolbar-label">
                    {EDITOR_MODE === "prototype"
                        ? "Prototype editor"
                        : "Legacy editor (DoenetEditor)"}
                </span>
                <a className="dev-mode-link" href={otherMode.href}>
                    Switch to: {otherMode.label}
                </a>
                {EDITOR_MODE === "legacy" ? (
                    <label className="dev-core-option">
                        Theme
                        <select
                            value={darkMode}
                            onChange={(e) =>
                                setDarkMode(e.target.value as ThemeSetting)
                            }
                        >
                            <option value="system">system</option>
                            <option value="light">light</option>
                            <option value="dark">dark</option>
                        </select>
                    </label>
                ) : null}
                <span className="dev-core-status">The cells core</span>
                <button
                    className="dev-reset-button"
                    title="Clear saved DoenetML source from local storage and reset to default."
                    onClick={handleReset}
                >
                    Reset
                </button>
            </div>
            <div className="dev-viewer">
                {EDITOR_MODE === "prototype" ? (
                    <EditorViewer
                        key={resetKey}
                        doenetML={doenetML}
                        onChange={saveSource}
                        store={store}
                    />
                ) : (
                    <DoenetEditor
                        key={resetKey}
                        doenetML={doenetML}
                        height="100%"
                        darkMode={darkMode}
                        immediateDoenetmlChangeCallback={saveSource}
                    />
                )}
            </div>
            {EDITOR_MODE === "prototype" ? <StateVariables /> : null}
        </div>
    );
}
