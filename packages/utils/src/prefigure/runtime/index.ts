/**
 * The PreFigure renderer's pure utilities, shared by every viewer that draws
 * a diagram (#2925): `DoenetViewer`'s `prefigure.tsx` and the prototype's.
 * They are the runtime loader and the build race (`prefigureRuntime`), the
 * sanitizing of what a build returns (`prefigureSanitize`), the diagcess
 * loader and re-init (`prefigureDiagcess`), and the endpoints they reach
 * (`prefigureConfig`). Nothing here loads the PreFigure runtime or diagcess
 * until a renderer asks for it.
 *
 * Its own entry, `@doenet/utils/prefigure/runtime`, and not part of
 * `@doenet/utils/prefigure`: the converter there runs in the JS core's worker
 * and in Node (the PreTeXt export), while this needs a DOM (DOMPurify,
 * `document`, `window`).
 */
export {
    buildPrefigureDiagram,
    currentPrefigureDebounceMs,
    isAbortError,
    isPrefigureRuntimeReady,
    warmupPrefigureInBackground,
    type PrefigureBuildResult,
} from "./prefigureRuntime";
export {
    hasAnnotationsXml,
    normalizeSerializedMarkup,
    sanitizeBuildResult,
} from "./prefigureSanitize";
export {
    diagcessApi,
    ensureDiagcessScriptLoaded,
    queueDiagcessReinit,
    removeDiagcessMessages,
} from "./prefigureDiagcess";
