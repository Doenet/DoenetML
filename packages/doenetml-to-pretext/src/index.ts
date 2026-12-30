import type { FlatDastRootWithErrors } from "@doenet/doenetml-worker";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import * as Xast from "xast";
import {
    renderFlatDastToPretext,
    ConvertOptions,
} from "./utils/pretext/render-to-pretext";
import { toXml as xastToXml } from "xast-util-to-xml";
import { prefixIds } from "./utils/pretext/prefix-ids";
import { fromApiTree, type ApiCore } from "./utils/pretext/api-flat-dast";
import { loadDefaultCellsCore } from "./cells-core";

export type { ApiCore } from "./utils/pretext/api-flat-dast";

/** The viewer flags a document is exported with, and PreTeXt's draw flags,
 * which draw every graph with PreFigure and every step of a cascade
 * (ADR 0120, migration step 10). */
const apiFlags = {
    showCorrectness: true,
    readOnly: false,
    // Solutions are written out in full; the publisher's settings decide whether they print.
    solutionDisplayMode: "displayed",
    showFeedback: true,
    showHints: true,
    graphRenderer: "prefigure",
    revealCascades: true,
};

export type DoenetMLToPretextOptions = {
    /**
     * A cells core the caller loaded (`loadCore` of
     * `@doenet/doenetml-core`), to run on instead of the one the export
     * loads itself, from the WASM inlined into this package.
     */
    cellsCore?: ApiCore;
};

export class DoenetMLToPretext {
    /** The cells core, once it is loaded or when the caller gave one. */
    _cellsCore: ApiCore | null;

    constructor({ cellsCore }: DoenetMLToPretextOptions = {}) {
        this._cellsCore = cellsCore ?? null;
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

    /**
     * Get a flat DAST representation of DoenetML source. This flat DAST has already been run through core,
     * so elements like references, etc. have all been resolved.
     */
    async _getStaticDast(
        doenetML: string,
        { variantIndex }: Pick<ConvertOptions, "variantIndex"> = {},
    ): Promise<FlatDastRootWithErrors> {
        this._cellsCore ??= await loadDefaultCellsCore();
        return this._throughCellsCore(doenetML, variantIndex);
    }

    /**
     * The flat DAST of DoenetML source computed by the cells core, in a
     * document of its own, in the shape the renderers read
     * (`fromApiTree`). A load the core refuses throws its diagnostics.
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
            return fromApiTree(doc.getTree());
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
        cellsCore,
        ...options
    }: { throwOnError?: boolean } & ConvertOptions &
        DoenetMLToPretextOptions = {},
): Promise<string> {
    return new DoenetMLToPretext({ cellsCore }).convert(doenetML, options);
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
