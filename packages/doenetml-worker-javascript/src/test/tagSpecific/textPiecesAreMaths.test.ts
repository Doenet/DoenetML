import { afterEach, describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { setListFormsEnabled } from "../../utils/dast/listForms";
import {
    getDiagnosticsBesideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Pieces of text are maths unless `type` says otherwise (TYPES-2.6) in every
 * tag that reads its text through `returnBreakStringsIntoTypeSugarInstruction`:
 * `<sort>`, `<shuffle>`, `<sortIndices>`, `<tally>`, and `<indexOf>`, `<argMin>`, `<argMax>` and
 * `<searchSorted>`. They were read as numbers when every piece named one,
 * and as texts otherwise. Maths with no numerical value are ordered by their
 * text, after those with one.
 *
 * Each document is loaded with `<sort>` and `<shuffle>` built as lists where
 * they can be, and as composites, and again from the state it saved, and
 * what an author sees must be the same every time.
 */
describe("text pieces are maths in sort, shuffle and the list operators @group4", () => {
    afterEach(() => {
        setListFormsEnabled(true);
    });

    async function read(
        doenetML: string,
        names: string[],
        {
            asLists = true,
            initialState,
        }: { asLists?: boolean; initialState?: string } = {},
    ) {
        setListFormsEnabled(asLists);
        try {
            const { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({ doenetML, initialState });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const texts: Record<string, string> = {};
            for (const name of names) {
                texts[name] =
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.text;
            }
            const componentTypeOf = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].componentType;
            // the deprecation of each typed list tag written is checked apart
            const diagnostics = getDiagnosticsBesideTypedListTagDeprecations(
                core,
                doenetML,
            );
            await core.saveImmediately();
            return {
                texts,
                componentTypeOf,
                codes: [...diagnostics.errors, ...diagnostics.warnings].map(
                    (d) => d.code,
                ),
                state: scoreState.state,
            };
        } finally {
            setListFormsEnabled(true);
        }
    }

    /**
     * The text of each `<p>` in `names`, which must be `expected`, with no
     * error or warning, in both builds and after a reload.
     */
    async function expectTexts(
        doenetML: string,
        expected: Record<string, string>,
    ) {
        const names = Object.keys(expected);
        for (const asLists of [true, false]) {
            const first = await read(doenetML, names, { asLists });
            expect(first.texts, `asLists ${asLists}`).eqls(expected);
            expect(first.codes, `asLists ${asLists}`).eqls([]);
            const reloaded = await read(doenetML, names, {
                asLists,
                initialState: first.state,
            });
            expect(reloaded.texts, `asLists ${asLists}, reloaded`).eqls(
                expected,
            );
        }
    }

    it("<sort>: letters, numbers beside a letter, tuples and words", async () => {
        await expectTexts(
            `
<p name="p1"><sort>b a c</sort></p>
<p name="p2"><sort>10 9 x</sort></p>
<p name="p3"><sort>(3,4) (1,2)</sort></p>
<p name="p4"><sort>banana apple</sort></p>
<p name="p5"><sort type="text">banana apple</sort></p>
<p name="p6"><sort type="text">10 9 x</sort></p>
<p name="p7"><sort>3 1 2</sort></p>
<p name="p8"><sort>1/3 1/4</sort></p>
`,
            {
                p1: "a, b, c",
                // maths with no numerical value after, by their text
                p2: "9, 10, x",
                p3: "(1, 2), (3, 4)",
                // words need `type="text"`, as in a `<list>`
                p4: "a p p l e, b a n a n a",
                p5: "apple, banana",
                p6: "10, 9, x",
                p7: "1, 2, 3",
                // kept as written, not turned into decimals
                p8: "1/4, 1/3",
            },
        );
    });

    it("an index into a sort of tuples is a math, in a list", async () => {
        const doenetML = `
<sort name="so">(1,2) (3,4)</sort>
<p name="p"><list name="l">$so[1] $so[2]</list></p>
<shuffle name="sh">(5,6) (7,8)</shuffle>
<p name="p2"><list name="l2">$sh[1] $sh[2]</list></p>
`;
        for (const asLists of [true, false]) {
            const first = await read(doenetML, ["p", "p2"], { asLists });
            // no `doenet-i0065`, no `doenet-w0213`
            expect(first.codes).eqls([]);
            expect(first.texts.p).eq("(1, 2), (3, 4)");
            expect(await first.componentTypeOf("l")).eq("mathList");
            expect(await first.componentTypeOf("l2")).eq("mathList");
            expect(first.texts.p2.split(", (").length).eq(2);

            const reloaded = await read(doenetML, ["p", "p2"], {
                asLists,
                initialState: first.state,
            });
            expect(reloaded.codes).eqls([]);
            expect(reloaded.texts).eqls(first.texts);
            expect(await reloaded.componentTypeOf("l")).eq("mathList");
        }
    });

    it("<shuffle>: tuples and letters are maths", async () => {
        const doenetML = `
<p name="p1"><shuffle name="sh1">(1,2) (3,4)</shuffle></p>
<p name="p2"><shuffle name="sh2">10 9 x</shuffle></p>
<p name="p3"><shuffle name="sh3" type="text">banana apple</shuffle></p>
`;
        for (const asLists of [true, false]) {
            const first = await read(doenetML, ["p1", "p2", "p3"], {
                asLists,
            });
            expect(first.codes).eqls([]);
            expect(first.texts.p1.split(", (").sort()).eqls([
                "(1, 2)",
                "3, 4)",
            ]);
            expect(first.texts.p2.split(", ").sort()).eqls(["10", "9", "x"]);
            expect(first.texts.p3.split(", ").sort()).eqls(["apple", "banana"]);
            const reloaded = await read(doenetML, ["p1", "p2", "p3"], {
                asLists,
                initialState: first.state,
            });
            expect(reloaded.texts).eqls(first.texts);
        }

        // the items are maths: a `<text>` beside them is another type
        const { codes } = await read(
            `<shuffle name="sh">a b</shuffle><list>$sh <text>c</text></list>`,
            [],
        );
        expect(codes).eqls(["doenet-e0076"]);
    });

    it("<sortIndices>: the order <sort> puts maths in", async () => {
        await expectTexts(
            `
<p name="p1"><sortIndices>10 9 x</sortIndices></p>
<p name="p2"><sortIndices>(3,4) (1,2)</sortIndices></p>
<p name="p3"><sortIndices>b a c</sortIndices></p>
<p name="p4"><sortIndices type="text">10 9 x</sortIndices></p>
`,
            {
                p1: "2, 1, 3",
                p2: "2, 1",
                p3: "2, 1, 3",
                p4: "1, 2, 3",
            },
        );
    });

    it("<tally>: categories in the order <sort> gives, counted by value", async () => {
        await expectTexts(
            `
<tally name="t1">10 9 x 9</tally>
<p name="p1">$t1.categories: $t1</p>
<tally name="t2">2x 2*x 2x</tally>
<p name="p2">$t2.categories: $t2</p>
<tally name="t3" type="text">apple fig apple</tally>
<p name="p3">$t3.categories: $t3</p>
<tally name="t4">(1,2) (1,2) (3,4)</tally>
<p name="p4">$t4.categories: $t4</p>
`,
            {
                p1: "9, 10, x: 2, 1, 1",
                p2: "2 x: 3",
                p3: "apple, fig: 2, 1",
                p4: "(1, 2), (3, 4): 2, 1",
            },
        );
    });

    it("<indexOf>: the target is a math, as the items are", async () => {
        await expectTexts(
            `
<p name="p1"><indexOf target="b">a b c</indexOf></p>
<p name="p2"><indexOf target="(1,2)">(3,4) (1,2)</indexOf></p>
<p name="p3"><indexOf target="1/2">0.5 1</indexOf></p>
<p name="p4"><indexOf type="text" target="b">a b c</indexOf></p>
<p name="p5"><indexOf type="text" target="apple">banana apple</indexOf></p>
`,
            { p1: "2", p2: "2", p3: "1", p4: "2", p5: "2" },
        );
    });

    it("<argMin> and <argMax>: in the order <sort> gives", async () => {
        await expectTexts(
            `
<p name="p1"><argMin>10 9 x</argMin></p>
<p name="p2"><argMax>10 9 x</argMax></p>
<p name="p3"><argMin>b a c</argMin></p>
<p name="p4"><argMin type="text">10 9 x</argMin></p>
`,
            { p1: "2", p2: "3", p3: "2", p4: "1" },
        );
    });

    it("<searchSorted>: maths sorted as <sort> sorts them", async () => {
        await expectTexts(
            `
<p name="p1"><searchSorted target="9.5">9 10 x</searchSorted></p>
<p name="p2"><searchSorted target="b">a b c</searchSorted></p>
<p name="p3"><searchSorted target="y">9 10 x z</searchSorted></p>
`,
            { p1: "2", p2: "2", p3: "4" },
        );
    });

    it("`i` has no real value: placed after the numbers, by its text", async () => {
        // `i` evaluates to a complex object, which `Number.isNaN` lets
        // through: a list holding it compared as all numbers, and every
        // comparison with it was NaN, so it stayed where it was written.
        await expectTexts(
            `
<p name="p1"><sort>3 i 2 1</sort></p>
<p name="p2"><sortIndices>3 i 2 1</sortIndices></p>
<p name="p3"><argMax>1 i 3</argMax></p>
<p name="p4"><indexOf target="i">1 i 3</indexOf></p>
<p name="p5"><searchSorted target="2">1 3 i</searchSorted></p>
`,
            { p1: "1, 2, 3, i", p2: "4, 3, 1, 2", p3: "2", p4: "2", p5: "2" },
        );
    });

    it("equality is pair by pair, as the order is", async () => {
        // Two values with a numerical value are equal by it, one with and one
        // without differ, two without are compared by their text: another
        // item in the list does not change how two compare.
        await expectTexts(
            `
<p name="p1"><indexOf target="0.5">1/2 x</indexOf></p>
<p name="p2"><indexOf target="0.5">1/2 3</indexOf></p>
<p name="p3"><indexOf target="4/2">1 2 x</indexOf></p>
<p name="p4"><searchSorted target="4/2">1 2 x</searchSorted></p>
<p name="p5"><tally>1/2 0.5 x</tally></p>
<p name="p6"><tally categories="x 1">x 1 x</tally></p>
<p name="p7"><tally categories="0.5 x">1/2 x x</tally></p>
<p name="p8"><tally type="text" categories="1 x">1 x 1.0</tally></p>
<p name="p9"><indexOf target="x">1/2 x</indexOf></p>
`,
            {
                p1: "1",
                p2: "1",
                p3: "2",
                p4: "2",
                p5: "2, 1",
                p6: "2, 1",
                p7: "1, 2",
                // as text, `1.0` is not `1`
                p8: "1, 1",
                p9: "2",
            },
        );
    });

    it("<tally>: a category written as text counts the math it reads as", async () => {
        // The math `x+1` shows as `x + 1`, so comparing the category's own
        // text would match nothing. With `type="text"` written, the category
        // is only the text it was written as.
        await expectTexts(
            `
<p name="p1"><tally categories="x+1 2x">x+1 2x 2x</tally></p>
<p name="p2"><tally categories="apple fig">apple fig apple</tally></p>
<p name="p3"><tally categories="(1,2)">(1,2) (3,4) (1,2)</tally></p>
<p name="p4"><tally categories="x+1"><math>x+1</math></tally></p>
<p name="p5"><tally type="text" categories="x+1"><math>x+1</math></tally></p>
<p name="p6"><tally categories="x+1"><text>x+1</text></tally></p>
<p name="p7"><tally categories="(1,2] [1,2)">(1,2] [1,2) (1,2]</tally></p>
<p name="p8"><tally categories="1.00000000000000001x">1.00000000000000001x</tally></p>
<p name="p9"><tally categories="x²">x²</tally></p>
`,
            {
                p1: "1, 2",
                p2: "2, 1",
                p3: "2",
                p4: "1",
                p5: "0",
                p6: "1",
                // read as the pieces are, by the parse `<math>` uses: the
                // intervals, and a decimal kept exactly
                p7: "2, 1",
                p8: "1",
                // text that does not parse is a blank, as the piece is, and
                // a blank equals nothing (VALUES-1.2)
                p9: "0",
            },
        );
    });

    it("<tally>: a <math> given as a category is not read again from its text", async () => {
        // `$c` reaches the categories as its text, `xy`; read again as a
        // math that would be `x y`, losing `splitSymbols="false"`. Text
        // written as a category is read as a math (`xy` is `x y`).
        await expectTexts(
            `
<math name="c" splitSymbols="false">xy</math>
<p name="p1"><tally categories="$c"><math splitSymbols="false">xy</math><math>xy</math></tally></p>
<p name="p2"><tally categories="$c">xy</tally></p>
<p name="p3"><tally categories="xy $c"><math splitSymbols="false">xy</math><math>xy</math></tally></p>
`,
            { p1: "1", p2: "0", p3: "1, 1" },
        );
    });

    it("<tally>: two categories written as the same math are repeated", async () => {
        // `2x` and `2*x` are one math, so both count the same values, as
        // they do under `type="math"`; with `type="text"` they are two texts.
        for (const [type, text, codes] of [
            ["", "2, 2", ["doenet-w0142"]],
            [` type="math"`, "2, 2", ["doenet-w0142"]],
            [` type="text"`, "1, 1", []],
        ] as const) {
            const { texts, codes: found } = await read(
                `<p name="p"><tally${type} categories="2x 2*x">2x 2*x</tally></p>`,
                ["p"],
            );
            expect(texts.p, type).eq(text);
            expect(found, type).eqls(codes);
        }
    });

    it("a blank equals nothing, another blank and itself included (VALUES-1.2)", async () => {
        // A math holding a blank (`＿`, text that does not parse such as
        // `x²`, a blank among other terms) is never equal to anything, as
        // `<math>` compares without `matchBlanks`. It is in no category, and
        // is placed after every other value, blanks in written order.
        await expectTexts(
            `
<math name="e"/>
<mathInput name="mi"/>
<p name="i1"><indexOf target="x²">x² y</indexOf></p>
<p name="i2"><indexOf target="＿">＿ y</indexOf></p>
<p name="i3"><indexOf target="$e">$e y</indexOf></p>
<p name="i4"><indexOf target="$mi">$mi y</indexOf></p>
<p name="i5"><indexOf target="y x²">x² y</indexOf></p>
<tally name="t1">x² x² x</tally>
<p name="t1p">$t1</p>
<p name="t1c">$t1.categories</p>
<p name="t2"><tally>＿ a+＿ a+＿</tally></p>
<p name="c1"><tally categories="＿">x² ＿ $e</tally></p>
<p name="c2"><tally categories="$e">x² ＿ $e</tally></p>
<p name="c3"><tally categories="x ＿">x ＿ x²</tally></p>
<p name="c4"><tally categories="＿ ＿">＿</tally></p>
<p name="c5"><tally categories="$e $e">＿</tally></p>
<p name="c6"><tally type="math" categories="＿ x²">＿</tally></p>
<p name="s1"><searchSorted target="x²">1 x² x²</searchSorted></p>
<p name="s2"><searchSorted target="x²" side="right">1 x² x²</searchSorted></p>
<p name="s3"><searchSorted target="1" side="right">1 1 x²</searchSorted></p>
<p name="s4"><searchSorted target="＿" side="right" allowUnsorted>x² 1 ＿</searchSorted></p>
<p name="o1"><sort>x² 1 ＿ a</sort></p>
<p name="o2"><sortIndices>x² 1 ＿ a</sortIndices></p>
<p name="o3"><sort>a+＿ b</sort></p>
<p name="o4"><sortIndices>＿ a+＿ x² b</sortIndices></p>
`,
            {
                i1: "0",
                i2: "0",
                i3: "0",
                i4: "0",
                i5: "2, 0",
                // no category for a blank, as none for a `NaN`
                t1p: "1",
                t1c: "x",
                t2: "",
                c1: "0",
                c2: "0",
                c3: "1, 0",
                // two blanks are not one category twice: no warning
                c4: "0, 0",
                c5: "0, 0",
                c6: "0, 0",
                // a blank target goes after every other value and before
                // the blanks, whichever the side
                s1: "2",
                s2: "2",
                s3: "3",
                s4: "2",
                o1: "1, a, ＿, ＿",
                o2: "2, 4, 1, 3",
                o3: "b, a + ＿",
                o4: "4, 1, 2, 3",
            },
        );
    });

    it("a number with no value is a blank (VALUES-1.2)", async () => {
        // A `<number>` whose value is `NaN` (content that is not a number,
        // or a missing value) is a blank in comparisons (VALUES-1.2): it equals
        // nothing, itself included, and is placed after every other value,
        // blanks in written order, as `<tally>` already counted it in no
        // category.
        await expectTexts(
            `
<math name="e"/>
<number name="n">x</number>
<number name="m">$e</number>
<p name="o1"><sort>x $n 1</sort></p>
<p name="o2"><sort>$n x 1 ＿</sort></p>
<p name="o3"><sortIndices>x $n 1</sortIndices></p>
<p name="o4"><sort>$m 2 $n 1</sort></p>
<p name="i1"><indexOf target="$n">$n y</indexOf></p>
<p name="i2"><indexOf target="$n">$n 1</indexOf></p>
<p name="i3"><indexOf target="$m">$m y</indexOf></p>
<p name="a1"><argMin>$n x 1</argMin></p>
<p name="a2"><argMax>$n x 1</argMax></p>
<p name="s1"><searchSorted target="2">1 x $n</searchSorted></p>
<p name="t1"><tally categories="$n">$n $n x</tally></p>
`,
            {
                o1: "1, x, NaN",
                o2: "1, x, NaN, ＿",
                o3: "3, 1, 2",
                o4: "1, 2, ＿, NaN",
                i1: "0",
                i2: "0",
                i3: "0",
                a1: "3",
                a2: "1",
                s1: "2",
                t1: "0",
            },
        );

        // made from a reference that names nothing now (an index past the
        // end, from a value, DIAGNOSTICS-2.7), which warns (w0104)
        const doenetML = `
<numberList name="l">7</numberList>
<number name="z">0</number>
<number name="m">$l[$z]</number>
<p name="i1"><indexOf target="$m">$m y</indexOf></p>
<p name="o1"><sort>$m 2 1</sort></p>
`;
        for (const asLists of [true, false]) {
            const first = await read(doenetML, ["i1", "o1"], { asLists });
            expect(first.texts, `asLists ${asLists}`).eqls({
                i1: "0",
                o1: "1, 2, ＿",
            });
            expect(first.codes).eqls(["doenet-w0104"]);
            const reloaded = await read(doenetML, ["i1", "o1"], {
                asLists,
                initialState: first.state,
            });
            expect(reloaded.texts).eqls(first.texts);
        }
    });

    it("equal values keep the order they were written in", async () => {
        await expectTexts(
            `
<p name="p1"><sortIndices>2 4/2 x 2</sortIndices></p>
<p name="p2"><sort>2 4/2 x 2</sort></p>
<p name="p3"><argMin>4/2 2 x</argMin></p>
<p name="p4"><argMax>x 4/2 2</argMax></p>
`,
            { p1: "1, 2, 4, 3", p2: "2, 4/2, 2, x", p3: "1", p4: "1" },
        );
    });

    it(
        "<tally>: categories keep the values' type, after a reload too",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
<tally name="t1">1 10 2 1</tally>
<p name="p1">$t1.categories</p>
<p name="q1"><sort>$t1.categories</sort></p>
<tally name="t2"><math>1/2</math><math>x</math></tally>
<p name="p2">$t2.categories</p>
<tally name="t3"><number>1</number><math>x</math></tally>
<p name="p3">$t3.categories</p>
<tally name="t4"><number>2</number><number>1</number></tally>
<p name="p4">$t4.categories</p>
<tally name="t5" type="text">b a</tally>
<p name="p5">$t5.categories</p>
`;
            const expected = {
                p1: ["1, 2, 10", "mathList"],
                p2: ["1/2, x", "mathList"],
                p3: ["1, x", "mathList"],
                p4: ["1, 2", "numberList"],
                p5: ["a, b", "textList"],
            };
            for (const asLists of [true, false]) {
                let initialState: string | undefined = undefined;
                for (const pass of ["first", "reloaded"]) {
                    setListFormsEnabled(asLists);
                    try {
                        const { core, resolvePathToNodeIdx, scoreState } =
                            await createTestCore({ doenetML, initialState });
                        const stateVariables =
                            await core.returnAllStateVariables(false, true);
                        for (const [name, [text, type]] of Object.entries(
                            expected,
                        )) {
                            const p =
                                stateVariables[
                                    await resolvePathToNodeIdx(name)
                                ];
                            const label = `${name}, asLists ${asLists}, ${pass}`;
                            expect(p.stateValues.text, label).eq(text);
                            const child = p.activeChildren[0];
                            expect(
                                stateVariables[child.componentIdx]
                                    .componentType,
                                label,
                            ).eq(type);
                        }
                        expect(
                            stateVariables[await resolvePathToNodeIdx("q1")]
                                .stateValues.text,
                        ).eq("1, 2, 10");
                        await core.saveImmediately();
                        initialState = scoreState.state;
                    } finally {
                        setListFormsEnabled(true);
                    }
                }
            }
        },
    );
});
