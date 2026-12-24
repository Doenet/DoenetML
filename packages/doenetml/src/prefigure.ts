/**
 * The PreFigure renderer's pure utilities, as `DoenetViewer`'s
 * `prefigure.tsx` uses them: the runtime loader and the build race
 * (`prefigureRuntime`), the sanitizing of what a build returns
 * (`prefigureSanitize`), and the diagcess loader and re-init
 * (`prefigureDiagcess`). Another viewer, the prototype's among them,
 * imports them from here (`@doenet/doenetml/prefigure.js`) so both build,
 * sanitize and annotate a diagram alike. Nothing here loads the PreFigure
 * runtime or diagcess until a renderer asks for it.
 */
export {
    buildPrefigureDiagram,
    currentPrefigureDebounceMs,
    isAbortError,
    isPrefigureRuntimeReady,
    warmupPrefigureInBackground,
    type PrefigureBuildResult,
} from "./Viewer/renderers/utils/prefigureRuntime";
export {
    hasAnnotationsXml,
    normalizeSerializedMarkup,
    sanitizeBuildResult,
} from "./Viewer/renderers/utils/prefigureSanitize";
export {
    diagcessApi,
    ensureDiagcessScriptLoaded,
    queueDiagcessReinit,
    removeDiagcessMessages,
} from "./Viewer/renderers/utils/prefigureDiagcess";
