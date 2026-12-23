import { CoreWorker, FlatDastRootWithErrors } from "@doenet/doenetml-worker";
import { DastRoot, lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { doenetGlobalConfig } from "./global-config";
import * as Comlink from "comlink";
import * as Xast from "xast";
import "./index-inline-worker";
import {
    renderFlatDastToPretext,
    ConvertOptions,
} from "./utils/pretext/render-to-pretext";
import { preprocessDastForPretext } from "./utils/pretext/preprocess-dast";
import { toXml as xastToXml } from "xast-util-to-xml";
import { prefixIds } from "./utils/pretext/prefix-ids";
import { fromApiFlatDast, type ApiCore } from "./utils/pretext/api-flat-dast";
import { loadDefaultCellsCore } from "./cells-core";

export type { ApiCore } from "./utils/pretext/api-flat-dast";

const defaultFlags = {
    showCorrectness: true,
    readOnly: false,
    // Solutions are written out in full; the publisher's settings decide whether they print.
    solutionDisplayMode: "displayed",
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

/** The viewer flags the core API takes for an export: those above it
 * has, and PreTeXt's draw flags, which draw every graph with PreFigure and
 * every step of a cascade, in place of `preprocessDastForPretext`'s
 * rewrite of the source (ADR 0120, migration step 10). */
const apiFlags = {
    showCorrectness: defaultFlags.showCorrectness,
    readOnly: defaultFlags.readOnly,
    solutionDisplayMode: defaultFlags.solutionDisplayMode,
    showFeedback: defaultFlags.showFeedback,
    showHints: defaultFlags.showHints,
    graphRenderer: "prefigure",
    revealCascades: true,
};

export type DoenetMLToPretextOptions = {
    /**
     * The core that computes the document: `"cells"`, the default, in
     * process through the core API; or `"javascript"`, in a worker, kept
     * until the JavaScript core is retired.
     */
    core?: "cells" | "javascript";
    /**
     * A cells core the caller loaded (`loadCore` of
     * `@doenet/doenetml-core`), to run on instead of the one the export
     * loads itself, from the WASM inlined into this package.
     */
    cellsCore?: ApiCore;
};

export class DoenetMLToPretext {
    _worker: Comlink.Remote<CoreWorker> | null = null;
    /** The core that computes the document. */
    _core: "cells" | "javascript";
    /** The cells core, once it is loaded or when the caller gave one. */
    _cellsCore: ApiCore | null;

    constructor({ core = "cells", cellsCore }: DoenetMLToPretextOptions = {}) {
        if (core === "javascript" && cellsCore) {
            throw new Error(
                'A cellsCore was given with core: "javascript"; give one or the other.',
            );
        }
        this._core = core;
        this._cellsCore = cellsCore ?? null;
    }
    /**
     * The `Worker` behind {@link _worker}. Comlink's proxy does not expose the
     * port it wraps, so the raw handle has to be kept for {@link dispose} to
     * have anything to terminate.
     */
    _rawWorker: Worker | null = null;

    async _ensureWorker() {
        if (!this._worker) {
            this._worker = await this._createWrappedCoreWorker();
            await this._worker.setCoreType("javascript");
        }
    }

    /**
     * Convert multiple DoenetML fragments to PreTeXt strings.
     * Each fragment is converted in fragment mode and converted to string form.
     */
    async convertMultiple(
        fragments: string[],
        options: ConvertOptions = {},
    ): Promise<string[]> {
        const xastRoots: Xast.Root[] = [];
        for (const fragment of fragments) {
            const flatDast = await this._getStaticDast(fragment, options);
            const xastRoot = await this._flatDastToPretext(flatDast, {
                ...options,
                fragment: true,
            });
            xastRoots.push(xastRoot);
        }
        if (xastRoots.length > 1) {
            // If we have multiple fragments, assume they are being embedded into the same PreTeXt document. A such,
            // their generated xml:id's must be unique (in PreTeXt all xml:id's are unique).
            xastRoots.forEach((root, i) => {
                prefixIds(`fragment${i}-`, root);
            });
        }
        const ret = xastRoots.map((xastRoot) => xastToXml(xastRoot));
        ret.forEach((pretextOutput) => {
            this.throwOnErrors(pretextOutput);
        });
        return ret;
    }

    async convert(
        doenetML: string,
        {
            throwOnError = true,
            ...options
        }: { throwOnError?: boolean } & ConvertOptions = {},
    ): Promise<string> {
        const flatDast = await this._getStaticDast(doenetML, options);
        const xastRoot = await this._flatDastToPretext(flatDast, options);
        const result = xastToXml(xastRoot);

        if (throwOnError) {
            this.throwOnErrors(result);
        }

        return result;
    }

    /**
     * Throw an error if the PreTeXt output contains error elements (`<_error>`).
     */
    throwOnErrors(pretextOutput: string): void {
        if (pretextOutput.includes("<_error>")) {
            throw new Error(
                "DoenetML conversion produced errors. Output contains <_error> elements.",
            );
        }
    }

    _createWrappedCoreWorker() {
        const worker = new Worker(doenetGlobalConfig.doenetWorkerUrl, {
            type: "module",
        });
        this._rawWorker = worker;

        return Comlink.wrap(worker) as Comlink.Remote<CoreWorker>;
    }

    /**
     * Shut the core worker down and release everything it holds.
     *
     * A core worker is not cheap: it holds the whole worker bundle plus two
     * instantiated WASM modules (the DoenetML core and, since the math engine
     * moved to Rust, `@doenet/math`), and nothing reclaims it while the realm
     * is alive. Anything that creates a converter per document — a batch
     * conversion, a test file — must call this, or every conversion leaves a
     * live worker behind for the lifetime of the page.
     *
     * Safe to call more than once, and safe to call on a converter that never
     * booted a worker. The instance is reusable afterwards: the next
     * conversion boots a fresh worker.
     */
    dispose() {
        // Terminate the worker rather than releasing the Comlink proxy:
        // `releaseProxy` waits for the worker to acknowledge, which a wedged
        // or already-dead worker never does. Terminating tears down the
        // message port with the realm.
        this._rawWorker?.terminate();
        this._rawWorker = null;
        this._worker = null;
    }

    async _runDastThroughWorker(
        dast: DastRoot,
        source: string,
        variantIndex = 1,
    ): Promise<FlatDastRootWithErrors> {
        await this._ensureWorker();
        if (!this._worker) {
            throw new Error("Worker not initialized");
        }

        await this._worker.setSource({ dast, source });
        await this._worker.setFlags({ flags: defaultFlags });

        const flatDast = await this._worker.returnDast({ variantIndex });

        return flatDast;
    }

    /**
     * Get a flat DAST representation of DoenetML source. This flat DAST has already been run through core,
     * so elements like references, etc. have all been resolved.
     */
    async _getStaticDast(
        doenetML: string,
        { variantIndex }: Pick<ConvertOptions, "variantIndex"> = {},
    ): Promise<FlatDastRootWithErrors> {
        if (this._core === "cells") {
            this._cellsCore ??= await loadDefaultCellsCore();
            return this._throughCellsCore(doenetML, variantIndex);
        }
        await this._ensureWorker();

        const normalizedDast = getNormalizedDast(doenetML);

        // Apply optional preprocessing to normalized DAST before worker execution.
        const preprocessedDast = preprocessDastForPretext(normalizedDast);

        const flatDast = await this._runDastThroughWorker(
            preprocessedDast,
            doenetML,
            variantIndex,
        );

        return flatDast;
    }

    /**
     * The flat DAST of DoenetML source computed by the cells core, in a
     * document of its own, in the shape the renderers read
     * (`fromApiFlatDast`). A load the core refuses throws its diagnostics.
     */
    _throughCellsCore(
        doenetML: string,
        variantIndex = 1,
    ): FlatDastRootWithErrors {
        const doc = this._cellsCore!.createDocument();
        try {
            const loaded = doc.load({
                source: doenetML,
                variantIndex,
                flags: apiFlags,
            });
            if (!loaded.ok) {
                throw new Error(
                    (loaded.diagnostics ?? [])
                        .map((d) => d.message)
                        .join("; ") ||
                        "The cells core did not load the document.",
                );
            }
            return fromApiFlatDast(doc.getFlatDast());
        } finally {
            doc.dispose();
        }
    }

    /**
     * Convert flat DAST to PreTeXt XAST.
     *
     * Note: if you want to convert a string of DoenetML to PreTeXt, use the `convert` method instead.
     */
    async _flatDastToPretext(
        flatDast: FlatDastRootWithErrors,
        options: ConvertOptions = {},
    ): Promise<Xast.Root> {
        return renderFlatDastToPretext(flatDast, options);
    }
}

/**
 * Convert a DoenetML string into a static PreTeXt representation.
 */
export async function doenetMLToPretext(
    doenetML: string,
    {
        core,
        cellsCore,
        ...options
    }: { throwOnError?: boolean } & ConvertOptions &
        DoenetMLToPretextOptions = {},
): Promise<string> {
    const converter = new DoenetMLToPretext({ core, cellsCore });
    try {
        return await converter.convert(doenetML, options);
    } finally {
        // This function owns the converter it just made, so it owns the
        // worker's lifetime too. Without this, calling it once per document
        // leaks one core worker per call — see {@link DoenetMLToPretext.dispose}.
        converter.dispose();
    }
}

/**
 * Convert FlatDast to static PreTeXt.
 */
export async function flatDastToPretext(
    flatDast: FlatDastRootWithErrors,
): Promise<Xast.Root> {
    return renderFlatDastToPretext(flatDast);
}

/**
 * Convert DoenetML source text into normalized DAST.
 */
export function getNormalizedDast(source: string) {
    return normalizeDocumentDast(lezerToDast(source));
}
