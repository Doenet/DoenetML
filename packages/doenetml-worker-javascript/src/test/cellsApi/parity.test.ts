/**
 * The cells core through the core API (`@doenet/doenetml-core`, ADR 0120)
 * against the cells worker: each document of the principle cases and the
 * tag specs (`../principles/specCases.ts`), and each docs example
 * (`../docsExamples/docsExamples.ts`), loaded both ways, has the same flat
 * DAST, diagnostics and credit (ADR 0120, migration step 4).
 *
 * The cells worker's side is its session (`CellsSession`), loaded as the
 * worker loads it; the API's is a document that renders. The flat DAST is
 * compared element by element, without what only one side has: the API's
 * `writable`, and the bridge's `attributes` (always empty). Once the Rust
 * core builds the flat DAST (migration step 5), this checks it against the
 * TypeScript bridge it replaces.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { loadCore, type DoenetCore } from "../../../../doenetml-core/src";
import { CellsSession } from "../../../../doenetml-worker/src/cells/session";
import { FATAL_PREFIX } from "../../../../doenetml-core/src/cells/document";
import { readCaseFiles } from "../principles/specCases";
import { docsFiles, examplesInFiles } from "../docsExamples/docsExamples";

const packages = path.resolve(import.meta.dirname, "../../../..");

let core: DoenetCore;
beforeAll(async () => {
    core = await loadCore({
        wasm: fs.readFileSync(
            path.join(packages, "cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    });
});

/** A document to load both ways: its source and variant, and where it
 * comes from. */
type Loadable = { name: string; source: string; variant?: number };

/** Each document the cases load: a case's, and each `load` step's, in each
 * of its variants. */
function caseDocuments(): Loadable[] {
    const out: Loadable[] = [];
    for (const { file, cases } of readCaseFiles()) {
        for (const c of cases) {
            const sources = [
                c.doenetML,
                ...(c.steps ?? []).flatMap((s) =>
                    s.do === "load" && s.doenetML ? [s.doenetML] : [],
                ),
            ];
            for (const [i, source] of sources.entries()) {
                for (const variant of c.variants ?? [undefined]) {
                    out.push({
                        name: `${file}: ${c.name}${i > 0 ? ` (load ${i})` : ""}${variant === undefined ? "" : ` (variant ${variant})`}`,
                        source,
                        variant,
                    });
                }
            }
        }
    }
    return out;
}

/** Each docs example's source. */
function exampleDocuments(): Loadable[] {
    return examplesInFiles(docsFiles()).map((e) => ({
        name: `${e.file}:${e.line}`,
        source: e.source,
    }));
}

/** An element without what only one side has. */
function comparable(element: unknown): unknown {
    if (!element || typeof element !== "object") return element;
    const { attributes: _attributes, ...rest } = element as Record<
        string,
        unknown
    >;
    const data = rest.data as Record<string, unknown> | undefined;
    if (data) {
        // The API's `ElementData` carries `htmlId` (#3385), passed through
        // from the bridge until the switch, so both sides have it.
        const { writable: _writable, ...others } = data;
        rest.data = others;
    }
    return rest;
}

/** What differs between the two loads of `doc`, as lines; none when they
 * agree. */
async function differences({ source, variant }: Loadable): Promise<string[]> {
    const lines: string[] = [];
    const session = new CellsSession();
    session.setSource(normalizeDocumentDast(lezerToDast(source)), source);
    session.initialize({ variant: variant ?? 1 });
    let worker: Awaited<ReturnType<CellsSession["load"]>> | undefined;
    let workerError: string | undefined;
    try {
        worker = await session.load();
    } catch (e) {
        workerError = String(e);
    }
    const doc = core.createDocument();
    try {
        const loaded = doc.load({ source, variantIndex: variant });
        if (!loaded.ok || workerError !== undefined) {
            if (loaded.ok !== (workerError === undefined)) {
                lines.push(
                    `loads on ${loaded.ok ? "the API" : "the worker"} only: ${workerError ?? loaded.diagnostics?.[0]?.message}`,
                );
            }
            return lines;
        }
        const api = doc.getFlatDast();
        if (JSON.stringify(api.children) !== JSON.stringify(worker!.children)) {
            lines.push("the root's children differ");
        }
        const ids = new Set([
            ...Object.keys(api.elements).map(Number),
            ...worker!.elements.flatMap((e, id) => (e ? [id] : [])),
        ]);
        for (const id of [...ids].sort((a, b) => a - b)) {
            const a = JSON.stringify(comparable(api.elements[id]));
            const w = JSON.stringify(comparable(worker!.elements[id]));
            if (a !== w) lines.push(`element ${id}: API ${a}, worker ${w}`);
        }
        const apiDiagnostics = JSON.stringify(doc.getDiagnostics());
        const workerDiagnostics = JSON.stringify(worker!.diagnostics);
        if (apiDiagnostics !== workerDiagnostics) {
            lines.push(
                `diagnostics: API ${apiDiagnostics}, worker ${workerDiagnostics}`,
            );
        }
        const apiCredit = doc.getDocumentCredit().creditAchieved;
        const workerCredit = session.bridge!.credits().score;
        if (!Object.is(apiCredit, workerCredit)) {
            lines.push(`credit: API ${apiCredit}, worker ${workerCredit}`);
        }
    } finally {
        doc.dispose();
        session.free();
    }
    return lines;
}

describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
    "The core API against the cells worker",
    () => {
        for (const [title, documents] of [
            ["the cases' documents", caseDocuments()],
            ["the docs examples", exampleDocuments()],
        ] as const) {
            describe(title, () => {
                it("finds documents", () => {
                    expect(documents.length).toBeGreaterThan(0);
                });
                for (const loadable of documents) {
                    it(loadable.name, async () => {
                        // A load that finds the shared instance trapped
                        // resets it and fails, and the caller loads again
                        // (`resetCellsCore`): once, so a document isn't
                        // judged by the one before it.
                        let lines = await differences(loadable);
                        if (lines.some((l) => l.includes(FATAL_PREFIX))) {
                            lines = await differences(loadable);
                        }
                        expect(lines.join("\n")).toBe("");
                    });
                }
            });
        }
    },
);
