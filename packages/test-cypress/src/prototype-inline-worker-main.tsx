import React from "react";
import { createRoot } from "react-dom/client";
// The single-file entry: the cells core's worker and its WASM are in this
// script, so nothing is fetched from `/doenetml-worker/`.
// @ts-ignore
import { DoenetML } from "@doenet/doenetml-prototype/doenetml-inline-worker.js";
import "@doenet/doenetml-prototype/style.css";

/**
 * Draw the DoenetML a test posts (`{ doenetML }`), as `CypressTest` does,
 * and report the document's initialization with an `initialized` message.
 */
function InlineWorkerPage() {
    const [doenetML, setDoenetML] = React.useState<string | null>(null);
    const [updateNumber, setUpdateNumber] = React.useState(0);
    React.useEffect(() => {
        function listener(e: MessageEvent) {
            if (typeof e.data?.doenetML === "string") {
                setDoenetML(e.data.doenetML);
                setUpdateNumber((n) => n + 1);
            }
        }
        window.addEventListener("message", listener);
        return () => window.removeEventListener("message", listener);
    }, []);
    if (doenetML === null) {
        return <p id="waiting">Waiting for DoenetML</p>;
    }
    return (
        <DoenetML
            key={updateNumber}
            doenetML={doenetML}
            initializedCallback={() =>
                window.postMessage({ messageType: "initialized" })
            }
        />
    );
}

createRoot(document.getElementById("root")!).render(<InlineWorkerPage />);
