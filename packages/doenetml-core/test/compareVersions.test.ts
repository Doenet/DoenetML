/**
 * Whether an edit is safe for every student, as a host asks it (ADR 0017,
 * #2954): `compareVersions` over two sources.
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import { compareVersions as compare } from "../src";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg-test/cells_wasm_bg.wasm", import.meta.url),
);

function compareVersions(
    oldSource: string,
    newSource: string,
    renames: [string, string][] = [],
) {
    return compare(oldSource, newSource, renames, {
        wasm: fs.readFileSync(WASM),
    });
}

const GRAPH = `<graph name="g" xMin="-10" xMax="10"><point name="p" x="1" y="2"/></graph>`;

describe("compareVersions", () => {
    it("finds an unchanged document safe", async () => {
        expect(await compareVersions(GRAPH, GRAPH)).toEqual({
            safe: true,
            failures: [],
        });
    });

    it("finds widened bounds safe", async () => {
        const r = await compareVersions(
            GRAPH,
            GRAPH.replace(`xMax="10"`, `xMax="20"`),
        );
        expect(r.safe).toBe(true);
    });

    // ADR 0017's table: a raised `xmin` fails condition 1.
    it("fails a raised xmin on condition 1", async () => {
        const r = await compareVersions(
            GRAPH,
            GRAPH.replace(`xMin="-10"`, `xMin="0"`),
        );
        expect(r.safe).toBe(false);
        expect(r.failures).toContainEqual(
            expect.objectContaining({ key: "g.p", condition: 1 }),
        );
        const failure = r.failures.find((f) => f.key === "g.p")!;
        expect(typeof failure.reason).toBe("string");
        expect(failure.node).not.toBeNull();
        expect(failure.oldNode).not.toBeNull();
    });

    // ADR 0017's table: a new point at `x="$n"` fails condition 3.
    it("fails an added input reading old state on condition 3", async () => {
        const r = await compareVersions(
            `<numberInput name="n"/><graph name="g"/>`,
            `<numberInput name="n"/><graph name="g"><point name="p" x="$n" y="0"/></graph>`,
        );
        expect(r.safe).toBe(false);
        expect(r.failures).toContainEqual(
            expect.objectContaining({
                key: "g.p",
                condition: 3,
                oldNode: null,
            }),
        );
    });

    it("finds a recorded rename safe", async () => {
        const old = `<section name="s"><numberInput name="a"/></section>`;
        const renamed = `<section name="t"><numberInput name="a"/></section>`;
        expect((await compareVersions(old, renamed)).failures).toContainEqual(
            expect.objectContaining({ key: "s.a", condition: 1 }),
        );
        expect(await compareVersions(old, renamed, [["s", "t"]])).toEqual({
            safe: true,
            failures: [],
        });
    });
});
