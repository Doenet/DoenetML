/**
 * A cells document loaded through the core API, seen as the cells worker
 * sees it: its bridge (`table`, `core`, the element ids), with the
 * document's flat DAST (`flatDast`, its elements by id) and its renderer
 * actions (`dispatch`, returning the call's diff as the worker's
 * `payload`).
 */
import type { DoenetCore } from "../src";
import type { CellsDocument } from "../src/cells/document";
import { actionResponse } from "../../doenetml-worker/src/cells/session";
import { flatDastTree } from "../../doenetml-worker/src/cells/flatDast";

export function loadAsViewer(core: DoenetCore, source: string): any {
    const doc = core.createDocument() as unknown as CellsDocument;
    doc.load({ source });
    const bridge = doc._bridge!;
    return Object.assign(bridge, {
        doc,
        flatDast() {
            // As the worker sends it (`flatDastTree`).
            const root = flatDastTree(doc.getTree());
            const elements: any[] = [];
            for (const [id, e] of Object.entries(root.elements)) {
                elements[Number(id)] = e;
            }
            return { children: root.children, elements };
        },
        dispatch(action: any) {
            const result = doc._rendererAction(action);
            // As the worker answers it (`actionResponse`).
            return { ...result, ...actionResponse(result) };
        },
    });
}
