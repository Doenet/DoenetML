/**
 * The cells core as the cells worker gives it to the prototype's
 * renderers: a document of the core API (`@doenet/doenetml-core`), its
 * tree the core's own view (ADR 0120) sent as the worker sends it, the
 * flat DAST (`flatDastTree`), as the bridge's interface the
 * tests drew with: `flatDast()` with its elements by id, and `dispatch`
 * of a renderer action, its updates as `payload`.
 */
import type { DastRoot } from "@doenet/parser";
import { loadCore, type DoenetCore } from "../../doenetml-core/src";
import type { CellsDocument } from "../../doenetml-core/src/cells/document";
import {
    flatDastTree,
    flatDastUpdates,
} from "../../doenetml-worker/src/cells/flatDast";

let core: DoenetCore;

/** Instantiate the cells core from `wasm`, once. */
export async function initCellsCore(wasm: BufferSource) {
    core = await loadCore({ wasm });
}

/** `dast` loaded as the cells worker loads it. */
export async function loadCellsDocument(dast: DastRoot): Promise<any> {
    const doc = core.createDocument() as unknown as CellsDocument;
    const loaded = doc._loadDast(dast, { source: "" });
    if (!loaded.ok) throw Error(loaded.diagnostics?.[0]?.message);
    return Object.assign(doc._bridge!, {
        doc,
        flatDast() {
            const root = flatDastTree(doc.getTree());
            const elements: any[] = [];
            for (const [id, e] of Object.entries(root.elements)) {
                elements[Number(id)] = e;
            }
            return { type: "root", children: root.children, elements };
        },
        dispatch(action: any) {
            const result = doc._rendererAction(action);
            return { payload: flatDastUpdates(result.changes) };
        },
    });
}
