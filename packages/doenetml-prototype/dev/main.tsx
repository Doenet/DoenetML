import React from "react";
import { createRoot } from "react-dom/client";
import { EditorViewer } from "../src/index";
import type { CoreType } from "../src/index";
import { store } from "../src/state/store";
import { getWorker } from "../src/state/redux-slices/core/thunks";
import "./main.css";

// @ts-ignore
import doenetMLstring from "./testCode.doenet?raw";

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
 * Read the selected core from the `?core=` query param so the choice survives
 * the page reload that switching cores triggers (see `selectCore`).
 */
function getInitialCoreType(): CoreType {
    const param = new URLSearchParams(window.location.search).get("core");
    return param === "javascript" || param === "cells" ? param : "rust";
}

/**
 * Every component and its values, from the worker's
 * `returnAllStateVariables` (#2948): with "every prop", the cells core
 * computes the props nothing reads too. A value with no JSON form (NaN, an
 * infinity) is written as its name.
 */
function StateVariables({ coreType }: { coreType: CoreType }) {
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
                {coreType === "cells" ? (
                    <label>
                        <input
                            type="checkbox"
                            checked={unpruned}
                            onChange={(e) => setUnpruned(e.target.checked)}
                        />
                        every prop
                    </label>
                ) : null}
            </div>
            {dump !== null ? <pre>{dump}</pre> : null}
        </details>
    );
}

const root = createRoot(document.getElementById("root")!);
root.render(<App />);

function App() {
    const coreType = getInitialCoreType();
    const [initialSource] = React.useState(getInitialSource);
    const [resetKey, setResetKey] = React.useState(0);

    function selectCore(next: CoreType) {
        if (next === coreType) {
            return;
        }
        // The worker is created once and cached for the lifetime of the page,
        // so a full reload is the reliable way to spin up a fresh worker
        // initialized with the newly chosen core.
        const url = new URL(window.location.href);
        url.searchParams.set("core", next);
        window.location.href = url.href;
    }

    function handleReset() {
        resetSource();
        setResetKey((k) => k + 1);
    }

    return (
        <div className="dev-app">
            <div className="dev-core-toolbar">
                <span className="dev-core-toolbar-label">Core:</span>
                {(["rust", "javascript", "cells"] as CoreType[]).map((ct) => (
                    <label key={ct} className="dev-core-option">
                        <input
                            type="radio"
                            name="coreType"
                            value={ct}
                            checked={coreType === ct}
                            onChange={() => selectCore(ct)}
                        />
                        {ct}
                    </label>
                ))}
                <span className="dev-core-status">
                    Using <strong>{coreType}</strong> core
                </span>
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
                    key={resetKey}
                    doenetML={resetKey === 0 ? initialSource : doenetMLstring}
                    coreType={coreType}
                    onChange={saveSource}
                />
            </div>
            <StateVariables coreType={coreType} />
        </div>
    );
}
