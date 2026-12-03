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
        // `3 1 2` is three maths (D46 part 1 item 8), so a text beside them
        // is another type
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
<sort name="tu">(3,4) (1,2)</sort>
<p name="p"><list name="l">$so[2] $so[3]</list></p>
<p><list name="l2">$sh[1] <math>z</math></list></p>
<p name="p3"><list name="l3">$tu[1] $tu[2]</list></p>`);
        // typed from the items, with no `doenet-w0213`: text pieces are
        // maths (D46 part 1 item 8), tuples too
        expect(diagnostics).toEqual([]);
        expect(await typeOf("l")).toBe("mathList");
        expect(await textOf("p")).toBe("2, 3");
        expect(await typeOf("l2")).toBe("mathList");
        expect(await typeOf("l3")).toBe("mathList");
        expect(await textOf("p3")).toBe("(1, 2), (3, 4)");
    });

    it("an index into numbers and maths is a math, whichever is first", async () => {
        // the items are of one type, math (D46), so what is picked is a
        // math, which may be `$m` or the `<math>`, not the first item's
        // `<number>`, which would show `x` as `NaN`
        const { diagnostics, textOf, typeOf } = await load(`
<math name="m">x</math>
<sort name="so">3 $m 2</sort>
<shuffle name="sh"><number>1</number><math>y</math></shuffle>
<select name="sel" numToSelect="2"><option><number>1</number></option><option><math>z</math></option></select>
<p name="p"><list name="l">$so[3]</list></p>
<p name="p2"><list name="l2">$sh[1] $sh[2]</list></p>
<p name="p3"><list name="l3">$sel[1] $sel[2]</list></p>`);
        expect(diagnostics).toEqual([]);
        expect(await typeOf("l")).toBe("mathList");
        expect(await textOf("p")).toBe("x");
        expect(await typeOf("l2")).toBe("mathList");
        expect((await textOf("p2")).split(", ").sort()).toEqual(["1", "y"]);
        expect(await typeOf("l3")).toBe("mathList");
        expect((await textOf("p3")).split(", ").sort()).toEqual(["1", "z"]);
    });

    it("an index into items of two types is not read", async () => {
        // either may be picked, so the list's type can't be read
        const { diagnostics, typeOf } = await load(`
<select name="sel" numToSelect="2"><option><text>a</text></option><option><math>x</math></option></select>
<p><list name="l">$sel[1]</list></p>`);
        expect(diagnostics).toEqual(["doenet-w0213"]);
        expect(await typeOf("l")).toBe("mathList");
    });

    it("an index into a sort is one of its items in a sort too (COLL-4)", async () => {
        const { core } = await createTestCore({
            doenetML: `
<sort name="so">3 1 2</sort>
<p><sort>$so[2] <text>hi</text></sort></p>`,
        });
        const errors = core.core!.diagnostics.filter(
            (d: any) => d.type === "error" || d.type === "warning",
        );
        expect(errors.map((d: any) => d.code)).toEqual(["doenet-e0076"]);
        // any of the items may be picked, so the message names a math,
        // not the `3` written first (DIAG-3), and doesn't ask for a `type`
        // on this `<sort>`, which holds no text to read
        expect(errors[0].message).toContain("a `<math>` and a `<text>`");
        expect(errors[0].message).not.toContain("`3`");
        expect(errors[0].message).not.toContain("`type`");
    });

    it("an index in a repeat's for is one of the items (COLL-5)", async () => {
        // the value is a boolean, as for the whole `$sh`, not a blank math
        const typed = await load(`
<shuffle name="sh"><boolean>true</boolean><boolean>true</boolean></shuffle>
<repeat name="r" for="$sh[2] $sh[1]" valueName="v"><p><list>$v</list></p></repeat>`);
        expect(typed.diagnostics).toEqual([]);
        expect(await typed.textOf("r[1].v")).toBe("true");

        // beside a text, or with a `type` it isn't, it is the error the
        // whole `$so` already is
        for (const repeat of [
            `<repeat for="$so[2] $t" valueName="v"><p>$v</p></repeat>`,
            `<repeat type="text" for="$so[2]" valueName="v"><p>$v</p></repeat>`,
        ]) {
            const mixed = await load(`
<text name="t">hi</text><sort name="so">3 1 2</sort>
${repeat}`);
            expect(mixed.diagnostics, repeat).toEqual(["doenet-e0081"]);
        }
    });
});
