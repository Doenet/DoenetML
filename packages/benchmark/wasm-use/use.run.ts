/**
 * One shard of the measurement (`./measure.mjs`): loads each document in the
 * instrumented cells wasm, in an instance of its own, uses it, and writes
 * when each function first ran, as one line of JSON per document to
 * `$USE_OUT`.
 *
 * Each document runs as the viewer runs it, through the cells worker
 * (`CellsCoreWorker`), which computes only what is drawn or graded, in these
 * stages:
 *
 *  1. `load`: to the first view;
 *  2. `first`: the first thing a reader can do on the page (`./actions.ts`);
 *  3. `more`: everything else they can do there;
 *  4. `submit`: each answer submitted;
 *  5. `save`: the state reported, and the document loaded again from it;
 *  6. `host`: what a host may ask for, the structure, the variant, the
 *     diagnostics;
 *  7. `steps`: a spec case's own steps, in each of its variants, as the case
 *     runner takes them, which also computes every property.
 *  8. `editor`: the source's analysis and the comparison of two versions,
 *     which an editor asks for.
 *
 * The last two are for finding what nothing runs: no page does them.
 */
import fs from "node:fs";
import path from "node:path";
import { deflateSync } from "node:zlib";
import { it, vi } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import init from "@doenet/cells-core/pkg/cells_wasm.js";
import {
    cellsCoreGeneration,
    cellsCoreReady,
    initCellsCore,
    resetCellsCore,
} from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { compareVersions } from "../../doenetml-core/src/cells/compareVersions";
import { loadCore } from "../../doenetml-core/src/cells/core";
import { createCellsApiHeadlessCoreFactory } from "../../doenetml-worker/src/cells/headless";
import {
    createCore,
    takeStep,
    wait,
} from "../../doenetml-worker-javascript/src/test/principles/runCase";
import { interactions, type Interaction } from "./actions";

vi.hoisted(() => {
    // `worker.ts` exposes an instance over Comlink as it loads, and ends its
    // worker when terminated.
    const realm = globalThis as Record<string, unknown>;
    realm.addEventListener ??= () => {};
    realm.close ??= () => {};
});
const { CellsCoreWorker } =
    await import("../../doenetml-worker/src/cells/worker");

type Doc = {
    key: string;
    doenetML: string;
    steps?: { do: string; [key: string]: unknown }[];
    variants?: number[];
    flags?: Record<string, unknown>;
    styleOverrides?: unknown;
};

const { USE_OUT, USE_AT, USE_WASM, USE_DOCS, USE_FROM, USE_SHARDS, USE_BATCH } =
    process.env as Record<string, string>;

const flags = {
    showCorrectness: true,
    showFeedback: true,
    showHints: true,
    allowSaveState: true,
    solutionDisplayMode: "button",
};

/** Where the profile goes in the wasm's memory, kept for one instance. */
let profileAt: { exports: any; pointer: number; size: number } | undefined;

/** For each function the wasm defines, in order, whether it has run since
 * the instance was made. */
async function hasRun(): Promise<Uint32Array> {
    const exports = (await init()) as any;
    if (profileAt?.exports !== exports) {
        const size = exports.__write_profile(0, 0);
        const pointer = exports.__wbindgen_malloc(size, 8);
        profileAt = { exports, pointer, size };
    }
    const { pointer, size } = profileAt!;
    exports.__write_profile(pointer, size);
    // The module's hash (8 bytes), then each function's turn to run first,
    // 0 for one that hasn't.
    return new Uint32Array(
        exports.memory.buffer.slice(pointer + 8, pointer + size),
    );
}

/** `doc`'s record: each function's stage, 0 for none. */
async function use(doc: Doc) {
    const notes: Record<string, unknown> = {};
    resetCellsCore();
    await cellsCoreReady();
    let stages: Uint8Array | undefined;
    const end = async (stage: number) => {
        const ran = await hasRun();
        stages ??= new Uint8Array(ran.length);
        for (let i = 0; i < ran.length; i++)
            if (ran[i] && !stages[i]) stages[i] = stage;
    };
    const generation = cellsCoreGeneration();
    const source = doc.doenetML;
    const dast = () => normalizeDocumentDast(lezerToDast(source));
    let report: any;
    const open = async (initialState?: unknown) => {
        const worker: any = new CellsCoreWorker();
        worker.setCoreType("cells");
        worker.setStateReporter((r: any) => (report = r.state));
        worker.setEventSender(() => {});
        await worker.setSource({ source, dast: dast() });
        await worker.initialize({
            flags: { ...flags, ...doc.flags },
            ...(initialState ? { initialState } : {}),
        });
        return { worker, drawn: await worker.returnDast() };
    };
    const tags = new Set<string>();
    const visit = (node: any) => {
        if (node?.type === "element") tags.add(node.name);
        for (const child of node?.children ?? []) visit(child);
        for (const a of Object.values(node?.attributes ?? {})) visit(a);
    };
    visit(dast());
    notes.tags = [...tags].sort();
    let worker: any;
    const acted: Record<string, number> = {};
    const failed: Record<string, number> = {};
    const act = async ({ kind, actions }: Interaction) => {
        for (const action of actions) {
            try {
                await worker.dispatchAction(action);
                acted[kind] = (acted[kind] ?? 0) + 1;
            } catch (e) {
                failed[`${action.component}.${action.actionName}`] = 1;
                notes.actionError ??= String(e).slice(0, 200);
            }
            if (cellsCoreGeneration() !== generation) throw Error("panic");
        }
    };
    try {
        const loaded = await open();
        worker = loaded.worker;
        const drawn = loaded.drawn.elements;
        notes.drawn = [
            ...new Set(drawn.map((e: any) => e?.name).filter(Boolean)),
        ].sort();
        notes.errors = (loaded.drawn.diagnostics ?? []).filter(
            (d: any) => d.type === "error",
        ).length;
        await end(1);
        const { uses, submissions } = interactions(drawn);
        for (const use of uses.slice(0, 1)) await act(use);
        await end(2);
        for (const use of uses.slice(1)) await act(use);
        await end(3);
        for (const submission of submissions) await act(submission);
        await end(4);
        await worker.flushState();
        if (report) await (await open(report)).worker.terminate();
        await end(5);
        await worker.documentStructure();
        await worker.generatedVariant();
        await worker.variant();
        await worker.diagnostics();
        await end(6);
        await worker.terminate();
    } catch (e) {
        notes.error = String(e).slice(0, 300);
        // After a panic the instance is another one, whose functions
        // would count as the document's.
        if (cellsCoreGeneration() !== generation) notes.panic = true;
        else await end(6);
    }
    if (doc.steps && !notes.panic) {
        for (const variant of doc.variants?.length ? doc.variants : [1]) {
            try {
                await takeSteps(doc, variant);
            } catch (e) {
                notes.stepError ??= String(e).slice(0, 200);
            }
        }
        if (cellsCoreGeneration() === generation) await end(7);
    }
    if (cellsCoreGeneration() === generation) {
        try {
            const analysis: any = (await loadCore()).analyze(source);
            analysis.diagnostics();
            const [node] = analysis.positions().at(-1) ?? [0];
            analysis.namesUnder(node);
            for (const name of names(source))
                analysis.resolvePath([{ name, index: [] }], node);
            analysis.dispose();
            await compareVersions(source, source);
            await compareVersions(
                source,
                `${source}<mathInput name="added"/>`,
                names(source).map((name) => [name, `${name}2`]),
            );
        } catch (e) {
            notes.editorError = String(e).slice(0, 200);
        }
        await end(8);
    }
    return {
        key: doc.key,
        ...notes,
        acted,
        failed: Object.keys(failed),
        stages: stages && deflateSync(stages).toString("base64"),
    };
}

/** The first few names the source gives. */
function names(source: string): string[] {
    const all = [...source.matchAll(/\bname="([A-Za-z_]\w*)"/g)];
    return [...new Set(all.map((m) => m[1]))].slice(0, 5);
}

/** A spec case's steps, through the core-neutral `HeadlessCore`. */
async function takeSteps(doc: Doc, variant: number) {
    const made = await createCellsApiHeadlessCoreFactory();
    let doenetML = doc.doenetML;
    let index = variant;
    const references = names(doenetML).map((name) => ({ ref: `$${name}` }));
    const create = (savedState?: unknown) =>
        createCore(
            made,
            "cells",
            {
                doenetML,
                variantIndex: index,
                flags: doc.flags as never,
                savedState: savedState as never,
                references,
            },
            doc.styleOverrides as never,
        );
    let core = await create();
    try {
        for (const step of doc.steps!) {
            if (step.do === "reload") {
                const saved = await core.serializeState();
                await core.terminate();
                core = await create(saved);
            } else if (step.do === "load") {
                await core.terminate();
                doenetML = (step.doenetML as string) ?? doc.doenetML;
                index = (step.variant as number) ?? index;
                core = await create();
            } else if (step.do === "wait") {
                await wait(core, "cells", step.ms as number);
            } else if (step.do === "setStyleOverrides") {
                await core.setStyleOverrides?.(step.styleOverrides as never);
            } else {
                await takeStep(core, "cells", step as never, false);
            }
            await core.getFlatDast();
        }
        await core.getDiagnostics();
        for (const { ref } of references)
            await core.showReference(ref).catch(() => {});
        await core.getDocumentCredit();
    } finally {
        await core.terminate();
    }
}

it("uses each document of its shard", async () => {
    await initCellsCore(fs.readFileSync(path.resolve(USE_WASM)));
    const docs: Doc[] = JSON.parse(fs.readFileSync(USE_DOCS, "utf8"));
    const shards = Number(USE_SHARDS);
    let k = Number(USE_FROM);
    // A new process after a while, as the instances' memories add up.
    for (let n = Number(USE_BATCH); k < docs.length && n > 0; k += shards) {
        n--;
        const doc = docs[k];
        // The document being used, for `measure.mjs`'s watch for a hang.
        fs.writeFileSync(USE_AT, JSON.stringify({ k }));
        const started = performance.now();
        const line = await use(doc);
        fs.appendFileSync(
            USE_OUT,
            JSON.stringify({
                ...line,
                ms: Math.round(performance.now() - started),
                mb: Math.round(process.memoryUsage().rss / 1e6),
            }) + "\n",
        );
    }
    fs.writeFileSync(
        USE_AT,
        JSON.stringify(k < docs.length ? { next: k } : { done: true }),
    );
});
