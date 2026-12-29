import { describe, expect, it } from "vitest";
import { lezerToDast } from "@doenet/parser";
import type { DastElement } from "@doenet/parser";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import { getDiagnosticsByType } from "../utils/diagnostics";
import {
    getGraphRendererState,
    getPrefigureXML,
    getWarnings,
} from "./graph-prefigure.helpers";
import { generateAnnotationSkeletonSnippet } from "../../../../lsp-tools/src/auto-completer/methods/generate-annotation-skeleton";
import { nextAvailableConceptualAnnotationRef } from "../../utils/prefigure/annotations";
import {
    prefigureGraph,
    withStyleDefinitions,
} from "./graph-prefigure.fixtures";

function getFirstGraphElement(source: string): DastElement {
    const dast = lezerToDast(source);
    const graphElement = dast.children.find(
        (child) => child.type === "element" && child.name === "graph",
    );

    if (!graphElement || graphElement.type !== "element") {
        throw new Error("Expected source to contain a <graph> element.");
    }

    return graphElement;
}

async function expectGeneratedAnnotationTextResolves(
    componentDoenetML: string,
    expectedText: string,
) {
    const graphSourceForSnippet = `<graph renderer="prefigure">${componentDoenetML}</graph>`;
    const graphElement = getFirstGraphElement(graphSourceForSnippet);
    const snippet = generateAnnotationSkeletonSnippet(graphElement);

    expect(snippet).toBeTruthy();

    const prefigureXML = await getPrefigureXML(
        prefigureGraph(`${componentDoenetML}\n  ${snippet!.snippet}`),
    );

    expect(prefigureXML).toContain(`<annotations>`);
    expect(prefigureXML).toContain(expectedText);
}

describe("Graph prefigure renderer core @group4", () => {
    it("renderer=doenet leaves prefigureXML null", async () => {
        const { graphState } =
            await getGraphRendererState(`<graph name="g" />`);

        expect(graphState.renderer).eq("doenet");
        expect(graphState.effectiveRenderer).eq("doenet");
        expect(graphState.prefigureXML).eq(null);
    });

    it("renderer=prefigure emits prefigureXML payload", async () => {
        const { graphState, prefigureXML } = await getGraphRendererState(
            prefigureGraph(""),
        );

        expect(graphState.renderer).eq("prefigure");
        expect(graphState.effectiveRenderer).eq("prefigure");

        expect(typeof prefigureXML).eq("string");
        expect(prefigureXML).toContain("<diagram");
        expect(prefigureXML).toContain("dimensions=");
        expect(prefigureXML).toContain("<coordinates");
        expect(prefigureXML).toContain("bbox=");
        expect(prefigureXML).toContain("<axes");
    });

    it("renderer=prefigure empty graph has exact XML baseline", async () => {
        const prefigureXML = await getPrefigureXML(prefigureGraph(""));

        expect(prefigureXML).eq(
            `<diagram dimensions="(425,425)"><coordinates bbox="(-10,-10,10,10)"><axes axes="all" /></coordinates><annotations></annotations></diagram>`,
        );
    });

    it("renderer=prefigure xMin updates bbox with computed defaults", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph("", { attrs: 'xMin="0"' }),
        );

        expect(prefigureXML).eq(
            `<diagram dimensions="(425,425)"><coordinates bbox="(0,-10,10,10)"><axes axes="all" /></coordinates><annotations></annotations></diagram>`,
        );
    });

    it("renderer=prefigure size and aspectRatio control dimensions", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph("", { attrs: 'size="full" aspectRatio="2"' }),
        );

        expect(prefigureXML).eq(
            `<diagram dimensions="(850,425)"><coordinates bbox="(-10,-10,10,10)"><axes axes="all" /></coordinates><annotations></annotations></diagram>`,
        );
    });

    it("renderer=prefigure maps axis visibility to horizontal/vertical axes", async () => {
        const gxPrefigureXML = await getPrefigureXML(
            `
<graph name="gx" renderer="prefigure" displayXAxis="true" displayYAxis="false" />
<graph name="gy" renderer="prefigure" displayXAxis="false" displayYAxis="true" />
`,
            "gx",
        );
        const gyPrefigureXML = await getPrefigureXML(
            `
<graph name="gx" renderer="prefigure" displayXAxis="true" displayYAxis="false" />
<graph name="gy" renderer="prefigure" displayXAxis="false" displayYAxis="true" />
`,
            "gy",
        );

        expect(gxPrefigureXML).eq(
            `<diagram dimensions="(425,425)"><coordinates bbox="(-10,-10,10,10)"><axes axes="horizontal" /></coordinates><annotations></annotations></diagram>`,
        );
        expect(gyPrefigureXML).eq(
            `<diagram dimensions="(425,425)"><coordinates bbox="(-10,-10,10,10)"><axes axes="vertical" /></coordinates><annotations></annotations></diagram>`,
        );
    });

    it("renderer=prefigure with both axes hidden emits no axes element", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph("", {
                attrs: 'displayXAxis="false" displayYAxis="false"',
            }),
        );

        expect(prefigureXML).eq(
            `<diagram dimensions="(425,425)"><coordinates bbox="(-10,-10,10,10)"></coordinates><annotations></annotations></diagram>`,
        );
    });

    it("renderer=prefigure warns for unsupported graph axis label positions", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph("<xLabel>time</xLabel>\n  <yLabel>value</yLabel>", {
                attrs: 'xLabelPosition="left" yLabelPosition="bottom"',
            }),
        );

        expect(prefigureXML).toContain(`<axes axes="all">`);
        expect(prefigureXML).toContain(
            `<xlabel alignment="nw" color="currentColor">time</xlabel>`,
        );
        expect(prefigureXML).toContain(
            `<ylabel alignment="se" color="currentColor">value</ylabel>`,
        );

        const diagnosticsByType = await getWarnings(
            prefigureGraph(
                "<xLabel>time</xLabel>\n    <yLabel>value</yLabel>",
                { attrs: 'xLabelPosition="left" yLabelPosition="bottom"' },
            ),
        );
        expect(diagnosticsByType.errors.length).eq(0);
        expect(
            diagnosticsByType.warnings.some((x) =>
                x.message.includes(
                    'xLabelPosition="left" is not supported in prefigure renderer',
                ),
            ),
        ).eq(true);
        expect(
            diagnosticsByType.warnings.some((x) =>
                x.message.includes(
                    'yLabelPosition="bottom" is not supported in prefigure renderer',
                ),
            ),
        ).eq(true);
    });

    it("renderer=prefigure descendant warning includes position", async () => {
        const { core } = await createTestCore({
            doenetML: withStyleDefinitions(
                '        <styleDefinition styleNumber="7" markerStyle="triangleRight" markerColor="purple" />',
                prefigureGraph('<point styleNumber="7">(1,2)</point>'),
            ),
        });

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).toBeGreaterThan(0);

        const warningWithPosition = diagnosticsByType.warnings.find(
            (x) => x.position,
        );

        expect(warningWithPosition).toBeDefined();
        expect(warningWithPosition?.position).toBeDefined();
        expect(warningWithPosition?.position?.start?.line).toBeGreaterThan(0);
        expect(warningWithPosition?.position?.start?.column).toBeGreaterThan(0);
    });

    it("renderer=prefigure triangle marker warning has exact position", async () => {
        const { core } = await createTestCore({
            doenetML: withStyleDefinitions(
                '        <styleDefinition styleNumber="7" markerStyle="triangleRight" markerColor="purple" />',
                prefigureGraph('<point styleNumber="7">(1,2)</point>'),
            ),
        });

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.errors.length).eq(0);

        const triangleWarning = diagnosticsByType.warnings.find(
            (x) =>
                x.message.includes("marker style") &&
                x.message.includes("mapped to PreFigure style") &&
                x.message.includes("diamond"),
        );

        expect(triangleWarning).toBeDefined();
        expect(triangleWarning?.position).toBeDefined();
        expect(triangleWarning?.position?.start?.line).eq(7);
        expect(triangleWarning?.position?.start?.column).eq(1);

        // `pushWarning` builds every PreFigure conversion warning on its
        // callers' behalf, so the code and arguments are the only evidence
        // that the sentence came from the catalog — and the half the main
        // thread re-renders from. `subject` is precomposed because it holds
        // only a tag name and punctuation, nothing a translation would touch.
        expect(triangleWarning?.code).eq("doenet-w0093");
        expect(triangleWarning?.args?.subject).eq("<point>");
        // Lower-cased upstream of the warning, which is why the message quotes
        // it rather than echoing what the author typed.
        expect(triangleWarning?.args?.markerStyle).eq("triangleright");
    });

    it("renderer=prefigure maps graph axis labels with latex to m tags", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                "<xLabel><m>x^2</m></xLabel>\n  <yLabel><m>y_1</m></yLabel>",
            ),
        );

        expect(prefigureXML).toContain(`<axes axes="all">`);
        expect(prefigureXML).toContain(
            `<xlabel alignment="nw" color="currentColor"><m>`,
        );
        expect(prefigureXML).toContain(
            `<ylabel alignment="se" color="currentColor"><m>`,
        );
        expect(prefigureXML).toContain(`x^2`);
        expect(prefigureXML).toContain(`y_1`);
    });

    it("renderer=prefigure axis labels snapshot", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                "<xLabel><m>x^2</m></xLabel>\n  <yLabel><m>y_1</m></yLabel>",
            ),
        );

        expect(prefigureXML).toMatchInlineSnapshot(
            `"<diagram dimensions="(425,425)"><coordinates bbox="(-10,-10,10,10)"><axes axes="all"><xlabel alignment="nw" color="currentColor"><m>x^2</m></xlabel><ylabel alignment="se" color="currentColor"><m>y_1</m></ylabel></axes></coordinates><annotations></annotations></diagram>"`,
        );
    });

    it("renderer=prefigure maps point marker style and marker attributes", async () => {
        const prefigureXML = await getPrefigureXML(
            withStyleDefinitions(
                '    <styleDefinition styleNumber="7" markerStyle="square" markerSize="6" markerColor="green" markerOpacity="0.4" lineWidth="3" />',
                prefigureGraph('<point styleNumber="7">(1,2)</point>'),
            ),
        );

        expect(prefigureXML).toContain(
            `p="(1,2)" style="box" size="6" fill="green" stroke="green" fill-opacity="0.4" stroke-opacity="0.4" thickness="3"`,
        );
    });

    it("renderer=prefigure uses fill-pattern for patterned polygon fills", async () => {
        const doenetML = withStyleDefinitions(
            '    <styleDefinition styleNumber="7" fillColor="green" fillStyle="dots" fillOpacity="0.3" fillPatternOpacity="0.8" />',
            prefigureGraph(
                '<polygon styleNumber="7" filled vertices="(0,0) (2,0) (1,1)" />',
            ),
        );
        const prefigureXML = await getPrefigureXML(doenetML);

        expect(prefigureXML).toContain(`fill-pattern="dot"`);
        expect(prefigureXML).toContain(`fill="green"`);
        expect(prefigureXML).toContain(`stroke-opacity="0.7"`);
        expect(prefigureXML).toContain(`fill-opacity="0.8"`);
        expect(prefigureXML).not.toContain(`fill-opacity="0.3"`);
        expect(prefigureXML).not.toContain(`url(#`);

        const diagnosticsByType = await getWarnings(doenetML);
        expect(diagnosticsByType.warnings).toHaveLength(0);
    });

    it("renderer=prefigure maps endpoint and equilibriumPoint as points", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                "<endpoint>(1,2)</endpoint>\n  <equilibriumPoint>(3,4)</equilibriumPoint>",
            ),
        );

        expect(prefigureXML).toContain(`<point `);
        expect(prefigureXML).toContain(`at="endpoint_`);
        expect(prefigureXML).toContain(`at="equilibriumpoint_`);
        expect(prefigureXML).toContain(`p="(1,2)"`);
        expect(prefigureXML).toContain(`p="(3,4)"`);
    });

    it("renderer=prefigure open endpoint/equilibriumPoint are unfilled", async () => {
        const prefigureXML = await getPrefigureXML(
            withStyleDefinitions(
                '    <styleDefinition styleNumber="7" markerStyle="circle" markerColor="green" markerOpacity="0.4" lineWidth="3" />',
                prefigureGraph(
                    '<endpoint styleNumber="7" open="true">(1,2)</endpoint>\n  <equilibriumPoint styleNumber="7" stable="false">(3,4)</equilibriumPoint>',
                ),
            ),
        );

        expect(prefigureXML).toContain(
            `p="(1,2)" style="circle" size="5" stroke="green" stroke-opacity="0.4" thickness="3"`,
        );
        expect(prefigureXML).toContain(
            `p="(3,4)" style="circle" size="5" stroke="green" stroke-opacity="0.4" thickness="3"`,
        );
        expect(prefigureXML).not.toContain(
            `p="(1,2)" style="circle" size="5" fill="green"`,
        );
        expect(prefigureXML).not.toContain(
            `p="(3,4)" style="circle" size="5" fill="green"`,
        );
    });

    it("renderer=prefigure maps triangle marker styles to diamond with warning", async () => {
        const prefigureXML = await getPrefigureXML(
            withStyleDefinitions(
                '    <styleDefinition styleNumber="7" markerStyle="triangleRight" markerColor="purple" />',
                prefigureGraph('<point styleNumber="7">(1,2)</point>'),
            ),
        );

        expect(prefigureXML).toContain(`style="diamond"`);
        expect(prefigureXML).toContain(`p="(1,2)" style="diamond"`);
    });

    it("extended graph preserves point marker mapping in prefigure renderer", async () => {
        const prefigureXML = await getPrefigureXML(
            `
<setup>
    <styleDefinitions>
        <styleDefinition styleNumber="7" markerStyle="square" markerSize="16" markerColor="green" markerOpacity="0.4" lineWidth="3" />
    </styleDefinitions>
</setup>
<graph name="g">
    <point styleNumber="7">(1,2)</point>
</graph>
<graph name="gp" extend="$g" renderer="prefigure" />
`,
            "gp",
        );

        expect(prefigureXML).toContain(
            `p="(1,2)" style="box" size="16" fill="green" stroke="green" fill-opacity="0.4" stroke-opacity="0.4" thickness="3"`,
        );
    });

    it("renderer=prefigure maps point label and labelPosition", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                '<point labelPosition="upperLeft">(1,2)<label>A</label></point>',
            ),
        );

        expect(prefigureXML).toContain(`p="(1,2)"`);
        expect(prefigureXML).toContain(`alignment="nw"`);
        expect(prefigureXML).toContain(`>A</point>`);
    });

    it("renderer=prefigure maps point latex label to m tag", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                '<point labelPosition="top">(1,2)<label><m>x^2</m></label></point>',
            ),
        );

        expect(prefigureXML).toContain(`p="(1,2)"`);
        expect(prefigureXML).toContain(`alignment="n"`);
        expect(prefigureXML).toContain(`<m>`);
        expect(prefigureXML).toContain(`x^2`);
    });

    it("nested graph inherits prefigure renderer from parent", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph name="outer" renderer="prefigure">
  <graph name="inner" renderer="doenet">
    <point>(1,2)</point>
  </graph>
</graph>
`,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        const outer =
            stateVariables[await resolvePathToNodeIdx("outer")].stateValues;
        const inner =
            stateVariables[await resolvePathToNodeIdx("inner")].stateValues;

        expect(outer.renderer).eq("prefigure");
        expect(outer.effectiveRenderer).eq("prefigure");
        expect(typeof outer.prefigureXML).eq("string");

        expect(inner.renderer).eq("doenet");
        expect(inner.effectiveRenderer).eq("prefigure");
        expect(inner.prefigureXML).eq(null);
    });

    it("emits authored annotations block for graph annotations child", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                '<point name="p">(1,2)</point>\n  <annotations><annotation ref="$p" text="point summary" /></annotations>',
            ),
        );

        const pointHandleMatch = prefigureXML.match(/<point at="([^"]+)"/);
        expect(pointHandleMatch).toBeTruthy();

        const pointHandle = pointHandleMatch?.[1];
        expect(prefigureXML).toContain(`<annotations>`);
        expect(prefigureXML).toContain(
            `<annotation ref="${pointHandle}" text="point summary"></annotation>`,
        );
    });

    it(
        "generated annotations-skeleton text resolves for all supported component types",
        { tags: ["internal"] },
        async () => {
            const cases: Array<{
                componentDoenetML: string;
                expectedText: string;
            }> = [
                {
                    componentDoenetML: `<point name="p">(2,5)</point>`,
                    expectedText: `A point with x-coordinate 2 and y-coordinate 5.`,
                },
                {
                    componentDoenetML: `<line name="ln" through="(0,0) (1,1)" />`,
                    expectedText: `A line.`,
                },
                {
                    componentDoenetML: `<lineSegment name="seg" endpoints="(1,2) (3,4)" />`,
                    expectedText: `A line segment from a point with x-coordinate 1 and y-coordinate 2 to a point with x-coordinate 3 and y-coordinate 4.`,
                },
                {
                    componentDoenetML: `<ray name="r" endpoint="(1,2)" through="(5,8)" />`,
                    expectedText: `A ray starting at a point with x-coordinate 1 and y-coordinate 2, passing through a point with x-coordinate 5 and y-coordinate 8.`,
                },
                {
                    componentDoenetML: `<vector name="v" tail="(1,2)" head="(4,6)" />`,
                    expectedText: `A vector with tail at x-coordinate 1 and y-coordinate 2, and head at x-coordinate 4 and y-coordinate 6.`,
                },
                {
                    componentDoenetML: `<circle name="c" center="(0,0)" radius="3" />`,
                    expectedText: `A circle with radius 3 centered at x-coordinate 0 and y-coordinate 0.`,
                },
                {
                    componentDoenetML: `<function name="f">x^2</function>`,
                    expectedText: `A function.`,
                },
                {
                    componentDoenetML: `<polyline name="pl" vertices="(0,0) (2,0) (1,1)" />`,
                    expectedText: `A polyline with 3 vertices.`,
                },
                {
                    componentDoenetML: `<polygon name="poly" vertices="(0,0) (2,0) (1,1)" />`,
                    expectedText: `A polygon with 3 vertices.`,
                },
                {
                    componentDoenetML: `<angle name="a" through="(1,0) (0,0) (0,1)" />`,
                    expectedText: `An angle.`,
                },
                {
                    componentDoenetML: `<curve name="cv" through="(0,0) (1,2) (2,3)" />`,
                    expectedText: `A curve.`,
                },
                {
                    componentDoenetML: `<endpoint name="ep">(1,4)</endpoint>`,
                    expectedText: `An endpoint with x-coordinate 1 and y-coordinate 4.`,
                },
                {
                    componentDoenetML: `<equilibriumPoint name="eq">(3,7)</equilibriumPoint>`,
                    expectedText: `An equilibrium point with x-coordinate 3 and y-coordinate 7.`,
                },
                {
                    componentDoenetML: `<triangle name="tri" vertices="(0,0) (2,0) (1,1)" />`,
                    expectedText: `A triangle.`,
                },
                {
                    componentDoenetML: `<rectangle name="rect" center="(4,0.5)" width="2" height="1" />`,
                    expectedText: `A rectangle of width 2 and height 1.`,
                },
            ];

            for (const c of cases) {
                await expectGeneratedAnnotationTextResolves(
                    c.componentDoenetML,
                    c.expectedText,
                );
            }
        },
    );

    it("serializes speech, sonify, and circular annotation attributes", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                '<point name="p">(1,2)</point>\n  <annotations><annotation text="group" circular><annotation ref="$p" text="point summary" speech="detailed speech" sonify /></annotation></annotations>',
            ),
        );

        const pointHandleMatch = prefigureXML.match(/<point at="([^"]+)"/);
        expect(pointHandleMatch).toBeTruthy();

        const pointHandle = pointHandleMatch?.[1];
        expect(prefigureXML).toContain(
            `<annotation ref="annotation_1" text="group" circular="yes">`,
        );
        expect(prefigureXML).toContain(
            `<annotation ref="${pointHandle}" text="point summary" speech="detailed speech" sonify="yes"></annotation>`,
        );
    });

    it("uses only the last annotations child under graph", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                '<annotations><annotation ref="$g" text="first" /></annotations>\n  <annotations><annotation ref="$g" text="second" /></annotations>',
            ),
        );

        expect(prefigureXML).toContain(`text="second"`);
        expect(prefigureXML).not.toContain(`text="first"`);

        const diagnosticsByType = await getWarnings(
            prefigureGraph(
                '<annotations><annotation ref="$g" text="first" /></annotations>\n  <annotations><annotation ref="$g" text="second" /></annotations>',
            ),
        );

        expect(
            diagnosticsByType.infos.some((x) =>
                x.message.includes("all but the last one are ignored"),
            ),
        ).eq(true);
    });

    it("preserves nested annotation order", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                '<point name="p1">(1,2)</point>\n  <point name="p2">(3,4)</point>\n  <annotations><annotation ref="$g" text="root"><annotation ref="$p1" text="first" /><annotation ref="$p2" text="second" /></annotation></annotations>',
            ),
        );

        const firstIndex = prefigureXML.indexOf('text="first"');
        const secondIndex = prefigureXML.indexOf('text="second"');
        expect(firstIndex).toBeGreaterThan(-1);
        expect(secondIndex).toBeGreaterThan(-1);
        expect(firstIndex).toBeLessThan(secondIndex);
    });

    it("missing or empty text emits empty text with warning", async () => {
        const doenetML = prefigureGraph(
            '<point name="p">(1,2)</point>\n  <annotations><annotation ref="$p" /></annotations>',
        );

        const prefigureXML = await getPrefigureXML(doenetML);
        expect(prefigureXML).toContain(`text=""`);

        const diagnosticsByType = await getWarnings(doenetML);
        expect(
            diagnosticsByType.warnings.some((x) =>
                x.message.includes("missing or empty `text`"),
            ),
        ).eq(true);
    });

    it(
        "a ref naming nothing omits the annotation and is the error at load (DIAGNOSTICS-2.1)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.7"),
                "changed",
            ],
        },
        async () => {
            // `$missing` names nothing whatever the document does: an error
            // at load, at the reference (a warning before DIAGNOSTICS-2.7); the annotation
            // is made with a blank `ref`, and omitted with its own warning, as
            // before
            const doenetML = prefigureGraph(
                '<annotations><annotation ref="$missing" text="bad" /></annotations>',
            );

            const prefigureXML = await getPrefigureXML(doenetML);
            expect(prefigureXML).toContain(`<annotations></annotations>`);
            expect(prefigureXML).not.toContain(`<annotation `);

            const diagnosticsByType = await getWarnings(doenetML);
            expect(diagnosticsByType.errors.map((x) => x.code)).eqls([
                "doenet-e0104",
            ]);
            expect(diagnosticsByType.warnings.map((x) => x.code)).eqls([
                "doenet-w0095",
            ]);
        },
    );

    it("ref outside graph subtree omits annotation and emits warning", async () => {
        const doenetML = `
<graph name="g" renderer="prefigure">
  <annotations><annotation ref="$outside" text="outside" /></annotations>
</graph>
<point name="outside">(4,5)</point>
`;

        const prefigureXML = await getPrefigureXML(doenetML);
        expect(prefigureXML).toContain(`<annotations></annotations>`);
        expect(prefigureXML).not.toContain(`<annotation `);

        const diagnosticsByType = await getWarnings(doenetML);
        expect(
            diagnosticsByType.warnings.some((x) =>
                x.message.includes("outside the containing graph"),
            ),
        ).eq(true);
    });

    it("ref to function resolves through adapted curve handle", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                '<function name="f">x^2</function>\n  <annotations><annotation ref="$f" text="function summary" /></annotations>',
            ),
        );

        const annotationRefMatch = prefigureXML.match(
            /<annotation ref="([^"]+)" text="function summary"><\/annotation>/,
        );
        expect(annotationRefMatch).toBeTruthy();

        const annotationRef = annotationRefMatch?.[1] ?? "";
        expect(annotationRef).not.eq("");
        expect(annotationRef).not.toContain("annotation_");
        expect(annotationRef).not.eq("figure");
        expect(prefigureXML).toContain(`at="${annotationRef}"`);
    });

    it("ref to multi-piece function resolves to grouped curve handle", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                '<function name="f" through="(1,2) (-5,7) (4,3) (6,1)" />\n  <annotations><annotation ref="$f" text="function summary" /></annotations>',
            ),
        );

        expect(prefigureXML).toContain(`<group at="curve_0">`);
        expect(prefigureXML).toContain(`<graph at="curve_0_0"`);

        const annotationRefMatch = prefigureXML.match(
            /<annotation ref="([^"]+)" text="function summary"><\/annotation>/,
        );
        expect(annotationRefMatch).toBeTruthy();
        expect(annotationRefMatch?.[1]).eq("curve_0");
    });

    it("ref to function outside graph subtree omits annotation and emits warning", async () => {
        const doenetML = `
<graph name="g" renderer="prefigure">
  <annotations><annotation ref="$outsideFunction" text="outside function" /></annotations>
</graph>
<function name="outsideFunction">x^2</function>
`;

        const prefigureXML = await getPrefigureXML(doenetML);
        expect(prefigureXML).toContain(`<annotations></annotations>`);
        expect(prefigureXML).not.toContain(`<annotation `);

        const diagnosticsByType = await getWarnings(doenetML);
        expect(
            diagnosticsByType.warnings.some((x) =>
                x.message.includes("outside the containing graph"),
            ),
        ).eq(true);
    });

    it("ref to unsupported graph child omits annotation and emits warning", async () => {
        const doenetML = prefigureGraph(
            '<textInput name="ti" />\n  <annotations><annotation ref="$ti" text="input summary" /></annotations>',
        );

        const prefigureXML = await getPrefigureXML(doenetML);
        expect(prefigureXML).toContain(`<annotations></annotations>`);
        expect(prefigureXML).not.toContain(`<annotation `);

        const diagnosticsByType = await getWarnings(doenetML);
        expect(
            diagnosticsByType.warnings.some((x) =>
                x.message.includes(
                    "not a supported graphical object in prefigure conversion",
                ),
            ),
        ).eq(true);
    });

    it("ref to graph emits figure ref", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                '<annotations><annotation ref="$g" text="overall figure" /></annotations>',
            ),
        );

        expect(prefigureXML).toContain(`ref="figure"`);
    });

    it("raw string ref falls back to conceptual ref and emits invalid attribute warning", async () => {
        const doenetML = prefigureGraph(
            '<annotations><annotation ref="hello" text="string ref" /></annotations>',
        );

        const prefigureXML = await getPrefigureXML(doenetML);
        expect(prefigureXML).toContain(`ref="annotation_1"`);
        expect(prefigureXML).toContain(`text="string ref"`);

        const diagnosticsByType = await getWarnings(doenetML);
        expect(
            diagnosticsByType.warnings.some((x) =>
                x.message.includes("must be composed of references"),
            ),
        ).eq(true);
    });

    it("missing ref auto-generates conceptual refs in order", async () => {
        const prefigureXML = await getPrefigureXML(
            prefigureGraph(
                '<annotations><annotation text="first" /><annotation text="second" /></annotations>',
            ),
        );

        expect(prefigureXML).toContain(`ref="annotation_1"`);
        expect(prefigureXML).toContain(`ref="annotation_2"`);
    });

    it("multiple ref tokens uses first resolved target with warning", async () => {
        const doenetML = prefigureGraph(
            '<point name="p1">(1,2)</point>\n  <point name="p2">(3,4)</point>\n  <annotations><annotation ref="$p1 $p2" text="multi" /></annotations>',
        );

        const prefigureXML = await getPrefigureXML(doenetML);
        const pointHandleMatch = prefigureXML.match(/<point at="([^"]+)"/);
        expect(pointHandleMatch).toBeTruthy();
        expect(prefigureXML).toContain(`ref="${pointHandleMatch?.[1]}"`);

        const diagnosticsByType = await getWarnings(doenetML);
        expect(
            diagnosticsByType.warnings.some((x) =>
                x.message.includes("resolved to multiple targets"),
            ),
        ).eq(true);
    });

    it(
        "keeps valid annotation siblings when one sibling ref is invalid (DIAGNOSTICS-2.5)",
        { tags: principle("DIAGNOSTICS-2.5", "DIAGNOSTICS-2.7") },
        async () => {
            // (a sibling whose ref names nothing at all is an error at load, DIAGNOSTICS-2.7,
            // at the reference; the annotation is made and omitted, so its
            // siblings are kept, DIAGNOSTICS-2.5)
            const doenetML = prefigureGraph(
                '<point name="p">(1,2)</point>\n  <annotations><annotation ref="$p" text="valid" /><annotation ref="$missing" text="bad" /></annotations>',
            );

            const prefigureXML = await getPrefigureXML(doenetML);
            const pointHandleMatch = prefigureXML.match(/<point at="([^"]+)"/);
            expect(pointHandleMatch).toBeTruthy();

            expect(prefigureXML).toContain(`<annotations>`);
            expect(prefigureXML).toContain(
                `<annotation ref="${pointHandleMatch?.[1]}" text="valid"></annotation>`,
            );
            expect(prefigureXML).not.toContain(`text="bad"`);

            const diagnosticsByType = await getWarnings(doenetML);
            expect(diagnosticsByType.errors.map((x) => x.code)).eqls([
                "doenet-e0104",
            ]);
            expect(
                diagnosticsByType.warnings.some(
                    (x) =>
                        x.message.includes("invalid `ref`") &&
                        x.message.includes("cannot resolve target"),
                ),
            ).eq(true);
        },
    );

    it(
        "conceptual ref generation skips collisions",
        { tags: ["internal"] },
        () => {
            const usedRefs = new Set(["annotation_1", "line-a"]);
            const { ref, nextCounter } = nextAvailableConceptualAnnotationRef({
                initialCounter: 1,
                usedRefs,
            });

            expect(ref).eq("annotation_2");
            expect(nextCounter).eq(3);
        },
    );

    it("annotations on non-prefigure graph emit info and are not rendered", async () => {
        const doenetML =
            '<graph name="g"><point name="p">(1,2)</point><annotations><annotation ref="$p" text="point summary" /></annotations></graph>';

        const { prefigureXML } = await getGraphRendererState(doenetML);
        expect(prefigureXML).eq(null);

        const diagnosticsByType = await getWarnings(doenetML);
        expect(
            diagnosticsByType.infos.some((x) =>
                x.message.includes("annotations will not be rendered"),
            ),
        ).eq(true);
    });

    describe("hidden descendants", () => {
        it("hidden point is excluded from prefigure XML", async () => {
            const prefigureXML = await getPrefigureXML(
                prefigureGraph('<point hide="true">(1,2)</point>'),
            );

            expect(prefigureXML).not.toContain(`<point `);
            expect(prefigureXML).not.toContain(`p="(1,2)"`);
        });

        it("hidden line is excluded from prefigure XML", async () => {
            const prefigureXML = await getPrefigureXML(
                prefigureGraph('<line hide="true" through="(0,0) (1,1)" />'),
            );

            expect(prefigureXML).not.toContain(`<line `);
        });

        it("visible point is included while hidden point is excluded", async () => {
            const prefigureXML = await getPrefigureXML(
                prefigureGraph(
                    '<point name="p1">(1,2)</point>\n  <point name="p2" hide="true">(3,4)</point>',
                ),
            );

            expect(prefigureXML).toContain(`p="(1,2)"`);
            expect(prefigureXML).not.toContain(`p="(3,4)"`);
        });

        it("hiding one of two points does not affect handle of the visible point", async () => {
            const prefigureXML = await getPrefigureXML(
                prefigureGraph(
                    '<point name="p1">(1,2)</point>\n  <point name="p2" hide="true">(3,4)</point>',
                ),
            );

            expect(prefigureXML).toContain(`at="point_`);
            const matches = prefigureXML?.match(/at="point_(\d+)"/g) ?? [];
            expect(matches.length).eq(1);
        });

        it("hidden component referenced by annotation produces target-not-found warning", async () => {
            const doenetML = prefigureGraph(
                '<point name="p" hide="true">(1,2)</point>\n  <annotations><annotation ref="$p" text="hidden point" /></annotations>',
            );

            const prefigureXML = await getPrefigureXML(doenetML);
            expect(prefigureXML).not.toContain(`p="(1,2)"`);

            const diagnosticsByType = await getWarnings(doenetML);
            expect(
                diagnosticsByType.warnings.some((x) =>
                    x.message.includes(
                        "target is not a supported graphical object",
                    ),
                ),
            ).eq(true);
        });
    });
});
