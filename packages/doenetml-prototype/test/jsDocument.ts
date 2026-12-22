/**
 * The JavaScript core as `CoreWorker` gives it to the prototype's renderers
 * (`flatDastFromJS`, `flatDastUpdateFromJS`), for the tags the cells core
 * does not have yet: its flat DAST, and `dispatch` of a renderer action,
 * which returns the element updates the viewer's store takes. As
 * `doenetml-worker`'s `flatDastUpdateFromJS.coreIntegration.test.ts` sets
 * the core up.
 */
import fs from "node:fs";
import path from "node:path";
import init, {
    PublicDoenetMLCore as PublicDoenetMLCoreRust,
    type DastRoot as DastRootInCore,
} from "@doenet/doenetml-worker-rust";
import {
    PublicDoenetMLCore as PublicDoenetMLCoreJavascript,
    flatDastFromJS,
    collectInstructionMaps,
    flatDastUpdateFromJS,
    seedInstructionMaps,
    type ComponentInstruction,
    type UpdateInstruction,
} from "@doenet/doenetml-worker-javascript";
import {
    expandExternalReferences,
    lezerToDast,
    normalizeDocumentDast,
} from "@doenet/parser";
import { resolvePathImmediatelyToNodeIdx } from "@doenet/debug-hooks";

export const jsWasmPath = path.resolve(
    __dirname,
    "../../doenetml-worker-rust/lib-js-wasm-binding/pkg/lib_doenetml_worker_bg.wasm",
);

const flags = {
    showCorrectness: true,
    readOnly: false,
    solutionDisplayMode: "button",
    showFeedback: true,
    showHints: true,
    allowLoadState: true,
    allowSaveState: true,
    saveRendererState: false,
    allowLocalState: false,
    allowSaveEvents: true,
    messageParent: false,
    autoSubmit: false,
};

/** `doenetML` loaded in the JavaScript core. */
export async function loadJsDocument(doenetML: string) {
    await init({ module_or_path: fs.readFileSync(jsWasmPath) });
    const rustCore = PublicDoenetMLCoreRust.new();
    const dast = normalizeDocumentDast(
        await expandExternalReferences(lezerToDast(doenetML), async (uri) => {
            throw Error(`No external DoenetML available for "${uri}".`);
        }),
        true,
    );
    rustCore.set_source(dast as DastRootInCore, doenetML);

    const core = new PublicDoenetMLCoreJavascript();
    core.setSource(doenetML);
    core.setFlags({ ...flags });
    await core.initializeWorker({
        activityId: "a",
        docId: "a",
        requestedVariantIndex: 1,
        attemptNumber: 1,
        normalizedRoot: rustCore.return_normalized_dast_root(),
        addNodesToResolver: (f: any, i: any) =>
            rustCore.add_nodes_to_resolver(f, i),
        replaceIndexResolutionsInResolver: (c: any, i: any) =>
            rustCore.replace_index_resolutions_in_resolver(c, i),
        deleteNodesFromResolver: (n: any) =>
            rustCore.delete_nodes_from_resolver(n),
        resolvePath: (p: any, o: number, s: boolean) =>
            rustCore.resolve_path(p, o, s),
        updateRootNames: (all: boolean) => rustCore.update_root_names(all),
    });

    let initial: UpdateInstruction[] | null = null;
    let buffer: UpdateInstruction[] = [];
    const result = await core.createCoreGenerateDast(
        { coreId: "a", cid: null, initializeCounters: {} },
        (args: any) => {
            if (args.init) initial = args.updateInstructions;
            else if (args.updateInstructions)
                buffer.push(...args.updateInstructions);
        },
        () => {},
        () => {},
        () => {},
        () => {},
        () => {},
        async () => ({ allowView: true }),
    );
    if (!result.success) throw Error(result.errMsg);
    if (initial === null) throw Error("No initial render");
    const documentToRender: ComponentInstruction =
        result.coreInfo.documentToRender;
    const { componentIdxToName, doenetIdToComponentIdx } = seedInstructionMaps(
        documentToRender,
        initial,
    );

    return {
        flatDast: () => flatDastFromJS(documentToRender, initial!),
        idOf: (name: string) =>
            resolvePathImmediatelyToNodeIdx(name, rustCore, core, 0),
        /** A renderer action, and the updates it makes, as `CoreWorker`'s
         * `dispatchActionJavascriptFlat` returns them. */
        async dispatch(action: {
            componentIdx: number;
            actionName: string;
            args?: Record<string, unknown>;
        }) {
            await core.requestAction({ args: {}, ...action });
            const batches = buffer;
            buffer = [];
            const known = new Set(Object.keys(componentIdxToName).map(Number));
            collectInstructionMaps(
                batches,
                componentIdxToName,
                doenetIdToComponentIdx,
            );
            return flatDastUpdateFromJS(
                batches,
                componentIdxToName,
                doenetIdToComponentIdx,
                known,
            );
        },
    };
}
