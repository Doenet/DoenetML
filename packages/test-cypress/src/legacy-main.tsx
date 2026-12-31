import React from "react";
import { createRoot } from "react-dom/client";
import { DoenetEditor, DoenetViewer } from "@doenet/doenetml-legacy";
import { CypressTest } from "./CypressTest";
import "@doenet/doenetml-legacy/style.css";

createRoot(document.getElementById("root")!).render(
    <CypressTest Viewer={DoenetViewer} Editor={DoenetEditor} />,
);
