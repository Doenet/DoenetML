import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import {
    movePolyline,
    submitAnswer,
    updateMathInputValue,
    updateValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("cobwebPolyline Tag Tests @group2", async () => {
    it(
        "logistic system",
        { tags: [...principle("ANS-2"), "changed:D88"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name='f' hide='true' variables='x'>1/3*x*(3-x)+x</function>
  <number hide="true" name="numPoints">1</number>

  <point name="P1" hide="true" x="-1.5" y="0">
    <attractToGrid dx="0.2" xThreshold="0.05"/>
  </point>

    
  <p>Initial condition is <m>x_0 = 1</m>:
  <answer name="check_initial">
    <award><when>
    $P1.coords = <math>(1,0)</math>
    </when></award>
  </answer>
  </p>

  <updateValue name="addline" target="$numPoints" newValue="$numPoints+1" >
    <label>Add line</label>
  </updateValue>
  <updateValue name="deleteline" hide="$numPoints=1" target='$numPoints' newValue="$numPoints-1" >
    <label>Delete line</label>
  </updateValue>
  
  <graph xMin="-2" xMax="5" yMin="-2.2" yMax="4.5" width="500px" name="graph1">
    <xLabel>x_n</xLabel>
    <yLabel>x_{n+1}</yLabel>
    <cobwebPolyline name="cobweb" styleNumber="4" attractThreshold="0.2" numPoints="$numPoints" function="$f" initialPoint="$P1" numIterationsRequired='3' />
  </graph> 


  <subsection>
    <title>Result of cobweb sketch</title>

    <md name="md1">
    <repeat for="$graph1.cobweb.iterateValues" valueName="x" indexName="i">
        <mrow>
          x_{<number>$i-1</number>} & = <math extend="$x" displayDigits="5" />
        </mrow>
    </repeat>
    </md>

  </subsection>

  <p>Cobweb at least three iterations</p>
  <p><answer name="check_cobweb">
  <award credit="$graph1.cobweb.fractionCorrectVerticesAdjusted"><when>true</when></award>
    <considerAsResponses>
      $graph1.cobweb.vertices
    </considerAsResponses>
  </answer>
  </p>

  <p name="psr">Submitted responses are the vertices of the polyline: <pointList extend="$check_cobweb.submittedResponses" displayDigits="5" /></p>
  <p name="pcr">Current responses are the vertices of the polyline: <pointList extend="$check_cobweb.currentResponses" displayDigits="5" /></p>
    `,
            });

            let latexResults = ["x_{ 0 } & = -1.5"];
            let submittedVertices: string[] = [];
            let currentVertices = ["(-1.5, 0)"];
            let initialValCredit = 0;
            let cobwebCredit = 0;
            let cobwebJustSubmitted = false;

            async function check_items() {
                let stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                // check <answer> scores
                expect(
                    stateVariables[await resolvePathToNodeIdx("check_initial")]
                        .stateValues.creditAchieved,
                ).eqls(initialValCredit);
                expect(
                    stateVariables[await resolvePathToNodeIdx("check_cobweb")]
                        .stateValues.creditAchieved,
                ).eqls(cobwebCredit);
                expect(
                    stateVariables[await resolvePathToNodeIdx("check_cobweb")]
                        .stateValues.justSubmitted,
                ).eqls(cobwebJustSubmitted);
                // check numPoints
                expect(
                    stateVariables[await resolvePathToNodeIdx("numPoints")]
                        .stateValues.value,
                ).eqls(currentVertices.length);
                // check math rows
                let mdChildren =
                    stateVariables[await resolvePathToNodeIdx("md1")]
                        .activeChildren;
                expect(mdChildren.length).eqls(latexResults.length);
                for (let i = 0; i < latexResults.length; i++) {
                    let childIdx = mdChildren[i].componentIdx;
                    expect(stateVariables[childIdx].stateValues.latex).eqls(
                        latexResults[i],
                    );
                }
                // check submitted vertices via paragraph
                let allSubmittedVertices = submittedVertices.reduce(
                    (a, v) => `${a}, ${v}`,
                    "",
                );
                if (allSubmittedVertices.length > 0) {
                    allSubmittedVertices = allSubmittedVertices.substring(2);
                }
                expect(
                    stateVariables[await resolvePathToNodeIdx("psr")]
                        .stateValues.text,
                ).eqls(
                    `Submitted responses are the vertices of the polyline: ${allSubmittedVertices}`,
                );

                // check submitted vertices via paragraph
                let allCurrentVertices = currentVertices.reduce(
                    (a, v) => `${a}, ${v}`,
                    "",
                );
                if (allCurrentVertices.length > 0) {
                    allCurrentVertices = allCurrentVertices.substring(2);
                }
                expect(
                    stateVariables[await resolvePathToNodeIdx("pcr")]
                        .stateValues.text,
                ).eqls(
                    `Current responses are the vertices of the polyline: ${allCurrentVertices}`,
                );
            }

            await check_items();
            // Also check can't remove line
            {
                let stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("deleteline")]
                        .stateValues.hidden,
                ).eqls(true);
            }

            // Click both submit buttons
            submittedVertices = [...currentVertices];
            cobwebJustSubmitted = true;
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_initial"),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Move first point: a response of `check_cobweb` changed, so its
            // submit button reappears (its credit reads its responses, to give
            // none when nothing is entered, D88 item 2)
            currentVertices[0] = "(1, 0)";
            cobwebJustSubmitted = false;
            latexResults[0] = "x_{ 0 } & = 1";
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 0: [1, 0] },
                core,
            });
            await check_items();

            // Click initial value submit
            initialValCredit = 1;
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_initial"),
                core,
            });
            await check_items();

            // Add second point, should spawn at center of graph
            const graphCenterX = (-2 + 5) / 2;
            const graphCenterY = (-2.2 + 4.5) / 2;
            latexResults.push(`x_{ 1 } & = ${graphCenterY}`);
            currentVertices.push(`(${graphCenterX}, ${graphCenterY})`);
            cobwebJustSubmitted = false;
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("addline"),
                core,
            });
            await check_items();

            // Move second point to wrong location, submit
            latexResults[1] = "x_{ 1 } & = 4";
            currentVertices[1] = "(3, 4)";
            submittedVertices = [...currentVertices];
            cobwebJustSubmitted = true;
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 1: [3, 4] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Move second point to a different wrong location and make sure submit button reappears
            latexResults[1] = "x_{ 1 } & = 1";
            currentVertices[1] = "(1, 1)";
            cobwebJustSubmitted = false;
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 1: [1, 1] },
                core,
            });
            await check_items();

            // submit
            submittedVertices = [...currentVertices];
            cobwebJustSubmitted = true;
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Move second point to correct location, submit
            latexResults[1] = "x_{ 1 } & = 1.6667";
            currentVertices[1] = "(1, 1.6667)";
            submittedVertices = [...currentVertices];
            cobwebCredit = 0.2;
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 1: [1, 1.6] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Add third point but don't move it, should be at graph's center, submit
            currentVertices.push(`(${graphCenterX}, ${graphCenterY})`);
            submittedVertices = [...currentVertices];
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("addline"),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Move third point to correct location, submit
            currentVertices[2] = "(1.6667, 1.6667)";
            submittedVertices = [...currentVertices];
            cobwebCredit = 0.4;
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 2: [1.6, 1.6] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Add fourth point and move to wrong location, submit
            latexResults.push("x_{ 2 } & = 2");
            currentVertices.push(`(1, 2)`);
            submittedVertices = [...currentVertices];
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("addline"),
                core,
            });
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 3: [1, 2] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Move fourth point to correct location, submit
            latexResults[2] = "x_{ 2 } & = 2.4074";
            currentVertices[3] = "(1.6667, 2.4074)";
            submittedVertices = [...currentVertices];
            cobwebCredit = 0.6;
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 3: [1.6, 2.4] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Delete fourth point
            let removedLatex = latexResults.pop()!;
            let removedVertex = currentVertices.pop()!;
            cobwebJustSubmitted = false;
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("deleteline"),
                core,
            });
            await check_items();

            // submit
            submittedVertices = [...currentVertices];
            cobwebCredit = 0.4;
            cobwebJustSubmitted = true;
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Add fourth point back, should remember where it had been, submit
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("addline"),
                core,
            });
            latexResults.push(removedLatex);
            currentVertices.push(removedVertex);
            submittedVertices = [...currentVertices];
            cobwebCredit = 0.6;
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Add fifth point and move to correct location, submit
            currentVertices.push(`(2.4074, 2.4074)`);
            submittedVertices = [...currentVertices];
            cobwebCredit = 0.8;
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("addline"),
                core,
            });
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 4: [2.4, 2.4] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Add sixth point and move to wrong location, submit
            latexResults.push("x_{ 3 } & = 3");
            currentVertices.push(`(-1, 3)`);
            submittedVertices = [...currentVertices];
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("addline"),
                core,
            });
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 5: [-1, 3] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Move sixth point to correct location, submit
            latexResults[3] = "x_{ 3 } & = 2.8829";
            currentVertices[5] = "(2.4074, 2.8829)";
            submittedVertices = [...currentVertices];
            cobwebCredit = 1;
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 5: [2.4, 3] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Add seventh point and move to wrong location, submit
            currentVertices.push(`(3, 1)`);
            submittedVertices = [...currentVertices];
            cobwebCredit = 5 / 6; // ~0.83
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("addline"),
                core,
            });
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 6: [3, 1] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Move seventh point to correct location, submit
            currentVertices[6] = "(2.8829, 2.8829)";
            submittedVertices = [...currentVertices];
            cobwebCredit = 1;
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 6: [3, 3] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();

            // Add eighth point and move to correct location, submit
            latexResults[4] = "x_{ 4 } & = 2.9954";
            currentVertices[7] = "(2.8829, 2.9954)";
            submittedVertices = [...currentVertices];
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("addline"),
                core,
            });
            await movePolyline({
                componentIdx: await resolvePathToNodeIdx("graph1.cobweb"),
                pointCoords: { 7: [3, 3] },
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("check_cobweb"),
                core,
            });
            await check_items();
        },
    );

    it("handle bad initial point, lock to solution", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <setup>
    <function name='f'>x^2</function>
  </setup>
  <p name="p1">Initial point: <mathInput name="x0" /></p>
  <graph>
    <cobwebPolyline name="cobweb" styleNumber="4" numPoints="100" function="$f" initialPoint="$x0" lockToSolution />
  </graph>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let vertices =
            stateVariables[await resolvePathToNodeIdx("cobweb")].stateValues
                .vertices;
        expect(vertices.length).eqls(100);
        expect(vertices[0].map((v) => v.tree)).eqls(["＿", 0]);
        for (let i = 1; i < 100; i++) {
            expect(vertices[i].map((v) => v.tree)).eqls([NaN, NaN]);
        }

        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("x0"),
            latex: "0.9",
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        vertices =
            stateVariables[await resolvePathToNodeIdx("cobweb")].stateValues
                .vertices;
        expect(vertices.length).eqls(100);
        expect(vertices[0].map((v) => v.tree)).eqls([0.9, 0]);
        expect(vertices[1].map((v) => v.tree)).eqls([0.9, 0.81]);
        expect(vertices[50].map((v) => v.tree)).eqls([0, 0]);
        expect(vertices[99].map((v) => v.tree)).eqls([0, 0]);

        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("x0"),
            latex: "(1.1,3)",
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        vertices =
            stateVariables[await resolvePathToNodeIdx("cobweb")].stateValues
                .vertices;
        expect(vertices.length).eqls(100);
        expect(vertices[0][0].tree).closeTo(1.1, 1e-14);
        expect(vertices[0][1].tree).closeTo(3, 1e-14);
        expect(vertices[1][0].tree).closeTo(1.1, 1e-14);
        expect(vertices[1][1].tree).closeTo(1.21, 1e-14);
        expect(vertices[50].map((v) => v.tree)).eqls([Infinity, Infinity]);
        expect(vertices[99].map((v) => v.tree)).eqls([Infinity, Infinity]);
    });

    /**
     * A vertex is marked correct when its squared distance from the attractor
     * falls inside `attractThreshold`, and both the vertex and the attractor
     * are read out of math expressions. A vertex with no numeric value has no
     * distance from anything, so it must never be marked correct.
     *
     * While `evaluate_to_constant()` answered `null` rather than `NaN` there,
     * it was: `null - null` is `0`, so the distance came out exactly `0` and
     * the vertex scored full marks. Measured against the previous engine pin,
     * `correctVertices` for this document was `[false, true]` — the second
     * entry being a vertex the student never placed. With `NaN` the distance
     * is `NaN`, every comparison against the threshold is false, and it reads
     * `[false, false]`.
     *
     * The numeric leg of the test is the control: a vertex actually on the
     * attractor must still be marked correct.
     */
    it("a vertex with no numeric value is never marked correct", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function name="f">3x(1-x)</function>
  <graph>
    <cobwebPolyline name="cw" function="$f" numPoints="3"
        initialPoint="(0.5,0)" defaultPoint="(a,b)" attractThreshold="0.5" />
  </graph>
  `,
        });

        async function correctOf() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx("cw")].stateValues
                .correctVertices;
        }

        // Both unplaced vertices are `(a,b)`; neither has a distance from its
        // attractor, so neither scores.
        expect(await correctOf()).eqls([false, false]);

        // The control: place the first one where it belongs and it scores.
        await movePolyline({
            componentIdx: await resolvePathToNodeIdx("cw"),
            pointCoords: { 1: [0.5, 0.75] },
            core,
        });
        expect(await correctOf()).eqls([true, false]);
    });

    it("moved vertices are kept through a reload", async () => {
        // no `initialPoint`, so moving the first vertex writes the initial
        // point's own saved value rather than the attribute's
        const doenetML = `
  <function name="f">x/2</function>
  <graph>
    <cobwebPolyline name="cw" function="$f" numPoints="3" />
  </graph>
  `;

        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });
        await movePolyline({
            componentIdx: await resolvePathToNodeIdx("cw"),
            pointCoords: { 0: [2, 0], 1: [2, 1], 2: [1, 1] },
            core,
        });

        async function check() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("cw")
                ].stateValues.vertices.map((v: any) =>
                    v.map((x: any) => x.tree),
                ),
            ).eqls([
                [2, 0],
                [2, 1],
                [1, 1],
            ]);
        }
        await check();

        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
        await check();
    });
});
