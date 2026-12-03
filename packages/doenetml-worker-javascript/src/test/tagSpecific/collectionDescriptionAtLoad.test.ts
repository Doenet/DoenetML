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

    it("a name in every branch is a collection only when it is one, in a list made from it as in a list holding it (D74 amendment, COLL-1, COLL-3)", async () => {
        // a `<group>`, a `<conditionalContent>` and a one-pick `<select>`
        // are not collections (COLL-3, D72): in one case beside a list in
        // another, the name's type differs with the case shown, so
        // `doenet-e0094`, in the tag form (`<list extend="$cc.x"/>`) as in
        // the bare form (`<list>$cc.x</list>`, REF-1). The tag form took the
        // two for collections of the same items, with no message
        const doenetMLOf = (first: string, second: string, list: string) => `
<boolean name="b">true</boolean>
<conditionalContent name="cc"><case condition="$b">${first}</case><else>${second}</else></conditionalContent>
${list}
<p name="p">$l</p>`;
        const lists = [
            `<list name="l">$cc.x</list>`,
            `<list name="l" extend="$cc.x"/>`,
        ];
        for (const [first, second] of [
            [
                `<group name="x"><math>1</math></group>`,
                `<repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat>`,
            ],
            [
                `<group name="x"><mathList>1 2</mathList></group>`,
                `<mathList name="x">1 2</mathList>`,
            ],
            [
                `<group name="x"><mathList>1 2</mathList></group>`,
                `<sequence name="x" length="2"/>`,
            ],
            [
                `<conditionalContent name="x"><case condition="true"><mathList>1 2</mathList></case></conditionalContent>`,
                `<mathList name="x">1 2</mathList>`,
            ],
            [
                `<select name="x"><option><mathList>1 2</mathList></option></select>`,
                `<mathList name="x">1 2</mathList>`,
            ],
            [
                `<repeat name="x" for="1 2" valueName="v"><point>($v, 1)</point></repeat>`,
                `<select name="x"><option><point>(7, 7)</point></option></select>`,
            ],
            [
                `<select name="x" numToSelect="2"><option><atom symbol="H"/></option><option><atom symbol="C"/></option></select>`,
                `<group name="x"><atom symbol="O"/></group>`,
            ],
        ]) {
            for (const list of lists) {
                const { diagnostics } = await load(
                    doenetMLOf(first, second, list),
                );
                expect(diagnostics, `${first} ${second} ${list}`).toEqual([
                    "doenet-e0094",
                ]);
            }
        }

        // collections of the same items are alike whatever their tags
        // (the D74 amendment): a select of two maths and a list of maths
        for (const list of lists) {
            const { diagnostics, textOf, typeOf } = await load(
                doenetMLOf(
                    `<select name="x" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select>`,
                    `<mathList name="x">3 4</mathList>`,
                    list,
                ),
            );
            expect(diagnostics, list).toEqual([]);
            expect(await typeOf("l")).toBe("mathList");
            expect((await textOf("p")).split(", ").sort()).toEqual(["1", "2"]);
        }
    });

    it("a tag made from a chooser follows the one definition of a one-shown-thing (D72 item 5, COLL-1)", async () => {
        // `numToSelect` written as anything but a literal `1` (`01`) is a
        // collection, so a `<math>` made from it is `doenet-e0064`, as a
        // list holding it already read it (#2758); it was made from the
        // pick. A literal `1`, with blanks or none, and a copy of a
        // one-pick chooser, pick one
        for (const chooser of [
            `<select name="s" numToSelect="01"><option><math>1</math></option><option><math>2</math></option></select>`,
            `<selectFromSequence name="s" numToSelect="01" from="1" to="1"/>`,
        ]) {
            const { diagnostics, typeOf } = await load(`
${chooser}
<math name="m" extend="$s"/>`);
            expect(diagnostics, chooser).toEqual(["doenet-e0064"]);
            expect(await typeOf("m")).toBe("_error");
        }
        for (const chooser of [
            `<select name="s" numToSelect=" 1 "><option><math>1</math></option></select>`,
            `<selectFromSequence name="s" from="1" to="1"/>`,
            `<selectFromSequence name="s0" from="1" to="1"/><selectFromSequence name="s" copy="$s0"/>`,
        ]) {
            const { diagnostics, textOf } = await load(`
${chooser}
<math name="m" extend="$s"/>`);
            expect(diagnostics, chooser).toEqual([]);
            expect(await textOf("m")).toBe("1");
        }
    });
});
