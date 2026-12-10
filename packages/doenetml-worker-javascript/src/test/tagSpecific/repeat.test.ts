import { describe, expect, it, vi } from "vitest";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import {
    movePoint,
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputValue,
    updateValue,
} from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("Repeat tag tests @group1", async () => {
    it("single repeat of maths", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup>
      <mathList name="s">x y</mathList>
    </setup>
    <p name="p"><repeat name="repeat1" for="$s" valueName="x" indexName="i">
      <math>sin(2$x) + $i</math>
    </repeat></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        // A repeat whose template is one math is a list of its values
        // (`RepeatValueList.js`).
        let maths =
            stateVariables[await resolvePathToNodeIdx("repeat1")].stateValues
                .maths;

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("sin(2 x) + 1, sin(2 y) + 2");

        expect(maths[0].tree).eqls(["+", ["apply", "sin", ["*", 2, "x"]], 1]);
        expect(maths[1].tree).eqls(["+", ["apply", "sin", ["*", 2, "y"]], 2]);
    });

    it("single repeat of texts", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup>
      <textList name="s">squirrel bat</textList>
    </setup>
    <p name="p"><repeat name="repeat1" for="$s" valueName="animal" asList="false">
      <text>You are a $animal!</text>
    </repeat></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        let replacements =
            stateVariables[await resolvePathToNodeIdx("repeat1")].replacements!;
        let textr1Name =
            stateVariables[replacements[0].componentIdx].replacements![0]
                .componentIdx;
        let textr2Name =
            stateVariables[replacements[1].componentIdx].replacements![0]
                .componentIdx;

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("You are a squirrel!You are a bat!");

        expect(stateVariables[textr1Name].stateValues.value).eq(
            "You are a squirrel!",
        );

        expect(stateVariables[textr2Name].stateValues.value).eq(
            "You are a bat!",
        );
    });

    it("single repeat of sequence", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup>
        <sequence name="s" from="1" to="5"/>
    </setup>
    <p name="p"><repeat for="$s" valueName="n" name="repeat1">
      <math simplify>$n^2</math>
    </repeat></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        // A repeat whose template is one math is a list of its values
        // (`RepeatValueList.js`).
        let maths =
            stateVariables[await resolvePathToNodeIdx("repeat1")].stateValues
                .maths;

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("1, 4, 9, 16, 25");
        expect(maths.map((math) => math.tree)).eqls([1, 4, 9, 16, 25]);
    });

    it("triple parallel repeat", async () => {
        // Mimicked behavior of the old parallel map with a repeat
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup>
        <sequence name="s1" from="1" to="5"/>   
        <sequence name="s2" from="21" to="23"/>
        <sequence name="s3" from="-5" to="-21" step="-3"/>
    </setup>
    <p name="p"><repeat for="$s2" indexName="i">
      <math>($s1[$i], $s2[$i], $s3[$i])</math>: <math>($i, $i, $i)</math>
    </repeat></p>
    `,
        });

        let options1 = [1, 2, 3, 4, 5];
        let options2 = [21, 22, 23];
        let options3 = [-5, -8, -11, -14, -17, -20];

        let nValues = Math.min(
            options1.length,
            options2.length,
            options3.length,
        );

        let values: number[][] = [];
        let indices: number[][] = [];

        for (let i = 0; i < nValues; i++) {
            values.push([options1[i], options2[i], options3[i]]);
            indices.push([i + 1, i + 1, i + 1]);
        }

        let pText = values
            .map((v, i) => `(${v.join(", ")}): (${indices[i].join(", ")})`)
            .join(", ");

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq(pText);
    });

    it("triple combination repeat", async () => {
        // Mimicked the combination behavior of a map with nested repeats
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup>
      <sequence name="s1" from="1" to="3"/>
      <sequence name="s2" from="21" to="23" step="2"/>
      <sequence name="s3" from="-5" to="-8" step="-3"/>
    </setup>
    <p name="p"><repeat for="$s1" valueName="l" indexName="i">
      <repeat for="$s2" valueName="m" indexName="j">
        <repeat for="$s3" valueName="n" indexName="k">
          <math>($l, $m, $n)</math>: <math>($i, $j, $k)</math></template>
        </repeat>
      </repeat>
    </repeat></p>
    `,
        });

        let options1 = [1, 2, 3];
        let options2 = [21, 23];
        let options3 = [-5, -8];
        let values: number[][] = [];
        let indices: number[][] = [];

        for (let [i, l] of options1.entries()) {
            for (let [j, m] of options2.entries()) {
                for (let [k, n] of options3.entries()) {
                    values.push([l, m, n]);
                    indices.push([i + 1, j + 1, k + 1]);
                }
            }
        }

        let pText = values
            .map((v, i) => `(${v.join(", ")}): (${indices[i].join(", ")})`)
            .join(", ");

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq(pText);
    });

    it("two nested repeats", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup>
        <numberList name="s1">-10 5</numberList>
        <sequence name="s2" from="1" to="2"/>
    </setup>
    <p name="p"><repeat for="$s1" valueName="n" indexName="j">
      <repeat for="$s2" valueName="m" indexName="i">
          <math simplify>$m+$n</math> and <math simplify>$i+2$j</math>
        </repeat>
    </repeat></p>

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

    it(
        "three nested repeats with graphs and copied",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <setup>
       <sequence name="s1" from="-10" to="5" step="15"/>
       <sequence name="s2" from="-5" to="5" step="10"/>
       <sequence name="s3" from="1" to="2"/>
    </setup>
    <repeat name="repeat1" for="$s1" valueName="n" indexName="k">
      <graph>
        <repeat for="$s2" valueName="m" indexName="j">
          <repeat for="$s3" valueName="l" indexName="i">
              <point>($l+$n, $m)</point><point>($i+2*$k, $j)</point>
            </repeat>
        </repeat>
      </graph>
    </repeat>
    <repeat extend="$repeat1" name="repeatCopy" />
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
                                (x) => x.tree,
                            ),
                        ).eqls(val);
                    }
                    for (let [ind, val] of point2sByGraph[graphNum].entries()) {
                        let componentIdx = point2IndicesForGraph[ind];
                        expect(
                            stateVariables[componentIdx].stateValues.xs.map(
                                (x) => x.tree,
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
    <setup>
        <sequence name="s1" from="-10" to="5" step="15"/>
        <sequence name="s2" from="-5" to="5" step="10"/>
        <sequence name="s3" from="1" to="2"/>
    </setup>
    <repeat for="$s1" name="r1" valueName="n">
      <graph name="graph1">
        <repeat for="$s2" name="r2" valueName="m">
            <repeat for="$s3" name="r3" valueName="l">
                <point name="A">($l+$n, $m)</point>
            </repeat>
        </repeat>
      </graph>
    </repeat>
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
                                (x) => x.tree,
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

    it("repeat with copies", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    
    <setup>
        <sequence name="s" from="3" to="4" />
    </setup>
    <p name="p1"><repeat name="repeat1" for="$s" valueName="n" indexName="j">
    <math simplify>
        <number extend="$n" name="b" /> + <number extend="$j" name="i" /> + $a 
        + <math name="q">z</math> + $q + $b +$i
      </math> and <math>x</math>
    </repeat></p>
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

    it("repeat with copies, extended dynamically", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <number name="length">1</number>
    <setup>
      <sequence name="s" from="3" length="$length"/>
    </setup>
    <p name="p1"><repeat name="repeat1" for="$s" valueName="n" indexName="j">
    <math simplify>
        <number extend="$n" name="b" /> + <number extend="$j" name="i" /> + $a 
        + <math name="q">z</math> + $q + $b +$i
      </math> and <math>x</math>
    </repeat></p>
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

    function sinTextFromVars(vars: string[]) {
        let sources = vars.map((v, i) => [i + 1, v]);

        let texts: string[] = [];
        for (let [i, x] of sources) {
            if (i === 1) {
                texts.push(`sin(${x})`);
            } else {
                texts.push(`sin(${i} ${x})`);
            }
        }

        return texts.join(", ");
    }

    // TODO: this does not currently work.
    // Do we want to restore this behavior?
    it.skip("copy repeat and change for", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p1"><repeat for="x y" name="repeat1" valueName="x" indexName="i">
       <math simplify="full">sin($i$x)</math>
    </repeat></p>
  
    <p name="p2"><repeat name="repeat2" copy="$repeat1" for="q p" /></p>

    <p name="p3">$repeat2</p>
    `,
        });

        let pText1 = sinTextFromVars(["x", "y"]);
        let pText2 = sinTextFromVars(["q", "p"]);

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq(pText1);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq(pText2);
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq(pText2);
    });

    it("repeat copying value from other repeat", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <repeat name="r1" for="1 2 3" valueName="n">
      <math name="math">($n, $r2[3].n2)</math>
    </repeat>
    <repeat name="r2" for="4 5 6" valueName="n">
      <math name="math">sin(<number extend="$n" name="n2" />)</math>
    </repeat>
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

    it("children written inside a copy of a repeat are added to each iteration", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <repeat for="a b" type="text" valueName="w" name="r"><text>$w</text></repeat>
    <p name="p1"><repeat copy="$r"><text>y</text></repeat></p>
    <p name="p2"><repeat copy="$r" /></p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("ay, by");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("a, b");
    });

    it("repeat length depending on other repeat", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    
    <setup>
      <sequence name="s1" from="1" to="3"/>
    </setup>
    <p name="p"><repeat for="$s1" valueName="b"><setup>
           <sequence name="s2" from="1" to="$b" />
        </setup><repeat for="$s2" valueName="a">
            <math>($a, $b)</math>
        </repeat>
    </repeat></p>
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
        "repeat begins zero length, copied multiple times",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <setup>
        <sequence name="s" from="$sequenceFrom" to="$sequenceTo" length="$sequenceCount" />
    </setup>
    <p name="p1"><repeat name="repeat1" for="$s" valueName="n">
        <math simplify>$n^2</math>
    </repeat></p>

    <mathInput name="sequenceFrom" prefill="1"/>
    <mathInput name="sequenceTo" prefill="2"/>
    <mathInput name="sequenceCount" prefill="0"/>
    
    <p name="p2"><repeat extend="$repeat1" name="copyRepeat2" /></p>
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
        "repeat with seemingly circular dependence in template",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `

    <setup>
        <sequence name="s" from="2" to="4" />
    </setup>
    <graph>
      <repeat for="$s" valueName="n" name="repeat">
        <point name="P1">
            ($q$n^2,
            $P2.x)
          </point><point name="P2">
            ($r$n,
            $P1.x)
          </point>
      </repeat>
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
                                (x) => x.tree,
                            ),
                        ),
                    ).eqls(P1s[ind]);
                    expect(
                        rnd(
                            stateVariables[p2].stateValues.xs.map(
                                (x) => x.tree,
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
        "two repeats with mutual copies, begin zero length, copied multiple times",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <setup>
        <sequence name="s" from="$sequenceFrom" to="$sequenceTo" length="$sequenceCount" />
    </setup>
    <graph name="g1">
      <repeat name="repeat1" for="$s" valueName="n">
        <point name="P">
            (-$n, $n($repeat2[1].P.x))
          </point>
      </repeat>
      <repeat name="repeat2" for="$s" valueName="n">
        <point name="P">
            ($n, $n($repeat1[1].P.x))
          </point>
      </repeat>
    </graph>
    
    <mathInput name="sequenceFrom" prefill="1"/>
    <mathInput name="sequenceTo" prefill="2"/>
    <mathInput name="sequenceCount" prefill="0"/>
    
    <graph name="g2">
        <repeat name="copyRepeat1" extend="$repeat1" />
        <repeat name="copyRepeat2" extend="$repeat2" />
    </graph>
    <graph name="g3">
        <repeat name="copyRepeat1b" extend="$copyRepeat1" />
        <repeat name="copyRepeat2b" extend="$copyRepeat2" />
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
                                (x) => x.tree,
                            ),
                        ).eqls(points1[i]);

                        const childB =
                            stateVariables[g].activeChildren[i + count]
                                .componentIdx;

                        expect(
                            stateVariables[childB].stateValues.xs.map(
                                (x) => x.tree,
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

    it("repeat points to adapt to math", async () => {
        // Note: the points of the repeat are read by math1 as maths, one
        // vector for each.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>Number of points: <mathInput name="number"/></p>
    <p>Step size: <mathInput name="step" /></p>
    
    <setup>
        <sequence name="s" from="2" length="$number" step="$step" />
    </setup>
    <math name="math1">(
      <repeat for="$s" valueName="n">
        <point>($n, sin($n))</point>
      </repeat>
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

    it("repeat inside sources of repeat", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>Number of points: <mathInput name="number"/></p>
    
    <setup>
      <sequence name="s" length="$number" />
    </setup>
    <repeat name="m1" for="$s" valueName="n">
      <point name="pt">($n, 2$n)</point>
    </repeat>

    <repeat name="m2" for="$m1" valueName="p">
      <point name="pt">($p.x^2, $p.y^2)</point>
    </repeat>

    <p name="p1a">$m1[1]</p>
    <p name="p1b">$m1[1].pt</p>
    <p name="p2a">$m1[2]</p>
    <p name="p2b">$m1[2].pt</p>
    <p name="p3a">$m1[3]</p>
    <p name="p3b">$m1[3].pt</p>

    <p name="q1a">$m2[1]</p>
    <p name="q1b">$m2[1].pt</p>
    <p name="q2a">$m2[2]</p>
    <p name="q2b">$m2[2].pt</p>
    <p name="q3a">$m2[3]</p>
    <p name="q3b">$m2[3].pt</p>

    `,
        });

        async function check_items(num: number) {
            let sources1 = [...Array(num).keys()].map((x) => x + 1);

            let points1 = sources1.map((n) => [n, 2 * n]);
            let points2 = points1.map((p) => [p[0] ** 2, p[1] ** 2]);

            let point1Texts = points1.map((p) => `(${p[0]}, ${p[1]})`);
            let point2Texts = points2.map((p) => `(${p[0]}, ${p[1]})`);

            let pNames1 = [
                ["p1a", "p1b"],
                ["p2a", "p2b"],
                ["p3a", "p3b"],
            ];
            let pNames2 = [
                ["q1a", "q1b"],
                ["q2a", "q2b"],
                ["q3a", "q3b"],
            ];

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (let n = 0; n < 3; n++) {
                for (let i = 0; i < 2; i++) {
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(pNames1[n][i])
                        ].stateValues.text,
                    ).eq(point1Texts[n] || "＿");
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(pNames2[n][i])
                        ].stateValues.text,
                    ).eq(point2Texts[n] || "＿");
                }
            }
        }

        let num = 0;

        await check_items(num);

        // set number to be 2
        num = 2;
        await updateMathInputValue({
            latex: num.toString(),
            componentIdx: await resolvePathToNodeIdx("number"),
            core,
        });
        await check_items(num);

        // set number to be 1
        num = 1;
        await updateMathInputValue({
            latex: num.toString(),
            componentIdx: await resolvePathToNodeIdx("number"),
            core,
        });
        await check_items(num);

        // set number to be 3
        num = 3;
        await updateMathInputValue({
            latex: num.toString(),
            componentIdx: await resolvePathToNodeIdx("number"),
            core,
        });
        await check_items(num);

        // set number back to zero
        num = 0;
        await updateMathInputValue({
            latex: num.toString(),
            componentIdx: await resolvePathToNodeIdx("number"),
            core,
        });
        await check_items(num);

        // set number back to 1
        num = 1;
        await updateMathInputValue({
            latex: num.toString(),
            componentIdx: await resolvePathToNodeIdx("number"),
            core,
        });
        await check_items(num);
    });

    it(
        "cannot override fixed of source index",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <repeat name="r1" for="red yellow" type="text" indexName="i">
        <integer extend="$i" name="ind" />
        <mathInput name="mi">$ind</mathInput>
    </repeat>
    <repeat name="r2" for="red yellow" type="text" indexName="i">
        <integer extend="$i" name="ind" fixed="false" />
        <mathInput name="mi">$ind</mathInput>
    </repeat>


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

    it("repeats hide dynamically", { tags: ["internal"] }, async () => {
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

    <setup>
        <sequence name="s1" length="$n1" />
        <sequence name="s2" length="$n2" />
    </setup>
    <p name="m1">repeat 1: <repeat hide="$h1" for="$s1" valueName="a">
        hi$a
    </repeat></p>
    <p name="m2">repeat 2: <repeat hide="$h2" for="$s2" valueName="a">
        hi$a
    </repeat></p>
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
                    stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                        .text,
                ).eq("repeat 1: ");
            } else {
                let m1text =
                    "repeat 1: " +
                    [...Array(n1).keys()].map((v) => `hi${v + 1}`).join(", ");
                expect(
                    stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                        .text,
                ).eq(m1text);
            }

            if (h2) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                        .text,
                ).eq("repeat 2: ");
            } else {
                let m2text =
                    "repeat 2: " +
                    [...Array(n2).keys()].map((v) => `hi${v + 1}`).join(", ");
                expect(
                    stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                        .text,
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
    });

    function create_as_list_template(inner_content: string) {
        return `
      <setup>
        <sequence name="s" />
      </setup>
      <p name="pdefault">
        <repeat name="default" for="$s" valueName="v">
            ${inner_content}
        </repeat>
      </p>
      <p name="pnocommas">
        <repeat name="nocommas" asList="false" for="$s" valueName="v">
            ${inner_content}
        </repeat>
      </p>
      <p name="pwithcommas">
        <repeat name="withcommas" asList for="$s" valueName="v">
            ${inner_content}
        </repeat>
      </p>
      <p name="pdefault2">$default</p>
      <p name="pnocommas2">$nocommas</p>
      <p name="pwithcommas2">$withcommas</p>
      <p name="pnocommas3"><repeat extend="$default" asList="false" /></p>
      <p name="pnocommas3a"><repeat extend="$withcommas" asList="false" /></p>
      <p name="pwithcommas3"><repeat extend="$nocommas" asList="true" /></p>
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
        core,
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
      <setup>
        <sequence to="3" name="s" />
      </setup>
      <p name="p1"><repeat for="$s" valueName="v">
        <point>($v, $v^2)</point>
      </repeat></p>
      <p name="p2"><repeat for="$s" valueName="v">
        <vector>($v, $v^2)</vector>
      </repeat></p>
      <p name="p3"><repeat for="$s" valueName="v">
        <line>y=$v</line>
      </repeat></p>
      <p name="p4"><repeat for="$s" valueName="v">
        <angle>2$v</angle>
      </repeat></p>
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

    it(
        "repeat remaps extend indices of all attributes",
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

<repeat for="5" valueName="v" name="r" type="number">
    <module copy="$mod" num="$v" name="mod2" />
    <ref to="$v" name="ref">hmm</ref>
</repeat>`,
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

    it("isResponse", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup><sequence name="s" length="2" /></setup>
    <repeat isResponse valueName="v" for="$s" name="r">
        <p name="p">hi $v</p>
    </repeat>
    <repeat valueName="v" for="$s" name="r2">
        <p name="p">hi $v</p>
    </repeat>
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

    it("repeat iterates over lists", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathList name="ml">x y</mathList>
    <textList name="tl">dog cat</textList>
    <numberList name="nl">1 2</numberList>
    <booleanList name="bl">true false</booleanList>

    <repeat name="m" valueName="v" for="$ml">
        <math name="math">2$v</math>
    </repeat>
    <repeat name="n" valueName="v" for="$nl">
        <number name="number">2$v</number>
    </repeat>
    <repeat name="t" valueName="v" for="$tl">
        <text name="text">Hello $v!</text>
    </repeat>
    <repeat name="b" valueName="v" for="$bl">
        <boolean name="boolean">not$v</boolean>
    </repeat>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        // A repeat whose template is one math or number is a list of its
        // values (`RepeatValueList.js`).
        expect(
            stateVariables[
                await resolvePathToNodeIdx("m")
            ].stateValues.maths.map((math) => math.tree),
        ).eqls([
            ["*", 2, "x"],
            ["*", 2, "y"],
        ]);
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.numbers,
        ).eqls([2, 4]);
        expect(
            stateVariables[await resolvePathToNodeIdx("t[1].text")].stateValues
                .value,
        ).eq("Hello dog!");
        expect(
            stateVariables[await resolvePathToNodeIdx("t[2].text")].stateValues
                .value,
        ).eq("Hello cat!");
        expect(
            stateVariables[await resolvePathToNodeIdx("b[1].boolean")]
                .stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("b[2].boolean")]
                .stateValues.value,
        ).eq(true);
    });

    it(
        "repeat iterates over combination of list, group, sequence, components, and string",
        { tags: principle("REPEATS-2.1") },
        async () => {
            // A group of one component stands for it; a group of several is one
            // item, which is content, so beside numbers it is an error at load
            // (REPEATS-2.1, #2567).
            for (const [group, ok] of [
                ["<numberList>3 4</numberList>", true],
                ["<number>3</number><number>4</number>", false],
            ] as const) {
                let { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
    <setup>
        <mathList name="ml">1 2</mathList>
        <group name="g">${group}</group>
        <sequence name="s" from="5" to="6" />
        <number name="n7">7</number>
        <math name="m8">8</math>
    </setup>
    <repeat for="$ml $g $s $n7 $m8 9" valueName="n" name="r">
        <number name="number">$n^2</number>
    </repeat>
    `,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                if (!ok) {
                    expect(
                        getDiagnosticsByType(core).errors.map((e) => e.code),
                    ).eqls(["doenet-e0081"]);
                    continue;
                }
                for (let i = 1; i <= 9; i++) {
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(`r[${i}].number`)
                        ].stateValues.value,
                    ).eq(i ** 2);
                }
            }
        },
    );

    it("repeat over a for that mixes components and list references", async () => {
        // The items of `for` are numbered the way they are shown. (A group
        // holding several is one item, REPEATS-2.1, so they are written in `for`
        // itself.)
        const cases = [
            { for: "$m7 $m8", values: ["7", "8"] },
            { for: "$l", values: ["1", "2", "3"] },
            { for: "$m7 $m8 $l", values: ["7", "8", "1", "2", "3"] },
            { for: "$l $m7", values: ["1", "2", "3", "7"] },
            { for: "$m7 $l", values: ["7", "1", "2", "3"] },
            {
                for: "$l $m8 $m7 $l",
                values: ["1", "2", "3", "8", "7", "1", "2", "3"],
            },
        ];

        for (const { for: forAttr, values } of cases) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathList name="l">1 2 3</mathList><math name="m7">7</math><math name="m8">8</math>
    <p name="p"><repeat for="${forAttr}" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
                forAttr,
            ).eq(values.map((v, i) => `(${i + 1}, ${v})`).join(", "));
        }
    });

    it("repeat over a group holding composites written inside it", async () => {
        // A group holding one composite stands for it; one holding several
        // is one item (REPEATS-2.1), so those are written in a `<sort>`, whose
        // items, already in order, are flattened.
        const cases = [
            {
                children: `<group name="g"><mathList extend="$l" /></group>`,
                values: ["1", "2", "3"],
            },
            {
                children:
                    '<sort name="g"><mathList>4 5</mathList><math>6</math></sort>',
                values: ["4", "5", "6"],
            },
            {
                children: `<group name="g"><numberList>4 5</numberList></group>`,
                values: ["4", "5"],
            },
            {
                children: `<sort name="g"><math>0</math><sequence length="3" /></sort>`,
                values: ["0", "1", "2", "3"],
            },
            {
                children: `<group name="g"><group><numberList>4 5</numberList></group></group>`,
                values: ["4", "5"],
            },
            {
                children: `<group name="g"><repeat for="4 5" valueName="x"><math>$x</math></repeat></group>`,
                values: ["4", "5"],
            },
        ];

        for (const { children, values } of cases) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathList name="l">1 2 3</mathList>
    <setup>${children}</setup>
    <p name="p"><repeat for="$g" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
                children,
            ).eq(values.map((v, i) => `(${i + 1}, ${v})`).join(", "));
        }
    });

    it("repeat over a list or sort whose items contain references", async () => {
        const cases = [
            {
                setup: `<mathList name="c">$a $b 5</mathList>`,
                values: ["3", "1", "5"],
            },
            {
                setup: `<sort name="c"><math>$a</math><math>$b</math><math>5</math></sort>`,
                values: ["1", "3", "5"],
            },
        ];

        for (const { setup, values } of cases) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <math name="a">3</math><math name="b">1</math>
    <setup>${setup}</setup>
    <p name="p"><repeat for="$c" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
                setup,
            ).eq(values.map((v, i) => `(${i + 1}, ${v})`).join(", "));
            expect(getDiagnosticsByType(core).warnings, setup).toHaveLength(0);
        }
    });

    it("repeat over a changing mixed for keeps each value with its item", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="n" prefill="2" />
    <mathInput name="m" prefill="0" />
    <setup>
        <sequence name="s" length="$n" />
        <sequence name="s10" length="$m" from="10" />
    </setup>
    <p name="p"><repeat for="0 $s $s10" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
    `,
        });

        async function check(values: number[]) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq(values.map((v, i) => `(${i + 1}, ${v})`).join(", "));
        }

        async function set(name: string, value: number) {
            await updateMathInputValue({
                latex: `${value}`,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }

        await check([0, 1, 2]);

        await set("n", 3);
        await check([0, 1, 2, 3]);

        // Hiding the sequence's items hides the iterations that showed them.
        await set("n", 0);
        await check([0]);

        // The hidden iterations come back with the other sequence's items.
        await set("m", 2);
        await check([0, 10, 11]);

        await set("n", 1);
        await check([0, 1, 10, 11]);

        await set("m", 0);
        await check([0, 1]);

        await set("n", 3);
        await check([0, 1, 2, 3]);
    });

    it("type attribute wraps string", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <repeat for="x^2 y^2" valueName="x" name="rDefault">
        $x
    </repeat>
    <repeat type="math" for="ab cd" valueName="x" name="rMath">
        $x
    </repeat>
    <repeat type="number" for="5 6" valueName="x" name="rNumber">
        $x
    </repeat>
    <repeat type="text" for="hello there" valueName="x" name="rText">
        $x
    </repeat>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        // Unwrap the group and then the copy, then get the value state variable
        async function unwrap(name: string) {
            return stateVariables[
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .replacements![0].componentIdx
                ].replacements![0].componentIdx
            ].stateValues.value;
        }

        expect((await unwrap(`rDefault[1]`)).tree).eqls(["^", "x", 2]);
        expect((await unwrap(`rDefault[2]`)).tree).eqls(["^", "y", 2]);
        expect((await unwrap(`rMath[1]`)).tree).eqls(["*", "a", "b"]);
        expect((await unwrap(`rMath[2]`)).tree).eqls(["*", "c", "d"]);
        expect(await unwrap(`rNumber[1]`)).eq(5);
        expect(await unwrap(`rNumber[2]`)).eq(6);
        expect(await unwrap(`rText[1]`)).eq("hello");
        expect(await unwrap(`rText[2]`)).eq("there");
    });

    it("restore state with answers", { tags: ["internal"] }, async () => {
        const doenetML = `
        <p>n: <mathInput name="n" prefill="0" /></p>
        <setup>
            <sequence name="s" length="$n" />
        </setup>
        <repeat for="$s" valueName="v" name="r">
            <p name="p">$v + $v = <answer name="ans">2$v</answer></p>
        </repeat>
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
        "restore state with answers, copied",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <section name="sec1">
    <p>n: <mathInput name="n" prefill="0" /></p>
    <setup>
        <sequence name="s" length="$n" />
    </setup>
    <repeat for="$s" valueName="v" name="r">
        <p name="p">$v + $v = <answer name="ans">2$v</answer></p>
    </repeat>
    </section>
    <section name="sec2">
        <repeat copy="$sec1.r" name="r" />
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

    it("valueName matching a name inside an index of the items does not capture it", async () => {
        // The repeat names each item after its `valueName`, and the items here are copies
        // of iterations that carry a `$i` of their own inside the index of `$m[$i]`. That
        // copied `$i` still means the iteration's `i`, not the item the repeat just named
        // `i` — which is the item the index sits inside, so reading it that way is circular
        // and puts an `_error` where the index belongs, taking the whole document down.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathList name="m">11 22 33 44</mathList>
    <repeatForSequence from="2" to="3" valueName="i" name="rounded">
      <round>$m[$i]</round>
    </repeatForSequence>

    <p name="p"><repeat for="$rounded" valueName="i">$i</repeat></p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("22, 33");
    });

    it("an index inside an attribute of the items survives being copied", async () => {
        // Each button's target names the entry of `m` that its iteration's `i` picks out.
        // The copies the repeat makes carry that `$i` along with the button, so each copy
        // must still change the same entry the button it copied changes.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <numberList name="m">11 22 33 44</numberList>
    <repeatForSequence from="2" to="3" valueName="i" name="items">
      <updateValue target="$m[$i]" newValue="99" type="number" name="uv" />
    </repeatForSequence>

    <p name="p">$m</p>
    <repeat for="$items" valueName="v" name="r">$v</repeat>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("11, 22, 33, 44");

        // press only the copies, not the buttons they were copied from
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("r[1].v"),
            core,
        });
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("r[2].v"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("11, 99, 99, 44");
    });

    it("valueName matching a name inside an index of an attribute of the items does not capture it", async () => {
        // As above, but the repeat names each item `i` as well, so a copied `$i` that were
        // read as the item it sits inside would be circular.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <numberList name="m">11 22 33 44</numberList>
    <repeatForSequence from="2" to="3" valueName="i" name="items">
      <updateValue target="$m[$i]" newValue="99" type="number" name="uv" />
    </repeatForSequence>

    <p name="p">$m</p>
    <repeat for="$items" valueName="i" name="r">$i</repeat>
    `,
        });

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("r[1].i"),
            core,
        });
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("r[2].i"),
            core,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("11, 99, 99, 44");
    });
    // A `<repeat>` over a repeat whose body holds a `<setup>` blanked the whole
    // document with "Cannot read properties of undefined (reading
    // 'source:sequence')" (#1950). The iteration's replacements are then not
    // the single replacement that took the reference's component index -- the
    // `<setup>` contributes one of its own, and the whitespace between the
    // elements survives as a string replacement -- and `addReplacementsToResolver`
    // read `.attributes` off whatever happened to be first.
    //
    // What these pin is that the document builds and the rest of it renders.
    // The inner repeat still yields nothing, which is the other half of #1950
    // and a question about what a reference to a multi-replacement iteration
    // should mean; that half is deliberately not asserted here either way.
    describe("a repeat over a repeat whose body is not a single element", () => {
        const wrappers = [
            ["bare", "$v"],
            ["in a paragraph", "<p>$v</p>"],
            ["in a numberList", "<numberList>$v</numberList>"],
            ["in a mathList", "<mathList>$v</mathList>"],
        ] as const;

        for (const [description, body] of wrappers) {
            it(`builds with a setup in the body, ${description}`, async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
    <repeatForSequence from="1" to="3" indexName="i" name="Ps">
      <setup><number name="n">$i</number></setup>
      <point name="P">($n,0)</point>
    </repeatForSequence>
    <repeat for="$Ps" valueName="v">${body}</repeat>
    <p name="after">after</p>
    <count name="c">$Ps</count>
    `,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[await resolvePathToNodeIdx("after")]
                        .stateValues.text,
                ).eq("after");
                expect(
                    stateVariables[await resolvePathToNodeIdx("c")].stateValues
                        .value.tree,
                ).eq(3);
            });
        }

        // This shape did not blank -- an iteration of two elements and no
        // `<setup>` leaves no string first -- so it is here as the neighbour
        // of the four above rather than as a regression test.
        it("builds with two elements in the body and no setup", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <repeatForSequence from="1" to="3" valueName="v" name="Ps">
      <number name="n">$v</number>
      <point name="P">($v,0)</point>
    </repeatForSequence>
    <numberList name="values"><repeat for="$Ps" valueName="w">$w.x</repeat></numberList>
    <p name="after">after</p>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("after")].stateValues
                    .text,
            ).eq("after");
        });

        // The control, and the shape that always worked: one element in the
        // body, so the iteration has the single replacement the reference
        // expects. This is what says the tests above are about the extra
        // replacements and not about repeating over a repeat at all.
        it(
            "control: one element in the body",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
    <repeatForSequence from="1" to="3" valueName="v" name="Ps"><point name="P">($v,0)</point></repeatForSequence>
    <numberList name="values"><repeat for="$Ps" valueName="w">$w.x</repeat></numberList>
    `,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[await resolvePathToNodeIdx("values")]
                        .stateValues.numbers,
                ).eqls([1, 2, 3]);
            },
        );
    });
});
