/**
 * PreTeXt export and printing through the cells core API (ADR 0120,
 * migration step 10; exit criterion 3's consumer check): `DoenetMLToPretext`
 * given the core API computes a real document in process, and what it
 * writes is what a printout is compiled from.
 */
import { beforeAll, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { loadCore, type DoenetCore } from "../../../../doenetml-core/src";

// The worker bundle the JavaScript path boots, which the API path never
// uses (and which needs a build).
vi.mock("../../../../doenetml-to-pretext/src/index-inline-worker", () => ({}));
const { DoenetMLToPretext, doenetMLToPretext } =
    await import("../../../../doenetml-to-pretext/src/index");

const packages = path.resolve(import.meta.dirname, "../../../..");
let cellsCore: DoenetCore;

beforeAll(async () => {
    cellsCore = await loadCore({
        wasm: fs.readFileSync(
            path.join(packages, "cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    });
});

describe("PreTeXt export through the core API", () => {
    it("exports a document the cells core computes, with no worker", async () => {
        const converter = new DoenetMLToPretext({ cellsCore });
        const pretext = await converter.convert(
            `<section><title>Sums</title>
              <p>Two and three make <number name="n">2+3</number>; twice that is <number>2$n</number>.</p>
              <cascade>
                <section><title>First</title><p><answer>1</answer></p></section>
                <section><title>Second</title><p>The second step.</p></section>
              </cascade>
            </section>`,
        );
        expect(converter._worker).toBeNull();
        expect(pretext).toMatch(/^<\?xml version="1.0" encoding="UTF-8"\?>/);
        expect(pretext).toContain("<title>Sums</title>");
        expect(pretext).toContain("Two and three make 5; twice that is 10.");
        // `revealCascades`: every step, though the first is not answered.
        expect(pretext).toContain("<title>Second</title>");
        expect(pretext).toContain("The second step.");
    });

    it("exports the variant asked for, and refuses a document with an error box", async () => {
        const source = `<selectFromSequence name="k" from="1" to="5" /><p>k is $k.</p>`;
        const [first, second] = await Promise.all(
            [1, 2].map((variantIndex) =>
                doenetMLToPretext(source, { cellsCore, variantIndex }),
            ),
        );
        expect(first).toMatch(/k is \d\./);
        expect(second).toMatch(/k is \d\./);
        expect(first).not.toBe(second);
        await expect(
            doenetMLToPretext(`<p>$nothing</p>`, { cellsCore }),
        ).rejects.toThrow(/errors/);
    });
});

describe("Printing through the core API", () => {
    it("lays a document written in pages out as a worksheet, a page per problem", async () => {
        const pretext = await doenetMLToPretext(
            `<problems>
              <page><problem><p><answer><label>What is <m>2 + 2</m>?</label>4</answer></p></problem></page>
              <page><problem><p><answer><label>What is <m>3 + 3</m>?</label>6</answer></p></problem></page>
            </problems>`,
            { cellsCore },
        );
        const worksheet = /<worksheet>([\s\S]*)<\/worksheet>/.exec(pretext);
        expect(worksheet, pretext).not.toBeNull();
        const pages = worksheet![1].match(/<page>/g) ?? [];
        expect(pages).toHaveLength(2);
        expect(worksheet![1]).not.toContain("<problems");
        expect(worksheet![1].match(/<exercise\b/g)).toHaveLength(2);
    });
});
