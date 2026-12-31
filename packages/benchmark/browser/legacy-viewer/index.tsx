// The 0.7 viewer on the JavaScript core as a page embeds one: a module script
// that defines `renderDoenetViewerToContainer`, as `@doenet/standalone` was
// while it held this viewer. The built files have that bundle's names, so one
// page loads either (`../tti/embed.html`).
import React from "react";
import { createRoot } from "react-dom/client";
import { DoenetViewer } from "@doenet/doenetml-legacy/doenetml-external-worker.js";
import "@doenet/doenetml-legacy/style.css";

(window as any).renderDoenetViewerToContainer = (
    container: Element,
    doenetML: string,
    config: object = {},
) => {
    createRoot(container).render(
        <DoenetViewer doenetML={doenetML} {...config} />,
    );
};
