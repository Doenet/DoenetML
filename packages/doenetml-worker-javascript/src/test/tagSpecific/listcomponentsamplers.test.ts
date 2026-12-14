import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import {
    movePoint,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * The random samplers and `<sequence>` as list components
 * (Doenet/DoenetML#2159): one component that holds its values, which a
 * parent reads, and the viewer draws, as one child per value, of the type
 * the values have.
 */
describe("Samplers and sequences as list components @group4", async () => {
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

    it(
        "each kind of parent reads the values as children",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <sequence name="n" from="2" to="5" />
    <sequence name="m" type="math" from="x" step="y" length="3" />
    <sequence name="l" type="letters" from="b" to="d" />
    <p name="pn">$n</p>
    <p name="pm">$m</p>
    <p name="pl">$l</p>
    <math name="mathN">($n)</math>
    <math name="mathM">$m + 1</math>
    <text name="textL">$l</text>
    <p name="sumN"><sum>$n</sum></p>
    <p name="countL"><count>$l</count></p>
    <numberList name="nl">$n</numberList>
    <mathList name="ml">$m</mathList>
    <textList name="tl">$l</textList>
    <p name="index">$n[2] $m[3] $l[1]</p>
    <p name="indexBy">$l[$n[1]]</p>
    <point name="P">($n[1], $m[2])</point>
    `,
            });

            expect(
                await textsOf(core, resolvePathToNodeIdx, [
                    "pn",
                    "pm",
                    "pl",
                    "mathN",
                    "mathM",
                    "textL",
                    "sumN",
                    "countL",
                    "index",
                    "indexBy",
                ]),
            ).eqls({
                pn: "2, 3, 4, 5",
                pm: "x, x + y, x + 2 y",
                pl: "b, c, d",
                // in brackets, a list is its items (LISTS-2.9); outside them a type
                // mismatch (LISTS-1.7)
                mathN: "(2, 3, 4, 5)",
                mathM: "＿ + 1",
                textL: "b, c, d",
                sumN: "14",
                countL: "3",
                index: "3 x + 2 y b",
                indexBy: "c",
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("nl")].stateValues
                    .numbers,
            ).eqls([2, 3, 4, 5]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("ml")
                ].stateValues.maths.map((m: any) => m.tree),
            ).eqls(["x", ["+", "x", "y"], ["+", "x", ["*", 2, "y"]]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("tl")].stateValues
                    .texts,
            ).eqls(["b", "c", "d"]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P")
                ].stateValues.xs.map((m: any) => m.tree),
            ).eqls([2, ["+", "x", "y"]]);

            // a reference to the whole list is one component, not one per value
            for (const name of ["pn", "pm", "pl"]) {
                const children = stateVariables[
                    await resolvePathToNodeIdx(name)
                ].activeChildren.filter(
                    (child: any) => typeof child === "object",
                );
                expect(children.length, name).eq(1);
            }
        },
    );

    it("a single selection reads as one value wherever it is used", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <selectFromSequence name="n" from="2" to="2" />
    <numberList name="l">10 20 30</numberList>
    <p name="p">$n</p>
    <math name="digits" displayDigits="$n">3.14159</math>
    <math name="expr">$n + 1</math>
    <number name="index">$l[$n]</number>
    <number name="value">$n</number>
    <p name="sum"><sum>$n $n</sum></p>
    `,
        });

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "p",
                "digits",
                "expr",
                "index",
                "value",
                "sum",
            ]),
        ).eqls({
            p: "2",
            digits: "3.1",
            expr: "2 + 1",
            index: "20",
            value: "2",
            sum: "4",
        });
    });

    it("the values drawn for a given variant are those drawn before", async () => {
        // Drawn by the composites these components were, for each variant.
        const doenetML = `
<p name="a"><selectFromSequence from="1" to="100" numToSelect="5" /></p>
<p name="b"><selectFromSequence type="letters" from="a" to="z" numToSelect="3" /></p>
<p name="c"><selectFromSequence type="math" from="x" step="y" length="10" numToSelect="2" /></p>
<p name="d"><selectRandomNumbers numToSelect="3" type="discreteUniform" from="1" to="1000" /></p>
<p name="e"><sampleRandomNumbers numSamples="3" type="discreteUniform" from="1" to="1000" variantDeterminesSeed /></p>
<p name="f"><selectPrimeNumbers numToSelect="3" maxValue="1000" /></p>
<p name="g"><samplePrimeNumbers numSamples="3" maxValue="1000" variantDeterminesSeed /></p>
<p name="h"><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="10 20 30" numDraws="12" variantDeterminesSeed /></p>
`;
        const expected: Record<number, Record<string, string>> = {
            "1": {
                a: "17, 32, 2, 28, 49",
                b: "c, g, s",
                c: "x + 9 y, x",
                d: "762, 528, 596",
                e: "863, 833, 223",
                f: "5, 67, 13",
                g: "571, 227, 163",
                h: "4, 4, 4",
            },
            "2": {
                a: "88, 71, 35, 28, 98",
                b: "b, x, r",
                c: "x + 5 y, x",
                d: "855, 426, 212",
                e: "332, 455, 693",
                f: "997, 521, 487",
                g: "179, 193, 719",
                h: "1, 5, 6",
            },
            "7": {
                a: "17, 12, 33, 31, 83",
                b: "l, s, p",
                c: "x + 6 y, x + 9 y",
                d: "176, 915, 856",
                e: "58, 903, 475",
                f: "241, 677, 503",
                g: "439, 101, 929",
                h: "3, 2, 7",
            },
        };
        for (const variant of [1, 2, 7]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                requestedVariantIndex: variant,
            });
            expect(
                await textsOf(core, resolvePathToNodeIdx, [..."abcdefgh"]),
                `variant ${variant}`,
            ).eqls(expected[variant]);
        }
    });

    it(
        "a write to a sample that is not fixed is kept for that sample",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <sampleRandomNumbers name="ns" numSamples="3" type="discreteUniform" from="1" to="5" fixed="false" />
    <sampleRandomNumbers name="fixed" numSamples="3" type="discreteUniform" from="1" to="5" />
    <graph>
      <point name="P">($ns[2], 1)</point>
      <point name="Q">($fixed[2], 1)</point>
    </graph>
    <p name="pns">$ns</p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const before = [
                ...stateVariables[await resolvePathToNodeIdx("ns")].stateValues
                    .numbers,
            ];
            const fixedBefore = [
                ...stateVariables[await resolvePathToNodeIdx("fixed")]
                    .stateValues.numbers,
            ];

            for (const name of ["P", "Q"]) {
                await movePoint({
                    componentIdx: await resolvePathToNodeIdx(name),
                    x: 4.3,
                    y: 2,
                    core,
                });
            }

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("ns")].stateValues
                    .numbers,
            ).eqls([before[0], 4.3, before[2]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("pns")].stateValues
                    .text,
            ).eq(`${before[0]}, 4.3, ${before[2]}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("fixed")].stateValues
                    .numbers,
            ).eqls(fixedBefore);
            expect(
                stateVariables[await resolvePathToNodeIdx("Q")].stateValues
                    .xs[0].tree,
            ).eq(fixedBefore[1]);
        },
    );

    it("a value written to a sequence that is not fixed stays while only its length changes", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="n" prefill="2" />
    <mathInput name="from" prefill="1" />
    <p name="p"><sequence name="s" from="$from" length="$n" fixed="false" /></p>
    <mathInput name="mi" bindValueTo="$s[1]" />
    `,
        });

        async function check(text: string) {
            expect((await textsOf(core, resolvePathToNodeIdx, ["p"])).p).eq(
                text,
            );
        }

        await updateMathInputValue({
            latex: "7",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await check("7, 2");

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check("7, 2, 3");

        await updateMathInputValue({
            latex: "5",
            componentIdx: await resolvePathToNodeIdx("from"),
            core,
        });
        await check("5, 6, 7");
    });

    it("a value written to a selection is saved and read back", async () => {
        const doenetML = `
    <selectFromSequence name="s" from="1" to="10" numToSelect="2" fixed="false" />
    <p name="p">$s</p>
    <mathInput name="mi" bindValueTo="$s[2]" />
    `;
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            {
                doenetML,
                requestedVariantIndex: 3,
            },
        );
        const first = (
            await textsOf(core, resolvePathToNodeIdx, ["p"])
        ).p.split(", ")[0];

        await updateMathInputValue({
            latex: "42",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect((await textsOf(core, resolvePathToNodeIdx, ["p"])).p).eq(
            `${first}, 42`,
        );

        await core.core!.saveImmediately();
        const reloaded = await createTestCore({
            doenetML,
            requestedVariantIndex: 3,
            initialState: scoreState.state,
        });
        expect(
            (await textsOf(reloaded.core, reloaded.resolvePathToNodeIdx, ["p"]))
                .p,
        ).eq(`${first}, 42`);
    });

    it("a value written to a sequence is dropped when the sequence shortens past it", async () => {
        const doenetML = `
    <mathInput name="n" prefill="3" />
    <p name="p"><sequence name="s" length="$n" fixed="false" /></p>
    <mathInput name="mi" bindValueTo="$s[3]" />
    `;
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML },
        );
        async function setN(latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
        }
        async function check(text: string) {
            expect((await textsOf(core, resolvePathToNodeIdx, ["p"])).p).eq(
                text,
            );
        }

        await updateMathInputValue({
            latex: "10",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await check("1, 2, 10");

        // as the composite gave a replacement it stopped withholding the
        // value it computed
        await setN("2");
        await check("1, 2");
        await setN("3");
        await check("1, 2, 3");

        await updateMathInputValue({
            latex: "10",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await setN("x");
        await check("");
        await setN("3");
        await check("1, 2, 3");

        // nor is it saved
        await updateMathInputValue({
            latex: "10",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await setN("2");
        await core.core!.saveImmediately();
        const saved = Object.values(JSON.parse(scoreState.state)).find(
            (state: any) => state.entryWrites,
        ) as any;
        expect(Object.keys(saved.entryWrites)).eqls(["mergeObject"]);
    });

    it("a write reaches an entry of each type, and is refused where the list is fixed", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="pl"><sequence name="l" type="letters" length="3" fixed="false" /></p>
    <textInput name="ti" bindValueTo="$l[1]" />
    <mathInput name="mim" bindValueTo="$l[2].math" />
    <mathInput name="min" bindValueTo="$l[3].number" />
    <p name="ppr"><samplePrimeNumbers name="pr" numSamples="1" minValue="2" maxValue="10" fixed="false" /></p>
    <mathInput name="mipr" bindValueTo="$pr" />
    <group fixed="false"><p name="pg"><sequence name="g" length="2" /></p></group>
    <mathInput name="mig" bindValueTo="$g[1]" />
    <p name="ps"><sequence name="s" length="2" /></p>
    <mathInput name="mis" bindValueTo="$s[1]" />
    <number name="c" copy="$s[2]" />
    <mathInput name="mic" bindValueTo="$c" />
    `,
        });

        await updateTextInputValue({
            text: "q",
            componentIdx: await resolvePathToNodeIdx("ti"),
            core,
        });
        for (const [name, latex] of [
            ["mim", "z"],
            ["min", "7"],
            ["mipr", "4.6"],
            ["mig", "9"],
            ["mis", "9"],
            ["mic", "8"],
        ]) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }

        expect(
            await textsOf(core, resolvePathToNodeIdx, [
                "pl",
                "ppr",
                "pg",
                "ps",
            ]),
        ).eqls({
            // a letter takes a text, and a math or number as its text
            pl: "q, z, 7",
            // a prime sample takes an integer
            ppr: "5",
            // `fixed` set on an ancestor
            pg: "9, 2",
            // fixed by default
            ps: "1, 2",
        });
        // An unlinked copy of an entry is not fixed.
        const stateVariables = await core.returnAllStateVariables(false, true);
        const c = stateVariables[await resolvePathToNodeIdx("c")].stateValues;
        expect(c.fixed).eq(false);
        expect(c.value).eq(8);
    });

    it("a value written to a selection stays", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><selectFromSequence name="s" from="1" to="100" numToSelect="2" fixed="false" /></p>
    <mathInput name="mi" bindValueTo="$s[1]" />
    `,
        });
        const second = (
            await textsOf(core, resolvePathToNodeIdx, ["p"])
        ).p.split(", ")[1];

        await updateMathInputValue({
            latex: "742",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect((await textsOf(core, resolvePathToNodeIdx, ["p"])).p).eq(
            `742, ${second}`,
        );
    });

    it("a math written to an entry is saved and read back", async () => {
        const doenetML = `
    <p name="p1"><selectFromSequence name="a" type="math" from="x" step="y" length="5" numToSelect="2" fixed="false" /></p>
    <mathInput name="mi1" bindValueTo="$a[1]" />
    <p name="p2"><sequence name="m" type="math" from="x" length="2" fixed="false" /></p>
    <mathInput name="mi2" bindValueTo="$m[2]" />
    `;
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML, requestedVariantIndex: 2 },
        );
        const second = (
            await textsOf(core, resolvePathToNodeIdx, ["p1"])
        ).p1.split(", ")[1];
        for (const [name, latex] of [
            ["mi1", "q^2"],
            ["mi2", "\\sin(t)"],
        ]) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        const expected = { p1: `q², ${second}`, p2: "x, sin(t)" };
        expect(await textsOf(core, resolvePathToNodeIdx, ["p1", "p2"])).eqls(
            expected,
        );

        await core.core!.saveImmediately();
        const reloaded = await createTestCore({
            doenetML,
            requestedVariantIndex: 2,
            initialState: scoreState.state,
        });
        expect(
            await textsOf(reloaded.core, reloaded.resolvePathToNodeIdx, [
                "p1",
                "p2",
            ]),
        ).eqls(expected);
    });

    it("a sample written to keeps its samples when read back", async () => {
        // drawn from a seed the variant does not determine, so only the
        // saved state has them
        const doenetML = `
    <p name="p1"><sampleRandomNumbers name="s" numSamples="2" fixed="false" /></p>
    <mathInput name="mi1" bindValueTo="$s[2]" />
    <p name="p2"><samplePrimeNumbers name="pr" numSamples="2" minValue="2" maxValue="1000" fixed="false" /></p>
    <mathInput name="mi2" bindValueTo="$pr[2]" />
    <p name="p3"><sampleMultivariateRandomNumber name="mv" type="hypergeometric" numInCategories="50 30 20" numDraws="10" fixed="false" /></p>
    <mathInput name="mi3" bindValueTo="$mv[2]" />
    `;
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML },
        );
        for (const name of ["mi1", "mi2", "mi3"]) {
            await updateMathInputValue({
                latex: "7",
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        const names = ["p1", "p2", "p3"];
        const written = await textsOf(core, resolvePathToNodeIdx, names);
        for (const name of names) {
            expect(written[name].split(", ")[1]).eq("7");
        }

        await core.core!.saveImmediately();
        const reloaded = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        });
        expect(
            await textsOf(reloaded.core, reloaded.resolvePathToNodeIdx, names),
        ).eqls(written);
    });

    it("a list of one entry shows it with the list's display settings", async () => {
        // as a list of one component a composite created did, and as one of
        // an operator's entries does
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <sequence name="s" from="1.23456" length="2" displayDigits="2" />
    <selectFromSequence name="sel" from="1.23456" to="1.23456" displayDigits="2" />
    <cumulativeSum name="cs" displayDigits="2">1.23456 1</cumulativeSum>
    <p name="p1"><numberList>$s[1]</numberList></p>
    <p name="p2"><mathList>$s[2]</mathList></p>
    <p name="p3"><numberList>$sel</numberList></p>
    <p name="p4"><numberList>$cs[1]</numberList></p>
    `,
        });
        expect(
            await textsOf(core, resolvePathToNodeIdx, ["p1", "p2", "p3", "p4"]),
        ).eqls({ p1: "1.2", p2: "2.2", p3: "1.2", p4: "1.2" });
    });

    it(
        "an index after a group or an iteration holding one list passes to the list",
        { tags: principle("LISTS-2.4") },
        async () => {
            // A `<group>` whose whole content is one component stands for it
            // (NAMES-1.3): a list written there, one in a group in it, or a
            // reference to one, as an iteration whose whole content is a list,
            // or a reference to one, does. Past the end of a list is silent.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <sequence name="s0" from="4" to="6" />
    <group name="g"><sequence from="1" to="3" /></group>
    <group name="h"><group><sampleRandomNumbers numSamples="3" /></group></group>
    <group name="k">$s0</group>
    <repeatForSequence name="r" length="1"><sequence from="1" to="3" /></repeatForSequence>
    <repeatForSequence name="rk" length="1">$s0</repeatForSequence>
    <p name="g1">$g[1]</p><p name="g2">$g[2]</p><p name="g3">$g[3]</p>
    <p name="h2">$h[2]</p>
    <p name="k2">$k[2]</p><p name="k4">$k[4]</p>
    <p name="r2">$r[1][2]</p><p name="rk2">$rk[1][2]</p>
    `,
            });
            const texts = await textsOf(core, resolvePathToNodeIdx, [
                "g1",
                "g2",
                "g3",
                "h2",
                "k2",
                "k4",
                "r2",
                "rk2",
            ]);
            // a sample, at random
            expect(Number(texts.h2)).toBeGreaterThanOrEqual(0);
            expect(Number(texts.h2)).toBeLessThanOrEqual(1);
            expect({ ...texts, h2: "" }).eqls({
                g1: "1",
                g2: "2",
                g3: "3",
                h2: "",
                k2: "5",
                k4: "＿",
                r2: "2",
                rk2: "5",
            });
            expect(getDiagnosticsByType(core).warnings).eqls([]);
        },
    );

    it(
        "letters and primes are drawn by the renderers of their types",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="pl"><sequence name="l" type="letters" from="a" to="c" /></p>
    <p name="pp"><selectPrimeNumbers name="pr" numToSelect="2" minValue="2" maxValue="3" sort /></p>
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

            expect(await drawn("pl")).eqls([
                ["text", "text", "l:1", "a"],
                ["text", "text", "l:2", "b"],
                ["text", "text", "l:3", "c"],
            ]);
            expect(await drawn("pp")).eqls([
                ["integer", "number", "pr:1", "2"],
                ["integer", "number", "pr:2", "3"],
            ]);
        },
    );

    it("a selection that cannot be made shows its error after it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<section name="sec"><p name="p"><selectFromSequence name="s" from="1" to="3" numToSelect="5" /></p></section>`,
        });

        const errors = getDiagnosticsByType(core).errors;
        expect(errors.length).eq(1);
        expect(errors[0].message).contain("Cannot select 5");

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("");
        expect(
            Object.values(stateVariables).filter(
                (c: any) => c.componentType === "_error",
            ).length,
        ).eq(1);
    });
});
