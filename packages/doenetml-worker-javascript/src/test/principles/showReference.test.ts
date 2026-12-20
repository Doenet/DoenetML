/**
 * `HeadlessCore.showReference`: what a reference shows and is, asked of a
 * loaded document without changing it, on the JavaScript core and on the
 * cells core (run through the core API), which shows the references
 * declared when it is made. The runner reads every reference check with
 * it (`./runCase.ts`).
 */
import { describe, expect, it, vi } from "vitest";
import type { HeadlessCore } from "@doenet/utils";
import { headlessFactory } from "../utils/headless-cores";
import type { ReferenceSite } from "./referenceChecks";
import { canonicalShows, shows } from "./shows";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

const SKIP = process.env.DOENET_TEST_CORE === "rust";

/** What a reader and a host see of `core` now: what it draws, what it
 * saves, and what it reports. */
async function observable(core: HeadlessCore) {
    return {
        flatDast: JSON.stringify(await core.getFlatDast()),
        state: JSON.stringify(await core.serializeState()),
        diagnostics: JSON.stringify(await core.getDiagnostics()),
    };
}

/** Ask `core` about `ref` at `at`, checking that nothing it shows, saves or
 * reports changes, and give what it shows, its value and its diagnostics. */
async function ask(core: HeadlessCore, ref: string, at?: string) {
    const before = await observable(core);
    const shown = await core.showReference(ref, at);
    expect(await observable(core)).toEqual(before);
    return {
        shows: canonicalShows(shows(shown.flatDast)),
        value: shown.value,
        diagnostics: shown.diagnostics,
    };
}

async function jsCore(doenetML: string) {
    return (await headlessFactory("js")).create({ doenetML });
}

describe.skipIf(SKIP)("showReference on the JavaScript core", () => {
    it("says it supports it, and takes the references declared at load", async () => {
        const core = await (
            await headlessFactory("js")
        ).create({
            doenetML: `<p name="p">hi</p>`,
            references: [{ ref: "$p", at: "$p" }],
        });
        expect(core.capabilities.showReference).toBe(true);
        // a reference not declared is answered too
        expect((await ask(core, "$p.text")).value).toEqual([
            { componentType: "text", value: "hi" },
        ]);
        await core.terminate();
    });

    it("reads the live document, after the load and after actions, and leaves it as it was", async () => {
        const core = await jsCore(
            `<graph name="g"><point name="P">(1,2)</point></graph><p name="p">a</p>`,
        );
        expect(await ask(core, "$P.x")).toEqual({
            shows: "1",
            value: [{ componentType: "math", value: 1 }],
            diagnostics: [],
        });
        expect((await ask(core, "$P")).shows).toBe("(1,2)");
        const P = await core.resolvePath("P");
        if (P.status !== "resolved") throw Error("no P");
        await core.dispatchAction({
            componentIdx: P.component.componentIdx,
            actionName: "movePoint",
            args: { x: 3, y: 4 },
        });
        expect((await ask(core, "$P.x")).value).toEqual([
            { componentType: "math", value: 3 },
        ]);
        expect((await ask(core, "$P.xs[2]")).shows).toBe("4");
        // asked again, the same
        expect((await ask(core, "$P.x")).shows).toBe("3");
        // the document's own components are as they were: a reference made
        // after the asking is drawn as before
        expect(canonicalShows(shows(await core.getFlatDast()))).toBe(
            "[graph:point]a",
        );
        await core.terminate();
    });

    it("resolves from `at`: a section, a <p>, a <graph> and a repeat's iteration", async () => {
        const core = await jsCore(`
<section name="s1"><number name="x">1</number></section>
<section name="s2"><number name="x">2</number></section>
<p name="p1"><number name="y">3</number></p><p name="p2"><number name="y">4</number></p>
<graph name="g1"><point name="z">(5,6)</point></graph><graph name="g2"><point name="z">(7,8)</point></graph>
<repeatForSequence name="r" from="1" to="3" valueName="v" indexName="i"><p>$v</p></repeatForSequence>
`);
        // from the root, `x` names more than one component
        expect((await ask(core, "$x")).diagnostics.map((d) => d.code)).toEqual([
            "doenet-e0105",
        ]);
        expect((await ask(core, "$x", "$s1")).shows).toBe("1");
        expect((await ask(core, "$x", "$s2")).shows).toBe("2");
        expect((await ask(core, "$y", "$p2")).shows).toBe("4");
        expect((await ask(core, "$z", "$g2")).value).toEqual([
            { componentType: "point", value: ["vector", 7, 8] },
        ]);
        expect((await ask(core, "$v", "$r[2]")).value).toEqual([
            { componentType: "number", value: 2 },
        ]);
        expect((await ask(core, "$i", "$r[3]")).shows).toBe("3");
        await core.terminate();
    });

    it("resolves a repeat's value and index from inside an iteration, and of a repeat the iteration is in", async () => {
        // `i` is read, so the repeat holds the indices as one list; `w` is
        // not, so the outer repeat holds its values nowhere
        const core = await jsCore(`
<repeat name="r" for="a b" valueName="v" indexName="i"><p name="q">$v $i <text name="t">z</text></p></repeat>
<repeatForSequence name="o" from="1" to="2" valueName="w"><repeat name="inner" for="c d" valueName="u"><p name="q2">$u</p></repeat></repeatForSequence>
`);
        expect((await ask(core, "$i", "$r[2].q")).value).toEqual([
            { componentType: "integer", value: 2 },
        ]);
        expect((await ask(core, "$i", "$r[2].q.t")).shows).toBe("2");
        expect((await ask(core, "$v", "$r[2].q.t")).shows).toBe("b");
        expect((await ask(core, "$w", "$o[2].inner[1]")).value).toEqual([
            { componentType: "number", value: 2 },
        ]);
        expect((await ask(core, "$w", "$o[2].inner[1].q2")).shows).toBe("2");
        expect((await ask(core, "$u", "$o[2].inner[2].q2")).shows).toBe("d");
        await core.terminate();
    });

    it("leaves a component made from its content as it is", async () => {
        const doenetML = `<point name="P"/><math name="m">x+1</math><text name="t">ab</text>`;
        const core = await jsCore(doenetML);
        expect(await ask(core, "$P", "$P")).toMatchObject({
            shows: "(0,0)",
            value: [{ componentType: "point", value: ["vector", 0, 0] }],
        });
        expect(await ask(core, "$m", "$m")).toMatchObject({
            shows: "x+1",
            value: [{ componentType: "math", value: ["+", "x", 1] }],
        });
        expect(await ask(core, "$t", "$t")).toMatchObject({
            shows: "ab",
            value: [{ componentType: "text", value: "ab" }],
        });
        expect(canonicalShows(shows(await core.getFlatDast()))).toBe(
            "(0,0)x+1ab",
        );
        await core.terminate();
    });

    it("gives a bad reference's diagnostic from the call, not in the document", async () => {
        const core = await jsCore(`<point name="P">(1,2)</point>`);
        const nonexistent = await ask(core, "$P.nonexistent");
        expect(nonexistent.shows).toBe("⟦⟧");
        expect(
            nonexistent.diagnostics.map((d) => [
                d.type,
                d.code,
                d.inReference,
                d.position?.start.offset,
                d.position?.end.offset,
            ]),
        ).toEqual([["error", "doenet-e0106", true, 0, 14]]);
        expect(nonexistent.diagnostics[0].message).toContain(
            "`$P.nonexistent`",
        );
        const nope = await ask(core, "$nope");
        expect(nope.shows).toBe("⟦⟧");
        expect(nope.diagnostics.map((d) => [d.type, d.code])).toEqual([
            ["error", "doenet-e0104"],
        ]);
        expect(nope.diagnostics[0].message).toContain("`$nope`");
        expect(await core.getDiagnostics()).toEqual([]);
        await core.terminate();
    });

    it("gives the diagnostics the reference would cause written there, accessibility ones too", async () => {
        const doenetML = `<graph name="g" description="d"/><graph name="h"/>`;
        const core = await jsCore(doenetML);
        // as the document reports it, of a reference written at its end
        const written = await jsCore(`${doenetML}$h`);
        const fromWritten = (await written.getDiagnostics()).filter(
            (d) => (d.position?.start?.offset ?? 0) >= doenetML.length,
        );
        expect(fromWritten.map((d) => [d.type, d.code])).toEqual([
            ["accessibility", "doenet-a0001"],
        ]);
        const h = await ask(core, "$h");
        expect(
            h.diagnostics.map((d) => [
                d.type,
                d.code,
                d.inReference,
                d.position?.start.offset,
                d.position?.end.offset,
            ]),
        ).toEqual([["accessibility", "doenet-a0001", true, 0, 2]]);
        expect(h.diagnostics[0].message).toBe(fromWritten[0].message);
        expect((await ask(core, "$g")).diagnostics).toEqual([]);
        await core.terminate();
        await written.terminate();
    });

    it("answers calls made without waiting, one at a time", async () => {
        const doenetML = `<graph name="g"><point name="P">(1,2)</point></graph><math name="m">x+1</math>`;
        const refs = ["$P", "$nope", "$m", "$g", "$P.x", "$zz"];
        const inTurn = await jsCore(doenetML);
        const expected = [];
        for (const ref of refs) expected.push(await ask(inTurn, ref));
        const core = await jsCore(doenetML);
        const before = await observable(core);
        const together = await Promise.all([
            ...refs.map((ref) => core.showReference(ref)),
            core.getFlatDast(),
        ]);
        expect(
            together.slice(0, refs.length).map((shown: any) => ({
                shows: canonicalShows(shows(shown.flatDast)),
                value: shown.value,
                diagnostics: shown.diagnostics,
            })),
        ).toEqual(expected);
        expect(await observable(core)).toEqual(before);
        await inTurn.terminate();
        await core.terminate();
    });

    it("rejects a place that names nothing and what is not one reference", async () => {
        const core = await jsCore(`<p name="p">a</p>`);
        await expect(core.showReference("$p", "$nothing")).rejects.toThrow(
            /names no one component/,
        );
        await expect(core.showReference("p")).rejects.toThrow(
            /is not a reference/,
        );
        await expect(core.showReference("$p $p")).rejects.toThrow(
            /is not a reference/,
        );
        await core.terminate();
    });
});

describe.skipIf(SKIP)("showReference on the cells core", () => {
    /** A core of `doenetML`, declaring `references`. */
    async function cellsCore(
        doenetML: string,
        references: ReferenceSite[] = [],
    ) {
        return (await headlessFactory("cells")).create({
            doenetML,
            references,
        });
    }

    /** What a host sees of a core: its flat DAST, saved state and
     * diagnostics. */
    async function seen(core: HeadlessCore) {
        const state = await core.serializeState();
        return {
            flatDast: await core.getFlatDast(),
            coreState: state.coreState,
            diagnostics: await core.getDiagnostics(),
        };
    }

    it("shows a declared reference's value, live", async () => {
        const references = [
            { ref: "$n" },
            { ref: "$x", at: "$sec2" },
            { ref: "$v", at: "$r[2]" },
            { ref: "$i", at: "$r[3].q" },
        ];
        const doenetML = `<number name="n">5</number>
            <section name="sec2"><number name="x">7</number></section>
            <repeatForSequence name="r" length="3" valueName="v" indexName="i"><p name="q">$v</p></repeatForSequence>`;
        const core = await cellsCore(doenetML, references);
        expect(core.capabilities.showReference).toBe(true);
        const values = async () =>
            Promise.all(
                references.map(
                    async ({ ref, at }) =>
                        (await core.showReference(ref, at)).value,
                ),
            );
        expect(await values()).toEqual([
            [{ componentType: "number", value: 5 }],
            [{ componentType: "number", value: 7 }],
            [expect.objectContaining({ value: 2 })],
            [expect.objectContaining({ value: 3 })],
        ]);
        await core.terminate();
    });

    it("changes nothing the document shows, saves or reports", async () => {
        const doenetML = `<graph><point name="P">(1,2)</point></graph><p name="p">$P.x</p>
            <select name="s"><option><p>a</p></option><option><p>b</p></option></select>`;
        const references = [
            { ref: "$P.x" },
            { ref: "$P", at: "$p" },
            { ref: "$nope" },
            { ref: "$P.nonexistent" },
            { ref: "$s" },
        ];
        for (const variantIndex of [1, 2]) {
            const plain = await (
                await headlessFactory("cells")
            ).create({ doenetML, variantIndex });
            const declared = await (
                await headlessFactory("cells")
            ).create({ doenetML, variantIndex, references });
            for (const { ref, at } of references) {
                await declared.showReference(ref, at);
            }
            expect(await seen(declared)).toEqual(await seen(plain));
            await plain.terminate();
            await declared.terminate();
        }
    });

    it("gives a bad reference's diagnostics, marked in it", async () => {
        const core = await cellsCore(`<point name="P">(1,2)</point>`, [
            { ref: "$nope" },
        ]);
        const shown = await core.showReference("$nope");
        expect(shown.value).toEqual(
            expect.not.arrayContaining([
                expect.objectContaining({ value: expect.anything() }),
            ]),
        );
        expect(shown.diagnostics).toEqual([
            expect.objectContaining({ type: "error", inReference: true }),
        ]);
        await core.terminate();
    });

    it("rejects what is not one reference, a place that names nothing, and a reference not declared", async () => {
        const core = await cellsCore(`<p name="p">a</p>`, [{ ref: "$p" }]);
        await expect(core.showReference("p")).rejects.toThrow(
            /not one reference/,
        );
        await expect(core.showReference("$p $p")).rejects.toThrow(
            /not one reference/,
        );
        await expect(core.showReference("$p", "$nothing")).rejects.toThrow(
            /does not name one component/,
        );
        await expect(core.showReference("$p", "$p")).rejects.toThrow(
            /declared/,
        );
        await core.terminate();
    });
});
