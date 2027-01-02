import React from "react";
import { createRoot } from "react-dom/client";
import { DoenetViewer } from "@doenet/doenetml-iframe";
import "@doenet/doenetml-iframe/style.css";

declare global {
    interface Window {
        /** The source, which `tti.mjs` fetches at navigation. */
        __ttiDoc?: Promise<string>;
        __embedStart?: number;
        __initialized?: number;
    }
}

async function start() {
    const doc = new URLSearchParams(location.search).get("doc");
    const source = await (window.__ttiDoc ??
        fetch(`/doc/${doc}.doenet`).then((r) => r.text()));
    window.__embedStart = performance.now();
    createRoot(document.getElementById("root")!).render(
        <DoenetViewer
            doenetML={source}
            standaloneUrl={`${location.origin}/standalone/doenet-standalone.js`}
            cssUrl={`${location.origin}/standalone/style.css`}
            autodetectVersion={false}
            initializedCallback={() => {
                window.__initialized = performance.now();
            }}
        />,
    );
}

start().catch((e) => console.error("the iframe embed did not start", e));
