import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import {
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputValue,
    updateSelectedIndices,
    updateTextInputValue,
    updateValue,
    movePolygonCenter,
} from "../utils/actions";
import { widthsBySize } from "@doenet/utils";
import { PublicDoenetMLCore } from "../../CoreWorker";
import { getDiagnosticsByType } from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

type GraphControlsClassificationTestItem =
    | {
          controlType: "triangle";
          triangleNumber: number;
      }
    | {
          controlType: "polygon";
          polygonNumber: number;
      }
    | {
          controlType: "rectangle";
          addControls: string;
      }
    | {
          controlType: "vector";
          addControls: string;
      };

type GraphLimitsAndScales = {
    xMin: number;
    xMax: number;
    yMin: number;
    yMax: number;
    xScale: number;
    yScale: number;
};

async function checkGraphLimitsAndScales(
    core: PublicDoenetMLCore,
    resolvePathToNodeIdx: ResolvePathToNodeIdx,
    expected: GraphLimitsAndScales,
    graphName = "g",
) {
    const stateVariables = await core.returnAllStateVariables(false, true);
    const graph = stateVariables[await resolvePathToNodeIdx(graphName)];

    expect({
        xMin: graph.stateValues.xMin,
        xMax: graph.stateValues.xMax,
        yMin: graph.stateValues.yMin,
        yMax: graph.stateValues.yMax,
        xScale: graph.stateValues.xScale,
        yScale: graph.stateValues.yScale,
    }).eqls(expected);
}

describe("Graph tag tests @group2", async () => {
    it(
        "functions adapted to curves in graph",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph name="g">
      <function>x^2</function>
      <function variables="t" styleNumber="2"><label>g</label>t^3</function>
    </graph>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let curve1Name =
                stateVariables[await resolvePathToNodeIdx("g")]
                    .activeChildren[0].componentIdx;
            let curve2Name =
                stateVariables[await resolvePathToNodeIdx("g")]
                    .activeChildren[1].componentIdx;

            let f1 = stateVariables[curve1Name].stateValues.fs[0];
            let f2 = stateVariables[curve2Name].stateValues.fs[0];

            expect(f1(-2)).eq(4);
            expect(f1(3)).eq(9);
            expect(f2(-2)).eq(-8);
            expect(f2(3)).eq(27);
            expect(stateVariables[curve1Name].componentType).eq("curve");
            expect(stateVariables[curve2Name].componentType).eq("curve");
            expect(stateVariables[curve1Name].stateValues.label).eq("");
            expect(stateVariables[curve2Name].stateValues.label).eq("g");
            expect(stateVariables[curve1Name].stateValues.styleNumber).eq(1);
            expect(stateVariables[curve2Name].stateValues.styleNumber).eq(2);
        },
    );

    it("labels and positioning", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <text>a</text>

    <graph name="g" xLabelPosition="$xLabelPos" yLabelPosition="$yLabelPos" yLabelAlignment="$yLabelalign">
    <xLabel>$xLabel</xLabel><yLabel>$yLabel</yLabel>
    </graph>

    <tabular>
      <row>
        <cell>xLabel: <textInput name="xLabel" prefill="x" /></cell>
        <cell>position: 
        <choiceInput inline preselectChoice="2" name="xLabelPos">
          <choice>left</choice>
          <choice>right</choice>
        </choiceInput></cell>
      </row>
      <row>
        <cell>yLabel: <textInput name="yLabel" prefill="y" /></cell>
        <cell>position:
        <choiceInput inline preselectChoice="1" name="yLabelPos">
          <choice>top</choice>
          <choice>bottom</choice>
        </choiceInput>
        </cell>
        <cell>alignment:
        <choiceInput inline preselectChoice="1" name="yLabelalign">
          <choice>left</choice>
          <choice>right</choice>
        </choiceInput>
        </cell>
      </row>
    </tabular>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues.xLabel,
        ).eq("x");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .xLabelPosition,
        ).eq("right");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues.yLabel,
        ).eq("y");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .yLabelPosition,
        ).eq("top");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .yLabelAlignment,
        ).eq("left");

        await updateTextInputValue({
            text: "hello",
            componentIdx: await resolvePathToNodeIdx("xLabel"),
            core,
        });
        await updateTextInputValue({
            text: "bye",
            componentIdx: await resolvePathToNodeIdx("yLabel"),
            core,
        });

        await updateSelectedIndices({
            componentIdx: await resolvePathToNodeIdx("xLabelPos"),
            selectedIndices: [1],
            core,
        });
        await updateSelectedIndices({
            componentIdx: await resolvePathToNodeIdx("yLabelPos"),
            selectedIndices: [2],
            core,
        });
        await updateSelectedIndices({
            componentIdx: await resolvePathToNodeIdx("yLabelalign"),
            selectedIndices: [2],
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues.xLabel,
        ).eq("hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .xLabelPosition,
        ).eq("left");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues.yLabel,
        ).eq("bye");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .yLabelPosition,
        ).eq("bottom");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .yLabelAlignment,
        ).eq("right");
    });

    it("change essential xLabel and yLabel", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" />
    <p><updateValue name="uvx" target="$g.xLabel" type="text" newValue="s" ><label>Change x-label</label></updateValue></p>
    <p><updateValue name="uvy" target="$g.yLabel" type="text" newValue="t" ><label>Change y-label</label></updateValue></p>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues.xLabel,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues.yLabel,
        ).eq("");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uvx"),
            core,
        });
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uvy"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues.xLabel,
        ).eq("s");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues.yLabel,
        ).eq("t");
    });

    it("identical axis scales, with given aspect ratio", async () => {
        type AxisLimits = {
            xmin: number;
            xmax: number;
            ymin: number;
            ymax: number;
        };

        async function checkLimits(
            core: PublicDoenetMLCore,
            resolvePathToNodeIdx: ResolvePathToNodeIdx,
            { xmin, xmax, ymin, ymax }: AxisLimits,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .xMin,
            ).eq(xmin);
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .xMax,
            ).eq(xmax);
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .yMin,
            ).eq(ymin);
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .yMax,
            ).eq(ymax);
        }

        async function test_case({
            specified_limits,
            ratio1,
            ratio2,
            ratio05,
        }: {
            specified_limits: string;
            ratio1: AxisLimits;
            ratio2: AxisLimits;
            ratio05: AxisLimits;
        }) {
            const doenetML = `
    <p>Aspect ratio: <mathInput name="aspectRatio" prefill="1" /></p>
    <graph name="g" identicalAxisScales aspectRatio="$aspectRatio" ${specified_limits} />
    `;

            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            await checkLimits(core, resolvePathToNodeIdx, ratio1);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("aspectRatio"),
                core,
            });
            await checkLimits(core, resolvePathToNodeIdx, ratio2);

            await updateMathInputValue({
                latex: "1/2",
                componentIdx: await resolvePathToNodeIdx("aspectRatio"),
                core,
            });
            await checkLimits(core, resolvePathToNodeIdx, ratio05);
        }

        let cases = [
            {
                specified_limits: ``,
                ratio1: { xmin: -10, xmax: 10, ymin: -10, ymax: 10 },
                ratio2: { xmin: -10, xmax: 10, ymin: -5, ymax: 5 },
                ratio05: { xmin: -10, xmax: 10, ymin: -20, ymax: 20 },
            },
            {
                specified_limits: `xmin="-5"`,
                ratio1: { xmin: -5, xmax: 15, ymin: -10, ymax: 10 },
                ratio2: { xmin: -5, xmax: 15, ymin: -5, ymax: 5 },
                ratio05: { xmin: -5, xmax: 15, ymin: -20, ymax: 20 },
            },
            {
                specified_limits: `xmax="5"`,
                ratio1: { xmin: -15, xmax: 5, ymin: -10, ymax: 10 },
                ratio2: { xmin: -15, xmax: 5, ymin: -5, ymax: 5 },
                ratio05: { xmin: -15, xmax: 5, ymin: -20, ymax: 20 },
            },
            {
                specified_limits: `ymin="-5"`,
                ratio1: { xmin: -10, xmax: 10, ymin: -5, ymax: 15 },
                ratio2: { xmin: -10, xmax: 10, ymin: -5, ymax: 5 },
                ratio05: { xmin: -10, xmax: 10, ymin: -5, ymax: 35 },
            },
            {
                specified_limits: `ymax="5"`,
                ratio1: { xmin: -10, xmax: 10, ymin: -15, ymax: 5 },
                ratio2: { xmin: -10, xmax: 10, ymin: -5, ymax: 5 },
                ratio05: { xmin: -10, xmax: 10, ymin: -35, ymax: 5 },
            },
            {
                specified_limits: `xmin="-20" xmax="40"`,
                ratio1: { xmin: -20, xmax: 40, ymin: -30, ymax: 30 },
                ratio2: { xmin: -20, xmax: 40, ymin: -15, ymax: 15 },
                ratio05: { xmin: -20, xmax: 40, ymin: -60, ymax: 60 },
            },
            {
                specified_limits: `ymin="-20" ymax="40"`,
                ratio1: { xmin: -30, xmax: 30, ymin: -20, ymax: 40 },
                ratio2: { xmin: -60, xmax: 60, ymin: -20, ymax: 40 },
                ratio05: { xmin: -15, xmax: 15, ymin: -20, ymax: 40 },
            },
            {
                // all specified
                specified_limits: `xmin="-50" xmax="30" ymin="-20" ymax="40"`,
                ratio1: { xmin: -50, xmax: 30, ymin: -20, ymax: 60 },
                ratio2: { xmin: -50, xmax: 70, ymin: -20, ymax: 40 },
                ratio05: { xmin: -50, xmax: 30, ymin: -20, ymax: 140 },
            },
            {
                // leave out xmin
                specified_limits: `xmax="30" ymin="-20" ymax="40"`,
                ratio1: { xmin: -30, xmax: 30, ymin: -20, ymax: 40 },
                ratio2: { xmin: -90, xmax: 30, ymin: -20, ymax: 40 },
                ratio05: { xmin: 0, xmax: 30, ymin: -20, ymax: 40 },
            },
            {
                // leave out xmax
                specified_limits: `xmin="-30" ymin="-20" ymax="40"`,
                ratio1: { xmin: -30, xmax: 30, ymin: -20, ymax: 40 },
                ratio2: { xmin: -30, xmax: 90, ymin: -20, ymax: 40 },
                ratio05: { xmin: -30, xmax: 0, ymin: -20, ymax: 40 },
            },
            {
                // leave out ymin
                specified_limits: `xmin="-50" xmax="30" ymax="40"`,
                ratio1: { xmin: -50, xmax: 30, ymin: -40, ymax: 40 },
                ratio2: { xmin: -50, xmax: 30, ymin: 0, ymax: 40 },
                ratio05: { xmin: -50, xmax: 30, ymin: -120, ymax: 40 },
            },
            {
                // leave out ymax
                specified_limits: `xmin="-50" xmax="30" ymin="-40"`,
                ratio1: { xmin: -50, xmax: 30, ymin: -40, ymax: 40 },
                ratio2: { xmin: -50, xmax: 30, ymin: -40, ymax: 0 },
                ratio05: { xmin: -50, xmax: 30, ymin: -40, ymax: 120 },
            },
        ];

        for (let c of cases) {
            await test_case(c);
        }
    });

    it("identical axis scales, without given aspect ratio", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" identicalAxisScales />


    <p>Change xmin: <mathInput name="xminInput" bindValueTo="$g.xMin" /></p>
    <p>Change xmax: <mathInput name="xmaxInput" bindValueTo="$g.xMax" /></p>
    <p>Change ymin: <mathInput name="yminInput" bindValueTo="$g.yMin" /></p>
    <p>Change ymax: <mathInput name="ymaxInput" bindValueTo="$g.yMax" /></p>

    `,
        });

        async function checkLimits(
            xmin: number,
            xmax: number,
            ymin: number,
            ymax: number,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .xMin,
            ).eq(xmin);
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .xMax,
            ).eq(xmax);
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .yMin,
            ).eq(ymin);
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .yMax,
            ).eq(ymax);

            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .aspectRatio,
            ).eq((xmax - xmin) / (ymax - ymin));
        }

        await checkLimits(-10, 10, -10, 10);

        // set xmin to -5
        await updateMathInputValue({
            latex: "-5",
            componentIdx: await resolvePathToNodeIdx("xminInput"),
            core,
        });
        await checkLimits(-5, 10, -10, 10);

        // set ymax to 0
        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("ymaxInput"),
            core,
        });
        await checkLimits(-5, 10, -10, 0);
    });

    it("set xScale and yScale keeps midpoint, changes limits symmetrically", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" />

    <p>Change xScale: <mathInput name="xScaleInput" bindValueTo="$g.xScale" /></p>
    <p>Change yScale: <mathInput name="yScaleInput" bindValueTo="$g.yScale" /></p>
    `,
        });

        // defaults: xMin=-10, xMax=10 (midpoint 0, xScale 20); same for y
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: -10,
            xMax: 10,
            yMin: -10,
            yMax: 10,
            xScale: 20,
            yScale: 20,
        });

        // set xScale to 10: midpoint 0 preserved, limits become [-5, 5]
        await updateMathInputValue({
            latex: "10",
            componentIdx: await resolvePathToNodeIdx("xScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: -5,
            xMax: 5,
            yMin: -10,
            yMax: 10,
            xScale: 10,
            yScale: 20,
        });

        // set yScale to 40: midpoint 0 preserved, limits become [-20, 20]
        await updateMathInputValue({
            latex: "40",
            componentIdx: await resolvePathToNodeIdx("yScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: -5,
            xMax: 5,
            yMin: -20,
            yMax: 20,
            xScale: 10,
            yScale: 40,
        });
    });

    it("set xScale and yScale keeps non-zero midpoint", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" xMin="2" xMax="8" yMin="-3" yMax="7" />

    <p>Change xScale: <mathInput name="xScaleInput" bindValueTo="$g.xScale" /></p>
    <p>Change yScale: <mathInput name="yScaleInput" bindValueTo="$g.yScale" /></p>
    `,
        });

        // xMidpoint = 5, yMidpoint = 2
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: 2,
            xMax: 8,
            yMin: -3,
            yMax: 7,
            xScale: 6,
            yScale: 10,
        });

        // set xScale to 4: midpoint 5 preserved -> [3, 7]
        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("xScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: 3,
            xMax: 7,
            yMin: -3,
            yMax: 7,
            xScale: 4,
            yScale: 10,
        });

        // set yScale to 20: midpoint 2 preserved -> [-8, 12]
        await updateMathInputValue({
            latex: "20",
            componentIdx: await resolvePathToNodeIdx("yScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: 3,
            xMax: 7,
            yMin: -8,
            yMax: 12,
            xScale: 4,
            yScale: 20,
        });
    });

    it("set xScale and yScale with identicalAxisScales adjusts limits", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" identicalAxisScales />

    <p>Change xScale: <mathInput name="xScaleInput" bindValueTo="$g.xScale" /></p>
    <p>Change yScale: <mathInput name="yScaleInput" bindValueTo="$g.yScale" /></p>
    `,
        });

        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: -10,
            xMax: 10,
            yMin: -10,
            yMax: 10,
            xScale: 20,
            yScale: 20,
        });

        // set xScale to 10: x midpoint 0 preserved -> [-5, 5]
        await updateMathInputValue({
            latex: "10",
            componentIdx: await resolvePathToNodeIdx("xScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: -5,
            xMax: 5,
            yMin: -10,
            yMax: 10,
            xScale: 10,
            yScale: 20,
        });

        // set yScale to 8: y midpoint 0 preserved -> [-4, 4]
        await updateMathInputValue({
            latex: "8",
            componentIdx: await resolvePathToNodeIdx("yScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: -5,
            xMax: 5,
            yMin: -4,
            yMax: 4,
            xScale: 10,
            yScale: 8,
        });
    });

    it("set xScale and yScale respect fixAxes", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" fixAxes />

    <p>Change xScale: <mathInput name="xScaleInput" bindValueTo="$g.xScale" /></p>
    <p>Change yScale: <mathInput name="yScaleInput" bindValueTo="$g.yScale" /></p>
    `,
        });

        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: -10,
            xMax: 10,
            yMin: -10,
            yMax: 10,
            xScale: 20,
            yScale: 20,
        });

        await updateMathInputValue({
            latex: "10",
            componentIdx: await resolvePathToNodeIdx("xScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: -10,
            xMax: 10,
            yMin: -10,
            yMax: 10,
            xScale: 20,
            yScale: 20,
        });

        await updateMathInputValue({
            latex: "30",
            componentIdx: await resolvePathToNodeIdx("yScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: -10,
            xMax: 10,
            yMin: -10,
            yMax: 10,
            xScale: 20,
            yScale: 20,
        });
    });

    it("set xScale and yScale rejects non-finite values", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" xMin="2" xMax="8" yMin="-3" yMax="7" />

    <p>Change xScale: <mathInput name="xScaleInput" bindValueTo="$g.xScale" /></p>
    <p>Change yScale: <mathInput name="yScaleInput" bindValueTo="$g.yScale" /></p>
    `,
        });

        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: 2,
            xMax: 8,
            yMin: -3,
            yMax: 7,
            xScale: 6,
            yScale: 10,
        });

        await updateMathInputValue({
            latex: "\\infty",
            componentIdx: await resolvePathToNodeIdx("xScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: 2,
            xMax: 8,
            yMin: -3,
            yMax: 7,
            xScale: 6,
            yScale: 10,
        });

        await updateMathInputValue({
            latex: "-\\infty",
            componentIdx: await resolvePathToNodeIdx("yScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(core, resolvePathToNodeIdx, {
            xMin: 2,
            xMax: 8,
            yMin: -3,
            yMax: 7,
            xScale: 6,
            yScale: 10,
        });
    });

    it("set xScale and yScale rejects non-positive values", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" xMin="2" xMax="8" yMin="-3" yMax="7" />

    <p>Change xScale: <mathInput name="xScaleInput" bindValueTo="$g.xScale" /></p>
    <p>Change yScale: <mathInput name="yScaleInput" bindValueTo="$g.yScale" /></p>
    `,
        });

        const initialValues = {
            xMin: 2,
            xMax: 8,
            yMin: -3,
            yMax: 7,
            xScale: 6,
            yScale: 10,
        };
        await checkGraphLimitsAndScales(
            core,
            resolvePathToNodeIdx,
            initialValues,
        );

        // zero scale is rejected (would make xMin === xMax)
        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("xScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(
            core,
            resolvePathToNodeIdx,
            initialValues,
        );

        // negative scale is rejected (would make yMin > yMax)
        await updateMathInputValue({
            latex: "-4",
            componentIdx: await resolvePathToNodeIdx("yScaleInput"),
            core,
        });
        await checkGraphLimitsAndScales(
            core,
            resolvePathToNodeIdx,
            initialValues,
        );
    });

    it("set xScale and yScale through graph-parent limits", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" xMin="1" xMax="7" yMin="-5" yMax="3">
        <graph name="child" />
    </graph>

    <p>Change child xScale: <mathInput name="childXscaleInput" bindValueTo="$child.xScale" /></p>
    <p>Change child yScale: <mathInput name="childYscaleInput" bindValueTo="$child.yScale" /></p>
    `,
        });

        const initialValues = {
            xMin: 1,
            xMax: 7,
            yMin: -5,
            yMax: 3,
            xScale: 6,
            yScale: 8,
        };
        await checkGraphLimitsAndScales(
            core,
            resolvePathToNodeIdx,
            initialValues,
        );
        await checkGraphLimitsAndScales(
            core,
            resolvePathToNodeIdx,
            initialValues,
            "child",
        );

        await updateMathInputValue({
            latex: "10",
            componentIdx: await resolvePathToNodeIdx("childXscaleInput"),
            core,
        });
        const afterXscale = {
            xMin: -1,
            xMax: 9,
            yMin: -5,
            yMax: 3,
            xScale: 10,
            yScale: 8,
        };
        await checkGraphLimitsAndScales(
            core,
            resolvePathToNodeIdx,
            afterXscale,
        );
        await checkGraphLimitsAndScales(
            core,
            resolvePathToNodeIdx,
            afterXscale,
            "child",
        );

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("childYscaleInput"),
            core,
        });
        const afterYscale = {
            xMin: -1,
            xMax: 9,
            yMin: -2,
            yMax: 0,
            xScale: 10,
            yScale: 2,
        };
        await checkGraphLimitsAndScales(
            core,
            resolvePathToNodeIdx,
            afterYscale,
        );
        await checkGraphLimitsAndScales(
            core,
            resolvePathToNodeIdx,
            afterYscale,
            "child",
        );
    });

    it("show grid", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `

    <graph name="g1"/>

    <graph name="g2" grid="none"/>

    <graph name="g3" grid/>

    <graph name="g4" grid="medium"/>

    <graph name="g5" grid="dense"/>


    <p>Show grid: <booleanInput name="bi" /></p>
    <graph name="g6" grid="$bi"/>


    <p>Show grid: <textInput name="ti" /></p>
    <graph name="g7" grid="$ti"/>

    `,
        });

        // not sure what to test as don't know how to check renderer...

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].stateValues.grid,
        ).eq("none");
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues.grid,
        ).eq("none");
        expect(
            stateVariables[await resolvePathToNodeIdx("g3")].stateValues.grid,
        ).eq("medium");
        expect(
            stateVariables[await resolvePathToNodeIdx("g4")].stateValues.grid,
        ).eq("medium");
        expect(
            stateVariables[await resolvePathToNodeIdx("g5")].stateValues.grid,
        ).eq("dense");
        expect(
            stateVariables[await resolvePathToNodeIdx("g6")].stateValues.grid,
        ).eq("none");
        expect(
            stateVariables[await resolvePathToNodeIdx("g7")].stateValues.grid,
        ).eq("none");

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("bi"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g6")].stateValues.grid,
        ).eq("medium");

        await updateTextInputValue({
            text: "true",
            componentIdx: await resolvePathToNodeIdx("ti"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g7")].stateValues.grid,
        ).eq("medium");

        await updateTextInputValue({
            text: "false",
            componentIdx: await resolvePathToNodeIdx("ti"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g7")].stateValues.grid,
        ).eq("none");

        await updateTextInputValue({
            text: "dense",
            componentIdx: await resolvePathToNodeIdx("ti"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g7")].stateValues.grid,
        ).eq("dense");

        await updateTextInputValue({
            text: "hello",
            componentIdx: await resolvePathToNodeIdx("ti"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g7")].stateValues.grid,
        ).eq("none");

        await updateTextInputValue({
            text: "medium",
            componentIdx: await resolvePathToNodeIdx("ti"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g7")].stateValues.grid,
        ).eq("medium");

        await updateTextInputValue({
            text: "none",
            componentIdx: await resolvePathToNodeIdx("ti"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g7")].stateValues.grid,
        ).eq("none");
    });

    it(
        "graphicalDescendantsForControls is renderer-agnostic",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph name="gDefault" addControls>
  <point>(3,4)</point>
</graph>

<graph name="gPrefigure" renderer="prefigure" addControls>
  <point>(3,4)</point>
</graph>

<graph name="gFiltered" addControls>
  <point addControls="none">(5,6)</point>
  <point draggable="false">(7,8)</point>
</graph>

<graph name="gNone" addControls="none">
  <point>(1,2)</point>
</graph>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const defaultControls =
                stateVariables[await resolvePathToNodeIdx("gDefault")]
                    .stateValues.graphicalDescendantsForControls;
            const prefigureControls =
                stateVariables[await resolvePathToNodeIdx("gPrefigure")]
                    .stateValues.graphicalDescendantsForControls;
            const filteredControls =
                stateVariables[await resolvePathToNodeIdx("gFiltered")]
                    .stateValues.graphicalDescendantsForControls;
            const noneControls =
                stateVariables[await resolvePathToNodeIdx("gNone")].stateValues
                    .graphicalDescendantsForControls;

            expect(defaultControls).to.have.length(1);
            expect(prefigureControls).to.have.length(1);

            expect(defaultControls[0].x).eq(3);
            expect(defaultControls[0].y).eq(4);
            expect(defaultControls[0].controlType).eq("point");
            expect(prefigureControls[0].x).eq(3);
            expect(prefigureControls[0].y).eq(4);
            expect(prefigureControls[0].controlType).eq("point");

            expect(filteredControls).to.have.length(0);
            expect(noneControls).to.have.length(0);
        },
    );

    it(
        "graphicalDescendantsForControls classifies shapes and normalizes modes",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph name="g" addControls>
  <triangle vertices="(0,0) (3,0) (0,3)" addControls="center" />
  <polygon vertices="(5,0) (6,0) (6,1)" addControls="center" />
  <rectangle
    vertices="(0,0) (4,2)"
    addControls="centerwidthandheight"
    draggable="false"
    verticesDraggable="true"
  />
  <vector tail="(0,0)" addControls="headandtail" tailDraggable="false">(2,3)</vector>
</graph>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const controls: GraphControlsClassificationTestItem[] =
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .graphicalDescendantsForControls;

            expect(controls).to.have.length(4);

            const triangleControls = controls.filter(
                (item) => item.controlType === "triangle",
            );
            const polygonControls = controls.filter(
                (item) => item.controlType === "polygon",
            );
            const rectangleControls = controls.filter(
                (item) => item.controlType === "rectangle",
            );
            const vectorControls = controls.filter(
                (item) => item.controlType === "vector",
            );

            expect(triangleControls).to.have.length(1);
            expect(triangleControls[0].triangleNumber).eq(1);

            expect(polygonControls).to.have.length(1);
            expect(polygonControls[0].polygonNumber).eq(1);

            expect(rectangleControls).to.have.length(1);
            expect(rectangleControls[0].addControls).eq("widthandheight");

            expect(vectorControls).to.have.length(1);
            expect(vectorControls[0].addControls).eq("headonly");
        },
    );

    it(
        "graphicalDescendantsForControls includes controlOrder with defaults and clamps",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph name="g" addControls>
  <point name="P2" labelIsName controlOrder="2">(1,1)</point>
  <vector
    name="V1"
    labelIsName
    tail="(0,0)"
    displacement="(2,3)"
    addControls="displacement"
    controlOrder="1"
  />
  <point name="P0" labelIsName>(3,3)</point>
  <point name="PNeg" labelIsName controlOrder="-5">(4,4)</point>
</graph>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const controls: { controlOrder: number }[] =
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .graphicalDescendantsForControls;

            expect(controls).to.have.length(4);
            expect(controls.map((item) => item.controlOrder)).eqls([
                2, 1, 0, 0,
            ]);
            expect(
                controls.every((item) => Number.isInteger(item.controlOrder)),
            ).eq(true);
        },
    );

    it(
        "graphicalDescendantsForControls includes avoidScientificNotation from descendants",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph name="g" addControls="inputsOnly">
  <point name="A" addControls="xOnly">(0.000000000007, 1)</point>
  <point name="B" addControls="xOnly" avoidScientificNotation>(0.000000000007, 1)</point>
</graph>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const controls: {
                controlType: string;
                avoidScientificNotation: boolean;
            }[] =
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .graphicalDescendantsForControls;

            const pointControls = controls.filter(
                (item) => item.controlType === "point",
            );

            expect(pointControls).to.have.length(2);
            expect(pointControls[0].avoidScientificNotation).eq(false);
            expect(pointControls[1].avoidScientificNotation).eq(true);
        },
    );

    it("fixed grids", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `

    <graph name="g1" grid="1 pi/2" displayDigits="4" />

    <p>grid x: <mathInput name="g2x" /></p>
    <p>grid y: <mathInput name="g2y" /></p>
    <graph name="g2" grid="$g2x $g2y" />

    <p>grid x: <mathInput name="g3x" /> <number name="g3xa" hide>$g3x</number></p>
    <p>grid y: <mathInput name="g3y" /> <number name="g3ya" hide>$g3y</number></p>
    <graph name="g3" grid="$g3xa $g3ya" />

    <p>grid x: <mathInput name="g4x" prefill="1" /></p>
    <p>grid y: <mathInput name="g4y" prefill="1" /></p>
    <graph name="g4" grid="2$g4x 3$g4y" displayDecimals="2" />

    <p>grid x: <mathInput name="g5x" prefill="1" /> <number name="g5xa">$g5x</number></p>
    <p>grid y: <mathInput name="g5y" prefill="1" /> <number name="g5ya">$g5y</number></p>
    <graph name="g5" grid="2$g5xa 3$g5ya" displayDecimals="2" />

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].stateValues.grid,
        ).eqls([1, Math.PI / 2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues.grid,
        ).eq("none");
        expect(
            stateVariables[await resolvePathToNodeIdx("g3")].stateValues.grid,
        ).eq("none");
        expect(
            stateVariables[await resolvePathToNodeIdx("g4")].stateValues.grid,
        ).eqls([2, 3]);
        expect(
            stateVariables[await resolvePathToNodeIdx("g5")].stateValues.grid,
        ).eqls([2, 3]);

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("g2x"),
            core,
        });
        await updateMathInputValue({
            latex: "1.5",
            componentIdx: await resolvePathToNodeIdx("g2y"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues.grid,
        ).eqls([3, 1.5]);

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("g3x"),
            core,
        });
        await updateMathInputValue({
            latex: "1.5",
            componentIdx: await resolvePathToNodeIdx("g3y"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g3")].stateValues.grid,
        ).eqls([3, 1.5]);

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("g4x"),
            core,
        });
        await updateMathInputValue({
            latex: "1.5",
            componentIdx: await resolvePathToNodeIdx("g4y"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g4")].stateValues.grid,
        ).eqls([3 * 2, 1.5 * 3]);

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("g5x"),
            core,
        });
        await updateMathInputValue({
            latex: "1.5",
            componentIdx: await resolvePathToNodeIdx("g5y"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g5")].stateValues.grid,
        ).eqls([3 * 2, 1.5 * 3]);

        await updateMathInputValue({
            latex: "3e/2",
            componentIdx: await resolvePathToNodeIdx("g2x"),
            core,
        });
        await updateMathInputValue({
            latex: "1.5\\pi",
            componentIdx: await resolvePathToNodeIdx("g2y"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues.grid,
        ).eqls([(3 * Math.E) / 2, 1.5 * Math.PI]);

        await updateMathInputValue({
            latex: "3e/2",
            componentIdx: await resolvePathToNodeIdx("g3x"),
            core,
        });
        await updateMathInputValue({
            latex: "1.5\\pi",
            componentIdx: await resolvePathToNodeIdx("g3y"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g3")].stateValues.grid,
        ).eqls([(3 * Math.E) / 2, 1.5 * Math.PI]);

        await updateMathInputValue({
            latex: "3\\pi/5",
            componentIdx: await resolvePathToNodeIdx("g4x"),
            core,
        });
        await updateMathInputValue({
            latex: "1.5e/6",
            componentIdx: await resolvePathToNodeIdx("g4y"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g4")].stateValues.grid,
        ).eqls([((3 * Math.PI) / 5) * 2, ((1.5 * Math.E) / 6) * 3]);

        await updateMathInputValue({
            latex: "3\\pi/5",
            componentIdx: await resolvePathToNodeIdx("g5x"),
            core,
        });
        await updateMathInputValue({
            latex: "1.5e/6",
            componentIdx: await resolvePathToNodeIdx("g5y"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g5")].stateValues.grid,
        ).eqls([((3 * Math.PI) / 5) * 2, ((1.5 * Math.E) / 6) * 3]);
    });

    it(
        "an unusable grid value warns instead of crashing",
        { tags: ["internal"] },
        async () => {
            // `grid` takes two positive numbers, separated as any list is
            // (Doenet/DoenetML#2492). Everything here is a way of getting that
            // wrong, including values whose pieces `me.fromText` cannot parse at
            // all (`(1`), which used to throw out of the state variable and take
            // down the whole document, and an empty entry (`1,,2`).
            const unusableValues = [
                "(1, 2)",
                "(1,2) (3,4)",
                "(1 2",
                "1,,2",
                "0 1",
                "1 -2",
                "foo bar",
                "1",
                "",
            ];

            for (const gridValue of unusableValues) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `<graph name="g" grid="${gridValue}" />`,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("g")].stateValues
                        .grid,
                    `grid="${gridValue}"`,
                ).eq("none");

                const diagnostics = getDiagnosticsByType(core);
                expect(diagnostics.errors.length, `grid="${gridValue}"`).eq(0);
                // Brackets that don't balance (`(1 2`) also give their own
                // warning, `doenet-i0058`, which says why the value was read as
                // it was.
                const gridWarnings = diagnostics.warnings.filter(
                    (w) => w.code !== "doenet-i0058",
                );
                expect(
                    diagnostics.warnings.length - gridWarnings.length,
                    `grid="${gridValue}"`,
                ).eq(gridValue === "(1 2" ? 1 : 0);
                expect(gridWarnings.length, `grid="${gridValue}"`).eq(1);
                expect(gridWarnings[0].code, `grid="${gridValue}"`).eq(
                    "doenet-w0119",
                );
                expect(gridWarnings[0].message, `grid="${gridValue}"`).contain(
                    `cannot interpret grid="${gridValue}"`,
                );
            }
        },
    );

    it(
        "a usable grid value warns about nothing",
        { tags: ["internal"] },
        async () => {
            // The value each of these resolves to is what the definition produced
            // before it was refactored into a single product loop.
            const usableValues: [string, string | number[]][] = [
                ["none", "none"],
                ["medium", "medium"],
                ["dense", "dense"],
                ["true", "medium"],
                ["false", "none"],
                ["MEDIUM", "medium"],
                ["1 pi/2", [1, Math.PI / 2]],
                ["  2   3  ", [2, 3]],
                ["2/3 3/4", [2 / 3, 3 / 4]],
                ["1, 2", [1, 2]],
                ["pi / 2, 1", [Math.PI / 2, 1]],
            ];

            for (const [gridValue, expectedGrid] of usableValues) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `<graph name="g" grid="${gridValue}" />`,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("g")].stateValues
                        .grid,
                    `grid="${gridValue}"`,
                ).eqls(expectedGrid);

                expect(
                    getDiagnosticsByType(core).warnings.length,
                    `grid="${gridValue}"`,
                ).eq(0);
            }

            // A bare `grid` carries no value of its own, so it never reaches the
            // pieces the definition splits apart. It is still `medium`.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<graph name="g" grid />`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .grid,
            ).eq("medium");
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
        },
    );

    it(
        "a grid value from a reference is an info, not a warning",
        { tags: [...principle("DIAGNOSTICS-2.2"), "internal"] },
        async () => {
            // An unusable value coming from a reference is normally an input the
            // reader has not filled in yet, so it must not warn on load — only a
            // value the author spelled out in full does. A reference is also how a
            // graph gets a grid the reader chooses, so an unusable one is not even
            // reliably a mistake: `$ti` below is unusable until the reader types
            // `dense` into it. So it is an info, there while the value is
            // unusable and gone when it is not (DIAGNOSTICS-2.2).
            const gridInfos = () =>
                getDiagnosticsByType(core)
                    .infos.filter((d: any) => d.code === "doenet-w0119")
                    .map((d: any) => d.position?.start.line)
                    .sort();
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="gx" />
    <mathInput name="gy" />
    <graph name="g" grid="$gx $gy" />
    <graph name="g2" grid="2$gx 3$gy" />
    <textInput name="ti" />
    <graph name="g3" grid="$ti" />
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .grid,
            ).eq("none");
            expect(
                stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                    .grid,
            ).eq("none");
            expect(
                stateVariables[await resolvePathToNodeIdx("g3")].stateValues
                    .grid,
            ).eq("none");
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
            expect(gridInfos()).eqls([4, 5, 7]);

            // Filling the inputs in still produces the grid it always did.
            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("gx"),
                core,
            });
            await updateMathInputValue({
                latex: "1.5",
                componentIdx: await resolvePathToNodeIdx("gy"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .grid,
            ).eqls([3, 1.5]);
            expect(
                stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                    .grid,
            ).eqls([6, 4.5]);
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
            expect(gridInfos()).eqls([7]);

            // A reader who types a value the graph cannot use gets no grid and
            // still no warning, only an info: the mistake is not the author's to
            // fix.
            await updateMathInputValue({
                latex: "-1",
                componentIdx: await resolvePathToNodeIdx("gx"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .grid,
            ).eq("none");
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
            expect(gridInfos()).eqls([4, 5, 7]);

            // A single reference is the one way an author gets a reader-chosen
            // `none`/`medium`/`dense`, so it must not be reported as unusable just
            // because it cannot be split into two spacings.
            await updateTextInputValue({
                text: "dense",
                componentIdx: await resolvePathToNodeIdx("ti"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("g3")].stateValues
                    .grid,
            ).eq("dense");
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
            expect(gridInfos()).eqls([4, 5]);
        },
    );

    it(
        "a grid the attribute cannot hold is not quoted back at the author",
        { tags: ["internal"] },
        async () => {
            // A `<point>` is not something a text attribute can hold, so it never
            // reaches the grid definition: it is dropped from the attribute's
            // children and from its value alike, leaving an empty value behind.
            // Core already reports the attribute's format; quoting the remnant of
            // the dropped child back as if the author had typed it would be a
            // second warning saying something that was never written.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<point name="p" /><graph name="g" grid="$p" />`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .grid,
            ).eq("none");

            const warnings = getDiagnosticsByType(core).warnings;
            expect(warnings.length).eq(1);
            expect(warnings[0].code).eq("doenet-w0106");
            expect(warnings[0].message).contain(
                "Invalid format for attribute grid of `<graph>`",
            );
        },
    );

    it(
        "a graph's grid is kept by a copy of what holds it, and is not a property, so `$g.grid` is an error (TYPES-1.1, DIAGNOSTICS-2.1)",
        { tags: [...principle("DIAGNOSTICS-2.1"), "changed", "internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <section name="sec">
        <graph grid="1 2" name="g" />
    </section>

    <section extend="$sec" name="sec2" />
    <p name="p">$g.grid</p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .grid,
            ).eqls([1, 2]);
            expect(
                stateVariables[await resolvePathToNodeIdx("sec2.g")].stateValues
                    .grid,
            ).eqls([1, 2]);

            // Its type would follow its value (a text or a list of numbers), so
            // it is not a property until someone asks for it (TYPES-2.1):
            // a property a `<graph>` doesn't have, the error at load (DIAGNOSTICS-2.7).
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("");
            expect(
                (core as any).core.diagnostics
                    .filter((d: any) => d.type !== "accessibility")
                    .map((d: any) => d.code),
            ).eqls(["doenet-e0106"]);
        },
    );

    // check for bug in placeholder adapter
    it(
        "graph with label as submitted response, createComponentOfType specified (ANSWERS-1.2, VALUES-1.2)",
        { tags: [...principle("ANSWERS-1.2"), "changed", "internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph name="graph1">
      <xLabel><math extend="$x.submittedResponse" /></xLabel>
      <yLabel>y</yLabel>
    </graph>

    <answer name="x">x</answer>
    `,
            });

            // not sure what to test as don't know how to check renderer...
            // but main thing is that don't have an error

            // the submitted response is a blank math before a submission (ANSWERS-1.2)
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("graph1")].stateValues
                    .xLabel,
            ).eq("\\(\uff3f\\)");

            let mathinputIdx =
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .inputChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "x",
                componentIdx: mathinputIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("x"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("graph1")].stateValues
                    .xLabel,
            ).eq("\\(x\\)");
        },
    );

    it("display tick labels", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" displayXAxisTickLabels="$b1" displayYAxisTickLabels="$b2"/>
    <booleanInput name="b1" />
    <booleanInput name="b2" prefill="true" />


    `,
        });

        // not sure what to test as don't know how to check renderer...
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxisTickLabels,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxisTickLabels,
        ).eq(true);

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxisTickLabels,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxisTickLabels,
        ).eq(true);

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxisTickLabels,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxisTickLabels,
        ).eq(false);

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxisTickLabels,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxisTickLabels,
        ).eq(false);

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxisTickLabels,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxisTickLabels,
        ).eq(true);
    });

    it("display axis ticks defaults", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxisTicks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxisTicks,
        ).eq(true);
    });

    it("display ticks and tick fallback behavior", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g1" displayXAxisTicks="$ticks1" displayYAxisTicks="$ticks1" />
    <graph name="g2" displayXAxisTicks="$ticks2" displayYAxisTicks="$ticks2" displayXAxisTickLabels="$labels2" />
    <booleanInput name="ticks1" prefill="true" />
    <booleanInput name="ticks2" prefill="false" />
    <booleanInput name="labels2" prefill="true" />
    `,
        });

        // Test initial values for displayXAxisTicks and displayYAxisTicks
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].stateValues
                .displayXAxisTicks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].stateValues
                .displayYAxisTicks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayXAxisTicks,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayYAxisTicks,
        ).eq(false);

        // Test inheritance: when displayXAxisTickLabels is not specified, it inherits from displayXAxisTicks
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].stateValues
                .displayXAxisTickLabels,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].stateValues
                .displayYAxisTickLabels,
        ).eq(true);

        // Test override: when displayXAxisTickLabels is explicitly set, it does not follow displayXAxisTicks
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayXAxisTickLabels,
        ).eq(true);
        // displayYAxisTickLabels is not specified, so it inherits from displayYAxisTicks
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayYAxisTickLabels,
        ).eq(false);

        // Toggle ticks1 to false
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("ticks1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        // displayXAxisTickLabels and displayYAxisTickLabels should now follow displayXAxisTicks = false
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].stateValues
                .displayXAxisTicks,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].stateValues
                .displayXAxisTickLabels,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].stateValues
                .displayYAxisTicks,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].stateValues
                .displayYAxisTickLabels,
        ).eq(false);

        // g2: displayXAxisTickLabels explicitly set to true should remain true even though displayXAxisTicks is false
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayXAxisTickLabels,
        ).eq(true);
        // displayYAxisTickLabels should follow displayYAxisTicks = false
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayYAxisTickLabels,
        ).eq(false);

        // Toggle ticks2 to true - displayYAxisTickLabels should now inherit and become true
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("ticks2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayXAxisTicks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayYAxisTicks,
        ).eq(true);
        // displayXAxisTickLabels still explicitly true
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayXAxisTickLabels,
        ).eq(true);
        // displayYAxisTickLabels now inherits from displayYAxisTicks (true)
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayYAxisTickLabels,
        ).eq(true);

        // Toggle labels2 to false - displayXAxisTickLabels should now be false (explicit override applies)
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("labels2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayXAxisTickLabels,
        ).eq(false);
        // displayYAxisTickLabels still true (inherits from displayYAxisTicks)
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayYAxisTickLabels,
        ).eq(true);

        // Toggle ticks2 back to false - displayYAxisTickLabels should now be false (inherited)
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("ticks2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayXAxisTicks,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayYAxisTicks,
        ).eq(false);
        // displayXAxisTickLabels still false (explicit)
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayXAxisTickLabels,
        ).eq(false);
        // displayYAxisTickLabels now false (inherited from displayYAxisTicks)
        expect(
            stateVariables[await resolvePathToNodeIdx("g2")].stateValues
                .displayYAxisTickLabels,
        ).eq(false);
    });

    it("graph sizes", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" />

    <graph name="gtiny" size="tiny" />
    <graph name="gsmall" size="small" />
    <graph name="gmedium" size="medium" />
    <graph name="glarge" size="large" />
    <graph name="gfull" size="full" />
    <graph name="ginvalid" size="invalid" />

    <graph name="ga10" width="10" />
    <graph name="ga100" width="100" />
    <graph name="ga200" width="200" />
    <graph name="ga300" width="300" />
    <graph name="ga400" width="400" />
    <graph name="ga500" width="500" />
    <graph name="ga600" width="600" />
    <graph name="ga700" width="700" />
    <graph name="ga800" width="800" />
    <graph name="ga900" width="900" />
    <graph name="ga10000" width="10000" />

    <graph name="gp1" width="1%" />
    <graph name="gp10" width="10%" />
    <graph name="gp20" width="20%" />
    <graph name="gp30" width="30%" />
    <graph name="gp40" width="40%" />
    <graph name="gp50" width="50%" />
    <graph name="gp60" width="60%" />
    <graph name="gp70" width="70%" />
    <graph name="gp80" width="80%" />
    <graph name="gp90" width="90%" />
    <graph name="gp100" width="100%" />
    <graph name="gp1000" width="1000%" />

    <graph name="gbadwidth" width="bad" />

    `,
        });

        let expectedSizes = {
            g: "medium",
            gtiny: "tiny",
            gsmall: "small",
            gmedium: "medium",
            glarge: "large",
            gfull: "full",
            ginvalid: "medium",
            ga10: "tiny",
            ga100: "tiny",
            ga200: "small",
            ga300: "small",
            ga400: "medium",
            ga500: "medium",
            ga600: "large",
            ga700: "large",
            ga800: "full",
            ga900: "full",
            ga10000: "full",
            gp1: "tiny",
            gp10: "tiny",
            gp20: "small",
            gp30: "small",
            gp40: "small",
            gp50: "medium",
            gp60: "medium",
            gp70: "large",
            gp80: "large",
            gp90: "full",
            gp100: "full",
            gp1000: "full",
            gbadwidth: "medium",
        };

        let stateVariables = await core.returnAllStateVariables(false, true);
        for (let name in expectedSizes) {
            expect(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .size,
            ).eq(expectedSizes[name as keyof typeof expectedSizes]);
            expect(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .width.size,
            ).eq(
                widthsBySize[expectedSizes[name as keyof typeof expectedSizes]],
            );
        }
    });

    it("horizontal align", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" />
    <graph name="gleft" horizontalAlign="left" />
    <graph name="gright" horizontalAlign="right" />
    <graph name="gcenter" horizontalAlign="center" />
    <graph name="ginvalid" horizontalAlign="invalid" />

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .horizontalAlign,
        ).eq("center");
        expect(
            stateVariables[await resolvePathToNodeIdx("gleft")].stateValues
                .horizontalAlign,
        ).eq("left");
        expect(
            stateVariables[await resolvePathToNodeIdx("gright")].stateValues
                .horizontalAlign,
        ).eq("right");
        expect(
            stateVariables[await resolvePathToNodeIdx("gcenter")].stateValues
                .horizontalAlign,
        ).eq("center");
        expect(
            stateVariables[await resolvePathToNodeIdx("ginvalid")].stateValues
                .horizontalAlign,
        ).eq("center");
    });

    it("displayMode", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" />
    <graph name="ginline" displayMode="inline" />
    <graph name="gblock" displayMode="block" />
    <graph name="ginvalid" displayMode="invalid" />

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayMode,
        ).eq("block");
        expect(
            stateVariables[await resolvePathToNodeIdx("ginline")].stateValues
                .displayMode,
        ).eq("inline");
        expect(
            stateVariables[await resolvePathToNodeIdx("gblock")].stateValues
                .displayMode,
        ).eq("block");
        expect(
            stateVariables[await resolvePathToNodeIdx("ginvalid")].stateValues
                .displayMode,
        ).eq("block");
    });

    it("display axes", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" displayXAxis="$b1" displayYAxis="$b2"/>
    <booleanInput name="b1" />
    <booleanInput name="b2" prefill="true" />
    `,
        });
        // displayXAxis/displayYAxis accept "full"/"none"/"positiveOnly"/"negativeOnly"
        // as literal string values in DoenetML (see the "displayXAxis and displayYAxis
        // accept positiveOnly and negativeOnly" test below). When bound to a
        // booleanInput (e.g. displayXAxis="$b1"), the boolean is mapped through the
        // attribute's valueForTrue/valueForFalse ("full"/"none"), so the axis tracks
        // the boolean's value dynamically.
        //
        // b1 has no prefill (false -> "none"); b2 has prefill="true" (true -> "full").
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxis,
        ).eq("none");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxis,
        ).eq("full");
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxis,
        ).eq("full");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxis,
        ).eq("full");
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxis,
        ).eq("full");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxis,
        ).eq("none");
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxis,
        ).eq("none");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxis,
        ).eq("none");
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayXAxis,
        ).eq("none");
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .displayYAxis,
        ).eq("full");
    });

    it("display navigation bar", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" showNavigation="$b"/>
    <booleanInput name="b" />

    `,
        });

        // not sure what to test as don't know how to check renderer...
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .showNavigation,
        ).eq(false);

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .showNavigation,
        ).eq(true);

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .showNavigation,
        ).eq(false);
    });

    it("display digits and decimals, overwrite in copies", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" size="small" xMin="-45.03232523423" xMax="8.2857234234" yMin="-5.582342383823423" yMax="7.83710375032" />
    <graph name="gdg3" displayDigits="5" extend="$g" />
    <graph name="gdc5" displayDecimals="5" extend="$g" />
    <graph name="gdg3a" displayDigits="5" extend="$gdc5" />
    <graph name="gdc5a" displayDecimals="5" extend="$gdg3" />
    <graph name="gdg3b" displayDigits="5" extend="$gdc5a" />
    <graph name="gdc5b" displayDecimals="5" extend="$gdg3a" />

    <p name="p">$g.xMin, $g.xMax, $g.yMin, $g.yMax</p>

    <p name="pdg3">$gdg3.xMin, $gdg3.xMax, $gdg3.yMin, $gdg3.yMax</p>
    <p name="pdg3a">$gdg3a.xMin, $gdg3a.xMax, $gdg3a.yMin, $gdg3a.yMax</p>
    <p name="pdg3b">$gdg3b.xMin, $gdg3b.xMax, $gdg3b.yMin, $gdg3b.yMax</p>
    <p name="pdg3c"><setup><graph extend="$g" name="g5" displayDigits="5" /></setup>$g5.xMin, $g5.xMax, $g5.yMin, $g5.yMax</p>
    <p name="pdg3d"><setup><graph extend="$gdc5" name="gdc55" displayDigits="5" /></setup>$gdc55.xMin, $gdc55.xMax, $gdc55.yMin, $gdc55.yMax</p>

    <p name="pdc5">$gdc5.xMin, $gdc5.xMax, $gdc5.yMin, $gdc5.yMax</p>
    <p name="pdc5a">$gdc5a.xMin, $gdc5a.xMax, $gdc5a.yMin, $gdc5a.yMax</p>
    <p name="pdc5b">$gdc5b.xMin, $gdc5b.xMax, $gdc5b.yMin, $gdc5b.yMax</p>
    <p name="pdc5c"><setup><graph extend="$g" name="g5" displayDecimals="5" /></setup>$g5.xMin, $g5.xMax, $g5.yMin, $g5.yMax</p>
    <p name="pdc5d"><setup><graph extend="$gdg3" name="gdg35" displayDecimals="5" /></setup>$gdg35.xMin, $gdg35.xMax, $gdg35.yMin, $gdg35.yMax</p>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("-45.03, 8.29, -5.58, 7.84");

        expect(
            stateVariables[await resolvePathToNodeIdx("pdg3")].stateValues.text,
        ).eq("-45.032, 8.2857, -5.5823, 7.8371");
        expect(
            stateVariables[await resolvePathToNodeIdx("pdg3b")].stateValues
                .text,
        ).eq("-45.032, 8.2857, -5.5823, 7.8371");
        expect(
            stateVariables[await resolvePathToNodeIdx("pdg3c")].stateValues
                .text,
        ).eq("-45.032, 8.2857, -5.5823, 7.8371");
        expect(
            stateVariables[await resolvePathToNodeIdx("pdg3d")].stateValues
                .text,
        ).eq("-45.032, 8.2857, -5.5823, 7.8371");
        expect(
            stateVariables[await resolvePathToNodeIdx("pdc5")].stateValues.text,
        ).eq("-45.03233, 8.28572, -5.58234, 7.8371");
        expect(
            stateVariables[await resolvePathToNodeIdx("pdc5b")].stateValues
                .text,
        ).eq("-45.03233, 8.28572, -5.58234, 7.8371");
        expect(
            stateVariables[await resolvePathToNodeIdx("pdc5c")].stateValues
                .text,
        ).eq("-45.03233, 8.28572, -5.58234, 7.8371");
        expect(
            stateVariables[await resolvePathToNodeIdx("pdc5d")].stateValues
                .text,
        ).eq("-45.03233, 8.28572, -5.58234, 7.8371");
    });

    it("show border", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph/>
    
    <graph showBorder/>
    
    <graph showBorder="false"/>
    `,
        });

        // not sure what to test as don't know how to check renderer...
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("_graph1")].stateValues
                .showBorder,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("_graph2")].stateValues
                .showBorder,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("_graph3")].stateValues
                .showBorder,
        ).eq(false);
    });

    it("graph inside graph renders children in parent graph", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g1">
      <vector tail="(3,4)">(4,-5)</vector>
      <graph name="g1inner" xMin="-2" xMax="5" yMin="-3" yMax="4">
        <point>(6,9)
            <constrainToGraph />
        </point>
      </graph>
    </graph>
    
    <graph xMin="-15" xMax="15" yMin="-15" yMax="15" name="g2">
      <circle center="(-5,-4)" />
      $g1
    </graph>
    
  `,
        });

        // Not sure what to test as the interesting part is the graph renderer
        // The only new part from core is that the inner graph ignores its xmin, etc. attributes
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1inner")].stateValues
                .xMin,
        ).eq(-10);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1inner")].stateValues
                .xMax,
        ).eq(10);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1inner")].stateValues
                .yMin,
        ).eq(-10);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1inner")].stateValues
                .yMax,
        ).eq(10);
    });

    it("fixed graph implies fixAxes", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" fixed />
    
    <boolean extend="$g.fixAxes" name="fixAxes" />

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues.fixed,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues.fixAxes,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("fixAxes")].stateValues
                .value,
        ).eq(true);
    });

    it("accessibility diagnostic if no short description specified and decorative is not set", async () => {
        let { core } = await createTestCore({
            doenetML: `
<graph name="graph1" />
            `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
        expect(diagnosticsByType.accessibility.length).eq(1);
        expect(diagnosticsByType.accessibility[0].level).eq(1);

        expect(diagnosticsByType.accessibility[0].message).contain(
            "`<graph>` must either have a short description or be specified as decorative",
        );
        // Diagnostic range is narrowed to the opening tag (`<graph`) so the
        // editor squiggle and hover only cover the tag name itself.
        expect(diagnosticsByType.accessibility[0].position.start.line).eq(2);
        expect(diagnosticsByType.accessibility[0].position.start.column).eq(1);
        expect(diagnosticsByType.accessibility[0].position.end.line).eq(2);
        expect(diagnosticsByType.accessibility[0].position.end.column).eq(7);
    });

    it("with description", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p><graph name="graph">
        <shortDescription>Hi</shortDescription>
        <description>
            <p>Hello!</p>
        </description>
    </graph></p>

     `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("graph")].stateValues
                .childIndicesToRender,
        ).eqls([1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("graph")].activeChildren
                .length,
        ).eq(2);

        expect(
            stateVariables[await resolvePathToNodeIdx("graph")]
                .activeChildren[1].componentType,
        ).eq("description");
    });

    async function runConsecutiveRegularPolygonCenterMoves({
        includeCenterParagraph,
    }: {
        includeCenterParagraph: boolean;
    }) {
        function evaluateCoordinatePair(
            values: {
                evaluate_to_constant: () => number;
            }[],
        ): [number, number] {
            const [x, y] = values.map((value) => value.evaluate_to_constant());
            return [x, y];
        }

        const centerParagraph = includeCenterParagraph
            ? "\n    <p>Center: $rg.center</p>"
            : "";

        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g" addControls>
      <regularPolygon name="rg" vertices="(4,5) (-3,2)" numSides="3" />
    </graph>
    <p>Vertices: $rg.vertices</p>${centerParagraph}
    `,
        });

        const rgIdx = await resolvePathToNodeIdx("rg");

        let stateVariables = await core.returnAllStateVariables(false, true);
        let rgStateVars = stateVariables[rgIdx].stateValues;

        // Read initial values once, then perform back-to-back actions.
        let initialCenter = evaluateCoordinatePair(rgStateVars.center);
        let initialCircumradius = rgStateVars.circumRadius;

        // Move center to (-1, initialCenter[1])
        await movePolygonCenter({
            componentIdx: rgIdx,
            center: [-1, initialCenter[1]],
            core,
        });

        // Now move center to (-2, initialCenter[1]) -- this is where the bug appeared
        await movePolygonCenter({
            componentIdx: rgIdx,
            center: [-2, initialCenter[1]],
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        rgStateVars = stateVariables[rgIdx].stateValues;

        let center2 = evaluateCoordinatePair(rgStateVars.center);
        let circumradius2 = rgStateVars.circumRadius;

        expect(center2[0]).toBeCloseTo(-2, 5);
        expect(center2[1]).toBeCloseTo(initialCenter[1], 5);
        expect(circumradius2).toBeCloseTo(initialCircumradius, 5);
    }

    it("regularPolygon center control with consecutive moves and no intermediate state read (with $rg.center)", async () => {
        await runConsecutiveRegularPolygonCenterMoves({
            includeCenterParagraph: true,
        });
    });

    it("regularPolygon center control with consecutive moves and no intermediate state read (without $rg.center)", async () => {
        await runConsecutiveRegularPolygonCenterMoves({
            includeCenterParagraph: false,
        });
    });

    it("displayXAxis and displayYAxis accept positiveOnly and negativeOnly", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g1" displayXAxis="positiveOnly" displayYAxis="negativeOnly">
      <point xs="2 3"/>
    </graph>
    <graph name="g2" displayXAxis="full" displayYAxis="none">
      <point xs="2 3"/>
    </graph>
    <graph name="g3" displayXAxis="true" displayYAxis="false">
      <point xs="2 3"/>
    </graph>
    `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);

        let g1Idx = await resolvePathToNodeIdx("g1");
        expect(stateVariables[g1Idx].stateValues.displayXAxis).eq(
            "positiveonly",
        );
        expect(stateVariables[g1Idx].stateValues.displayYAxis).eq(
            "negativeonly",
        );

        let g2Idx = await resolvePathToNodeIdx("g2");
        expect(stateVariables[g2Idx].stateValues.displayXAxis).eq("full");
        expect(stateVariables[g2Idx].stateValues.displayYAxis).eq("none");

        // backward compatibility: old true/false values should still map correctly
        let g3Idx = await resolvePathToNodeIdx("g3");
        expect(stateVariables[g3Idx].stateValues.displayXAxis).eq("full");
        expect(stateVariables[g3Idx].stateValues.displayYAxis).eq("none");
    });

    it("dynamically changes displayXAxis and displayYAxis through choiceInput", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <choiceInput name="disp">
      <choice>full</choice>
      <choice>none</choice>
      <choice>positiveOnly</choice>
      <choice>negativeOnly</choice>
    </choiceInput>
    <graph name="g" displayXAxis="$disp" displayYAxis="$disp" />
    `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);
        let gIdx = await resolvePathToNodeIdx("g");
        let dispIdx = await resolvePathToNodeIdx("disp");

        // Initial choice is full
        expect(stateVariables[gIdx].stateValues.displayXAxis).eq("full");
        expect(stateVariables[gIdx].stateValues.displayYAxis).eq("full");

        // Switch to none (choice index 1, 1-based: [2])
        await updateSelectedIndices({
            selectedIndices: [2],
            componentIdx: dispIdx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[gIdx].stateValues.displayXAxis).eq("none");
        expect(stateVariables[gIdx].stateValues.displayYAxis).eq("none");

        // Switch to positiveOnly (choice index 2, 1-based: [3])
        await updateSelectedIndices({
            selectedIndices: [3],
            componentIdx: dispIdx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[gIdx].stateValues.displayXAxis).eq(
            "positiveonly",
        );
        expect(stateVariables[gIdx].stateValues.displayYAxis).eq(
            "positiveonly",
        );

        // Switch to negativeOnly (choice index 3, 1-based: [4])
        await updateSelectedIndices({
            selectedIndices: [4],
            componentIdx: dispIdx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[gIdx].stateValues.displayXAxis).eq(
            "negativeonly",
        );
        expect(stateVariables[gIdx].stateValues.displayYAxis).eq(
            "negativeonly",
        );
    });
});
