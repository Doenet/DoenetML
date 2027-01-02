import {
    expandExternalReferences,
    extractDastErrors,
    lezerToDast,
    normalizeDocumentDast,
} from "@doenet/parser";
import { createLoggingAsyncThunk } from "../../hooks";
import { _dastReducerActions } from "./slice";
import { coreThunks, failLoad, leaveErrorState } from "../core/thunks";
import type { Attempt } from "../core/thunks";
import { DoenetMLFlags } from "../../../DoenetML";
import { selfSelector as coreSelector } from "../core";
import { _coreReducerActions } from "../core/slice";
import { isStaleLoad, startNewLoad, type DoenetInstance } from "../../instance";
import {
    CORE_START_FAILED_MESSAGE,
    HandshakeTimeout,
    bootHook,
    killWedgedWorker,
    maxBootAttempts,
    retryDelayMs,
    withHandshakeBudget,
} from "../../boot";
import { initMathEngine } from "@doenet/doenetml-editor/viewer-utils.js";
import { loadGraphRenderers } from "../../../renderers/load-graph-renderers";
import {
    preloadRenderersFor,
    preloadRenderersForDast,
} from "../../../renderers/lazy-renderers";
import { preloadMathJaxForDast } from "../../../lazy-mathjax";
import {
    loadPrefigureRenderers,
    mayDrawWithPrefigure,
} from "../../../renderers/load-prefigure-renderers";

export const dastThunks = {
    setSource: createLoggingAsyncThunk(
        "dast/setSource",
        async (
            {
                source,
                generation,
            }: {
                source: string;
                /** The load's (`DoenetInstance.loadGeneration`). */
                generation?: number;
            },
            { dispatch, extra: instance },
        ) => {
            if (isStaleLoad(instance, generation)) return;
            dispatch(_dastReducerActions._setSource(source));

            // The math engine cannot compile its WASM core synchronously on the
            // browser main thread, so a renderer that reaches for math there —
            // `graph-point` does — throws until someone awaits the async
            // compile. Started here so it overlaps the parse and the worker
            // boot, awaited below so no renderer can run ahead of it.
            const mathWasmReady = initMathEngine();
            // Registering a handler now, rather than relying on the `await` below,
            // because the promise is held across several `await`s that can each throw.
            // If one does, nothing ever awaits this one and the runtime reports an
            // unhandled rejection that buries the real error. This does not swallow it:
            // `.catch` returns a *new* promise, and the `await` below still sees the
            // original reject. (AGENTS.md: no fire-and-forget promises.)
            mathWasmReady.catch(() => {});
            // The graph renderers and JSXGraph are a chunk of their own: a
            // source with a graph fetches it now, during the parse and the
            // worker boot, so its graph need not wait on it. A failure is
            // the graph's to show, when it loads them again.
            if (/<graph\b/.test(source)) {
                loadGraphRenderers().catch(() => {});
            }
            // So are the PreFigure renderers, for a source that may draw
            // through PreFigure.
            if (mayDrawWithPrefigure(source)) {
                loadPrefigureRenderers().catch(() => {});
            }
            // And the renderers of `lazy-renderers.ts` the source may draw:
            // the core's first view waits for them (`retrieveDast`).
            preloadRenderersFor(source);

            // We parse the source string to get the DAST tree.
            // This will get sent to the webworker
            // With the host's `fetchExternalDoenetML`, what a `doenet:`
            // reference names is fetched and put in first, as `DoenetViewer`'s
            // core does (`expandExternalReferences`); the cells core reads
            // it as content from another source (`source_doc`).
            const fetchExternal = instance.host.fetchExternalDoenetML;
            const parsed = lezerToDast(source);
            const expanded = fetchExternal
                ? await expandExternalReferences(parsed, fetchExternal)
                : parsed;
            if (isStaleLoad(instance, generation)) return;
            const newDast = normalizeDocumentDast(expanded);
            // An external document put in may draw others.
            if (expanded !== parsed) {
                preloadRenderersForDast(newDast);
                // And MathJax, for math the source itself doesn't name.
                preloadMathJaxForDast(newDast);
            }
            dispatch(_dastReducerActions._setDastFromSource(newDast));

            // Only an error stops the document: a warning or a note from
            // the parser (a deprecated attribute, say) still lets it load,
            // as in `DoenetViewer`.
            const errors = extractDastErrors(newDast).filter(
                (error) =>
                    error.error_type !== "warning" &&
                    error.error_type !== "info",
            );
            dispatch(_dastReducerActions._setDastErrors(errors));

            await dispatch(coreThunks._loadWorker());

            const worker = instance.worker;
            if (worker == null) {
                failLoad(dispatch, instance, generation);
                throw new Error("No worker loaded");
            }

            try {
                const budget = instance.handshakeBudget;
                await (budget
                    ? budget.whileDownloading(mathWasmReady)
                    : mathWasmReady);
            } catch (e) {
                // Without it, what draws math on this thread throws.
                console.error("The math engine could not be started.", e);
                failLoad(dispatch, instance, generation, e);
                return;
            }
            if (isStaleLoad(instance, generation)) return;

            try {
                await worker.setSource({ source, dast: newDast });
            } catch (e) {
                console.error("Error when setting source in Core.", e);
                failLoad(dispatch, instance, generation, e);
            }
        },
    ),
    setSourceAndStartWorker: createLoggingAsyncThunk(
        "dast/setSourceAndStartWorker",
        async (
            {
                source,
                flags,
                attempt = {},
                goOnFrom,
            }: {
                source: string;
                flags: DoenetMLFlags;
                attempt?: Attempt;
                /** The reader's work on screen, when this loads the same
                 * again (`stateToGoOnFrom`). */
                goOnFrom?: DoenetInstance["latestState"];
            },
            { dispatch, getState, extra: instance },
        ) => {
            // A load started after this one makes this one stale: it calls
            // the worker no more, and what it gets back is dropped
            // (`DoenetInstance.loadGeneration`).
            let generation = startNewLoad(instance);
            instance.loadSource = source;
            instance.diagnosticsSent = undefined;
            instance.latestState = goOnFrom;
            leaveErrorState(dispatch, getState(), instance);
            // Each step stops the load when it fails, or when another load
            // has started.
            const goOn = () =>
                !isStaleLoad(instance, generation) &&
                !coreSelector(getState()).inErrorState;

            // A test's hook that throws fails the load, as a failure of that
            // phase would (`DocViewer`'s seam).
            try {
                const stateLoadHook = bootHook("stateLoad", 0);
                if (stateLoadHook) await stateLoadHook;
            } catch (e) {
                failLoad(dispatch, instance, generation, e);
                return;
            }
            if (!goOn()) return;

            // The handshake, time-boxed and retried with a fresh worker when
            // it hangs, as `DocViewer` does (`../../boot`). Each attempt is a
            // load of its own, so a hung one that wakes up late is stale.
            const maxAttempts = maxBootAttempts();
            const sayStillLoading = (slow: boolean) => {
                if (slow && isStaleLoad(instance, generation)) return;
                dispatch(_coreReducerActions._setStillLoading(slow));
            };
            for (let tries = 0; ; tries++) {
                try {
                    // This attempt's own, which a retry overtakes.
                    const g = generation;
                    const live = () =>
                        !isStaleLoad(instance, g) &&
                        !coreSelector(getState()).inErrorState;
                    await withHandshakeBudget(async (budget) => {
                        instance.handshakeBudget = budget;
                        const handshakeHook = bootHook("handshake", tries);
                        if (handshakeHook) await handshakeHook;
                        if (!live()) return;
                        await dispatch(
                            dastThunks.setSource({ source, generation: g }),
                        );
                        if (!live()) return;
                        await dispatch(
                            coreThunks.setFlags({
                                flags,
                                attempt,
                                goOnFrom,
                                generation: g,
                            }),
                        );
                    }, sayStillLoading);
                    break;
                } catch (e) {
                    if (isStaleLoad(instance, generation)) return;
                    if (!(e instanceof HandshakeTimeout)) {
                        failLoad(dispatch, instance, generation, e);
                        return;
                    }
                    console.warn(
                        `The core's worker hung starting (attempt ${tries + 1} of ${maxAttempts})`,
                        e,
                    );
                    killWedgedWorker(instance, !e.contended);
                    if (tries + 1 >= maxAttempts) {
                        failLoad(
                            dispatch,
                            instance,
                            generation,
                            new Error(CORE_START_FAILED_MESSAGE),
                        );
                        return;
                    }
                    // The hung attempt is overtaken by the next.
                    generation = startNewLoad(instance);
                    await new Promise((r) =>
                        setTimeout(r, retryDelayMs(tries)),
                    );
                    if (!goOn()) return;
                }
            }
            if (!goOn()) return;
            try {
                const generateHook = bootHook("generate", 0);
                if (generateHook) await generateHook;
            } catch (e) {
                failLoad(dispatch, instance, generation, e);
                return;
            }
            if (!goOn()) return;
            await dispatch(coreThunks.retrieveDast({ generation }));
        },
    ),
};
