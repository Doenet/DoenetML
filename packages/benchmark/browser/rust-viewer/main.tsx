// The prototype viewer, which renders the flat DAST the Rust core produces,
// mounted with the Rust core (or, with `?core=cells`, the cells core behind
// its bridge, or with `?core=javascript`, the JavaScript core; the bridge is
// ADR 0020 in packages/cells-core) and driven from
// `window.__rust`: load a source, say when it has rendered, resolve a name,
// dispatch an action as a renderer would. Imports the prototype's sources so
// the store is the viewer's own.
// The prototype's viewer first, as its entry imports it: its modules import
// one another in a cycle that only resolves in that order. Not the entry
// itself, which also exports the editor, which a page that only views a
// document does not load.
import "../../../doenetml-prototype/src/styles/index.css";
import "../../../doenetml-prototype/src/DoenetML";
import React from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
// The MathJax the prototype's `DoenetML` loads, with its configuration: the
// version Doenet pins and Doenet's options, as the JS viewer's page has.
import { MathJaxContext } from "@doenet/utils/mathjax";
import { mathjaxConfig } from "@doenet/utils";
import { PageViewer } from "../../../doenetml-prototype/src/viewer/page-viewer";
import { createDoenetStore } from "../../../doenetml-prototype/src/state/store";
import { defaultFlags } from "../../../doenetml-prototype/src/DoenetML";
import { coreThunks } from "../../../doenetml-prototype/src/state/redux-slices/core/thunks";
import { useAppSelector } from "../../../doenetml-prototype/src/state/hooks";
import { numberFromSerializedAst } from "../../../doenetml-prototype/src/utils/math/math-expression-utils";
import * as Comlink from "comlink";
import type { Remote } from "comlink";
import { doenetGlobalConfig } from "../../../doenetml-prototype/src/global-config";
import type { CellsSession } from "../../../doenetml-worker/src/cells/session";
import { shareSpeechWorkerWithParent } from "./shared-speech";

type CellsTimings = NonNullable<ReturnType<CellsSession["timings"]>>;

const root = createRoot(document.getElementById("root")!);
/** The viewer's store; its worker is `store.instance.worker`. */
const store = createDoenetStore();
/** The core behind the viewer: the Rust core, the cells core, or the
 * JavaScript core. */
const requested = new URLSearchParams(location.search).get("core");
const coreType =
    requested === "cells" || requested === "javascript" ? requested : "rust";
/**
 * With `?core=cells&sharedCore=parent` in a same-origin iframe, the
 * iframes of one page host their cores on one cells worker, as a host's
 * shared core pool would (`createExternalCoreWorkerPort`): the first iframe
 * starts the worker and keeps it on the parent page for the others. For the
 * memory benchmark (`packages/memory-benchmark`, `--shared-core`).
 */
if (
    coreType === "cells" &&
    new URLSearchParams(location.search).get("sharedCore") === "parent" &&
    window.parent !== window
) {
    // The first iframe's realm makes the calls: Comlink keeps what to
    // transfer per realm, so another realm's proxy could not send the port.
    type Host = {
        create(port: MessagePort): Promise<number>;
        destroy(id: number): Promise<void>;
    };
    const parent = window.parent as unknown as { __cellsCoreHost?: Host };
    if (!parent.__cellsCoreHost) {
        const remote = Comlink.wrap<{
            createCore(port: MessagePort): Promise<number>;
            destroyCore(id: number): Promise<void>;
        }>(
            new Worker(doenetGlobalConfig.doenetCellsWorkerUrl!, {
                type: "classic",
            }),
        );
        parent.__cellsCoreHost = {
            create: (port) => remote.createCore(Comlink.transfer(port, [port])),
            destroy: (id) => remote.destroyCore(id),
        };
    }
    const host = parent.__cellsCoreHost;
    (window as any).doenetGlobalConfig.createExternalCoreWorkerPort = () => {
        const { port1, port2 } = new MessageChannel();
        const id = host.create(port2);
        return {
            port: port1,
            destroy: () => {
                id.then((i) => host.destroy(i)).catch(() => {});
            },
        };
    };
}
// `?sharedSpeech=parent` in a same-origin iframe: MathJax's speech worker
// is one for the page's iframes (./shared-speech.ts). For the memory
// benchmark (`--shared-speech`).
if (
    new URLSearchParams(location.search).get("sharedSpeech") === "parent" &&
    window.parent !== window
) {
    shareSpeechWorkerWithParent();
}
/** The cells worker's timings (`cells-worker.js`); null for another core,
 * whose worker does not time its work. */
async function cellsTimings(): Promise<CellsTimings | null> {
    if (coreType !== "cells") return null;
    const worker = store.instance.worker as unknown as Remote<{
        cellsTimings(): CellsTimings | null;
    }>;
    return worker.cellsTimings();
}
const flags = {
    ...defaultFlags,
    allowSaveState: false,
    allowLocalState: false,
};

/** One tick through the prototype path, in ms: the core's tick and the
 * bridge's work in the worker (the cells core only), the rest of the round
 * trip (the worker hop: messages, Comlink, structured clone), the store
 * update and React's render until it commits, and the boards' redraws (the
 * graph renderers redraw as they render, so `react` includes them). `total`
 * is from the action's dispatch to the later of the commit and the last
 * redraw's end. */
type TickSample = {
    core: number;
    bridge: number;
    hop: number;
    react: number;
    redraw: number;
    total: number;
};

/** Each action's dispatch to the worker and the arrival of its answer, and
 * each board redraw, by `performance.now()`. */
const dispatches: { sent: number; received: number }[] = [];
const flushes: { start: number; end: number }[] = [];
const commits: number[] = [];

/** Records when React commits a change to the viewer's elements: its layout
 * effect runs in the commit, after the document's own. */
function CommitProbe() {
    const elements = useAppSelector(
        (state) => state.dast.flatDastRoot.elements,
    );
    React.useLayoutEffect(() => {
        commits.push(performance.now());
    }, [elements]);
    return null;
}
// The prototype's graph renderers redraw their board as they render, each
// with `updateRenderer`; a tick's redraw is every one of them it caused.
// JSXGraph loads with the graph renderers, in a chunk of their own, so a
// page without a graph does not fetch it; this import, made first, is
// patched before any board is made.
//
// `?noJsxgraphPreload` leaves it out, for a page measured as a deployed
// host loads it (the TTI layer, browser/tti/): the redraws then go untimed.
const preloadJsxgraph = !new URLSearchParams(location.search).has(
    "noJsxgraphPreload",
);
void (preloadJsxgraph ? import("jsxgraph") : Promise.resolve(null)).then(
    (JSG) => {
        if (!JSG) return;
        const updateRenderer = JSG.Board.prototype.updateRenderer;
        JSG.Board.prototype.updateRenderer = function (this: JSG.Board) {
            const start = performance.now();
            const result = updateRenderer.call(this);
            flushes.push({ start, end: performance.now() });
            return result;
        };
    },
);

/** The workers whose actions are timed. (A Comlink proxy answers every
 * property, so a mark on the worker itself cannot say so.) */
const timed = new WeakSet<object>();

/** Time every action the viewer sends its worker, once per worker. */
function timeDispatches() {
    const worker = store.instance.worker;
    if (!worker || timed.has(worker)) return;
    store.instance.worker = new Proxy(worker, {
        get(target, key) {
            if (key !== "dispatchAction") return (target as any)[key];
            return async (action: unknown) => {
                const sent = performance.now();
                const answer = await target.dispatchAction(action as any);
                dispatches.push({ sent, received: performance.now() });
                return answer;
            };
        },
    });
    timed.add(store.instance.worker);
}

/** A render that throws ends the load with its message instead of a blank page. */
class Boundary extends React.Component<{ children: React.ReactNode }> {
    state = { failed: false };
    static getDerivedStateFromError() {
        return { failed: true };
    }
    componentDidCatch(e: Error) {
        rust.renderError = e.message;
    }
    render() {
        return this.state.failed ? null : this.props.children;
    }
}

const rust = {
    coreType,
    ready: false,
    renderError: null as string | null,
    /** Render `source`; resolves once the core has returned its first flat DAST. */
    async loadSource(source: string) {
        rust.ready = false;
        rust.renderError = null;
        root.render(
            <Boundary>
                <Provider store={store}>
                    <MathJaxContext config={mathjaxConfig} version={4}>
                        <PageViewer
                            source={source}
                            flags={flags}
                            darkMode="light"
                            coreType={coreType}
                        />
                        <CommitProbe />
                    </MathJaxContext>
                </Provider>
            </Boundary>,
        );
        for (;;) {
            const s = store.getState();
            if (s.core.inErrorState) throw new Error("core start failed");
            if (s.dast.flatDastRoot.elements.length > 0) break;
            await new Promise((ok) => setTimeout(ok, 5));
        }
        timeDispatches();
        rust.ready = true;
    },
    /** Where the load's time went in the worker (the cells core only). */
    async loadTimings() {
        const t = await cellsTimings();
        return t?.load ?? null;
    },
    /** The ticks since the last call, each with where its time went; the
     * cells core only, since only its worker times its ticks. */
    async tickSamples(): Promise<TickSample[]> {
        const t = await cellsTimings();
        const ticks = t?.ticks ?? [];
        // The worker times only the actions that ticked; they are the last
        // of the actions sent.
        const sent = dispatches.splice(0).slice(-ticks.length);
        const redraws = flushes.splice(0);
        const commitTimes = commits.splice(0);
        return ticks.map((tick, i) => {
            const d = sent[i];
            const next = sent[i + 1]?.received ?? Infinity;
            const within = (t: number) => t >= d.received && t < next;
            // A tick that changed nothing the viewer shows commits nothing.
            const commit = commitTimes.find(within);
            const tickRedraws = redraws.filter((f) => within(f.start));
            const redrawEnd = tickRedraws.at(-1)?.end ?? 0;
            const roundTrip = d.received - d.sent;
            return {
                core: tick.core,
                bridge: tick.bridge,
                hop: roundTrip - tick.core - tick.bridge,
                react: commit === undefined ? NaN : commit - d.received,
                redraw: tickRedraws.reduce((t, f) => t + f.end - f.start, 0),
                total:
                    commit === undefined
                        ? NaN
                        : Math.max(commit, redrawEnd) - d.sent,
            };
        });
    },
    /** Component index of a name path (`p3.mi`, `P[2]`), or -1. */
    async resolve(name: string, origin = 0): Promise<number> {
        const path = name.split(".").map((part) => {
            const m = part.match(/^([\w-]+)((\[\d+\])*)$/);
            if (!m) throw new Error(`Invalid name to resolve: ${name}`);
            const index = [...m[2].matchAll(/\[(\d+)\]/g)].map(([, n]) => ({
                value: [n],
            }));
            return { type: "flatPathPart", name: m[1], index };
        });
        try {
            const r = await store.instance.worker!.resolvePath({
                path: { path } as any,
                origin,
                skipParentSearch: false,
            });
            return r.unresolvedPath === null ? r.nodeIdx : -1;
        } catch {
            return -1;
        }
    },
    componentType(idx: number): string | undefined {
        const el = store.getState().dast.flatDastRoot.elements[idx] as any;
        return el?.name;
    },
    /** An element as the viewer holds it. */
    element(idx: number): unknown {
        return store.getState().dast.flatDastRoot.elements[idx];
    },
    /** A point's coordinates as the viewer holds them. */
    pointCoords(idx: number): [number, number] | null {
        const el = store.getState().dast.flatDastRoot.elements[idx] as any;
        const props = el?.data?.props;
        if (!props?.x) return null;
        return [
            numberFromSerializedAst(props.x.math_object),
            numberFromSerializedAst(props.y.math_object),
        ];
    },
    /** Dispatch through the store, as a renderer does; resolves when the updates are in the store. */
    async dispatch(action: Record<string, unknown>) {
        await store.dispatch(coreThunks.dispatchAction(action as any));
        if (store.getState().core.inErrorState)
            throw new Error(`action ${JSON.stringify(action)} failed`);
    },
};
(window as any).__rust = rust;
