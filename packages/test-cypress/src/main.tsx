import React from "react";
import { createRoot } from "react-dom/client";
import { DoenetEditor, DoenetViewer } from "@doenet/doenetml";
import { CypressTest } from "./CypressTest";
import "@doenet/doenetml/style.css";

createRoot(document.getElementById("root")!).render(
    <CypressTest Viewer={DoenetViewer} Editor={DoenetEditor} />,
);
