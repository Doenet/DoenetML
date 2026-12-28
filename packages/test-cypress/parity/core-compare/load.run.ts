/**
 * Loads documents in both cores through the core-neutral `HeadlessCore`
 * (the principle cases' and docs examples' own factories,
 * `doenetml-worker-javascript/src/test/utils/headless-cores.ts`) and writes,
 * for each, what it shows after the load and after each of its steps
 * (`shows`, the case runner's), and its credit at the end, as one line of
 * JSON per document to `$CORE_COMPARE_OUT`. `./run.mjs` runs it once per
 * shard (`$CORE_COMPARE_SHARD`, `i/n`) and compares the two cores.
 *
 * The documents: every case of `docs/principles` and `docs/tags`, with its
 * steps, in its first variant (or none), and every docs-nextra example. The
 * cells core is loaded as its `HeadlessCore` loads it, unpruned; stream 19
 * found a pruned load the same in everything a reader sees
 * (`packages/cells-core/docs/known-tip-reds.md`).
 */
import fs from "node:fs";
import { it } from "vitest";
import type { HeadlessCore } from "@doenet/utils";
import {
    headlessFactory,
    type CoreName,
} from "../../../doenetml-worker-javascript/src/test/utils/headless-cores";
import {
    createCore,
    takeStep,
    wait,
} from "../../../doenetml-worker-javascript/src/test/principles/runCase";
import { shows } from "../../../doenetml-worker-javascript/src/test/principles/shows";
import { readCaseFiles } from "../../../doenetml-worker-javascript/src/test/principles/specCases";
import {
    docsFiles,
    examplesInFiles,
    exampleKey,
} from "../../../doenetml-worker-javascript/src/test/docsExamples/docsExamples";

type Step = { do: string; [key: string]: unknown };
type Doc = {
    key: string;
    doenetML: string;
    variant?: number;
    flags?: Record<string, unknown>;
    steps: Step[];
};

/** Every document compared, in a fixed order. */
function documents(): Doc[] {
    const docs: Doc[] = [];
    for (const { file, cases } of readCaseFiles()) {
        for (const c of cases) {
            docs.push({
                key: `case ${file}: ${c.name}`,
                doenetML: c.doenetML,
                variant: c.variants?.[0],
                flags: c.flags as Record<string, unknown> | undefined,
                steps: (c.steps ?? []) as Step[],
            });
        }
    }
    for (const example of examplesInFiles(docsFiles())) {
        docs.push({
            key: `example ${exampleKey(example)}`,
            doenetML: example.source,
            steps: [],
        });
    }
    return docs;
}

/** What one document shows on `coreName`: after the load and after each
 * step, until a step fails; its credit at the end. */
async function observe(coreName: CoreName, doc: Doc) {
    const made = await headlessFactory(coreName);
    const out: {
        shows: string[];
        credit?: number;
        error?: string;
        stepError?: string;
        kinds?: string[];
        diagnostics?: string[];
    } = { shows: [] };
    const options = (doenetML: string, variantIndex?: number) => ({
        doenetML,
        variantIndex,
        flags: doc.flags as never,
    });
    // The DoenetML and variant loaded now: the document's, or a `load`
    // step's, which a `reload` loads again.
    let doenetML = doc.doenetML;
    let variant = doc.variant;
    let core: HeadlessCore;
    try {
        core = await createCore(
            made,
            coreName,
            options(doenetML, variant),
            undefined,
        );
    } catch (e) {
        out.error = String(e).slice(0, 300);
        return out;
    }
    try {
        out.shows.push(shows(await core.getFlatDast()));
        for (const step of doc.steps) {
            try {
                if (step.do === "reload") {
                    const savedState = await core.serializeState();
                    await core.terminate();
                    core = await createCore(
                        made,
                        coreName,
                        { ...options(doenetML, variant), savedState },
                        undefined,
                    );
                } else if (step.do === "load") {
                    await core.terminate();
                    doenetML =
                        (step.doenetML as string | undefined) ?? doc.doenetML;
                    variant = (step.variant as number | undefined) ?? variant;
                    core = await createCore(
                        made,
                        coreName,
                        options(doenetML, variant),
                        undefined,
                    );
                } else if (step.do === "wait") {
                    await wait(core, coreName, step.ms as number);
                } else if (step.do === "setStyleOverrides") {
                    out.stepError = "setStyleOverrides: not compared";
                    break;
                } else {
                    await takeStep(core, coreName, step as never, false);
                }
                out.shows.push(shows(await core.getFlatDast()));
            } catch (e) {
                out.stepError = `${step.do}: ${String(e).slice(0, 200)}`;
                break;
            }
        }
        const dast = await core.getFlatDast();
        out.kinds = [
            ...new Set(dast.elements.map((e) => e.name).filter(Boolean)),
        ].sort();
        try {
            out.diagnostics = (await core.getDiagnostics())
                .filter((d) => d.type === "error" || d.type === "warning")
                .map((d) => `${d.type} ${d.code ?? ""}`)
                .sort();
        } catch {
            // No diagnostics to compare.
        }
        try {
            out.credit = (await core.getDocumentCredit()).credit;
        } catch {
            // No credit to compare.
        }
    } catch (e) {
        out.error = String(e).slice(0, 300);
    } finally {
        await core.terminate();
    }
    return out;
}

it("loads each document of its shard in both cores", async () => {
    const [i, n] = (process.env.CORE_COMPARE_SHARD ?? "0/1")
        .split("/")
        .map(Number);
    const outFile = process.env.CORE_COMPARE_OUT;
    if (!outFile) throw Error("set CORE_COMPARE_OUT");
    // Only the documents whose key this matches, when set: to run again
    // a few (`run.mjs --only <regex>`).
    const only = process.env.CORE_COMPARE_ONLY
        ? new RegExp(process.env.CORE_COMPARE_ONLY)
        : null;
    const all = documents().filter((d) => !only || only.test(d.key));
    // Where a restarted shard starts: past a document that hung (`run.mjs`).
    const from = Number(process.env.CORE_COMPARE_FROM ?? i);
    // How many documents one process loads: the cores' memory grows with
    // each, so `run.mjs` starts a new process for the next batch.
    const batch = Number(process.env.CORE_COMPARE_BATCH ?? Infinity);
    for (let k = from, done = 0; k < all.length; k += n, done++) {
        if (done === batch) {
            fs.writeFileSync(`${outFile}.at`, JSON.stringify({ next: k }));
            return;
        }
        const doc = all[k];
        // The document being loaded, for `run.mjs`'s watchdog.
        fs.writeFileSync(`${outFile}.at`, JSON.stringify({ k, key: doc.key }));
        const line: Record<string, unknown> = {
            key: doc.key,
            doenetML: doc.doenetML,
        };
        for (const coreName of ["js", "cells"] as const) {
            line[coreName] = await observe(coreName, doc);
        }
        fs.appendFileSync(outFile, JSON.stringify(line) + "\n");
    }
    fs.writeFileSync(`${outFile}.at`, JSON.stringify({ done: true }));
});
