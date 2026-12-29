import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import {
    movePoint,
    movePolygon,
    updateBooleanInputValue,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * `<numberList>`, `<mathList>`, `<textList>`, `<booleanList>` and
 * `<intervalList>` as list components (Doenet/DoenetML#2160): one component
 * that holds its values, which a parent reads, and the viewer draws, as one
 * child per value.
 */
describe("Value lists as list components @group4", async () => {
    async function textsOf(
        core: any,
        resolvePathToNodeIdx: any,
        names: string[],
    ) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        const texts: Record<string, string> = {};
        for (const name of names) {
            texts[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.text;
        }
        return texts;
    }

    it("each kind of parent reads the values as children", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <numberList name="nl">1 2.5 3</numberList>
    <mathList name="ml">x y+1 (a,b)</mathList>
    <textList name="tl">a b c</textList>
    <booleanList name="bl">true false true</booleanList>
    <intervalList name="il">(1,2) [3,4]</intervalList>
    <p name="pnl">$nl</p>
    <p name="pml">$ml</p>
    <p name="ptl">$tl</p>
    <p name="pbl">$bl</p>
    <p name="pil">$il</p>
    <math name="mathNl">($nl)</math>
    <math name="mathMl">$ml + 1</math>
    <text name="textTl">$tl</text>
    <p name="sumNl"><sum>$nl</sum></p>
    <p name="countTl"><count>$tl</count></p>
    <numberList name="nl2">$nl 4</numberList>
    <mathList name="ml2">$ml z</mathList>
    <textList name="tl2">$tl d</textList>
    <booleanList name="bl2">$bl false</booleanList>
    <p name="pnl2">$nl2</p>
    <p name="pml2">$ml2</p>
    <p name="ptl2">$tl2</p>
    <p name="pbl2">$bl2</p>
    <p name="index">$nl[2] $ml[3] $tl[1] $bl[2] $il[2]</p>
    <p name="indexBy">$tl[$nl[1]]</p>
    <point name="P">($nl[1], $ml[1])</point>
    <p name="pP">$P</p>
    <p name="all"><boolean>$bl[1] and $bl[3]</boolean></p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "pnl",
                "pml",
                "ptl",
                "pbl",
                "pil",
                "mathNl",
                "mathMl",
                "textTl",
                "sumNl",
                "countTl",
                "pnl2",
                "pml2",
                "ptl2",
                "pbl2",
                "index",
                "indexBy",
                "pP",
                "all",
            ]),
        ).eqls({
            pnl: "1, 2.5, 3",
            pml: "x, y + 1, (a, b)",
            ptl: "a, b, c",
            pbl: "true, false, true",
            pil: "(1, 2), [3, 4]",
            // in brackets, a list is its items (LISTS-2.9); outside them a type
            // mismatch (LISTS-1.7)
            mathNl: "(1, 2.5, 3)",
            mathMl: "＿ + 1",
            textTl: "a, b, c",
            sumNl: "6.5",
            countTl: "3",
            pnl2: "1, 2.5, 3, 4",
            pml2: "x, y + 1, (a, b), z",
            ptl2: "a, b, c, d",
            pbl2: "true, false, true, false",
            index: "2.5 (a, b) a false [3, 4]",
            indexBy: "a",
            pP: "(1, x)",
            all: "true",
        });
    });

    // A list of one is still many things (LISTS-1.3): a single value in a text,
    // a boolean, an attribute and an index, and in a math outside brackets a
    // type mismatch, a blank (LISTS-1.7, PR F decisions of #2509).
    it(
        "a list of one is a single value, but not in a math",
        { tags: principle("LISTS-1.3") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <numberList name="one">7</numberList>
    <mathList name="oneM">x</mathList>
    <textList name="oneT">hello</textList>
    <booleanList name="oneB">true</booleanList>
    <math name="m">2 $one</math>
    <number name="n">$one + 1</number>
    <math name="m2">$oneM^2</math>
    <text name="t">$oneT there</text>
    <boolean name="b">$oneB</boolean>
    <math name="dd" displayDigits="$one">1.23456789</math>
    <p name="index">$nl[$one]</p>
    <numberList name="nl">1 2 3 4 5 6 7 8</numberList>
    `,
            });

            expect(
                await textsOf(core, resolvePathToNodeIdx, [
                    "m",
                    "n",
                    "m2",
                    "t",
                    "b",
                    "dd",
                    "index",
                ]),
            ).eqls({
                m: "2 ＿",
                n: "NaN",
                m2: "＿²",
                t: "hello there",
                b: "true",
                dd: "1.234568",
                index: "7",
            });
        },
    );

    it("an empty list is nothing", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <numberList name="empty" />
    <mathList name="emptyM" />
    <textList name="emptyT" />
    <p name="p">a $empty b</p>
    <math name="m">$empty</math>
    <math name="m2">$emptyM + 1</math>
    <p name="sum"><sum>$empty</sum></p>
    <p name="sum2"><sum>$empty 2</sum></p>
    <text name="t">$emptyT</text>
    <p name="count"><count>$empty</count></p>
    <numberList name="nl">$empty 1</numberList>
    <p name="pnl">$nl</p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "p",
                "m",
                "m2",
                "sum",
                "sum2",
                "t",
                "count",
                "pnl",
            ]),
        ).eqls({
            p: "a  b",
            m: "＿",
            m2: "＿ + 1",
            sum: "＿",
            sum2: "2",
            t: "",
            count: "＿",
            pnl: "1",
        });
    });

    it("a list mixing text, authored children and references", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="a">q</math>
    <number name="n">5</number>
    <text name="t">hi</text>
    <boolean name="bo">false</boolean>
    <mathList name="ml">x <math>y</math> $a $n z</mathList>
    <numberList name="nl">1 <number>2</number> $n <math>3+1</math> 6</numberList>
    <textList name="tl">a <text>b</text> $t c</textList>
    <booleanList name="bl">true <boolean>false</boolean> $bo</booleanList>
    <p name="pml">$ml</p>
    <p name="pnl">$nl</p>
    <p name="ptl">$tl</p>
    <p name="pbl">$bl</p>
    <p name="index">$ml[2] $ml[3] $nl[3] $tl[3] $bl[3]</p>
    <mathInput name="ma" bindValueTo="$a" />
    <mathInput name="mn" bindValueTo="$n" />
    `,
        });

        async function check(expected: Record<string, string>) {
            expect(
                await textsOf(core, resolvePathToNodeIdx, [
                    "pml",
                    "pnl",
                    "ptl",
                    "pbl",
                    "index",
                ]),
            ).eqls(expected);
        }

        await check({
            pml: "x, y, q, 5, z",
            pnl: "1, 2, 5, 4, 6",
            ptl: "a, b, hi, c",
            pbl: "true, false, false",
            index: "y q 5 hi false",
        });

        await updateMathInputValue({
            latex: "r",
            componentIdx: await resolvePathToNodeIdx("ma"),
            core,
        });
        await updateMathInputValue({
            latex: "9",
            componentIdx: await resolvePathToNodeIdx("mn"),
            core,
        });
        await check({
            pml: "x, y, r, 9, z",
            pnl: "1, 2, 9, 4, 6",
            ptl: "a, b, hi, c",
            pbl: "true, false, false",
            index: "y r 9 hi false",
        });
    });

    // A math is one value, so a math whose value is a list is one entry,
    // alone or among other children (option D); a nested list contributes
    // its entries.
    it(
        "a nested list contributes its entries, and a list-valued math is one entry, alone or not",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathList name="outer">a <mathList>b c</mathList> d</mathList>
    <numberList name="outerN">1 <numberList>2 3</numberList> 4</numberList>
    <!-- a math whose value is a list is computed (a written one is doenet-e0098) -->
    <convertSetToList name="lm">{1, 2, 3}</convertSetToList>
    <mathList name="alone">$lm</mathList>
    <mathList name="with">$lm 4</mathList>
    <numberList name="aloneN">$lm</numberList>
    <p name="pouter">$outer</p>
    <p name="pouterN">$outerN</p>
    <p name="palone">$alone</p>
    <p name="pwith">$with</p>
    <p name="index">$outer[3] $outerN[3] $alone[1] $with[2]</p>
    <p name="counts"><count>$outer</count> <count>$alone</count> <count>$with</count> <count>$aloneN</count></p>
    <mathInput name="mi2" bindValueTo="$outer[2]" />
    `,
            });

            async function check(expected: Record<string, string>) {
                expect(
                    await textsOf(core, resolvePathToNodeIdx, [
                        "pouter",
                        "pouterN",
                        "palone",
                        "pwith",
                        "index",
                        "counts",
                    ]),
                ).eqls(expected);
            }

            await check({
                pouter: "a, b, c, d",
                pouterN: "1, 2, 3, 4",
                palone: "1, 2, 3",
                pwith: "1, 2, 3, 4",
                index: "c 3 1, 2, 3 4",
                counts: "4 1 2 1",
            });
            // a list is not a number
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("aloneN")].stateValues
                    .numbers,
            ).eqls([NaN]);

            await updateMathInputValue({
                latex: "e",
                componentIdx: await resolvePathToNodeIdx("mi2"),
                core,
            });
            await check({
                pouter: "a, e, c, d",
                pouterN: "1, 2, 3, 4",
                palone: "1, 2, 3",
                pwith: "1, 2, 3, 4",
                index: "c 3 1, 2, 3 4",
                counts: "4 1 2 1",
            });
        },
    );

    it("a value written through an entry, before and after a reload", async () => {
        const doenetML = `
    <math name="a">q</math>
    <numberList name="nl">1 2 3</numberList>
    <mathList name="ml">x <math>y</math> $a</mathList>
    <textList name="tl">a b c</textList>
    <booleanList name="bl">true false</booleanList>
    <p name="pnl">$nl</p>
    <p name="pml">$ml</p>
    <p name="ptl">$tl</p>
    <p name="pbl">$bl</p>
    <p name="pa">$a</p>
    <mathInput name="mn" bindValueTo="$nl[2]" />
    <mathInput name="mm1" bindValueTo="$ml[1]" />
    <mathInput name="mm2" bindValueTo="$ml[2]" />
    <mathInput name="mm3" bindValueTo="$ml[3]" />
    <textInput name="ti" bindValueTo="$tl[3]" />
    <booleanInput name="bi" bindValueTo="$bl[2]" />
    `;
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML },
        );

        const names = ["pnl", "pml", "ptl", "pbl", "pa"];
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls({
            pnl: "1, 2, 3",
            pml: "x, y, q",
            ptl: "a, b, c",
            pbl: "true, false",
            pa: "q",
        });

        await updateMathInputValue({
            latex: "9",
            componentIdx: await resolvePathToNodeIdx("mn"),
            core,
        });
        await updateMathInputValue({
            latex: "u",
            componentIdx: await resolvePathToNodeIdx("mm1"),
            core,
        });
        await updateMathInputValue({
            latex: "v",
            componentIdx: await resolvePathToNodeIdx("mm2"),
            core,
        });
        await updateMathInputValue({
            latex: "w",
            componentIdx: await resolvePathToNodeIdx("mm3"),
            core,
        });
        await updateTextInputValue({
            text: "zz",
            componentIdx: await resolvePathToNodeIdx("ti"),
            core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("bi"),
            core,
        });

        const written = {
            pnl: "1, 9, 3",
            pml: "u, v, w",
            ptl: "a, b, zz",
            pbl: "true, true",
            pa: "w",
        };
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls(written);

        await core.core!.saveImmediately();
        const reloaded = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        });
        expect(
            await textsOf(reloaded.core, reloaded.resolvePathToNodeIdx, names),
        ).eqls(written);
    });

    it("lists as attributes keep reading the values", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <numberList name="nl">3 4</numberList>
    <point name="P" xs="1 2" />
    <point name="Q" xs="$nl" />
    <polygon name="pg" vertices="(0,0) (1,0) (0,1)" />
    <p name="pP">$P</p>
    <p name="pQ">$Q</p>
    <p name="pv">$pg.vertices</p>
    <function name="f" domain="(0,1)">x^2</function>
    <p name="pd">$f.domain</p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, ["pP", "pQ", "pv", "pd"]),
        ).eqls({
            pP: "(1, 2)",
            pQ: "(3, 4)",
            pv: "(0, 0), (1, 0), (0, 1)",
            pd: "(0, 1)",
        });
    });

    it("display settings of the list and of an authored child", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathList name="ml" displayDigits="5">3.14159265 2.718281828 <math>1.41421356</math></mathList>
    <numberList name="nl" displayDecimals="1">3.14159265 2.718281828 <number>1.41421356</number></numberList>
    <p name="pml">$ml</p>
    <p name="pnl">$nl</p>
    <p name="index">$ml[1] $nl[3]</p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, ["pml", "pnl", "index"]),
        ).eqls({
            pml: "3.1416, 2.7183, 1.4142",
            pnl: "3.1, 2.7, 1.4",
            index: "3.1416 1.4",
        });
    });

    it("an authored child shows the display settings it sets, and the list's fill in the rest", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="a" displayDigits="5">1.41421356</math>
    <mathList name="ml" displayDigits="2">3.14159265 <math displayDigits="6">2.718281828</math> <math padZeros>1</math></mathList>
    <mathList name="refs" displayDigits="2">$a</mathList>
    <mathList name="refsNoSetting">$a</mathList>
    <p name="pml">$ml</p>
    <p name="prefs">$refs</p>
    <p name="prefsNoSetting">$refsNoSetting</p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "pml",
                "prefs",
                "prefsNoSetting",
            ]),
        ).eqls({
            // the second child's own digits; the third's padding with the
            // list's digits
            pml: "3.1, 2.71828, 1.0",
            // the list's setting wins over what a reference reads
            prefs: "1.4",
            prefsNoSetting: "1.4142",
        });
    });

    it(
        "the entries are drawn by the renderers of their types, with no component for a piece of text",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="pn"><numberList name="nl">1 <number displayDigits="1">2.6</number></numberList></p>
    <p name="pb"><booleanList name="bl">true false</booleanList></p>
    <p name="pt"><textList name="tl">a b</textList></p>
    `,
            });

            const rendererState = (core as any).core.rendererInstructionBuilder
                .rendererState;
            async function drawn(name: string) {
                return rendererState[
                    await resolvePathToNodeIdx(name)
                ].childrenInstructions
                    .filter((child: any) => typeof child === "object" && child)
                    .map((child: any) => [
                        child.componentType,
                        child.rendererType,
                        child.id,
                        rendererState[child.componentIdx].stateValues.text,
                    ]);
            }

            expect(await drawn("pn")).eqls([
                ["number", "number", "nl:1", "1"],
                ["number", "number", "nl:2", "3"],
            ]);
            expect(await drawn("pb")).eqls([
                ["boolean", "boolean", "bl:1", "true"],
                ["boolean", "boolean", "bl:2", "false"],
            ]);
            expect(await drawn("pt")).eqls([
                ["text", "text", "tl:1", "a"],
                ["text", "text", "tl:2", "b"],
            ]);

            // the text pieces make no component; the authored child is one
            const types = Object.values(
                await core.returnAllStateVariables(false, true),
            ).map((c: any) => c.componentType);
            expect(types.filter((t) => t === "number")).toHaveLength(1);
            expect(types.filter((t) => t === "text")).toHaveLength(0);
            expect(types.filter((t) => t === "boolean")).toHaveLength(0);
        },
    );

    it(
        "a reference to an array of values is one list, which takes writes",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <point name="P" displayDigits="2">(1.23456, 2.34567)</point>
    <math name="m" functionSymbols="f g h" />
    <p name="pxs">$P.xs</p>
    <p name="ptext">$m.functionSymbols</p>
    <mathList name="l" extend="$P.xs" />
    <p name="pl">$l</p>
    <mathInput name="mi" bindValueTo="$l[2]" />
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const childTypes = async (name: string) =>
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].activeChildren.map((child: any) => child.componentType);
            expect(await childTypes("pxs")).eqls(["mathList"]);
            expect(await childTypes("ptext")).eqls(["textList"]);

            expect(
                await textsOf(core, resolvePathToNodeIdx, [
                    "pxs",
                    "ptext",
                    "pl",
                ]),
                // (an array of texts of a math, where it was `$c.text` of a
                // `<cumulativeSum>`, which names nothing since LISTS-2.3: a list's text is
                // not a property of its own)
            ).eqls({ pxs: "1.2, 2.3", ptext: "f, g, h", pl: "1.2, 2.3" });

            await updateMathInputValue({
                latex: "7",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(
                await textsOf(core, resolvePathToNodeIdx, ["pxs", "pl"]),
            ).eqls({
                pxs: "1.2, 7",
                pl: "1.2, 7",
            });
        },
    );

    it(
        "a copy of a list is its DoenetML pasted, whose references stay live",
        { tags: principle("COPIES-1.1", "COPIES-1.4") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="mi" prefill="x" />
    <mathList name="l">$mi <math displayDigits="5" name="h">3.14159265</math></mathList>
    <mathList name="c" copy="$l" />
    <numberList name="nl">1 <number name="n">$mi+1</number></numberList>
    <numberList name="nc" copy="$nl" />
    <textList name="tl">a <text name="t">$mi</text></textList>
    <textList name="tc" copy="$tl" />
    <p name="pl">$l</p>
    <p name="pc">$c</p>
    <p name="pch">$c.h</p>
    <p name="pnc">$nc $nc.n</p>
    <p name="ptc">$tc $tc.t</p>
    `,
            });

            expect(
                await textsOf(core, resolvePathToNodeIdx, [
                    "pl",
                    "pc",
                    "pch",
                    "pnc",
                    "ptc",
                ]),
            ).eqls({
                pl: "x, 3.1416",
                pc: "x, 3.1416",
                pch: "3.1416",
                pnc: "1, NaN NaN",
                ptc: "a, x x",
            });
            // the copy has the named children of the list
            expect(await resolvePathToNodeIdx("c.h")).not.eq(-1);

            // a reference in the list stays live in the copy (COPIES-1.4)
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(
                await textsOf(core, resolvePathToNodeIdx, [
                    "pl",
                    "pc",
                    "pnc",
                    "ptc",
                ]),
            ).eqls({
                pl: "2, 3.1416",
                pc: "2, 3.1416",
                pnc: "1, 3 3",
                ptc: "a, 2 2",
            });
        },
    );

    it("a copy or extend of a list has the name written on it, and none of the list it copies", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathList name="l"><math name="h">x</math> 2</mathList>
    <mathList name="c1" copy="$l" />
    <mathList name="c2" copy="$c1" />
    <mathList name="e" extend="$l" />
    <mathList name="ce" copy="$e" />
    <repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat>
    <mathList name="er" extend="$r" />
    <mathList name="cer" copy="$er" />
    <pointList name="pl"><point name="A">(1,2)</point></pointList>
    <pointList name="pc" copy="$pl" />
    <p name="p">$c1.h | $ce.h | $pc.A | $c2 | $cer</p>
    `,
        });

        // the children the list names are reached through the copy
        expect(await textsOf(core, resolvePathToNodeIdx, ["p"])).eqls({
            p: "x | x | (1, 2) | x, 2 | 1, 2",
        });
        // but the name of the list it copies or extends is not in it
        for (const path of [
            "c1.l",
            "c2.c1",
            "c2.l",
            "e.l",
            "ce.e",
            "ce.l",
            "cer.er",
            "cer.r",
            "pc.pl",
        ]) {
            expect(await resolvePathToNodeIdx(path), path).eq(-1);
        }
    });

    it("a reference in a list by the list's own name refers to the copy in a copy, as in a copy of a <p>", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathList name="l"><math name="h">1</math><math>$l.h+1</math></mathList>
    <mathList name="c" copy="$l" />
    <p name="P"><math name="h">1</math> <math>$P.h+1</math></p>
    <p name="Q" copy="$P" />
    <mathInput name="mc" bindValueTo="$c.h" />
    <mathInput name="mq" bindValueTo="$Q.h" />
    <mathInput name="ml" bindValueTo="$l.h" />
    <mathInput name="mp" bindValueTo="$P.h" />
    <p name="pc">$c</p>
    `,
        });

        // `$l.h` in the copy is the copy's own `h`, not `l`'s, as `$P.h` in
        // a copy of `P` is the copy's: its referent is inside what is copied
        for (const [input, latex] of [
            ["mc", "7"],
            ["mq", "7"],
        ]) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(input),
                core,
            });
        }
        expect(await textsOf(core, resolvePathToNodeIdx, ["pc", "Q"])).eqls({
            pc: "7, 7 + 1",
            Q: "7 7 + 1",
        });
        for (const [input, latex] of [
            ["ml", "3"],
            ["mp", "3"],
        ]) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(input),
                core,
            });
        }
        expect(await textsOf(core, resolvePathToNodeIdx, ["pc", "Q"])).eqls({
            pc: "7, 7 + 1",
            Q: "7 7 + 1",
        });
    });

    it("the children of a copy of a copy of a list are reached through its name, before or after the copy", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="mi" prefill="x" />
    <p name="before">$c1.h $c2.h $c3.h $cce.h $pcc.A</p>
    <mathList name="l"><math name="h">$mi</math> 2</mathList>
    <mathList name="c1" copy="$l" />
    <mathList name="c2" copy="$c1" />
    <mathList name="c3" copy="$c2" />
    <mathList name="e" extend="$l" />
    <mathList name="ce" copy="$e" />
    <mathList name="cce" copy="$ce" />
    <pointList name="pl"><point name="A">(1,2)</point></pointList>
    <pointList name="pc" copy="$pl" />
    <pointList name="pcc" copy="$pc" />
    <p name="after">$c1.h $c2.h $c3.h $cce.h $pcc.A</p>
    <repeatForSequence name="r" length="2"><mathList name="d" copy="$c1" /><math name="m">$d.h</math></repeatForSequence>
    <p name="inRepeat">$r[1].m $r[2].m</p>
    `,
        });

        const expected = {
            before: "x x x x (1, 2)",
            after: "x x x x (1, 2)",
            inRepeat: "x x",
        };
        expect(
            await textsOf(core, resolvePathToNodeIdx, Object.keys(expected)),
        ).eqls(expected);
        for (const path of ["c2.c1", "c2.l", "c3.c2", "cce.ce", "pcc.pc"]) {
            expect(await resolvePathToNodeIdx(path), path).eq(-1);
        }

        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(
            await textsOf(core, resolvePathToNodeIdx, Object.keys(expected)),
        ).eqls({
            before: "y y y y (1, 2)",
            after: "y y y y (1, 2)",
            inRepeat: "y y",
        });
    });

    it("the children of a copy of a list in a repeat iteration are reached from outside the repeat, as in a copy of a <p>", async () => {
        const doenetML = `
    <mathList name="l"><math name="h">x</math> 2</mathList>
    <repeatForSequence name="r" length="2"><mathList name="d" copy="$l"/></repeatForSequence>
    <p name="pl">$r[1].d.h $r[2].d.h</p>

    <p name="P"><math name="h">x</math></p>
    <repeatForSequence name="rp" length="2"><p name="d" copy="$P"/></repeatForSequence>
    <p name="pp">$rp[1].d.h $rp[2].d.h</p>
    `;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        expect(
            besideTypedListTagDeprecations(
                getDiagnosticsByType(core).warnings,
                doenetML,
            ),
        ).eqls([]);
        expect(await textsOf(core, resolvePathToNodeIdx, ["pl", "pp"])).eqls({
            pl: "x x",
            pp: "x x",
        });
    });

    it("the children of a copy of a list in a conditionalContent case are reached through the conditionalContent once the case shows, as in a copy of a <p>", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <booleanInput name="b" />
    <mathList name="l"><math name="h">x</math> 2</mathList>
    <p name="P"><math name="h">x</math></p>
    <conditionalContent name="cc" condition="$b">
      <mathList name="d" copy="$l"/>
      <p name="e" copy="$P"/>
    </conditionalContent>
    <p name="pl">$cc.d.h</p>
    <p name="pp">$cc.e.h</p>
    `,
        });

        expect(await textsOf(core, resolvePathToNodeIdx, ["pl", "pp"])).eqls({
            pl: "＿",
            pp: "＿",
        });

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        expect(await textsOf(core, resolvePathToNodeIdx, ["pl", "pp"])).eqls({
            pl: "x",
            pp: "x",
        });

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        expect(await textsOf(core, resolvePathToNodeIdx, ["pl", "pp"])).eqls({
            pl: "＿",
            pp: "＿",
        });
    });

    for (const tag of ["mathList", "p"]) {
        it(`the children of a copy of a ${tag} in a repeat iteration made after load are reached from outside the repeat, through a reload`, async () => {
            const doenetML = `
    <mathInput name="n" prefill="2"/>
    <mathInput name="mi" prefill="x"/>
    <${tag} name="l"><math name="h">$mi</math> 2</${tag}>
    <${tag} name="c1" copy="$l"/>
    <repeatForSequence name="r" length="$n">
      <${tag} name="d" copy="$c1"/><math name="m">$d.h</math>
      <${tag} name="dd" copy="$d"/><math name="m2">$dd.h</math>
    </repeatForSequence>
    <p name="pq">$r[3].d.h $r[3].dd.h</p>
    `;
            const { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({ doenetML });

            for (const [name, latex] of [
                ["n", "0"],
                ["n", "3"],
                ["mi", "y"],
                ["n", "1"],
                ["n", "3"],
            ]) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            expect(await textsOf(core, resolvePathToNodeIdx, ["pq"])).eqls({
                pq: "y y",
            });

            await core.saveImmediately();
            const reloaded = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            });
            expect(
                await textsOf(reloaded.core, reloaded.resolvePathToNodeIdx, [
                    "pq",
                ]),
            ).eqls({ pq: "y y" });
        });
    }

    it(
        "the children of an extend of a list are reached through its name, before or after the extend, and stay linked",
        { tags: principle("REFERENCES-1.10") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="mi" prefill="x" />
    <p name="before">$e.h $e2.h $ne.n $te.t $be.b $ie.i $tue.tu $pe.A $ve.v $Pe.m.h</p>
    <mathList name="l"><math name="h">$mi</math> 2</mathList>
    <mathList name="e" extend="$l" />
    <mathList name="e2" extend="$e" />
    <numberList name="nl"><number name="n">3</number> 4</numberList>
    <numberList name="ne" extend="$nl" />
    <textList name="tl"><text name="t">a</text> b</textList>
    <textList name="te" extend="$tl" />
    <booleanList name="bl"><boolean name="b">true</boolean> false</booleanList>
    <booleanList name="be" extend="$bl" />
    <intervalList name="il"><interval name="i">(1,2)</interval> [3,4]</intervalList>
    <intervalList name="ie" extend="$il" />
    <tupleList name="tul"><math name="tu">(5,6)</math></tupleList>
    <tupleList name="tue" extend="$tul" />
    <pointList name="pl"><point name="A">(1,2)</point></pointList>
    <pointList name="pe" extend="$pl" />
    <vectorList name="vl"><vector name="v">(7,8)</vector></vectorList>
    <vectorList name="ve" extend="$vl" />
    <p name="P"><mathList name="m"><math name="h">$mi</math></mathList></p>
    <p name="Pe" extend="$P" />
    <p name="after">$e.h $e2.h $ne.n $te.t $be.b $ie.i $tue.tu $pe.A $ve.v $Pe.m.h</p>
    <p name="lists">$e | $e2 | $ne | $pe</p>
    <mathInput name="me" bindValueTo="$e2.h" />
    `,
            });

            const values = "x x 3 a true (1, 2) (5, 6) (1, 2) (7, 8) x";
            expect(
                await textsOf(core, resolvePathToNodeIdx, [
                    "before",
                    "after",
                    "lists",
                ]),
            ).eqls({
                before: values,
                after: values,
                lists: "x, 2 | x, 2 | 3, 4 | (1, 2)",
            });

            // the extend's own copy of the child, not the child of its source
            for (const [path, source] of [
                ["e.h", "l.h"],
                ["e2.h", "l.h"],
                ["pe.A", "pl.A"],
                ["Pe.m.h", "P.m.h"],
            ]) {
                const idx = await resolvePathToNodeIdx(path);
                expect(idx, path).not.eq(-1);
                expect(idx, path).not.eq(await resolvePathToNodeIdx(source));
            }
            // and the name of the list it extends is not in it (NAMES-1.4)
            for (const path of ["e.l", "e2.e", "e2.l", "pe.pl"]) {
                expect(await resolvePathToNodeIdx(path), path).eq(-1);
            }

            // the values stay shared with the source, both ways
            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(
                await textsOf(core, resolvePathToNodeIdx, ["after", "lists"]),
            ).eqls({
                after: "y y 3 a true (1, 2) (5, 6) (1, 2) (7, 8) y",
                lists: "y, 2 | y, 2 | 3, 4 | (1, 2)",
            });

            await updateMathInputValue({
                latex: "z",
                componentIdx: await resolvePathToNodeIdx("me"),
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("mi")].stateValues
                    .value.tree,
            ).eq("z");
            expect(
                await textsOf(core, resolvePathToNodeIdx, ["after", "lists"]),
            ).eqls({
                after: "z z 3 a true (1, 2) (5, 6) (1, 2) (7, 8) z",
                lists: "z, 2 | z, 2 | 3, 4 | (1, 2)",
            });
        },
    );

    it(
        "the children of an extend of a list are reached in a group extend, a repeat, with maxNumber, and as their number changes",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="mi" prefill="x" />
    <mathInput name="k" prefill="2" />
    <group name="g"><mathList name="gl"><math name="h">$mi</math> 3</mathList></group>
    <group name="g2" extend="$g" />
    <mathList name="l"><math name="h">$mi</math> 2</mathList>
    <mathList name="m" extend="$l" maxNumber="1" />
    <numberList name="nl"><number name="n">1</number><sequence from="5" length="$k" /></numberList>
    <numberList name="ne" extend="$nl" />
    <numberList name="ne2" extend="$ne" />
    <setup><numberList name="nums">1 2</numberList></setup>
    <repeat name="rp" for="$nums" valueName="v">
      <mathList name="rl"><math name="h">$v$mi</math> 5</mathList>
      <mathList name="re" extend="$rl" />
      <p name="q">$re.h</p>
    </repeat>
    <p name="p">$g2.gl.h | $g2.gl | $m.h | $m | $ne2.n | $ne2</p>
    <p name="refs">$l $l</p>
    <p name="rpRef">$rp</p>
    `,
            });

            expect(
                await textsOf(core, resolvePathToNodeIdx, [
                    "p",
                    "rp[1].q",
                    "rp[2].q",
                    "rp[2].re.h",
                ]),
            ).eqls({
                p: "x | x, 3 | x | x | 1 | 1, 5, 6",
                "rp[1].q": "1 x",
                "rp[2].q": "2 x",
                "rp[2].re.h": "2 x",
            });

            // a reference to the list, or to a repeat holding lists, has no
            // name to reach their children through, so they are made without
            // them
            const refs =
                core.core!._components[await resolvePathToNodeIdx("refs")];
            for (const child of refs.activeChildren) {
                if (typeof child === "object") {
                    expect(child.componentType).eq("mathList");
                    expect(child.definingChildren).eqls([]);
                }
            }
            const listsIn = (component: any): any[] =>
                (component.activeChildren ?? []).flatMap((child: any) =>
                    typeof child !== "object"
                        ? []
                        : child.componentType === "mathList"
                          ? [child]
                          : listsIn(child),
                );
            const rpRefLists = listsIn(
                core.core!._components[await resolvePathToNodeIdx("rpRef")],
            );
            expect(rpRefLists.length).eq(4);
            for (const list of rpRefLists) {
                expect(list.definingChildren).eqls([]);
            }

            await updateMathInputValue({
                latex: "4",
                componentIdx: await resolvePathToNodeIdx("k"),
                core,
            });
            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(
                await textsOf(core, resolvePathToNodeIdx, ["p", "rp[2].q"]),
            ).eqls({
                p: "y | y, 3 | y | y | 1 | 1, 5, 6, 7, 8",
                "rp[2].q": "2 y",
            });

            await updateMathInputValue({
                latex: "0",
                componentIdx: await resolvePathToNodeIdx("k"),
                core,
            });
            expect(await textsOf(core, resolvePathToNodeIdx, ["p"])).eqls({
                p: "y | y, 3 | y | y | 1 | 1",
            });
        },
    );

    it("the children of a list that extends another are reached through an extend of a component holding it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="mi" prefill="x" />
    <p name="before">$Pe.Q.h $Pe2.Q.h</p>
    <mathList name="m"><math name="h">$mi</math> 3</mathList>
    <p name="P"><mathList name="Q" extend="$m" /></p>
    <p name="Pe" extend="$P" />
    <p name="Pe2" extend="$Pe" />
    <p name="after">$Pe.Q.h $Pe2.Q.h</p>
    <p name="lists">$Pe.Q | $Pe2.Q</p>
    <mathInput name="me" bindValueTo="$Pe2.Q.h" />
    <p name="others">$g2.Q.h $cc2.Q.h $s.Q.h $s2.Q.h $M2.Q.h</p>
    <group name="g2" extend="$g" />
    <group name="g"><mathList name="Q" extend="$m" /></group>
    <conditionalContent name="cc"><case condition="true"><mathList name="Q" extend="$m" /></case></conditionalContent>
    <conditionalContent name="cc2" extend="$cc" />
    <select name="s"><option><mathList name="Q" extend="$m" /></option></select>
    <select name="s2" extend="$s" />
    <module name="M"><mathList name="Q" extend="$m" /></module>
    <module name="M2" extend="$M" />
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "before",
                "after",
                "lists",
                "others",
            ]),
        ).eqls({
            before: "x x",
            after: "x x",
            lists: "x, 3 | x, 3",
            others: "x x x x x",
        });
        for (const path of ["Pe.Q.h", "Pe2.Q.h", "g2.Q.h", "cc2.Q.h"]) {
            const idx = await resolvePathToNodeIdx(path);
            expect(idx, path).not.eq(-1);
            expect(idx, path).not.eq(await resolvePathToNodeIdx("P.Q.h"));
        }

        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("me"),
            core,
        });
        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "after",
                "lists",
                "others",
            ]),
        ).eqls({
            after: "y y",
            lists: "y, 3 | y, 3",
            others: "y y y y y",
        });
    });

    it("a named child of a list written with extend or copy is reached through an extend of the list", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="mi" prefill="x" />
    <math name="m">$mi</math>
    <p name="before">$e.h $e.k $E.pl.h</p>
    <mathList name="l"><math name="h" extend="$m" /><math name="k" copy="$m" /> 2</mathList>
    <mathList name="e" extend="$l" />
    <p name="P"><mathList name="pl"><math name="h" extend="$m" /></mathList></p>
    <p name="E" extend="$P" />
    <p name="after">$e.h $e.k $E.pl.h</p>
    <p name="lists">$e | $E.pl</p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "before",
                "after",
                "lists",
            ]),
        ).eqls({
            before: "x x x",
            after: "x x x",
            lists: "x, x, 2 | x",
        });

        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "before",
                "after",
                "lists",
            ]),
        ).eqls({
            before: "y y y",
            after: "y y y",
            lists: "y, y, 2 | y",
        });
    });

    it("a name beneath an unnamed child, in a repeat or in a nested list is reached through an extend of the list", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="mi" prefill="x" />
    <mathList name="l">
      <group><math name="h">$mi</math></group>
      <repeat name="r" for="1 2" valueName="v"><math name="k">$v$mi</math></repeat>
      <mathList name="inner"><math name="j">2$mi</math> 3</mathList>
    </mathList>
    <mathList name="e" extend="$l" />
    <p name="p">$e.h | $e.r[2].k | $e.inner.j | $e</p>
    `,
        });

        for (const path of ["e.h", "e.r[2].k", "e.inner.j"]) {
            const idx = await resolvePathToNodeIdx(path);
            expect(idx, path).not.eq(-1);
            expect(idx, path).not.eq(
                await resolvePathToNodeIdx(path.replace(/^e/, "l")),
            );
        }
        expect(await textsOf(core, resolvePathToNodeIdx, ["p"])).eqls({
            p: "x | 2 x | 2 x | x, 1 x, 2 x, 2 x, 3",
        });

        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await textsOf(core, resolvePathToNodeIdx, ["p"])).eqls({
            p: "y | 2 y | 2 y | y, 1 y, 2 y, 2 y, 3",
        });
    });

    it("a list that copies itself loads and reports the cycle", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathList name="l">1 2</mathList>
    <mathList name="c" copy="$c" />
    <p name="p">$l</p>
    `,
        });

        expect(
            getDiagnosticsByType(core).errors.map((e: any) => e.message),
        ).eqls([
            // found when the document loads (`referenceCycles.ts`), naming
            // the tag the copy is written as, a `<list>`
            "Circular dependency detected involving `<list>` component.",
        ]);
        expect(await textsOf(core, resolvePathToNodeIdx, ["p"])).eqls({
            p: "1, 2",
        });
    });

    it("a copy of each kind of authored list follows the references in it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="mi" prefill="1" />
    <booleanInput name="bi" />
    <booleanList name="bl">$bi true</booleanList>
    <intervalList name="il">($mi, 5) [2,3]</intervalList>
    <pointList name="pl">($mi, 2) (3,4)</pointList>
    <vectorList name="vl">($mi, 2)</vectorList>
    <tupleList name="tl">($mi, 9)</tupleList>
    <p name="p"><booleanList copy="$bl" /> | <intervalList copy="$il" /> | <pointList copy="$pl" /> | <vectorList copy="$vl" /> | <tupleList copy="$tl" /></p>
    `,
        });

        expect(await textsOf(core, resolvePathToNodeIdx, ["p"])).eqls({
            p: "false, true | (1, 5), [2, 3] | (1, 2), (3, 4) | (1, 2) | (1, 9)",
        });

        await updateMathInputValue({
            latex: "7",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("bi"),
            core,
        });
        expect(await textsOf(core, resolvePathToNodeIdx, ["p"])).eqls({
            p: "true, true | (7, 5), [2, 3] | (7, 2), (3, 4) | (7, 2) | (7, 9)",
        });
    });

    it(
        "a reference inside an entry's brackets is part of that entry, by the brackets of the rule for lists",
        { tags: principle("LISTS-1.6") },
        async () => {
            // `⟨` is a bracket of the rule for lists, as `(` is; brackets
            // that don't balance are ignored, so they hold no reference,
            // and a number there is an entry of its own, read as a point
            const doenetML = `
    <number name="x">1</number>
    <list type="vector" name="vl">⟨$x, 2⟩ ⟨3, $x⟩</list>
    <list type="point" name="pl">( $x 2</list>
    <p name="p">$vl | $vl.numItems | $pl | $pl.numItems</p>
    `;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            const { errors, warnings } = getDiagnosticsByType(core);
            expect(errors).eqls([]);
            expect(warnings.map((w: any) => w.code)).eqls(["doenet-i0058"]);
            expect(await textsOf(core, resolvePathToNodeIdx, ["p"])).eqls({
                p: "(1, 2), (3, 1) | 2 | ＿, 1, 2 | 3",
            });
        },
    );

    it(
        "a copy of a list made after the reader changed it starts from its current values, through a reload",
        { tags: principle("COPIES-1.2") },
        async () => {
            const doenetML = `
    <mathList name="ml">x <math>y</math></mathList>
    <mathInput name="mi1" bindValueTo="$ml[1]" />
    <mathInput name="mi2" bindValueTo="$ml[2]" />
    <textList name="tl">a <text>b</text></textList>
    <textInput name="ti" bindValueTo="$tl[2]" />
    <pointList name="pl">(1,2) <point>(3,4)</point></pointList>
    <mathInput name="mp" bindValueTo="$pl[2]" />
    <booleanInput name="b" />
    <conditionalContent name="cc" condition="$b">
      <p name="p"><mathList copyWithState="$ml" /> | <textList copyWithState="$tl" /> | <pointList copyWithState="$pl" /></p>
    </conditionalContent>
    <p name="atLoad"><mathList copyWithState="$ml" /></p>
    `;
            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });

            await updateMathInputValue({
                latex: "q",
                componentIdx: await resolvePathToNodeIdx("mi1"),
                core,
            });
            await updateMathInputValue({
                latex: "r",
                componentIdx: await resolvePathToNodeIdx("mi2"),
                core,
            });
            await updateTextInputValue({
                text: "z",
                componentIdx: await resolvePathToNodeIdx("ti"),
                core,
            });
            await updateMathInputValue({
                latex: "(7,8)",
                componentIdx: await resolvePathToNodeIdx("mp"),
                core,
            });
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });

            // a copy made at load keeps what the list was then (COPIES-1.2)
            const expected = {
                "cc.p": "q, r | a, z | (1, 2), (7, 8)",
                atLoad: "x, y",
            };
            expect(
                await textsOf(
                    core,
                    resolvePathToNodeIdx,
                    Object.keys(expected),
                ),
            ).eqls(expected);

            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            }));
            expect(
                await textsOf(
                    core,
                    resolvePathToNodeIdx,
                    Object.keys(expected),
                ),
            ).eqls(expected);
        },
    );

    it("a value written to an entry of a copy is kept by the copy, before and after a reload", async () => {
        const doenetML = `
    <mathList name="ml">x <math>y</math> z</mathList>
    <mathList name="mc" copy="$ml" />
    <textList name="tl">a <text>b</text></textList>
    <textList name="tc" copy="$tl" />
    <booleanList name="bl">true false</booleanList>
    <booleanList name="bc" copy="$bl" />
    <intervalList name="il">(1,2) [3,4]</intervalList>
    <intervalList name="ic" copy="$il" />
    <p name="pml">$ml</p>
    <p name="pmc">$mc</p>
    <p name="ptc">$tc</p>
    <p name="pbc">$bc</p>
    <p name="pic">$ic</p>
    <mathInput name="m1" bindValueTo="$mc[1]" />
    <mathInput name="m2" bindValueTo="$mc[2]" />
    <textInput name="t2" bindValueTo="$tc[2]" />
    <booleanInput name="b2" bindValueTo="$bc[2]" />
    <mathInput name="i2" bindValueTo="$ic[2]" />
    `;
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML },
        );
        const names = ["pml", "pmc", "ptc", "pbc", "pic"];

        await updateMathInputValue({
            latex: "q",
            componentIdx: await resolvePathToNodeIdx("m1"),
            core,
        });
        await updateMathInputValue({
            latex: "r^2",
            componentIdx: await resolvePathToNodeIdx("m2"),
            core,
        });
        await updateTextInputValue({
            text: "zz",
            componentIdx: await resolvePathToNodeIdx("t2"),
            core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        await updateMathInputValue({
            latex: "(7,8)",
            componentIdx: await resolvePathToNodeIdx("i2"),
            core,
        });

        const written = {
            pml: "x, y, z",
            pmc: "q, r², z",
            ptc: "a, zz",
            pbc: "true, true",
            pic: "(1, 2), (7, 8)",
        };
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls(written);

        await core.core!.saveImmediately();
        const reloaded = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        });
        expect(
            await textsOf(reloaded.core, reloaded.resolvePathToNodeIdx, names),
        ).eqls(written);
    });

    it("a maxNumber below zero leaves no entries, and a fractional one keeps the whole entries below it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <numberList name="nl" maxNumber="-1">1 2 3</numberList>
    <p name="p">$nl</p>
    <p name="n">$nl.numItems</p>
    <numberList name="nlf" maxNumber="2.5">1 2 3 4</numberList>
    <textList name="tlf" maxNumber="1.2">a b c</textList>
    <p name="pf">$nlf; $tlf</p>
    <p name="nf">$nlf.numItems $tlf.numItems</p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, ["p", "n", "pf", "nf"]),
        ).eqls({
            p: "",
            n: "0",
            pf: "1, 2; a",
            nf: "2 1",
        });
    });

    it("text from a composite among the children shows, and a value written to it stays with it", async () => {
        const doenetML = `
    <booleanInput name="b" />
    <numberList name="nl">1 <conditionalContent><case condition="$b">2 3</case></conditionalContent> 4</numberList>
    <textList name="tl">p <conditionalContent><case condition="$b">c</case><else>c</else></conditionalContent> d</textList>
    <textList name="tr">x <repeat for="u v" valueName="w"><text>$w</text> q</repeat> y</textList>
    <p name="pnl">$nl</p>
    <p name="ptl">$tl</p>
    <p name="ptr">$tr</p>
    <mathInput name="mn" bindValueTo="$nl[2]" />
    <textInput name="tt" bindValueTo="$tl[2]" />
    <textInput name="tq" bindValueTo="$tr[5]" />
    `;
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML },
        );
        const names = ["pnl", "ptl", "ptr"];

        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls({
            pnl: "1, 4",
            ptl: "p, c, d",
            ptr: "x, u, q, v, q, y",
        });

        // Written to `4`, to the `c` of the `<else>`, and to the second
        // iteration's `q`.
        await updateMathInputValue({
            latex: "40",
            componentIdx: await resolvePathToNodeIdx("mn"),
            core,
        });
        await updateTextInputValue({
            text: "X",
            componentIdx: await resolvePathToNodeIdx("tt"),
            core,
        });
        await updateTextInputValue({
            text: "Q",
            componentIdx: await resolvePathToNodeIdx("tq"),
            core,
        });
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls({
            pnl: "1, 40",
            ptl: "p, X, d",
            ptr: "x, u, q, v, Q, y",
        });

        // The case's text appears; the writes stay with their own text.
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        const withCase = {
            pnl: "1, 2, 3, 40",
            ptl: "p, c, d",
            ptr: "x, u, q, v, Q, y",
        };
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls(withCase);

        await core.core!.saveImmediately();
        const reloaded = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        });
        expect(
            await textsOf(reloaded.core, reloaded.resolvePathToNodeIdx, names),
        ).eqls(withCase);

        // A value written to the case's text stays with it.
        await updateTextInputValue({
            text: "Y",
            componentIdx: await reloaded.resolvePathToNodeIdx("tt"),
            core: reloaded.core,
        });
        await updateMathInputValue({
            latex: "20",
            componentIdx: await reloaded.resolvePathToNodeIdx("mn"),
            core: reloaded.core,
        });
        expect(
            await textsOf(reloaded.core, reloaded.resolvePathToNodeIdx, names),
        ).eqls({
            pnl: "1, 20, 3, 40",
            ptl: "p, Y, d",
            ptr: "x, u, q, v, Q, y",
        });

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await reloaded.resolvePathToNodeIdx("b"),
            core: reloaded.core,
        });
        expect(
            (await textsOf(reloaded.core, reloaded.resolvePathToNodeIdx, names))
                .pnl,
        ).eqls("1, 40");
    });

    it("text beside an authored interval, or inside a group, is read", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p1"><intervalList>(1,2) <interval>[3,4)</interval></intervalList></p>
    <p name="p2"><intervalList>(1,2) <group>[3,4]</group></intervalList></p>
    <p name="p3"><numberList>5 <group>6 7</group> 8</numberList></p>
    <p name="p4"><booleanList>true <group>false true</group></booleanList></p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, ["p1", "p2", "p3", "p4"]),
        ).eqls({
            p1: "(1, 2), [3, 4)",
            p2: "(1, 2), [3, 4]",
            p3: "5, 6, 7, 8",
            p4: "true, false, true",
        });
    });

    it("a second index reads a coordinate of a math entry", async () => {
        // `$ml[2][1]` indexes the scalar `c`, which has no entries (NAMES-1.3): a
        // blank, as an index past an entry's end is.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <tupleList name="tl">(1, 2, 3) (4, 5, 6)</tupleList>
    <mathList name="ml">(a, b) c</mathList>
    <mathInput name="k" prefill="1"/>
    <p name="p1">$tl[1][2] $tl[2][3] $ml[1][1] $ml[2][1]</p>
    <p name="p2"><math>$ml[1][2]+1</math> <number>$tl[2][3]</number> $tl[2][$k]</p>
    <p name="p3"><numberList>$tl[1][3] $tl[2][3]</numberList> <math extend="$tl[1][2]"/></p>
    <p name="p4"><mathInput name="mi" bindValueTo="$tl[2][2]"/> $tl</p>
    `,
        });

        const names = ["p1", "p2", "p3", "p4"];
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls({
            p1: "2 6 a ＿",
            p2: "b + 1 6 4",
            p3: "3, 6 2",
            p4: "5 (1, 2, 3), (4, 5, 6)",
        });

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("k"),
            core,
        });
        await updateMathInputValue({
            latex: "9",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls({
            p1: "2 6 a ＿",
            p2: "b + 1 6 6",
            p3: "3, 6 2",
            p4: "9 (1, 2, 3), (4, 9, 6)",
        });
    });

    it("a reference past the end of a list is a blank entry (VALUES-2.3)", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <numberList name="l" maxNumber="$max">1 2 3</numberList>
    <mathInput name="max" prefill="2"/>
    <mathInput name="k" prefill="3"/>
    <mathList name="m"/>
    <textList name="t">a b</textList>
    <sequence name="s" length="2"/>
    <p name="p1"><numberList name="r">7 $l[$k] 9</numberList> $r.numItems</p>
    <p name="p2"><mathList>$m[1] x $m[2]</mathList> <textList>$t[3] c</textList></p>
    <p name="p3"><numberList>$s[4] 5 $s[2]</numberList></p>
    `,
        });

        const names = ["p1", "p2", "p3"];
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls({
            p1: "7, ＿, 9 3",
            p2: "＿, x, ＿ ＿, c",
            p3: "＿, 5, 2",
        });

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("max"),
            core,
        });
        expect(await textsOf(core, resolvePathToNodeIdx, ["p1"])).eqls({
            p1: "7, 3, 9 3",
        });

        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("k"),
            core,
        });
        expect(await textsOf(core, resolvePathToNodeIdx, ["p1"])).eqls({
            p1: "7, ＿, 9 3",
        });

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("k"),
            core,
        });
        expect(await textsOf(core, resolvePathToNodeIdx, ["p1"])).eqls({
            p1: "7, 1, 9 3",
        });
    });

    it("a reference with nothing to read is a blank entry, which takes no write (VALUES-2.3)", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <repeatForSequence name="r" length="2" valueName="v"><number name="x">10$v</number></repeatForSequence>
    <p name="p1"><numberList name="a">0 $r[3].x 9</numberList> $a.numItems</p>
    <p name="p2"><mathList>0 $r[3].x <math>y</math></mathList> <textList>a $r[3].x b</textList></p>
    <mathInput name="mi" bindValueTo="$a[2]"/>
    `,
        });

        expect(await textsOf(core, resolvePathToNodeIdx, ["p1", "p2"])).eqls({
            p1: "0, ＿, 9 3",
            p2: "0, ＿, y a, ＿, b",
        });

        await updateMathInputValue({
            latex: "8",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await textsOf(core, resolvePathToNodeIdx, ["p1"])).eqls({
            p1: "0, ＿, 9 3",
        });
    });

    it("an entry read by itself is shown with the display settings it has in the list", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="dd" prefill="6" />
    <mathList name="l"><math displayDigits="$dd">2.7182818</math> 3.14159265</mathList>
    <p name="pl">$l</p>
    <p name="pIndex">$l[1] $l[2]</p>
    <math name="m" copy="$l[1]" />
    <p name="pCopy">$m</p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "pl",
                "pIndex",
                "pCopy",
            ]),
        ).eqls({
            pl: "2.71828, 3.14",
            pIndex: "2.71828 3.14",
            pCopy: "2.71828",
        });

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("dd"),
            core,
        });
        expect(
            await textsOf(core, resolvePathToNodeIdx, ["pl", "pIndex"]),
        ).eqls({ pl: "2.7, 3.14", pIndex: "2.7 3.14" });
    });

    it("a copy of a list or of an entry takes the display settings it sets, and none the entry only has by default", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathList name="l"><math displayDigits="2">2.7182818</math> 3.14159265</mathList>
    <p name="copyList"><mathList copy="$l" displayDigits="4" /></p>
    <p name="extendList"><mathList extend="$l" displayDigits="4" /></p>
    <p name="copyEntry"><math copy="$l[2]" displayDecimals="1" /></p>
    <p name="inList"><mathList displayDigits="5"><math copy="$l[2]" /></mathList></p>
    <numberList name="n">3.14159265</numberList>
    <p name="copyNumber"><number copy="$n[1]" displayDecimals="1" /></p>
    <mathList name="l4" displayDigits="5"><math displayDigits="2">2.7182818</math> 3.14159265</mathList>
    <p name="copyListSetting"><mathList copy="$l4" /></p>
    <p name="extendListSetting"><mathList extend="$l4" /></p>
    <numberList name="nd" displayDecimals="3"><number displayDigits="2">2.7182818</number> 3.14159265</numberList>
    <p name="copyNumberList"><numberList copy="$nd" /></p>
    <p name="extendNumberList"><numberList extend="$nd" /></p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "copyList",
                "extendList",
                "copyEntry",
                "inList",
                "copyNumber",
                "copyListSetting",
                "extendListSetting",
                "copyNumberList",
                "extendNumberList",
            ]),
        ).eqls({
            copyList: "2.718, 3.142",
            extendList: "2.718, 3.142",
            copyEntry: "3.1",
            inList: "3.1416",
            copyNumber: "3.1",
            // an entry's own setting is kept, and the list's applies to the
            // others
            copyListSetting: "2.7, 3.1416",
            extendListSetting: "2.7, 3.1416",
            copyNumberList: "2.7, 3.142",
            extendNumberList: "2.7, 3.142",
        });
    });

    it("a property of an entry is shown with the entry's display settings", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="dd" prefill="6" />
    <mathList name="ml"><math displayDigits="$dd">2.7182818</math> 3.14159</mathList>
    <numberList name="nl"><number displayDigits="$dd">2.7182818</number> 3.14159</numberList>
    <p name="pm">$ml[1].number $ml[2].number $ml[1].displayDigits</p>
    <p name="pn">$nl[1].math $nl[2].math</p>
    <p name="pAll"><repeat for="$ml" valueName="ev">$ev.number</repeat></p>
    <p name="pOld">$ml.number</p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "pm",
                "pn",
                "pAll",
                "pOld",
            ]),
        ).eqls({
            pm: "2.71828 3.14 6",
            pn: "2.71828 3.14",
            pAll: "2.71828, 3.14",
            // was each entry's number (LISTS-1.3); a property after a list is its
            // own (LISTS-2.3), so it names nothing (`doenet-w0200`)
            pOld: "＿",
        });

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("dd"),
            core,
        });
        expect(
            await textsOf(core, resolvePathToNodeIdx, ["pm", "pn", "pAll"]),
        ).eqls({ pm: "2.7 3.14 2", pn: "2.7 3.14", pAll: "2.7, 3.14" });
    });

    // A list's text is not its own property (LISTS-2.3), so `$nl.text` names
    // nothing. What it asks for is the text of the whole list, which a
    // `<text>` holding the list shows, so the warning suggests that, not an
    // item's text (#2750 item 6).
    it("the text of a list names nothing, and the warning suggests a text holding the list", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <numberList name="nl">1 2</numberList>
    <textList name="tl">a b</textList>
    <p name="p1">[$nl.text] [$tl.text]</p>
    <p name="p2"><text>$nl</text></p>
    <p name="p3">[$nl.x]</p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, ["p1", "p2", "p3"]),
        ).eqls({ p1: "[＿] [＿]", p2: "1, 2", p3: "[＿]" });

        // after a list, `w0200` is an error
        const warnings = getDiagnosticsByType(core).errors.filter(
            (d: any) => d.code === "doenet-w0200",
        );
        expect(warnings.map((d: any) => d.message)).eqls([
            "`$nl.text` names nothing: a `<list>` has no property `text` of its own. For its text, write `<text>$nl</text>`.",
            "`$tl.text` names nothing: a `<list>` has no property `text` of its own. For its text, write `<text>$tl</text>`.",
            // another property still suggests an item's
            "`$nl.x` names nothing: a `<list>` has no property `x` of its own, and a property after it does not reach into its items. To read it from one item, give its index, such as `$nl[1].x`.",
        ]);
    });

    it("a copy of the values of a property takes the display settings it sets", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <point name="P" displayDigits="2">(1.23456, 2.34567)</point>
    <p name="copyDigits"><mathList copy="$P.xs" displayDigits="3" /></p>
    <p name="extendDigits"><mathList extend="$P.xs" displayDigits="3" /></p>
    <p name="copyDecimals"><mathList copy="$P.xs" displayDecimals="3" /></p>
    <p name="copyNumbers"><numberList copy="$P.xs" displayDigits="3" /></p>
    <p name="copyNone"><mathList copy="$P.xs" /></p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "copyDigits",
                "extendDigits",
                "copyDecimals",
                "copyNumbers",
                "copyNone",
            ]),
        ).eqls({
            copyDigits: "1.23, 2.35",
            extendDigits: "1.23, 2.35",
            copyDecimals: "1.235, 2.346",
            copyNumbers: "1.23, 2.35",
            // the point's own settings, when the copy sets none
            copyNone: "1.2, 2.3",
        });
    });
    it("a copy of an extend of a list pastes the list it extends, and a copy of an extend of a property holds its values, neither linked to its source", async () => {
        const doenetML = `
    <mathInput name="m" prefill="a" />
    <mathList name="l">$m <math>y</math></mathList>
    <mathInput name="ml2" bindValueTo="$l[2]" />
    <mathList name="e" extend="$l" />
    <mathList name="e2" extend="$e" />
    <mathList name="ce" copy="$e2" />
    <mathInput name="mce2" bindValueTo="$ce[2]" />
    <graph><point name="P">(1,2)</point></graph>
    <mathList name="ex" extend="$P.xs" />
    <mathList name="cex" copy="$ex" />
    <mathInput name="mcex1" bindValueTo="$cex[1]" />
    <p name="pl"><mathList extend="$l" /></p>
    <p name="pce"><mathList extend="$ce" /></p>
    <p name="pP"><mathList extend="$P.xs" /></p>
    <p name="pcex"><mathList extend="$cex" /></p>
    `;
        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });
        const names = ["pl", "pce", "pP", "pcex"];
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls({
            pl: "a, y",
            pce: "a, y",
            pP: "1, 2",
            pcex: "1, 2",
        });

        // the copy follows what the list it pastes refers to
        await updateMathInputValue({
            latex: "b",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });
        // a write to the list does not reach the copy, nor one to the
        // copy the list or the point
        await updateMathInputValue({
            latex: "q",
            componentIdx: await resolvePathToNodeIdx("ml2"),
            core,
        });
        await updateMathInputValue({
            latex: "w",
            componentIdx: await resolvePathToNodeIdx("mce2"),
            core,
        });
        await updateMathInputValue({
            latex: "9",
            componentIdx: await resolvePathToNodeIdx("mcex1"),
            core,
        });
        const changed = {
            pl: "b, q",
            pce: "b, w",
            pP: "1, 2",
            pcex: "9, 2",
        };
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls(changed);

        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls(changed);
    });

    it("a copy of an extend made after the reader changed its source starts from the source's current values, through a reload", async () => {
        const doenetML = `
    <mathInput name="m" prefill="a" />
    <mathList name="l">$m <math>y</math> z</mathList>
    <mathInput name="ml2" bindValueTo="$l[2]" />
    <mathInput name="ml3" bindValueTo="$l[3]" />
    <mathList name="e" extend="$l" />
    <mathList name="ee" extend="$e" />
    <graph>
      <point name="P">(1,2)</point>
      <polygon name="poly" vertices="(0,0) (3,0) (0,4)" />
    </graph>
    <mathList name="ex" extend="$P.xs" />
    <pointList name="ev" extend="$poly.vertices" />
    <booleanInput name="b" />
    <conditionalContent name="cc" condition="$b">
      <p name="pe"><mathList name="ce" copyWithState="$e" /></p>
      <p name="pee"><mathList copyWithState="$ee" /></p>
      <p name="pcce"><mathList copyWithState="$ce" /></p>
      <p name="pex"><mathList copyWithState="$ex" /></p>
      <p name="pev"><pointList copyWithState="$ev" /></p>
    </conditionalContent>
    `;
        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });

        await updateMathInputValue({
            latex: "q",
            componentIdx: await resolvePathToNodeIdx("ml2"),
            core,
        });
        // a write to a piece of text of the list
        await updateMathInputValue({
            latex: "s",
            componentIdx: await resolvePathToNodeIdx("ml3"),
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 5,
            y: 6,
            core,
        });
        await movePolygon({
            componentIdx: await resolvePathToNodeIdx("poly"),
            pointCoords: { 0: [1, 1] },
            core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        const names = ["cc.pe", "cc.pee", "cc.pcce", "cc.pex", "cc.pev"];
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls({
            "cc.pe": "a, q, s",
            "cc.pee": "a, q, s",
            "cc.pcce": "a, q, s",
            "cc.pex": "5, 6",
            "cc.pev": "(1, 1), (3, 0), (0, 4)",
        });

        // the copies of an extend of a list follow the references in it;
        // those of an extend of a property hold their values
        await updateMathInputValue({
            latex: "b",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 7,
            y: 8,
            core,
        });
        await movePolygon({
            componentIdx: await resolvePathToNodeIdx("poly"),
            pointCoords: { 1: [2, 2] },
            core,
        });
        const changed = {
            "cc.pe": "b, q, s",
            "cc.pee": "b, q, s",
            "cc.pcce": "b, q, s",
            "cc.pex": "5, 6",
            "cc.pev": "(1, 1), (3, 0), (0, 4)",
        };
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls(changed);

        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls(changed);
    });
    it("a copy of an extend of a repeat pastes the repeat, not linked to the repeat's own values", async () => {
        const doenetML = `
    <setup><repeat name="r" for="1 2" valueName="v"><math>2$v</math></repeat></setup>
    <p name="pe"><mathList name="e" extend="$r" /></p>
    <p name="pc"><mathList name="c" copyWithState="$e" /></p>
    <mathInput name="ic" bindValueTo="$c[1]" />
    <mathInput name="ie" bindValueTo="$e[2]" />
    `;
        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });
        const names = ["pe", "pc"];
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls({
            pe: "2 * 1, 2 * 2",
            pc: "2 * 1, 2 * 2",
        });

        // a write to the copy changes the copy's own repeat, not `r`
        await updateMathInputValue({
            latex: "50",
            componentIdx: await resolvePathToNodeIdx("ic"),
            core,
        });
        // and a write to the extend changes `r`, not the copy
        await updateMathInputValue({
            latex: "60",
            componentIdx: await resolvePathToNodeIdx("ie"),
            core,
        });
        const changed = {
            pe: "2 * 1, 2 * 30",
            pc: "2 * 25, 2 * 2",
        };
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls(changed);

        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
        expect(await textsOf(core, resolvePathToNodeIdx, names)).eqls(changed);
    });
});
