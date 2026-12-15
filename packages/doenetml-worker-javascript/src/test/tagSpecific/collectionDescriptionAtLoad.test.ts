import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { besideTypedListTagDeprecations } from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * One description of a collection at load (`utils/dast/collectionsAtLoad.ts`,
 * #2712 item 2): every pass reads a collection's items the same way, the
 * passes that run before the sugar (the type of a `<list>`, LISTS-1.8) as
 * those after it (the type of a `<sort>`'s items, LISTS-2.5).
 */
describe("one description of a collection at load @group4", () => {
    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        // the deprecation of each typed list tag written is checked apart
        const diagnostics = besideTypedListTagDeprecations(
            core.core!.diagnostics as any[],
            doenetML,
        )
            .filter((d: any) => d.type === "error" || d.type === "warning")
            .map((d: any) => d.code);
        const textOf = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.text;
        const typeOf = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].componentType;
        return { diagnostics, textOf, typeOf };
    }

    it("text written in a sort is the items its sugar makes, in a list before the sugar", async () => {
        // `3 1 2` is three maths (TYPES-2.6), so a text beside them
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
        // maths (TYPES-2.6), tuples too
        expect(diagnostics).toEqual([]);
        expect(await typeOf("l")).toBe("mathList");
        expect(await textOf("p")).toBe("2, 3");
        expect(await typeOf("l2")).toBe("mathList");
        expect(await typeOf("l3")).toBe("mathList");
        expect(await textOf("p3")).toBe("(1, 2), (3, 4)");
    });

    it("an index into numbers and maths is a math, whichever is first", async () => {
        // the items are of one type, math (LISTS-2.5), so what is picked is a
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

    it(
        "an index into a sort is one of its items in a sort too (LISTS-2.5)",
        { tags: principle("LISTS-2.5") },
        async () => {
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
            // not the `3` written first (DIAGNOSTICS-2.3), and doesn't ask for a `type`
            // on this `<sort>`, which holds no text to read
            expect(errors[0].message).toContain("a `<math>` and a `<text>`");
            expect(errors[0].message).not.toContain("`3`");
            expect(errors[0].message).not.toContain("`type`");
        },
    );

    it(
        "an index in a repeat's for is one of the items (REPEATS-2.1)",
        { tags: principle("REPEATS-2.1") },
        async () => {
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
        },
    );

    it(
        "a name in every branch is a collection only when it is one, in a list made from it as in a list holding it (CHOICES-1.5, LISTS-1.3, LISTS-2.4)",
        { tags: principle("LISTS-1.3", "LISTS-2.4", "DIAGNOSTICS-2.7") },
        async () => {
            // a `<group>`, a `<conditionalContent>` and a one-pick `<select>`
            // are not collections (LISTS-2.4, CHOICES-1.8): they stand for what they hold.
            // Holding one component that is not a collection of those items,
            // in one case beside a collection in another, the name's type
            // differs with the case shown, so `doenet-e0094`, in the tag form
            // (`<list extend="$cc.x"/>`) as in the bare form
            // (`<list>$cc.x</list>`, REFERENCES-1.2). The tag form took the two for
            // collections of the same items, with no message
            const doenetMLOf = (
                first: string,
                second: string,
                list: string,
            ) => `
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
                    `<group name="x"><textList>a b</textList></group>`,
                    `<sequence name="x" length="2"/>`,
                ],
                [
                    `<conditionalContent name="x"><case condition="true"><textList>a b</textList></case></conditionalContent>`,
                    `<mathList name="x">1 2</mathList>`,
                ],
                [
                    `<select name="x"><option><mathList>1 2</mathList></option><option><math>1</math></option></select>`,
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
            // (CHOICES-1.5): a select of two maths and a list of maths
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
                expect((await textOf("p")).split(", ").sort()).toEqual([
                    "1",
                    "2",
                ]);
            }
        },
    );

    it(
        "a wrapper of one in a branch is compared as what it stands for, by the every-branch rule (LISTS-2.4, CHOICES-1.8, CHOICES-1.5)",
        { tags: principle("LISTS-2.4") },
        async () => {
            // a `<group>` of one component (not counting blank text, a comment
            // or a `<setup>`) stands for that component, and a one-shown-thing
            // whose every case or option shows one component of one type stands
            // for that type: beside that component's type in another case, the
            // name's type does not change with the case shown
            const doenetMLOf = (
                first: string,
                second: string,
                uses: string,
            ) => `
<boolean name="b">true</boolean>
<conditionalContent name="cc"><case condition="$b">${first}</case><else>${second}</else></conditionalContent>
${uses}`;
            const scalarUses = [
                `<p name="p">$cc.x</p>`,
                `<math name="m" extend="$cc.x"/>`,
            ];
            for (const [first, second] of [
                [
                    `<group name="x"><math>1</math></group>`,
                    `<math name="x">1</math>`,
                ],
                [
                    `<group name="x">
  <!-- one math -->
  <setup><number name="n">1</number></setup>
  <math>1</math>
</group>`,
                    `<math name="x">1</math>`,
                ],
                [
                    `<group name="x"><group><math>1</math></group></group>`,
                    `<math name="x">1</math>`,
                ],
                [
                    `<select name="x"><option><math>1</math></option><option><math>1</math></option></select>`,
                    `<math name="x">1</math>`,
                ],
                [
                    `<conditionalContent name="x"><case condition="true"><math>1</math></case><else><math>1</math></else></conditionalContent>`,
                    `<group name="x"><math>1</math></group>`,
                ],
            ]) {
                for (const uses of scalarUses) {
                    const { diagnostics, textOf } = await load(
                        doenetMLOf(first, second, uses),
                    );
                    expect(diagnostics, `${first} ${second} ${uses}`).toEqual(
                        [],
                    );
                    expect(
                        (await textOf(uses.includes("<p") ? "p" : "m")).trim(),
                        `${first} ${second} ${uses}`,
                    ).toBe("1");
                }
            }

            // a group of one list, a conditional content and a one-pick select
            // whose every case or option holds one, stand for the list, in a
            // list made from it as in a list holding it. With no `<else>`, the
            // conditional content may show nothing, as a name in every case
            // of one with no `<else>` may name nothing
            for (const first of [
                `<group name="x"><mathList>1 2</mathList></group>`,
                `<conditionalContent name="x"><case condition="true"><mathList>1 2</mathList></case></conditionalContent>`,
                `<select name="x"><option><mathList>1 2</mathList></option></select>`,
            ]) {
                for (const uses of [
                    `<list name="l">$cc.x</list>`,
                    `<list name="l" extend="$cc.x"/>`,
                ]) {
                    const { diagnostics, textOf } = await load(
                        doenetMLOf(
                            first,
                            `<mathList name="x">3 4</mathList>`,
                            `${uses}<p name="p">$l</p>`,
                        ),
                    );
                    expect(diagnostics, `${first} ${uses}`).toEqual([]);
                    expect(await textOf("p"), `${first} ${uses}`).toBe("1, 2");
                }
            }

            // what it stands for is of another type, or it holds several (a
            // container), or what it shows differs by option: the name's type
            // changes with the case shown
            for (const [first, second] of [
                [
                    `<group name="x"><math>1</math></group>`,
                    `<text name="x">a</text>`,
                ],
                [
                    `<group name="x"><math>1</math><math>2</math></group>`,
                    `<math name="x">1</math>`,
                ],
                [
                    `<select name="x"><option><math>1</math></option><option><text>a</text></option></select>`,
                    `<math name="x">1</math>`,
                ],
            ]) {
                const { diagnostics } = await load(
                    doenetMLOf(first, second, `<p name="p">$cc.x</p>`),
                );
                expect(diagnostics, `${first} ${second}`).toEqual([
                    "doenet-e0094",
                ]);
            }
            // read through in every branch, not only to make names alike: a
            // group of one math is a math beside a group of two (a container),
            // as a `<math>` is, and a one-pick select of a point is a point
            // beside a select of several points (a collection, LISTS-1.3), as a
            // `<point>` is (CHOICES-1.5, LISTS-2.4), in both orders, bare and in
            // the tag form (REFERENCES-1.2; a `<math>` made from it is `doenet-e0094`
            // too, #2781 decision 1: it was `doenet-e0064`). Bare, both pairs
            // loaded with no `e0094`, compared by their tags alone
            for (const [first, second, tag, tagCode] of [
                [
                    `<group name="x"><math>1</math></group>`,
                    `<group name="x"><math>1</math><math>2</math></group>`,
                    `<math name="t" extend="$cc.x"/>`,
                    "doenet-e0094",
                ],
                [
                    `<select name="x"><option><point>(1,2)</point></option></select>`,
                    `<select name="x" numToSelect="2"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select>`,
                    `<list name="t" extend="$cc.x"/>`,
                    "doenet-e0094",
                ],
            ]) {
                for (const [a, b] of [
                    [first, second],
                    [second, first],
                ]) {
                    for (const uses of [
                        `<p name="p">$cc.x</p>`,
                        `<p name="p">$cc.x[1]</p>`,
                        tag,
                    ]) {
                        const { diagnostics } = await load(
                            doenetMLOf(a, b, uses),
                        );
                        expect(diagnostics, `${a} ${b} ${uses}`).toEqual([
                            uses === tag ? tagCode : "doenet-e0094",
                        ]);
                    }
                }
            }
            // Nested choosers (#2745 item 3, decided by LISTS-1.3 and CHOICES-1.5):
            // a one-shown-thing stands for what it shows, so a one-pick select
            // of texts and one of numbers are a text and a number, which differ,
            // and one whose options hold a math and a text is a container,
            // beside a number. Before, one-shown-things of one tag in every
            // branch were compared by that tag and were alike (#2450).
            for (const first of [
                `<select name="x"><option><text>a</text></option></select>`,
                `<select name="x"><option><text>a</text></option><option><math>2</math></option></select>`,
            ]) {
                const { diagnostics } = await load(
                    doenetMLOf(
                        first,
                        `<select name="x"><option><number>1</number></option></select>`,
                        `<p name="p">$cc.x</p>`,
                    ),
                );
                expect(diagnostics, first).toEqual(["doenet-e0094"]);
            }
            // and through a branch container nested in a branch, whose every
            // case shows a one-pick select: it stands for what they show, alike
            // with a one-pick select of a math or a math, not with one of a text
            const nestedOf = (inner: string[]) =>
                `<conditionalContent><case condition="true"><select name="x"><option>${inner[0]}</option></select></case><else><select name="x"><option>${inner[1]}</option></select></else></conditionalContent>`;
            for (const [inner, other, codes] of [
                [
                    [`<math>1</math>`, `<math>2</math>`],
                    `<select name="x"><option><math>5</math></option></select>`,
                    [],
                ],
                [
                    [`<math>1</math>`, `<math>2</math>`],
                    `<math name="x">5</math>`,
                    [],
                ],
                [
                    [`<math>1</math>`, `<math>2</math>`],
                    `<select name="x"><option><text>a</text></option></select>`,
                    ["doenet-e0094"],
                ],
                // the nested one's own cases differ: its error
                [
                    [`<math>1</math>`, `<text>b</text>`],
                    `<math name="x">5</math>`,
                    ["doenet-e0094"],
                ],
            ] as const) {
                const { diagnostics, textOf } = await load(
                    doenetMLOf(
                        nestedOf([...inner]),
                        other,
                        `<p name="p">$cc.x</p>`,
                    ),
                );
                expect(diagnostics, `${inner.join()} ${other}`).toEqual(codes);
                if (codes.length === 0) {
                    expect(await textOf("p"), inner.join()).toBe("1");
                }
            }
            // but not when a case of the nested one shows a plain math: it is
            // a math, beside a one-pick select of a text
            {
                const { diagnostics } = await load(
                    doenetMLOf(
                        `<conditionalContent><case condition="true"><select name="x"><option><math>1</math></option></select></case><else><math name="x">2</math></else></conditionalContent>`,
                        `<select name="x"><option><text>a</text></option></select>`,
                        `<p name="p">$cc.x</p>`,
                    ),
                );
                expect(diagnostics).toEqual(["doenet-e0094"]);
            }
            // a conditional content whose case holds a group of two stands
            // for that group, a container (LISTS-1.3, LISTS-2.4): alike with a
            // group of two, as two groups are (`e0094` on `main`, by tag), and
            // not with a math
            for (const [second, codes] of [
                [`<group name="x"><math>3</math><math>4</math></group>`, []],
                [`<math name="x">3</math>`, ["doenet-e0094"]],
            ] as const) {
                const { diagnostics } = await load(
                    doenetMLOf(
                        `<conditionalContent name="x"><case condition="true"><group><math>1</math><math>2</math></group></case></conditionalContent>`,
                        second,
                        `<p name="p">$cc.x</p>`,
                    ),
                );
                expect(diagnostics, second).toEqual(codes);
            }
            // the same in a list made from it as in a list holding it: a select
            // of a `<mathList>` or a `<textList>` is a container, beside a
            // select of a `<mathList>`, `e0094` (it was the list's own `e0076`
            // alone, the two selects being alike by tag); two selects of
            // `<mathList>`s are alike, a list of maths
            for (const uses of [
                `<list name="l">$cc.x</list>`,
                `<list name="l" extend="$cc.x"/>`,
            ]) {
                for (const [first, codes] of [
                    [
                        `<select name="x"><option><mathList>1</mathList></option><option><textList>a</textList></option></select>`,
                        ["doenet-e0094"],
                    ],
                    [
                        `<select name="x"><option><mathList>1</mathList></option><option><mathList>3 4</mathList></option></select>`,
                        [],
                    ],
                ] as const) {
                    const { diagnostics } = await load(
                        doenetMLOf(
                            first,
                            `<select name="x"><option><mathList>2</mathList></option></select>`,
                            uses,
                        ),
                    );
                    expect(diagnostics, `${uses} ${first}`).toEqual(codes);
                }
            }
            // a tag made from a group of one math in one case and a text in
            // another is as one made from a math and a text (`doenet-e0094`,
            // the bare form's error, #2781 decision 1)
            const tag = `<text name="t" extend="$cc.x"/>`;
            for (const first of [
                `<math name="x">1</math>`,
                `<group name="x"><math>1</math></group>`,
            ]) {
                const { diagnostics } = await load(
                    doenetMLOf(first, `<text name="x">a</text>`, tag),
                );
                expect(diagnostics, first).toEqual(["doenet-e0094"]);
            }
        },
    );

    it(
        "a tag made from a chooser follows the one definition of a one-shown-thing (CHOICES-1.8, LISTS-1.3)",
        { tags: principle("LISTS-1.3") },
        async () => {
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
        },
    );
});
