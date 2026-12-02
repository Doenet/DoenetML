import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * One description of a collection at load (`utils/dast/collectionsAtLoad.ts`,
 * #2712 item 2): every pass reads a collection's items the same way, the
 * passes that run before the sugar (the type of a `<list>`, D46 part 1) as
 * those after it (the type of a `<sort>`'s items, COLL-4).
 */
describe("one description of a collection at load @group4", () => {
    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const diagnostics = core
            .core!.diagnostics.filter(
                (d: any) => d.type === "error" || d.type === "warning",
            )
            .map((d: any) => d.code);
        const textOf = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.text;
        const typeOf = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].componentType;
        return { diagnostics, textOf, typeOf };
    }

    it("text written in a sort is the items its sugar makes, in a list before the sugar", async () => {
        // `3 1 2` is three numbers, so a text beside them is another type
        const mixed = await load(`
<sort name="so">3 1 2</sort>
<p><list name="l">$so <text>hi</text></list></p>`);
        expect(mixed.diagnostics).toEqual(["doenet-e0076"]);
        expect(await mixed.typeOf("l")).toBe("_error");

        // `type="text"` makes texts of them
        const texts = await load(`
<shuffle name="sh" type="text">b a</shuffle>
<p><list name="l">$sh <text>c</text></list></p>
<p><list name="l2">$sh <math>1</math></list></p>`);
        expect(texts.diagnostics).toEqual(["doenet-e0076"]);
        expect(await texts.typeOf("l")).toBe("textList");
        expect(await texts.typeOf("l2")).toBe("_error");
    });

    it("an index into a sort or shuffle is one of its items, in a list", async () => {
        const { diagnostics, textOf, typeOf } = await load(`
<sort name="so">3 1 2</sort>
<shuffle name="sh"><math>x</math><math>y</math></shuffle>
<p name="p"><list name="l">$so[2] $so[3]</list></p>
<p><list name="l2">$sh[1] <math>z</math></list></p>`);
        // typed from the items, with no `doenet-w0213`
        expect(diagnostics).toEqual([]);
        expect(await typeOf("l")).toBe("numberList");
        expect(await textOf("p")).toBe("2, 3");
        expect(await typeOf("l2")).toBe("mathList");
    });

    it("an index into a sort is one of its items in a sort too (COLL-4)", async () => {
        const { diagnostics } = await load(`
<sort name="so">3 1 2</sort>
<p><sort>$so[2] <text>hi</text></sort></p>`);
        expect(diagnostics).toEqual(["doenet-e0076"]);
    });
});
