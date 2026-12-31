/**
 * Printing on the cells core (#2862, exit criterion 3): a worksheet written
 * in DoenetML is exported to PreTeXt by `DoenetMLToPretext`, which runs on
 * the cells core through the core API (`loadCore` of `@doenet/doenetml-core`,
 * `doenetml-to-pretext/src/cells-core.ts`), and the PreTeXt is compiled to
 * the printed HTML by `PtxCompiler` (PreTeXt's XSL in Pyodide), each page on
 * a sheet of its own.
 *
 * What it checks is what a printout shows: a value the core computed, the
 * two pages, and an answer's blank to write in.
 *
 * Pyodide runs in Node here. Its packages are the ones the package's build
 * copies beside it (`vite.config.ts`): Pyodide's own files and PreFigure's
 * wheels, joined in one directory for `loadPyodide`'s `indexURL`. The
 * compiler needs `python/dist/pretext_wasm-0.1.0-py3-none-any.whl`, which
 * `build:python` makes.
 *
 * Not tested here: PreFigure figures. PreFigure's bundle doesn't load in
 * Node (its MathJax speech rule engine can't `require("fs")`), so its
 * browser API is a stub, and the worksheet has no `<graph>`; the compiler's
 * `compile_prefigure` then has nothing to draw.
 */
import { mkdtempSync, readdirSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { loadPyodide } from "pyodide";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { DoenetMLToPretext } from "@doenet/doenetml-to-pretext";
import { PtxCompiler } from "../src/index";

vi.mock("@doenet/prefigure", () => ({
    _PrefigBrowserApi: class {
        initFinished = Promise.resolve();
    },
}));

const SOURCE = `<problems>
  <page>
    <problem>
      <title>Counting</title>
      <p>Let <m>n</m> be <number name="n">3</number>. Then <m>n+1</m> is <number name="next">$n+1</number>.</p>
    </problem>
  </page>
  <page>
    <problem>
      <title>Adding</title>
      <p>What is <m>2+2</m>? <answer name="sum">4</answer></p>
    </problem>
  </page>
</problems>`;

/** A directory holding Pyodide's files and PreFigure's wheels, as the
 * package's build puts them in its `assets/`. */
function pyodideAssets(): string {
    const dir = mkdtempSync(join(tmpdir(), "doenet-print-pyodide-"));
    const pyodideDir = dirname(fileURLToPath(import.meta.resolve("pyodide")));
    const prefigureDir = join(
        dirname(fileURLToPath(import.meta.resolve("@doenet/prefigure"))),
        "..",
        "pyodide_packages",
    );
    for (const [from, files] of [
        [pyodideDir, readdirSync(pyodideDir)],
        [prefigureDir, readdirSync(prefigureDir)],
    ] as const) {
        for (const file of files) {
            try {
                symlinkSync(join(from, file), join(dir, file));
            } catch {
                // A name both have: Pyodide's own is kept.
            }
        }
    }
    return dir + "/";
}

/** The text of `html`, its tags dropped and its spaces run together. */
const textOf = (html: string) =>
    html
        .replace(/<script[\s\S]*?<\/script>/g, "")
        .replace(/<style[\s\S]*?<\/style>/g, "")
        .replace(/<[^>]+>/g, " ")
        .replace(/\s+/g, " ");

describe("a worksheet printed from the cells core", () => {
    let pretext: string;
    let html: string;

    beforeAll(async () => {
        pretext = await new DoenetMLToPretext().convert(SOURCE, {
            fragment: false,
            throwOnError: false,
        });
        const compiler = new PtxCompiler(
            loadPyodide({ indexURL: pyodideAssets() }),
        );
        await compiler.init();
        compiler.setMainPtx(pretext);
        html = await compiler.full_compile();
    }, 600_000);

    it("exports the core's computed value, both pages and the answer's blank", () => {
        expect(pretext).toContain("<worksheet");
        expect(pretext.match(/<page[\s>]/g)).toHaveLength(2);
        // `$n+1`, computed by the core
        expect(pretext).toMatch(/is\s*4\s*\./);
        // a math answer's blank is a math fill-in
        expect(pretext).toMatch(/<m><fillin\b[^>]*>/);
    });

    it("prints each page on a sheet of its own", () => {
        expect(html.match(/class="[^"]*\bonepage\b/g)).toHaveLength(2);
    });

    it("prints the core's computed value and the answer's blank", () => {
        const text = textOf(html);
        expect(text).toContain("Counting");
        expect(text).toContain("Adding");
        expect(text).toMatch(/is\s*4\s*\./);
        // the blank, as MathJax will draw it
        expect(html).toMatch(/\\fillinmath\{X+\}/);
    });
});
