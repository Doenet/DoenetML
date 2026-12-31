/**
 * The prototype viewer, from its single-file build (its cells worker and
 * WASM inlined, as the webview can serve no worker file), for a preview
 * built with `VITE_DOENET_VIEWER=prototype`; see `./viewer.ts`.
 */
// @ts-ignore
export { DoenetML as PreviewViewer } from "@doenet/doenetml-prototype/doenetml-inline-worker.js";
import "@doenet/doenetml-prototype/style.css";
