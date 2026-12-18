/**
 * The cells core behind the core API: its WebAssembly, instantiated once
 * per thread, and the documents made from it (ADR 0120).
 */
import {
    expandExternalReferencesSync,
    lezerToDast,
    normalizeDocumentDast,
} from "@doenet/parser";
import type { DocumentAnalysis, DoenetCore } from "../index";
import { CellsDocument, type DocumentParsers } from "./document";
import { cellsCoreHandle } from "./handle";

export type { CellsCoreHandle } from "./handle";

/**
 * `createDocument`'s options with the internal one: `prune: false` makes a
 * document that renders compute every property too, as the cells
 * `HeadlessCore` reads both (`../headless.ts`). It is not the API's.
 */
export type CreateDocumentOptions = { render?: boolean; prune?: boolean };

/** Where the cells core's WebAssembly comes from: its bytes or a compiled
 * module; left out, it is fetched from beside the script. */
export type LoadCoreOptions = {
    wasm?: BufferSource | WebAssembly.Module;
};

/** Source parsed and normalized as the viewer does, with each external
 * reference whose source is given expanded; a reference's text parsed. */
const parsers: DocumentParsers = {
    source(source, externals) {
        const { dast, missing } = expandExternalReferencesSync(
            lezerToDast(source),
            externals,
        );
        return { dast: normalizeDocumentDast(dast), missing };
    },
    text: lezerToDast,
};

/**
 * Instantiate the cells core, once per thread; the only asynchronous step of
 * the API. Every call on what it returns is synchronous.
 */
export async function loadCore(
    options: LoadCoreOptions = {},
): Promise<DoenetCore> {
    const handle = await cellsCoreHandle(options.wasm);
    return {
        createDocument(options: { render?: boolean } = {}) {
            const { render = true, prune } = options as CreateDocumentOptions;
            return new CellsDocument(handle, render, parsers, prune);
        },
        analyze(): DocumentAnalysis {
            throw Error(
                "`analyze` is not implemented yet: it comes in migration step 11 (ADR 0120).",
            );
        },
    };
}
