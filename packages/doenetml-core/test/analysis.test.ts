/**
 * The core API's analysis (ADR 0120, Decision 7): a source's names
 * resolved as a document resolves them, from a source node found by its
 * position, and its name-level diagnostics.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import { loadCore, type DoenetCore, type DocumentAnalysis } from "../src";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg-test/cells_wasm_bg.wasm", import.meta.url),
);

let core: DoenetCore;
beforeAll(async () => {
    core = await loadCore({ wasm: fs.readFileSync(WASM) });
});

/** An activity: a section with a graph and an answer, a repeat, and a
 * conditional content. */
const ACTIVITY = `<section name="sec">
  <title>Lines</title>
  <graph name="g"><point name="P">(1,2)</point><line name="l" through="$P (3,4)"/></graph>
  <answer name="ans"><mathInput name="mi"/><award>2x</award></answer>
  <repeat name="rep" for="1 2" valueName="v"><math name="inside">$v</math></repeat>
  <conditionalContent name="cc">
    <case condition="$mi = 1"><text name="msg">one</text></case>
    <else><text name="msg">other</text></else>
  </conditionalContent>
  <p name="end">$P.x and $nothing</p>
</section>
`;

/** The node the source writes at `text`, by its start offset. */
function nodeAt(analysis: DocumentAnalysis, text: string): number {
    const offset = ACTIVITY.indexOf(text);
    expect(offset).toBeGreaterThanOrEqual(0);
    const found = analysis
        .positions()
        .find(([, position]) => position.start.offset === offset);
    expect(found).toBeDefined();
    return found![0];
}

function path(text: string) {
    return text.split(".").map((name) => ({ name, index: [] as string[] }));
}

describe("analyze", () => {
    it("resolves names from a node as the document does", () => {
        const analysis = core.analyze(ACTIVITY);
        const end = nodeAt(analysis, `<p name="end">`);
        const point = nodeAt(analysis, `<point name="P">`);
        expect(analysis.resolvePath(path("P"), end)).toEqual({
            status: "resolved",
            node: point,
            unresolved: [],
        });
        expect(analysis.resolvePath(path("sec.g.P.x"), end)).toEqual({
            status: "resolved",
            node: point,
            unresolved: [{ name: "x", index: [] }],
        });
        // A name behind a repeat is reached only after an index.
        expect(analysis.resolvePath(path("inside"), end)).toEqual({
            status: "notFound",
        });
        expect(
            analysis.resolvePath(
                [
                    { name: "rep", index: ["2"] },
                    { name: "inside", index: [] },
                ],
                end,
            ),
        ).toEqual({
            status: "resolved",
            node: nodeAt(analysis, `<math name="inside">`),
            unresolved: [],
        });
        // Which `msg` is the branch the document chooses: the path stops
        // at the choice, `msg` unresolved.
        expect(analysis.resolvePath(path("cc.msg"), end)).toEqual({
            status: "resolved",
            node: nodeAt(analysis, `<conditionalContent name="cc"`),
            unresolved: [{ name: "msg", index: [] }],
        });
        // Bare, a name every branch declares stops at the choice too
        // (CHOICES-1.5).
        expect(analysis.resolvePath(path("msg"), end)).toEqual({
            status: "resolved",
            node: nodeAt(analysis, `<conditionalContent name="cc"`),
            unresolved: [{ name: "msg", index: [] }],
        });
        // Under the graph only.
        const graph = nodeAt(analysis, `<graph name="g">`);
        expect(
            analysis.resolvePath(path("ans"), graph, {
                skipParentSearch: true,
            }),
        ).toEqual({
            status: "resolved",
            node: graph,
            unresolved: [{ name: "ans", index: [] }],
        });
        analysis.dispose();
    });

    it("reports a name two elements share as not unique", () => {
        const analysis = core.analyze(
            `<section><math name="x"/></section><section><math name="x"/></section><p>$x</p>`,
        );
        expect(analysis.resolvePath(path("x"), 0)).toEqual({
            status: "notUnique",
        });
        analysis.dispose();
    });

    it("lists the names under a node", () => {
        const analysis = core.analyze(ACTIVITY);
        expect(
            analysis.namesUnder(nodeAt(analysis, `<section name="sec">`)),
            // A name every branch of a choice declares is visible outside it
            // (CHOICES-1.5).
        ).toEqual(["g", "P", "l", "ans", "mi", "rep", "cc", "msg", "end"]);
        expect(analysis.namesUnder(nodeAt(analysis, `<graph`))).toEqual([
            "P",
            "l",
        ]);
        expect(
            analysis.namesUnder(nodeAt(analysis, `<conditionalContent`)),
        ).toEqual(["msg"]);
        analysis.dispose();
    });

    it("gives every node's position and the name-level diagnostics", () => {
        const analysis = core.analyze(ACTIVITY);
        const offsets = analysis
            .positions()
            .map(([, position]) => position.start.offset);
        expect(offsets).toContain(ACTIVITY.indexOf(`<repeat`));
        expect(offsets).toContain(ACTIVITY.indexOf(`$nothing`));
        // The lint's accessibility findings, and the reference that names
        // nothing.
        const diagnostics = analysis.diagnostics();
        expect(diagnostics.map((d) => d.type)).toEqual([
            "accessibility",
            "accessibility",
            "error",
        ]);
        expect(diagnostics.find((d) => d.type === "error")).toMatchObject({
            type: "error",
            position: { start: { offset: ACTIVITY.indexOf(`$nothing`) } },
        });
        analysis.dispose();
        expect(() => analysis.namesUnder(0)).toThrow(/disposed/);
    });

    it("analyzes a source the parser could not read", () => {
        const analysis = core.analyze(`<p name="p">$p <math`);
        expect(analysis.resolvePath(path("p"), 0).status).toBe("resolved");
        expect(analysis.diagnostics().length).toBeGreaterThan(0);
        analysis.dispose();
    });
});
