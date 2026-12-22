import React from "react";
import { createRoot } from "react-dom/client";
import { EditorViewer } from "../src/index";
import { makeStore } from "../src/state/store";
import { getWorker } from "../src/state/redux-slices/core/thunks";
import "./main.css";

// @ts-ignore
import doenetMLstring from "./testCode.doenet?raw";

/** The editor's store, which the state-variable panel reads too. */
const store = makeStore();

const SOURCE_STORAGE_KEY = "doenetml-prototype-source";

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
        const worker = getWorker(store.getState());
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

    function handleReset() {
        resetSource();
        setResetKey((k) => k + 1);
    }

    return (
        <div className="dev-app">
            <div className="dev-core-toolbar">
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
                <EditorViewer
                    store={store}
                    key={resetKey}
                    doenetML={resetKey === 0 ? initialSource : doenetMLstring}
                    onChange={saveSource}
                />
            </div>
            <StateVariables />
        </div>
    );
}
