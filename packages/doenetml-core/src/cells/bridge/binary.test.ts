/**
 * The worker sends the DAST to the core in the binary wire format (ADR
 * 0002, #3026), and a document loads from it as it loads from JSON: the
 * same flat DAST, for every golden document and for text outside ASCII.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import { encodeDast } from "@doenet/cells-core/cdast-encode";
import { initCellsCore, loadCellsDocument } from "./loadCellsCore";
import { CellsBridge } from "./bridge";

const CELLS_CORE = path.resolve(__dirname, "../../../../cells-core");
let memory: WebAssembly.Memory;

beforeAll(async () => {
    memory = await initCellsCore(
        fs.readFileSync(path.join(CELLS_CORE, "pkg/cells_wasm_bg.wasm")),
    );
});

/** The core's flat DAST (its view, ADR 0120) of `core`. */
function flatDast(core: Core): { elements: Record<string, any> } {
    core.view_enable("{}", "{}", 0);
    return JSON.parse(core.view_flat_dast_json()!);
}

/** The flat DAST of `source` loaded as the worker loads it, and as it
 * loads from JSON. */
async function bothWays(source: string) {
    const dast = normalizeDocumentDast(lezerToDast(source));
    const binary = flatDast((await loadCellsDocument(dast)).core);
    const json = flatDast(
        new CellsBridge(
            new Core(new TextEncoder().encode(JSON.stringify(dast)), 0),
            memory,
        ).core,
    );
    return { binary, json };
}

describe("the binary wire format", () => {
    it("is what the worker sends", () => {
        const bytes = encodeDast(normalizeDocumentDast(lezerToDast("<p/>")));
        expect(new TextDecoder().decode(bytes.subarray(0, 4))).toBe("CDST");
    });

    it("is not sent for a document with a parser error, whose message it does not carry", async () => {
        const source = `<p><math>x+1</p>\n<graph><point>(1,2)</point></grap\n`;
        const dast = normalizeDocumentDast(lezerToDast(source));
        expect(encodeDast(dast, { refuseParserErrors: true })).toBeNull();
        expect(encodeDast(dast)).toBeInstanceOf(Uint8Array);
        const { binary, json } = await bothWays(source);
        expect(binary).toEqual(json);
        expect(
            Object.values(binary.elements).some(
                (e: any) =>
                    e?.type === "error" &&
                    e.message.startsWith("Invalid DoenetML"),
            ),
        ).toBe(true);
    });

    it("loads every golden document as JSON does", async () => {
        const golden = path.join(CELLS_CORE, "crates/cells-bench/golden");
        let count = 0;
        for (const file of fs.readdirSync(golden)) {
            if (!file.endsWith(".doenet")) continue;
            const source = fs.readFileSync(path.join(golden, file), "utf8");
            const { binary, json } = await bothWays(source);
            expect(binary, file).toEqual(json);
            count++;
        }
        expect(count).toBeGreaterThan(0);
    });

    it("carries text outside ASCII as JSON does", async () => {
        const { binary, json } = await bothWays(
            `<p name="p">héllo — 𝔸 done</p><text name="t">α+β</text>`,
        );
        expect(binary).toEqual(json);
        expect(JSON.stringify(binary)).toContain("héllo — 𝔸 done");
        expect(JSON.stringify(binary)).toContain("α+β");
    });

    it("writes each string's UTF-8 as TextEncoder does, a lone surrogate as U+FFFD", () => {
        const value = "a\uD800b \uDC00 é 𝔸";
        const bytes = encodeDast({
            type: "root",
            children: [{ type: "text", value }],
        });
        const utf8 = new TextEncoder().encode(value);
        const at = bytes.findIndex((_, i) =>
            utf8.every((b, j) => bytes[i + j] === b),
        );
        expect(at).toBeGreaterThan(0);
        // The string table's last offset is the strings' total length:
        // "" (the root's name) and `value`.
        const view = new DataView(bytes.buffer, bytes.byteOffset);
        expect(view.getUint32(12, true)).toBe(utf8.length);
    });
});
