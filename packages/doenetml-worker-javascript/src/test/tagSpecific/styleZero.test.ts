import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";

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

    it(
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
            const expected: Record<string, [number, string]> = {
                A: [1, "black"],
                v: [1, "black"],
                l: [1, "black"],
                B: [3, "#BE5A0E"],
                C: [2, "black"],
                D: [3, "#BE5A0E"],
                E: [2, "#D4042D"],
            };
            for (const [name, [styleNumber, color]] of Object.entries(
                expected,
            )) {
                const sv = await stateValuesOf(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(sv.styleNumber, name).eq(styleNumber);
                expect(sv.textStyleWhereDrawn.textColor, name).eq(color);
            }
            // In the graph, P is drawn in its own style; its copies `$P` in
            // prose keep its style number and are in the text color around
            // them.
            const P = await stateValuesOf(core, resolvePathToNodeIdx, "P");
            expect(P.selectedStyle.markerColor).eq("#D4042D");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const named = new Set<number>();
            for (const name of ["P", ...Object.keys(expected)]) {
                named.add(await resolvePathToNodeIdx(name));
            }
            const copyColors = Object.entries(stateVariables)
                .filter(
                    ([idx, c]: [string, any]) =>
                        c.componentType === "point" && !named.has(Number(idx)),
                )
                .map(([, c]: [string, any]) => [
                    c.stateValues.styleNumber,
                    c.stateValues.textStyleWhereDrawn.textColor,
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
});
