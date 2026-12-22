import { afterEach, describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import { setRepeatListsEnabled } from "../../utils/dast/repeatLists";
import { cleanLatex } from "../utils/math";
import {
    movePoint,
    submitAnswer,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";
import { widthsBySize } from "@doenet/utils";
import {
    getDiagnosticsByType,
    withoutTypedListTagDeprecations,
} from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

const externalDoenetMLs = {
    abc: `
<module>          
<moduleAttributes>
<text name="title">Find point</text>
<math name="initialx">0</math>
<math name="initialy">0</math>
<math name="goalx">3</math>
<math name="goaly">4</math>
<text name="size">medium</text>
<number name="aspectRatio">1</number>
</moduleAttributes>

<setup>
<math name="initialxCopy" copy="$initialx" />
<math name="initialyCopy" copy="$initialy" />
</setup>

<problem name="prob"><title>$title</title>

<p>Move the point to <m name="m">($goalx, $goaly)</m>.</p>
<graph name="graph" size="$size" aspectRatio="$aspectRatio">
<point x="$initialxCopy" y="$initialyCopy" name="P">
  <attractTo><point x="$goalx" y="$goaly" ></point></attractTo>
</point>
</graph>

<answer name="ans">
<award referencesAreResponses="$P">
<when>
  $P = ($goalx, $goaly)
</when>
</award>
</answer>
</problem>
</module>`,
    def: `
        <module>          
        <moduleAttributes>
            <text name="title">Original title</text>
        </moduleAttributes>

        <problem name="prob"><title>$title</title>

        </problem>
        </module>
    `,
};

describe("Module tag tests @group1", async () => {
    it(
        "module with sentence",
        { tags: principle("PLACEMENT-1.3") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <module name="m">
      <moduleAttributes>
        <text name="item">who?</text>
      </moduleAttributes>
      <p name="p">Hello $item!</p>
    </module>
    
    <p name="p2">Hello $item!</p>
    <p name="p2a">Hello $m.item!</p>

    <module copy="$m" item="plant" name="m2" />

    <p><textInput name="item2" prefill="animal" /></p>
    <module copy="$m" item="$item2" name="m3" />
    <module copy="$m" name="m4" />

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("m.p")].stateValues
                    .text,
            ).eq("Hello who?!");
            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .text,
            ).eq("Hello who?!");
            expect(
                stateVariables[await resolvePathToNodeIdx("p2a")].stateValues
                    .text,
            ).eq("Hello who?!");
            expect(
                stateVariables[await resolvePathToNodeIdx("m2.p")].stateValues
                    .text,
            ).eq("Hello plant!");
            expect(
                stateVariables[await resolvePathToNodeIdx("m3.p")].stateValues
                    .text,
            ).eq("Hello animal!");
            expect(
                stateVariables[await resolvePathToNodeIdx("m4.p")].stateValues
                    .text,
            ).eq("Hello who?!");

            await updateTextInputValue({
                text: "rock",
                componentIdx: await resolvePathToNodeIdx("item2"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("m3.p")].stateValues
                    .text,
            ).eq("Hello rock!");
            expect(
                stateVariables[await resolvePathToNodeIdx("m.p")].stateValues
                    .text,
            ).eq("Hello who?!");
            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .text,
            ).eq("Hello who?!");
            expect(
                stateVariables[await resolvePathToNodeIdx("m2.p")].stateValues
                    .text,
            ).eq("Hello plant!");
            expect(
                stateVariables[await resolvePathToNodeIdx("m4.p")].stateValues
                    .text,
            ).eq("Hello who?!");
        },
    );

    it("module with graph", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <module name="m">
      <moduleAttributes>
        <math name="x">3</math>
        <math name="y">5</math>
        <text name="size">medium</text>
        <number name="aspectRatio">1</number>
      </moduleAttributes>

      <graph size="$size" aspectRatio="$aspectRatio" name="g">
        <point name="p" x="$x" y="$y" />
      </graph>
      <p>Point coords:
        <mathInput name="x2">$p.x</mathInput>
        <mathInput name="y2">$p.y</mathInput>
      </p>
    </module>

    <p>Point coords: <mathInput name="px" prefill="7" /> <mathInput name="py" prefill='-7' /></p>
    <p>Graph size: <textInput name="s" prefill="small" /> <mathInput name="ar" prefill="1/2" /></p>
    
    <module copy="$m" x="$px" y="$py" size="$s" aspectRatio="$ar" name="m2" />
    `,
        });

        async function check_items({
            p1,
            p2,
            size,
            ar,
        }: {
            p1: number[];
            p2: number[];
            size: string;
            ar: number;
        }) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("m.g")].stateValues
                    .size,
            ).eq("medium");
            expect(
                stateVariables[await resolvePathToNodeIdx("m.g")].stateValues
                    .width.size,
            ).eq(widthsBySize["medium"]);
            expect(
                stateVariables[await resolvePathToNodeIdx("m.g")].stateValues
                    .aspectRatio,
            ).eq(1);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("m.p")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls(p1);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2.g")].stateValues
                    .size,
            ).eq(size);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2.g")].stateValues
                    .width.size,
            ).eq(widthsBySize[size]);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2.g")].stateValues
                    .aspectRatio,
            ).eq(ar);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("m2.p")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls(p2);
        }

        let p1 = [3, 5];
        let p2 = [7, -7];
        let size = "small";
        let ar = 0.5;

        await check_items({ p1, p2, size, ar });

        p1 = [-6, 9];
        await updateMathInputValue({
            latex: p1[0].toString(),
            componentIdx: await resolvePathToNodeIdx("m.x2"),
            core,
        });
        await updateMathInputValue({
            latex: p1[1].toString(),
            componentIdx: await resolvePathToNodeIdx("m.y2"),
            core,
        });
        await check_items({ p1, p2, size, ar });

        p2 = [1, 2];
        size = "large";
        ar = 3 / 2;
        await updateMathInputValue({
            latex: p2[0].toString(),
            componentIdx: await resolvePathToNodeIdx("px"),
            core,
        });
        await updateMathInputValue({
            latex: p2[1].toString(),
            componentIdx: await resolvePathToNodeIdx("py"),
            core,
        });
        await updateTextInputValue({
            text: size,
            componentIdx: await resolvePathToNodeIdx("s"),
            core,
        });
        await updateMathInputValue({
            latex: "3/2",
            componentIdx: await resolvePathToNodeIdx("ar"),
            core,
        });
        await check_items({ p1, p2, size, ar });

        p2 = [-3, 4];

        await updateMathInputValue({
            latex: p2[0].toString(),
            componentIdx: await resolvePathToNodeIdx("m2.x2"),
            core,
        });
        await updateMathInputValue({
            latex: p2[1].toString(),
            componentIdx: await resolvePathToNodeIdx("m2.y2"),
            core,
        });
        await check_items({ p1, p2, size, ar });

        p1 = [-8, 9];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("m.p"),
            x: p1[0],
            y: p1[1],
            core,
        });
        await check_items({ p1, p2, size, ar });

        p2 = [6, -10];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("m2.p"),
            x: p2[0],
            y: p2[1],
            core,
        });
        await check_items({ p1, p2, size, ar });
    });

    it("module inside a module", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <module name="m">
      <moduleAttributes>
        <math name="x">3</math>
        <math name="y">5</math>
      </moduleAttributes>
      <graph>
        <point name="p" x="$x" y="$y" />
      </graph>
    </module>

    <module name="n">
      <moduleAttributes>
        <math name="u">1</math>
        <math name="v">-2</math>
      </moduleAttributes>
      <graph>
        <point name="p" x="$u" y="$v" />
      </graph>
      <math name="vfixed" fixed hide>$v</math>
      <module copy="$m" x="$u+$vfixed" y="9" name="m2" />
      
    </module>

    <p>Point coords: <mathInput name="px" prefill="7" /> <mathInput name="py" prefill='-7' /></p>
    <module copy="$n" u="$px" v="$py" name="n2" />

    `,
        });

        async function check_items({
            mx,
            my,
            nx,
            ny,
            nmy,
            n2x,
            n2y,
            n2my,
        }: {
            mx: number;
            my: number;
            nx: number;
            ny: number;
            nmy: number;
            n2x: number;
            n2y: number;
            n2my: number;
        }) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("m.p")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([mx, my]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("n.p")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([nx, ny]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("n.m2.p")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([nx + ny, nmy]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("n2.p")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([n2x, n2y]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("n2.m2.p")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([n2x + n2y, n2my]);
        }

        let mx = 3;
        let my = 5;
        let nx = 1;
        let ny = -2;
        let nmy = 9;
        let n2x = 7;
        let n2y = -7;
        let n2my = 9;

        await check_items({ mx, my, nx, ny, nmy, n2x, n2y, n2my });

        n2x = -6;
        n2y = 8;
        await updateMathInputValue({
            latex: n2x.toString(),
            componentIdx: await resolvePathToNodeIdx("px"),
            core,
        });
        await updateMathInputValue({
            latex: n2y.toString(),
            componentIdx: await resolvePathToNodeIdx("py"),
            core,
        });
        await check_items({ mx, my, nx, ny, nmy, n2x, n2y, n2my });

        mx = -2;
        my = -4;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("m.p"),
            x: mx,
            y: my,
            core,
        });
        await check_items({ mx, my, nx, ny, nmy, n2x, n2y, n2my });

        nx = 7;
        ny = -3;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("n.p"),
            x: nx,
            y: ny,
            core,
        });
        await check_items({ mx, my, nx, ny, nmy, n2x, n2y, n2my });

        nx = -2;
        nmy = -7;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("n.m2.p"),
            x: nx + ny,
            y: nmy,
            core,
        });
        await check_items({ mx, my, nx, ny, nmy, n2x, n2y, n2my });

        n2x = 4;
        n2y = 5;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("n2.p"),
            x: n2x,
            y: n2y,
            core,
        });
        await check_items({ mx, my, nx, ny, nmy, n2x, n2y, n2my });

        n2x = -10;
        n2my = -6;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("n2.m2.p"),
            x: n2x + n2y,
            y: n2my,
            core,
        });
        await check_items({ mx, my, nx, ny, nmy, n2x, n2y, n2my });
    });

    it("apply sugar in module attributes", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <module name="m">
      <moduleAttributes>
        <point name="P">(1,2)</point>
      </moduleAttributes>
      <p>Point: <point extend="$P" name="p" /></p>
    </module>
    
    <module copy="$m" P="(3,4)" name="m2" />

    <graph>
      <point name="Q">(5,6)</point>
    </graph>
    <module copy="$m" P="$Q" name="m3" />
    

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("m.p")
            ].stateValues.xs.map((v) => v.tree),
        ).eqls([1, 2]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("m2.p")
            ].stateValues.xs.map((v) => v.tree),
        ).eqls([3, 4]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("m3.p")
            ].stateValues.xs.map((v) => v.tree),
        ).eqls([5, 6]);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("Q"),
            x: 7,
            y: 8,
            core,
        });
        expect(
            stateVariables[
                await resolvePathToNodeIdx("m3.p")
            ].stateValues.xs.map((v) => v.tree),
        ).eqls([7, 8]);
    });

    it(
        "a module attribute replaces the coordinates written on its default",
        { tags: principle("PLACEMENT-1.3") },
        async () => {
            // The value passed replaces the default's value, whether its
            // content or the attributes that give what the content gives
            // (PLACEMENT-1.3; as a copy's written children do, COPIES-1.10).
            // The other attributes stay.
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <module name="m">
      <moduleAttributes>
        <point name="A" xs="1 2"/>
        <point name="B" x="1" y="2"/>
        <point name="C" coords="(1,2)"/>
        <point name="D" x="1">(5,6)</point>
        <point name="E" xs="1 2" displayDigits="1">(5,6)</point>
        <vector name="F" displacement="(1,2)"/>
        <vector name="G" xs="1 2"/>
        <vector name="H" x="1" y="2"/>
      </moduleAttributes>
      <point extend="$A" name="a" />
      <point extend="$B" name="b" />
      <point extend="$C" name="c" />
      <point extend="$D" name="d" />
      <point extend="$E" name="e" />
      <vector extend="$F" name="f" />
      <vector extend="$G" name="g" />
      <vector extend="$H" name="h" />
    </module>

    <module copy="$m" name="m2" A="(3,4)" B="(3,4)" C="(3,4)" D="(3,4)"
      E="(3.14,4)" F="(3,4)" G="(3,4)" H="(3,4)" />
    `,
            });

            const diagnosticsBefore = getDiagnosticsByType(
                core,
            ).warnings.filter((d: any) => d.code === "doenet-w0202");
            // only the default `E`'s own content, overridden by its `xs`
            expect(diagnosticsBefore.length).eq(1);

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const valueOf = async (name: string) => {
                const sv =
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                return (sv.xs ?? sv.displacement).map((v) => v.tree);
            };
            expect(await valueOf("m.a")).eqls([1, 2]);
            expect(await valueOf("m.b")).eqls([1, 2]);
            expect(await valueOf("m.c")).eqls([1, 2]);
            expect(await valueOf("m.d")).eqls([1, 6]);
            expect(await valueOf("m.e")).eqls([1, 2]);
            expect(await valueOf("m.f")).eqls([1, 2]);
            expect(await valueOf("m.g")).eqls([1, 2]);
            expect(await valueOf("m.h")).eqls([1, 2]);
            for (const name of ["a", "b", "c", "d", "f", "g", "h"]) {
                expect(await valueOf(`m2.${name}`), name).eqls([3, 4]);
            }
            expect(await valueOf("m2.e")).eqls([3.14, 4]);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2.e")].stateValues
                    .displayDigits,
            ).eq(1);
        },
    );

    it("a module attribute replaces a default whose content is a reference or a tag", async () => {
        // The sugar makes such content into the default's `coords` (or
        // `displacement`), which the value passed replaces with the rest of
        // its content
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <point name="A">(5,6)</point>
    <module name="m">
      <moduleAttributes>
        <point name="P">$A</point>
        <point name="Q"><math>(1,2)</math></point>
        <vector name="W">$A</vector>
      </moduleAttributes>
      <p name="p">$P $Q $W</p>
    </module>

    <module copy="$m" name="m2" P="(3,4)" Q="(3,4)" W="(3,4)" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m.p")].stateValues.text,
        ).eq("(5, 6) (1, 2) (5, 6)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m2.p")].stateValues.text,
        ).eq("(3, 4) (3, 4) (3, 4)");
        expect(
            getDiagnosticsByType(core).warnings.map((d: any) => d.code),
        ).eqls([]);
    });

    it("invalid attributes ignored in module", async () => {
        // disabled is already an attribute on all components, so we can't add a custom attribute with that name
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <module name='m'>
      <moduleAttributes>
        <boolean name="disabled">true</boolean>
      </moduleAttributes>
      <p name="p">Disabled? $disabled</p>
    </module>
    
    <module copy="$m" name="m1" />
    <module copy="$m" disabled="true" name="m2" />
    <module copy="$m" disabled="false" name="m3" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m.p")].stateValues.text,
        ).eq("Disabled? true");
        expect(
            stateVariables[await resolvePathToNodeIdx("m1.p")].stateValues.text,
        ).eq("Disabled? true");
        expect(
            stateVariables[await resolvePathToNodeIdx("m2.p")].stateValues.text,
        ).eq("Disabled? true");
        expect(
            stateVariables[await resolvePathToNodeIdx("m3.p")].stateValues.text,
        ).eq("Disabled? true");

        let diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);
        expect(diagnosticsByType.warnings[0].message).contain(
            `The component \`<boolean name="disabled">\` cannot be used as an attribute for a module because the \`<module>\` component type already has a "disabled" attribute defined`,
        );
    });

    it(
        "copy module and overwrite attribute values",
        { tags: principle("PLACEMENT-1.3") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <module name="md">
      <moduleAttributes>
        <number name="n">2</number>
        <number name="m">1</number>
      </moduleAttributes>
      <p name="p1">The first number is $m; the second number is $n.</p>
      <p name="p2">Next value? <mathInput name="q" />  OK <math extend="$q" name="q2" /> it is.</p>
    </module>
    
    <module copy="$md" name="md1" />
    <module copy="$md1" n="10" name="md2" />
    <module copy="$md2" m="100" name="md3" />
    <module copy="$md3" n="0" name="md4" />

    <module copy="$md" m="13" n="17" name="md5" />
    <module copy="$md5" m="" n="a" name="md6" />
    <module copy="$md6" m="3" n="4" name="md7" />

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("md.p1")].stateValues
                    .text,
            ).eq("The first number is 1; the second number is 2.");
            expect(
                stateVariables[await resolvePathToNodeIdx("md1.p1")].stateValues
                    .text,
            ).eq("The first number is 1; the second number is 2.");
            expect(
                stateVariables[await resolvePathToNodeIdx("md2.p1")].stateValues
                    .text,
            ).eq("The first number is 1; the second number is 10.");
            expect(
                stateVariables[await resolvePathToNodeIdx("md3.p1")].stateValues
                    .text,
            ).eq("The first number is 100; the second number is 10.");
            expect(
                stateVariables[await resolvePathToNodeIdx("md4.p1")].stateValues
                    .text,
            ).eq("The first number is 100; the second number is 0.");
            expect(
                stateVariables[await resolvePathToNodeIdx("md5.p1")].stateValues
                    .text,
            ).eq("The first number is 13; the second number is 17.");
            expect(
                stateVariables[await resolvePathToNodeIdx("md6.p1")].stateValues
                    .text,
            ).eq("The first number is NaN; the second number is NaN.");
            expect(
                stateVariables[await resolvePathToNodeIdx("md7.p1")].stateValues
                    .text,
            ).eq("The first number is 3; the second number is 4.");

            for (let i = 0; i <= 7; i++) {
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`md${i || ""}.q2`)
                    ].stateValues.value.tree,
                ).eq("\uff3f");
            }

            let qs = ["x", "y", "z", "u", "v", "w", "s", "t"];

            for (let [i, v] of qs.entries()) {
                await updateMathInputValue({
                    latex: v,
                    componentIdx: await resolvePathToNodeIdx(`md${i || ""}.q`),
                    core,
                });
            }

            stateVariables = await core.returnAllStateVariables(false, true);
            for (let [i, v] of qs.entries()) {
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`md${i || ""}.q2`)
                    ].stateValues.value.tree,
                ).eq(v);
            }
        },
    );

    it("module attributes named displayDigits and displayDecimals are independent on a copy", async () => {
        // a module does not declare the number-display pair, so one of them
        // written on a copy does not replace the other on its source
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <module name="m">
      <moduleAttributes>
        <integer name="displayDigits">7</integer>
        <integer name="displayDecimals">3</integer>
      </moduleAttributes>
      <p name="p">$displayDigits $displayDecimals</p>
    </module>
    <module copy="$m" displayDigits="4" name="m2" />
    <module copy="$m2" displayDecimals="1" name="m3" />
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m2.p")].stateValues.text,
        ).eq("4 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("m3.p")].stateValues.text,
        ).eq("4 1");
    });

    it("copy referencesAreResponses with parent target", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup>
      <module name="mod">
        <moduleAttributes>
          <text name="title">Find point</text>
          <math name="initialx">0</math>
          <math name="initialy">0</math>
          <math name="goalx">3</math>
          <math name="goaly">4</math>
          <number name="width">300</number>
          <number name="aspectRatio">1</number>
        </moduleAttributes>
      
        <problem name="prob"><title>$title</title>
      
          <p>Move the point to <m name="m">($goalx, $goaly)</m>.</p>
          <graph width="$width" aspectRatio="$aspectRatio">
            <point x="$initialx" y="$initialy" name="P">
                <attractTo><point x="$goalx" y="$goaly" ></point></attractTo>
            </point>
          </graph>
      
          <answer name="ans" >
            <award referencesAreResponses="$P">
              <when>
                $P = ($goalx, $goaly)
              </when>
            </award>
          </answer>
        </problem>
      </module>
    </setup>


    <section><title>First one</title>
    <module copy="$mod" name="m1" />

    <p>Submitted response for problem 1: <math name="sr1">$m1.ans.submittedResponse</math></p>
    <p>Credit for problem 1: <number extend="$m1.prob.creditAchieved" name="ca1"/></p>
    </section>

    <section><title>Second one</title>

    <p>Now, let's use initial point <m name="coordsa">(<math name="xa">-3</math>, <math name="ya">3</math>)</m> and the goal point <m name="coordsb">(<math name="xb">7</math>, <math name="yb">-5</math>)</m> </p>

    
    <module copy="$mod" title="Find point again" goalX="$xb" GoaLy="$yb" initialX="$xa" initialy="$ya" width="200px" aspectRatio="1" name="m2" />
    <p>Submitted response for problem 2: <math name="sr2">$m2.ans.submittedResponse</math></p>
    <p>Credit for problem 2: <number extend="$m2.prob.creditAchieved" name="ca2" /></p>
    </section>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("m1.m")].stateValues
                    .latex,
            ),
        ).eq("(3,4)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("coordsa")]
                    .stateValues.latex,
            ),
        ).eq("(-3,3)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("coordsb")]
                    .stateValues.latex,
            ),
        ).eq("(7,-5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("m2.m")].stateValues
                    .latex,
            ),
        ).eq("(7,-5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr1")].stateValues
                    .latex,
            ),
        ).eq("＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca1")].stateValues.value,
        ).eq(0);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr2")].stateValues
                    .latex,
            ),
        ).eq("＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca2")].stateValues.value,
        ).eq(0);

        expect(
            stateVariables[
                await resolvePathToNodeIdx("m1.P")
            ].stateValues.xs.map((v) => v.tree),
        ).eqls([0, 0]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("m2.P")
            ].stateValues.xs.map((v) => v.tree),
        ).eqls([-3, 3]);

        // submit answers
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("m1.ans"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("m2.ans"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr1")].stateValues
                    .latex,
            ),
        ).eq("(0,0)");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca1")].stateValues.value,
        ).eq(0);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr2")].stateValues
                    .latex,
            ),
        ).eq("(-3,3)");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca2")].stateValues.value,
        ).eq(0);

        // move near correct answers
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("m1.P"),
            x: 3.2,
            y: 3.9,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("m2.P"),
            x: 7.2,
            y: -4.9,
            core,
        });
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("m1.m")].stateValues
                    .latex,
            ),
        ).eq("(3,4)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("coordsa")]
                    .stateValues.latex,
            ),
        ).eq("(-3,3)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("coordsb")]
                    .stateValues.latex,
            ),
        ).eq("(7,-5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("m2.m")].stateValues
                    .latex,
            ),
        ).eq("(7,-5)");

        // submit answers
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("m1.ans"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("m2.ans"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr1")].stateValues
                    .latex,
            ),
        ).eq("(3,4)");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca1")].stateValues.value,
        ).eq(1);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr2")].stateValues
                    .latex,
            ),
        ).eq("(7,-5)");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca2")].stateValues.value,
        ).eq(1);
    });

    it("external module", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section><title>First one</title>
    <module copy='doenet:abc' name="m1" />

    <p>Submitted response for problem 1: <math name="sr1">$m1.ans.submittedResponse</math></p>
    <p>Credit for problem 1: <number extend="$m1.prob.creditAchieved" name="ca1" /></p>
    </section>

    <section><title>Second one</title>

    <p>Now, let's use initial point <m name="coordsa">(<math name="xa">-3</math>, <math name="ya">3</math>)</m> and the goal point <m name="coordsb">(<math name="xb">7</math>, <math name="yb">-5</math>)</m> </p>

    
    <module copy='doenet:abc' title="Find point again" goalX="$xb" GoaLy="$yb" initialX="$xa" initialy="$ya" size="medium" aspectRatio="1" name="m2" />
    <p>Submitted response for problem 2: <math name="sr2">$m2.ans.submittedResponse</math></p>
    <p>Credit for problem 2: <number extend="$m2.prob.creditAchieved" name="ca2" /></p>
    </section>

    `,
            externalDoenetMLs,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("m1.m")].stateValues
                    .latex,
            ),
        ).eq("(3,4)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("coordsa")]
                    .stateValues.latex,
            ),
        ).eq("(-3,3)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("coordsb")]
                    .stateValues.latex,
            ),
        ).eq("(7,-5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("m2.m")].stateValues
                    .latex,
            ),
        ).eq("(7,-5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr1")].stateValues
                    .latex,
            ),
        ).eq("＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca1")].stateValues.value,
        ).eq(0);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr2")].stateValues
                    .latex,
            ),
        ).eq("＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca2")].stateValues.value,
        ).eq(0);

        expect(
            stateVariables[
                await resolvePathToNodeIdx("m1.P")
            ].stateValues.xs.map((v) => v.tree),
        ).eqls([0, 0]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("m2.P")
            ].stateValues.xs.map((v) => v.tree),
        ).eqls([-3, 3]);

        // submit answers
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("m1.ans"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("m2.ans"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr1")].stateValues
                    .latex,
            ),
        ).eq("(0,0)");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca1")].stateValues.value,
        ).eq(0);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr2")].stateValues
                    .latex,
            ),
        ).eq("(-3,3)");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca2")].stateValues.value,
        ).eq(0);

        // move near correct answers
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("m1.P"),
            x: 3.2,
            y: 3.9,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("m2.P"),
            x: 7.2,
            y: -4.9,
            core,
        });
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("m1.m")].stateValues
                    .latex,
            ),
        ).eq("(3,4)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("coordsa")]
                    .stateValues.latex,
            ),
        ).eq("(-3,3)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("coordsb")]
                    .stateValues.latex,
            ),
        ).eq("(7,-5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("m2.m")].stateValues
                    .latex,
            ),
        ).eq("(7,-5)");

        // submit answers
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("m1.ans"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("m2.ans"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr1")].stateValues
                    .latex,
            ),
        ).eq("(3,4)");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca1")].stateValues.value,
        ).eq(1);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("sr2")].stateValues
                    .latex,
            ),
        ).eq("(7,-5)");
        expect(
            stateVariables[await resolvePathToNodeIdx("ca2")].stateValues.value,
        ).eq(1);
    });

    it("get new title when copy external module", async () => {
        // This test makes sure that the references are resolved correctly when
        // copying a module that is a copy of external content.
        // This tests makes sure we don't get a duplicate component index
        // due to a copy not resolving its source's `generatedVariantInfo` state variable before expanding
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <module title="New title" copy="doenet:def" name="g" />
        <module copy="$g" name="g2" />
        <module copy="$g" name="g3" title="Newer title" />
        <p name="gTitle">$g.title</p>
        <p name="g2Title">$g2.title</p>
        <p name="g3Title">$g3.title</p>
    `,
            externalDoenetMLs,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("g.title")].stateValues
                .value,
        ).eq("New title");
        expect(
            stateVariables[await resolvePathToNodeIdx("g2.title")].stateValues
                .value,
        ).eq("New title");
        expect(
            stateVariables[await resolvePathToNodeIdx("g3.title")].stateValues
                .value,
        ).eq("Newer title");

        expect(
            stateVariables[await resolvePathToNodeIdx("gTitle")].stateValues
                .text,
        ).eq("New title");
        expect(
            stateVariables[await resolvePathToNodeIdx("g2Title")].stateValues
                .text,
        ).eq("New title");
        expect(
            stateVariables[await resolvePathToNodeIdx("g3Title")].stateValues
                .text,
        ).eq("Newer title");
    });

    it("external module inside a module", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `

    <module name="g">
      <moduleAttributes>
        <math name="a">1</math>
        <math name="b">2</math>
        <math name="c">3</math>
        <text name="size">medium</text>
        <number name="aspectRatio">1</number>
      </moduleAttributes>
    
      <p>Make the goal be <m name="m1">($a,$b)</m>.</p>
      <p>Make the <m>x</m> value of the initial point be <m name="m3">$c</m>.</p>
      <module size="$size" aspectRatio="$aspectRatio" goalx="$a" goaly="$b" iniTialX="$c" title="Embedded find point" copy="doenet:abc" name="extMod" />
    
      <p>Submitted response for problem: <math name="sr">$extMod.ans.submittedResponse</math></p>
      <p>Credit for problem: <number extend="$extMod.prob.creditAchieved" name="ca" /></p>

    </module>
    
    <module copy="$g" b="-5" c="9" size="small" aspectRatio="4/5" name="g2" />
    <module copy="$g" a="7" c="-3" size="large" aspectRatio="1.2" name="g3" />
    `,
            externalDoenetMLs,
        });

        let smallWidth = 255;
        let mediumWidth = 425;
        let largeWidth = 595;

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g.m1")].stateValues
                    .latex,
            ),
        ).eq("(1,2)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g.m3")].stateValues
                    .latex,
            ),
        ).eq("3");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g.extMod.m")]
                    .stateValues.latex,
            ),
        ).eq("(1,2)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g.sr")].stateValues.text,
        ).eq("＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("g.ca")].stateValues.text,
        ).eq("0");

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g2.m1")].stateValues
                    .latex,
            ),
        ).eq("(1,-5)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g2.m3")].stateValues
                .latex,
        ).eq("9");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g2.extMod.m")]
                    .stateValues.latex,
            ),
        ).eq("(1,-5)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g2.sr")].stateValues
                .text,
        ).eq("＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("g2.ca")].stateValues
                .text,
        ).eq("0");

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g3.m1")].stateValues
                    .latex,
            ),
        ).eq("(7,2)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g3.m3")].stateValues
                .text,
        ).eq("-3");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g3.extMod.m")]
                    .stateValues.latex,
            ),
        ).eq("(7,2)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g3.sr")].stateValues
                .text,
        ).eq("＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("g3.ca")].stateValues
                .text,
        ).eq("0");

        expect(
            stateVariables[
                await resolvePathToNodeIdx("g.extMod.P")
            ].stateValues.xs.map((x) => x.tree),
        ).eqls([3, 0]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("g2.extMod.P")
            ].stateValues.xs.map((x) => x.tree),
        ).eqls([9, 0]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("g3.extMod.P")
            ].stateValues.xs.map((x) => x.tree),
        ).eqls([-3, 0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("g.extMod.graph")]
                .stateValues.size,
        ).eq("medium");
        expect(
            stateVariables[await resolvePathToNodeIdx("g.extMod.graph")]
                .stateValues.width.size,
        ).eq(mediumWidth);
        expect(
            stateVariables[await resolvePathToNodeIdx("g.extMod.graph")]
                .stateValues.aspectRatio,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("g2.extMod.graph")]
                .stateValues.size,
        ).eq("small");
        expect(
            stateVariables[await resolvePathToNodeIdx("g2.extMod.graph")]
                .stateValues.width.size,
        ).eq(smallWidth);
        expect(
            stateVariables[await resolvePathToNodeIdx("g2.extMod.graph")]
                .stateValues.aspectRatio,
        ).eq(0.8);
        expect(
            stateVariables[await resolvePathToNodeIdx("g3.extMod.graph")]
                .stateValues.size,
        ).eq("large");
        expect(
            stateVariables[await resolvePathToNodeIdx("g3.extMod.graph")]
                .stateValues.width.size,
        ).eq(largeWidth);
        expect(
            stateVariables[await resolvePathToNodeIdx("g3.extMod.graph")]
                .stateValues.aspectRatio,
        ).eq(1.2);

        // submit answers
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("g.extMod.ans"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("g2.extMod.ans"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("g3.extMod.ans"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g.sr")].stateValues
                    .latex,
            ),
        ).eq("(3,0)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g.ca")].stateValues.text,
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g2.sr")].stateValues
                    .latex,
            ),
        ).eq("(9,0)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g2.ca")].stateValues
                .text,
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g3.sr")].stateValues
                    .latex,
            ),
        ).eq("(-3,0)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g3.ca")].stateValues
                .text,
        ).eq("0");

        // move near correct answers
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("g.extMod.P"),
            x: 1.2,
            y: 1.9,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("g2.extMod.P"),
            x: 1.2,
            y: -4.9,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("g3.extMod.P"),
            x: 7.2,
            y: 1.9,
            core,
        });

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("g.extMod.ans"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("g2.extMod.ans"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("g3.extMod.ans"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g.sr")].stateValues
                    .latex,
            ),
        ).eq("(1,2)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g.ca")].stateValues.text,
        ).eq("1");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g2.sr")].stateValues
                    .latex,
            ),
        ).eq("(1,-5)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g2.ca")].stateValues
                .text,
        ).eq("1");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g3.sr")].stateValues
                    .latex,
            ),
        ).eq("(7,2)");
        expect(
            stateVariables[await resolvePathToNodeIdx("g3.ca")].stateValues
                .text,
        ).eq("1");
    });

    it("extend copied module containing component with attribute", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <module name='m1'>
            <point y='1' name="p"/>
        </module>
        
        <module name='m2' copy='$m1' />
        <module extend='$m2' name="m3" />

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m1.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 0, 1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("m2.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 0, 1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("m3.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 0, 1]);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("m1.p"),
            x: 2,
            y: 3,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m1.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 2, 3]);
        expect(
            stateVariables[await resolvePathToNodeIdx("m2.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 0, 1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("m3.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 0, 1]);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("m2.p"),
            x: 4,
            y: 5,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m1.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 2, 3]);
        expect(
            stateVariables[await resolvePathToNodeIdx("m2.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 4, 5]);
        expect(
            stateVariables[await resolvePathToNodeIdx("m3.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 4, 5]);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("m3.p"),
            x: 6,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m1.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 2, 3]);
        expect(
            stateVariables[await resolvePathToNodeIdx("m2.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 6, 7]);
        expect(
            stateVariables[await resolvePathToNodeIdx("m3.p")].stateValues
                .coords.tree,
        ).eqls(["vector", 6, 7]);
    });

    it("extend of a module with a single child and no moduleAttributes", async () => {
        // A `<module>` accepts any attribute, and was handed the `_copy`'s
        // `createComponentIdx` -- its own index -- which its lone
        // replacement then took, so nothing was shown (#2227).
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <module name="m"><text name="t">hi</text></module>
        <p name="p1"><module extend="$m" /></p>
        <p name="p2">$m</p>
        <p name="p3"><module copy="$m" /></p>
        <p name="p4"><module extend="$m" name="e" /></p>
        <p name="p5"><text extend="$e.t" /></p>
        <p name="p6"><module copy="$m" name="c" /> <module extend="$c" name="ec" /></p>
    `,
        });

        expect(getDiagnosticsByType(core).errors).eqls([]);

        const stateVariables = await core.returnAllStateVariables(false, true);
        for (const name of ["p1", "p2", "p3", "p4", "p5"]) {
            expect(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .text,
            ).eq("hi");
        }
        expect(
            stateVariables[await resolvePathToNodeIdx("p6")].stateValues.text,
        ).eq("hi hi");
        expect(
            stateVariables[await resolvePathToNodeIdx("ec.t")].stateValues.text,
        ).eq("hi");
    });

    it("copy and extend of a module with an attribute named like an Object property", async () => {
        // The attribute names are looked up in plain objects, where
        // `constructor` and `toString` would find `Object.prototype`'s.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <module name="m">
            <moduleAttributes>
                <text name="constructor">c0</text>
                <text name="toString">t0</text>
            </moduleAttributes>
            <p name="p">$constructor $toString</p>
        </module>
        <module name="c" copy="$m" constructor="c1" toString="t1" />
        <module name="e" extend="$m" constructor="c1" toString="t1" />
    `,
        });

        // An extend shows its source's content, so it cannot be given
        // module attributes (#2404); each is named in an error.
        expect(
            getDiagnosticsByType(core).errors.map((error) => error.message),
        ).eqls(
            ["constructor", "toString"].map(
                (attribute) =>
                    `A \`<module>\` makes its content from its attributes. An \`extend\` shows the same content as \`$m\`, so it can't change \`${attribute}\`. To make the module with a different \`${attribute}\`, use \`copy\`.`,
            ),
        );

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m.p")].stateValues.text,
        ).eq("c0 t0");
        expect(
            stateVariables[await resolvePathToNodeIdx("c.p")].stateValues.text,
        ).eq("c1 t1");
        expect(
            stateVariables[await resolvePathToNodeIdx("e")].componentType,
        ).eq("_error");
    });

    it("module attribute named like a camel-cased attribute of a module", async () => {
        // `asList` is a `<module>`'s own attribute, so it cannot name a
        // module attribute. Compared against the lowercased names in
        // `ModuleAttributes`, it was missed, and set on the module or a copy,
        // it threw instead of warning (#2326). An extend takes `asList` for
        // itself, so the module attribute keeps its default without a warning.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <module name="m">
            <moduleAttributes><text name="asList">d</text></moduleAttributes>
            <p name="p">$asList</p>
        </module>
        <module name="n" asList="x">
            <moduleAttributes><text name="asList">d</text></moduleAttributes>
            <p name="p">$asList</p>
        </module>
        <module name="c" copy="$m" asList="x" />
        <module name="e" extend="$m" asList="x" />
    `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.errors).eqls([]);
        const message =
            'The component `<text name="asList">` cannot be used as an attribute for a module because the `<module>` component type already has a "asList" attribute defined.';
        expect(
            diagnosticsByType.warnings.map((warning) => warning.message),
        ).eqls([message, message]);

        const stateVariables = await core.returnAllStateVariables(false, true);
        for (const name of ["m.p", "n.p", "c.p", "e.p"]) {
            expect(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .text,
            ).eq("d");
        }
    });

    it("module attribute named isResponse", async () => {
        // `isResponse` is a `<module>`'s own attribute, kept raw, so it never
        // threw. A module attribute with that name took the value set on the
        // module. Like any other name a `<module>` already has, it now warns
        // and keeps its own value.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <module name="n" isResponse="x">
            <moduleAttributes><text name="isResponse">d</text></moduleAttributes>
            <p name="p">$isResponse</p>
        </module>
    `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.errors).eqls([]);
        expect(
            diagnosticsByType.warnings.map((warning) => warning.message),
        ).eqls([
            'The component `<text name="isResponse">` cannot be used as an attribute for a module because the `<module>` component type already has a "isResponse" attribute defined.',
        ]);

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("n.p")].stateValues.text,
        ).eq("d");
    });

    it("module attribute named like an attribute the copy used to set", async () => {
        // `link` is not an attribute of `copy` or `extend`, whose own settings
        // start with `_`, so it is a module attribute like any other: a copy
        // takes it, and an extend cannot be given it, as any module
        // attribute (#2404). A copy used to take it for itself (#2326).
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <module name="m"><moduleAttributes><text name="link">default</text></moduleAttributes><text name="t">$link</text></module>
        <p name="p1"><module copy="$m" link="custom" /></p>
        <p name="p2"><module extend="$m" link="custom" /></p>
    `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.warnings).eqls([]);
        expect(
            diagnosticsByType.errors.map((error) => [
                error.code,
                error.message,
                error.position?.start.line,
            ]),
        ).eqls([
            [
                "doenet-e0060",
                "A `<module>` makes its content from its attributes. An `extend` shows the same content as `$m`, so it can't change `link`. To make the module with a different `link`, use `copy`.",
                4,
            ],
        ]);

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("custom");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("");
    });

    it("module state inside repeat loaded correctly", async () => {
        const doenetML = `
<module name="p">
    <moduleAttributes>
        <point name="vertex">(0,0)</point>
    </moduleAttributes>
    <parabola vertex="$vertex" />
    <point name="vertex2" extend="$vertex" />
</module>

<p>y: <number name="y">3</number></p>
<p>n: <mathInput name="n" prefill="1" /></p>
<graph>
    <repeatForSequence length="$n" valueName="v" name="r">
        <setup>
            <number copy="$v" name="v2" />
        </setup>

        <module copy="$p" vertex="($v2,$y)" name="p2" />
    </repeatForSequence>
</graph>
`;

        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("r[1].p2.vertex2"),
            x: 5,
            y: 7,
            core,
        });

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("r[2].p2.vertex2"),
            x: 9,
            y: -3,
            core,
        });

        await core.saveImmediately();

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("r[1].p2.vertex2")]
                .stateValues.coords.tree,
        ).eqls(["vector", 5, -3]);
        expect(
            stateVariables[await resolvePathToNodeIdx("r[2].p2.vertex2")]
                .stateValues.coords.tree,
        ).eqls(["vector", 9, -3]);

        const endingState = scoreState.state;

        // reload with saved state
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            initialState: endingState,
        }));

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("r[1].p2.vertex2")]
                .stateValues.coords.tree,
        ).eqls(["vector", 5, -3]);
        expect(
            stateVariables[await resolvePathToNodeIdx("r[2].p2.vertex2")]
                .stateValues.coords.tree,
        ).eqls(["vector", 9, -3]);
    });

    describe("references in module attributes resolve where the module is written", () => {
        const moduleDefinition = `
<setup>
    <module name="g">
        <moduleAttributes>
            <number name="xmin">-10</number>
            <number name="xmax">10</number>
        </moduleAttributes>
        <math name="w">100</math>
        <number name="i">1</number>
        <p name="p">$xmin, $xmax</p>
    </module>
</setup>
`;

        async function expectModuleText({
            core,
            resolvePathToNodeIdx,
            path,
            text,
        }: {
            core: any;
            resolvePathToNodeIdx: (path: string) => Promise<number>;
            path: string;
            text: string;
        }) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx(path)].stateValues
                    .text,
            ).eq(text);
        }

        it("attribute value named the same as the attribute", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
${moduleDefinition}
<problem name="prob">
    <setup>
        <math name="xmax">4</math>
        <math name="xmin" simplify>-$xmax</math>
    </setup>
    <mathInput name="mi" bindValueTo="$xmax" />
    <module copy="$g" xmin="$xmin" xmax="$xmax" name="m2" />
</problem>
`,
            });

            expect(getDiagnosticsByType(core).errors).eqls([]);
            await expectModuleText({
                core,
                resolvePathToNodeIdx,
                path: "prob.m2.p",
                text: "-4, 4",
            });

            await updateMathInputValue({
                latex: "7",
                componentIdx: await resolvePathToNodeIdx("prob.mi"),
                core,
            });
            await expectModuleText({
                core,
                resolvePathToNodeIdx,
                path: "prob.m2.p",
                text: "-7, 7",
            });
        });

        it("attribute value named the same as another of the module's components", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
${moduleDefinition}
<problem name="prob">
    <setup>
        <number name="xmax">3</number>
        <number name="w">-5</number>
    </setup>
    <module copy="$g" xmin="$w" xmax="$xmax" name="m2" />
    <module copy="$g" xmin="-$xmax" xmax="$w+20" name="m3" />
</problem>
`,
            });

            expect(getDiagnosticsByType(core).errors).eqls([]);
            await expectModuleText({
                core,
                resolvePathToNodeIdx,
                path: "prob.m2.p",
                text: "-5, 3",
            });
            await expectModuleText({
                core,
                resolvePathToNodeIdx,
                path: "prob.m3.p",
                text: "-3, 15",
            });
        });

        it("reference with an index named the same as the module's components", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
${moduleDefinition}
<problem name="prob">
    <setup>
        <numberList name="xmin">7 8 9</numberList>
        <number name="i">3</number>
    </setup>
    <module copy="$g" xmin="$xmin[$i]" name="m2" />
</problem>
`,
            });

            expect(getDiagnosticsByType(core).errors).eqls([]);
            await expectModuleText({
                core,
                resolvePathToNodeIdx,
                path: "prob.m2.p",
                text: "9, 10",
            });
        });

        it("attribute value named the same as the attribute, inside a repeat", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
${moduleDefinition}
<section name="sec">
    <repeatForSequence from="1" to="2" valueName="xmin" name="r">
        <module copy="$g" xmin="$xmin" name="m2" />
    </repeatForSequence>
</section>
`,
            });

            expect(getDiagnosticsByType(core).errors).eqls([]);
            await expectModuleText({
                core,
                resolvePathToNodeIdx,
                path: "sec.r[1].m2.p",
                text: "1, 10",
            });
            await expectModuleText({
                core,
                resolvePathToNodeIdx,
                path: "sec.r[2].m2.p",
                text: "2, 10",
            });
        });

        it("attribute value named the same as the attribute, in a module inside a module", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
${moduleDefinition}
<setup>
    <module name="n">
        <moduleAttributes>
            <number name="xmin">-1</number>
        </moduleAttributes>
        <module copy="$g" xmin="$xmin" name="inner" />
    </module>
</setup>
<section name="sec">
    <module copy="$n" name="n1" />
    <module copy="$n" xmin="-2" name="n2" />
</section>
`,
            });

            expect(getDiagnosticsByType(core).errors).eqls([]);
            await expectModuleText({
                core,
                resolvePathToNodeIdx,
                path: "sec.n1.inner.p",
                text: "-1, 10",
            });
            await expectModuleText({
                core,
                resolvePathToNodeIdx,
                path: "sec.n2.inner.p",
                text: "-2, 10",
            });
        });

        it("function evaluated in an attribute value named the same as the module's function", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<setup>
    <module name="g">
        <moduleAttributes>
            <number name="xmin">-10</number>
        </moduleAttributes>
        <function name="f">x+1000</function>
        <p name="p">$xmin</p>
    </module>
</setup>
<problem name="prob">
    <function name="f">x^2</function>
    <module copy="$g" xmin="$$f(3)" name="m2" />
</problem>
`,
            });

            expect(getDiagnosticsByType(core).errors).eqls([]);
            await expectModuleText({
                core,
                resolvePathToNodeIdx,
                path: "prob.m2.p",
                text: "9",
            });
        });

        it(
            "copy of a module copy resolves both sets of attributes where they are written",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
${moduleDefinition}
<problem name="prob">
    <setup>
        <number name="xmin">-3</number>
        <number name="xmax">5</number>
    </setup>
    <module copy="$g" xmin="$xmin" name="m2" />
    <module copy="$m2" xmax="$xmax" name="m3" />
    <module copy="$m2" xmin="$xmax" name="m4" />
</problem>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                await expectModuleText({
                    core,
                    resolvePathToNodeIdx,
                    path: "prob.m2.p",
                    text: "-3, 10",
                });
                await expectModuleText({
                    core,
                    resolvePathToNodeIdx,
                    path: "prob.m3.p",
                    text: "-3, 5",
                });
                await expectModuleText({
                    core,
                    resolvePathToNodeIdx,
                    path: "prob.m4.p",
                    text: "5, 10",
                });
            },
        );

        it(
            "attribute written on the module's own definition refers to the module's own attribute",
            { tags: principle("NAMES-1.5") },
            async () => {
                // As `<p hide="$h"><boolean name="h"/></p>` names its own `h`, `xmin="$xmin"`
                // names the module's own `xmin`, which would then depend on itself.
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<problem name="prob">
    <setup>
        <number name="xmin">-3</number>
    </setup>
    <module name="g" xmin="$xmin">
        <moduleAttributes>
            <number name="xmin">-10</number>
        </moduleAttributes>
        <p name="p">$xmin</p>
    </module>
    <p name="after">rendered</p>
</problem>
`,
                });

                const diagnosticsByType = getDiagnosticsByType(core);
                expect(diagnosticsByType.errors.map((e: any) => e.code)).eqls([
                    "doenet-e0055",
                ]);
                expect(diagnosticsByType.errors[0].message).toContain(
                    "The `xmin` attribute of this `<module>` refers to the module's own `xmin`",
                );
                expect(diagnosticsByType.warnings).eqls([]);

                // The module attribute keeps its own value, and the rest of the document renders.
                await expectModuleText({
                    core,
                    resolvePathToNodeIdx,
                    path: "prob.g.p",
                    text: "-10",
                });
                await expectModuleText({
                    core,
                    resolvePathToNodeIdx,
                    path: "prob.after",
                    text: "rendered",
                });
            },
        );

        it(
            "attribute written on the module's own definition sees what is written inside the module",
            { tags: principle("NAMES-1.5") },
            async () => {
                // `$a` finds the `a` written inside the module ahead of the one beside it,
                // as for an attribute on any other component.
                // With no `xmin` outside the module, `xmin="$xmin"` still names the module's own `xmin`.
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<problem name="prob">
    <number name="a">1</number>
    <module name="g" xmin="$a">
        <moduleAttributes>
            <number name="xmin">-10</number>
        </moduleAttributes>
        <number name="a">5</number>
        <p name="p">$xmin</p>
    </module>
    <module name="h" xmin="$xmin">
        <moduleAttributes>
            <number name="xmin">-10</number>
        </moduleAttributes>
        <p name="p">$xmin</p>
    </module>
</problem>
`,
                });

                const diagnosticsByType = getDiagnosticsByType(core);
                expect(diagnosticsByType.errors.map((e: any) => e.code)).eqls([
                    "doenet-e0055",
                ]);
                expect(diagnosticsByType.warnings).eqls([]);
                await expectModuleText({
                    core,
                    resolvePathToNodeIdx,
                    path: "prob.g.p",
                    text: "5",
                });
                await expectModuleText({
                    core,
                    resolvePathToNodeIdx,
                    path: "prob.h.p",
                    text: "-10",
                });
            },
        );

        it(
            "copy of a module attribute keeps resolving where the module is written",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
${moduleDefinition}
<problem name="prob">
    <setup>
        <number name="xmin">-6</number>
    </setup>
    <module copy="$g" xmin="$xmin" name="m2" />
</problem>
<section name="sec">
    <setup>
        <number name="xmin">99</number>
    </setup>
    <number extend="$prob.m2.xmin" name="copied" />
</section>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("sec.copied")]
                        .stateValues.value,
                ).eq(-6);
            },
        );

        // An outer composite or list is found the same way as an outer
        // `<number>`, and the copied module attribute of the same name is not
        // (#2403).
        for (const [kind, outer] of [
            ["number", `<number name="xmin">-3</number>`],
            ["group", `<group name="xmin"><number>-3</number></group>`],
            ["sequence", `<sequence name="xmin" from="-3" to="-3" />`],
            ["mathList", `<mathList name="xmin">-3</mathList>`],
        ]) {
            it(`attribute value named the same as the attribute, naming an outer ${kind}`, async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
${moduleDefinition}
<problem name="prob">
    <setup>
        ${outer}
    </setup>
    <module copy="$g" xmin="$xmin" name="m2" />
</problem>
`,
                });

                const diagnostics = getDiagnosticsByType(core);
                expect(diagnostics.errors).eqls([]);
                expect(
                    withoutTypedListTagDeprecations(diagnostics.warnings),
                ).eqls([]);
                await expectModuleText({
                    core,
                    resolvePathToNodeIdx,
                    path: "prob.m2.p",
                    text: "-3, 10",
                });
            });
        }

        // The module's definition is written beside the copy, so its own
        // `xmin` is written in the same scope as the outer `xmin`, as a
        // `<group>`'s child would be. A bare `$xmin` there names both, in an
        // attribute on the copy as anywhere else in that scope. The copied
        // `xmin` takes no part: it is not written there (#2403).
        it(
            "attribute value is ambiguous when the module's definition is written beside the outer component, as anywhere in that scope, an error (DIAGNOSTICS-2.1)",
            { tags: [...principle("DIAGNOSTICS-2.1", "NAMES-1.5"), "changed"] },
            async () => {
                for (const outer of [
                    `<number name="xmin">-3</number>`,
                    `<group name="xmin"><number>-3</number></group>`,
                    `<sequence name="xmin" from="-3" to="-3" />`,
                    `<mathList name="xmin">-3</mathList>`,
                ]) {
                    const doenetML = `
<setup>${outer}</setup>
<module name="g">
    <moduleAttributes><number name="xmin">-10</number></moduleAttributes>
    <p name="p">$xmin</p>
</module>
<module copy="$g" name="m" xmin="$xmin"/>
<p name="beside">$xmin</p>
`;
                    const { core } = await createTestCore({ doenetML });

                    // ambiguous whatever the document does: the error at load
                    // (DIAGNOSTICS-2.7), a warning before
                    const { errors, warnings } = getDiagnosticsByType(core);
                    expect(
                        withoutTypedListTagDeprecations(warnings),
                        outer,
                    ).eqls([]);
                    expect(
                        errors.map((w) => [
                            w.code,
                            doenetML.substring(
                                w.position!.start.offset!,
                                w.position!.end.offset!,
                            ),
                            doenetML
                                .substring(0, w.position!.start.offset!)
                                .split("\n").length,
                        ]),
                        outer,
                    ).eqls([
                        ["doenet-e0105", "$xmin", 7],
                        ["doenet-e0105", "$xmin", 8],
                    ]);
                }
            },
        );
    });

    describe("point in a repeat over a module-attribute list of random values", async () => {
        afterEach(() => setRepeatListsEnabled(true));

        // A point in a repeat whose x is the module attribute's entry at
        // the repeat index, `$values[$i]`, with the module copied with
        // `values="$v"` for a random selection or sample `v`.
        function dotPlotDoenetML(source: string) {
            return `
<setup>
  <module name="m">
    <moduleAttributes><numberList name="values"/></moduleAttributes>
    <count name="n">$values</count>
    <graph name="g">
      <repeatForSequence from="1" to="$n" indexName="i" name="Ps">
        <point name="P">($values[$i], 0)</point>
      </repeatForSequence>
    </graph>
  </module>
</setup>
${source}
<module copy="$m" name="mc" values="$v"/>
`;
        }

        // The points the graph draws, whether the repeat is a list of points
        // or a composite of one point per iteration.
        async function pointsDrawn(core: any, graphIdx: number) {
            const rendererState =
                core.core.rendererInstructionBuilder.rendererState;
            const points: { componentIdx: number; x: number }[] = [];
            function visit(instructions: any[]) {
                for (const child of instructions) {
                    if (typeof child !== "object" || !child) {
                        continue;
                    }
                    const state = rendererState[child.componentIdx];
                    if (child.componentType === "point") {
                        points.push({
                            componentIdx: child.componentIdx,
                            x: state.stateValues.numericalXs[0],
                        });
                    } else if (state?.childrenInstructions) {
                        visit(state.childrenInstructions);
                    }
                }
            }
            visit(rendererState[graphIdx].childrenInstructions);
            return points;
        }

        async function checkDrags({
            doenetML,
            draggable,
        }: {
            doenetML: string;
            draggable: boolean;
        }) {
            // with the repeat a list of points, and left a composite
            for (const asList of [true, false]) {
                setRepeatListsEnabled(asList);
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                setRepeatListsEnabled(true);

                expect(
                    core.core!._components[await resolvePathToNodeIdx("mc.Ps")]
                        .componentType === "_repeatPointList",
                ).toBe(asList);

                const graphIdx = await resolvePathToNodeIdx("mc.g");
                const vIdx = await resolvePathToNodeIdx("v");

                async function getValues() {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const xs = (await pointsDrawn(core, graphIdx)).map(
                        (p) => p.x,
                    );
                    return {
                        x1: xs[0],
                        x2: xs[1],
                        v: stateVariables[vIdx].stateValues.numbers,
                    };
                }

                async function drag(index: number, x: number) {
                    const points = await pointsDrawn(core, graphIdx);
                    await movePoint({
                        componentIdx: points[index].componentIdx,
                        x,
                        y: 0,
                        core,
                    });
                }

                const before = await getValues();
                expect(before.v).toHaveLength(2);
                expect(before.x1).eq(before.v[0]);
                expect(before.x2).eq(before.v[1]);

                await drag(0, 20);
                let values = await getValues();
                if (draggable) {
                    expect(values).toEqual({
                        x1: 20,
                        x2: before.x2,
                        v: [20, before.x2],
                    });
                } else {
                    expect(values).toEqual(before);
                }

                await drag(1, -3);
                values = await getValues();
                if (draggable) {
                    expect(values).toEqual({ x1: 20, x2: -3, v: [20, -3] });
                } else {
                    expect(values).toEqual(before);
                }
            }
        }

        it("selection not fixed", { tags: ["internal"] }, async () => {
            await checkDrags({
                doenetML: dotPlotDoenetML(
                    `<selectRandomNumbers name="v" numToSelect="2" fixed="false"/>`,
                ),
                draggable: true,
            });
        });

        it("sample not fixed", { tags: ["internal"] }, async () => {
            await checkDrags({
                doenetML: dotPlotDoenetML(
                    `<sampleRandomNumbers name="v" numSamples="2" fixed="false"/>`,
                ),
                draggable: true,
            });
        });

        it("selection fixed by default", { tags: ["internal"] }, async () => {
            await checkDrags({
                doenetML: dotPlotDoenetML(
                    `<selectRandomNumbers name="v" numToSelect="2"/>`,
                ),
                draggable: false,
            });
        });
    });
});
