import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";
import { updateMathInputValue, updateTextInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

async function stateValuesOf(
    core: any,
    resolvePathToNodeIdx: any,
    name: string,
) {
    const stateVariables = await core.returnAllStateVariables(false, true);
    return stateVariables[await resolvePathToNodeIdx(name)].stateValues;
}

// Style 0 is the page's text: the default of every component that isn't a
// graphical object (INHERITANCE-1.5, #2695).
describe("Style 0, the page's text @group4", async () => {
    it(
        "unstyled text is style 0, black and white in dark mode, in prose and in a graph",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<text name="t">a</text>
<m name="m">x</m>
<graph><text name="u">b</text><math name="v">y</math></graph>
`,
            });
            for (const name of ["t", "m", "u", "v"]) {
                const sv = await stateValuesOf(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(sv.styleNumber, name).eq(0);
                expect(sv.selectedStyle.textColor, name).eq("black");
                expect(sv.selectedStyle.textColorDarkMode, name).eq("white");
            }
        },
    );

    it(
        "text written in style 1 takes style 1's text color, in light and dark mode",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<text name="t" styleNumber="1">a</text>`,
            });
            const sv = await stateValuesOf(core, resolvePathToNodeIdx, "t");
            expect(sv.styleNumber).eq(1);
            expect(sv.selectedStyle.textColor).eq("#2963FF");
            expect(sv.selectedStyle.textColorDarkMode).eq("#92B4FF");
        },
    );

    it(
        "styleNumber 0 inside a styled container is the page's text",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<group styleNumber="2"><text name="t" styleNumber="0">a</text><text name="u">b</text></group>`,
            });
            const t = await stateValuesOf(core, resolvePathToNodeIdx, "t");
            expect(t.styleNumber).eq(0);
            expect(t.selectedStyle.textColor).eq("black");
            const u = await stateValuesOf(core, resolvePathToNodeIdx, "u");
            expect(u.styleNumber).eq(2);
            expect(u.selectedStyle.textColor).eq("#D4042D");
        },
    );

    it(
        "a label is drawn in its object's style's text color unless it writes its own",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
  <point name="P"><label name="l">A</label></point>
  <point name="Q" styleNumber="2"><label name="m">B</label></point>
  <point name="R"><label name="n" styleNumber="3">C</label></point>
  <point name="S" labelIsName />
</graph>
`,
            });
            const expected: Record<string, [number, string, string]> = {
                P: [1, "#2963FF", "#92B4FF"],
                Q: [2, "#D4042D", "#FF7A7A"],
                S: [1, "#2963FF", "#92B4FF"],
            };
            for (const [name, [styleNumber, light, dark]] of Object.entries(
                expected,
            )) {
                const sv = await stateValuesOf(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(sv.styleNumber, name).eq(styleNumber);
                expect(sv.labelTextStyle, name).eqls({
                    textColor: light,
                    textColorDarkMode: dark,
                });
            }
            const l = await stateValuesOf(core, resolvePathToNodeIdx, "l");
            expect(l.styleNumber).eq(1);
            const n = await stateValuesOf(core, resolvePathToNodeIdx, "n");
            expect(n.styleNumber).eq(3);
            const r = await stateValuesOf(core, resolvePathToNodeIdx, "R");
            expect(r.styleNumber).eq(1);
            expect(r.labelTextStyle.textColor).eq(n.selectedStyle.textColor);
            expect(r.labelTextStyle.textColor).not.eq("#2963FF");
        },
    );

    it(
        "a palette changes style 1 and leaves unstyled text alone",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<stylePalette palette="okabeIto" />
<text name="t">a</text>
<text name="one" styleNumber="1">b</text>
<graph><point name="P"><label name="l">A</label></point></graph>
`,
            });
            const t = await stateValuesOf(core, resolvePathToNodeIdx, "t");
            expect(t.selectedStyle.textColor).eq("black");
            expect(t.selectedStyle.textColorDarkMode).eq("white");
            const one = await stateValuesOf(core, resolvePathToNodeIdx, "one");
            expect(one.selectedStyle.textColor).eq("#0072b2");
            const P = await stateValuesOf(core, resolvePathToNodeIdx, "P");
            expect(P.labelTextStyle.textColor).eq("#0072b2");
        },
    );

    it(
        "a reader's palette changes style 1 and leaves unstyled text alone",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<text name="t">a</text>
<text name="one" styleNumber="1">b</text>
`,
                styleOverrides: { palette: "okabeIto" },
            });
            const t = await stateValuesOf(core, resolvePathToNodeIdx, "t");
            expect(t.selectedStyle.textColor).eq("black");
            const one = await stateValuesOf(core, resolvePathToNodeIdx, "one");
            expect(one.selectedStyle.textColor).eq("#0072b2");
        },
    );

    it(
        "a styleDefinition can't redefine style 0: an error, and it is ignored",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<setup><styleDefinition styleNumber="0" textColor="red" /></setup>
<text name="t">a</text>
<text name="one" styleNumber="1">b</text>
`,
            });
            const errors = getDiagnosticsByType(core).errors;
            expect(errors.map((e: any) => e.code)).eqls(["doenet-e0107"]);
            const t = await stateValuesOf(core, resolvePathToNodeIdx, "t");
            expect(t.selectedStyle.textColor).eq("black");
            const one = await stateValuesOf(core, resolvePathToNodeIdx, "one");
            expect(one.selectedStyle.textColor).eq("#2963FF");
        },
    );

    it(
        "styleNumber=0 on a graphical object is an error, and it is drawn in style 1",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<graph><point name="P" styleNumber="0" /><circle name="c" styleNumber="0" /><point name="Q" /></graph>`,
            });
            const errors = getDiagnosticsByType(core).errors;
            expect(errors.map((e: any) => e.code)).eqls([
                "doenet-e0108",
                "doenet-e0108",
            ]);
            for (const name of ["P", "c"]) {
                const sv = await stateValuesOf(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(sv.styleNumber, name).eq(1);
                expect(sv.selectedStyle.lineColor, name).eq("#1f5dff");
            }
        },
    );

    it(
        "an inherited style 0 stops at a graphical object, which takes style 1",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<section styleNumber="0">
  <graph><point name="P" /><text name="t">a</text></graph>
  <group styleNumber="0"><point name="Q" /></group>
</section>
`,
            });
            expect(getDiagnosticsByType(core).errors).eqls([]);
            for (const name of ["P", "Q"]) {
                const sv = await stateValuesOf(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(sv.styleNumber, name).eq(1);
            }
            const t = await stateValuesOf(core, resolvePathToNodeIdx, "t");
            expect(t.styleNumber).eq(0);
        },
    );

    it(
        "a style 0 on a group stops at a graphical object in it, not reaching past it to the style around the group",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<p styleNumber="2"><group styleNumber="0"><point name="P" /><text name="t">a</text></group></p>
<p styleNumber="2"><group><point name="Q" /></group></p>
`,
            });
            const P = await stateValuesOf(core, resolvePathToNodeIdx, "P");
            expect(P.styleNumber).eq(1);
            const t = await stateValuesOf(core, resolvePathToNodeIdx, "t");
            expect(t.styleNumber).eq(0);
            const Q = await stateValuesOf(core, resolvePathToNodeIdx, "Q");
            expect(Q.styleNumber).eq(2);
        },
    );

    it(
        "a vector in a list of points in a graph is drawn in its own style",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core } = await createTestCore({
                doenetML: `
<graph><list type="point"><vector styleNumber="2">(1,2)</vector><vector>(3,4)</vector></list></graph>
`,
            });
            // The point standing for each vector in the list is in the
            // vector's style, not the text style around the graph.
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const markerColors = Object.values(stateVariables)
                .filter((c: any) => c.componentType === "point")
                .map((c: any) => [
                    c.stateValues.styleNumber,
                    c.stateValues.selectedStyle.markerColor,
                ]);
            expect(markerColors).eqls([
                [2, "#D4042D"],
                [1, "#1f5dff"],
            ]);
        },
    );

    it(
        "a graphical object's default is style 1 wherever it is",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<p><point name="P" /><vector name="v" /><line name="l" /></p>
<graph><point name="Q" /></graph>
`,
            });
            for (const name of ["P", "v", "l", "Q"]) {
                const sv = await stateValuesOf(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(sv.styleNumber, name).eq(1);
            }
        },
    );

    it.skipIf(process.env.DOENET_TEST_CORE === "rust")(
        "drawn as text outside a graph, a graphical object is in its container's text color",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph><point name="P" styleNumber="2">(1,2)</point></graph>
<p name="p1"><point name="A" /> <vector name="v" /> <line name="l" /> $P</p>
<p styleNumber="3"><point name="B" /> $P</p>
<p><point name="C" styleNumber="2" /></p>
<group styleNumber="3"><point name="D" /></group>
<p><text styleNumber="2"><point name="E" /></text></p>
`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const rendererState =
                core.core.rendererInstructionBuilder.rendererState;
            // The text color an object is drawn in: its own renderer's, or,
            // in prose, that of the component that stands for it there (its
            // adapter); `undefined` when it isn't drawn as text.
            function colorDrawn(idx: number) {
                const component = core.core._components[idx];
                const drawnIdx =
                    component.adapterUsed?.componentIdx ??
                    component.componentIdx;
                const sv = rendererState[drawnIdx]?.stateValues;
                return (
                    sv && (sv.textStyleWhereDrawn ?? sv.selectedStyle).textColor
                );
            }
            const expected: Record<string, [number, string | undefined]> = {
                A: [1, "black"],
                v: [1, "black"],
                l: [1, "black"],
                B: [3, "#BE5A0E"],
                C: [2, "black"],
                D: [3, "#BE5A0E"],
                // inside a `<text>`, drawn by the text, in its color
                E: [2, undefined],
            };
            for (const [name, [styleNumber, color]] of Object.entries(
                expected,
            )) {
                const idx = await resolvePathToNodeIdx(name);
                expect(stateVariables[idx].stateValues.styleNumber, name).eq(
                    styleNumber,
                );
                expect(colorDrawn(idx), name).eq(color);
            }
            const E = await resolvePathToNodeIdx("E");
            const textAroundE = core.core._components[E].ancestors[0];
            expect(
                stateVariables[textAroundE.componentIdx].stateValues
                    .selectedStyle.textColor,
            ).eq("#D4042D");
            // In the graph, P is drawn in its own style; its copies `$P` in
            // prose keep its style number and are in the text color around
            // them.
            const P = await stateValuesOf(core, resolvePathToNodeIdx, "P");
            expect(P.selectedStyle.markerColor).eq("#D4042D");
            const named = new Set<number>();
            for (const name of ["P", ...Object.keys(expected)]) {
                named.add(await resolvePathToNodeIdx(name));
            }
            const copyColors = Object.entries(stateVariables)
                .filter(
                    ([idx, c]: [string, any]) =>
                        c.componentType === "point" && !named.has(Number(idx)),
                )
                .map(([idx, c]: [string, any]) => [
                    c.stateValues.styleNumber,
                    colorDrawn(Number(idx)),
                ]);
            expect(copyColors).eqls([
                [2, "black"],
                [2, "#BE5A0E"],
            ]);
            // Only `C`, written with a styleNumber where it is drawn as
            // text, has an info.
            const infos = getDiagnosticsByType(core).infos;
            expect(infos.map((i: any) => i.code)).eqls(["doenet-i0067"]);
            expect(infos[0].position.start.line).eq(5);
        },
    );

    // A graph draws its objects in their own styles: the where-drawn text
    // style is made only where an object is drawn as text, so an object in a
    // graph has none of it (#2125).
    it.skipIf(process.env.DOENET_TEST_CORE === "rust")(
        "an object in a graph makes no where-drawn state variables; one drawn as text does",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph><point name="P">(1,2)</point><vector name="v" /><function name="f">x</function><pointList name="pl">(1,1)</pointList></graph>
<point name="Q" />
<p><point name="R" /> <function name="g">x</function></p>
<pointList name="ql">(2,2)</pointList>
`,
            });
            await core.returnAllStateVariables(false, true);
            async function whereDrawn(name: string) {
                const state =
                    core.core._components[await resolvePathToNodeIdx(name)]
                        .state;
                return ["styleNumberWhereDrawn", "textStyleWhereDrawn"].filter(
                    (x) => x in state,
                );
            }
            for (const name of ["P", "v", "f", "pl"]) {
                expect(await whereDrawn(name), name).eqls([]);
            }
            expect(await whereDrawn("Q")).eqls([
                "styleNumberWhereDrawn",
                "textStyleWhereDrawn",
            ]);
            // drawn by the component standing for it in the `<p>`, which
            // reads only its style number where drawn
            expect(await whereDrawn("R")).eqls(["styleNumberWhereDrawn"]);
            expect(await whereDrawn("ql")).eqls([
                "styleNumberWhereDrawn",
                "textStyleWhereDrawn",
            ]);
            expect((await whereDrawn("g")).length).greaterThan(0);
        },
    );

    // A label's text style is made only for an object with a label to draw,
    // so an unlabeled object in a graph costs nothing for it; a label that
    // appears at run time, or whose style changes, is drawn in its style.
    it.skipIf(process.env.DOENET_TEST_CORE === "rust")(
        "a graphical object makes its label's text style only when it has a label, and redraws it when that changes",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<textInput name="ti" />
<mathInput name="mi" prefill="3" />
<graph>
  <point name="P" />
  <point name="Q" styleNumber="2"><label>$ti</label></point>
  <point name="R"><label styleNumber="$mi">R</label></point>
  <function name="f">x<label styleNumber="$mi">F</label></function>
</graph>
`,
            });
            await core.returnAllStateVariables(false, true);
            const rendererState =
                core.core.rendererInstructionBuilder.rendererState;
            async function labelColor(name: string) {
                const component =
                    core.core._components[await resolvePathToNodeIdx(name)];
                // a function in a graph is drawn by its curve
                const drawn = component.adapterUsed ?? component;
                return {
                    made: "labelTextStyle" in drawn.state,
                    color: rendererState[drawn.componentIdx].stateValues
                        .labelTextStyle?.textColor,
                };
            }
            expect(await labelColor("P")).eqls({
                made: false,
                color: undefined,
            });
            expect(await labelColor("Q")).eqls({
                made: false,
                color: undefined,
            });
            expect(await labelColor("R")).eqls({
                made: true,
                color: "#BE5A0E",
            });
            expect(await labelColor("f")).eqls({
                made: true,
                color: "#BE5A0E",
            });

            await updateTextInputValue({
                text: "A",
                componentIdx: await resolvePathToNodeIdx("ti"),
                core,
            });
            await updateMathInputValue({
                latex: "4",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await core.returnAllStateVariables(false, true);
            expect(await labelColor("P")).eqls({
                made: false,
                color: undefined,
            });
            expect(await labelColor("Q")).eqls({
                made: true,
                color: "#D4042D",
            });
            expect(await labelColor("R")).eqls({
                made: true,
                color: "#644CD6",
            });
            expect(await labelColor("f")).eqls({
                made: true,
                color: "#644CD6",
            });
        },
    );

    // A label taken from the source of an `extend` is drawn in the style of
    // the `<label>` it comes from there, as in a copy: `extend` changes
    // nothing that isn't written on it.
    it.skipIf(process.env.DOENET_TEST_CORE === "rust")(
        "a label a copy or an extend takes from its source keeps the source label's own styleNumber",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph name="g">
  <point name="P" styleNumber="2"><label styleNumber="3">A</label></point>
  <point name="Q" styleNumber="2"><label>Q</label></point>
  <point name="Pc" copy="$P" />
  <point name="Pe" extend="$P" />
  <point name="Pe2" extend="$P"><label>B</label></point>
  <point name="Qe" extend="$Q" styleNumber="4" />
  <function name="f" styleNumber="2"><label styleNumber="3">F</label>x</function>
  <function name="fe" extend="$f" />
</graph>
<graph name="g2" extend="$g" />
`,
            });
            await core.returnAllStateVariables(false, true);
            const rendererState =
                core.core.rendererInstructionBuilder.rendererState;
            async function labelColors(name: string) {
                const component =
                    core.core._components[await resolvePathToNodeIdx(name)];
                // a function in a graph is drawn by its curve
                const drawn = component.adapterUsed ?? component;
                const { textColor, textColorDarkMode } =
                    rendererState[drawn.componentIdx].stateValues
                        .labelTextStyle;
                return [textColor, textColorDarkMode];
            }
            const style2 = ["#D4042D", "#FF7A7A"];
            const style3 = ["#BE5A0E", "#FFA94D"];
            const style4 = ["#644CD6", "#B0A4EE"];
            for (const name of ["P", "Pc", "Pe", "f", "fe", "g2.P", "g2.f"]) {
                expect(await labelColors(name), name).eqls(style3);
            }
            // a label of its own, or one that writes no style number, is in
            // the object's style
            for (const name of ["Q", "Pe2", "g2.Q"]) {
                expect(await labelColors(name), name).eqls(style2);
            }
            expect(await labelColors("Qe")).eqls(style4);
        },
    );

    // What the reader sees: the color the renderer of each thing a `<p>`
    // draws is sent, a point's coordinates drawn by the component standing
    // for the point in prose, an entry of a list by the point renderer.
    it.skipIf(process.env.DOENET_TEST_CORE === "rust")(
        "in a <p>, a graphical object's text is drawn in the <p>'s or group's text color, a reference's and a list entry's too",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph><point name="P" styleNumber="3">(1,1)</point></graph>
<p name="p1"><point styleNumber="2">(2,2)</point> <vector styleNumber="2">(1,0)</vector> <line styleNumber="2" through="(0,0) (1,1)"/></p>
<p name="p2" styleNumber="4"><point>(3,3)</point></p>
<p name="p3">$P <point extend="$P" /></p>
<p name="p4"><group styleNumber="4">$P <point extend="$P" /></group></p>
<p name="p5"><list type="point">(4,4)</list> <list type="point"><point styleNumber="3">(5,5)</point></list></p>
<p name="p6" styleNumber="4"><list type="point">(6,6)</list></p>
`,
            });
            await core.returnAllStateVariables(false, true);
            const rendererState =
                core.core.rendererInstructionBuilder.rendererState;
            async function colorsDrawn(name: string) {
                return rendererState[
                    await resolvePathToNodeIdx(name)
                ].childrenInstructions
                    .filter((child: any) => child?.componentIdx !== undefined)
                    .map((child: any) => {
                        const sv =
                            rendererState[child.componentIdx].stateValues;
                        return (sv.textStyleWhereDrawn ?? sv.selectedStyle)
                            .textColor;
                    });
            }
            expect(await colorsDrawn("p1")).eqls(["black", "black", "black"]);
            expect(await colorsDrawn("p2")).eqls(["#644CD6"]);
            expect(await colorsDrawn("p3")).eqls(["black", "black"]);
            expect(await colorsDrawn("p4")).eqls(["#644CD6", "#644CD6"]);
            expect(await colorsDrawn("p5")).eqls(["black", "black"]);
            expect(await colorsDrawn("p6")).eqls(["#644CD6"]);
        },
    );

    it.skipIf(process.env.DOENET_TEST_CORE === "rust")(
        "a function drawn as text is in its container's text color; in a graph it is drawn in its own style",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph><function name="f">x^2</function><function name="g" styleNumber="3">x</function></graph>
<p name="p1"><function>x^2</function> $f <derivative>$f</derivative> <piecewiseFunction><function domain="(-inf,0)">x</function></piecewiseFunction> <clampFunction>$f</clampFunction></p>
<p name="p2" styleNumber="4"><function>x^2</function> $g</p>
<p name="p3"><function styleNumber="2">x</function></p>
`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const rendererState =
                core.core.rendererInstructionBuilder.rendererState;
            async function drawn(name: string) {
                return rendererState[
                    await resolvePathToNodeIdx(name)
                ].childrenInstructions
                    .filter((child: any) => child?.componentIdx !== undefined)
                    .map((child: any) => {
                        const sv =
                            rendererState[child.componentIdx].stateValues;
                        return [
                            child.componentType,
                            (sv.textStyleWhereDrawn ?? sv.selectedStyle)
                                .textColor,
                        ];
                    });
            }
            expect(await drawn("p1")).eqls([
                ["function", "black"],
                ["function", "black"],
                ["derivative", "black"],
                ["piecewiseFunction", "black"],
                ["clampFunction", "black"],
            ]);
            expect(await drawn("p2")).eqls([
                ["function", "#644CD6"],
                ["function", "#644CD6"],
            ]);
            expect(await drawn("p3")).eqls([["function", "black"]]);
            // Its own style is still 1 by default, and colors its curve in a
            // graph, where it is drawn by the curve that stands for it.
            for (const [name, styleNumber, lineColor] of [
                ["f", 1, "#1f5dff"],
                ["g", 3, "#a6510c"],
            ] as const) {
                const f =
                    core.core._components[await resolvePathToNodeIdx(name)];
                expect(
                    stateVariables[f.componentIdx].stateValues.styleNumber,
                ).eq(styleNumber);
                const curve = f.adapterUsed;
                expect(curve.componentType).eq("curve");
                expect(
                    rendererState[curve.componentIdx].stateValues.selectedStyle
                        .lineColor,
                    name,
                ).eq(lineColor);
            }
            const infos = getDiagnosticsByType(core).infos;
            expect(infos.map((i: any) => i.code)).eqls(["doenet-i0067"]);
            expect(infos[0].position.start.line).eq(5);
        },
    );

    it(
        "buttons and charts default to style 1 wherever they are",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<p><callAction name="b" target="$x" actionName="a" /><updateValue name="u" target="$x" newValue="1" /><triggerSet name="ts"><updateValue target="$x" newValue="2" /></triggerSet></p>
<number name="x">0</number>
<chart name="c"><series name="s1">1 2</series><series name="s2">3 4</series></chart>
`,
            });
            for (const name of ["b", "u", "ts", "c"]) {
                const sv = await stateValuesOf(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(sv.styleNumber, name).eq(1);
            }
            // a button is filled in its style's high-contrast color
            const b = await stateValuesOf(core, resolvePathToNodeIdx, "b");
            expect(b.selectedStyle.highContrastColor).eq("#2963FF");
            // a chart's series take its style number and the ones after it
            const c = await stateValuesOf(core, resolvePathToNodeIdx, "c");
            expect(Object.values(c.seriesStyleNumbers)).eqls([1, 2]);
        },
    );

    it(
        "a style a styleDefinition adds with no text color of its own shows the page's text",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<setup><styleDefinition styleNumber="20" lineColor="red" /></setup>
<text name="t" styleNumber="20">a</text>
<text name="one" styleNumber="1">b</text>
<graph><legend name="l" styleNumber="20"><label>x</label></legend></graph>
`,
            });
            const t = await stateValuesOf(core, resolvePathToNodeIdx, "t");
            expect(t.selectedStyle.lineColor).eq("red");
            expect(t.selectedStyle.textColor).eq("black");
            expect(t.selectedStyle.textColorDarkMode).eq("white");
            const one = await stateValuesOf(core, resolvePathToNodeIdx, "one");
            expect(one.selectedStyle.textColor).eq("#2963FF");
            const l = await stateValuesOf(core, resolvePathToNodeIdx, "l");
            expect(l.selectedStyle.textColorDarkMode).eq("white");
        },
    );

    it.skipIf(process.env.DOENET_TEST_CORE === "rust")(
        "a style changed at run time around an object drawn as text redraws it in the new text color",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<mathInput name="mi" prefill="2" />
<group styleNumber="$mi"><point name="P" styleNumber="5">(1,2)</point><pointList name="pl" styleNumber="5">(3,4)</pointList><function name="f" styleNumber="5">x</function></group>
`,
            });
            const rendererState =
                core.core.rendererInstructionBuilder.rendererState;
            async function colors() {
                const P = await resolvePathToNodeIdx("P");
                const f = await resolvePathToNodeIdx("f");
                const pl = await resolvePathToNodeIdx("pl");
                const entry =
                    rendererState[
                        core.core.rendererInstructionBuilder.rendererIdxForListEntry(
                            core.core._components[pl],
                            0,
                        )
                    ];
                return [
                    rendererState[P].stateValues.textStyleWhereDrawn.textColor,
                    rendererState[f].stateValues.textStyleWhereDrawn.textColor,
                    entry.stateValues.textStyleWhereDrawn.textColor,
                ];
            }
            await core.returnAllStateVariables(false, true);
            expect(await colors()).eqls(["#D4042D", "#D4042D", "#D4042D"]);
            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await core.returnAllStateVariables(false, true);
            // Their own style, 5, didn't change; only the text color around
            // them did.
            expect(await colors()).eqls(["#BE5A0E", "#BE5A0E", "#BE5A0E"]);
        },
    );

    // `textColor`, `textStyleDescription` and the other style properties
    // report the object's own style, wherever it is drawn (decided in
    // review). Drawn as text, its coordinates are in the text color of its
    // container's style. A point in a `<p styleNumber="4">` with none of its
    // own inherits 4, so there the two agree; one with its own
    // `styleNumber="2"` reports style 2, and an unstyled one in a plain `<p>`
    // reports style 1, while both are drawn in the `<p>`'s text color.
    it.skipIf(process.env.DOENET_TEST_CORE === "rust")(
        "a graphical object's style properties report its own style, not the style it is drawn in as text",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<p name="p1" styleNumber="4"><point name="P" styleNumber="2">(1,2)</point> <point name="Q">(3,4)</point></p>
<p name="p2"><point name="R">(5,6)</point></p>
<p name="q">$P.styleNumber, $P.textColor, $P.textStyleDescription; $Q.styleNumber, $Q.textColor; $R.styleNumber, $R.textColor, $R.textStyleDescription</p>
`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const own: Record<string, [number, string, string]> = {
                P: [2, "red", "red"],
                Q: [4, "purple", "purple"],
                R: [1, "blue", "blue"],
            };
            for (const [
                name,
                [styleNumber, color, description],
            ] of Object.entries(own)) {
                const sv =
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                expect(sv.styleNumber, name).eq(styleNumber);
                expect(sv.textColor, name).eq(color);
                expect(sv.textStyleDescription, name).eq(description);
            }
            expect(
                stateVariables[await resolvePathToNodeIdx("q")].stateValues
                    .text,
            ).eq("2, red, red; 4, purple; 1, blue, blue");
            // drawn in the `<p>`'s text color, through the math standing for
            // each point in the `<p>`
            const rendererState =
                core.core.rendererInstructionBuilder.rendererState;
            async function colorsDrawn(name: string) {
                return rendererState[
                    await resolvePathToNodeIdx(name)
                ].childrenInstructions
                    .filter((child: any) => child?.componentIdx !== undefined)
                    .map((child: any) => {
                        const sv =
                            rendererState[child.componentIdx].stateValues;
                        return (sv.textStyleWhereDrawn ?? sv.selectedStyle)
                            .textColor;
                    });
            }
            expect(await colorsDrawn("p1")).eqls(["#644CD6", "#644CD6"]);
            expect(await colorsDrawn("p2")).eqls(["black"]);
        },
    );

    // A 0 that reaches a graphical object's `styleNumber` through a reference
    // is judged as the document runs (DIAGNOSTICS-2.8): while it is 0, the
    // attribute is read as not written, with an info at it that goes when
    // the value changes (DIAGNOSTICS-2.9); when the DoenetML decides the 0,
    // it is a warning (DIAGNOSTICS-2.2).
    it(
        "a style 0 that reaches a graphical object through a reference is read as not written, with an info that follows the value",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<mathInput name="mi" prefill="0"/>
<graph styleNumber="3"><point name="P" styleNumber="$mi">(1,2)</point></graph>
<graph><point name="Q" styleNumber="$mi">(1,2)</point><circle name="c" styleNumber="$mi"/></graph>
<text name="t" styleNumber="$mi">a</text>
`,
            });
            async function state() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const result: Record<string, [number, string]> = {};
                for (const name of ["P", "Q", "c", "t"]) {
                    const sv =
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues;
                    result[name] = [sv.styleNumber, sv.selectedStyle.textColor];
                }
                return result;
            }
            // as if `styleNumber` weren't written: the graph's 3 for P, the
            // default 1 for Q and c; text can take 0
            expect(await state()).eqls({
                P: [3, "#BE5A0E"],
                Q: [1, "#2963FF"],
                c: [1, "#2963FF"],
                t: [0, "black"],
            });
            function infos() {
                return getDiagnosticsByType(core)
                    .infos.filter((d: any) => d.code === "doenet-i0048")
                    .map((d: any) => [
                        d.position.start.line,
                        d.position.start.column,
                        d.message,
                    ]);
            }
            expect(infos()).eqls([
                [
                    3,
                    40,
                    "Invalid value `0` for attribute `styleNumber`, using value `3`",
                ],
                [
                    4,
                    24,
                    "Invalid value `0` for attribute `styleNumber`, using value `1`",
                ],
                [
                    4,
                    72,
                    "Invalid value `0` for attribute `styleNumber`, using value `1`",
                ],
            ]);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(await state()).eqls({
                P: [2, "#D4042D"],
                Q: [2, "#D4042D"],
                c: [2, "#D4042D"],
                t: [2, "#D4042D"],
            });
            expect(infos()).eqls([]);

            await updateMathInputValue({
                latex: "0",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect((await state()).Q).eqls([1, "#2963FF"]);
            expect(infos()).toHaveLength(3);
        },
    );

    // Read as not written, the style number is what is around the object, or
    // its default, so the info names the value used, which follows a
    // container's style number as it changes.
    it(
        "the info about a style 0 reaching a graphical object names the style number it takes",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<mathInput name="mi" prefill="0"/><mathInput name="k" prefill="3"/>
<graph styleNumber="$k"><point name="P" styleNumber="$mi">(1,2)</point></graph>
<p styleNumber="5">a <point name="A" styleNumber="$mi">(1,2)</point></p>
<section styleNumber="0"><p>b <point name="B" styleNumber="$mi">(1,2)</point></p></section>
`,
            });
            async function styleNumbersAndInfos() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const styleNumbers: Record<string, number> = {};
                for (const name of ["P", "A", "B"]) {
                    styleNumbers[name] =
                        stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].stateValues.styleNumber;
                }
                const infos = getDiagnosticsByType(core)
                    .infos.filter((d: any) => d.code === "doenet-i0048")
                    .map((d: any) => [d.position.start.line, d.message])
                    .sort((a: any, b: any) => a[0] - b[0]);
                return { styleNumbers, infos };
            }
            const using = (n: number) =>
                `Invalid value \`0\` for attribute \`styleNumber\`, using value \`${n}\``;
            expect(await styleNumbersAndInfos()).eqls({
                styleNumbers: { P: 3, A: 5, B: 1 },
                infos: [
                    [3, using(3)],
                    [4, using(5)],
                    [5, using(1)],
                ],
            });

            await updateMathInputValue({
                latex: "4",
                componentIdx: await resolvePathToNodeIdx("k"),
                core,
            });
            expect(await styleNumbersAndInfos()).eqls({
                styleNumbers: { P: 4, A: 5, B: 1 },
                infos: [
                    [3, using(4)],
                    [4, using(5)],
                    [5, using(1)],
                ],
            });
        },
    );

    // A reference from inside a graph that isn't fixed counts as one that can
    // change (DIAGNOSTICS-2.2's exceptions), so the 0 is decided here in a
    // fixed graph and on a button.
    it(
        "a style 0 the DoenetML decides, reaching a graphical object through a reference, is a warning",
        { tags: [...principle("INHERITANCE-1.5"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<number name="n">0</number><graph fixed><point name="P" styleNumber="$n"/></graph><number name="m">1</number><updateValue name="uv" target="$m" newValue="2" styleNumber="$n"/>`,
            });
            for (const name of ["P", "uv"]) {
                const sv = await stateValuesOf(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(sv.styleNumber, name).eq(1);
            }
            const { errors, warnings, infos } = getDiagnosticsByType(core);
            expect(errors).eqls([]);
            expect(infos.map((d: any) => d.code)).eqls([]);
            expect(warnings.map((d: any) => d.code)).eqls([
                "doenet-i0048",
                "doenet-i0048",
            ]);
        },
    );
});
