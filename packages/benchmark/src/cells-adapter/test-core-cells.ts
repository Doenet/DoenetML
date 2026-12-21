/**
 * The cells core for `src/measure-one.ts`, as the cells worker runs it for a
 * student (ADR 0120): its session (`CellsSession`) loads the document's
 * DAST into a core API document that renders, pruned to what renderers and
 * graders read, and sends the flat DAST; each action is the renderer action
 * a viewer sends, answered with the flat DAST's diff. So a tick is the core
 * and its view, the path a student's page runs (Doenet/DoenetML#3163).
 *
 * The interface is the part of the JavaScript worker's test core that
 * `measure-one.ts` drives: `resolvePathToNodeIdx` and `core.requestAction`
 * (renderer actions take the JS core's names), and, for the cells core
 * alone, `read` (a named component's `value`), `errorElements`,
 * `saveState` and `wasmMemoryBytes`.
 */
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { loadCore, type DoenetCore } from "../../../doenetml-core/src";
import { CellsSession } from "../../../doenetml-worker/src/cells/session";
import { cellsCoreMemory } from "../../../doenetml-core/src/cells/bridge/loadCellsCore";

/** A document or action the cells core can't take: a gap, not a failure. */
export class CellsCoreGap extends Error {}

let corePromise: Promise<DoenetCore> | undefined;

/** The core API on the release build, or on `CELLS_WASM_DIR`'s (a base
 * build, `scripts/perf-diff.sh`); the session shares its instance. */
function theCore(): Promise<DoenetCore> {
    const wasmDir =
        process.env.CELLS_WASM_DIR ??
        path.resolve(import.meta.dirname, "../../../cells-core/pkg");
    return (corePromise ??= loadCore({
        wasm: fs.readFileSync(path.join(wasmDir, "cells_wasm_bg.wasm")),
    }));
}

export async function createTestCoreCells({
    doenetML,
    requestedVariantIndex = 1,
}: {
    doenetML: string;
    requestedVariantIndex?: number;
    flags?: Record<string, unknown>;
}) {
    const core = await theCore();
    const session = new CellsSession();
    // The viewer parses; the worker is sent the normalized DAST.
    session.setSource(normalizeDocumentDast(lezerToDast(doenetML)), doenetML);
    session.initialize({});
    // What the viewer is sent first: its elements' names are what a
    // renderer action names.
    let sent: Awaited<ReturnType<CellsSession["load"]>>;
    try {
        sent = await session.load(requestedVariantIndex);
    } catch (e) {
        throw new CellsCoreGap(`load: ${String(e)}`);
    }
    const doc = session.doc!;

    /** A viewer's renderer action; an element's id is its component's. */
    async function requestAction({
        componentIdx,
        actionName,
        args = {},
    }: {
        componentIdx: number;
        actionName: string;
        args?: Record<string, unknown>;
    }) {
        const element = (sent.elements as any[])[componentIdx];
        const component = element?.type === "element" ? element.name : "";
        // A point's drag is its renderer action `move` on the cells core,
        // the JS core's `movePoint` (a subset of reals' `movePoint` is its
        // own, of one of its points).
        const name =
            actionName === "movePoint" && component !== "subsetOfRealsInput"
                ? "move"
                : actionName;
        return session.dispatch(
            { component, componentIdx, actionName: name, args },
            () => true,
        ).response;
    }

    return {
        core: { requestAction },
        /** The component `name` is, or -1. */
        async resolvePathToNodeIdx(name: string): Promise<number> {
            const r = doc.resolvePath(name);
            return r.status === "resolved" ? r.component.component : -1;
        },
        /**
         * The `value` of the component `name` is, read on a document that
         * computes every property, restored from this one's saved state: a
         * document that renders computes only what its renderers and
         * graders read.
         */
        async read(name: string) {
            const reading = core.createDocument({ render: false });
            try {
                const loaded = reading.load({
                    source: doenetML,
                    variantIndex: requestedVariantIndex,
                });
                const restored =
                    loaded.ok && reading.loadState(doc.saveState());
                if (!restored || !restored.ok) {
                    throw new CellsCoreGap(`${name}: not restored to read`);
                }
                const r = reading.resolvePath(name);
                if (r.status !== "resolved") {
                    throw new CellsCoreGap(`${name} did not resolve`);
                }
                return {
                    componentType: r.component.componentType,
                    value: reading.readProperties(r.component.component, [
                        "value",
                    ]).value,
                };
            } finally {
                reading.dispose();
            }
        },
        /** How many error elements the flat DAST holds. */
        errorElements(): number {
            return Object.values(doc.getFlatDast().elements).filter(
                (e) => e.type === "error",
            ).length;
        },
        /** The saved state the worker reports to its host. */
        saveState: () => session.saveState() ?? "",
        wasmMemoryBytes: () => cellsCoreMemory()?.buffer.byteLength ?? 0,
    };
}
