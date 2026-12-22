import { apiResolverCore } from "@doenet/lsp-tools";
import type { DoenetCore } from "@doenet/doenetml-core";
import { cellsCoreHandle } from "../../doenetml-core/src/cells/handle";
import { CellsAnalysis } from "../../doenetml-core/src/cells/analysis";

/**
 * The cells core behind the language server, through the core API (ADR
 * 0120; exit criterion 3): the server's own thread instantiates the cells
 * core once, and each document's names are resolved, and its diagnostics
 * read, by an analysis of its source (`DoenetCore.analyze`). Nothing is
 * evaluated, so no worker is spawned for it.
 */
export type CellsResolver = ReturnType<typeof apiResolverCore> & {
    /** The source the resolver last analyzed, whose diagnostics
     * `diagnostics()` gives; `null` before one is set. */
    analyzedSource(): string | null;
};

/** The part of the core API the server calls. */
type Analyzer = Pick<DoenetCore, "analyze">;

/**
 * `DoenetCore.analyze` of the cells core, made as `loadCore` makes it but
 * without the document side, which the server never calls: `loadCore`
 * would bundle the cells documents' renderer tables and words, and put the
 * server over its size budget (`server-budget.json`).
 */
async function loadAnalyzer(wasm: ArrayBuffer): Promise<Analyzer> {
    const handle = await cellsCoreHandle(wasm);
    return { analyze: (source) => new CellsAnalysis(handle, source) };
}

let corePromise: Promise<Analyzer> | null = null;

/** The cells core's WebAssembly, from `wasmUrl`: a `data:` URL is decoded
 * here, as VS Code's web extension host refuses to fetch one; any other URL
 * is fetched. */
async function wasmBytes(wasmUrl: string): Promise<ArrayBuffer> {
    if (wasmUrl.startsWith("data:")) {
        const binary = atob(wasmUrl.slice(wasmUrl.indexOf(",") + 1));
        const bytes = new Uint8Array(binary.length);
        for (let i = 0; i < binary.length; i++) {
            bytes[i] = binary.charCodeAt(i);
        }
        return bytes.buffer;
    }
    const response = await fetch(wasmUrl);
    if (!response.ok) {
        throw Error(
            `The cells core's WebAssembly could not be fetched (${response.status}).`,
        );
    }
    return response.arrayBuffer();
}

/**
 * A resolver for one document over the cells core, whose WebAssembly is at
 * `wasmUrl`; `null` when no URL is given or the core cannot be loaded, and
 * the caller treats the resolver as unavailable. The core is loaded once per
 * thread; a failed load is tried again by the next document.
 */
export async function getCellsResolver(
    wasmUrl: string | undefined,
): Promise<CellsResolver | null> {
    if (!wasmUrl) {
        return null;
    }
    if (!corePromise) {
        corePromise = wasmBytes(wasmUrl).then(loadAnalyzer);
        corePromise.catch(() => {
            corePromise = null;
        });
    }
    try {
        const resolver = apiResolverCore(await corePromise);
        let analyzed: string | null = null;
        return {
            ...resolver,
            async setSource(args) {
                analyzed = null;
                await resolver.setSource(args);
                analyzed = args.source;
            },
            analyzedSource: () => analyzed,
        };
    } catch (error) {
        console.warn("The cells core could not be loaded.", error);
        return null;
    }
}
