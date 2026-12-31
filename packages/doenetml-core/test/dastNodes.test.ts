/**
 * `@doenet/doenetml-core/dast-nodes`: the DAST's nodes by the cells core's
 * ids, for a main thread. It must stay light: no import of the rest of the
 * core API or of the core's wasm, which a viewer's main bundle would then
 * carry.
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { dastNodes } from "../src/dastNodes";

describe("the dast-nodes entry", () => {
    it("numbers the root 0, and each node after its contents", () => {
        const text = { type: "text", value: "hi" };
        const p = {
            type: "element",
            name: "p",
            attributes: {},
            children: [text],
        };
        const root = { type: "root", children: [p] };
        expect(dastNodes(root)).toEqual([root, text, p]);
    });

    it("numbers an element's attributes before its children, whichever its object lists first (#4346)", () => {
        const cond = { type: "text", value: "true" };
        const kid = { type: "text", value: "shown" };
        // As the normalizer makes a `<case>`: children listed first.
        const c = {
            type: "element",
            name: "case",
            children: [kid],
            attributes: {
                condition: {
                    type: "attribute",
                    name: "condition",
                    children: [cond],
                },
            },
        };
        const root = { type: "root", children: [c] };
        expect(dastNodes(root)).toEqual([root, cond, kid, c]);
    });

    it("imports nothing but its own module", () => {
        for (const file of [
            "src/dastNodes.ts",
            "src/cells/bridge/dastNodes.ts",
        ]) {
            const source = fs.readFileSync(
                path.resolve(__dirname, "..", file),
                "utf8",
            );
            const imports = [
                ...source.matchAll(
                    /^\s*(?:import|export)\b[^;]*?from\s+"([^"]+)"/gm,
                ),
            ].map((m) => m[1]);
            expect(
                imports.filter((i) => i !== "./cells/bridge/dastNodes"),
                file,
            ).toEqual([]);
        }
    });
});
