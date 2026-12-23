/**
 * `@doenet/doenetml-core/analyze`: the core API's analysis without its
 * document, for the language server. It analyzes as `loadCore`'s `analyze`
 * does, and what it imports at run time never reaches the document, which
 * would bring the document's tables and words into the server's bundle.
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { loadCore } from "../src";
import { loadAnalyzer } from "../src/analyze";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg-test/cells_wasm_bg.wasm", import.meta.url),
);
const SOURCE = path.resolve(__dirname, "../src");

/** The package's source files `file` imports at run time (type-only
 * imports left out), and theirs, as resolved relative paths. */
function runtimeImports(file: string, seen = new Set<string>()): Set<string> {
    if (seen.has(file)) return seen;
    seen.add(file);
    const text = fs.readFileSync(file, "utf8");
    for (const m of text.matchAll(
        /^import\s+(?!type\b)[^;]*?from\s+["'](\.[^"']+)["']/gms,
    )) {
        const base = path.resolve(path.dirname(file), m[1]);
        const target = [`${base}.ts`, path.join(base, "index.ts")].find((f) =>
            fs.existsSync(f),
        );
        if (target) runtimeImports(target, seen);
    }
    return seen;
}

describe("the analysis-only entry", () => {
    it("analyzes as loadCore's analyze does", async () => {
        const wasm = fs.readFileSync(WASM);
        const analyzer = await loadAnalyzer({ wasm });
        const core = await loadCore({ wasm });
        const source = `<p><number name="n">5</number> $n $missing</p>`;
        const a = analyzer.analyze(source);
        const b = core.analyze(source);
        const ref = [{ name: "n", index: [] }];
        expect(a.resolvePath(ref, 0)).toEqual(b.resolvePath(ref, 0));
        expect(a.resolvePath(ref, 0).status).toBe("resolved");
        expect(a.diagnostics()).toEqual(b.diagnostics());
        expect(a.diagnostics().length).toBeGreaterThan(0);
    });

    it("does not import the document", () => {
        const files = [...runtimeImports(path.join(SOURCE, "analyze.ts"))].map(
            (f) => path.relative(SOURCE, f),
        );
        expect(files).toContain("cells/analysis.ts");
        expect(files).not.toContain("cells/document.ts");
        expect(files).not.toContain("cells/core.ts");
    });
});
