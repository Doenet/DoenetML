/**
 * PreTeXt export through the core API (ADR 0120, migration step 10): each
 * docs example, exported from the current core's flat DAST and from the
 * core API's (`fromApiFlatDast`), gives the same PreTeXt. Each side runs
 * the document as its export does: the current core on the source
 * rewritten by `preprocessDastForPretext` (a graph then carries the core's
 * own PreFigure XML), the API with the export's draw flags. The renderers are
 * ported to the API's flat DAST one difference at a time; the examples
 * that still differ are listed in `knownDifferences/`, one JSON file per
 * docs page, each with the
 * first element that differs, and the list is enforced both ways: an
 * example not listed must give the same PreTeXt, and one listed must
 * still differ (remove it once it doesn't). Generated ids are compared by
 * where they are shared, not by number (`renumberIds`). An example whose
 * export changes from one run to the next is left out.
 *
 * `PRETEXT_PARITY_UPDATE=1` writes the list from this run instead of
 * checking it.
 */
import { afterAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { toXml } from "xast-util-to-xml";
import { renderFlatDastToPretext } from "../../../../doenetml-to-pretext/src/utils/pretext/render-to-pretext";
import { fromApiFlatDast } from "../../../../doenetml-to-pretext/src/utils/pretext/api-flat-dast";
import { preprocessDastForPretext } from "../../../../doenetml-to-pretext/src/utils/pretext/preprocess-dast";
import { lezerToDast, toXml as dastToXml } from "@doenet/parser";
import { loadCore, type DoenetCore } from "../../../../doenetml-core/src";
import { headlessFactory } from "../utils/headless-cores";
import { loadPages, writePages } from "../docsExamples/knownFailures/load";
import {
    docsFiles,
    exampleKey,
    examplesInFiles,
} from "../docsExamples/docsExamples";

const packages = path.resolve(import.meta.dirname, "../../../..");
/** One JSON file per docs page (`../docsExamples/knownFailures/load.ts`),
 * so changes to different pages don't touch the same lines. */
const LIST = path.join(import.meta.dirname, "knownDifferences");
const UPDATE = process.env.PRETEXT_PARITY_UPDATE === "1";

/** The flags PreTeXt export runs a document with. */
const FLAGS = {
    showCorrectness: true,
    showFeedback: true,
    showHints: true,
    solutionDisplayMode: "displayed",
} as const;

/** The flags the export gives the core API besides (`apiFlags` of
 * doenetml-to-pretext): every graph drawn with PreFigure and every step of
 * a cascade shown, in place of the JS export's rewrite of the source. */
const API_FLAGS = {
    ...FLAGS,
    graphRenderer: "prefigure",
    revealCascades: true,
} as const;

/** `source` as the JS core's export runs it: rewritten by
 * `preprocessDastForPretext`, so each graph is drawn with PreFigure (its
 * own `prefigureXML`) and each cascade shows every step. */
function asTheJsExportRunsIt(source: string): string {
    return dastToXml(preprocessDastForPretext(lezerToDast(source)));
}

/** How an example's two exports differ: the first element whose line
 * differs, or where one export throws, and, where it has been sorted, why
 * (`cause`; a PreFigure difference names the PreFigure oracle's case and
 * cause, `../prefigure-oracle`). An update keeps each cause. */
type Difference = { first: string; cause?: string };

const listed: Record<string, Difference> = loadPages<Difference>(LIST);
const known: Record<string, Difference> = UPDATE ? {} : listed;
const found: Record<string, Difference> = {};

/** `xml` with its generated ids (`doenet-id-<element id>`) numbered in
 * the order they first appear: an element's id is the core's own, and
 * the two cores number elements differently, so only which places share
 * an id (a section and an `<xref>` to it) is compared. */
function renumberIds(xml: string): string {
    const order = new Map<string, number>();
    return xml.replace(/doenet-id-\d+/g, (id) => {
        if (!order.has(id)) order.set(id, order.size + 1);
        return `doenet-id-#${order.get(id)}`;
    });
}

/** The PreTeXt of a flat DAST, or what its export throws. */
function pretext(flatDast: unknown): string {
    try {
        return renumberIds(
            toXml(renderFlatDastToPretext(flatDast as any), {
                closeEmptyElements: true,
            }),
        );
    } catch (e) {
        return `throws: ${String(e).split("\n")[0]}`;
    }
}

/** The first line that differs, as the element it starts. */
function firstDifference(a: string, b: string): string {
    if (a.startsWith("throws:") !== b.startsWith("throws:")) {
        return a.startsWith("throws:")
            ? "the current core's export throws"
            : "the API's export throws";
    }
    const [x, y] = [a.split("\n"), b.split("\n")];
    const i = x.findIndex((line, k) => line !== y[k]);
    const line = (i === -1 ? y[x.length] : x[i]) ?? "";
    return `<${/<\/?([\w-]+)/.exec(line)?.[1] ?? "text"}>`;
}

let core: DoenetCore;
/** The PreTeXt of `source` exported from the current core. */
async function throughCurrent(source: string): Promise<string> {
    const js = await (
        await headlessFactory("js")
    ).create({
        doenetML: asTheJsExportRunsIt(source),
        variantIndex: 1,
        flags: FLAGS,
    });
    try {
        return pretext(await js.getFlatDast());
    } finally {
        await js.terminate();
    }
}

/** The PreTeXt of `source` exported through the core API. */
async function throughTheApi(source: string): Promise<string> {
    const doc = (await api()).createDocument();
    try {
        doc.load({ source, variantIndex: 1, flags: API_FLAGS });
        return pretext(fromApiFlatDast(doc.getFlatDast()));
    } catch (e) {
        return `throws: ${String(e).split("\n")[0]}`;
    } finally {
        doc.dispose();
    }
}

async function api(): Promise<DoenetCore> {
    core ??= await loadCore({
        wasm: fs.readFileSync(
            path.join(packages, "cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    });
    return core;
}

afterAll(() => {
    if (UPDATE) {
        writePages(LIST, found);
    }
});

describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
    "PreTeXt export through the core API, against the current core's",
    () => {
        for (const example of examplesInFiles(docsFiles())) {
            const key = exampleKey(example);
            it(key, async () => {
                const current = await throughCurrent(example.source);
                const throughApi = await throughTheApi(example.source);
                // An export that changes from one run to the next (a value
                // drawn at random beyond what the variant fixes) can't be
                // compared: it is left out. A draw with few outcomes can
                // repeat by chance, so a difference not on the list (one
                // that would fail) is run again before it counts, often
                // enough that no draw in the docs repeats every time: with
                // five more runs, an outcome drawn about a third of the time did.
                // An update runs fewer, since it reruns every difference.
                if (current !== throughApi) {
                    const runs = UPDATE ? 5 : known[key] ? 1 : 20;
                    for (let run = 0; run < runs; run++) {
                        const [again, apiAgain] = [
                            await throughCurrent(example.source),
                            await throughTheApi(example.source),
                        ];
                        if (again !== current || apiAgain !== throughApi) {
                            return;
                        }
                    }
                }
                if (current !== throughApi) {
                    const cause = listed[key]?.cause;
                    found[key] = {
                        first: firstDifference(current, throughApi),
                        ...(cause ? { cause } : {}),
                    };
                }
                if (UPDATE) return;
                if (known[key]) {
                    expect(
                        current,
                        `${key} gives the same PreTeXt through the API now: remove it from knownDifferences/`,
                    ).not.toBe(throughApi);
                } else {
                    expect(throughApi, key).toBe(current);
                }
            });
        }
    },
);
