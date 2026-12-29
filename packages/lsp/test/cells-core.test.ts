/**
 * The language server on the cells core, through the core API (exit
 * criterion 3: each consumer loads a real document through the API). Given
 * the cells core's WebAssembly (`initializationOptions.cellsWasmUrl`), the
 * server analyzes each document with `DoenetCore.analyze`: a reference's
 * members are completed from the analysis, and what the core finds wrong
 * is reported with the parser's and the schema's diagnostics.
 */
import { afterAll, beforeAll, describe, expect, it } from "vitest";
// Required to use a worker inside a test
import "@vitest/web-worker";
// @ts-ignore
import LSPWorker from "../src/index?worker";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import { initWorker } from "./utils/init-message-connection";
import type {
    CompletionItem,
    Diagnostic,
} from "vscode-languageserver-protocol";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg/cells_wasm_bg.wasm", import.meta.url),
);

type LspConn = Awaited<ReturnType<typeof initWorker>>["lspConn"];

let cellsWasmUrl: string;
beforeAll(() => {
    cellsWasmUrl = URL.createObjectURL(new Blob([fs.readFileSync(WASM)]));
});
afterAll(() => URL.revokeObjectURL(cellsWasmUrl));

/** The completions at `position`, once the core has analyzed the source. */
async function completionsAt(
    lspConn: LspConn,
    uri: string,
    position: { line: number; character: number },
): Promise<string[]> {
    for (let i = 0; i < 100; i++) {
        const result = await lspConn.getCompletion({
            textDocument: { uri },
            position,
        });
        const items: CompletionItem[] = Array.isArray(result)
            ? result
            : (result?.items ?? []);
        if (items.length > 0) return items.map((item) => item.label);
        await new Promise((resolve) => setTimeout(resolve, 50));
    }
    return [];
}

/** The diagnostics the server publishes for `uri`, once `done` says they
 * are the ones awaited. */
function diagnosticsOf(
    lspConn: LspConn,
    uri: string,
    done: (diagnostics: Diagnostic[]) => boolean,
): Promise<Diagnostic[]> {
    return new Promise((resolve, reject) => {
        const timer = setTimeout(
            () => reject(Error("No such diagnostics were published.")),
            20_000,
        );
        lspConn.onDiagnostics((params) => {
            if (params.uri === uri && done(params.diagnostics)) {
                clearTimeout(timer);
                resolve(params.diagnostics);
            }
        });
    });
}

/** An activity: a section with a graph, a reference that names nothing, and
 * a reference whose members are being typed. */
const ACTIVITY = `<section name="sec">
  <title>Lines</title>
  <graph name="g"><point name="P">(1,2)</point></graph>
  <p name="p1">The point is $P.</p>
</section>
<p>Missing: $nothing</p>
$sec.`;

describe("the language server on the cells core", () => {
    it("completes a reference's members and reports the core's diagnostics", async () => {
        const worker: Worker = new LSPWorker();
        const { lspConn } = await initWorker(worker, undefined, {
            cellsWasmUrl,
        });
        const uri = "file:///activity.doenet";
        const published = diagnosticsOf(lspConn, uri, (diagnostics) =>
            diagnostics.some((d) => d.message.includes("nothing")),
        );
        await lspConn.textDocumentOpened({
            textDocument: {
                uri,
                languageId: "doenet",
                version: 1,
                text: ACTIVITY,
            },
        });

        const lines = ACTIVITY.split("\n");
        const labels = await completionsAt(lspConn, uri, {
            line: lines.length - 1,
            character: lines.at(-1)!.length,
        });
        expect(labels).toEqual(expect.arrayContaining(["g", "p1", "P"]));

        // The reference that names nothing, where it is written: the
        // cells core's error, which neither the parser nor the schema finds.
        const diagnostics = await published;
        const missing = diagnostics.filter((d) =>
            d.message.includes("nothing"),
        );
        expect(missing).toHaveLength(1);
        const line = lines.findIndex((l) => l.includes("$nothing"));
        expect(missing[0]).toMatchObject({
            severity: 1,
            range: {
                start: { line, character: lines[line].indexOf("$nothing") },
            },
        });
        worker.terminate();
    });

    it("keeps each document's names its own, and follows an edit", async () => {
        const worker: Worker = new LSPWorker();
        const { lspConn } = await initWorker(worker, undefined, {
            cellsWasmUrl,
        });
        const uriA = "file:///doc-a.doenet";
        const uriB = "file:///doc-b.doenet";
        const at = { line: 1, character: 6 };
        await lspConn.textDocumentOpened({
            textDocument: {
                uri: uriA,
                languageId: "doenet",
                version: 1,
                text: `<section name="secA"><p name="fromA">A</p></section>\n$secA.`,
            },
        });
        await lspConn.textDocumentOpened({
            textDocument: {
                uri: uriB,
                languageId: "doenet",
                version: 1,
                text: `<section name="secB"><p name="fromB">B</p></section>\n$secB.`,
            },
        });
        const a = await completionsAt(lspConn, uriA, at);
        expect(a).toContain("fromA");
        expect(a).not.toContain("fromB");
        expect(await completionsAt(lspConn, uriB, at)).toContain("fromB");

        await lspConn.textDocumentChanged({
            textDocument: { uri: uriB, version: 2 },
            contentChanges: [
                {
                    text: `<section name="secB"><p name="fromB2">B</p></section>\n$secB.`,
                    range: {
                        start: { character: 0, line: 0 },
                        end: { line: Number.MAX_SAFE_INTEGER, character: 0 },
                    },
                },
            ],
        });
        let b: string[] = [];
        for (let i = 0; i < 100 && !b.includes("fromB2"); i++) {
            b = await completionsAt(lspConn, uriB, at);
        }
        expect(b).toContain("fromB2");
        expect(b).not.toContain("fromB");
        expect(await completionsAt(lspConn, uriA, at)).not.toContain("fromB2");
        worker.terminate();
    });

    // #2950: what a load reports and no parser or schema finds, shown
    // without running the document: an attribute nothing reads and a
    // reference cycle, each where it is written.
    it("reports an unsupported attribute and a reference cycle where they are written", async () => {
        const worker: Worker = new LSPWorker();
        const { lspConn } = await initWorker(worker, undefined, {
            cellsWasmUrl,
        });
        const uri = "file:///core-errors.doenet";
        const text = `<p bogusAttr="1">hi</p>
<math name="a">$b</math>
<math name="b">$a</math>`;
        const published = diagnosticsOf(
            lspConn,
            uri,
            (diagnostics) =>
                diagnostics.some((d) => d.message.includes("bogusAttr")) &&
                diagnostics.some((d) => d.message.includes("Circular")),
        );
        await lspConn.textDocumentOpened({
            textDocument: { uri, languageId: "doenet", version: 1, text },
        });
        const diagnostics = await published;
        const lines = text.split("\n");
        const attribute = diagnostics.filter((d) =>
            d.message.includes("bogusAttr"),
        );
        expect(attribute.length).toBeGreaterThan(0);
        expect(attribute.every((d) => d.range.start.line === 0)).toBe(true);
        const cycle = diagnostics.filter((d) => d.message.includes("Circular"));
        expect(cycle).toHaveLength(2);
        expect(
            cycle.map((d) => d.range.start).sort((x, y) => x.line - y.line),
        ).toEqual([
            { line: 1, character: lines[1].indexOf("$b") },
            { line: 2, character: lines[2].indexOf("$a") },
        ]);
        expect(cycle.every((d) => d.severity === 1)).toBe(true);
        worker.terminate();
    });
});
