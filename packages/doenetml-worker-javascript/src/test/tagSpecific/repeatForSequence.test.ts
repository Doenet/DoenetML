import { describe, expect, it, vi } from "vitest";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import {
    movePoint,
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputValue,
    updateTextInputValue,
    updateValue,
} from "../utils/actions";
import { PublicDoenetMLCore } from "../../CoreWorker";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("RepeatForSequence tag tests @group3", async () => {
    it("defaults to number sequence", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><repeatForSequence from="6" to="9" valueName="n" name="r">
      <math name="m" simplify>$n^2</math>
    </repeatForSequence></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("36, 49, 64, 81");

        // A repeat whose template is one math is a list of its values
        // (`RepeatValueList.js`).
        const maths =
            stateVariables[await resolvePathToNodeIdx("r")].stateValues.maths;
        for (let i = 6; i <= 9; i++) {
            expect(maths[i - 6].tree).eq(i ** 2);
        }
    });

    it("explicit number sequence", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><repeatForSequence type="number" from="2" to="8" step="2" exclude="4" valueName="n" name="r">
      <math name="m" simplify>$n^2</math>
    </repeatForSequence></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("4, 36, 64");

        for (let i = 1; i <= 3; i++) {
            let val = i;
            if (i > 1) {
                val++;
            }
            val *= 2;
            val = val ** 2;

            expect(
                stateVariables[await resolvePathToNodeIdx("r")].stateValues
                    .maths[i - 1].tree,
            ).eq(val);
        }
    });

    it("letters sequence", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><repeatForSequence asList="false" type="letters" from="f" to="l" step="3" exclude="i" valueName="l" name="r">
      <text name="t">We have $l. </text>
    </repeatForSequence></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("We have f. We have l. ");

        expect(
            stateVariables[await resolvePathToNodeIdx(`r[1].t`)].stateValues
                .value,
        ).eq("We have f. ");

        expect(
            stateVariables[await resolvePathToNodeIdx(`r[2].t`)].stateValues
                .value,
        ).eq("We have l. ");
    });

    it("a letters sequence whose from stops being letters shows nothing, and comes back (#2173)", async () => {
        // the template is one value, so the repeat is a list, and one that
        // is not, so it stays a composite
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <textInput name="tIn" prefill="a"/>
    <p name="p"><repeatForSequence type="letters" from="$tIn" length="3" valueName="v">
      <text>$v</text>
    </repeatForSequence></p>
    <p name="p2"><repeatForSequence type="letters" from="$tIn" length="3" valueName="v">
      <text>$v</text><text>!</text>
    </repeatForSequence></p>
    `,
        });

        async function check(p: string, p2: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq(p);
            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .text,
            ).eq(p2);
        }

        await check("a, b, c", "a!, b!, c!");
        const tIn = await resolvePathToNodeIdx("tIn");
        await updateTextInputValue({ text: "1", componentIdx: tIn, core });
        await check("", "");
        await updateTextInputValue({ text: "x", componentIdx: tIn, core });
        await check("x, y, z", "x!, y!, z!");
    });

    it("math sequence", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><repeatForSequence type="math" from="x" step="h" length="3" valueName="x" name="r">
      <math name="m" simplify>$x - h</math>
    </repeatForSequence></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("-h + x, x, h + x");

        // A repeat whose template is one math is a list of its values
        // (`RepeatValueList.js`).
        expect(
            stateVariables[
                await resolvePathToNodeIdx("r")
            ].stateValues.maths.map((math) => math.tree),
        ).eqls([["+", ["-", "h"], "x"], "x", ["+", "h", "x"]]);
    });

    it("two nested repeatForSequences", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><repeatForSequence from="-10" to="10" step="15" valueName="n" indexName="j">
      <repeatForSequence from="1" to="2" valueName="m" indexName="i">
          <math simplify>$m+$n</math> and <math simplify>$i+2$j</math>
        </repeatForSequence>
    </repeatForSequence></p>

    `,
        });

        let options1 = [1, 2];
        let options2 = [-10, 5];
        let values1: number[] = [];
        let values2: number[] = [];

        for (let [j, n] of options2.entries()) {
            for (let [i, m] of options1.entries()) {
                values1.push(m + n);
                values2.push(i + 1 + 2 * (j + 1));
            }
        }

        let pText = values1.map((v, i) => `${v} and ${values2[i]}`).join(", ");

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq(pText);
    });

    it("index into a nested repeatForSequence from outside a block", async () => {
        // The `extend` of a component sitting directly in the document is
        // resolved before the inner repeat has expanded, so its resolution has
        // to be redone once that repeat supplies index resolutions. The same
        // references written as child content, or inside a `<p>`, are resolved
        // after the expansion and were already correct.
        //
        // The `<p>` around the repeats is load-bearing, so don't "simplify" it
        // away: with the repeats at the top level of the document, every form
        // below resolves correctly even with the bug present. Any element around
        // them will do — `<section>` reproduces it too.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p><repeatForSequence from="1" to="3" valueName="i" name="a">
      <repeatForSequence from="1" to="3" valueName="j" name="b">
        <number name="c">$i + 3$j</number>
      </repeatForSequence>
    </repeatForSequence></p>

    <number name="n1" extend="$a[2][3]" />
    <number name="n2" extend="$a[2].b[3]" />
    <number name="n3" extend="$a[2][3].c" />
    <number name="n4" extend="$a[2].b[3].c" />
    <number name="n5">$a[2][3]</number>
    <number name="n6">$a[2].b[3]</number>
    <number name="n7">$a[2][3].c</number>
    <number name="n8">$a[2].b[3].c</number>
    <p name="p1">$a[2][3]</p>
    <p name="p2">$a[2].b[3]</p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        // Collected into one object so a failure names every form that broke,
        // not just the first.
        let values: Record<string, unknown> = {};
        for (let i = 1; i <= 8; i++) {
            let name = `n${i}`;
            values[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.value;
        }
        for (let name of ["p1", "p2"]) {
            values[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.text;
        }

        // Every form names the same number: $i + 3$j at i=2, j=3.
        expect(values).toEqual({
            n1: 11,
            n2: 11,
            n3: 11,
            n4: 11,
            n5: 11,
            n6: 11,
            n7: 11,
            n8: 11,
            p1: "11",
            p2: "11",
        });
    });

    it(
        "three nested repeatForSequences with graphs and copied",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <repeatForSequence name="repeat1" from="-10" to="5" step="15" valueName="n" indexName="k">
      <graph>
        <repeatForSequence from="-5" to="5" step="10" valueName="m" indexName="j">
          <repeatForSequence from="1" to="2" valueName="l" indexName="i">
              <point>($l+$n, $m)</point><point>($i+2*$k, $j)</point>
            </repeatForSequence>
        </repeatForSequence>
      </graph>
    </repeatForSequence>
    <repeatForSequence extend="$repeat1" name="repeatCopy" />
    `,
            });

            let options1 = [1, 2];
            let options2 = [-5, 5];
            let options3 = [-10, 5];

            let point1sByGraph: number[][][] = [];
            let point2sByGraph: number[][][] = [];

            for (let [k, n] of options3.entries()) {
                point1sByGraph.push([]);
                point2sByGraph.push([]);
                for (let [j, m] of options2.entries()) {
                    for (let [i, l] of options1.entries()) {
                        point1sByGraph[k].push([l + n, m]);
                        point2sByGraph[k].push([i + 1 + 2 * (k + 1), j + 1]);
                    }
                }
            }

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            async function checkRepeat(repeatName: string) {
                let graphIndices = stateVariables[
                    await resolvePathToNodeIdx(repeatName)
                ].replacements!.map(
                    (x) =>
                        stateVariables[x.componentIdx].replacements![0]
                            .componentIdx,
                );

                expect(graphIndices.length).eq(2);

                for (let [graphNum, graphIdx] of graphIndices.entries()) {
                    let point1IndicesForGraph: string[] = [];
                    let point2IndicesForGraph: string[] = [];

                    let allPointIndices = stateVariables[
                        graphIdx
                    ].activeChildren.map((x) => x.componentIdx);

                    expect(allPointIndices.length).eq(8);

                    for (let [
                        pointInd,
                        pointIdx,
                    ] of allPointIndices.entries()) {
                        if (pointInd % 2 === 0) {
                            point1IndicesForGraph.push(pointIdx);
                        } else {
                            point2IndicesForGraph.push(pointIdx);
                        }
                    }

                    for (let [ind, val] of point1sByGraph[graphNum].entries()) {
                        let componentIdx = point1IndicesForGraph[ind];
                        expect(
                            stateVariables[componentIdx].stateValues.xs.map(
                                (x: any) => x.tree,
                            ),
                        ).eqls(val);
                    }
                    for (let [ind, val] of point2sByGraph[graphNum].entries()) {
                        let componentIdx = point2IndicesForGraph[ind];
                        expect(
                            stateVariables[componentIdx].stateValues.xs.map(
                                (x: any) => x.tree,
                            ),
                        ).eqls(val);
                    }
                }
            }

            await checkRepeat("repeat1");
            await checkRepeat("repeatCopy");
        },
    );

    // XXX: this test exposes a new flaw, where one gets errors of the form:
    // Attempting to set value of stateVariable extendedComponent of [n] while it is still unresolved!
    it.skip(
        "three nested repeats with graphs and referenced coords",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <repeatForSequence  from="-10" to="5" step="15" name="r1" valueName="n">
      <graph name="graph1">
        <repeatForSequence from="-5" to="5" step="10" name="r2" valueName="m">
            <repeatForSequence from="1" to="2" name="r3" valueName="l">
                <point name="A">($l+$n, $m)</point>
            </repeatForSequence>
        </repeatForSequence>
      </graph>
    </repeatForSequence>
    <coords name="c1" extend="$r1[1].r2[1].r3[1].A" />
    <coords name="c2" extend="$r1[1].r2[1].r3[2].A" />
    <coords name="c3" extend="$r1[1].r2[2].r3[1].A" />
    <coords name="c4" extend="$r1[1].r2[2].r3[2].A" />
    <coords name="c5" extend="$r1[2].r2[1].r3[1].A" />
    <coords name="c6" extend="$r1[2].r2[1].r3[2].A" />
    <coords name="c7" extend="$r1[2].r2[2].r3[1].A" />
    <coords name="c8" extend="$r1[2].r2[2].r3[2].A" />
    `,
            });

            let options1 = [-10, 5];
            let options2 = [-5, 5];
            let options3 = [1, 2];

            let pointsByRepeat: number[][][][] = [];

            for (let [k, n] of options1.entries()) {
                pointsByRepeat.push([]);
                for (let [j, m] of options2.entries()) {
                    pointsByRepeat[k].push([]);
                    for (let [i, l] of options3.entries()) {
                        pointsByRepeat[k][j].push([l + n, m]);
                    }
                }
            }

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const r1 = await resolvePathToNodeIdx("r1");

            const group1 = stateVariables[r1].replacements![0].componentIdx;
            const group2 = stateVariables[r1].replacements![1].componentIdx;

            const graph1 = stateVariables[group1].replacements![0].componentIdx;
            const graph2 = stateVariables[group2].replacements![0].componentIdx;

            expect(
                stateVariables[graph1].stateValues.graphicalDescendants.length,
            ).eq(4);
            expect(
                stateVariables[graph2].stateValues.graphicalDescendants.length,
            ).eq(4);

            // let cName = ["c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9"]
            let cNames = ["c8", "c7", "c6", "c5", "c4", "c3", "c2", "c1"];

            for (let i1 = 0; i1 < 2; i1++) {
                for (let i2 = 0; i2 < 2; i2++) {
                    for (let i3 = 0; i3 < 2; i3++) {
                        const pointIdx = await resolvePathToNodeIdx(
                            `r1[${i1 + 1}].r2[${i2 + 1}].r3[${i3 + 1}].A`,
                        );

                        expect(
                            stateVariables[pointIdx].stateValues.xs.map(
                                (x: any) => x.tree,
                            ),
                        ).eqls(pointsByRepeat[i1][i2][i3]);

                        let cIdx = await resolvePathToNodeIdx(cNames.pop()!);

                        expect(
                            stateVariables[cIdx!].stateValues.value.tree,
                        ).eqls(["vector", ...pointsByRepeat[i1][i2][i3]]);
                    }
                }
            }
        },
    );

    it("repeatForSequence with copies", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p1"><repeatForSequence name="repeat1" from="3" to="4" valueName="n" indexName="j">
    <math simplify>
        <number extend="$n" name="b" /> + <number extend="$j" name="i" /> + $a 
        + <math name="q">z</math> + $q + $b +$i
      </math> and <math>x</math>
    </repeatForSequence></p>
    <math name="a">x</math>
    <p name="p2">$repeat1</p>
    `,
        });

        let texts: string[] = [];
        for (let [n, j] of [
            [3, 1],
            [4, 2],
        ]) {
            let b = n;
            let i = j;
            let constant = n + j + b + i;
            texts.push(`x + 2 z + ${constant} and x`);
        }

        let pText = texts.join(", ");

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq(pText);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq(pText);
    });

    it("repeatForSequence with copies, extended dynamically", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <number name="length">1</number>
    <p name="p1"><repeatForSequence name="repeat1" from="3" length="$length" valueName="n" indexName="j">
    <math simplify>
        <number extend="$n" name="b" /> + <number extend="$j" name="i" /> + $a 
        + <math name="q">z</math> + $q + $b +$i
      </math> and <math>x</math>
    </repeatForSequence></p>
    <math name="a">x</math>
    <p name="p2">$repeat1</p>
    <p name="p3" extend="$p2" />

    <updateValue name="uv" target="$length" newValue="2$length"  >
      <label>double</label>
    </updateValue>
    `,
        });

        function textForLength(length: number) {
            let sources = [...Array(length).keys()].map((v) => [v + 3, v + 1]);

            let texts: string[] = [];
            for (let [n, j] of sources) {
                let b = n;
                let i = j;
                let constant = n + j + b + i;
                texts.push(`x + 2 z + ${constant} and x`);
            }

            return texts.join(", ");
        }

        let pText = textForLength(1);

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq(pText);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq(pText);
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq(pText);

        // Double the length then test again
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv"),
            core,
        });

        pText = textForLength(2);
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq(pText);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq(pText);
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq(pText);

        // Double the length again then test one more time
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv"),
            core,
        });

        pText = textForLength(4);
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq(pText);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq(pText);
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq(pText);
    });

    it("repeatForSequence copying value from other repeat", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <repeatForSequence name="r1" from="1" to="3" valueName="n">
      <math name="math">($n, $r2[3].n2)</math>
    </repeatForSequence>
    <repeatForSequence name="r2" from="4" to="6" valueName="n">
      <math name="math">sin(<number extend="$n" name="n2" />)</math>
    </repeatForSequence>
    `,
        });

        let e_n2 = 6;

        let maths1 = [1, 2, 3].map((n) => `(${n}, ${e_n2})`);
        let maths2 = [4, 5, 6].map((n) => `sin(${n})`);
        let names1 = ["r1[1].math", "r1[2].math", "r1[3].math"];
        let names2 = ["r2[1].math", "r2[2].math", "r2[3].math"];

        let stateVariables = await core.returnAllStateVariables(false, true);

        for (let i = 0; i < 3; i++) {
            expect(
                stateVariables[await resolvePathToNodeIdx(names1[i])]
                    .stateValues.text,
            ).eq(maths1[i]);

            expect(
                stateVariables[await resolvePathToNodeIdx(names2[i])]
                    .stateValues.text,
            ).eq(maths2[i]);
        }
    });

    it("repeatForSequence length depending on other repeat", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    
    <p name="p"><repeatForSequence from="1" to="3" valueName="b"><repeatForSequence from="1" to="$b" valueName="a">
            <math>($a, $b)</math>
        </repeatForSequence>
    </repeatForSequence></p>
    `,
        });

        let texts: string[] = [];

        for (let b of [1, 2, 3]) {
            for (let a of [...Array(b).keys()].map((v) => v + 1)) {
                texts.push(`(${a}, ${b})`);
            }
        }

        let pText = texts.join(", ");

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq(pText);
    });

    it(
        "repeatForSequence begins zero length, copied multiple times",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p1"><repeatForSequence name="repeat1" from="$sequenceFrom" to="$sequenceTo" length="$sequenceCount" valueName="n">
        <math simplify>$n^2</math>
    </repeatForSequence></p>

    <mathInput name="sequenceFrom" prefill="1"/>
    <mathInput name="sequenceTo" prefill="2"/>
    <mathInput name="sequenceCount" prefill="0"/>
    
    <p name="p2"><repeatForSequence extend="$repeat1" name="copyRepeat2" /></p>
    <p name="p3">$copyRepeat2</p>

    <p extend="$p1" name="p4" />
    <p extend="$p4" name="p5" />
    <p extend="$p5" name="p6" />

    `,
            });

            async function check_items(
                from: number,
                to: number,
                count: number,
            ) {
                let step = (to - from) / (count - 1);

                let maths: number[] = [];
                for (let i = 0; i < count; i++) {
                    let n = from + (i ? i * step : 0);
                    maths.push(n ** 2);
                }

                let pText = maths.join(", ");

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (let i = 1; i <= 6; i++) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`p${i}`)]
                            .stateValues.text,
                    ).eq(pText);
                }
            }

            // At beginning, nothing shown
            let from = 1,
                to = 2,
                count = 0;
            await check_items(from, to, count);

            // make sequence length 1
            count = 1;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceCount"),
                core,
            });
            await check_items(from, to, count);

            // make sequence length 0 again
            count = 0;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceCount"),
                core,
            });
            await check_items(from, to, count);

            // make sequence length 2
            count = 2;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceCount"),
                core,
            });
            await check_items(from, to, count);

            // change limits
            from = 3;
            to = 5;
            await updateMathInputValue({
                latex: from.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceFrom"),
                core,
            });
            await updateMathInputValue({
                latex: to.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceTo"),
                core,
            });
            await check_items(from, to, count);

            // make sequence length 0 again
            count = 0;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceCount"),
                core,
            });
            await check_items(from, to, count);

            // make sequence length 3
            count = 3;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceCount"),
                core,
            });
            await check_items(from, to, count);
        },
    );

    it(
        "repeatForSequence with seemingly circular dependence",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <repeatForSequence from="2" to="4"  valueName="n" name="repeat">
        <point name="P1">
            ($q$n^2,
            $P2.x)
          </point><point name="P2">
            ($r$n,
            $P1.x)
          </point>
      </repeatForSequence>
    </graph>
    <math name="q">1</math>
    <math name="r">1</math>
    <coords name="c1" extend="$repeat[1].P1.coords" />
    <coords name="c2" extend="$repeat[1].P2.coords" />
    <coords name="c3" extend="$repeat[2].P1.coords" />
    <coords name="c4" extend="$repeat[2].P2.coords" />
    <coords name="c5" extend="$repeat[3].P1.coords" />
    <coords name="c6" extend="$repeat[3].P2.coords" />
    `,
            });

            function points_from_pars(q: number, r: number) {
                let P1s: number[][] = [];
                let P2s: number[][] = [];

                for (let n = 2; n <= 4; n++) {
                    let P1x = q * n ** 2;
                    let P2x = r * n;

                    P1s.push(rnd([P1x, P2x]));
                    P2s.push(rnd([P2x, P1x]));
                }

                return { P1s, P2s };
            }

            /**
             * Round numerical components of `vec` to 12 digits.
             *
             * Used to eliminate differences due to round off error
             */
            function rnd(vec: any[]) {
                return vec.map((v) =>
                    Number.isFinite(v) ? Math.round(v * 1e12) / 1e12 : v,
                );
            }

            async function check_items(q: number, r: number) {
                let { P1s, P2s } = points_from_pars(q, r);

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                for (let ind = 0; ind < 3; ind++) {
                    const p1 = await resolvePathToNodeIdx(
                        `repeat[${ind + 1}].P1`,
                    );
                    const p2 = await resolvePathToNodeIdx(
                        `repeat[${ind + 1}].P2`,
                    );
                    expect(
                        rnd(
                            stateVariables[p1].stateValues.xs.map(
                                (x: any) => x.tree,
                            ),
                        ),
                    ).eqls(P1s[ind]);
                    expect(
                        rnd(
                            stateVariables[p2].stateValues.xs.map(
                                (x: any) => x.tree,
                            ),
                        ),
                    ).eqls(P2s[ind]);

                    expect(
                        rnd(
                            stateVariables[
                                await resolvePathToNodeIdx(`c${ind * 2 + 1}`)
                            ].stateValues.value.tree,
                        ),
                    ).eqls(["vector", ...P1s[ind]]);
                    expect(
                        rnd(
                            stateVariables[
                                await resolvePathToNodeIdx(`c${ind * 2 + 2}`)
                            ].stateValues.value.tree,
                        ),
                    ).eqls(["vector", ...P2s[ind]]);
                }
            }

            let q = 1,
                r = 1;

            await check_items(q, r);

            // move point /a/P1
            r = 1.3;
            q = -2.1;

            let P1s = points_from_pars(q, r).P1s;

            await movePoint({
                componentIdx: await resolvePathToNodeIdx(`repeat[1].P1`),
                x: P1s[0][0],
                y: P1s[0][1],
                core,
            });
            await check_items(q, r);

            // move point /a/P2
            r = 0.7;
            q = 1.8;
            let P2s = points_from_pars(q, r).P2s;

            await movePoint({
                componentIdx: await resolvePathToNodeIdx(`repeat[1].P2`),
                x: P2s[0][0],
                y: P2s[0][1],
                core,
            });
            await check_items(q, r);

            // move point /b/P1
            r = -0.2;
            q = 0.3;
            P1s = points_from_pars(q, r).P1s;

            await movePoint({
                componentIdx: await resolvePathToNodeIdx(`repeat[2].P1`),
                x: P1s[1][0],
                y: P1s[1][1],
                core,
            });
            await check_items(q, r);

            // move point /b/P2
            r = 0.6;
            q = 0.35;
            P2s = points_from_pars(q, r).P2s;

            await movePoint({
                componentIdx: await resolvePathToNodeIdx(`repeat[2].P2`),
                x: P2s[1][0],
                y: P2s[1][1],
                core,
            });
            await check_items(q, r);

            // move point /c/P1
            r = -0.21;
            q = -0.46;
            P1s = points_from_pars(q, r).P1s;

            await movePoint({
                componentIdx: await resolvePathToNodeIdx(`repeat[3].P1`),
                x: P1s[2][0],
                y: P1s[2][1],
                core,
            });
            await check_items(q, r);

            // move point /c/P2
            r = 0.37;
            q = -0.73;
            P2s = points_from_pars(q, r).P2s;

            await movePoint({
                componentIdx: await resolvePathToNodeIdx(`repeat[3].P2`),
                x: P2s[2][0],
                y: P2s[2][1],
                core,
            });
            await check_items(q, r);
        },
    );

    it(
        "two repeatForSequences with mutual copies, begin zero length, copied multiple times",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph name="g1">
      <repeatForSequence name="repeat1" from="$sequenceFrom" to="$sequenceTo" length="$sequenceCount" valueName="n">
        <point name="P">
            (-$n, $n($repeat2[1].P.x))
          </point>
      </repeatForSequence>
      <repeatForSequence name="repeat2" from="$sequenceFrom" to="$sequenceTo" length="$sequenceCount" valueName="n">
        <point name="P">
            ($n, $n($repeat1[1].P.x))
          </point>
      </repeatForSequence>
    </graph>
    
    <mathInput name="sequenceFrom" prefill="1"/>
    <mathInput name="sequenceTo" prefill="2"/>
    <mathInput name="sequenceCount" prefill="0"/>
    
    <graph name="g2">
        <repeatForSequence name="copyRepeat1" extend="$repeat1" />
        <repeatForSequence name="copyRepeat2" extend="$repeat2" />
    </graph>
    <graph name="g3">
        <repeatForSequence name="copyRepeat1b" extend="$copyRepeat1" />
        <repeatForSequence name="copyRepeat2b" extend="$copyRepeat2" />
    </graph>
    
    <graph name="g4" extend="$g1" />
    `,
            });

            const g1 = await resolvePathToNodeIdx("g1");
            const g2 = await resolvePathToNodeIdx("g2");
            const g3 = await resolvePathToNodeIdx("g3");
            const g4 = await resolvePathToNodeIdx("g4");
            const gs = [g1, g2, g3, g4];

            async function check_items(
                from: number,
                to: number,
                count: number,
            ) {
                let a_Px = -from;
                let q_Px = from;

                let step = (to - from) / (count - 1);

                let points1: number[][] = [];
                let points2: number[][] = [];
                for (let i = 0; i < count; i++) {
                    let n = from + (i ? i * step : 0);
                    points1.push([-n, n * q_Px]);
                    points2.push([n, n * a_Px]);
                }

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[g1].stateValues.graphicalDescendants.length,
                ).eq(2 * count);
                expect(
                    stateVariables[g2].stateValues.graphicalDescendants.length,
                ).eq(2 * count);
                expect(
                    stateVariables[g3].stateValues.graphicalDescendants.length,
                ).eq(2 * count);
                expect(
                    stateVariables[g4].stateValues.graphicalDescendants.length,
                ).eq(2 * count);

                for (let i = 0; i < count; i++) {
                    for (let g of gs) {
                        const childA =
                            stateVariables[g].activeChildren[i].componentIdx;
                        expect(
                            stateVariables[childA].stateValues.xs.map(
                                (x: any) => x.tree,
                            ),
                        ).eqls(points1[i]);

                        const childB =
                            stateVariables[g].activeChildren[i + count]
                                .componentIdx;

                        expect(
                            stateVariables[childB].stateValues.xs.map(
                                (x: any) => x.tree,
                            ),
                        ).eqls(points2[i]);
                    }
                }
            }

            // At beginning, nothing shown
            let from = 1,
                to = 2,
                count = 0;
            await check_items(from, to, count);

            // make sequence length 1
            count = 1;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceCount"),
                core,
            });
            await check_items(from, to, count);

            // make sequence length 0 again
            count = 0;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceCount"),
                core,
            });
            await check_items(from, to, count);

            // make sequence length 2
            count = 2;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceCount"),
                core,
            });
            await check_items(from, to, count);

            // change limits
            from = 3;
            to = 5;
            await updateMathInputValue({
                latex: from.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceFrom"),
                core,
            });
            await updateMathInputValue({
                latex: to.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceTo"),
                core,
            });
            await check_items(from, to, count);

            // make sequence length 0 again
            count = 0;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceCount"),
                core,
            });
            await check_items(from, to, count);

            // make sequence length 3
            count = 3;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sequenceCount"),
                core,
            });
            await check_items(from, to, count);
        },
    );

    it("repeatForSequence points to adapt to math", async () => {
        // Note: the points of the repeatForSequence are read by math1 as
        // maths, one vector for each.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>Number of points: <mathInput name="number"/></p>
    <p>Step size: <mathInput name="step" /></p>
    
    <math name="math1">(
      <repeatForSequence from="2" length="$number" step="$step"  valueName="n">
        <point>($n, sin($n))</point>
      </repeatForSequence>
    )</math>
    `,
        });

        async function check_math_children(numPoints: number, step: number) {
            let from = 2;

            if (step === 0) {
                numPoints = 0;
            }

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            // The repeat is a list of its points (`RepeatPointList.js`),
            // which the math reads in brackets as a tuple of
            // vectors (D82); outside brackets it would be a mismatch
            // (D81 item 5).
            const value =
                stateVariables[await resolvePathToNodeIdx("math1")].stateValues
                    .value.tree;
            const items =
                numPoints === 0
                    ? []
                    : numPoints === 1
                      ? [value]
                      : value.slice(1);
            if (numPoints > 1) {
                expect(value[0]).eq("tuple");
            }
            expect(items.length).eq(numPoints);

            for (let i = 0; i < numPoints; i++) {
                let n = from + i * step;
                if (Number.isInteger(n)) {
                    expect(items[i]).eqls(["vector", n, ["apply", "sin", n]]);
                } else {
                    let val = items[i];
                    expect(val[0]).eq("vector");
                    expect(val[1]).eq(n);
                    expect(val[2]).closeTo(Math.sin(n), 1e14);
                }
            }
        }

        // use 0 as a stand-in for undefined
        let numPoints = 0;
        let step = 0;

        await check_math_children(numPoints, step);

        numPoints = 10;
        await updateMathInputValue({
            latex: numPoints.toString(),
            componentIdx: await resolvePathToNodeIdx("number"),
            core,
        });
        await check_math_children(numPoints, step);

        step = 1;
        await updateMathInputValue({
            latex: step.toString(),
            componentIdx: await resolvePathToNodeIdx("step"),
            core,
        });
        await check_math_children(numPoints, step);

        numPoints = 20;
        await updateMathInputValue({
            latex: numPoints.toString(),
            componentIdx: await resolvePathToNodeIdx("number"),
            core,
        });
        await check_math_children(numPoints, step);

        step = 0.5;
        await updateMathInputValue({
            latex: step.toString(),
            componentIdx: await resolvePathToNodeIdx("step"),
            core,
        });
        await check_math_children(numPoints, step);

        numPoints = 10;
        await updateMathInputValue({
            latex: numPoints.toString(),
            componentIdx: await resolvePathToNodeIdx("number"),
            core,
        });
        await check_math_children(numPoints, step);

        // use 0 as a stand-in for undefined
        step = 0;
        await updateMathInputValue({
            latex: "",
            componentIdx: await resolvePathToNodeIdx("step"),
            core,
        });
        await check_math_children(numPoints, step);

        numPoints = 5;
        await updateMathInputValue({
            latex: numPoints.toString(),
            componentIdx: await resolvePathToNodeIdx("number"),
            core,
        });
        await check_math_children(numPoints, step);

        step = -3;
        await updateMathInputValue({
            latex: step.toString(),
            componentIdx: await resolvePathToNodeIdx("step"),
            core,
        });
        await check_math_children(numPoints, step);
    });

    it(
        "cannot override fixed of source index",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <repeatForSequence name="r1" length="2" type="text" indexName="i">
        <integer extend="$i" name="ind" />
        <mathInput name="mi">$ind</mathInput>
    </repeatForSequence>
    <repeatForSequence name="r2" length="2" type="text" indexName="i">
        <integer extend="$i" name="ind" fixed="false" />
        <mathInput name="mi">$ind</mathInput>
    </repeatForSequence>


    `,
            });

            const r1 = await resolvePathToNodeIdx("r1");
            const r2 = await resolvePathToNodeIdx("r2");

            async function check_items(
                a: number,
                b: number,
                c: number,
                d: number,
            ) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[await resolvePathToNodeIdx("r1[1].ind")]
                        .stateValues.value,
                ).eqls(a);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r1[2].ind")]
                        .stateValues.value,
                ).eqls(b);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r2[1].ind")]
                        .stateValues.value,
                ).eqls(c);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r2[2].ind")]
                        .stateValues.value,
                ).eqls(d);
            }

            async function set_items(
                a: string,
                b: string,
                c: string,
                d: string,
            ) {
                await updateMathInputValue({
                    latex: a,
                    componentIdx: await resolvePathToNodeIdx("r1[1].mi"),
                    core,
                });
                await updateMathInputValue({
                    latex: b,
                    componentIdx: await resolvePathToNodeIdx("r1[2].mi"),
                    core,
                });
                await updateMathInputValue({
                    latex: c,
                    componentIdx: await resolvePathToNodeIdx("r2[1].mi"),
                    core,
                });
                await updateMathInputValue({
                    latex: d,
                    componentIdx: await resolvePathToNodeIdx("r2[2].mi"),
                    core,
                });
            }

            await check_items(1, 2, 1, 2);

            await set_items("3", "4", "5", "6");
            await check_items(1, 2, 1, 2);

            await set_items("x", "x", "x", "x");
            await check_items(1, 2, 1, 2);

            await set_items("7", "8", "9", "10");
            await check_items(1, 2, 1, 2);
        },
    );

    it(
        "repeatForSequence hides dynamically",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name='h1' prefill="false" >
      <label>Hide first repeat</label>
    </booleanInput>
    <booleanInput name='h2' prefill="true" >
      <label>Hide second repeat</label>
    </booleanInput>
    <p>Length of repeat 1: <mathInput name="n1" prefill="4" /></p>
    <p>Length of repeat 2: <mathInput name="n2" prefill="4" /></p>

    <p name="m1">repeat 1: <repeatForSequence hide="$h1" length="$n1" valueName="a">
        hi$a
    </repeatForSequence></p>
    <p name="m2">repeat 2: <repeatForSequence hide="$h2" length="$n2" valueName="a">
        hi$a
    </repeatForSequence></p>
    `,
            });

            async function check_items(
                h1: boolean,
                h2: boolean,
                n1: number,
                n2: number,
            ) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                if (h1) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx("m1")]
                            .stateValues.text,
                    ).eq("repeat 1: ");
                } else {
                    let m1text =
                        "repeat 1: " +
                        [...Array(n1).keys()]
                            .map((v) => `hi${v + 1}`)
                            .join(", ");
                    expect(
                        stateVariables[await resolvePathToNodeIdx("m1")]
                            .stateValues.text,
                    ).eq(m1text);
                }

                if (h2) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx("m2")]
                            .stateValues.text,
                    ).eq("repeat 2: ");
                } else {
                    let m2text =
                        "repeat 2: " +
                        [...Array(n2).keys()]
                            .map((v) => `hi${v + 1}`)
                            .join(", ");
                    expect(
                        stateVariables[await resolvePathToNodeIdx("m2")]
                            .stateValues.text,
                    ).eq(m2text);
                }
            }

            async function set_ns(n1: number, n2: number) {
                await updateMathInputValue({
                    latex: n1.toString(),
                    componentIdx: await resolvePathToNodeIdx("n1"),
                    core,
                });
                await updateMathInputValue({
                    latex: n2.toString(),
                    componentIdx: await resolvePathToNodeIdx("n2"),
                    core,
                });
            }

            async function set_hs(h1: boolean, h2: boolean) {
                await updateBooleanInputValue({
                    boolean: h1,
                    componentIdx: await resolvePathToNodeIdx("h1"),
                    core,
                });
                await updateBooleanInputValue({
                    boolean: h2,
                    componentIdx: await resolvePathToNodeIdx("h2"),
                    core,
                });
            }

            let h1 = false,
                h2 = true,
                n1 = 4,
                n2 = 4;

            await check_items(h1, h2, n1, n2);

            n1 = 6;
            n2 = 6;
            await set_ns(n1, n2);
            await check_items(h1, h2, n1, n2);

            h1 = true;
            h2 = false;
            await set_hs(h1, h2);
            await check_items(h1, h2, n1, n2);

            n1 = 8;
            n2 = 8;
            await set_ns(n1, n2);
            await check_items(h1, h2, n1, n2);

            h1 = false;
            h2 = true;
            await set_hs(h1, h2);
            await check_items(h1, h2, n1, n2);

            n1 = 3;
            n2 = 3;
            await set_ns(n1, n2);
            await check_items(h1, h2, n1, n2);

            h1 = true;
            h2 = false;
            await set_hs(h1, h2);
            await check_items(h1, h2, n1, n2);

            n1 = 4;
            n2 = 4;
            await set_ns(n1, n2);
            await check_items(h1, h2, n1, n2);
        },
    );

    it(
        "copied repeatForSequence updates correctly",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p>n: <mathInput name="n" prefill="0" /></p>
    <repeatForSequence length="$n" name="r" valueName="v">
        <p>$v + $v = <answer name="ans">2$v</answer></p>
    </repeatForSequence>
    <repeatForSequence copy="$r" name="r2" />`,
            });

            async function check_items(n: number) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[await resolvePathToNodeIdx("n")].stateValues
                        .value.tree,
                ).eq(n);

                for (let i = 1; i <= n; i++) {
                    const ansIdx = await resolvePathToNodeIdx(`r[${i}].ans`);
                    const mathInputIdx =
                        stateVariables[ansIdx].activeChildren[0].componentIdx;

                    expect(
                        stateVariables[mathInputIdx].stateValues.value.tree,
                    ).eq(2 * i);
                    expect(
                        stateVariables[ansIdx].stateValues.creditAchieved,
                    ).eq(1);
                    expect(stateVariables[ansIdx].stateValues.justSubmitted).eq(
                        true,
                    );
                    expect(
                        stateVariables[ansIdx].stateValues.showCorrectness,
                    ).eq(true);

                    const ans2Idx = await resolvePathToNodeIdx(`r2[${i}].ans`);
                    const mathInput2Idx =
                        stateVariables[ans2Idx].activeChildren[0].componentIdx;
                    expect(
                        stateVariables[mathInput2Idx].stateValues.value.tree,
                    ).eq(3 * i);
                    expect(
                        stateVariables[ans2Idx].stateValues.creditAchieved,
                    ).eq(0);
                    expect(
                        stateVariables[ans2Idx].stateValues.justSubmitted,
                    ).eq(true);
                    expect(
                        stateVariables[ans2Idx].stateValues.showCorrectness,
                    ).eq(true);
                }
            }

            await check_items(0);
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const ans11Idx = await resolvePathToNodeIdx(`r[1].ans`);
            const mathInput11Idx =
                stateVariables[ans11Idx].activeChildren[0].componentIdx;
            await updateMathInputValue({
                latex: "2",
                componentIdx: mathInput11Idx,
                core,
            });
            await submitAnswer({
                componentIdx: ans11Idx,
                core,
            });

            const ans21Idx = await resolvePathToNodeIdx(`r2[1].ans`);
            const mathInput21Idx =
                stateVariables[ans21Idx].activeChildren[0].componentIdx;
            await updateMathInputValue({
                latex: "3",
                componentIdx: mathInput21Idx,
                core,
            });
            await submitAnswer({
                componentIdx: ans21Idx,
                core,
            });

            await check_items(1);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            const ans12Idx = await resolvePathToNodeIdx(`r[2].ans`);
            const mathInput12Idx =
                stateVariables[ans12Idx].activeChildren[0].componentIdx;
            await updateMathInputValue({
                latex: "4",
                componentIdx: mathInput12Idx,
                core,
            });
            await submitAnswer({
                componentIdx: ans12Idx,
                core,
            });

            const ans22Idx = await resolvePathToNodeIdx(`r2[2].ans`);
            const mathInput22Idx =
                stateVariables[ans22Idx].activeChildren[0].componentIdx;
            await updateMathInputValue({
                latex: "6",
                componentIdx: mathInput22Idx,
                core,
            });
            await submitAnswer({
                componentIdx: ans22Idx,
                core,
            });
            await check_items(2);
        },
    );

    it("children written inside a copy of a repeatForSequence are added to each iteration", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <repeatForSequence from="1" to="2" valueName="v" name="r"><number>$v</number></repeatForSequence>
    <repeatForSequence from="1" to="2" name="rNoValueName"><number>7</number></repeatForSequence>
    <p name="p1"><repeatForSequence copy="$r" name="r1"><text>x</text></repeatForSequence></p>
    <p name="p2"><repeatForSequence copy="$rNoValueName"><text>x</text></repeatForSequence></p>
    <p name="p3"><repeatForSequence copy="$r" to="3"><text>x</text></repeatForSequence></p>
    <p name="p4"><repeatForSequence copy="$r1"><text>y</text></repeatForSequence></p>
    <p name="p5"><repeatForSequence copy="$r" /></p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("1x, 2x");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("7x, 7x");
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq("1x, 2x, 3x");
        expect(
            stateVariables[await resolvePathToNodeIdx("p4")].stateValues.text,
        ).eq("1xy, 2xy");
        expect(
            stateVariables[await resolvePathToNodeIdx("p5")].stateValues.text,
        ).eq("1, 2");
    });

    it("a copyWithState of a repeatForSequence with added children starts from the source's state", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="n" prefill="0" />
    <graph description="source">
        <repeatForSequence from="1" to="2" name="r"><point name="P">(1,1)</point></repeatForSequence>
    </graph>
    <repeatForSequence length="$n" name="outer">
        <graph description="copy">
            <repeatForSequence copyWithState="$r" name="r2"><point name="Q">(5,5)</point></repeatForSequence>
        </graph>
    </repeatForSequence>
    `,
        });

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("r[1].P"),
            x: 3,
            y: 4,
            core,
        });
        // The copy is made only now, after the point moved.
        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        function coords(name: number) {
            return stateVariables[name].stateValues.xs.map(
                (x: { tree: number }) => x.tree,
            );
        }

        expect(coords(await resolvePathToNodeIdx("r[1].P"))).eqls([3, 4]);
        expect(coords(await resolvePathToNodeIdx("outer[1].r2[1].P"))).eqls([
            3, 4,
        ]);
        expect(coords(await resolvePathToNodeIdx("outer[1].r2[2].P"))).eqls([
            1, 1,
        ]);
        expect(coords(await resolvePathToNodeIdx("outer[1].r2[1].Q"))).eqls([
            5, 5,
        ]);
        expect(coords(await resolvePathToNodeIdx("outer[1].r2[2].Q"))).eqls([
            5, 5,
        ]);
    });

    it(
        "repeatForSequence remaps extend indices of all attributes",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<module name="mod">
    <moduleAttributes>
        <number name="num">1</number>
    </moduleAttributes>
    <number name="num2" extend="$num" />
</module>

<repeatForSequence length="1" from="5" valueName="v" name="r">
    <module copy="$mod" num="$v" name="mod2" />
    <ref to="$v" name="ref">hmm</ref>
</repeatForSequence>`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx(`r[1].mod2.num2`)]
                    .stateValues.value,
            ).eq(5);
            expect(
                stateVariables[await resolvePathToNodeIdx(`r[1].ref`)]
                    .stateValues.targetComponent.componentType,
            ).eq("number");
        },
    );

    function create_as_list_template(inner_content: string) {
        return `
      <p name="pdefault">
        <repeatForSequence name="default" valueName="v">
            ${inner_content}
        </repeatForSequence>
      </p>
      <p name="pnocommas">
        <repeatForSequence name="nocommas" asList="false" valueName="v">
            ${inner_content}
        </repeatForSequence>
      </p>
      <p name="pwithcommas">
        <repeatForSequence name="withcommas" asList valueName="v">
            ${inner_content}
        </repeatForSequence>
      </p>
      <p name="pdefault2">$default</p>
      <p name="pnocommas2">$nocommas</p>
      <p name="pwithcommas2">$withcommas</p>
      <p name="pnocommas3"><repeatForSequence extend="$default" asList="false" /></p>
      <p name="pnocommas3a"><repeatForSequence extend="$withcommas" asList="false" /></p>
      <p name="pwithcommas3"><repeatForSequence extend="$nocommas" asList="true" /></p>
      <p name="pdefault4" extend="$pdefault" />
      <p name="pnocommas4" extend="$pnocommas" />
      <p name="pwithcommas4" extend="$pwithcommas" />
      <p name="pdefault5" extend="$pdefault2" />
      <p name="pnocommas5" extend="$pnocommas2" />
      <p name="pwithcommas5" extend="$pwithcommas2" />
      <p name="pnocommas6" extend="$pnocommas3" />
      <p name="pnocommas6a" extend="$pnocommas3a" />
      <p name="pwithcommas6" extend="$pwithcommas3" />
    `;
    }

    async function test_as_list_maps(
        core: PublicDoenetMLCore,
        items: string[],
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        let pTextCommas = items.join(", ");
        let pTextNoCommas = items.join("");

        let commaNames = [
            "pdefault",
            "pwithcommas",
            "pdefault2",
            "pwithcommas2",
            "pwithcommas3",
            "pdefault4",
            "pwithcommas4",
            "pdefault5",
            "pwithcommas5",
            "pwithcommas6",
        ];
        let noCommaNames = [
            "pnocommas",
            "pnocommas2",
            "pnocommas3",
            "pnocommas3a",
            "pnocommas4",
            "pnocommas5",
            "pnocommas6",
            "pnocommas6a",
        ];

        const stateVariables = await core.returnAllStateVariables(false, true);

        for (let name of commaNames) {
            // Note: we do not remove whitespace that has a following commas,
            // as we want to test that the whitespace before a comma is removed.

            expect(
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.text
                    .replace(/\s+(?!,)/g, " ")
                    .trim(),
            ).eq(pTextCommas);
        }
        for (let name of noCommaNames) {
            expect(
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.text
                    .replace(/\s+(?!,)/g, " ")
                    .trim(),
            ).eq(pTextNoCommas);
        }
    }

    it("repeat displays as list by default, single number in template", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: create_as_list_template(`<number>$v^2</number>`),
        });

        let numbers = [...Array(10).keys()].map((v) => String((v + 1) ** 2));

        await test_as_list_maps(core, numbers, resolvePathToNodeIdx);
    });

    it("repeat displays as list by default, number and string in template", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: create_as_list_template(`
            <number>$v^2</number>
            x`),
        });

        let numbers = [...Array(10).keys()].map(
            (v) => String((v + 1) ** 2) + " x",
        );

        await test_as_list_maps(core, numbers, resolvePathToNodeIdx);
    });

    it("repeat displays as list by default, number, string and math in template", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: create_as_list_template(`
            <number>$v^2</number>
            <math>x</math>`),
        });

        let numbers = [...Array(10).keys()].map(
            (v) => String((v + 1) ** 2) + " x",
        );

        await test_as_list_maps(core, numbers, resolvePathToNodeIdx);
    });

    it("repeat will display as list even if if has non-inline components with canBeInList set", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <p name="p1"><repeatForSequence to="3" valueName="v">
        <point>($v, $v^2)</point>
      </repeatForSequence></p>
      <p name="p2"><repeatForSequence to="3" valueName="v">
        <vector>($v, $v^2)</vector>
      </repeatForSequence></p>
      <p name="p3"><repeatForSequence to="3" valueName="v">
        <line>y=$v</line>
      </repeatForSequence></p>
      <p name="p4"><repeatForSequence to="3" valueName="v">
        <angle>2$v</angle>
      </repeatForSequence></p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("(1, 1), (2, 4), (3, 9)");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("(1, 1), (2, 4), (3, 9)");
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq("y = 1, y = 2, y = 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("p4")].stateValues.text,
        ).eq("2, 4, 6");
    });

    it("isResponse", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <repeatForSequence isResponse valueName="v" length="2" name="r">
        <p name="p">hi $v</p>
    </repeatForSequence>
    <repeatForSequence valueName="v" length="2" name="r2">
        <p name="p">hi $v</p>
    </repeatForSequence>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("r[1].p")].stateValues
                .text,
        ).eq("hi 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("r[2].p")].stateValues
                .text,
        ).eq("hi 2");
        expect(
            stateVariables[await resolvePathToNodeIdx("r[1].p")].stateValues
                .isResponse,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("r[2].p")].stateValues
                .isResponse,
        ).eq(true);

        expect(
            stateVariables[await resolvePathToNodeIdx("r2[1].p")].stateValues
                .text,
        ).eq("hi 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("r2[2].p")].stateValues
                .text,
        ).eq("hi 2");
        expect(
            stateVariables[await resolvePathToNodeIdx("r2[1].p")].stateValues
                .isResponse,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("r2[2].p")].stateValues
                .isResponse,
        ).eq(false);
    });

    it("restore state with answers", { tags: ["internal"] }, async () => {
        const doenetML = `
    <p>n: <mathInput name="n" prefill="0" /></p>
    <repeatForSequence valueName="v" length="$n" name="r">
        <p name="p">$v + $v = <answer name="ans">2$v</answer></p>
    </repeatForSequence>
    `;

        async function check_items(count: number, answers: number[]) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value.tree,
            ).eq(count);

            for (let i = 0; i < count; i++) {
                const pIdx = await resolvePathToNodeIdx(`r[${i + 1}].p`);
                const ansIdx = await resolvePathToNodeIdx(`r[${i + 1}].ans`);
                const mathInputIdx =
                    stateVariables[ansIdx].activeChildren[0].componentIdx;

                expect(stateVariables[pIdx].stateValues.text.trim()).eq(
                    `${i + 1} + ${i + 1} =`,
                );

                expect(stateVariables[mathInputIdx].stateValues.value.tree).eq(
                    answers[i],
                );

                expect(stateVariables[ansIdx].stateValues.creditAchieved).eq(1);
                expect(stateVariables[ansIdx].stateValues.justSubmitted).eq(
                    true,
                );
            }
        }

        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });

        await check_items(0, []);

        // set to length 1 and submit correct answer
        let count = 1;
        await updateMathInputValue({
            latex: count.toString(),
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        const ansIdx1 = await resolvePathToNodeIdx(`r[1].ans`);
        const mathInputIdx1 =
            stateVariables[ansIdx1].activeChildren[0].componentIdx;

        await updateMathInputValue({
            latex: "2",
            componentIdx: mathInputIdx1,
            core,
        });

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("r[1].ans"),
            core,
        });
        await check_items(1, [2]);

        // set to length 2 and submit correct answers
        count = 2;
        await updateMathInputValue({
            latex: count.toString(),
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        const ansIdx2 = await resolvePathToNodeIdx(`r[2].ans`);
        const mathInputIdx2 =
            stateVariables[ansIdx2].activeChildren[0].componentIdx;

        await updateMathInputValue({
            latex: "4",
            componentIdx: mathInputIdx2,
            core,
        });

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("r[2].ans"),
            core,
        });
        await check_items(2, [2, 4]);

        const endingState = scoreState.state;

        // reload with saved state
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            initialState: endingState,
        }));

        await check_items(2, [2, 4]);
    });

    it(
        "restore state with answers, extended",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <section name="sec1">
    <p>n: <mathInput name="n" prefill="0" /></p>
    <repeatForSequence valueName="v" length="$n" name="r">
        <p name="p">$v + $v = <answer name="ans">2$v</answer></p>
    </repeatForSequence>
    </section>
    <section name="sec2">
        <repeatForSequence extend="$sec1.r" name="r" />
    </section>
    <section name="sec3" extend="$sec1" />
    <section name="sec4" extend="$sec2" />
    
    
    `;

            async function check_items(count: number, answers: number[]) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[await resolvePathToNodeIdx("n")].stateValues
                        .value.tree,
                ).eq(count);

                for (let i = 0; i < count; i++) {
                    for (let j = 1; j <= 4; j++) {
                        const pIdx = await resolvePathToNodeIdx(
                            `sec${j}.r[${i + 1}].p`,
                        );
                        const ansIdx = await resolvePathToNodeIdx(
                            `sec${j}.r[${i + 1}].ans`,
                        );
                        const mathInputIdx =
                            stateVariables[ansIdx].activeChildren[0]
                                .componentIdx;

                        expect(stateVariables[pIdx].stateValues.text.trim()).eq(
                            `${i + 1} + ${i + 1} =`,
                        );

                        expect(
                            stateVariables[mathInputIdx].stateValues.value.tree,
                        ).eq(answers[i]);

                        expect(
                            stateVariables[ansIdx].stateValues.creditAchieved,
                        ).eq(1);
                        expect(
                            stateVariables[ansIdx].stateValues.justSubmitted,
                        ).eq(true);
                    }
                }
            }

            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });

            await check_items(0, []);

            // set to length 1 and submit correct answer
            let count = 1;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const ansIdx1 = await resolvePathToNodeIdx(`sec1.r[1].ans`);
            const mathInputIdx1 =
                stateVariables[ansIdx1].activeChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "2",
                componentIdx: mathInputIdx1,
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("sec1.r[1].ans"),
                core,
            });
            await check_items(1, [2]);

            // set to length 2 and submit correct answers
            count = 2;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);

            const ansIdx2 = await resolvePathToNodeIdx(`sec1.r[2].ans`);
            const mathInputIdx2 =
                stateVariables[ansIdx2].activeChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "4",
                componentIdx: mathInputIdx2,
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("sec1.r[2].ans"),
                core,
            });
            await check_items(2, [2, 4]);

            const endingState = scoreState.state;

            // reload with saved state
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: endingState,
            }));

            await check_items(2, [2, 4]);
        },
    );

    it(
        "restore state with answers, copied",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <section name="sec1">
    <p>n: <mathInput name="n" prefill="0" /></p>
    <repeatForSequence valueName="v" length="$n" name="r">
        <p name="p">$v + $v = <answer name="ans">2$v</answer></p>
    </repeatForSequence>
    </section>
    <section name="sec2">
        <repeatForSequence copy="$sec1.r" name="r" />
    </section>
    <section name="sec3" copy="$sec1" />
    <section name="sec4" copy="$sec2" />
    `;

            async function check_items(count: number, answers: number[][]) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[await resolvePathToNodeIdx("n")].stateValues
                        .value.tree,
                ).eq(count);

                for (let i = 0; i < count; i++) {
                    for (let j = 1; j <= 4; j++) {
                        const pIdx = await resolvePathToNodeIdx(
                            `sec${j}.r[${i + 1}].p`,
                        );
                        const ansIdx = await resolvePathToNodeIdx(
                            `sec${j}.r[${i + 1}].ans`,
                        );
                        const mathInputIdx =
                            stateVariables[ansIdx].activeChildren[0]
                                .componentIdx;

                        expect(stateVariables[pIdx].stateValues.text.trim()).eq(
                            `${i + 1} + ${i + 1} =`,
                        );

                        expect(
                            stateVariables[mathInputIdx].stateValues.value.tree,
                        ).eq(answers[j - 1][i]);

                        expect(
                            stateVariables[ansIdx].stateValues.creditAchieved,
                        ).eq(j == 1 ? 1 : 0);
                        expect(
                            stateVariables[ansIdx].stateValues.justSubmitted,
                        ).eq(true);
                        expect(
                            stateVariables[ansIdx].stateValues.showCorrectness,
                        ).eq(true);
                    }
                }
            }

            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });

            await check_items(0, []);

            // set to length 1 and submit answers
            let count = 1;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sec3.n"),
                core,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const ansIdx1s: number[] = [];
            for (let j = 1; j <= 4; j++) {
                ansIdx1s.push(await resolvePathToNodeIdx(`sec${j}.r[1].ans`));
            }

            const mathInputIdx1s = ansIdx1s.map(
                (ansIdx1) =>
                    stateVariables[ansIdx1].activeChildren[0].componentIdx,
            );

            const answers: number[][] = [[], [], [], []];

            for (let j = 0; j < 4; j++) {
                answers[j].push(2 + 10 * j);

                await updateMathInputValue({
                    latex: answers[j][0].toString(),
                    componentIdx: mathInputIdx1s[j],
                    core,
                });
                await submitAnswer({
                    componentIdx: ansIdx1s[j],
                    core,
                });
            }

            await check_items(1, answers);

            // set to length 2 and submit correct answers
            count = 2;
            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });

            await updateMathInputValue({
                latex: count.toString(),
                componentIdx: await resolvePathToNodeIdx("sec3.n"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);

            const ansIdx2s: number[] = [];
            for (let j = 1; j <= 4; j++) {
                ansIdx2s.push(await resolvePathToNodeIdx(`sec${j}.r[2].ans`));
            }

            const mathInputIdx2s = ansIdx2s.map(
                (ansIdx2) =>
                    stateVariables[ansIdx2].activeChildren[0].componentIdx,
            );

            for (let j = 0; j < 4; j++) {
                answers[j].push(4 + 10 * j);

                await updateMathInputValue({
                    latex: answers[j][1].toString(),
                    componentIdx: mathInputIdx2s[j],
                    core,
                });
                await submitAnswer({
                    componentIdx: ansIdx2s[j],
                    core,
                });
            }

            await check_items(2, answers);

            const endingState = scoreState.state;

            // reload with saved state
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: endingState,
            }));

            await check_items(2, answers);
        },
    );

    it(
        "restore state with two repeatForSequences with answers",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <section name="sec1">
    <p>n: <mathInput name="n" prefill="0" /></p>
    <repeatForSequence valueName="v" length="$n" name="r">
        <p name="p">$v + $v = <answer name="ans">2$v</answer></p>
    </repeatForSequence>
    </section>
    <section name="sec2">
    <p>n: <mathInput name="n" prefill="0" /></p>
    <repeatForSequence valueName="v" length="$n" name="r">
        <p name="p">$v + $v + $v = <answer name="ans">3$v</answer></p>
    </repeatForSequence>
    </section>
    `;

            async function check_items(
                count1: number,
                answers1: number[],
                count2: number,
                answers2: number[],
            ) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[await resolvePathToNodeIdx("sec1.n")]
                        .stateValues.value.tree,
                ).eq(count1);
                expect(
                    stateVariables[await resolvePathToNodeIdx("sec2.n")]
                        .stateValues.value.tree,
                ).eq(count2);

                for (let i = 0; i < count1; i++) {
                    const pIdx = await resolvePathToNodeIdx(
                        `sec1.r[${i + 1}].p`,
                    );
                    const ansIdx = await resolvePathToNodeIdx(
                        `sec1.r[${i + 1}].ans`,
                    );
                    const mathInputIdx =
                        stateVariables[ansIdx].activeChildren[0].componentIdx;

                    expect(stateVariables[pIdx].stateValues.text.trim()).eq(
                        `${i + 1} + ${i + 1} =`,
                    );

                    expect(
                        stateVariables[mathInputIdx].stateValues.value.tree,
                    ).eq(answers1[i]);

                    expect(
                        stateVariables[ansIdx].stateValues.creditAchieved,
                    ).eq(1);
                    expect(stateVariables[ansIdx].stateValues.justSubmitted).eq(
                        true,
                    );
                }

                for (let i = 0; i < count2; i++) {
                    const pIdx = await resolvePathToNodeIdx(
                        `sec2.r[${i + 1}].p`,
                    );
                    const ansIdx = await resolvePathToNodeIdx(
                        `sec2.r[${i + 1}].ans`,
                    );
                    const mathInputIdx =
                        stateVariables[ansIdx].activeChildren[0].componentIdx;

                    expect(stateVariables[pIdx].stateValues.text.trim()).eq(
                        `${i + 1} + ${i + 1} + ${i + 1} =`,
                    );

                    expect(
                        stateVariables[mathInputIdx].stateValues.value.tree,
                    ).eq(answers2[i]);

                    expect(
                        stateVariables[ansIdx].stateValues.creditAchieved,
                    ).eq(1);
                    expect(stateVariables[ansIdx].stateValues.justSubmitted).eq(
                        true,
                    );
                }
            }

            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });

            await check_items(0, [], 0, []);

            // set first to length 2 and submit correct answers
            let count1 = 2;
            await updateMathInputValue({
                latex: count1.toString(),
                componentIdx: await resolvePathToNodeIdx("sec1.n"),
                core,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const ansIdx11 = await resolvePathToNodeIdx(`sec1.r[1].ans`);
            const mathInputIdx11 =
                stateVariables[ansIdx11].activeChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "2",
                componentIdx: mathInputIdx11,
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("sec1.r[1].ans"),
                core,
            });

            const ansIdx12 = await resolvePathToNodeIdx(`sec1.r[2].ans`);
            const mathInputIdx12 =
                stateVariables[ansIdx12].activeChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "4",
                componentIdx: mathInputIdx12,
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("sec1.r[2].ans"),
                core,
            });

            await check_items(2, [2, 4], 0, []);

            // set second to length 2 and submit correct answers
            let count2 = 2;
            await updateMathInputValue({
                latex: count2.toString(),
                componentIdx: await resolvePathToNodeIdx("sec2.n"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);

            const ansIdx21 = await resolvePathToNodeIdx(`sec2.r[1].ans`);
            const mathInputIdx21 =
                stateVariables[ansIdx21].activeChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "3",
                componentIdx: mathInputIdx21,
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("sec2.r[1].ans"),
                core,
            });

            const ansIdx22 = await resolvePathToNodeIdx(`sec2.r[2].ans`);
            const mathInputIdx22 =
                stateVariables[ansIdx22].activeChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "6",
                componentIdx: mathInputIdx22,
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("sec2.r[2].ans"),
                core,
            });

            await check_items(2, [2, 4], 2, [3, 6]);

            let endingState = scoreState.state;

            // reload with saved state
            ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
                doenetML,
                initialState: endingState,
            }));

            await check_items(2, [2, 4], 2, [3, 6]);

            // set both to length 0
            await updateMathInputValue({
                latex: "0",
                componentIdx: await resolvePathToNodeIdx("sec1.n"),
                core,
            });
            await updateMathInputValue({
                latex: "0",
                componentIdx: await resolvePathToNodeIdx("sec2.n"),
                core,
            });
            await check_items(0, [], 0, []);

            // since did not submit answer, need to save state manually to avoid waiting for debounce
            await core.saveImmediately();

            endingState = scoreState.state;

            // reload with saved state again
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: endingState,
            }));

            await check_items(0, [], 0, []);

            // set both to length 2 in reverse order
            count2 = 2;
            await updateMathInputValue({
                latex: count2.toString(),
                componentIdx: await resolvePathToNodeIdx("sec2.n"),
                core,
            });
            count1 = 2;
            await updateMathInputValue({
                latex: count1.toString(),
                componentIdx: await resolvePathToNodeIdx("sec1.n"),
                core,
            });

            await check_items(2, [2, 4], 2, [3, 6]);
        },
    );

    it("restore state with copy", { tags: ["internal"] }, async () => {
        const doenetML = `
    <p>n: <mathInput name="n" prefill="0" /></p>
    <repeatForSequence valueName="v" length="$n" name="r">
        <graph>
            <point name="P">
                (<number copyWithState="$n" />, <number copyWithState="$v" />)
            </point>
        </graph>
    </repeatForSequence>
    `;

        async function check_items(count: number, points: number[][]) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value.tree,
            ).eq(count);

            for (let i = 0; i < count; i++) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(`r[${i + 1}].P`)]
                        .stateValues.xs[0].tree,
                ).eq(points[i][0]);
                expect(
                    stateVariables[await resolvePathToNodeIdx(`r[${i + 1}].P`)]
                        .stateValues.xs[1].tree,
                ).eq(points[i][1]);
            }
        }

        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });

        await check_items(0, []);

        // set to length 1
        let count = 1;
        await updateMathInputValue({
            latex: count.toString(),
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        await check_items(1, [[1, 1]]);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("r[1].P"),
            x: 5,
            y: 7,
            core,
        });
        await check_items(1, [[5, 7]]);

        // set to length 3
        count = 3;
        await updateMathInputValue({
            latex: count.toString(),
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items(3, [
            [5, 7],
            [3, 2],
            [3, 3],
        ]);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("r[3].P"),
            x: 9,
            y: 11,
            core,
        });
        await check_items(3, [
            [5, 7],
            [3, 2],
            [9, 11],
        ]);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("r[2].P"),
            x: 4,
            y: 6,
            core,
        });
        await check_items(3, [
            [5, 7],
            [4, 6],
            [9, 11],
        ]);

        // since did not submit answer, need to save state manually to avoid waiting for debounce
        await core.saveImmediately();

        const endingState = scoreState.state;

        // reload with saved state
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            initialState: endingState,
        }));

        await check_items(3, [
            [5, 7],
            [4, 6],
            [9, 11],
        ]);
    });

    it(
        "restore state with nested repeatForSequences",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <p>n1: <mathInput name="n1" prefill="0" /></p>
    <p>n2: <mathInput name="n2" prefill="0" /></p>
    <repeatForSequence valueName="v1" length="$n1" name="r1">
        <repeatForSequence valueName="v2" length="$n2" name="r2">
            <p name="p">$v1 + 10$v2 = <answer name="ans">$v1+10$v2</answer></p>
        </repeatForSequence>
    </repeatForSequence>
    `;

            async function check_items(n1: number, n2: number) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[await resolvePathToNodeIdx("n1")].stateValues
                        .value.tree,
                ).eq(n1);
                expect(
                    stateVariables[await resolvePathToNodeIdx("n2")].stateValues
                        .value.tree,
                ).eq(n2);

                for (let i = 0; i < n1; i++) {
                    for (let j = 0; j < n2; j++) {
                        const pIdx = await resolvePathToNodeIdx(
                            `r1[${i + 1}].r2[${j + 1}].p`,
                        );
                        const ansIdx = await resolvePathToNodeIdx(
                            `r1[${i + 1}].r2[${j + 1}].ans`,
                        );
                        const mathInputIdx =
                            stateVariables[ansIdx].activeChildren[0]
                                .componentIdx;

                        expect(stateVariables[pIdx].stateValues.text.trim()).eq(
                            `${i + 1} + 10${j + 1} =`,
                        );

                        expect(
                            stateVariables[mathInputIdx].stateValues.value.tree,
                        ).eq(i + 1 + 10 * (j + 1));

                        expect(
                            stateVariables[ansIdx].stateValues.creditAchieved,
                        ).eq(1);
                        expect(
                            stateVariables[ansIdx].stateValues.justSubmitted,
                        ).eq(true);
                    }
                }
            }

            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });

            await check_items(0, 0);

            // set both to length 1 and submit correct answer
            let n1 = 1;
            await updateMathInputValue({
                latex: n1.toString(),
                componentIdx: await resolvePathToNodeIdx("n1"),
                core,
            });
            let n2 = 1;
            await updateMathInputValue({
                latex: n2.toString(),
                componentIdx: await resolvePathToNodeIdx("n2"),
                core,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const ansIdx11 = await resolvePathToNodeIdx(`r1[1].r2[1].ans`);
            const mathInputIdx11 =
                stateVariables[ansIdx11].activeChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "11",
                componentIdx: mathInputIdx11,
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("r1[1].r2[1].ans"),
                core,
            });
            await check_items(1, 1);

            // set to n1 to 2 and submit correct answers
            n1 = 2;
            await updateMathInputValue({
                latex: n1.toString(),
                componentIdx: await resolvePathToNodeIdx("n1"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);

            const ansIdx21 = await resolvePathToNodeIdx(`r1[2].r2[1].ans`);
            const mathInputIdx21 =
                stateVariables[ansIdx21].activeChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "12",
                componentIdx: mathInputIdx21,
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("r1[2].r2[1].ans"),
                core,
            });
            await check_items(2, 1);

            // set n2 to 2 and submit correct answers
            n2 = 2;
            await updateMathInputValue({
                latex: n2.toString(),
                componentIdx: await resolvePathToNodeIdx("n2"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);

            const ansIdx12 = await resolvePathToNodeIdx(`r1[1].r2[2].ans`);
            const mathInputIdx12 =
                stateVariables[ansIdx12].activeChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "21",
                componentIdx: mathInputIdx12,
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("r1[1].r2[2].ans"),
                core,
            });

            const ansIdx22 = await resolvePathToNodeIdx(`r1[2].r2[2].ans`);
            const mathInputIdx22 =
                stateVariables[ansIdx22].activeChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "22",
                componentIdx: mathInputIdx22,
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("r1[2].r2[2].ans"),
                core,
            });

            await check_items(2, 2);

            const endingState = scoreState.state;

            // reload with saved state
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: endingState,
            }));

            await check_items(2, 2);
        },
    );

    it("reference to an iteration keeps the referent of a reference nested inside it", async () => {
        // The copy of `<number>$i</number>` that `$r[3]` creates lands in the `<m>`,
        // where the repeat's `i` is out of scope. The copy still refers to the third
        // iteration's `i`, so it resolves where the component it shadows sits rather
        // than reporting no referent for `$i`.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p><repeatForSequence from="1" to="5" valueName="i" name="r">
      <number>$i</number>
    </repeatForSequence></p>

    <p name="p2"><m>x_3 = $r[3]</m></p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("x₃ = 3");

        expect(getDiagnosticsByType(core).warnings).eqls([]);
    });

    it("reference to a reference to an iteration keeps the nested referent", async () => {
        // Referencing the `<m>` copies the copy of `$i` again, so the reference that has
        // to be resolved is two shadows away from the iteration whose `i` it means. The
        // whole `shadows` chain has to be walked, not just its first link.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p><repeatForSequence from="1" to="5" valueName="i" name="r">
      <number>$i</number>
    </repeatForSequence></p>

    <p><m name="m1">x_3 = $r[3]</m></p>
    <p name="p3">$m1</p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq("x₃ = 3");

        expect(getDiagnosticsByType(core).warnings).eqls([]);
    });

    it(
        "reference to an iteration still reports when the nested reference resolves nowhere",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            // The counterpart of the two cases above: falling back to the origins up the
            // `shadows` chain must not swallow a reference that has no referent anywhere.
            //
            // With the `<mathInput>` left blank, `$n` is not an index the resolver can use,
            // so `$g[$n]` has no referent — not from inside the iteration where it was
            // written, and not from the copy `$r[3]` lifts into the `<div>`. Every candidate
            // origin therefore throws, and the diagnostic that follows the candidate loop is
            // still raised: once (identical diagnostics are deduplicated by source position),
            // reported against `$g[$n]` as the author wrote it rather than against `$r[3]`.
            //
            // The reference has to fail on an *index* to reach that loop at all: a name the
            // Rust resolver cannot find is reported when the document is flattened, long
            // before this dependency re-resolves anything. An index the resolver simply
            // leaves unresolved (`$g[1]` against an empty group, say) does not reach it
            // either — the resolution succeeds and the missing replacement is reported
            // further down, at a site this change does not touch.
            //
            // The reference is bare: written as a tag (`<number extend="$g[$n]"/>`),
            // an index that names nothing is an info the copy reports while it
            // lasts, not this warning (D36).
            let { core } = await createTestCore({
                doenetML: `
    <mathInput name="n" />
    <group name="g"><number>7</number></group>

    <repeatForSequence from="1" to="5" valueName="i" name="r">
      <p><number>$i</number> $g[$n]</p>
    </repeatForSequence>

    <div name="d">$r[3]</div>
    `,
            });

            // An info rather than a warning: the index comes from a value that
            // can change (DIAGNOSTICS-2.2)
            const { warnings, infos } = getDiagnosticsByType(core);
            expect(warnings).eqls([]);
            const indexInfos = infos.filter((d) => d.code === "doenet-w0104");
            expect(indexInfos.length).eq(1);
            expect(indexInfos[0].args).eqls({ reference: "$g[$n]" });
        },
    );

    it("reference to an iteration keeps the nested referent when the index changes", async () => {
        // The cases above resolve once, while the document is being built. Changing the
        // index makes the reference copy a *different* iteration and re-resolve, so this
        // covers the fallback on the update path rather than only the initial one.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="n" prefill="3" />

    <p><repeatForSequence from="1" to="5" valueName="i" name="r">
      <number>$i</number>
    </repeatForSequence></p>

    <p name="p2"><m>x = $r[$n]</m></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("x = 3");
        expect(getDiagnosticsByType(core).warnings).eqls([]);

        await updateMathInputValue({
            latex: "5",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("x = 5");
        expect(getDiagnosticsByType(core).warnings).eqls([]);
    });

    it("reference into nested repeats keeps both nested referents", async () => {
        // Lifting an iteration out of two nested repeats carries references to two
        // different `valueName`s, each out of scope at the landing site, and each has to
        // fall back independently.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <repeatForSequence from="1" to="3" valueName="i" name="outer">
      <repeatForSequence from="1" to="3" valueName="j" name="inner">
        <group><number>$i</number> <number>$j</number></group>
      </repeatForSequence>
    </repeatForSequence>

    <p name="p2">$outer[2].inner[3]</p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("2 3");

        expect(getDiagnosticsByType(core).warnings).eqls([]);
    });

    it("iterations referring to the previous iteration stay tractable", async () => {
        // Each iteration wraps the previous one in a conditionalContent -> group ->
        // copy chain, so iteration `n` sits under `n` nested composites and is
        // reachable along many paths at once. Traversals that followed every path
        // separately took time exponential in the number of iterations, which turned
        // a recurrence like this cumulative sum into a hung document; twelve
        // iterations took roughly an hour, and reverting either half of the fix on
        // its own still leaves this test running for many minutes.
        //
        // The blowup happens inside synchronous recursion, so vitest cannot preempt
        // it: a regression shows up as this test never finishing rather than as a
        // clean timeout failure. The timeout below is a backstop for a regression
        // that does yield, and a record of the intended scale — this runs in about
        // four seconds today, so CI jitter comes nowhere near it.
        const numIterations = 12;

        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <numberList name="vals"><sequence from="1" to="${numIterations}" /></numberList>
    <p name="p"><repeatForSequence from="1" to="${numIterations}" valueName="i" name="cumSums">
      <number><conditionalContent>
        <case condition="$i=1">$vals[1]</case>
        <else>$cumSums[$i-1] + $vals[$i]</else>
      </conditionalContent></number>
    </repeatForSequence></p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        // cumulative sums of 1..12
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 66, 78");

        // Not asserting on warnings here: this document also draws spurious
        // "No referent found" warnings for the references inside the repeat's
        // template, which is a separate, pre-existing issue tracked as
        // https://github.com/Doenet/DoenetML/issues/1822. Add a warning
        // assertion here once that is fixed.
    }, 60000);

    it("excluding a value an input gives, with inputs in the template", async () => {
        // made again on every update, it used to never finish loading
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="ex" prefill="2" />
    <repeatForSequence name="r" from="1" to="3" exclude="$ex" valueName="v">
        <mathInput name="mi" prefill="$v" />
    </repeatForSequence>
    `,
        });
        async function values() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const result = [];
            for (const i of [1, 2]) {
                result.push(
                    stateVariables[await resolvePathToNodeIdx(`r[${i}].mi`)]
                        .stateValues.value.tree,
                );
            }
            return result;
        }
        expect(await values()).eqls([1, 3]);

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("ex"),
            core,
        });
        expect(await values()).eqls([1, 2]);
    });

    it("letters with an exclude follow a change of case", async () => {
        // a and A are both letter 1, so the case is checked on its own
        // when deciding whether anything changed
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <textInput name="start" prefill="a" />
    <repeatForSequence name="r" type="letters" from="$start" length="3" exclude="b" valueName="v">
        <text name="t">$v</text>
    </repeatForSequence>
    <repeatForSequence name="r2" type="letters" from="$start" length="2" valueName="v">
        <text name="t">$v</text>
    </repeatForSequence>
    <p name="p">$r[1].v $r[2].v $r2[1].v $r2[2].v</p>
    `,
        });
        async function text() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx("p")].stateValues
                .text;
        }
        expect(await text()).eq("a c a b");

        await updateTextInputValue({
            text: "A",
            componentIdx: await resolvePathToNodeIdx("start"),
            core,
        });
        expect(await text()).eq("A C A B");
    });

    it("excluding a blank input, with inputs in the template", async () => {
        // a blank input excludes NaN, which is not equal to itself
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="ex" />
    <repeatForSequence name="r" from="1" to="3" exclude="$ex" valueName="v">
        <mathInput name="mi" prefill="$v" />
    </repeatForSequence>
    `,
        });
        async function values() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const result = [];
            for (const i of [1, 2, 3]) {
                result.push(
                    stateVariables[await resolvePathToNodeIdx(`r[${i}].mi`)]
                        .stateValues.value.tree,
                );
            }
            return result;
        }
        expect(await values()).eqls([1, 2, 3]);

        await updateMathInputValue({
            latex: "x",
            componentIdx: await resolvePathToNodeIdx("ex"),
            core,
        });
        expect(await values()).eqls([1, 2, 3]);
    });

    it("math sequence excluding an input's value, keeps what was entered when the value is rewritten", async () => {
        // a math exclude is compared with equals, so x+1 matches 1+x
        // and nothing is made again
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="ex" prefill="x+1" />
    <repeatForSequence name="r" type="math" from="x" step="1" length="3" exclude="$ex" valueName="v">
        <mathInput name="mi" prefill="$v" />
    </repeatForSequence>
    `,
        });
        async function values() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const result = [];
            for (const i of [1, 2]) {
                result.push(
                    stateVariables[await resolvePathToNodeIdx(`r[${i}].mi`)]
                        .stateValues.value.tree,
                );
            }
            return result;
        }
        expect(await values()).eqls(["x", ["+", "x", 2]]);

        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("r[2].mi"),
            core,
        });
        expect(await values()).eqls(["x", "y"]);

        await updateMathInputValue({
            latex: "1+x",
            componentIdx: await resolvePathToNodeIdx("ex"),
            core,
        });
        expect(await values()).eqls(["x", "y"]);

        await updateMathInputValue({
            latex: "x+2",
            componentIdx: await resolvePathToNodeIdx("ex"),
            core,
        });
        expect(await values()).eqls(["x", ["+", "x", 1]]);
    });
});
