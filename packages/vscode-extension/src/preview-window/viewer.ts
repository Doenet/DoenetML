/**
 * The viewer the preview draws with: `@doenet/doenetml`'s `DoenetViewer`,
 * from its single-file build. A build made with
 * `VITE_DOENET_VIEWER=prototype` resolves this module to
 * `./viewer-prototype.ts` instead (`vite.preview-window.config.mts`), so
 * the preview runs the prototype viewer on the cells core and bundles only
 * that one.
 */
// @ts-ignore
export { DoenetViewer as PreviewViewer } from "@doenet/doenetml/doenetml-inline-worker.js";
import "@doenet/doenetml/style.css";
