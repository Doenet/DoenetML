import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import { cleanLatex } from "../utils/math";
import {
    moveCircle,
    moveLine,
    movePoint,
    moveVector,
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputImmediateValue,
    updateMathInputValue,
    updateMathInputValueToImmediateValue,
    updateSelectedIndices,
    updateTextInputValue,
    updateValue,
} from "../utils/actions";
import me from "math-expressions";
import { PublicDoenetMLCore } from "../../CoreWorker";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import { typeAsPresented } from "../utils/list-entries";
import { childOfInstance } from "../utils/instance-children";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

function isUndefinedOrInactive(comp) {
    expect(
        comp === undefined || comp.stateValues.isInactiveCompositeReplacement,
    ).eq(true);
}

describe("Extend and references tests @group2", async () => {
    it("extend copies properties", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="math1" displayBlanks="false">x</math>
    <math name="math2" displayBlanks="true">x</math>
    <math name="a" extend="$math1"/>
    <math name="b" extend="$a"/>
    <math name="c" extend="$math2"/>
    <math name="d" extend="$c"/>
    <point name="point1"><label>A</label>(1,2)</point>
    <point name="e" extend="$point1"/>
    <point name="f" extend="$e"/>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("math1")].stateValues
                .displayBlanks,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .displayBlanks,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues
                .displayBlanks,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("math2")].stateValues
                .displayBlanks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("c")].stateValues
                .displayBlanks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("d")].stateValues
                .displayBlanks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("point1")].stateValues
                .label,
        ).eq("A");
        expect(
            stateVariables[await resolvePathToNodeIdx("e")].stateValues.label,
        ).eq("A");
        expect(
            stateVariables[await resolvePathToNodeIdx("f")].stateValues.label,
        ).eq("A");
    });

    it(
        "extend overwrites properties",
        { tags: principle("REFERENCES-1.5") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <math name="math1" displayBlanks="false">x</math>
    <math name="r1" extend="$math1"/>
    <math name="r2" displayBlanks="true" extend="$math1"/>
    <math name="r3" displayBlanks="true" extend="$r1"/>
    <math name="r4" extend="$r2"/>
    <math name="r5" extend="$r3"/>
    <math name="r6" extend="$r2" displayBlanks="false" />
    <math name="r7" extend="$r3" displayBlanks="false" />

    <point labelIsName name="A">(1,2)</point>
    <point name="A2"><label>A</label>(1,2)</point>
    <point name="A3" extend="$A"/>
    <point name="A4" extend="$A2"/>
    <point labelIsName name="B" extend="$A"/>
    <point name="B2" extend="$A"/>
    <point name="B3" extend="$A"><label>B</label></point>
    <point labelIsName name="B4" extend="$A2"/>
    <point name="B5" extend="$A2"/>
    <point name="B6" extend="$A2"><label>B</label></point>
    <point labelIsName name="C" extend="$B"/>
    <point name="C2" extend="$B"/>
    <point name="C3" extend="$B"><label>C</label></point>
    <point labelIsName name="C4" extend="$B2"/>
    <point name="C5" extend="$B2"/>
    <point name="C6" extend="$B2"><label>C</label></point>
    <point labelIsName name="C7" extend="$B3"/>
    <point name="C8" extend="$B3"/>
    <point name="C9" extend="$B3"><label>C</label></point>
    <point labelIsName name="C10" extend="$B4"/>
    <point name="C11" extend="$B4"/>
    <point name="C12" extend="$B4"><label>C</label></point>
    <point labelIsName name="C13" extend="$B5"/>
    <point name="C14" extend="$B5"/>
    <point name="C15" extend="$B5"><label>C</label></point>
    <point labelIsName name="C16" extend="$B6"/>
    <point name="C17" extend="$B6"/>
    <point name="C18" extend="$B6"><label>C</label></point>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("math1")].stateValues
                    .displayBlanks,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("r1")].stateValues
                    .displayBlanks,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("r2")].stateValues
                    .displayBlanks,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("r3")].stateValues
                    .displayBlanks,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("r4")].stateValues
                    .displayBlanks,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("r5")].stateValues
                    .displayBlanks,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("r6")].stateValues
                    .displayBlanks,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("r7")].stateValues
                    .displayBlanks,
            ).eq(false);

            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .label,
            ).eq("A");
            expect(
                stateVariables[await resolvePathToNodeIdx("A2")].stateValues
                    .label,
            ).eq("A");
            expect(
                stateVariables[await resolvePathToNodeIdx("A3")].stateValues
                    .label,
            ).eq("A");
            expect(
                stateVariables[await resolvePathToNodeIdx("A4")].stateValues
                    .label,
            ).eq("A");
            expect(
                stateVariables[await resolvePathToNodeIdx("B")].stateValues
                    .label,
            ).eq("B");
            expect(
                stateVariables[await resolvePathToNodeIdx("B2")].stateValues
                    .label,
            ).eq("A");
            expect(
                stateVariables[await resolvePathToNodeIdx("B3")].stateValues
                    .label,
            ).eq("B");
            expect(
                stateVariables[await resolvePathToNodeIdx("B4")].stateValues
                    .label,
            ).eq("B4");
            expect(
                stateVariables[await resolvePathToNodeIdx("B5")].stateValues
                    .label,
            ).eq("A");
            expect(
                stateVariables[await resolvePathToNodeIdx("B6")].stateValues
                    .label,
            ).eq("B");
            expect(
                stateVariables[await resolvePathToNodeIdx("C")].stateValues
                    .label,
            ).eq("C");
            expect(
                stateVariables[await resolvePathToNodeIdx("C2")].stateValues
                    .label,
            ).eq("B");
            expect(
                stateVariables[await resolvePathToNodeIdx("C3")].stateValues
                    .label,
            ).eq("C");
            expect(
                stateVariables[await resolvePathToNodeIdx("C4")].stateValues
                    .label,
            ).eq("C4");
            expect(
                stateVariables[await resolvePathToNodeIdx("C5")].stateValues
                    .label,
            ).eq("A");
            expect(
                stateVariables[await resolvePathToNodeIdx("C6")].stateValues
                    .label,
            ).eq("C");
            expect(
                stateVariables[await resolvePathToNodeIdx("C7")].stateValues
                    .label,
            ).eq("C7");
            expect(
                stateVariables[await resolvePathToNodeIdx("C8")].stateValues
                    .label,
            ).eq("B");
            expect(
                stateVariables[await resolvePathToNodeIdx("C9")].stateValues
                    .label,
            ).eq("C");
            expect(
                stateVariables[await resolvePathToNodeIdx("C10")].stateValues
                    .label,
            ).eq("C10");
            expect(
                stateVariables[await resolvePathToNodeIdx("C11")].stateValues
                    .label,
            ).eq("B4");
            expect(
                stateVariables[await resolvePathToNodeIdx("C12")].stateValues
                    .label,
            ).eq("C");
            expect(
                stateVariables[await resolvePathToNodeIdx("C13")].stateValues
                    .label,
            ).eq("C13");
            expect(
                stateVariables[await resolvePathToNodeIdx("C14")].stateValues
                    .label,
            ).eq("A");
            expect(
                stateVariables[await resolvePathToNodeIdx("C15")].stateValues
                    .label,
            ).eq("C");
            expect(
                stateVariables[await resolvePathToNodeIdx("C16")].stateValues
                    .label,
            ).eq("C16");
            expect(
                stateVariables[await resolvePathToNodeIdx("C17")].stateValues
                    .label,
            ).eq("B");
            expect(
                stateVariables[await resolvePathToNodeIdx("C18")].stateValues
                    .label,
            ).eq("C");
        },
    );

    it("extend overwrites properties, decode XML entities", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="math1" displayBlanks="3 &gt; 4">x</math>
    <math name="r1" extend="$math1"/>
    <math name="r2" displayBlanks="3&lt;4" extend="$math1"/>
    <math name="r3" displayBlanks="3&lt;4" extend="$r1"/>
    <math name="r4" extend="$r2"/>
    <math name="r5" extend="$r3"/>
    <math name="r6" extend="$r2" displayBlanks="3&gt;4" />
    <math name="r7" extend="$r3" displayBlanks="3&gt;4" />

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("math1")].stateValues
                .displayBlanks,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("r1")].stateValues
                .displayBlanks,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("r2")].stateValues
                .displayBlanks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("r3")].stateValues
                .displayBlanks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("r4")].stateValues
                .displayBlanks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("r5")].stateValues
                .displayBlanks,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("r6")].stateValues
                .displayBlanks,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("r7")].stateValues
                .displayBlanks,
        ).eq(false);
    });

    async function check_copy_props(
        core,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("x")].stateValues.hidden,
        ).eq(true);
        // hide attribute is not copied (default behavior)
        expect(
            stateVariables[await resolvePathToNodeIdx("mr")].stateValues.hidden,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("mr")].stateValues.value,
        ).eq(false);

        // hide attribute is not copied (default behavior)
        expect(
            stateVariables[await resolvePathToNodeIdx("frmt")].stateValues
                .hidden,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("frmt")].stateValues
                .value,
        ).eq("text");

        expect(
            stateVariables[await resolvePathToNodeIdx("frmt2")].stateValues
                .hidden,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("frmt2")].stateValues
                .value,
        ).eq("text");

        // all attributes copied when don't use prop
        expect(
            stateVariables[await resolvePathToNodeIdx("frmt3")].stateValues
                .value,
        ).eq("text");
        expect(
            stateVariables[await resolvePathToNodeIdx("frmt3")].stateValues
                .hidden,
        ).eq(true);

        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.label,
        ).eq("A");
        expect(
            stateVariables[await resolvePathToNodeIdx("cA")].stateValues.value
                .tree,
        ).eqls(["vector", 1, 2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("l")].stateValues.value,
        ).eq("\\left( 1, 2 \\right)");
        expect(
            stateVariables[await resolvePathToNodeIdx("A2")].stateValues.label,
        ).eq("A");
        expect(
            stateVariables[await resolvePathToNodeIdx("cA2")].stateValues.value
                .tree,
        ).eqls(["vector", 1, 2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("l2")].stateValues.value,
        ).eq("\\left( 1, 2 \\right)");
    }

    it(
        "extend props, dot notation",
        { tags: principle("PROPERTIES-1.1", "PROPERTIES-2.1") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <math name="x" displayBlanks="false" hide>x</math>
    <boolean name="mr" extend="$x.displayBlanks"/>

    <text name="frmt" extend="$x.format"/>
    <text name="frmt2" extend="$x.format" hide />
    <text name="frmt3" hide extend="$frmt"/>

    <point name="A" labelIsName>(1,2)</point>
    <coords name="cA" extend="$A.coords"/>
    <text name="l" extend="$cA.latex"/>
    <point name="A2" extend="$A"/>
    <coords name="cA2" extend="$A2.coords"/>
    <text name="l2" extend="$cA2.latex"/>
    `,
            });

            await check_copy_props(core, resolvePathToNodeIdx);
        },
    );

    async function test_copy_prop_updatable(
        core,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        async function check_items(x, y) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .xs[1].tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .xs[1].tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .xs[0].tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .xs[1].tree,
            ).eq(x);
        }

        let x = 1,
            y = 2;

        // initial position
        await check_items(x, y);

        // move point 1
        x = -3;
        y = 5;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("p1"),
            x,
            y,
            core,
        });
        await check_items(x, y);

        // move point 2
        x = 6;
        y = -9;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("p2"),
            x,
            y,
            core,
        });
        await check_items(x, y);

        // move point 3
        x = -7;
        y = -2;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("p3"),
            x: y,
            y: x,
            core,
        });
        await check_items(x, y);
    }

    it(
        "extend props of extend still updatable, dot notation",
        { tags: principle("REFERENCES-1.4") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
    <point name="p1">(1,2)</point>
    </graph>
    
    <graph>
      <point name="p2" extend="$p1"/>
      <point name="p3">
        (<math extend="$p2.y"/>,
        <math extend="$p2.x1"/>)
      </point>
    </graph>
    <point extend="$p1" name="p1a" />
    <point extend="$p2" name="p2a" />
    <point extend="$p3" name="p3a" />
    `,
            });

            await test_copy_prop_updatable(core, resolvePathToNodeIdx);
        },
    );

    async function test_copy_prop_shadows_source(
        core,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        // initial positions
        let displacement = [-4, 2];
        let v_tail = [1, 1];
        let d_tail = [0, 0];
        let v_head = displacement.map((x, i) => x + v_tail[i]);
        let d_head = displacement.map((x, i) => x + d_tail[i]);

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(v_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(v_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(d_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(d_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(d_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(d_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);

        // move vector 1
        displacement = [3, 1];
        v_tail = [-1, 4];
        d_tail = [0, 0];
        v_head = displacement.map((x, i) => x + v_tail[i]);
        d_head = displacement.map((x, i) => x + d_tail[i]);

        await moveVector({
            componentIdx: await resolvePathToNodeIdx("vector1"),
            tailcoords: v_tail,
            headcoords: v_head,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(v_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(v_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(d_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(d_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(d_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(d_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);

        // move vector 2
        displacement = [5, -2];
        v_tail = [-1, 4];
        d_tail = [3, -7];
        v_head = displacement.map((x, i) => x + v_tail[i]);
        d_head = displacement.map((x, i) => x + d_tail[i]);

        await moveVector({
            componentIdx: await resolvePathToNodeIdx("d1"),
            tailcoords: d_tail,
            headcoords: d_head,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(v_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(v_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(d_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(d_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(d_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(d_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);

        // move vector 3
        displacement = [-3, 6];
        v_tail = [-1, 4];
        d_tail = [4, -2];
        v_head = displacement.map((x, i) => x + v_tail[i]);
        d_head = displacement.map((x, i) => x + d_tail[i]);

        await moveVector({
            componentIdx: await resolvePathToNodeIdx("d2"),
            tailcoords: d_tail,
            headcoords: d_head,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(v_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(v_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(d_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(d_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(d_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(d_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);

        // move vector 1
        displacement = [5, 0];
        v_tail = [-8, 6];
        d_tail = [4, -2];
        v_head = displacement.map((x, i) => x + v_tail[i]);
        d_head = displacement.map((x, i) => x + d_tail[i]);

        await moveVector({
            componentIdx: await resolvePathToNodeIdx("vector1"),
            tailcoords: v_tail,
            headcoords: v_head,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(v_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(v_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("vector1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(d_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(d_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.tail.map((x) => x.tree),
        ).eqls(d_tail);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.head.map((x) => x.tree),
        ).eqls(d_head);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("d2")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls(displacement);
    }

    it("extend of prop extend shadows source, dot notation", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
    <vector name="vector1" displacement="(-4,2)" tail="(1,1)" />
    </graph>
  
    <graph>
      <vector name="d1" extend="$vector1.displacement"/>
    </graph>
  
    <graph>
      <vector extend="$d1" name="d2" />
    </graph>

    <vector extend="$vector1" name="v1a" />
    `,
        });

        await test_copy_prop_shadows_source(core, resolvePathToNodeIdx);
    });

    async function test_property_children_replacement_changes(
        core,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        async function check_items(list: string) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("p1")
                ].stateValues.text.trim(),
            ).eq(list);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("p2")
                ].stateValues.text.trim(),
            ).eq(list);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("p3")
                ].stateValues.text.trim(),
            ).eq(list);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("p4")
                ].stateValues.text.trim(),
            ).eq(list);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("p5")
                ].stateValues.text.trim(),
            ).eq(list);
        }

        await check_items("");

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await check_items("a, b");

        await updateMathInputValue({
            latex: "5",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await check_items("a, b, c, d, e");

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await check_items("a");

        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await check_items("a, b, c, d, e, f");
    }

    it("property children account for replacement changes", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="mi" />

    <p name="p1">
      <asList name="al1">
        <sequence type="letters" from="a" length="$mi" />
      </asList>
    </p>
    
    <p name="p2"><asList name="al2" extend="$al1"/></p>

    <p name="p3" extend="$p1"/>

    <p name="p4" ><asList extend="$al2"/></p>

    <p extend="$p3" name="p5"/>

    `,
        });

        await test_property_children_replacement_changes(
            core,
            resolvePathToNodeIdx,
        );
    });

    // TODO: do we care about how these behave differently now?
    it.skip("copy macros", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>a=<mathInput name="a" prefill="5" /></p>
    <p>b=<mathInput name="b" prefill="2" /></p>
    <p>c=<mathInput name="c" prefill="3" /></p>

    <p><m name="orig">ax^2+bx+c = <math name="s">$a x^2 + $b x + $c</math></m></p>
    <p><m name="single">ax^2+bx+c = $s</m></p>
    <p><m name="double">ax^2+bx+c = $$s</m></p>
    <p><m name="triple">ax^2+bx+c = $$$s</m></p>
    <p><m extend="$orig" name="singlem" /></p>
    <p name="doublem">$$orig</p>
    <p name="triplem">$$$orig</p>

    `,
        });

        async function check_items(a, b, c) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let polyLatex = `${a}x^{2}+${b}x+${c}`;

            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("orig")]
                        .stateValues.latex,
                ),
            ).eq(`ax^2+bx+c=${polyLatex}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("single")]
                        .stateValues.latex,
                ),
            ).eq(`ax^2+bx+c=${polyLatex}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("double")]
                        .stateValues.latex,
                ),
            ).eq(`ax^2+bx+c=$$s`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("triple")]
                        .stateValues.latex,
                ),
            ).eq(`ax^2+bx+c=$$$s`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("singlem")]
                        .stateValues.latex,
                ),
            ).eq(`ax^2+bx+c=${polyLatex}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("doublem")]
                    .stateValues.text,
            ).eq(`$$orig`);
            expect(
                stateVariables[await resolvePathToNodeIdx("triplem")]
                    .stateValues.text,
            ).eq(`$$$orig`);
        }

        await check_items(5, 2, 3);

        // Enter new numbers
        await updateMathInputValue({
            latex: "9",
            componentIdx: await resolvePathToNodeIdx("a"),
            core,
        });
        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        await updateMathInputValue({
            latex: "7",
            componentIdx: await resolvePathToNodeIdx("c"),
            core,
        });
        await check_items(9, 6, 7);
    });

    // TODO: do we care about how these behave differently now?
    it.skip("macros after failed double macro", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <text name="t">hi</text>
    <text name="u">bye</text>
    <p name="p1">$t, $$t, $ $u,
    $t, $$u, $u</p>
    <p name="p2">$u, $$t(, $t,
    $u, $$u, $t</p>
    <p name="p3">$t, $$$t, $5, $u, $$5, $t, $$$5, $u</p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("hi, $$t, $ bye,\n    hi, $$u, bye");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("bye, $$t(, hi,\n    bye, $$u, hi");
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq("hi, $$$t, $5, bye, $$5, hi, $$$5, bye");
    });

    async function test_copy_not_ignore_hide(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("Hidden text: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("Hidden by default: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq("Hidden by default 2: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("p4")].stateValues.text,
        ).eq("Force to reveal: secret");
    }

    it("copy does not ignore hide by default, with copySource", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p1">Hidden text: <text name="hidden" hide>secret</text></p>
    <p name="p2">Hidden by default: <text extend="$hidden" /></p>
    <p name="p3">Hidden by default 2: $hidden</p>
    <p name="p4">Force to reveal: <text extend="$hidden" hide="false" /></p>

    `,
        });

        await test_copy_not_ignore_hide(core, resolvePathToNodeIdx);
    });

    async function test_copy_hidden_children(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theP")].stateValues.text,
        ).eq("Hidden text: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("pHidden")].stateValues
                .text,
        ).eq("Hidden: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("pHiddenA")].stateValues
                .text,
        ).eq("Hidden A: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("pReveal")].stateValues
                .text,
        ).eq("Revealed: secret");
        expect(
            stateVariables[await resolvePathToNodeIdx("theP2")].stateValues
                .text,
        ).eq("Hidden text: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("pHidden2")].stateValues
                .text,
        ).eq("Hidden 2: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("pHidden2A")].stateValues
                .text,
            // A bare value reference does not find the name `hidden` among
            // the children an extended `<p>` copies (the tag form above
            // does), so it names nothing, which is a blank (VALUES-1.2). It was
            // hidden only because a reference with nothing to read was.
        ).eq("Hidden 2A: ＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("pReveal2")].stateValues
                .text,
        ).eq("Revealed 2: secret");
        expect(
            stateVariables[await resolvePathToNodeIdx("theP4")].stateValues
                .text,
        ).eq("Hidden text: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("pHidden4")].stateValues
                .text,
        ).eq("Hidden 4: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("pHidden4A")].stateValues
                .text,
            // A bare value reference does not find the name `hidden` among
            // the children an extended `<p>` copies (the tag form above
            // does), so it names nothing, which is a blank (VALUES-1.2). It was
            // hidden only because a reference with nothing to read was.
        ).eq("Hidden 4A: ＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("pReveal4")].stateValues
                .text,
        ).eq("Revealed 4: secret");
    }

    it("extend keeps hidden children hidden", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="theP">Hidden text: <text name="hidden" hide>secret</text></p>
    <p name="pHidden">Hidden: <text extend="$theP.hidden" /></p>
    <p name="pHiddenA">Hidden A: $theP.hidden</p>
    <p name="pReveal">Revealed: <text extend="$theP.hidden" hide="false" /></p>
    <p extend="$theP" name="theP2" />
    <p name="pHidden2">Hidden 2: <text extend="$theP2.hidden" /></p>
    <p name="pHidden2A">Hidden 2A: $theP2.hidden</p>
    <p name="pReveal2">Revealed 2: <text extend="$theP2.hidden" hide="false" /></p>
    <p extend="$theP" name="theP4" hide="false" />
    <p name="pHidden4">Hidden 4: <text extend="$theP4.hidden" /></p>
    <p name="pHidden4A">Hidden 4A: $theP4.hidden</p>
    <p name="pReveal4">Revealed 4: <text extend="$theP4.hidden" hide="false" /></p>

    `,
        });

        await test_copy_hidden_children(core, resolvePathToNodeIdx);
    });

    async function test_copy_hides_dynamically(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("c1")].stateValues.text,
        ).eq("copy 1: hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("c2")].stateValues.text,
        ).eq("copy 2: ");

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("h1"),
            core,
        });
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("h2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("c1")].stateValues.text,
        ).eq("copy 1: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("c2")].stateValues.text,
        ).eq("copy 2: hello");

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("h1"),
            core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("h2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("c1")].stateValues.text,
        ).eq("copy 1: hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("c2")].stateValues.text,
        ).eq("copy 2: ");
    }

    it("extends hide dynamically", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <text name="source">hello</text>

    <booleanInput name='h1' prefill="false">
      <label>Hide first copy</label>
    </booleanInput>
    <booleanInput name='h2' prefill="true">
      <label>Hide second copy</label>
    </booleanInput>

    <p name="c1">copy 1: <text hide="$h1" extend="$source" /></p>
    <p name="c2">copy 2: <text hide="$h2" extend="$source" /></p>
    `,
        });

        await test_copy_hides_dynamically(core, resolvePathToNodeIdx);
    });

    async function test_copy_change_away_copy(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("forVerb")].stateValues
                .text,
        ).eq("jump");
        expect(
            stateVariables[await resolvePathToNodeIdx("verb2")].stateValues
                .text,
        ).eq("jump");

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("forVerb")].stateValues
                .text,
        ).eq("skip");
        expect(
            stateVariables[await resolvePathToNodeIdx("verb2")].stateValues
                .text,
        ).eq("skip");

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("forVerb")].stateValues
                .text,
        ).eq("jump");
        expect(
            stateVariables[await resolvePathToNodeIdx("verb2")].stateValues
                .text,
        ).eq("jump");

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("forVerb")].stateValues
                .text,
        ).eq("skip");
        expect(
            stateVariables[await resolvePathToNodeIdx("verb2")].stateValues
                .text,
        ).eq("skip");
    }

    it("extend of component that changes between a text and a copy", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <booleanInput name="b" />
    
    <setup>
      <text name="jump">jump</text>
    </setup>

    <p name="forVerb"><conditionalContent name="cc">
      <case condition="$b"><text>skip</text></case>
      <else>$jump</else>
    </conditionalContent></p>

    <text extend="$cc" name="verb2" />
    `,
        });

        await test_copy_change_away_copy(core, resolvePathToNodeIdx);
    });

    it(
        "copy of invalid source is the error, shown in the paragraph; a math and a boolean holding it are made with a blank (VALUES-1.2, VALUES-1.3, DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle(
                    "VALUES-1.2",
                    "DIAGNOSTICS-2.1",
                    "DIAGNOSTICS-2.5",
                ),
                "changed",
                "changed",
                "internal",
            ],
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<p name="p1">We can't see $invalid in paragraph <text>or $invisible in text</text>.</p>

<p name="p2">In math, we can: <math name="m1">$bad + $nothing</math></p>

<p name="p3">And in boolean as well: <boolean name="b1">not ($missing = x)</boolean></p>.

`,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            // Each reference names nothing whatever the document does: the
            // error at load (DIAGNOSTICS-2.7). The paragraph shows it in its place; a
            // text, a math or a boolean, which can't show an error, is made
            // with a blank there, as before, and the error is shown after it
            // in the paragraph (DIAGNOSTICS-2.5).
            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .text,
            ).eq("We can't see  in paragraph or ＿ in text.");
            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .value.tree,
            ).eqls(["+", "＿", "＿"]);
            // a comparison with a blank is false, so its `not` is true, and a
            // boolean is never blank (VALUES-1.3)
            expect(
                stateVariables[await resolvePathToNodeIdx("b1")].stateValues
                    .value,
            ).eq(true);
            const childTypes = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].activeChildren
                    .filter((child: any) => typeof child === "object")
                    .map(
                        (child: any) =>
                            stateVariables[child.componentIdx].componentType,
                    );
            expect(await childTypes("p1")).eqls(["_error", "text", "_error"]);
            expect(await childTypes("p2")).eqls(["math", "_error", "_error"]);
            expect(await childTypes("p3")).eqls(["boolean", "_error"]);
            expect(
                getDiagnosticsByType(core).errors.map((e) => e.args.reference),
            ).eqls(["$invalid", "$invisible", "$bad", "$nothing", "$missing"]);
        },
    );

    it("copy of repeat item maintained when withheld", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>Number of points: <mathInput name="n" /></p>

    <graph name='g1'>
      <repeatForSequence name="r" from="1" to="$n" valueName="i">
          <point name="A">
            (<number copy="$i" />,1)
          </point>
      </repeatForSequence>
    </graph>
    
    <p><m name="m1">A_1 = <math extend="$r[1].A" displayDigits="3" /></m></p>
    <p><m name="m2">A_2 = <math extend="$r[2].A" displayDigits="3" /></m></p>
    
    `,
        });

        async function check_items(A1latex: string, A2latex: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                        .latex,
                ),
            ).eq(`A_1=${A1latex}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                        .latex,
                ),
            ).eq(`A_2=${A2latex}`);
        }

        let A1 = [1, 1],
            A2 = [2, 1];

        await check_items("＿", "＿");

        // Add point

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        await check_items(`(${A1.join(",")})`, "＿");

        // Move point
        A1 = [-3, 7];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("r[1].A"),
            x: A1[0],
            y: A1[1],
            core,
        });

        await check_items(`(${A1.join(",")})`, "＿");

        // Remove point
        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items("＿", "＿");

        // Remember coordinates when restore point since copy was maintained
        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        await check_items(`(${A1.join(",")})`, "＿");

        // Add second point
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items(`(${A1.join(",")})`, `(${A2.join(",")})`);

        // Move second point
        A2 = [5, -4];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("r[2].A"),
            x: A2[0],
            y: A2[1],
            core,
        });
        await check_items(`(${A1.join(",")})`, `(${A2.join(",")})`);

        // Remove both points
        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items("＿", "＿");

        // Remember coordinates of both points
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items(`(${A1.join(",")})`, `(${A2.join(",")})`);
    });

    it("trim whitespace off extend", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <text name="hi">Hello</text>
    <p name="p1"><text extend=" $hi  " /> there</p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hi")].stateValues.text,
        ).eq("Hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("Hello there");
    });

    async function test_copy_group_with_numbers(
        core,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("n1")].stateValues.value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("n2")].stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("n3")].stateValues.value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1.n1")].stateValues
                .value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1.n2")].stateValues
                .value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1.n3")].stateValues
                .value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2.n1")].stateValues
                .value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2.n2")].stateValues
                .value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2.n3")].stateValues
                .value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2a.n1")].stateValues
                .value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2a.n2")].stateValues
                .value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2a.n3")].stateValues
                .value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("section1.p2.n1")]
                .stateValues.value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("section1.p2.n2")]
                .stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("section1.p2.n3")]
                .stateValues.value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1a.p2.n1")].stateValues
                .value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1a.p2.n2")].stateValues
                .value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1a.p2.n3")].stateValues
                .value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("values: 1 2 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2a")].stateValues.text,
        ).eq("values: 1 2 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("section1.p2")]
                .stateValues.text,
        ).eq("values: 1 2 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("s1a.p2")].stateValues
                .text,
        ).eq("values: 1 2 3");

        expect(
            stateVariables[
                await resolvePathToNodeIdx("section1")
            ].activeChildren.map((x) => x.componentIdx),
        ).eqls([await resolvePathToNodeIdx("p2")]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("s1a")
            ].activeChildren.map((x) => x.componentType),
        ).eqls(["p"]);

        let refp2 =
            stateVariables[await resolvePathToNodeIdx("doc")].activeChildren[4]
                .componentIdx;

        let refsection1 =
            stateVariables[await resolvePathToNodeIdx("doc")].activeChildren[8]
                .componentIdx;

        expect(stateVariables[refp2].stateValues.text).eq("values: 1 2 3");

        expect(
            stateVariables[refsection1].activeChildren.map(
                (x) => x.componentType,
            ),
        ).eqls(["p"]);

        let refp2ChildIndices = stateVariables[refp2].activeChildren
            .filter((x) => x.componentIdx != null)
            .map((x) => x.componentIdx);
        expect(stateVariables[refp2ChildIndices[0]].stateValues.value).eq(1);
        expect(stateVariables[refp2ChildIndices[1]].stateValues.value).eq(2);
        expect(stateVariables[refp2ChildIndices[2]].stateValues.value).eq(3);

        // c7s's grandchildren should have gotten unique names (so begin with two underscores)
        let refsection1ChildIndices = stateVariables[
            refsection1
        ].activeChildren.filter((x) => x.componentIdx != null)[0].componentIdx;
        let c7sGrandChildIndices = stateVariables[
            refsection1ChildIndices
        ].activeChildren
            .filter((x) => x.componentIdx != null)
            .map((x) => x.componentIdx);

        expect(stateVariables[c7sGrandChildIndices[0]].stateValues.value).eq(1);
        expect(stateVariables[c7sGrandChildIndices[1]].stateValues.value).eq(2);
        expect(stateVariables[c7sGrandChildIndices[2]].stateValues.value).eq(3);
    }

    it(
        "references retains original names, even with group",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <document name="doc">
      <p name="p1">values: <group name="grp"><number name="n1">1</number> <number name="n2">2</number></group> <number name="n3">3</number></p>
      
      <section name="section1"><p extend="$p1" name="p2" /></section>
      
      $p2
      <p extend="$p2" name="p2a" />

      
      $section1
      <section extend="$section1" name="s1a" />

    </document>
    `,
            });

            await test_copy_group_with_numbers(core, resolvePathToNodeIdx);
        },
    );

    it(
        "references retains original names, even with group, wrapped in nested groups and copied with variable index",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <mathInput name="n" prefill="1" />
  <repeatForSequence name="outergrp" length="2" valueName="v">
    <group name="g">
      <p name="p1">values: <group name="grp"><number name="n1">3$v-2</number> <number name="n2">3$v-1</number></group> <number name="n3">3$v</number></p>
      
      <section name="section1"><p extend="$p1" name="p2" /></section>
      
      <p extend="$p2" name="p2a" />

      <section extend="$section1" name="s1a" />
      
    </group>
  </repeatForSequence>

  <group extend="$outergrp[$n]" name="thegrp" />


    `,
            });

            // An index never selects a child of a group (NAMES-1.3), so the groups
            // `thegrp` is chosen from by a variable index are the iterations of a
            // repeat, each wrapping a group `g`.

            async function test_group(
                resolvePathToNodeIdx: ResolvePathToNodeIdx,
                name_prefix: string,
                n1: number,
                n2: number,
                n3: number,
            ) {
                let stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.n1`)
                    ].stateValues.value,
                ).eq(n1);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.n2`)
                    ].stateValues.value,
                ).eq(n2);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.n3`)
                    ].stateValues.value,
                ).eq(n3);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.p2.n1`)
                    ].stateValues.value,
                ).eq(n1);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.p2.n2`)
                    ].stateValues.value,
                ).eq(n2);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.p2.n3`)
                    ].stateValues.value,
                ).eq(n3);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.p2a.n1`)
                    ].stateValues.value,
                ).eq(n1);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.p2a.n2`)
                    ].stateValues.value,
                ).eq(n2);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.p2a.n3`)
                    ].stateValues.value,
                ).eq(n3);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(
                            `${name_prefix}.section1.p2.n1`,
                        )
                    ].stateValues.value,
                ).eq(n1);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(
                            `${name_prefix}.section1.p2.n2`,
                        )
                    ].stateValues.value,
                ).eq(n2);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(
                            `${name_prefix}.section1.p2.n3`,
                        )
                    ].stateValues.value,
                ).eq(n3);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.s1a.p2.n1`)
                    ].stateValues.value,
                ).eq(n1);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.s1a.p2.n2`)
                    ].stateValues.value,
                ).eq(n2);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.s1a.p2.n3`)
                    ].stateValues.value,
                ).eq(n3);

                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.p1`)
                    ].stateValues.text,
                ).eq(`values: ${n1} ${n2} ${n3}`);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.p2`)
                    ].stateValues.text,
                ).eq(`values: ${n1} ${n2} ${n3}`);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.p2a`)
                    ].stateValues.text,
                ).eq(`values: ${n1} ${n2} ${n3}`);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.s1a.p2`)
                    ].stateValues.text,
                ).eq(`values: ${n1} ${n2} ${n3}`);

                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.section1`)
                    ].activeChildren.map((x) => x.componentIdx),
                ).eqls([await resolvePathToNodeIdx(`${name_prefix}.p2`)]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(`${name_prefix}.s1a`)
                    ].activeChildren.map((x) => x.componentIdx),
                ).eqls([await resolvePathToNodeIdx(`${name_prefix}.s1a.p2`)]);
            }

            // check the first iteration

            await test_group(resolvePathToNodeIdx, "outergrp[1].g", 1, 2, 3);

            // check the second iteration

            await test_group(resolvePathToNodeIdx, "outergrp[2].g", 4, 5, 6);

            // check thegrp
            await test_group(resolvePathToNodeIdx, "thegrp.g", 1, 2, 3);

            // Change index for thegrp
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });

            await test_group(resolvePathToNodeIdx, "thegrp.g", 4, 5, 6);

            // Change to invalid index for thegrp
            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });

            let stateVariable = await core.returnAllStateVariables(false, true);

            expect(stateVariable["thegrp"]).eq(undefined);

            // Change back to index 1 for thegrp
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });

            await test_group(resolvePathToNodeIdx, "thegrp.g", 1, 2, 3);
        },
    );

    it("copy group of groups retains name", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <group name="grp"><number name="num1">1</number> <number name="num2">2</number> <group name="group1"><number name="num3">3</number><number name="num4">4</number><group><number name="num5">5</number><number name="num6">6</number></group></group></group>

      <group extend="$grp" name="grp2" />
      
      <group extend="$grp2" name="grp3" />

      <group extend="$grp2.group1" name="grp4" />
      <group extend="$grp3.group1" name="grp5" />

    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("grp.num1")].stateValues
                .value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp.num2")].stateValues
                .value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp.num3")].stateValues
                .value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp.num4")].stateValues
                .value,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp.num5")].stateValues
                .value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp.num6")].stateValues
                .value,
        ).eq(6);

        expect(
            stateVariables[await resolvePathToNodeIdx("grp2.num1")].stateValues
                .value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp2.num2")].stateValues
                .value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp2.num3")].stateValues
                .value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp2.num4")].stateValues
                .value,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp2.num5")].stateValues
                .value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp2.num6")].stateValues
                .value,
        ).eq(6);

        expect(
            stateVariables[await resolvePathToNodeIdx("grp3.num1")].stateValues
                .value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp3.num2")].stateValues
                .value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp3.num3")].stateValues
                .value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp3.num4")].stateValues
                .value,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp3.num5")].stateValues
                .value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp3.num6")].stateValues
                .value,
        ).eq(6);

        expect(
            stateVariables[await resolvePathToNodeIdx("grp4.num3")].stateValues
                .value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp4.num4")].stateValues
                .value,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp4.num5")].stateValues
                .value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp4.num6")].stateValues
                .value,
        ).eq(6);

        expect(
            stateVariables[await resolvePathToNodeIdx("grp5.num3")].stateValues
                .value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp5.num4")].stateValues
                .value,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp5.num5")].stateValues
                .value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("grp5.num6")].stateValues
                .value,
        ).eq(6);
    });

    async function test_copy_component_index(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
        force_values: boolean,
    ) {
        async function check_items({
            x1,
            y1,
            x2,
            y2,
            comp,
        }: {
            x1: number;
            y1: number;
            x2: number;
            y2: number;
            comp?: number;
        }) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("A")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls([x1, y1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("B")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls([x2, y2]);

            if (comp === 1 || comp === 2) {
                let xc = comp === 1 ? x1 : x2;
                let yc = comp === 1 ? y1 : y2;

                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("A2")
                    ].stateValues.xs.map((x) => x.tree),
                ).eqls([xc, yc]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("g3.A2")
                    ].stateValues.xs.map((x) => x.tree),
                ).eqls([xc, yc]);
                expect(
                    stateVariables[await resolvePathToNodeIdx("Ax")].stateValues
                        .value.tree,
                ).eq(xc);
                expect(
                    stateVariables[await resolvePathToNodeIdx("al2.Ax")]
                        .stateValues.value.tree,
                ).eq(xc);
            } else if (force_values) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("Ax")].stateValues
                        .value.tree,
                ).eq("\uff3f");
                expect(
                    stateVariables[await resolvePathToNodeIdx("al2.Ax")]
                        .stateValues.value.tree,
                ).eq("\uff3f");
            } else {
                expect(stateVariables[await resolvePathToNodeIdx("A2")]).eq(
                    undefined,
                );
                expect(stateVariables[await resolvePathToNodeIdx("g3.A2")]).eq(
                    undefined,
                );
                expect(stateVariables[await resolvePathToNodeIdx("Ax")]).eq(
                    undefined,
                );
                expect(stateVariables[await resolvePathToNodeIdx("al2.Ax")]).eq(
                    undefined,
                );
            }
        }

        let x1 = 1,
            y1 = 2,
            x2 = 3,
            y2 = 4;

        await check_items({ x1, y1, x2, y2 });

        // restrict collection to first component

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        await check_items({ x1, y1, x2, y2, comp: 1 });

        // move copied point
        x1 = 9;
        y1 = -5;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A2"),
            x: x1,
            y: y1,
            core,
        });

        await check_items({ x1, y1, x2, y2, comp: 1 });

        // restrict collection to second component

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        await check_items({ x1, y1, x2, y2, comp: 2 });

        // move double copied point
        x2 = 0;
        y2 = 8;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("g3.A2"),
            x: x2,
            y: y2,
            core,
        });

        await check_items({ x1, y1, x2, y2, comp: 2 });
    }

    it("copy sourceIndex", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>n: <mathInput name="n" /></p>

    <graph name="g1">
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
    </graph>
    
    <graph name="g1a">
      <collect name="col" componentType="point" from="$g1" />
    </graph>
    
    <graph name="g2">
      <point extend="$col[$n]" name="A2" />
    </graph>
  
    <graph extend="$g2" name="g3" />
  
    <asList name="al"><math extend="$col[$n].x" name="Ax" /></asList>
  
    <asList extend="$al" name="al2" />

    `,
        });

        await test_copy_component_index(core, resolvePathToNodeIdx, true);
    });

    async function test_copy_prop_component_index(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
        force_values: boolean,
    ) {
        async function check_items({
            x1,
            y1,
            x2,
            y2,
            propIndex,
            sourceIndex,
        }: {
            x1: number;
            y1: number;
            x2: number;
            y2: number;
            propIndex?: number;
            sourceIndex?: number;
        }) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("A")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls([x1, y1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("B")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls([x2, y2]);

            if (
                (propIndex === 1 || propIndex === 2) &&
                (sourceIndex === 1 || sourceIndex === 2)
            ) {
                let x: number;
                if (propIndex === 1) {
                    if (sourceIndex === 1) {
                        x = x1;
                    } else {
                        x = x2;
                    }
                } else {
                    if (sourceIndex === 1) {
                        x = y1;
                    } else {
                        x = y2;
                    }
                }

                expect(
                    stateVariables[await resolvePathToNodeIdx("n1")].stateValues
                        .value.tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("al2.n1")]
                        .stateValues.value.tree,
                ).eq(x);
            } else if (force_values) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("n1")].stateValues
                        .value.tree,
                ).eq("\uff3f");
                expect(
                    stateVariables[await resolvePathToNodeIdx("al2.n1")]
                        .stateValues.value.tree,
                ).eq("\uff3f");
            } else {
                isUndefinedOrInactive(
                    stateVariables[await resolvePathToNodeIdx("n1")],
                );
                isUndefinedOrInactive(
                    stateVariables[await resolvePathToNodeIdx("al2.n1")],
                );
            }
        }

        let x1 = 1,
            y1 = 2,
            x2 = 3,
            y2 = 4;

        let sourceIndex: undefined | number;
        let propIndex: undefined | number;

        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });

        // set propIndex to 1
        propIndex = 1;
        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });

        // move point 1
        x1 = 9;
        y1 = -5;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: x1,
            y: y1,
            core,
        });

        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });

        // set sourceIndex to 2
        sourceIndex = 2;
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });

        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });

        // move point2
        x2 = 0;
        y2 = 8;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("B"),
            x: x2,
            y: y2,
            core,
        });

        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });

        // set propIndex to 2
        propIndex = 2;
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });

        // set sourceIndex to 1
        sourceIndex = 1;
        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });
        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });

        // set propIndex to 3
        propIndex = 3;
        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });

        // set propIndex to 1
        propIndex = 1;
        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });

        // set sourceIndex to 3
        sourceIndex = 3;
        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });
        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });

        // set sourceIndex to 2
        sourceIndex = 2;
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });

        // clear propIndex
        propIndex = undefined;
        await updateMathInputValue({
            latex: "",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items({ x1, y1, x2, y2, propIndex, sourceIndex });
    }

    it("copy propIndex and index", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>m: <mathInput name="m" /></p>
    <p>n: <mathInput name="n" /></p>

    <graph name="g1">
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
    </graph>

    <graph name="g1a">
      <collect name="col" componentType="point" from="$g1" />
    </graph>
  
    
    <p><asList name="al"><math extend="$col[$m].xs[$n]" name="n1" /></asList></p>

    <p><asList extend="$al" name="al2" /></p>

    `,
        });

        await test_copy_prop_component_index(core, resolvePathToNodeIdx, true);
    });

    it(
        "fixed and fixLocation are propagated from shadow source, even with prop",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <point fixed fixLocation name="P" />

    <p name="p1">$P$P.x<point extend="$P" name="P2" /><math extend="$P.x" name="Px" /></p>
    <p name="p2">$P.fixed $P2.fixed $Px.fixed</p>
    <p name="p3">$P.fixLocation $P2.fixLocation $Px.fixLocation</p>

    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const Pref =
                stateVariables[await resolvePathToNodeIdx("p1")]
                    .activeChildren[0].componentIdx;
            const Pxref =
                stateVariables[await resolvePathToNodeIdx("p1")]
                    .activeChildren[1].componentIdx;

            expect(stateVariables[Pref].stateValues.fixed).eq(true);
            expect(stateVariables[Pref].stateValues.fixLocation).eq(true);
            // `$P.x` in a paragraph is a drawn value reference, which has no
            // `fixed` of its own: a write through it goes to `P`, which is fixed
            expect(stateVariables[Pxref].componentType).eq("_ref");
            expect(stateVariables[Pxref].stateValues.fixed).eq(undefined);
            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .fixed,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .fixLocation,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("Px")].stateValues
                    .fixed,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("Px")].stateValues
                    .fixLocation,
            ).eq(true);

            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .text,
            ).eq("true true true");
            expect(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .text,
            ).eq("true true true");
        },
    );

    it("extending repetitively", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g1">
      <point name="P">(1,2)</point>
    </graph>
    <math extend="$g1.P.x" name="P1x" />
    <graph name="g2">
      <point name="P">(3,4)</point>
    </graph>
    <math extend="$g2.P.x" name="P2x" />
    <graph name="g3">
      <point extend="$g1.P" name="Pa" />
    </graph>
    <graph name="g4">
      <point extend="$g2.P" name="Pa" />
    </graph>
    <graph extend="$g1" name="g5" />
    <graph extend="$g2" name="g6" />
    <graph extend="$g3" name="g7" />
    <graph extend="$g4" name="g8" />

    <graph extend="$g5" name="g9" />
    <graph extend="$g6" name="g10" />
    <graph extend="$g7" name="g11" />
    <graph extend="$g8" name="g12" />
  

    `,
        });

        async function check_points(P1, P2) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g1.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P1);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g2.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P2);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g3.Pa")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P1);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g4.Pa")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P2);

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g5.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P1);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g6.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P2);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g7.Pa")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P1);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g8.Pa")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P2);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g9.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P1);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g10.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P2);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g11.Pa")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P1);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g12.Pa")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P2);
        }

        let P1 = [1, 2];
        let P2 = [3, 4];

        await check_points(P1, P2);

        // move P1 to (4,5)

        P1 = [4, 5];

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("g1.P"),
            x: P1[0],
            y: P1[1],
            core,
        });

        await check_points(P1, P2);

        // move P2 to (7,0)
        P2 = [7, 0];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("g2.P"),
            x: P2[0],
            y: P2[1],
            core,
        });

        await check_points(P1, P2);

        // move P1 via Pa to (2,9)
        P1 = [2, 0];

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("g3.Pa"),
            x: P1[0],
            y: P1[1],
            core,
        });

        await check_points(P1, P2);

        // move P2 via graph 4's Pa to (8, 6)
        P2 = [8, 6];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("g4.Pa"),
            x: P2[0],
            y: P2[1],
            core,
        });

        await check_points(P1, P2);
    });

    async function test_reference_parent(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        let stateVariables = await core.returnAllStateVariables(false, true);

        let mathinputoutsideIdx =
            stateVariables[await resolvePathToNodeIdx("answer1")].stateValues
                .inputChildren[0].componentIdx;

        let mathinputp1Idx =
            stateVariables[await resolvePathToNodeIdx("p1.answer2")].stateValues
                .inputChildren[0].componentIdx;

        let mathinputp2Idx =
            stateVariables[await resolvePathToNodeIdx("p2.answer2")].stateValues
                .inputChildren[0].componentIdx;

        let mathinputp3Idx =
            stateVariables[await resolvePathToNodeIdx("p3.answer2")].stateValues
                .inputChildren[0].componentIdx;

        let mathinputp4Idx =
            stateVariables[await resolvePathToNodeIdx("p4.answer2")].stateValues
                .inputChildren[0].componentIdx;

        async function check_items({
            justSubmitted1,
            justSubmittedP1,
            justSubmittedP2,
            creditAchieved1,
            creditAchievedP1,
            creditAchievedP2,
            mathInputVal1,
            mathInputValP1,
            mathInputValP2,
            miVal,
        }: {
            justSubmitted1: boolean;
            justSubmittedP1: boolean;
            justSubmittedP2: boolean;
            creditAchieved1: number;
            creditAchievedP1: number;
            creditAchievedP2: number;
            mathInputVal1: string;
            mathInputValP1: string;
            mathInputValP2: string;
            miVal: string;
        }) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("answer1")]
                    .stateValues.justSubmitted,
            ).eq(justSubmitted1);
            expect(
                stateVariables[await resolvePathToNodeIdx("answer1")]
                    .stateValues.creditAchieved,
            ).eq(creditAchieved1);
            expect(
                stateVariables[await resolvePathToNodeIdx("p1.answer2")]
                    .stateValues.justSubmitted,
            ).eq(justSubmittedP1);
            expect(
                stateVariables[await resolvePathToNodeIdx("p1.answer2")]
                    .stateValues.creditAchieved,
            ).eq(creditAchievedP1);
            expect(
                stateVariables[await resolvePathToNodeIdx("p2.answer2")]
                    .stateValues.justSubmitted,
            ).eq(justSubmittedP2);
            expect(
                stateVariables[await resolvePathToNodeIdx("p2.answer2")]
                    .stateValues.creditAchieved,
            ).eq(creditAchievedP2);
            expect(
                stateVariables[await resolvePathToNodeIdx("p3.answer2")]
                    .stateValues.justSubmitted,
            ).eq(justSubmittedP1);
            expect(
                stateVariables[await resolvePathToNodeIdx("p3.answer2")]
                    .stateValues.creditAchieved,
            ).eq(creditAchievedP1);
            expect(
                stateVariables[await resolvePathToNodeIdx("p4.answer2")]
                    .stateValues.justSubmitted,
            ).eq(justSubmittedP2);
            expect(
                stateVariables[await resolvePathToNodeIdx("p4.answer2")]
                    .stateValues.creditAchieved,
            ).eq(creditAchievedP2);

            expect(
                stateVariables[mathinputoutsideIdx].stateValues
                    .rawRendererValue,
            ).eq(mathInputVal1);
            expect(
                stateVariables[mathinputp1Idx].stateValues.rawRendererValue,
            ).eq(mathInputValP1);
            expect(
                stateVariables[mathinputp2Idx].stateValues.rawRendererValue,
            ).eq(mathInputValP2);
            expect(
                stateVariables[mathinputp3Idx].stateValues.rawRendererValue,
            ).eq(mathInputValP1);
            expect(
                stateVariables[mathinputp4Idx].stateValues.rawRendererValue,
            ).eq(mathInputValP2);

            expect(
                stateVariables[await resolvePathToNodeIdx("p1.ca")].stateValues
                    .value,
            ).eq(creditAchievedP1);
            expect(
                stateVariables[await resolvePathToNodeIdx("p2.cao")].stateValues
                    .value,
            ).eq(creditAchievedP1);
            expect(
                stateVariables[await resolvePathToNodeIdx("p3.ca")].stateValues
                    .value,
            ).eq(creditAchievedP1);
            expect(
                stateVariables[await resolvePathToNodeIdx("p4.cao")].stateValues
                    .value,
            ).eq(creditAchievedP1);

            expect(
                stateVariables[await resolvePathToNodeIdx("p1.cao")].stateValues
                    .value,
            ).eq(creditAchievedP2);
            expect(
                stateVariables[await resolvePathToNodeIdx("p2.ca")].stateValues
                    .value,
            ).eq(creditAchievedP2);
            expect(
                stateVariables[await resolvePathToNodeIdx("p3.cao")].stateValues
                    .value,
            ).eq(creditAchievedP2);
            expect(
                stateVariables[await resolvePathToNodeIdx("p4.ca")].stateValues
                    .value,
            ).eq(creditAchievedP2);

            expect(
                stateVariables[await resolvePathToNodeIdx("p1.m")].stateValues
                    .value.tree,
            ).eq(miVal);
            expect(
                stateVariables[await resolvePathToNodeIdx("p2.m")].stateValues
                    .value.tree,
            ).eq(miVal);
            expect(
                stateVariables[await resolvePathToNodeIdx("p3.m")].stateValues
                    .value.tree,
            ).eq(miVal);
            expect(
                stateVariables[await resolvePathToNodeIdx("p4.m")].stateValues
                    .value.tree,
            ).eq(miVal);
        }

        let justSubmitted1 = false;
        let justSubmittedP1 = false;
        let justSubmittedP2 = false;
        let creditAchieved1 = 0;
        let creditAchievedP1 = 0;
        let creditAchievedP2 = 0;
        let mathInputVal1 = "";
        let mathInputValP1 = "";
        let mathInputValP2 = "";
        let miVal = "p";

        await check_items({
            justSubmitted1,
            justSubmittedP1,
            justSubmittedP2,
            creditAchieved1,
            creditAchievedP1,
            creditAchievedP2,
            mathInputVal1,
            mathInputValP1,
            mathInputValP2,
            miVal,
        });

        mathInputVal1 = "x";
        justSubmitted1 = true;
        creditAchieved1 = 1;

        // answer outside answer
        await updateMathInputValue({
            latex: mathInputVal1,
            componentIdx: mathinputoutsideIdx,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("answer1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        await check_items({
            justSubmitted1,
            justSubmittedP1,
            justSubmittedP2,
            creditAchieved1,
            creditAchievedP1,
            creditAchievedP2,
            mathInputVal1,
            mathInputValP1,
            mathInputValP2,
            miVal,
        });

        mathInputValP1 = "y";
        justSubmittedP1 = true;
        creditAchievedP1 = 1;

        // correctly answer first problem
        await updateMathInputValue({
            latex: mathInputValP1,
            componentIdx: mathinputp1Idx,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("p1.answer2"),
            core,
        });

        await check_items({
            justSubmitted1,
            justSubmittedP1,
            justSubmittedP2,
            creditAchieved1,
            creditAchievedP1,
            creditAchievedP2,
            mathInputVal1,
            mathInputValP1,
            mathInputValP2,
            miVal,
        });

        // correctly answer second problem

        mathInputValP2 = "z";
        justSubmittedP2 = true;
        creditAchievedP2 = 1;

        await updateMathInputValue({
            latex: mathInputValP2,
            componentIdx: mathinputp2Idx,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("p2.answer2"),
            core,
        });

        await check_items({
            justSubmitted1,
            justSubmittedP1,
            justSubmittedP2,
            creditAchieved1,
            creditAchievedP1,
            creditAchievedP2,
            mathInputVal1,
            mathInputValP1,
            mathInputValP2,
            miVal,
        });

        // incorrectly answer third problem

        mathInputValP1 = "a";
        justSubmittedP1 = true;
        creditAchievedP1 = 0;

        await updateMathInputValue({
            latex: mathInputValP1,
            componentIdx: mathinputp3Idx,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("p3.answer2"),
            core,
        });

        await check_items({
            justSubmitted1,
            justSubmittedP1,
            justSubmittedP2,
            creditAchieved1,
            creditAchievedP1,
            creditAchievedP2,
            mathInputVal1,
            mathInputValP1,
            mathInputValP2,
            miVal,
        });

        // incorrectly answer fourth problem
        mathInputValP2 = "b";
        justSubmittedP2 = true;
        creditAchievedP2 = 0;

        await updateMathInputValue({
            latex: mathInputValP2,
            componentIdx: mathinputp4Idx,
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("p4.answer2"),
            core,
        });

        await check_items({
            justSubmitted1,
            justSubmittedP1,
            justSubmittedP2,
            creditAchieved1,
            creditAchievedP1,
            creditAchievedP2,
            mathInputVal1,
            mathInputValP1,
            mathInputValP2,
            miVal,
        });

        // change mathInput

        miVal = "q";

        await updateMathInputValue({
            latex: miVal,
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });

        await check_items({
            justSubmitted1,
            justSubmittedP1,
            justSubmittedP2,
            creditAchieved1,
            creditAchievedP1,
            creditAchievedP2,
            mathInputVal1,
            mathInputValP1,
            mathInputValP2,
            miVal,
        });
    }

    it(
        "references to parent",
        { tags: [...principle("NAMES-1.2"), "internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="mi" prefill="p" />
    <answer name="answer1">x</answer>

    <problem name="p1">
      <answer name="answer2">y</answer>
      <p>Credit achieved: <number extend="$p1.creditAchieved" name="ca" /></p>
      <p>Value of mathInput: <math extend="$mi" name="m" /></p>
      <p>Other answer credit achieved: <number extend="$p2.answer2.creditAchieved" name="cao" /></p>
    </problem>

    <problem name="p2">
      <answer name="answer2">z</answer>
      <p>Credit achieved: <number extend="$p2.creditAchieved" name="ca" /></p>
      <p>Value of mathInput: <math extend="$mi" name="m" /></p>
      <p>Other answer credit achieved: <number extend="$p1.answer2.creditAchieved" name="cao" /></p>
    </problem>

    <problem extend="$p1" name="p3" />

    <problem extend="$p2" name="p4" />

    `,
            });

            await test_reference_parent(core, resolvePathToNodeIdx);
        },
    );

    async function test_extend_repeat(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        async function check_items({
            n,
            x = "\uff3f",
            y = "\uff3f",
            z = "\uff3f",
        }: {
            n: number;
            x?: string;
            y?: string;
            z?: string;
        }) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("n2")].stateValues
                    .value.tree,
            ).eq(n);
            expect(
                stateVariables[await resolvePathToNodeIdx("n3")].stateValues
                    .value,
            ).eq(n);

            expect(
                stateVariables[await resolvePathToNodeIdx("r1[1].p")]
                    .stateValues.text,
            ).contain("Hello 1!");
            expect(
                stateVariables[await resolvePathToNodeIdx("r1[2].p")]
                    .stateValues.text,
            ).contain("Hello 2!");
            expect(
                stateVariables[await resolvePathToNodeIdx("r2[1].p")]
                    .stateValues.text,
            ).contain("Hello 1!");
            expect(
                stateVariables[await resolvePathToNodeIdx("r2[2].p")]
                    .stateValues.text,
            ).contain("Hello 2!");
            expect(
                stateVariables[await resolvePathToNodeIdx("r3[1].p")]
                    .stateValues.text,
            ).contain("Hello 1!");
            expect(
                stateVariables[await resolvePathToNodeIdx("r3[2].p")]
                    .stateValues.text,
            ).contain("Hello 2!");
            if (n === 3) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("r1[3].p")]
                        .stateValues.text,
                ).contain("Hello 3!");
                expect(
                    stateVariables[await resolvePathToNodeIdx("r2[3].p")]
                        .stateValues.text,
                ).contain("Hello 3!");
                expect(
                    stateVariables[await resolvePathToNodeIdx("r3[3].p")]
                        .stateValues.text,
                ).contain("Hello 3!");
            } else {
                expect(
                    stateVariables[await resolvePathToNodeIdx("r3[3].p")],
                ).eq(undefined);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r3[3].p")],
                ).eq(undefined);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r3[3].p")],
                ).eq(undefined);
            }

            expect(
                stateVariables[await resolvePathToNodeIdx("r1[1].p.n1")]
                    .stateValues.value,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("r1[2].p.n1")]
                    .stateValues.value,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("r2[1].p.n1")]
                    .stateValues.value,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("r2[2].p.n1")]
                    .stateValues.value,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("r3[1].p.n1")]
                    .stateValues.value,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("r3[2].p.n1")]
                    .stateValues.value,
            ).eq(2);
            if (n === 3) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("r1[3].p.n1")]
                        .stateValues.value,
                ).eq(3);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r2[3].p.n1")]
                        .stateValues.value,
                ).eq(3);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r3[3].p.n1")]
                        .stateValues.value,
                ).eq(3);
            } else {
                expect(
                    stateVariables[await resolvePathToNodeIdx("r1[3].p.n1")],
                ).eq(undefined);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r2[3].p.n1")],
                ).eq(undefined);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r3[3].p.n1")],
                ).eq(undefined);
            }

            expect(
                stateVariables[await resolvePathToNodeIdx("r1[1].p.m1")]
                    .stateValues.value.tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("r1[2].p.m1")]
                    .stateValues.value.tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("r2[1].p.m1")]
                    .stateValues.value.tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("r2[2].p.m1")]
                    .stateValues.value.tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("r3[1].p.m1")]
                    .stateValues.value.tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("r3[2].p.m1")]
                    .stateValues.value.tree,
            ).eq(y);
            if (n === 3) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("r1[3].p.m1")]
                        .stateValues.value.tree,
                ).eq(z);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r2[3].p.m1")]
                        .stateValues.value.tree,
                ).eq(z);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r3[3].p.m1")]
                        .stateValues.value.tree,
                ).eq(z);
            } else {
                expect(
                    stateVariables[await resolvePathToNodeIdx("r1[3].p.m1")],
                ).eq(undefined);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r2[3].p.m1")],
                ).eq(undefined);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r3[3].p.m1")],
                ).eq(undefined);
            }
        }

        await check_items({ n: 2 });

        // type x in first mathInput
        await updateMathInputValue({
            latex: "x",
            componentIdx: await resolvePathToNodeIdx("r1[1].p.x"),
            core,
        });

        await check_items({ n: 2, x: "x" });

        // type y in second mathInput
        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("r3[2].p.x"),
            core,
        });

        await check_items({ n: 2, x: "x", y: "y" });

        // increase n
        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        await check_items({ n: 3, x: "x", y: "y" });

        // type z in third mathInput
        await updateMathInputValue({
            latex: "z",
            componentIdx: await resolvePathToNodeIdx("r2[3].p.x"),
            core,
        });

        await check_items({ n: 3, x: "x", y: "y", z: "z" });
    }

    it("extend repeat", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="n" prefill="2" />

    <p>Value: <math extend="$n" name="n2" /></p>
    <p>Value 2: <number extend="$n2" name="n3" /></p>

    <setup><sequence name="s" from="1" to="$n" /></setup>
    <repeat name="r1" for="$s" valueName="v">
      <p name="p">Hello <number name="n1" extend="$v" />!  <mathInput name="x" /> <math name="m1" extend="$x" /></p>
    </repeat>

    <repeat extend="$r1" name="r2" />

    <repeat extend="$r2" name="r3" />


    `,
        });

        await test_extend_repeat(core, resolvePathToNodeIdx);
    });

    it("extend repeatForSequence", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="n" prefill="2" />

    <p>Value: <math extend="$n" name="n2" /></p>
    <p>Value 2: <number extend="$n2" name="n3" /></p>

    <repeatForSequence name="r1" from="1" to="$n" valueName="v">
      <p name="p">Hello <number name="n1" extend="$v" />!  <mathInput name="x" /> <math name="m1" extend="$x" /></p>
    </repeatForSequence>

    <repeatForSequence extend="$r1" name="r2" />

    <repeatForSequence extend="$r2" name="r3" />


    `,
        });

        await test_extend_repeat(core, resolvePathToNodeIdx);
    });

    it(
        "extend wraps to match specified type",
        { tags: principle("REFERENCES-2.2") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="mi" prefill="2" />
        
    <math name="m1" extend="$mi" />

    <number name="n1" extend="$mi" />

    <point name="P">(x,y)</point>

    <coords name="c1" extend="$P" />
    <coords name="c2" extend="$P.coords" />

    <math name="mc1" extend="$P" />
    <math name="mc2" extend="$P.coords" />

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .value.tree,
            ).eq(2);

            expect(
                stateVariables[await resolvePathToNodeIdx("n1")].stateValues
                    .value,
            ).eq(2);

            expect(
                stateVariables[await resolvePathToNodeIdx("c1")].stateValues
                    .value.tree,
            ).eqls(["vector", "x", "y"]);
            expect(
                stateVariables[await resolvePathToNodeIdx("c2")].stateValues
                    .value.tree,
            ).eqls(["vector", "x", "y"]);

            expect(
                stateVariables[await resolvePathToNodeIdx("mc1")].stateValues
                    .value.tree,
            ).eqls(["vector", "x", "y"]);
            expect(
                stateVariables[await resolvePathToNodeIdx("mc2")].stateValues
                    .value.tree,
            ).eqls(["vector", "x", "y"]);

            // enter a
            await updateMathInputValue({
                latex: "a",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .value.tree,
            ).eq("a");

            expect(
                stateVariables[await resolvePathToNodeIdx("n1")].stateValues
                    .value,
            ).eqls(NaN);
        },
    );

    it(
        "a tag whose extend names nothing is the error, children and all (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.5"),
                "changed",
                "internal",
            ],
        },
        async () => {
            // A tag whose reference names nothing whatever the document does is
            // the error at load, in its place, without its children (DIAGNOSTICS-2.7); a
            // reference to one of them reads it as missing (DIAGNOSTICS-2.5).
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph name="g" extend="$invalid">
      <point name="P" />
    </graph>


    <math name="Pcoords" extend="$P" />

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("g")].componentType,
            ).eq("_error");
            expect(
                stateVariables[await resolvePathToNodeIdx("Pcoords")]
                    .stateValues.valueMissing,
            ).eq(true);
            const { errors, warnings } = getDiagnosticsByType(core);
            expect(warnings).eqls([]);
            expect(errors.map((e) => [e.code, e.args.reference])).eqls([
                ["doenet-e0104", "$invalid"],
            ]);
        },
    );

    it("add children with extend", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g1">
      <point name="P1">(1,2)</point>
    </graph>

    <graph name="g1a" extend="$g1">
      <vector name="v1">(4,5)</vector>
    </graph>

    <math name="P1coords" extend="$P1" />
    <math name="P1acoords" extend="$g1a.P1" />
    <math name="v1displacement" extend="$v1" />



    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].activeChildren
                .length,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1")].activeChildren[0]
                .componentIdx,
        ).eq(await resolvePathToNodeIdx("P1"));
        expect(
            stateVariables[await resolvePathToNodeIdx("P1")].stateValues.xs.map(
                (x) => x.tree,
            ),
        ).eqls([1, 2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1a")].activeChildren
                .length,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("g1a")].activeChildren[0]
                .componentIdx,
        ).eq(await resolvePathToNodeIdx("g1a.P1"));
        expect(
            stateVariables[await resolvePathToNodeIdx("g1a")].activeChildren[1]
                .componentIdx,
        ).eq(await resolvePathToNodeIdx("g1a.v1"));
        expect(
            stateVariables[
                await resolvePathToNodeIdx("g1a.P1")
            ].stateValues.xs.map((x) => x.tree),
        ).eqls([1, 2]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("g1a.v1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls([4, 5]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1coords")].stateValues
                .value.tree,
        ).eqls(["vector", 1, 2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1acoords")].stateValues
                .value.tree,
        ).eqls(["vector", 1, 2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("v1displacement")]
                .stateValues.value.tree,
        ).eqls(["vector", 4, 5]);

        // move points

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P1"),
            x: 3,
            y: 5,
            core,
        });
        await moveVector({
            componentIdx: await resolvePathToNodeIdx("v1"),
            headcoords: [8, 7],
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1")].stateValues.xs.map(
                (x) => x.tree,
            ),
        ).eqls([3, 5]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("g1a.P1")
            ].stateValues.xs.map((x) => x.tree),
        ).eqls([3, 5]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("v1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls([8, 7]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1coords")].stateValues
                .value.tree,
        ).eqls(["vector", 3, 5]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1acoords")].stateValues
                .value.tree,
        ).eqls(["vector", 3, 5]);
        expect(
            stateVariables[await resolvePathToNodeIdx("v1displacement")]
                .stateValues.value.tree,
        ).eqls(["vector", 8, 7]);

        // move shadowed points

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("g1a.P1"),
            x: 2,
            y: 1,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1")].stateValues.xs.map(
                (x) => x.tree,
            ),
        ).eqls([2, 1]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("g1a.P1")
            ].stateValues.xs.map((x) => x.tree),
        ).eqls([2, 1]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("v1")
            ].stateValues.displacement.map((x) => x.tree),
        ).eqls([8, 7]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1coords")].stateValues
                .value.tree,
        ).eqls(["vector", 2, 1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1acoords")].stateValues
                .value.tree,
        ).eqls(["vector", 2, 1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("v1displacement")]
                .stateValues.value.tree,
        ).eqls(["vector", 8, 7]);
    });

    it(
        "add children to group with extend",
        { tags: [...principle("REFERENCES-1.6"), "internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <group name="g1"><point name="P1">(1,2)</point></group>

    <group name="g1a" extend="$g1"><vector name="v1">(4,5)</vector></group>

    <math name="P1coords" extend="$P1" />
    <math name="P1acoords" extend="$g1a.P1" />
    <math name="v1displacement" extend="$v1" />

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("g1")].replacements!
                    .length,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("g1")]
                    .replacements![0].componentIdx,
            ).eq(await resolvePathToNodeIdx("P1"));
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P1")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls([1, 2]);
            expect(
                stateVariables[await resolvePathToNodeIdx("g1a")].replacements!
                    .length,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("g1a")]
                    .replacements![0].componentIdx,
            ).eq(await resolvePathToNodeIdx("g1a.P1"));
            expect(
                stateVariables[await resolvePathToNodeIdx("g1a")]
                    .replacements![1].componentIdx,
            ).eq(await resolvePathToNodeIdx("g1a.v1"));
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g1a.P1")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls([1, 2]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g1a.v1")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls([4, 5]);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1coords")]
                    .stateValues.value.tree,
            ).eqls(["vector", 1, 2]);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1acoords")]
                    .stateValues.value.tree,
            ).eqls(["vector", 1, 2]);
            expect(
                stateVariables[await resolvePathToNodeIdx("v1displacement")]
                    .stateValues.value.tree,
            ).eqls(["vector", 4, 5]);

            // move points

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 3,
                y: 5,
                core,
            });
            await moveVector({
                componentIdx: await resolvePathToNodeIdx("v1"),
                headcoords: [8, 7],
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P1")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls([3, 5]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g1a.P1")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls([3, 5]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("v1")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls([8, 7]);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1coords")]
                    .stateValues.value.tree,
            ).eqls(["vector", 3, 5]);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1acoords")]
                    .stateValues.value.tree,
            ).eqls(["vector", 3, 5]);
            expect(
                stateVariables[await resolvePathToNodeIdx("v1displacement")]
                    .stateValues.value.tree,
            ).eqls(["vector", 8, 7]);

            // move shadowed points

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g1a.P1"),
                x: 2,
                y: 1,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P1")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls([2, 1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g1a.P1")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls([2, 1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("v1")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls([8, 7]);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1coords")]
                    .stateValues.value.tree,
            ).eqls(["vector", 2, 1]);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1acoords")]
                    .stateValues.value.tree,
            ).eqls(["vector", 2, 1]);
            expect(
                stateVariables[await resolvePathToNodeIdx("v1displacement")]
                    .stateValues.value.tree,
            ).eqls(["vector", 8, 7]);
        },
    );

    it("children added to group with extend are correctly shadowed when shadowing containing group", async () => {
        // Verify the bug has been fixed where $grp2.v was not properly shadowing $grp1.v
        // due to the fact that `$grp1.v` was coming from the `serializedChildren` of the copy creating `g2`.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <group name="grp1">
            <graph name="g">
                <point name="P">(1,2)</point>
            </graph>

            <graph name="g2" extend="$g">
                <vector name="v">(4,5)</vector>
            </graph>
        </group>

        <group extend="$grp1" name="grp2" />
    `,
        });

        async function check_values({
            P,
            v,
            vHead,
            vTail,
        }: {
            P: number[];
            v: number[];
            vHead: number[];
            vTail: number[];
        }) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g2.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g2.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("v")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls(v);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.v")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls(v);

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("v")
                ].stateValues.head.map((x) => x.tree),
            ).eqls(vHead);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.v")
                ].stateValues.head.map((x) => x.tree),
            ).eqls(vHead);

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("v")
                ].stateValues.tail.map((x) => x.tree),
            ).eqls(vTail);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.v")
                ].stateValues.tail.map((x) => x.tree),
            ).eqls(vTail);
        }

        let P = [1, 2];
        let v = [4, 5];
        let vTail = [0, 0];
        let vHead = [vTail[0] + v[0], vTail[1] + v[1]];

        await check_values({ P, v, vHead, vTail });

        P = [3, 5];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: P[0],
            y: P[1],
            core,
        });

        vTail = [-2, 6];
        vHead = [vTail[0] + v[0], vTail[1] + v[1]];
        await moveVector({
            componentIdx: await resolvePathToNodeIdx("v"),
            headcoords: vHead,
            tailcoords: vTail,
            core,
        });

        await check_values({ P, v, vHead, vTail });

        P = [-9, -8];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("grp2.g2.P"),
            x: P[0],
            y: P[1],
            core,
        });

        v = [-7, 0];
        vHead = [vTail[0] + v[0], vTail[1] + v[1]];
        await moveVector({
            componentIdx: await resolvePathToNodeIdx("grp2.v"),
            headcoords: vHead,
            core,
        });

        await check_values({ P, v, vHead, vTail });

        P = [7, -6];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("grp2.P"),
            x: P[0],
            y: P[1],
            core,
        });

        vTail = [-2, 6];
        await moveVector({
            componentIdx: await resolvePathToNodeIdx("v"),
            tailcoords: vTail,
            core,
        });
    });

    it("add children with extend, multiple levels of groups", async () => {
        // This is an overly complicated test that is hard to understand.
        // Keeping it as it has helped uncover bugs, for which we now have simpler, more focused test, above.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <group name="grp0" >
      <group name="grp1">
    
        <graph name="g">
          <point name="P">(1,2)</point>
        </graph>
      
        <graph name="g2" extend="$g">
          <vector name="v">(4,5)</vector>
        </graph>
      
        <graph name="g3" extend="$g2">
          <circle name="c" center="$g.P" />
          <lineSegment name="l" endpoints="$P $v.head" />
        </graph>
      
        <graph extend="$g" name="g4" />
        
        <graph extend="$g4" name="g5">
          <circle name="c" />
        </graph>
        
      </group>
      
      
      <group extend="$grp1" name="grp2">
      
        <graph extend="$g5" name="g6">
          <lineSegment name="l" endpoints="$g6.c.center $g4.P" />
        </graph>
      
      </group>
    
    </group>
    
    
    <group extend="$grp0" name="grp3">
    
      <graph extend="$grp2.g6" name="g7">
        <vector name="v2" tail="$g7.l.endpoint1" head="$grp3.v.head" />
      </graph>
    
    </group>
    
    <section name="section1">
      <section name="section1a">
        <p>Point 1: <math extend="$g.P" name="P1coords" /></p>
        <p>Point 2: <math extend="$g2.P" name="P2coords" /></p>
        <p>Vector 2: <math extend="$g2.v" name="v2displacement" /></p>
        <p>Point 3: <math extend="$g3.P" name="P3coords" /></p>
        <p>Vector 3: <math extend="$g3.v" name="v3displacement" /></p>
        <p>Circle 3 center: <math extend="$g3.c.center" name="c3center" /></p>
        <p>Line segment 3 point 1: <math extend="$g3.l.endpoint1" name="l3point1" /></p>
        <p>Line segment 3 point 2: <math extend="$g3.l.endpoint2" name="l3point2" /></p>
        <p>Point 4: <math extend="$g4.P" name="P4coords" /></p>
        <p>Point 5: <math extend="$g5.P" name="P5coords" /></p>
        <p>Circle 5 center: <math extend="$g5.c.center" name="c5center" /></p>
      </section>

      <group name="grp2ps">
        <p>Grp2 Point 1: <math extend="$grp2.g.P" name="P1coords" /></p>
        <p>Grp2 Point 2: <math extend="$grp2.g2.P" name="P2coords" /></p>
        <p>Grp2 Vector 2: <math extend="$grp2.v" name="v2displacement" /></p>
        <p>Grp2 Point 3: <math extend="$grp2.g3.P" name="P3coords" /></p>
        <p>Grp2 Vector 3: <math extend="$grp2.g3.v" name="v3displacement" /></p>
        <p>Grp2 Circle 3 center: <math extend="$grp2.g3.c.center" name="c3center" /></p>
        <p>Grp2 Line segment 3 point 1: <math extend="$grp2.g3.l.endpoint1" name="l3point1" /></p>
        <p>Grp2 Line segment 3 point 2: <math extend="$grp2.g3.l.endpoint2" name="l3point2" /></p>
        <p>Grp2 Point 4: <math extend="$grp2.g4.P" name="P4coords" /></p>
        <p>Grp2 Point 5: <math extend="$grp2.g5.P" name="P5coords" /></p>
        <p>Grp2 Circle 5 center: <math extend="$grp2.g5.c.center" name="c5center" /></p>
        <p>Grp2 Point 6: <math extend="$grp2.g6.P" name="P6coords" /></p>
        <p>Grp2 Circle 6 center: <math extend="$grp2.g6.c.center" name="c6center" /></p>
        <p>Grp2 Line segment 6 point 1: <math extend="$grp2.l.endpoint1" name="l6point1" /></p>
        <p>Grp2 Line segment 6 point 2: <math extend="$grp2.l.endpoint2" name="l6point2" /></p>
      </group>
    </section>

    
    <group name="grp3ps">

      <section name="section2">

        <p>Grp3 Point 1: <math extend="$grp3.g.P" name="P1coords" /></p>
        <p>Grp3 Point 2: <math extend="$grp3.g2.P" name="P2coords" /></p>
        <p>Grp3 Vector 2: <math extend="$grp3.v" name="v2displacement" /></p>
        <p>Grp3 Point 3: <math extend="$grp3.g3.P" name="P3coords" /></p>
        <p>Grp3 Vector 3: <math extend="$grp3.g3.v" name="v3displacement" /></p>
        <p>Grp3 Circle 3 center: <math extend="$grp3.g3.c.center" name="c3center" /></p>
        <p>Grp3 Line segment 3 point 1: <math extend="$grp3.g3.l.endpoint1" name="l3point1" /></p>
        <p>Grp3 Line segment 3 point 2: <math extend="$grp3.g3.l.endpoint2" name="l3point2" /></p>
        <p>Grp3 Point 4: <math extend="$grp3.g4.P" name="P4coords" /></p>
        <p>Grp3 Point 5: <math extend="$grp3.g5.P" name="P5coords" /></p>
        <p>Grp3 Circle 5 center: <math extend="$grp3.g5.c.center" name="c5center" /></p>

      </section>
      
      <group name="grp2ps">
        <p>Grp3 Grp2 Point 1: <math extend="$grp3.grp2.g.P" name="P1coords" /></p>
        <p>Grp3 Grp2 Point 2: <math extend="$grp3.grp2.g2.P" name="P2coords" /></p>
        <p>Grp3 Grp2 Vector 2: <math extend="$grp3.grp2.v" name="v2displacement" /></p>
        <p>Grp3 Grp2 Point 3: <math extend="$grp3.grp2.g3.P" name="P3coords" /></p>
        <p>Grp3 Grp2 Vector 3: <math extend="$grp3.grp2.g3.v" name="v3displacement" /></p>
        <p>Grp3 Grp2 Circle 3 center: <math extend="$grp3.grp2.g3.c.center" name="c3center" /></p>
        <p>Grp3 Grp2 Line segment 3 point 1: <math extend="$grp3.grp2.g3.l.endpoint1" name="l3point1" /></p>
        <p>Grp3 Grp2 Line segment 3 point 2: <math extend="$grp3.grp2.g3.l.endpoint2" name="l3point2" /></p>
        <p>Grp3 Grp2 Point 4: <math extend="$grp3.grp2.g4.P" name="P4coords" /></p>
        <p>Grp3 Grp2 Point 5: <math extend="$grp3.grp2.g5.P" name="P5coords" /></p>
        <p>Grp3 Grp2 Circle 5 center: <math extend="$grp3.grp2.g5.c.center" name="c5center" /></p>
        <p>Grp3 Grp2 Point 6: <math extend="$grp3.grp2.g6.P" name="P6coords" /></p>
        <p>Grp3 Grp2 Circle 6 center: <math extend="$grp3.grp2.g6.c.center" name="c6center" /></p>
        <p>Grp3 Grp2 Line segment 6 point 1: <math extend="$grp3.grp2.l.endpoint1" name="l6point1" /></p>
        <p>Grp3 Grp2 Line segment 6 point 2: <math extend="$grp3.grp2.l.endpoint2" name="l6point2" /></p>
        <p>Grp3 Point 7: <math extend="$grp3.g7.P" name="P7coords" /></p>
        <p>Grp3 Circle 7 center: <math extend="$grp3.g7.c.center" name="c7center" /></p>
        <p>Grp3 Line segment 7 point 1: <math extend="$grp3.g7.l.endpoint1" name="l7point1" /></p>
        <p>Grp3 Line segment 7 point 2: <math extend="$grp3.g7.l.endpoint2" name="l7point2" /></p>
        <p>Grp3 Vector 7 head: <math extend="$grp3.g7.v2.head" name="v7head" /></p>
        <p>Grp3 Vector 7 tail: <math extend="$grp3.g7.v2.tail" name="v7tail" /></p>
      </group>

    </group>



    `,
        });

        async function check_items({
            P,
            v,
            vH,
            c0,
        }: {
            P: number[];
            v: number[];
            vH: number[];
            c0: number[];
        }) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const coordsNames = [
                "section1.section1a.P2coords",
                "section1.section1a.P3coords",
                "section1.section1a.P4coords",
                "section1.section1a.P5coords",
                "section1.grp2ps.P1coords",
                "section1.grp2ps.P2coords",
                "section1.grp2ps.P3coords",
                "section1.grp2ps.P4coords",
                "section1.grp2ps.P5coords",
                "section1.grp2ps.P6coords",
                "grp3ps.section2.P1coords",
                "grp3ps.section2.P2coords",
                "grp3ps.section2.P3coords",
                "grp3ps.section2.P4coords",
                "grp3ps.section2.P5coords",
                "grp3ps.grp2ps.P1coords",
                "grp3ps.grp2ps.P2coords",
                "grp3ps.grp2ps.P3coords",
                "grp3ps.grp2ps.P4coords",
                "grp3ps.grp2ps.P5coords",
                "grp3ps.grp2ps.P6coords",
                "grp3ps.grp2ps.P7coords",
                "section1.section1a.c3center",
                "section1.section1a.l3point1",
                "section1.grp2ps.c3center",
                "section1.grp2ps.l3point1",
                "section1.grp2ps.l6point2",
                "grp3ps.section2.c3center",
                "grp3ps.section2.l3point1",
                "grp3ps.grp2ps.l7point2",
                "grp3ps.grp2ps.c3center",
                "grp3ps.grp2ps.l3point1",
            ];

            for (let name of coordsNames) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .value.tree,
                ).eqls(["vector", ...P]);
            }

            const displacementNames = [
                "section1.section1a.v2displacement",
                "section1.section1a.v3displacement",
                "section1.grp2ps.v2displacement",
                "section1.grp2ps.v3displacement",
                "grp3ps.section2.v2displacement",
                "grp3ps.section2.v3displacement",
                "grp3ps.grp2ps.v2displacement",
                "grp3ps.grp2ps.v3displacement",
            ];
            for (let name of displacementNames) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .value.tree,
                ).eqls(["vector", ...v]);
            }

            const headNames = [
                "section1.section1a.l3point2",
                "section1.grp2ps.l3point2",
                "grp3ps.section2.l3point2",
                "grp3ps.grp2ps.l3point2",
                "grp3ps.grp2ps.v7head",
            ];
            for (let name of headNames) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .value.tree,
                ).eqls(["vector", ...vH]);
            }

            const centerNames = [
                "section1.section1a.c5center",
                "section1.grp2ps.c5center",
                "section1.grp2ps.l6point1",
                "grp3ps.section2.c5center",
                "grp3ps.grp2ps.c5center",
                "grp3ps.grp2ps.l6point1",
                "grp3ps.grp2ps.l7point1",
                "grp3ps.grp2ps.v7tail",
            ];
            for (let name of centerNames) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .value.tree,
                ).eqls(["vector", ...c0]);
            }

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g2.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g2.v")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls(v);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g3.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g3.v")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls(v);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g3.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g3.l")
                ].stateValues.endpoints[0].map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g3.l")
                ].stateValues.endpoints[1].map((x) => x.tree),
            ).eqls(vH);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g4.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g5.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("g5.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(c0);

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g2.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.v")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls(v);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g3.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g3.v")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls(v);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g3.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g3.l")
                ].stateValues.endpoints[0].map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g3.l")
                ].stateValues.endpoints[1].map((x) => x.tree),
            ).eqls(vH);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g4.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g5.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g5.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(c0);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g6.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.g6.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(c0);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.l")
                ].stateValues.endpoints[0].map((x) => x.tree),
            ).eqls(c0);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp2.l")
                ].stateValues.endpoints[1].map((x) => x.tree),
            ).eqls(P);

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g2.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.v")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls(v);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g3.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g3.v")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls(v);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g3.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g3.l")
                ].stateValues.endpoints[0].map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g3.l")
                ].stateValues.endpoints[1].map((x) => x.tree),
            ).eqls(vH);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g4.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g5.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g5.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(c0);

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g2.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.v")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls(v);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g3.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g3.v")
                ].stateValues.displacement.map((x) => x.tree),
            ).eqls(v);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g3.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g3.l")
                ].stateValues.endpoints[0].map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g3.l")
                ].stateValues.endpoints[1].map((x) => x.tree),
            ).eqls(vH);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g4.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g5.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g5.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(c0);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g6.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.g6.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(c0);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.l")
                ].stateValues.endpoints[0].map((x) => x.tree),
            ).eqls(c0);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.grp2.l")
                ].stateValues.endpoints[1].map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g7.P")
                ].stateValues.xs.map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g7.c")
                ].stateValues.center.map((x) => x.tree),
            ).eqls(c0);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g7.l")
                ].stateValues.endpoints[0].map((x) => x.tree),
            ).eqls(c0);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g7.l")
                ].stateValues.endpoints[1].map((x) => x.tree),
            ).eqls(P);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g7.v2")
                ].stateValues.head.map((x) => x.tree),
            ).eqls(vH);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("grp3.g7.v2")
                ].stateValues.tail.map((x) => x.tree),
            ).eqls(c0);
        }

        let P = [1, 2];
        let v = [4, 5];
        let vH = [4, 5];
        let c0 = [0, 0];

        await check_items({ P, v, vH, c0 });

        // move objects

        P = [3, 5];

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("g.P"),
            x: P[0],
            y: P[1],
            core,
        });
        v = [8, 7];
        vH = [5, 1];

        await moveVector({
            componentIdx: await resolvePathToNodeIdx("g2.v"),
            headcoords: vH,
            tailcoords: [vH[0] - v[0], vH[1] - v[1]],
            core,
        });
        c0 = [6, 0];

        await moveCircle({
            componentIdx: await resolvePathToNodeIdx("g5.c"),
            cx: c0[0],
            cy: c0[1],
            core,
        });

        await check_items({ P, v, vH, c0 });
    });

    it(
        "add children with extend, recreated replacements include added children",
        { tags: [...principle("REFERENCES-1.6"), "internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="n" prefill="1" />

    <conditionalContent name="cc">
      <case condition="$n>1">
        <graph name="g1">
          <point name="P">(3,4)</point>
        </graph>
      </case>
      <else>
        <graph name="g1">
          <point name="P">(5,6)</point>
        </graph>
      </else>
    </conditionalContent>
    
    <graph extend="$cc.g1" name="g2">
      <point name="Q">(7,8)</point>
    </graph>


    <point extend="$cc.g1.P" name="Pa" />
    <point extend="$g2.P" name="Pb" />
    <point extend="$g2.Q" name="Qa" />
    `,
            });

            async function check_items(P: number[], Q: number[]) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("cc.g1")]
                        .activeChildren.length,
                ).eq(1);
                expect(
                    stateVariables[await resolvePathToNodeIdx("cc.g1")]
                        .activeChildren[0].componentIdx,
                ).eq(await resolvePathToNodeIdx("cc.g1.P"));
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("cc.g1.P")
                    ].stateValues.xs.map((x) => x.tree),
                ).eqls(P);
                expect(
                    stateVariables[await resolvePathToNodeIdx("g2")]
                        .activeChildren.length,
                ).eq(2);
                expect(
                    stateVariables[await resolvePathToNodeIdx("g2")]
                        .activeChildren[0].componentIdx,
                ).eq(await resolvePathToNodeIdx("g2.P"));
                expect(
                    stateVariables[await resolvePathToNodeIdx("g2")]
                        .activeChildren[1].componentIdx,
                ).eq(await resolvePathToNodeIdx("g2.Q"));
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("g2.P")
                    ].stateValues.xs.map((x) => x.tree),
                ).eqls(P);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("g2.Q")
                    ].stateValues.xs.map((x) => x.tree),
                ).eqls(Q);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("Pa")
                    ].stateValues.xs.map((x) => x.tree),
                ).eqls(P);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("Pb")
                    ].stateValues.xs.map((x) => x.tree),
                ).eqls(P);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("Qa")
                    ].stateValues.xs.map((x) => x.tree),
                ).eqls(Q);
            }

            let P = [5, 6],
                Q = [7, 8];

            await check_items(P, Q);

            // move points

            P = [10, 9];
            Q = [8, 4];
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("cc.g1.P"),
                x: P[0],
                y: P[1],
                core,
            });
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g2.Q"),
                x: Q[0],
                y: Q[1],
                core,
            });

            await check_items(P, Q);

            // switch to second option from conditional content
            P = [3, 4];
            Q = [7, 8];
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            await check_items(P, Q);

            // move new points
            P = [6, 1];
            Q = [9, 3];
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("cc.g1.P"),
                x: P[0],
                y: P[1],
                core,
            });
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g2.Q"),
                x: Q[0],
                y: Q[1],
                core,
            });
            await check_items(P, Q);

            // switch back to first option from conditional content
            P = [5, 6];
            Q = [7, 8];
            await updateMathInputValue({
                latex: "0",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
        },
    );

    it(
        "add children to extend with prop and propIndex",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="ind" prefill="1" />

    <graph>
      <rectangle name="rect" width="4" height="6" center="(3,5)"/>
      <point extend="$rect.vertices[$ind]" name="P">
        <label><m>V_$ind</m></label>
      </point>
    </graph>

    <p>P: <point name="Pa" extend="$P" /></p>
    <p>label of P: <label extend="$P.label" name="l" /></p>


    `,
            });

            async function check_items(ind: number) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                if (ind === 1) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx("Pa")]
                            .stateValues.coords.tree,
                    ).eqls(["vector", 1, 2]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx("l")]
                            .stateValues.value,
                    ).eq("\\(V_ 1\\)");
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx("P")
                        ].stateValues.xs.map((x) => x.tree),
                    ).eqls([1, 2]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx("P")]
                            .stateValues.label,
                    ).eq("\\(V_ 1\\)");
                } else if (ind === 2) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx("Pa")]
                            .stateValues.coords.tree,
                    ).eqls(["vector", 5, 2]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx("l")]
                            .stateValues.value,
                    ).eq("\\(V_ 2\\)");
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx("P")
                        ].stateValues.xs.map((x) => x.tree),
                    ).eqls([5, 2]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx("P")]
                            .stateValues.label,
                    ).eq("\\(V_ 2\\)");
                } else if (ind === 3) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx("Pa")]
                            .stateValues.coords.tree,
                    ).eqls(["vector", 5, 8]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx("l")]
                            .stateValues.value,
                    ).eq("\\(V_ 3\\)");
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx("P")
                        ].stateValues.xs.map((x) => x.tree),
                    ).eqls([5, 8]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx("P")]
                            .stateValues.label,
                    ).eq("\\(V_ 3\\)");
                } else {
                    // The index names nothing, so `P` is missing, without its
                    // own label (VALUES-1.2).
                    expect(
                        stateVariables[await resolvePathToNodeIdx("P")]
                            .stateValues.valueMissing,
                    ).eq(true);
                    expect(
                        stateVariables[await resolvePathToNodeIdx("Pa")]
                            .stateValues.coords.tree,
                    ).eqls(["vector", 0, 0]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx("l")]
                            .stateValues.value,
                    ).eq("");
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx("P")
                        ].stateValues.xs.map((x) => x.tree),
                    ).eqls([0, 0]);
                    expect(
                        stateVariables[await resolvePathToNodeIdx("P")]
                            .stateValues.label,
                    ).eq("");
                }
            }

            await check_items(1);

            // change to vertex 2
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("ind"),
                core,
            });
            await check_items(2);

            // invalid vertex
            await updateMathInputValue({
                latex: "",
                componentIdx: await resolvePathToNodeIdx("ind"),
                core,
            });
            await check_items(0);

            // change to vertex 3
            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("ind"),
                core,
            });
            await check_items(3);
        },
    );

    it(
        "dot and array notation (DIAGNOSTICS-2.1)",
        { tags: [...principle("DIAGNOSTICS-2.1"), "changed"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P">(2,3)</point>
    </graph>
    
    <p name="p1">P: $P</p>
    <p name="p2">x of P: $P[1]</p>
    <p name="p3">y of P: $P[2]</p>
    <p name="p4">P.: $P.</p>
    <p name="p5">P.1: $P.1</p>
    <p name="p6">x of P: $P.x</p>
    <p name="p7">y of P: $P.y</p>
    <p name="p8">nothing: $P._x</p>
    <p name="p9">x of P: $P.xs[1]</p>
    <p name="p10">y of P: $P.xs[2]</p>
    <p name="p11">nothing: $P.xs[3]</p>
    
    
    <p name="p12">P: $(P)</p>
    <p name="p13">(P).x: $(P).x</p>
    <p name="p14">no match: $(P.)</p>
    <p name="p15">nothing: $(P.1)</p>
    <p name="p16">x of P: $(P.x)</p>
    <p name="p17">y of P: $(P.y)</p>
    <p name="p18">x of P: $(P.xs[1])</p>
    <p name="p19">y of P: $(P.xs[2])</p>

    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .text,
            ).eq("P: (2, 3)");
            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .text,
            ).eq("x of P: 2");
            expect(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .text,
            ).eq("y of P: 3");
            expect(
                stateVariables[await resolvePathToNodeIdx("p4")].stateValues
                    .text,
            ).eq("P.: (2, 3).");
            expect(
                stateVariables[await resolvePathToNodeIdx("p5")].stateValues
                    .text,
            ).eq("P.1: (2, 3).1");
            expect(
                stateVariables[await resolvePathToNodeIdx("p6")].stateValues
                    .text,
            ).eq("x of P: 2");
            expect(
                stateVariables[await resolvePathToNodeIdx("p7")].stateValues
                    .text,
            ).eq("y of P: 3");
            // a property a point doesn't have: the error, in its place (DIAGNOSTICS-2.7)
            expect(
                stateVariables[await resolvePathToNodeIdx("p8")].stateValues
                    .text,
            ).eq("nothing: ");
            expect(
                stateVariables[await resolvePathToNodeIdx("p9")].stateValues
                    .text,
            ).eq("x of P: 2");
            expect(
                stateVariables[await resolvePathToNodeIdx("p10")].stateValues
                    .text,
            ).eq("y of P: 3");
            expect(
                stateVariables[await resolvePathToNodeIdx("p11")].stateValues
                    .text,
            ).eq("nothing: ＿");

            expect(
                stateVariables[await resolvePathToNodeIdx("p12")].stateValues
                    .text,
            ).eq("P: (2, 3)");
            expect(
                stateVariables[await resolvePathToNodeIdx("p13")].stateValues
                    .text,
            ).eq("(P).x: (2, 3).x");
            expect(
                stateVariables[await resolvePathToNodeIdx("p14")].stateValues
                    .text,
            ).eq("no match: $(P.)");
            expect(
                stateVariables[await resolvePathToNodeIdx("p15")].stateValues
                    .text,
            ).eq("nothing: ");
            expect(
                stateVariables[await resolvePathToNodeIdx("p16")].stateValues
                    .text,
            ).eq("x of P: 2");
            expect(
                stateVariables[await resolvePathToNodeIdx("p17")].stateValues
                    .text,
            ).eq("y of P: 3");
            expect(
                stateVariables[await resolvePathToNodeIdx("p18")].stateValues
                    .text,
            ).eq("x of P: 2");
            expect(
                stateVariables[await resolvePathToNodeIdx("p19")].stateValues
                    .text,
            ).eq("y of P: 3");
        },
    );

    it(
        "dot and array notation, chaining, references (PROPERTIES-1.1, PROPERTIES-1.3, NAMES-1.3, LISTS-2.3)",
        {
            tags: [
                ...principle(
                    "PROPERTIES-1.1",
                    "PROPERTIES-1.3",
                    "NAMES-1.3",
                    "LISTS-2.3",
                ),
                "changed",
            ],
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph size="small">
      <line name="l" through="(2/3,3) (5,6)" displayDigits="2" />
    </graph>
    
    <setup>
        <pointList name="pl" extend="$l.points" />
    </setup>

    <p name="p1">$pl.coords</p>
    <p name="p2">$pl.x</p>
    <p name="p3">$pl.y</p>
    <p name="p4">$pl.bad</p>
    <p name="p5">$pl.xs[1]</p>
    <p name="p6">$pl.xs[2]</p>
    <p name="p7">$pl.xs[3]</p>

    <p name="p8">$l.points[1].coords</p>
    <p name="p9">$l.points[1].x</p>
    <p name="p10">$l.points[1].y</p>
    <p name="p11">$l.points[1].bad</p>
    <p name="p12">$l.points[1].xs[1]</p>
    <p name="p13">$l.points[1].xs[2]</p>
    <p name="p14">$l.points[1].xs[3]</p>

    <p name="p15">$l.points[2].coords</p>
    <p name="p16">$l.points[2].x</p>
    <p name="p17">$l.points[2].y</p>
    <p name="p18">$l.points[2].bad</p>
    <p name="p19">$l.points[2].xs[1]</p>
    <p name="p20">$l.points[2].xs[2]</p>
    <p name="p21">$l.points[2].xs[3]</p>

    <p name="p22">$l.points[3].coords</p>
    <p name="p23">$l.points[3].x</p>
    <p name="p24">$l.points[3].y</p>
    <p name="p25">$l.points[3].bad</p>
    <p name="p26">$l.points[3].xs[1]</p>
    <p name="p27">$l.points[3].xs[2]</p>
    <p name="p28">$l.points[3].xs[3]</p>

    <p name="p29">$l.points.coords.latex</p>
    <p name="p30">$l.points.x.latex</p>
    <p name="p31">$l.points.y.latex</p>
    <p name="p32">$l.points.bad.latex</p>
    <p name="p33">$l.points.xs[1].latex</p>
    <p name="p34">$l.points.xs[2].latex</p>
    <p name="p35">$l.points.xs[3].latex</p>
    
    <p name="p36">$l.points[1].coords.latex</p>
    <p name="p37">$l.points[1].x.latex</p>
    <p name="p38">$l.points[1].y.latex</p>
    <p name="p39">$l.points[1].bad.latex</p>
    <p name="p40">$l.points[1].xs[1].latex</p>
    <p name="p41">$l.points[1].xs[2].latex</p>
    <p name="p42">$l.points[1].xs[3].latex</p>

    <p name="p43">$l.points[1][1]</p>
    <p name="p44">$l.points[1][2]</p>
    <p name="p45">$l.points[2][1]</p>
    <p name="p46">$l.points[2][2]</p>
    <p name="p47">$l.points[0][1]</p>
    <p name="p48">$l.points[1][0]</p>
    <p name="p49">$l.points[1][3]</p>
    <p name="p50">$l.points[3][1]</p>
    
    `,
            });

            async function check_items({
                P11,
                P12,
                P21,
                P22,
                P11latex,
            }: {
                P11: string;
                P12: string;
                P21: string;
                P22: string;
                P11latex?: string;
            }) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                // A property after the point list is the list's own (LISTS-2.3), so
                // a point's property after it names nothing, a blank (it was
                // each point's): `$pl.coords`, `$pl.x`, `$pl.y`, `$pl.xs[1]`, …
                for (const name of ["p1", "p2", "p3", "p4", "p5", "p6", "p7"]) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.text,
                        name,
                    ).eq(`＿`);
                }

                expect(
                    stateVariables[await resolvePathToNodeIdx("p8")].stateValues
                        .text,
                ).eq(`(${P11}, ${P12})`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p9")].stateValues
                        .text,
                ).eq(`${P11}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p10")]
                        .stateValues.text,
                ).eq(`${P12}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p11")]
                        .stateValues.text,
                ).eq(`＿`);

                expect(
                    stateVariables[await resolvePathToNodeIdx("p12")]
                        .stateValues.text,
                ).eq(`${P11}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p13")]
                        .stateValues.text,
                ).eq(`${P12}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p14")]
                        .stateValues.text,
                ).eq(`＿`);

                expect(
                    stateVariables[await resolvePathToNodeIdx("p15")]
                        .stateValues.text,
                ).eq(`(${P21}, ${P22})`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p16")]
                        .stateValues.text,
                ).eq(`${P21}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p17")]
                        .stateValues.text,
                ).eq(`${P22}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p18")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p19")]
                        .stateValues.text,
                ).eq(`${P21}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p20")]
                        .stateValues.text,
                ).eq(`${P22}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p21")]
                        .stateValues.text,
                ).eq(`＿`);

                expect(
                    stateVariables[await resolvePathToNodeIdx("p22")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p23")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p24")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p25")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p26")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p27")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p28")]
                        .stateValues.text,
                ).eq(`＿`);

                // A property after the points of `l` is the list's own (LISTS-2.3),
                // so a point's property after it names nothing, as does what
                // follows it: `$l.points.coords.latex`, `$l.points.x.latex`, …
                for (const name of [
                    "p29",
                    "p30",
                    "p31",
                    "p32",
                    "p33",
                    "p34",
                    "p35",
                ]) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.text,
                        name,
                    ).eq(`＿`);
                }

                // A property after a point's property is the value's (PROPERTIES-1.3)
                expect(
                    cleanLatex(
                        stateVariables[await resolvePathToNodeIdx("p36")]
                            .stateValues.text,
                    ),
                ).eq(`(${P11latex || P11},${P12})`);
                expect(
                    cleanLatex(
                        stateVariables[await resolvePathToNodeIdx("p37")]
                            .stateValues.text,
                    ),
                ).eq(`${P11latex || P11}`);
                expect(
                    cleanLatex(
                        stateVariables[await resolvePathToNodeIdx("p38")]
                            .stateValues.text,
                    ),
                ).eq(`${P12}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p39")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    cleanLatex(
                        stateVariables[await resolvePathToNodeIdx("p40")]
                            .stateValues.text,
                    ),
                ).eq(`${P11latex || P11}`);
                expect(
                    cleanLatex(
                        stateVariables[await resolvePathToNodeIdx("p41")]
                            .stateValues.text,
                    ),
                ).eq(`${P12}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p42")]
                        .stateValues.text,
                ).eq(`＿`);

                expect(
                    stateVariables[await resolvePathToNodeIdx("p43")]
                        .stateValues.text,
                ).eq(`${P11}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p44")]
                        .stateValues.text,
                ).eq(`${P12}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p45")]
                        .stateValues.text,
                ).eq(`${P21}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p46")]
                        .stateValues.text,
                ).eq(`${P22}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p47")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p48")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p49")]
                        .stateValues.text,
                ).eq(`＿`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p50")]
                        .stateValues.text,
                ).eq(`＿`);
            }

            await check_items({
                P11: "2/3",
                P12: "3",
                P21: "5",
                P22: "6",
                P11latex: "\\frac{2}{3}",
            });

            // move points

            await moveLine({
                componentIdx: await resolvePathToNodeIdx("l"),
                point1coords: [7, 8],
                point2coords: [9, 0],
                core,
            });

            await check_items({
                P11: "7",
                P12: "8",
                P21: "9",
                P22: "0",
            });
        },
    );

    // TODO: convert this to extend?
    // Many won't work yet due, as we've lost some features as noted in the previous test
    it.skip("dot and array notation, chaining, specify attributes, macros", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph size="small">
      <line name="l" through="(3.92639372,9.8293629453) (0.9060742037,32.93520806203104)" displayDigits="2" />
    </graph>
    
    <p name="p1">$l.points.coords</p>
    <p name="p2">$l.points.x</p>
    <p name="p3">$l.points.y</p>
    <p name="p4">$l.points.bad</p>
    <p name="p5">$l.points.xs[1]</p>
    <p name="p6">$l.points.xs[2]</p>
    <p name="p7">$l.points.xs[3]</p>

    <p name="p8">$(l.points.coords{displayDecimals="4"})</p>
    <p name="p9">$(l.points.x{displayDecimals="4"})</p>
    <p name="p10">$(l.points.y{displayDecimals="4"})</p>
    <p name="p11">$(l.points.bad{displayDecimals="4"})</p>
    <p name="p12">$(l.points.xs[1]{displayDecimals="4"})</p>
    <p name="p13">$(l.points.xs[2]{displayDecimals="4"})</p>
    <p name="p14">$(l.points.xs[3]{displayDecimals="4"})</p>

    <p name="p15">$(l.points[1].coords{displayDecimals="4"})</p>
    <p name="p16">$(l.points[1].x{displayDecimals="4"})</p>
    <p name="p17">$(l.points[1].y{displayDecimals="4"})</p>
    <p name="p18">$(l.points[1].bad{displayDecimals="4"})</p>
    <p name="p19">$(l.points[1].xs[1]{displayDecimals="4"})</p>
    <p name="p20">$(l.points[1].xs[2]{displayDecimals="4"})</p>
    <p name="p21">$(l.points[1].xs[3]{displayDecimals="4"})</p>

    <p name="p22">$l.points.coords{displayDecimals="4"}</p>
    <p name="p23">$l.points{displayDecimals="4"}.x</p>
    <p name="p24">$l{displayDecimals="4"}.points.y</p>
    <p name="p25">$l.points.bad{displayDecimals="4"}</p>
    <p name="p26">$l.points.xs[1]{displayDecimals="4"}</p>
    <p name="p27">$l.points{displayDecimals="4"}.xs[2]</p>
    <p name="p28">$l{displayDecimals="4"}.points.xs[3]</p>

    <p name="p29">$l.points[1].coords{displayDecimals="4"}</p>
    <p name="p30">$l.points[1]{displayDecimals="4"}.x</p>
    <p name="p31">$l{displayDecimals="4"}.points[1].y</p>
    <p name="p32">$l.points[1].bad{displayDecimals="4"}</p>
    <p name="p33">$l.points[1].xs[1]{displayDecimals="4"}</p>
    <p name="p34">$l.points[1]{displayDecimals="4"}.xs[2]</p>
    <p name="p35">$l{displayDecimals="4"}.points[1].xs[3]</p>

    <p name="p36">$l{displayDecimals="4"}.latex</p>
    <p name="p37">$(l{displayDigits="3"}.points{displayDecimals="4"})</p>
    <p name="p38">$(l{displayDigits="3"}.points[1]{displayDecimals="4"})</p>
    
    `,
        });

        function round({
            val,
            digits,
            decimals,
        }: {
            val: number;
            digits?: number;
            decimals?: number;
        }) {
            return me.round_numbers_to_precision_plus_decimals(
                val,
                digits === undefined ? 0 : digits,
                decimals === undefined ? -Infinity : decimals,
            ).tree;
        }

        let P11 = 3.92639372,
            P12 = 9.8293629453,
            P21 = 0.9060742037,
            P22 = 32.93520806203104;

        let P11Dig2 = round({ val: P11, digits: 2 });
        let P12Dig2 = round({ val: P12, digits: 2 });
        let P21Dig2 = round({ val: P21, digits: 2 });
        let P22Dig2 = round({ val: P22, digits: 2 });

        let P11Dec4 = round({ val: P11, decimals: 4 });
        let P12Dec4 = round({ val: P12, decimals: 4 });
        let P21Dec4 = round({ val: P21, decimals: 4 });
        let P22Dec4 = round({ val: P22, decimals: 4 });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq(`(${P11Dig2}, ${P12Dig2}), (${P21Dig2}, ${P22Dig2})`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq(`${P11Dig2}, ${P21Dig2}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq(`${P12Dig2}, ${P22Dig2}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p4")].stateValues.text,
        ).eq(``);
        expect(
            stateVariables[await resolvePathToNodeIdx("p5")].stateValues.text,
        ).eq(`${P11Dig2}, ${P21Dig2}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p6")].stateValues.text,
        ).eq(`${P12Dig2}, ${P22Dig2}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p7")].stateValues.text,
        ).eq(``);

        expect(
            stateVariables[await resolvePathToNodeIdx("p8")].stateValues.text,
        ).eq(`(${P11Dec4}, ${P12Dec4}), (${P21Dec4}, ${P22Dec4})`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p9")].stateValues.text,
        ).eq(`${P11Dec4}, ${P21Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p10")].stateValues.text,
        ).eq(`${P12Dec4}, ${P22Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p11")].stateValues.text,
        ).eq(``);
        expect(
            stateVariables[await resolvePathToNodeIdx("p12")].stateValues.text,
        ).eq(`${P11Dec4}, ${P21Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p13")].stateValues.text,
        ).eq(`${P12Dec4}, ${P22Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p14")].stateValues.text,
        ).eq(``);

        expect(
            stateVariables[await resolvePathToNodeIdx("p15")].stateValues.text,
        ).eq(`(${P11Dec4}, ${P12Dec4})`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p16")].stateValues.text,
        ).eq(`${P11Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p17")].stateValues.text,
        ).eq(`${P12Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p18")].stateValues.text,
        ).eq(``);
        expect(
            stateVariables[await resolvePathToNodeIdx("p19")].stateValues.text,
        ).eq(`${P11Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p20")].stateValues.text,
        ).eq(`${P12Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p21")].stateValues.text,
        ).eq(``);

        expect(
            stateVariables[await resolvePathToNodeIdx("p22")].stateValues.text,
        ).eq(`(${P11Dec4}, ${P12Dec4}), (${P21Dec4}, ${P22Dec4})`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p23")].stateValues.text,
        ).eq(`${P11Dec4}, ${P21Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p24")].stateValues.text,
        ).eq(`${P12Dec4}, ${P22Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p25")].stateValues.text,
        ).eq(``);
        expect(
            stateVariables[await resolvePathToNodeIdx("p26")].stateValues.text,
        ).eq(`${P11Dec4}, ${P21Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p27")].stateValues.text,
        ).eq(`${P12Dec4}, ${P22Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p28")].stateValues.text,
        ).eq(``);

        expect(
            stateVariables[await resolvePathToNodeIdx("p29")].stateValues.text,
        ).eq(`(${P11Dec4}, ${P12Dec4})`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p30")].stateValues.text,
        ).eq(`${P11Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p31")].stateValues.text,
        ).eq(`${P12Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p32")].stateValues.text,
        ).eq(``);
        expect(
            stateVariables[await resolvePathToNodeIdx("p33")].stateValues.text,
        ).eq(`${P11Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p34")].stateValues.text,
        ).eq(`${P12Dec4}`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p35")].stateValues.text,
        ).eq(``);

        expect(
            stateVariables[await resolvePathToNodeIdx("p36")].stateValues.text,
        ).eq("0 = -23.1058 x - 3.0203 y + 120.4105");

        expect(
            stateVariables[await resolvePathToNodeIdx("p37")].stateValues.text,
        ).eq(`(${P11Dec4}, ${P12Dec4}), (${P21Dec4}, ${P22Dec4})`);
        expect(
            stateVariables[await resolvePathToNodeIdx("p38")].stateValues.text,
        ).eq(`(${P11Dec4}, ${P12Dec4})`);
    });

    // TODO: convert this into extend, though many after restoring functionality lost that's mentioned above
    it.skip("dot and array notation, chaining, copy source, change type", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph size="small">
      <line name="l" through="(2/3,3/4) (5/8,6/10)" displayDigits="2" />
    </graph>
    
    <p name="p1"><asList><copy source="l.points.coords" createComponentOfType="math" numComponents="2" /></asList></p>
    <p name="p2"><asList><copy source="l.points.x" createComponentOfType="number" numComponents="2" /></asList></p>
    <p name="p3"><asList><copy source="l.points.y" createComponentOfType="number" numComponents="2" /></asList></p>
    <p name="p4"><asList><copy source="l.points.bad" createComponentOfType="number" numComponents="2" /></asList></p>
    <p name="p5"><asList><copy source="l.points.xs[1]" createComponentOfType="number" numComponents="2" /></asList></p>
    <p name="p6"><asList><copy source="l.points.xs[2]" createComponentOfType="number" numComponents="2" /></asList></p>
    <p name="p7"><asList><copy source="l.points.xs[3]" createComponentOfType="number" numComponents="2" /></asList></p>

    <p name="p8"><math extend="$l.points[1].coords" /></p>
    <p name="p9"><number extend="$l.points[1].x" /></p>
    <p name="p10"><number extend="$l.points[1].y" /></p>
    <p name="p11"><number extend="$l.points[1].bad" /></p>
    <p name="p12"><number extend="$l.points[1].xs[1]" /></p>
    <p name="p13"><number extend="$l.points[1].xs[2]" /></p>
    <p name="p14"><number extend="$l.points[1].xs[3]" /></p>

    <p name="p15"><math extend="$l.points[2].coords" /></p>
    <p name="p16"><number extend="$l.points[2].x" /></p>
    <p name="p17"><number extend="$l.points[2].y" /></p>
    <p name="p18"><number extend="$l.points[2].bad" /></p>
    <p name="p19"><number extend="$l.points[2].xs[1]" /></p>
    <p name="p20"><number extend="$l.points[2].xs[2]" /></p>
    <p name="p21"><number extend="$l.points[2].xs[3]" /></p>

    <p name="p22"><math extend="$l.points[3].coords" /></p>
    <p name="p23"><number extend="$l.points[3].x" /></p>
    <p name="p24"><number extend="$l.points[3].y" /></p>
    <p name="p25"><number extend="$l.points[3].bad" /></p>
    <p name="p26"><number extend="$l.points[3].xs[1]" /></p>
    <p name="p27"><number extend="$l.points[3].xs[2]" /></p>
    <p name="p28"><number extend="$l.points[3].xs[3]" /></p>

    <p name="p29"><asList><copy source="l.points.coords.latex" createComponentOfType="text" numComponents="2" /></asList></p>
    <p name="p30"><asList><copy source="l.points.x.latex" createComponentOfType="text" numComponents="2" /></asList></p>
    <p name="p31"><asList><copy source="l.points.y.latex" createComponentOfType="text" numComponents="2" /></asList></p>
    <p name="p32"><asList><copy source="l.points.bad.latex" createComponentOfType="text" numComponents="2" /></asList></p>
    <p name="p33"><asList><copy source="l.points.xs[1].latex" createComponentOfType="text" numComponents="2" /></asList></p>
    <p name="p34"><asList><copy source="l.points.xs[2].latex" createComponentOfType="text" numComponents="2" /></asList></p>
    <p name="p35"><asList><copy source="l.points.xs[3].latex" createComponentOfType="text" numComponents="2" /></asList></p>
    
    <p name="p36"><text extend="$l.points[1].coords.latex" /></p>
    <p name="p37"><text extend="$l.points[1].x.latex" /></p>
    <p name="p38"><text extend="$l.points[1].y.latex" /></p>
    <p name="p39"><text extend="$l.points[1].bad.latex" /></p>
    <p name="p40"><text extend="$l.points[1].xs[1].latex" /></p>
    <p name="p41"><text extend="$l.points[1].xs[2].latex" /></p>
    <p name="p42"><text extend="$l.points[1].xs[3].latex" /></p>
    
    <p name="p43"><number extend="$l.points[1][1]" /></p>
    <p name="p44"><number extend="$l.points[1][2]" /></p>
    <p name="p45"><number extend="$l.points[2][1]" /></p>
    <p name="p46"><number extend="$l.points[2][2]" /></p>
    <p name="p47"><number extend="$l.points[0][1]" /></p>
    <p name="p48"><number extend="$l.points[1][0]" /></p>
    <p name="p49"><number extend="$l.points[1][3]" /></p>
    <p name="p50"><number extend="$l.points[3][1]" /></p>
    `,
        });

        async function check_items({
            P11,
            P12,
            P21,
            P22,
            P11latex,
            P12latex,
            P21latex,
            P22latex,
            P11string,
            P12string,
            P21string,
            P22string,
        }: {
            P11: number;
            P12: number;
            P21: number;
            P22: number;
            P11latex?: string;
            P12latex?: string;
            P21latex?: string;
            P22latex?: string;
            P11string?: string;
            P12string?: string;
            P21string?: string;
            P22string?: string;
        }) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .text,
            ).eq(
                `(${P11string || P11}, ${P12string || P12}), (${P21string || P21}, ${P22string || P22})`,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .text,
            ).eq(`${P11}, ${P21}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .text,
            ).eq(`${P12}, ${P22}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p4")].stateValues
                    .text,
            ).eq(`NaN, NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p5")].stateValues
                    .text,
            ).eq(`${P11}, ${P21}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p6")].stateValues
                    .text,
            ).eq(`${P12}, ${P22}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p7")].stateValues
                    .text,
            ).eq(`NaN, NaN`);

            expect(
                stateVariables[await resolvePathToNodeIdx("p8")].stateValues
                    .text,
            ).eq(`(${P11string || P11}, ${P12string || P12})`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p9")].stateValues
                    .text,
            ).eq(`${P11}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p10")].stateValues
                    .text,
            ).eq(`${P12}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p11")].stateValues
                    .text,
            ).eq(`NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p12")].stateValues
                    .text,
            ).eq(`${P11}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p13")].stateValues
                    .text,
            ).eq(`${P12}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p14")].stateValues
                    .text,
            ).eq(`NaN`);

            expect(
                stateVariables[await resolvePathToNodeIdx("p15")].stateValues
                    .text,
            ).eq(`(${P21string || P21}, ${P22string || P22})`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p16")].stateValues
                    .text,
            ).eq(`${P21}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p17")].stateValues
                    .text,
            ).eq(`${P22}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p18")].stateValues
                    .text,
            ).eq(`NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p19")].stateValues
                    .text,
            ).eq(`${P21}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p20")].stateValues
                    .text,
            ).eq(`${P22}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p21")].stateValues
                    .text,
            ).eq(`NaN`);

            expect(
                stateVariables[await resolvePathToNodeIdx("p22")].stateValues
                    .text,
            ).eq(`\uff3f`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p23")].stateValues
                    .text,
            ).eq(`NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p24")].stateValues
                    .text,
            ).eq(`NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p25")].stateValues
                    .text,
            ).eq(`NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p26")].stateValues
                    .text,
            ).eq(`NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p27")].stateValues
                    .text,
            ).eq(`NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p28")].stateValues
                    .text,
            ).eq(`NaN`);

            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p29")]
                        .stateValues.text,
                ),
            ).eq(
                `(${P11latex || P11},${P12latex || P12}),(${P21latex || P21},${P22latex || P22})`,
            );
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p30")]
                        .stateValues.text,
                ),
            ).eq(`${P11latex || P11},${P21latex || P21}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p31")]
                        .stateValues.text,
                ),
            ).eq(`${P12latex || P12},${P22latex || P22}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p32")]
                        .stateValues.text,
                ),
            ).eq(``);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p33")]
                        .stateValues.text,
                ),
            ).eq(`${P11latex || P11},${P21latex || P21}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p34")]
                        .stateValues.text,
                ),
            ).eq(`${P12latex || P12},${P22latex || P22}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p35")]
                        .stateValues.text,
                ),
            ).eq(``);

            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p36")]
                        .stateValues.text,
                ),
            ).eq(`(${P11latex || P11},${P12latex || P12})`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p37")]
                        .stateValues.text,
                ),
            ).eq(`${P11latex || P11}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p38")]
                        .stateValues.text,
                ),
            ).eq(`${P12latex || P12}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p39")]
                        .stateValues.text,
                ),
            ).eq(``);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p40")]
                        .stateValues.text,
                ),
            ).eq(`${P11latex || P11}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p41")]
                        .stateValues.text,
                ),
            ).eq(`${P12latex || P12}`);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("p42")]
                        .stateValues.text,
                ),
            ).eq(``);

            expect(
                stateVariables[await resolvePathToNodeIdx("p43")].stateValues
                    .text,
            ).eq(`${P11}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p44")].stateValues
                    .text,
            ).eq(`${P12}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p45")].stateValues
                    .text,
            ).eq(`${P21}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p46")].stateValues
                    .text,
            ).eq(`${P22}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p47")].stateValues
                    .text,
            ).eq(`NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p48")].stateValues
                    .text,
            ).eq(`NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p49")].stateValues
                    .text,
            ).eq(`NaN`);
            expect(
                stateVariables[await resolvePathToNodeIdx("p50")].stateValues
                    .text,
            ).eq(`NaN`);
        }

        await check_items({
            P11: 0.67,
            P12: 0.75,
            P21: 0.63,
            P22: 0.6,
            P11latex: "\\frac{2}{3}",
            P12latex: "\\frac{3}{4}",
            P21latex: "\\frac{5}{8}",
            P22latex: "\\frac{3}{5}",
            P11string: "2/3",
            P12string: "3/4",
            P21string: "5/8",
            P22string: "3/5",
        });

        // move points
        await moveLine({
            componentIdx: await resolvePathToNodeIdx("l"),
            point1coords: [7, 8],
            point2coords: [9, 0],
            core,
        });

        await check_items({
            P11: 7,
            P12: 8,
            P21: 9,
            P22: 0,
        });
    });

    // TODO: convert this once functionality is restored
    it.skip("dot and array notation, multidimensional, dynamic", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph size="small">
      <line through="(1,2) (3,4)" />
      <line through="(5,7) (9,6)" />
    </graph>

    <graph size="small">
      <collect name="col" componentTypes="line" source="_graph1" />
    </graph>

    <p>Line number: <mathInput name="ln" prefill="1" /></p>
    <p>Point number: <mathInput name="pn" prefill="1" /></p>
    <p>Coordinate number: <mathInput name="cn" prefill="1" /></p>

    
    <p name="p1">$col[$ln].points[$pn][$cn]</p>
    <p name="p2"><copy source="col[$ln].points[$pn][$cn]" /></p>
    <p name="p3">$col[$ln].points[$pn].xs[$cn]</p>
    <p name="p4"><copy source="col[$ln].points[$pn].xs[$cn]" /></p>
    
    `,
        });

        async function check_items({
            ln,
            pn,
            cn,
        }: {
            ln: number;
            pn: number;
            cn: number;
        }) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            let values = [
                [
                    [1, 2],
                    [3, 4],
                ],
                [
                    [5, 7],
                    [9, 6],
                ],
            ];

            let val = values[ln - 1]?.[pn - 1]?.[cn - 1];

            if (val !== undefined) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                        .text,
                ).eq(`${val}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                        .text,
                ).eq(`${val}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                        .text,
                ).eq(`${val}`);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p4")].stateValues
                        .text,
                ).eq(`${val}`);
            } else {
                expect(
                    stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                        .text,
                ).eq("");
                expect(
                    stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                        .text,
                ).eq("");
                expect(
                    stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                        .text,
                ).eq("");
                expect(
                    stateVariables[await resolvePathToNodeIdx("p4")].stateValues
                        .text,
                ).eq("");
            }
        }

        await check_items({ ln: 1, pn: 1, cn: 1 });

        await updateMathInputValue({
            latex: "",
            componentIdx: await resolvePathToNodeIdx("ln"),
            core,
        });
        await check_items({ ln: 0, pn: 1, cn: 1 });

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("ln"),
            core,
        });
        await check_items({ ln: 2, pn: 1, cn: 1 });

        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("pn"),
            core,
        });
        await check_items({ ln: 2, pn: 0, cn: 1 });

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("pn"),
            core,
        });
        await check_items({ ln: 2, pn: 2, cn: 1 });

        await updateMathInputValue({
            latex: "",
            componentIdx: await resolvePathToNodeIdx("cn"),
            core,
        });
        await check_items({ ln: 2, pn: 2, cn: 0 });

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("cn"),
            core,
        });
        await check_items({ ln: 2, pn: 2, cn: 2 });
    });

    it(
        "dot and array notation, recurse to subnames of composite replacements (NAMES-1.3)",
        { tags: principle("NAMES-1.3") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p>n: <mathInput name="n" prefill="2" /></p>

    <repeatForSequence name="myRepeat" from="1" to="$n" valueName="v">
        <p>The line through 
          <m>P=<point name="P">($v+1,$v+2)</point></m> and <m>Q=<point name="Q">($v+4, $v-1)</point></m>
          is <line name="l" through="$P $Q" />.</p>
    </repeatForSequence>

    <p>Template number: <mathInput name="tn" prefill="1" /></p>
    <p>Point number: <mathInput name="pn" prefill="1" /></p>
    <p>Coordinate number: <mathInput name="cn" prefill="1" /></p>

    <p name="pt">The points from item $tn are: $myRepeat[$tn].P and $myRepeat[$tn].Q.</p>
    <p name="pp">Point $pn from the line in that item is: $myRepeat[$tn].l.points[$pn].</p>
    <p name="pc">Coordinate $cn from that point is $myRepeat[$tn].l.points[$pn].xs[$cn].</p>

    `,
            });

            let Pxs = [2, 3, 4, 5, 6];
            let Pys = [3, 4, 5, 6, 7];
            let Qxs = [5, 6, 7, 8, 9];
            let Qys = [0, 1, 2, 3, 4];

            async function check_items(n, tn, pn, cn) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                if (!(n >= 1 && tn <= n)) {
                    // the index names nothing, so each reference is a blank (VALUES-1.2)
                    expect(
                        stateVariables[await resolvePathToNodeIdx("pt")]
                            .stateValues.text,
                    ).contain("are: ＿ and ＿.");
                    expect(
                        stateVariables[await resolvePathToNodeIdx("pp")]
                            .stateValues.text,
                    ).contain("from the line in that item is: ＿.");
                    expect(
                        stateVariables[await resolvePathToNodeIdx("pc")]
                            .stateValues.text,
                    ).contain("from that point is ＿.");
                } else {
                    expect(
                        stateVariables[await resolvePathToNodeIdx("pt")]
                            .stateValues.text,
                    ).contain(
                        `are: (${Pxs[tn - 1]}, ${Pys[tn - 1]}) and (${Qxs[tn - 1]}, ${Qys[tn - 1]}).`,
                    );

                    if (pn === 1) {
                        expect(
                            stateVariables[await resolvePathToNodeIdx("pp")]
                                .stateValues.text,
                        ).contain(
                            `from the line in that item is: (${Pxs[tn - 1]}, ${Pys[tn - 1]}).`,
                        );

                        if (cn === 1) {
                            expect(
                                stateVariables[await resolvePathToNodeIdx("pc")]
                                    .stateValues.text,
                            ).contain(`from that point is ${Pxs[tn - 1]}.`);
                        } else if (cn === 2) {
                            expect(
                                stateVariables[await resolvePathToNodeIdx("pc")]
                                    .stateValues.text,
                            ).contain(`from that point is ${Pys[tn - 1]}.`);
                        } else {
                            expect(
                                stateVariables[await resolvePathToNodeIdx("pc")]
                                    .stateValues.text,
                            ).contain("from that point is ＿.");
                        }
                    } else if (pn === 2) {
                        expect(
                            stateVariables[await resolvePathToNodeIdx("pp")]
                                .stateValues.text,
                        ).contain(
                            `from the line in that item is: (${Qxs[tn - 1]}, ${Qys[tn - 1]}).`,
                        );

                        if (cn === 1) {
                            expect(
                                stateVariables[await resolvePathToNodeIdx("pc")]
                                    .stateValues.text,
                            ).contain(`from that point is ${Qxs[tn - 1]}.`);
                        } else if (cn === 2) {
                            expect(
                                stateVariables[await resolvePathToNodeIdx("pc")]
                                    .stateValues.text,
                            ).contain(`from that point is ${Qys[tn - 1]}.`);
                        } else {
                            expect(
                                stateVariables[await resolvePathToNodeIdx("pc")]
                                    .stateValues.text,
                            ).contain("from that point is ＿.");
                        }
                    } else {
                        expect(
                            stateVariables[await resolvePathToNodeIdx("pp")]
                                .stateValues.text,
                        ).contain("from the line in that item is: ＿.");
                        expect(
                            stateVariables[await resolvePathToNodeIdx("pc")]
                                .stateValues.text,
                        ).contain("from that point is ＿.");
                    }
                }
            }

            await check_items(2, 1, 1, 1);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("tn"),
                core,
            });
            await check_items(2, 2, 1, 1);

            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("tn"),
                core,
            });
            await check_items(2, 3, 1, 1);

            await updateMathInputValue({
                latex: "4",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            await check_items(4, 3, 1, 1);

            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("pn"),
                core,
            });
            await check_items(4, 3, 3, 1);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("pn"),
                core,
            });
            await check_items(4, 3, 2, 1);

            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("cn"),
                core,
            });
            await check_items(4, 3, 2, 3);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("cn"),
                core,
            });
            await check_items(4, 3, 2, 2);

            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            await check_items(3, 3, 2, 2);

            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            await check_items(1, 3, 2, 2);

            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("tn"),
                core,
            });
            await check_items(1, 1, 2, 2);
        },
    );

    it("dot notation from group, and an index into it naming nothing", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <group name="grp">
      <math name="ma">x</math>
      copied will be blank
      <text fixed name="te">hello</text>
      copied will also be blank
      <point name="po">(4,5)</point>
      <line through="(10,9) (9,8)" name="li" />
      <p name="pa">A <math name="m">y</math> and a <text name="t">word</text>.</p>
    </group>
    
    <p name="p1">the math: $grp.ma</p>
    <p name="p3">the text: $grp.te</p>
    <p name="p5">the point: $grp.po</p>
    <p name="p6">the point x: $grp.po.x</p>
    <p name="p7">the line: $grp.li</p>
    <p name="p8">the line, point 1: $grp.li.points[1]</p>
    <p name="p9">the line, point 2, y: $grp.li.points[2].y</p>
    <p name="p10">math from p: $grp.pa.m</p>
    <p name="p11">text from p: $grp.pa.t</p>
    <p name="p12">nothing: $grp[1]</p>
    <p name="p13">Prop fixed from group: $grp.fixed</p>
    <p name="p14">Prop x from group: $grp.x</p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("the math: x");
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq("the text: hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("p5")].stateValues.text,
        ).eq("the point: (4, 5)");
        expect(
            stateVariables[await resolvePathToNodeIdx("p6")].stateValues.text,
        ).eq("the point x: 4");
        expect(
            stateVariables[await resolvePathToNodeIdx("p7")].stateValues.text,
        ).eq("the line: 0 = x - y - 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("p8")].stateValues.text,
        ).eq("the line, point 1: (10, 9)");
        expect(
            stateVariables[await resolvePathToNodeIdx("p9")].stateValues.text,
        ).eq("the line, point 2, y: 8");
        expect(
            stateVariables[await resolvePathToNodeIdx("p10")].stateValues.text,
        ).eq("math from p: y");
        expect(
            stateVariables[await resolvePathToNodeIdx("p11")].stateValues.text,
        ).eq("text from p: word");
        // An index does not select a child of a group (NAMES-1.3)
        expect(
            stateVariables[await resolvePathToNodeIdx("p12")].stateValues.text,
        ).eq("nothing: ＿");
        expect(
            getDiagnosticsByType(core).warnings.map((w) => [
                w.code,
                w.args?.suggestion,
            ]),
        ).eqls([
            ["doenet-w0188", "$grp.ma"],
            // A property after a group of several names nothing, and the
            // warning names a child that has it (LISTS-2.4).
            ["doenet-w0193", "$grp.ma.x"],
        ]);
        // `fixed` is a setting of the group itself (LISTS-2.4, LISTS-2.3):
        // was each child's, `falsetruefalsefalsefalse`.
        expect(
            stateVariables[await resolvePathToNodeIdx("p13")].stateValues.text,
        ).eq("Prop fixed from group: false");
        expect(
            stateVariables[await resolvePathToNodeIdx("p14")].stateValues.text,
        ).eq("Prop x from group: ＿");
    });

    it(
        "implicitProp from an input",
        { tags: [...principle("REFERENCES-1.3"), "internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput prefill="x+x" name="mi" />

    <p name="pref1">$mi</p>
    <p name="pextend1"><math extend="$mi" /></p>
    <p name="pextend2"><math extend="$mi" simplify /></p>
    <p name="pextend3"><mathInput extend="$mi" /></p>

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let macrom1Name =
                stateVariables[await resolvePathToNodeIdx("pref1")]
                    .activeChildren[0].componentIdx;
            let extendm1Name =
                stateVariables[await resolvePathToNodeIdx("pextend1")]
                    .activeChildren[0].componentIdx;
            let extendm2Name =
                stateVariables[await resolvePathToNodeIdx("pextend2")]
                    .activeChildren[0].componentIdx;
            let extendmi3Name =
                stateVariables[await resolvePathToNodeIdx("pextend3")]
                    .activeChildren[0].componentIdx;

            // `$mi` in a paragraph is a value reference drawn as a math, and
            // so is the extend written out with nothing else on it
            expect(typeAsPresented(core, stateVariables, macrom1Name)).eq(
                "math",
            );
            expect(stateVariables[extendm1Name].componentType).eq("_ref");
            expect(typeAsPresented(core, stateVariables, extendm1Name)).eq(
                "math",
            );
            expect(stateVariables[extendm2Name].componentType).eq("math");
            expect(stateVariables[extendmi3Name].componentType).eq("mathInput");
            expect(stateVariables[macrom1Name].stateValues.value.tree).eqls([
                "+",
                "x",
                "x",
            ]);
            expect(stateVariables[extendm1Name].stateValues.value.tree).eqls([
                "+",
                "x",
                "x",
            ]);
            expect(stateVariables[extendm2Name].stateValues.value.tree).eqls([
                "*",
                2,
                "x",
            ]);
            expect(stateVariables[extendmi3Name].stateValues.value.tree).eqls([
                "+",
                "x",
                "x",
            ]);
        },
    );

    it(
        "implicitProp with same componentType depend on attributes",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <math name="m" simplify><math name="msub">x</math>+x</math>
    <math extend="$m" name="m1" />
    <math name="m2" extend="$m" simplify="false" />

    <math name="msub1" extend="$m1.msub" />
    <math name="msub2" extend="$m2.msub" />

    <p name="pmImplicit">$m</p>
    <p name="pmSubImplicit1">$m1.msub</p>
    <p name="pmSubImplicit2">$m2.msub</p>

    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .value.tree,
            ).eqls(["*", 2, "x"]);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                    .value.tree,
            ).eqls(["+", "x", "x"]);

            expect(
                stateVariables[await resolvePathToNodeIdx("msub1")].stateValues
                    .value.tree,
            ).eqls("x");
            expect(
                stateVariables[await resolvePathToNodeIdx("msub2")].stateValues
                    .value.tree,
            ).eqls("x");

            const mImplicit =
                stateVariables[await resolvePathToNodeIdx("pmImplicit")]
                    .activeChildren[0].componentIdx;
            const mSubImplicit1 =
                stateVariables[await resolvePathToNodeIdx("pmSubImplicit1")]
                    .activeChildren[0].componentIdx;
            const mSubImplicit2 =
                stateVariables[await resolvePathToNodeIdx("pmSubImplicit2")]
                    .activeChildren[0].componentIdx;
            expect(stateVariables[mImplicit].stateValues.value.tree).eqls([
                "*",
                2,
                "x",
            ]);
            expect(stateVariables[mSubImplicit1].stateValues.value.tree).eqls(
                "x",
            );
            expect(stateVariables[mSubImplicit2].stateValues.value.tree).eqls(
                "x",
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].activeChildren
                    .length,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].activeChildren
                    .length,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("msub1")]
                    .activeChildren.length,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("msub2")]
                    .activeChildren.length,
            ).eq(1);

            expect(stateVariables[mImplicit].activeChildren.length).eq(0);
            expect(stateVariables[mSubImplicit1].activeChildren.length).eq(0);
            expect(stateVariables[mSubImplicit2].activeChildren.length).eq(0);
        },
    );

    it(
        "references of composites ignore implicitProp",
        { tags: [...principle("REFERENCES-1.3"), "internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <group name="g">
      <mathInput prefill="x" />
      <mathInput prefill="y" />
    </group>

    <p><collect componentType="mathInput" from="$g" name="col" /></p>

    <p name="pRef">$col</p>

    <p name="pRef2">$g</p>

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let [refmi1Name, refmi2Name] = stateVariables[
                await resolvePathToNodeIdx("pRef")
            ].activeChildren.map((x) => x.componentIdx);
            let [refmi1Name2, refmi2Name2] = stateVariables[
                await resolvePathToNodeIdx("pRef2")
            ].activeChildren
                .filter((x) => x.componentIdx != null)
                .map((x) => x.componentIdx);

            expect(stateVariables[refmi1Name].componentType).eq("mathInput");
            expect(stateVariables[refmi2Name].componentType).eq("mathInput");
            expect(stateVariables[refmi1Name].stateValues.value.tree).eq("x");
            expect(stateVariables[refmi2Name].stateValues.value.tree).eq("y");
            expect(stateVariables[refmi1Name2].componentType).eq("mathInput");
            expect(stateVariables[refmi2Name2].componentType).eq("mathInput");
            expect(stateVariables[refmi1Name2].stateValues.value.tree).eq("x");
            expect(stateVariables[refmi2Name2].stateValues.value.tree).eq("y");
        },
    );

    it(
        "copies of composites with subnames do not ignore implicitProp",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <repeat name="repeat" for="x y" valueName="v">
      <mathInput name="mi" prefill="$v" />
    </repeat>

    <p name="pRef">$repeat</p>

    <p name="pRefInd">$repeat[1]$repeat[2]</p>

    <p name="pRefSubname">$repeat[1].mi$repeat[2].mi</p>

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let [refmi1Name, refmi2Name] = stateVariables[
                await resolvePathToNodeIdx("pRef")
            ].activeChildren.map((x) => x.componentIdx);
            let [refIndmi1Name, refIndmi2Name] = stateVariables[
                await resolvePathToNodeIdx("pRefInd")
            ].activeChildren.map((x) => x.componentIdx);
            let [refSubnamem1Name, refSubnamem2Name] = stateVariables[
                await resolvePathToNodeIdx("pRefSubname")
            ].activeChildren.map((x) => x.componentIdx);

            expect(stateVariables[refmi1Name].componentType).eq("mathInput");
            expect(stateVariables[refmi2Name].componentType).eq("mathInput");
            expect(stateVariables[refIndmi1Name].componentType).eq("mathInput");
            expect(stateVariables[refIndmi2Name].componentType).eq("mathInput");
            // `$repeat[1].mi` in a paragraph is a value reference drawn as a math
            expect(typeAsPresented(core, stateVariables, refSubnamem1Name)).eq(
                "math",
            );
            expect(typeAsPresented(core, stateVariables, refSubnamem2Name)).eq(
                "math",
            );
            expect(stateVariables[refmi1Name].stateValues.value.tree).eq("x");
            expect(stateVariables[refmi2Name].stateValues.value.tree).eq("y");
            expect(stateVariables[refIndmi1Name].stateValues.value.tree).eq(
                "x",
            );
            expect(stateVariables[refIndmi2Name].stateValues.value.tree).eq(
                "y",
            );
            expect(stateVariables[refSubnamem1Name].stateValues.value.tree).eq(
                "x",
            );
            expect(stateVariables[refSubnamem2Name].stateValues.value.tree).eq(
                "y",
            );
        },
    );

    it("asList when copy array prop", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <choiceInput name="ci">
      <choice>yes</choice>
      <choice>no</choice>
      <choice>maybe</choice>
    </choiceInput>

    <p name="default">Default: $ci.choiceTexts</p>
    <p name="nocommas">No commas: <textList extend="$ci.choiceTexts" asList="false" /></p>
    <p name="withcommas">With commas: <textList extend="$ci.choiceTexts" asList="true" /></p>
    <p name="default2" extend="$default" />
    <p name="nocommas2" extend="$nocommas" />
    <p name="withcommas2" extend="$withcommas" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("default")].stateValues
                .text,
        ).eq("Default: yes, no, maybe");
        expect(
            stateVariables[await resolvePathToNodeIdx("nocommas")].stateValues
                .text,
        ).eq("No commas: yesnomaybe");
        expect(
            stateVariables[await resolvePathToNodeIdx("withcommas")].stateValues
                .text,
        ).eq("With commas: yes, no, maybe");
        expect(
            stateVariables[await resolvePathToNodeIdx("default2")].stateValues
                .text,
        ).eq("Default: yes, no, maybe");
        expect(
            stateVariables[await resolvePathToNodeIdx("nocommas2")].stateValues
                .text,
        ).eq("No commas: yesnomaybe");
        expect(
            stateVariables[await resolvePathToNodeIdx("withcommas2")]
                .stateValues.text,
        ).eq("With commas: yes, no, maybe");
    });

    // TODO: restore this functionality?
    it.skip("asList when copy array prop, multiple stacked props", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <line name="l" through="(1,2) (3,4)" />

    <p name="default">Default: $l.points.x</p>
    <p name="nocommas">No commas: $l.points.x{asList="false"}</p>
    <p name="withcommas">With commas: $l.points.x{asList="true"}</p>
    <p name="default2" extend="$default" />
    <p name="nocommas2" extend="$nocommas" />
    <p name="withcommas2" extend="$withcommas" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("default")].stateValues
                .text,
        ).eq("Default: 1, 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("nocommas")].stateValues
                .text,
        ).eq("No commas: 13");
        expect(
            stateVariables[await resolvePathToNodeIdx("withcommas")].stateValues
                .text,
        ).eq("With commas: 1, 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("default2")].stateValues
                .text,
        ).eq("Default: 1, 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("nocommas2")].stateValues
                .text,
        ).eq("No commas: 13");
        expect(
            stateVariables[await resolvePathToNodeIdx("withcommas2")]
                .stateValues.text,
        ).eq("With commas: 1, 3");
    });

    it("asList when copy array prop, asList overrides", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <choiceInput name="ci">
      <choice>yes</choice>
      <choice>no</choice>
      <choice>maybe</choice>
    </choiceInput>

    
    <p name="p1">Override no commas: <asList name="nocommas"><textList extend="$ci.choiceTexts" asList="false" /></asList></p>
    <p name="p2">Copy: <asList name="nocommas2" extend="$nocommas" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("Override no commas: yes, no, maybe");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("Copy: yes, no, maybe");
    });

    it(
        "correctly wrap replacement changes when verifying to force component type",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
        <answer name="ans">47</answer>
        <number extend="$ans.submittedResponse" name="num" />
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const tiIdx =
                stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                    .inputChildren[0].componentIdx;

            expect(
                stateVariables[await resolvePathToNodeIdx("num")].stateValues
                    .value,
            ).eqls(NaN);

            await updateMathInputValue({
                latex: "4",
                componentIdx: tiIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans"),
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("num")].stateValues
                    .value,
            ).eq(4);

            await updateMathInputValue({
                latex: "47",
                componentIdx: tiIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans"),
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("num")].stateValues
                    .value,
            ).eq(47);
        },
    );

    it("recursive extends", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <group name="orig"><text name="t">hello</text></group>
    
    <p>copy:  <group extend="$orig" name="cN" /></p>
    <p>copy of copy: <group extend="$cN" name="cNc" /></p>

    <p>copy of copy of copy: <group extend="$cNc" name="cNcc" /></p>
    
    <p>piece of copy: <text extend="$cN.t" name="cNt" /></p>
    <p>piece of copy of copy: <text extend="$cNc.t" name="cNct" /></p>

    <p>piece of copy of copy of copy: <text extend="$cNcc.t" name="cNcct" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("orig")].componentType,
        ).eq("group");
        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues.value,
        ).eq("hello");

        expect(
            stateVariables[await resolvePathToNodeIdx("cN")].componentType,
        ).eq("group");
        expect(
            stateVariables[await resolvePathToNodeIdx("cN.t")].stateValues
                .value,
        ).eq("hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("cNt")].stateValues.value,
        ).eq("hello");

        expect(
            stateVariables[await resolvePathToNodeIdx("cNc")].componentType,
        ).eq("group");
        expect(
            stateVariables[await resolvePathToNodeIdx("cNc.t")].stateValues
                .value,
        ).eq("hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("cNct")].stateValues
                .value,
        ).eq("hello");

        expect(
            stateVariables[await resolvePathToNodeIdx("cNcc")].componentType,
        ).eq("group");
        expect(
            stateVariables[await resolvePathToNodeIdx("cNcc.t")].stateValues
                .value,
        ).eq("hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("cNcct")].stateValues
                .value,
        ).eq("hello");
    });

    it(
        "reference name with hypen using parens",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <math name="the-base">x</math>
    <p name="p">$(the-base)</p>
    <math name="m2">$(the-base)+y</math>
    <math name="m3" copy="$(the-base)">$(the-base) y</math>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let m1 =
                stateVariables[await resolvePathToNodeIdx("p")]
                    .activeChildren[0].componentIdx;

            expect(stateVariables[m1].stateValues.value.tree).eqls("x");
            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                    .value.tree,
            ).eqls(["+", "x", "y"]);
            expect(
                stateVariables[await resolvePathToNodeIdx("m3")].stateValues
                    .value.tree,
            ).eqls(["*", "x", "y"]);
        },
    );

    it(
        "handle extending or copying with invalid component type",
        { tags: principle("NAMES-1.1") },
        async () => {
            // A tag that is not a component type is the same error written with
            // `extend` or `copy` as written alone (NAMES-1.1).
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
        <graph>
            <shortDescription>A graph</shortDescription>
            <point name="p" >(3,4)</point>
        </graph>
        <graph name="g2">
            <shortDescription>A graph with errors</shortDescription>
            <invalidName extend="$p" name="p2" /><anotherInvalidName copy="$p" name="p3" />
        </graph>
    `,
            });

            let diagnosticsByType = getDiagnosticsByType(core);

            expect(diagnosticsByType.warnings.length).eq(0);
            expect(diagnosticsByType.errors.length).eq(2);

            expect(diagnosticsByType.errors[0].code).eq("doenet-e0002");
            expect(diagnosticsByType.errors[0].message).eq(
                "Invalid component type: `<invalidName>`",
            );
            expect(diagnosticsByType.errors[0].position.start.line).eq(8);
            expect(diagnosticsByType.errors[0].position.start.column).eq(13);
            expect(diagnosticsByType.errors[0].position.end.line).eq(8);
            expect(diagnosticsByType.errors[0].position.end.column).eq(50);

            expect(diagnosticsByType.errors[1].code).eq("doenet-e0002");
            expect(diagnosticsByType.errors[1].message).eq(
                "Invalid component type: `<anotherInvalidName>`",
            );
            expect(diagnosticsByType.errors[1].position.start.line).eq(8);
            expect(diagnosticsByType.errors[1].position.start.column).eq(50);
            expect(diagnosticsByType.errors[1].position.end.line).eq(8);
            expect(diagnosticsByType.errors[1].position.end.column).eq(92);

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("p")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([3, 4]);
            // each is an error in place of the tag
            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].componentType,
            ).eq("_error");
            expect(
                stateVariables[await resolvePathToNodeIdx("p3")].componentType,
            ).eq("_error");
        },
    );

    it(
        "reference inside composite adds to index resolution but not names",
        { tags: [...principle("REFERENCES-1.10"), "internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><text name="t">hi</text></p>

    <section name="sec1">
        $p
    </section>

    <section name="sec2">
        <group name="g">$p</group>
    </section>


    <section name="sec3">
       <p>Reference &dollar;p does not add ability to reference names: ($sec1.t, $sec1.p).</p>
    </section>

    <section name="sec4">
        <p>Nor can one reference by names from the group: ($sec2.g.t, $sec2.g.p).</p>
    </section>

    <section name="sec5">
        <p>Nor by an index into the group: $sec2.g[1].t.</p>$sec2.g[1]
    </section>
    `,
            });

            // The group holds one component, the reference, so an index after
            // it passes to what the reference made, a `<p>`, which takes no
            // index (NAMES-1.3): it does not reach the `<p>`'s names.
            expect(
                getDiagnosticsByType(core).warnings.map((w) => [
                    w.code,
                    w.args?.reference,
                ]),
            ).eqls([
                ["doenet-w0180", "$sec2.g[1]"],
                ["doenet-w0180", "$sec2.g[1].t"],
            ]);

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("sec1")]
                        .activeChildren[1].componentIdx
                ].stateValues.text,
            ).eq("hi");

            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("sec2")]
                        .activeChildren[1].componentIdx
                ].stateValues.text,
            ).eq("hi");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("sec3")]
                        .activeChildren[1].componentIdx
                ].stateValues.text,
            ).eq(
                "Reference $p does not add ability to reference names: (＿, ＿).",
            );
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("sec4")]
                        .activeChildren[1].componentIdx
                ].stateValues.text,
            ).eq("Nor can one reference by names from the group: (＿, ＿).");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("sec5")]
                        .activeChildren[1].componentIdx
                ].stateValues.text,
            ).eq("Nor by an index into the group: ＿.");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("sec5")]
                        .activeChildren[2].componentIdx
                ].componentType,
            ).eq("_missing");
        },
    );

    it("dynamically change index resolutions with reference inside composite", async () => {
        // Note: cypress test of same name in `renderCommas.cy.js` tests the DOM
        //
        // An index after a `<group>` holding several components, here text
        // beside a reference, names nothing (NAMES-1.3), whatever they are.
        // An iteration whose whole content is one reference to a list
        // selects among the list's entries, which change as the list does.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="n">1</mathInput>
    <sequence name="s" length="$n" />

    <section name="sec1">
        <p name="p"><group name="g" asList>-6 $s-8</group></p>

        <p name="p3">3rd entry: $g[3]</p>
    </section>

    <section name="sec2">
        <repeatForSequence name="r" length="1">$s</repeatForSequence>

        <p name="p3">2nd entry: $r[1][2]</p>
        <p extend="$p3" name="p4" />
    </section>


    `,
        });

        async function check(n: number) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const entries = [...Array(n).keys()].map((i) => i + 1);
            expect(
                stateVariables[await resolvePathToNodeIdx("sec1.p")].stateValues
                    .text,
            ).eq([-6, ...entries, -8].join(", "));
            expect(
                stateVariables[await resolvePathToNodeIdx("sec1.p3")]
                    .stateValues.text,
            ).eq("3rd entry: ＿");
            for (const name of ["sec2.p3", "sec2.p4"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .text,
                    name,
                ).eq(`2nd entry: ${n >= 2 ? 2 : "＿"}`);
            }
        }

        await check(1);

        // Add an entry, so that the iteration has a second one
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check(2);

        // Remove all entries
        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check(0);

        // Back to 2 entries
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check(2);

        // Only the index into the group is reported: once while its third
        // item is the string `-8`, and once more when it became the unnamed
        // number `2`
        expect(
            getDiagnosticsByType(core).warnings.map((w) => [
                w.code,
                w.args?.reference,
                w.args?.child,
            ]),
        ).eqls([
            ["doenet-w0188", "$g[3]", "none"],
            ["doenet-w0188", "$g[3]", "unnamed"],
        ]);
    });

    it(
        "extending a property that does not exist is the error, in place of the tag (DIAGNOSTICS-2.1)",
        { tags: [...principle("DIAGNOSTICS-2.1"), "changed"] },
        async () => {
            // A property its source's tag does not have names nothing whatever
            // the document does, so the tag is the error at load, in its place
            // (DIAGNOSTICS-2.7), and the rest is made.
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p">Hello</p>
    <p name="p2" extend="$p.badProp"> there</p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("Hello");
            const { errors, warnings } = getDiagnosticsByType(core);
            expect(warnings).eqls([]);
            expect(errors.map((e) => [e.code, e.message])).eqls([
                [
                    "doenet-e0106",
                    "`$p.badProp` names nothing: a `<p>` has no property `badProp`.",
                ],
            ]);
        },
    );

    describe("an element written inside index brackets", () => {
        // #1909. An element between the brackets is moved into the index by the
        // parser's `gobblePropIndices`, and from the resolver down it is the same
        // shape as the `$myList[$io]` the docs recommend.

        async function textOf(doenetML: string, path = "p1") {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return {
                text: stateVariables[await resolvePathToNodeIdx(path)]
                    .stateValues.text,
                // the deprecation of each typed list tag written is checked apart
                diagnostics: ((all) => ({
                    ...all,
                    warnings: besideTypedListTagDeprecations(
                        all.warnings,
                        doenetML,
                    ),
                }))(getDiagnosticsByType(core)),
            };
        }

        it("indexes with a bare <number>", async () => {
            const { text, diagnostics } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[<number>2</number>]</p>
            `);
            expect(text).eq("300");
            expect(diagnostics.errors.length).eq(0);
            expect(diagnostics.warnings.length).eq(0);
        });

        it("indexes with an <indexOf>, the case the issue was filed for", async () => {
            const { text, diagnostics } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[<indexOf target="100">$myList</indexOf>]</p>
            `);
            expect(text).eq("100");
            expect(diagnostics.errors.length).eq(0);
            expect(diagnostics.warnings.length).eq(0);
        });

        it("agrees with the named-and-referenced form it replaces", async () => {
            // The workaround the docs show. Both spellings must give the same
            // answer, since they become the same thing at the resolver.
            const inline = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[<argMin>$myList</argMin>]</p>
            `);
            const named = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <argMin name="am">$myList</argMin>
    <p name="p1">$myList[$am]</p>
            `);
            expect(inline.text).eq(named.text);
            expect(inline.text).eq("50");
        });

        it("does not also render the element where it was written", async () => {
            // The element becomes an isolated component hanging off the
            // reference, not a child of the paragraph, so its own value must not
            // appear beside the answer.
            const { text } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">before $myList[<indexOf target="200">$myList</indexOf>] after</p>
            `);
            expect(text).eq("before 200 after");
        });

        it("resolves a reference written inside the index element", async () => {
            // `$myList` inside the `<indexOf>` has to resolve from where the
            // reference sits, which is what the parent chain has to deliver for a
            // node whose parent is the reference rather than an element.
            const { text } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <number name="wanted">300</number>
    <p name="p1">$myList[<indexOf target="$wanted">$myList</indexOf>]</p>
            `);
            expect(text).eq("300");
        });

        it("resolves a reference to a name given to the index element", async () => {
            // The other direction: a `name` on the element in the brackets is
            // registered in the element the reference sits in, so the rest of
            // the document can refer to it. Order does not matter, and it is
            // reachable from outside the enclosing element too.
            const list = `<numberList name="myList">100 300 200 50</numberList>`;

            const after = await textOf(`${list}
    <p name="p1">$myList[<number name="u">2</number>] u=$u</p>
            `);
            expect(after.text).eq("300 u=2");
            expect(after.diagnostics.errors.length).eq(0);
            expect(after.diagnostics.warnings.length).eq(0);

            // Written before the brackets it comes from.
            const before = await textOf(`${list}
    <p name="p1">u=$u $myList[<number name="u">2</number>]</p>
            `);
            expect(before.text).eq("u=2 300");

            // And from a different paragraph, either side of it.
            const later = await textOf(`${list}
    <p>$myList[<number name="u">2</number>]</p>
    <p name="p1">u=$u</p>
            `);
            expect(later.text).eq("u=2");

            // A property of it resolves too, so it is a component and not just a
            // name that happens to render.
            const property = await textOf(`${list}
    <p>$myList[<number name="u">2</number>]</p>
    <p name="p1">$u.value</p>
            `);
            expect(property.text).eq("2");
        });

        it(
            "reports a duplicate name on an index element like any other (DIAGNOSTICS-2.1)",
            { tags: [...principle("DIAGNOSTICS-2.1"), "changed"] },
            async () => {
                // Two elements in brackets sharing a name are as ambiguous as two
                // ordinary children sharing one, and report identically: the
                // error at load (DIAGNOSTICS-2.7).
                const { diagnostics } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p>$myList[<number name="d">1</number>]</p>
    <p>$myList[<number name="d">2</number>]</p>
    <p name="p1">$d</p>
            `);
                expect(diagnostics.warnings.length).eq(0);
                expect(diagnostics.errors.map((e: any) => e.code)).eqls([
                    "doenet-e0105",
                ]);
            },
        );

        it("is not broken by a comment written beside the element", async () => {
            // A comment is invisible to the reader, so it must be invisible to
            // the index too: left in, it makes the index two nodes and the
            // reference stops resolving.
            const { text, diagnostics } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[<!-- the second one --><number>2</number>]</p>
            `);
            expect(text).eq("300");
            expect(diagnostics.errors.length).eq(0);
            expect(diagnostics.warnings.length).eq(0);
        });

        it("does not render a comment written as a function argument", async () => {
            // The comment used to arrive as content and render — `9 c²` — since
            // the core reads an unrecognised node as text rather than rejecting
            // it. Normalization removes it, so the call is just the call.
            const { text, diagnostics } = await textOf(`
    <function name="f" variables="x">x^2</function>
    <p name="p1">$$f(<!-- c --><math>3</math>)</p>
            `);
            expect(text).eq("9");
            expect(diagnostics.errors.length).eq(0);
            expect(diagnostics.warnings.length).eq(0);
        });

        it("ignores whitespace written inside the index element", async () => {
            // `<indexOf>` takes a child of any type, so a newline before
            // `$myList` becomes a `<string>` child and hence one of the values
            // searched. Blank children are removed from index contents for that
            // reason; written on one line the removal never runs, so this is the
            // spelling that actually exercises it.
            const spaced = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[<indexOf target="200">
        $myList
    </indexOf>]</p>
            `);
            const compact = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[<indexOf target="200">$myList</indexOf>]</p>
            `);
            expect(spaced.text).eq("200");
            expect(spaced.text).eq(compact.text);
            expect(spaced.diagnostics.errors.length).eq(0);
            expect(spaced.diagnostics.warnings.length).eq(0);
        });

        it(
            "survives a declined reference written inside a claimed index (DIAGNOSTICS-2.1)",
            { tags: [...principle("DIAGNOSTICS-2.1"), "changed"] },
            async () => {
                // The inner `$(x)[…]` cannot be indexed, and the warning saying so
                // used to land inside the outer index, where Rust has no variant for
                // it — the whole document failed to deserialize rather than
                // reporting anything.
                const { text, diagnostics } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[$(x)[<number>1</number>]]</p>
            `);
                expect(typeof text).eq("string");
                // `x` names nothing: the error at load (DIAGNOSTICS-2.7)
                expect(diagnostics.errors.map((e: any) => e.code)).eqls([
                    "doenet-e0104",
                ]);
                expect(
                    diagnostics.warnings.some((w: any) =>
                        w.message.includes("was not read as an index"),
                    ),
                ).eq(true);
            },
        );

        it("indexes a function reference that is then called", async () => {
            // An index before a function reference's arguments picks which
            // function to call, so `$$fs[<number>2</number>](3)` calls the
            // second of them — the same question `$$fs[2](3)` asks.
            // The functions are the iterations' content, which an index
            // selects among: an index into a `<group>` would name nothing
            // (NAMES-1.3).
            const functions = `
    <repeat name="fs" for="2 3" valueName="k">
      <function variables="x">x^$k</function>
    </repeat>`;
            const { text, diagnostics } = await textOf(`${functions}
    <p name="p1">$$fs[<number>2</number>](3)</p>
            `);
            expect(text).eq("27");
            expect(diagnostics.errors.length).eq(0);
            expect(diagnostics.warnings).eqls([]);

            // Which is the point of #1909: the position can be worked out rather
            // than written down.
            const { text: computed } = await textOf(`${functions}
    <numberList name="powers">2 3</numberList>
    <p name="p1">$$fs[<indexOf target="3">$powers</indexOf>](3)</p>
            `);
            expect(computed).eq("27");

            // And it agrees with the named-and-referenced form it replaces.
            const { text: named } = await textOf(`${functions}
    <number name="i">2</number>
    <p name="p1">$$fs[$i](3)</p>
            `);
            expect(named).eq("27");
        });

        it("warns, rather than saying nothing, when the brackets cannot index", async () => {
            // `$(…)` closes the reference, so the brackets are ordinary text —
            // the same as before #1909, except that it is now reported.
            const { diagnostics } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$(myList)[<number>2</number>]</p>
            `);
            expect(diagnostics.warnings.length).eq(1);
            expect(diagnostics.warnings[0].message).contain(
                "was not read as an index",
            );
        });

        it("reports an invalid name on the index element rather than failing the document", async () => {
            // The `_error` normalization makes for a bad name cannot be left in
            // the index's own `value`, which holds only text, references and
            // elements: the core would fail to read the document at all and the
            // page would go blank. The name is dropped, the index still works,
            // and the error is reported from the paragraph.
            const { text, diagnostics } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[<number name="bad name">2</number>]</p>
            `);
            expect(text).eq("300");
            expect(diagnostics.errors.length).eq(1);
            expect(diagnostics.errors[0].message).contain(
                "Invalid attribute name='bad name'",
            );
        });

        it("carries the path on past the index", async () => {
            // The reference's path used to stop at an element index, leaving a
            // stray `.x` as text next to the whole point (#1915).
            const { text, diagnostics } = await textOf(`
    <pointList name="pts">(1,2) (3,4)</pointList>
    <p name="p1">$pts[<number>2</number>].x</p>
            `);
            expect(text).eq("3");
            expect(diagnostics.errors.length).eq(0);
            expect(diagnostics.warnings.length).eq(0);
        });

        it("agrees with the named-and-referenced form for a property after an index", async () => {
            const { text: inline } = await textOf(`
    <pointList name="pts">(1,2) (3,4)</pointList>
    <p name="p1">$pts[<number>2</number>].x</p>
            `);
            const { text: named } = await textOf(`
    <pointList name="pts">(1,2) (3,4)</pointList>
    <number name="i">2</number>
    <p name="p1">$pts[$i].x</p>
            `);
            expect(inline).eq(named);
        });

        it("takes a property and a further index after the element index", async () => {
            // `.xs` and `[1]` are both claimed by the tail parse, on top of the
            // element index that closed the path before it.
            const { text, diagnostics } = await textOf(`
    <pointList name="pts">(1,2) (3,4)</pointList>
    <p name="p1">$pts[<number>2</number>].xs[1]</p>
            `);
            expect(text).eq("3");
            expect(diagnostics.errors.length).eq(0);
            expect(diagnostics.warnings.length).eq(0);
        });

        it("still indexes the last path part, which never needed a tail", async () => {
            // Nothing follows the brackets here, so this worked already; it is
            // the control for the two above.
            const { text } = await textOf(`
    <point name="pt">(1,2)</point>
    <p name="p1">$pt.xs[<number>2</number>]</p>
            `);
            expect(text).eq("2");
        });

        it("names the component the author wrote when its attribute is invalid", async () => {
            // An index has to round, so a lone `<number>` between the brackets
            // is retyped to `integer` on the way through. The retype is right
            // for the value and wrong for the message: the author wrote
            // `<number>` and there is no `<integer>` anywhere in the document
            // (#1919). That branch was unreachable from authored markup until
            // an element could be written in an index at all.
            const { text, diagnostics } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[<number bogusAttr="1">2</number>]</p>
            `);
            // The number is made as if the attribute weren't written (DIAGNOSTICS-2.8),
            // so the index reads it.
            expect(text).eq("300");
            expect(diagnostics.errors.length).eq(1);
            expect(diagnostics.errors[0].message).contain(
                'Invalid attribute "bogusAttr" for a component of type `<number>`',
            );
            expect(diagnostics.errors[0].message).not.contain("integer");
        });

        it("reports an invalid component name written in the index", async () => {
            // The other half of the same problem: here the element cannot stay
            // either, so the index is left empty and reads like any other index
            // that resolves to nothing.
            const { diagnostics } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[<_weird>2</_weird>]</p>
            `);
            expect(diagnostics.errors.length).eq(1);
            expect(diagnostics.errors[0].message).contain(
                'Invalid component name "_weird"',
            );
        });

        it("leaves malformed markup between the brackets to its own parse error", async () => {
            // A stray closing tag leaves an `error` node between the brackets,
            // which an index cannot carry either. The brackets stay literal, as
            // they were before an element could index, and the parse error is
            // what the author is told about.
            const { text, diagnostics } = await textOf(`
    <numberList name="myList">100 300 200 50</numberList>
    <p name="p1">$myList[<number>2</number> </badclose>]</p>
            `);
            expect(text).eq("100, 300, 200, 50[2 ]");
            expect(diagnostics.errors.length).eq(1);
            expect(diagnostics.errors[0].message).contain(
                "Found closing tag `</badclose>`",
            );
        });

        it("calls a nested function reference in any argument, not only the last", async () => {
            // An element argument is what makes a nested call need the parser's
            // post-pass rather than the grammar, and only the last argument was
            // passed back through it. So the inner call simply did not happen
            // anywhere else: this rendered `3 x² + 1`.
            const functions = `
    <function name="f" variables="x">x^2</function>
    <function name="g" variables="a b">a+b</function>`;

            for (const reference of [
                `$$g($$f(<math>3</math>), 1)`,
                `$$g(1, $$f(<math>3</math>))`,
            ]) {
                const { text, diagnostics } = await textOf(
                    `${functions}<p name="p1">${reference}</p>`,
                );
                expect(text, reference).eq("10");
                expect(diagnostics.errors.length, reference).eq(0);
                expect(diagnostics.warnings.length, reference).eq(0);
            }
        });

        it("renders an element written as a function reference's argument", async () => {
            // Not an index, but the same parent chain: a function reference's
            // arguments are parented to the reference too. This shape parsed
            // before #1909 and was asserted at the DAST layer, but it had never
            // been run end to end, and building the resolver for it threw
            // `unreachable` out of the core.
            const { text, diagnostics } = await textOf(`
    <function name="f" variables="x">x^2</function>
    <p name="p1">$$f(<math>3</math>)</p>
            `);
            expect(text).eq("9");
            expect(diagnostics.errors.length).eq(0);
            expect(diagnostics.warnings.length).eq(0);
        });
    });

    describe("a component-valued index that cannot be worked out", () => {
        // #1917. `$list[$i]` is the form the documentation recommends, and four
        // `throw`s on that path were reachable from ordinary markup. Since
        // nothing between them and the worker catches, the whole document went
        // blank -- taking with it the diagnostic that explained the mistake.
        //
        // None of these involves an element in brackets, and all of them
        // reproduced before elements in brackets existed.

        async function run(doenetML: string, path = "p1") {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return {
                text: stateVariables[await resolvePathToNodeIdx(path)]
                    .stateValues.text,
                // the deprecation of each typed list tag written is checked apart
                diagnostics: ((all) => ({
                    ...all,
                    warnings: besideTypedListTagDeprecations(
                        all.warnings,
                        doenetML,
                    ),
                }))(getDiagnosticsByType(core)),
            };
        }

        it("reports the attribute error instead of stopping the document", async () => {
            // `target` is written with no value, so the component becomes an
            // `_error` (`doenet-e0072`). That error is correct and is reported; what
            // used to happen is that the reference then threw and the reader got
            // a blank page instead of the message.
            const { diagnostics } = await run(`
    <numberList name="myList">100 300 200 50</numberList>
    <indexOf name="io" target>$myList</indexOf>
    <p name="p1">$myList[$io]</p>
            `);
            expect(diagnostics.errors.length).eq(1);
            expect(diagnostics.errors[0].code).eq("doenet-e0072");
            // And the reference says why it came up empty.
            expect(diagnostics.warnings.map((w: any) => w.code)).toContain(
                "doenet-w0163",
            );
        });

        it("does the same for an empty attribute on a plain <number> index", async () => {
            const { diagnostics } = await run(`
    <numberList name="myList">100 300 200 50</numberList>
    <number name="q" displayDigits>1</number>
    <p name="p1">$myList[$q]</p>
            `);
            expect(diagnostics.errors.length).eq(1);
            expect(diagnostics.errors[0].code).eq("doenet-e0072");
            expect(diagnostics.warnings.map((w: any) => w.code)).toContain(
                "doenet-w0163",
            );
        });

        it("names a function reference with both its dollars, and locates it", async () => {
            // The message is built from the path read back out of the source,
            // which does not include the `$`, so every call site puts one
            // back. A hardcoded `$` named `$$fs[$bad]` as `$fs[$bad]` — markup
            // the author never wrote and cannot search their document for.
            //
            // The called spelling had no position at all: it reports from the
            // `<function>` that `convertEvaluate` synthesizes, which carried
            // none, so the reader got no location and two such warnings about
            // different references deduplicated into one.
            const setup = `
    <numberList name="nums">1 2</numberList>
    <indexOf name="bad" target>$nums</indexOf>
    <group name="fs">
      <function variables="x">x^2</function>
      <function variables="x">x^3</function>
    </group>`;

            // The arguments of the called spelling are quoted too (#2434).
            for (const [reference, quoted] of [
                [`$$fs[$bad](3)`, "`$$fs[$bad](3)`"],
                [`$$fs[$bad]`, "`$$fs[$bad]`"],
            ]) {
                const { diagnostics } = await run(
                    `${setup}<p name="p1">${reference}</p>`,
                );
                const warning = diagnostics.warnings.find(
                    (w: any) => w.code === "doenet-w0163",
                );
                expect(warning?.message).contain(quoted);
                expect(warning?.message).not.contain("`$fs[$bad]");
                expect(warning?.position).toBeDefined();
            }

            // A parenthesized path starts inside its parentheses, so the `(`
            // has to be stepped over to find the dollars behind it. The
            // parentheses are not quoted back — the path alone names the same
            // reference in the spelling that does not need them.
            for (const [reference, quoted] of [
                [`$$(fs[$bad])(3)`, "`$$fs[$bad](3)`"],
                [`$$(fs[$bad])`, "`$$fs[$bad]`"],
            ]) {
                const { diagnostics } = await run(
                    `${setup}<p name="p1">${reference}</p>`,
                );
                expect(
                    diagnostics.warnings.find(
                        (w: any) => w.code === "doenet-w0163",
                    )?.message,
                ).contain(quoted);
            }

            // Ordinary references still get the single `$` they were written
            // with, parenthesized or not, which is the control.
            for (const reference of [`$nums[$bad]`, `$(nums[$bad])`]) {
                const { diagnostics } = await run(
                    `${setup}<p name="p1">${reference}</p>`,
                );
                expect(
                    diagnostics.warnings.find(
                        (w: any) => w.code === "doenet-w0163",
                    )?.message,
                ).contain("`$nums[$bad]`");
            }
        });

        it("does not report a working index", async () => {
            const { text, diagnostics } = await run(`
    <numberList name="myList">100 300 200 50</numberList>
    <number name="i">2</number>
    <p name="p1">$myList[$i]</p>
            `);
            expect(text).eq("300");
            expect(diagnostics.errors.length).eq(0);
            expect(diagnostics.warnings.length).eq(0);
        });

        it("renders what sits beside the reference, not just what precedes it", async () => {
            // Giving up on the index left the path holding the live component
            // the index was written from, and that path travels on into
            // `compositeReplacementRange`, which `childDependencies.ts` sends
            // through `JSON.stringify`. A component graph is circular, so the
            // throw came back the moment the paragraph held anything after the
            // reference -- which is most paragraphs, and is why the plain
            // one-reference case above is not enough of a test on its own.
            const doc = (paragraph: string) => `
    <numberList name="myList">100 300 200 50</numberList>
    <indexOf name="io" target>$myList</indexOf>
    <p name="p1">${paragraph}</p>
    <p name="p2">after</p>
            `;

            for (const [paragraph, expected] of [
                ["$myList[$io] tail", "＿ tail"],
                ["[$myList[$io]]", "[＿]"],
                ["head $myList[$io] tail", "head ＿ tail"],
            ] as const) {
                const { text, diagnostics } = await run(doc(paragraph));
                expect(text).eq(expected);
                expect(diagnostics.warnings.map((w: any) => w.code)).toContain(
                    "doenet-w0163",
                );
                // And the document goes on after it.
                expect((await run(doc(paragraph), "p2")).text).eq("after");
            }
        });

        it("builds a called function reference with a component index once, not twice", async () => {
            // `convertEvaluate` hands the synthesized `function` component the
            // `<evaluate>`'s own resolution object, and converting a path
            // rewrites it in place -- so both ended up owning the components
            // built for the index, and the second to be instantiated threw
            // `Found a duplicate componentIdx`.
            //
            // These render blank, which is what `$$f[1](3)` has always done and
            // has nothing to do with calling: `f` is a single function, and an
            // index on any single component finds nothing. Against a group the
            // same shapes select, as the element-index test above shows. What
            // matters here is that every spelling now agrees instead of one of
            // them stopping the document.
            const setup = `
    <function name="f" variables="x">x^2</function>
    <number name="k">1</number>`;
            for (const reference of [
                `$$f[$k](3)`,
                `$$f[$k+0](3)`,
                `$$f[$k][1](3)`,
            ]) {
                const { diagnostics } = await run(
                    `${setup}<p name="p1">${reference}</p>`,
                );
                expect(diagnostics.errors.length).eq(0);
            }
        });

        it("still evaluates a function reference with no index", async () => {
            const { text } = await run(`
    <function name="f" variables="x">x^2</function>
    <p name="p1">$$f(3)</p>
            `);
            expect(text).eq("9");
        });
    });

    describe("a reference to an array entry that is not there", () => {
        // #1938. A reference redefines the new component's primary state
        // variable as a shadow of the target prop, and that shadow has a branch
        // for an entry that does not exist -- it asks for the essential or
        // default value. Most primaries have one. Some are computed variables
        // that replaced the parent class's primary and left the essential
        // behind under a new name, and for those the request threw, during
        // initial dependency resolution, so the whole document went blank.
        //
        // `<integer>` is one of them, and index brackets always create an
        // `<integer>`, which makes indexing the usual way in. But it is not an
        // indexing bug: the plain `extend` spelling throws identically with no
        // index anywhere.

        async function run(doenetML: string, path = "q") {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return {
                text: stateVariables[await resolvePathToNodeIdx(path)]
                    .stateValues.text,
                // the deprecation of each typed list tag written is checked apart
                diagnostics: ((all) => ({
                    ...all,
                    warnings: besideTypedListTagDeprecations(
                        all.warnings,
                        doenetML,
                    ),
                }))(getDiagnosticsByType(core)),
            };
        }

        it("renders a reference to an entry a shorter array does not have", async () => {
            // A 2D point has no `x3`.
            const { text } = await run(`
    <point name="P">(1,2)</point>
    <integer name="q" extend="$P.x3" />
            `);
            expect(text).eq("NaN");
        });

        it("gives the same value the component written empty holds", async () => {
            // The behavior to match is the one the components that already
            // worked have: `<number extend="$P.x3" />` is `NaN`, exactly as a
            // bare `<number />` is. These three replaced their parent's
            // primary, so each needs its own class asked rather than a value
            // assumed -- and they disagree, which is the point.
            for (const [componentType, empty] of [
                ["integer", "NaN"],
                ["intComma", ""],
            ] as [string, string][]) {
                const { text } = await run(`
    <point name="P">(1,2)</point>
    <${componentType} name="q" extend="$P.x3" />
                `);
                expect(text, componentType).eq(empty);

                const bare = await run(`<${componentType} name="q" />`);
                expect(bare.text, `bare <${componentType}>`).eq(empty);
            }
        });

        it("is decided by the entry's type, whether or not the entry is there (TYPES-1.1)", async () => {
            // `x3` of a point is a math, as `x1` is, though this point has no
            // third coordinate: an `<md>` can't be made from a math, so it is
            // an error at load, as `<md extend="$P.x" />` is.
            const { core } = await createTestCore({
                doenetML: `
    <point name="P">(1,2)</point>
    <md name="q" extend="$P.x3" />
                `,
            });
            expect(
                getDiagnosticsByType(core).errors.map((e: any) => e.code),
            ).eqls(["doenet-e0065"]);
        });

        it("renders an index into an array that is empty for now, and fills it in later", async () => {
            // Nothing is selected at load, so `selectedIndex` does not exist
            // yet. This is the shape an author meets: not a mistake at all,
            // just a page before anyone has clicked.
            const doenetML = `
    <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
    <numberList name="nl">10 20 30</numberList>
    <p name="p1">$nl[$ci.selectedIndex]</p>
            `;
            const { text, diagnostics } = await run(doenetML, "p1");
            expect(text).eq("＿");
            expect(diagnostics.errors.length).eq(0);

            // "For now" is the load-bearing half. Setting the value directly
            // must not pin it there: the entry appears when the reader picks a
            // choice, and the reference has to follow it.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            await core.returnAllStateVariables(false, true);
            await updateSelectedIndices({
                componentIdx: await resolvePathToNodeIdx("ci"),
                selectedIndices: [2],
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .text,
            ).eq("20");
        });

        it("renders every spelling of an index that resolves to nothing", async () => {
            for (const reference of [
                `$nl[$ci.selectedIndex]`,
                `$nl[$ci.selectedIndices[1]]`,
                `$nl[$ml[10]]`,
                `$nl[$P.x3]`,
            ]) {
                const { text } = await run(
                    `
    <choiceInput name="ci"><choice>a</choice></choiceInput>
    <numberList name="nl">10 20 30</numberList>
    <mathList name="ml">1 2</mathList>
    <point name="P">(1,2)</point>
    <p name="p1">${reference}</p>
                `,
                    "p1",
                );
                expect(text, reference).eq("＿");
            }
        });

        it("matches what the element-index spelling already did", async () => {
            // The element index never took the shadow path, so it rendered
            // the same throughout: now a blank (VALUES-1.2). It is the oracle for
            // what these should be.
            const { text } = await run(
                `
    <numberList name="nl">10 20 30</numberList>
    <p name="p1">$nl[<number>10</number>]</p>
            `,
                "p1",
            );
            expect(text).eq("＿");
        });

        it("still resolves an entry that is there", async () => {
            for (const [doenetML, path, expected] of [
                [
                    `<integer name="i">7</integer><integer name="q" extend="$i" />`,
                    "q",
                    "7",
                ],
                [
                    `<numberList name="nl">10 20 30</numberList><p name="p1">$nl[2]</p>`,
                    "p1",
                    "20",
                ],
                [
                    `<point name="P">(1,2)</point><number name="q" extend="$P.x2" />`,
                    "q",
                    "2",
                ],
            ] as [string, string, string][]) {
                const { text } = await run(doenetML, path);
                expect(text, doenetML).eq(expected);
            }
        });
    });

    describe("references in a copy's attributes resolve where the copy is written", () => {
        async function stateOf(
            core: PublicDoenetMLCore,
            resolvePathToNodeIdx: ResolvePathToNodeIdx,
            path: string,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(path)].stateValues;
        }

        it(
            "attribute named the same as a component inside the copy",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="S"><boolean name="h">false</boolean><p name="q">x</p></section>
<section name="T">
    <booleanInput name="h" prefill="true" />
    <section copy="$S" hide="$h" name="S2" />
    <section extend="$S" hide="$h" name="S3" />
    <section copy="$S" hide="$S4.h" name="S4" />
    <section extend="$S" hide="$S5.h" name="S5" />
</section>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.S2")).hidden,
                ).eq(true);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.S3")).hidden,
                ).eq(true);
                // Reaching inside the copy takes its name
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.S4")).hidden,
                ).eq(false);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.S5")).hidden,
                ).eq(false);

                await updateBooleanInputValue({
                    boolean: false,
                    componentIdx: await resolvePathToNodeIdx("T.h"),
                    core,
                });
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.S2")).hidden,
                ).eq(false);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.S3")).hidden,
                ).eq(false);
            },
        );

        it(
            "attribute of a copied or extended group or module",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<group name="G"><boolean name="h">false</boolean><p name="q">x</p></group>
<module name="M"><boolean name="h">false</boolean><p name="q">x</p></module>
<section name="T">
    <setup><boolean name="h">true</boolean></setup>
    <group copy="$G" hide="$h" name="G2" />
    <module copy="$M" hide="$h" name="M2" />
    <group extend="$G" hide="$h" name="G3" />
    <module extend="$M" hide="$h" name="M3" />
</section>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.G2.q"))
                        .hidden,
                ).eq(true);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.M2.q"))
                        .hidden,
                ).eq(true);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.G3.q"))
                        .hidden,
                ).eq(true);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.M3.q"))
                        .hidden,
                ).eq(true);
            },
        );

        it(
            "non-boolean attribute named the same as a component inside the copy",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<graph name="G"><point name="n">(1,2)</point></graph>
<section name="T">
    <setup><number name="n">-3</number></setup>
    <graph copy="$G" xMin="$n" name="G2" />
</section>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.G2")).xMin,
                ).eq(-3);
            },
        );

        it(
            "attribute whose only referent is in the original, not the copy",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="S"><booleanInput name="h" /><p name="q">x</p></section>
<section name="T">
    <section copy="$S" hide="$h" name="S2" />
</section>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.S2")).hidden,
                ).eq(false);

                // The copy's own input does not hide it
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: await resolvePathToNodeIdx("T.S2.h"),
                    core,
                });
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.S2")).hidden,
                ).eq(false);

                // The original's input does
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: await resolvePathToNodeIdx("S.h"),
                    core,
                });
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.S2")).hidden,
                ).eq(true);
            },
        );

        it(
            "attribute of a copy inside a repeat",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<p name="P"><number name="v">100</number></p>
<section name="T">
    <repeatForSequence from="1" to="2" valueName="v" name="r">
        <p copy="$P" hide="$v > 1" name="P2" />
    </repeatForSequence>
</section>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.r[1].P2"))
                        .hidden,
                ).eq(false);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.r[2].P2"))
                        .hidden,
                ).eq(true);
            },
        );

        it(
            "attribute of a copied list",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<mathList name="L"><math name="h">1</math><math>2</math></mathList>
<section name="T">
    <setup><boolean name="h">true</boolean></setup>
    <mathList copy="$L" hide="$h" name="L2" />
</section>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.L2")).hidden,
                ).eq(true);
            },
        );

        it(
            "attribute inherited by a copy of a copy keeps the referent it has in the copy it copies",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<graph name="G"><point name="n">(1,2)</point></graph>
<section name="T">
    <setup><number name="n">-3</number></setup>
    <graph copy="$G" xMin="$n" name="G2" />
</section>
<section name="U">
    <setup><number name="n">-5</number></setup>
    <graph copy="$T.G2" name="G3" />
</section>
`,
                });

                const diagnosticsByType = getDiagnosticsByType(core);
                expect(diagnosticsByType.errors).eqls([]);
                expect(diagnosticsByType.warnings).eqls([]);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.G2")).xMin,
                ).eq(-3);
                // In `G2`, `$n` names `T.n`, which is outside what `G3` copies.
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "U.G3")).xMin,
                ).eq(-3);
            },
        );
    });

    describe("a reference resolves where it is written, among what is written", () => {
        async function stateOf(
            core: PublicDoenetMLCore,
            resolvePathToNodeIdx: ResolvePathToNodeIdx,
            path: string,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(path)].stateValues;
        }

        /**
         * The section at `position` (from 1) of the `<group name="G">`. An
         * index does not select a child of a group (NAMES-1.3), and these have no
         * unique names, so it is found among what the group holds.
         */
        async function sectionOfG(
            core: PublicDoenetMLCore,
            resolvePathToNodeIdx: ResolvePathToNodeIdx,
            position: number,
        ) {
            return childOfInstance(core, resolvePathToNodeIdx, "G", position);
        }

        it(
            "an attribute on a copy or extend sees the children written inside the tag",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="orig"><title>o</title></section>
<module name="m"><p name="q">x</p></module>
<boolean name="h">false</boolean>
<section name="c" copy="$orig" hide="$h"><boolean name="h">true</boolean></section>
<section name="e" extend="$orig" hide="$h"><boolean name="h">true</boolean></section>
<module name="mc" copy="$m" hide="$h"><boolean name="h">true</boolean></module>
<section name="w" hide="$h"><boolean name="h">true</boolean></section>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                for (const name of ["c", "e", "mc", "w"]) {
                    expect(
                        (await stateOf(core, resolvePathToNodeIdx, name))
                            .hidden,
                        name,
                    ).eq(true);
                }
            },
        );

        it(
            "an attribute on a module copy sees a module attribute written inside the tag, not the copied one",
            { tags: principle("NAMES-1.5") },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<setup>
    <module name="g">
        <moduleAttributes>
            <number name="xmin">-10</number>
            <number name="xmax">10</number>
        </moduleAttributes>
        <p name="p">$xmin, $xmax</p>
    </module>
</setup>
<section name="T">
    <module copy="$g" xmin="$xmin" name="m2"><number name="xmin">7</number></module>
</section>
<section name="U">
    <setup><number name="xmin">-3</number></setup>
    <module copy="$g" xmin="$xmin" name="m3" />
</section>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.m2.p")).text,
                ).eq("7, 10");
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "U.m3.p")).text,
                ).eq("-3, 10");
            },
        );

        it("a child added inside a copy or extend reaches the copied content only through the copy's name", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<section name="S"><text name="h">inner</text></section>
<section name="T">
    <text name="h">outer</text>
    <section copy="$S" name="S2"><p name="q">$h</p><p name="q2">$S2.h</p></section>
    <section extend="$S" name="S3"><p name="q">$h</p><p name="q2">$S3.h</p></section>
    <section copy="$S"><p name="q4">$h</p></section>
</section>
`,
            });

            const diagnosticsByType = getDiagnosticsByType(core);
            expect(diagnosticsByType.errors).eqls([]);
            expect(diagnosticsByType.warnings).eqls([]);
            // A bare name resolves outward, as it would beside the copy
            for (const path of ["T.S2.q", "T.S3.q", "T.q4"]) {
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, path)).text,
                    path,
                ).eq("outer");
            }
            for (const path of ["T.S2.q2", "T.S3.q2"]) {
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, path)).text,
                    path,
                ).eq("inner");
            }
        });

        it(
            "a bare name in a child added inside a copy is ambiguous where it would be beside the copy (DIAGNOSTICS-2.1)",
            { tags: [...principle("DIAGNOSTICS-2.1", "NAMES-1.5"), "changed"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="S"><text name="h">inner</text></section>
<text name="h">outer</text>
<section copy="$S" name="S2"><p name="q">$h</p><p name="q2">$S2.h</p></section>
`,
                });

                // `$h` is ambiguous between `S.h` and the outer `h`, as it would
                // be beside the copy: the error at load, in its place (DIAGNOSTICS-2.7)
                const diagnosticsByType = getDiagnosticsByType(core);
                expect(diagnosticsByType.warnings).eqls([]);
                expect(
                    diagnosticsByType.errors.map((w) => [
                        w.code,
                        w.args.reference,
                    ]),
                ).eqls([["doenet-e0105", "$h"]]);
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "S2.q")).text,
                ).eq("");
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "S2.q2")).text,
                ).eq("inner");
            },
        );

        it(
            "a bare name in a child added inside a copy finds the written component, not the copied one",
            { tags: principle("NAMES-1.5") },
            async () => {
                // Without an outer `h`, `$h` finds the original `S.h`, not the copy of it inside `S2`.
                // The copy is not linked, so changing the original tells the two apart.
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="S"><textInput name="h" prefill="original" /></section>
<section copy="$S" name="S2"><p name="q">$h</p><p name="q2">$S2.h</p></section>
`,
                });

                const diagnosticsByType = getDiagnosticsByType(core);
                expect(diagnosticsByType.errors).eqls([]);
                expect(diagnosticsByType.warnings).eqls([]);

                await updateTextInputValue({
                    text: "changed",
                    componentIdx: await resolvePathToNodeIdx("S.h"),
                    core,
                });

                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "S2.q")).text,
                ).eq("changed");
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "S2.q2")).text,
                ).eq("original");
            },
        );

        it(
            "a child added inside a copy of a container reaches the container's children only through the copy's name",
            { tags: ["internal"] },
            async () => {
                // A copy of a list was the example here; the entries written on
                // one replace its source's now (COPIES-1.10), so it has no
                // `h` of its source to reach, and a `<p>`, whose children a
                // copy adds to, is (REFERENCES-1.6).
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<p name="L"><math name="h">1</math><math>2</math></p>
<mathList name="ML"><math name="h">1</math><math>2</math></mathList>
<section name="T">
    <setup><math name="h">5</math></setup>
    <p copy="$L" name="L2"><math name="q">$h</math><math name="q2">$L2.h</math></p>
    <mathList copy="$ML" name="ML2"><math name="q">$h</math></mathList>
</section>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                for (const container of ["L2", "ML2"]) {
                    expect(
                        (
                            await stateOf(
                                core,
                                resolvePathToNodeIdx,
                                `T.${container}.q`,
                            )
                        ).value.tree,
                        container,
                    ).eq(5);
                }
                expect(
                    (await stateOf(core, resolvePathToNodeIdx, "T.L2.q2")).value
                        .tree,
                ).eq(1);
                expect(
                    (
                        await stateOf(core, resolvePathToNodeIdx, "T.ML2")
                    ).maths.map((m: any) => m.tree),
                    // a list copy adds its entries after its source's (COPIES-1.10)
                ).eqls([1, 2, 5]);
            },
        );

        it(
            "an attribute searches the component's written descendants, then the component, ahead of a same-named sibling",
            { tags: [...principle("NAMES-2.1"), "internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="orig"><title>o</title></section>
<group name="G">
    <section name="h" hide="$h"><boolean name="h">true</boolean></section>
    <section name="h2" copy="$orig" hide="$h2"><boolean name="h2">true</boolean></section>
    <section name="a" hide="$a.hb"><boolean name="hb">true</boolean></section>
    <section name="a" hide="$a.hb"><boolean name="hb">false</boolean></section>
    <section name="b" copy="$orig" hide="$b.hb"><boolean name="hb">true</boolean></section>
    <section name="b" copy="$orig" hide="$b.hb"><boolean name="hb">false</boolean></section>
</group>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                // A same-named descendant comes first, on an ordinary element and on a copy
                for (const index of [1, 2]) {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    expect(
                        stateVariables[
                            await sectionOfG(core, resolvePathToNodeIdx, index)
                        ].stateValues.hidden,
                        `section ${index}`,
                    ).eq(true);
                }
                // Then the component itself, ahead of a same-named sibling
                for (const [index, hidden] of [
                    [3, true],
                    [4, false],
                    [5, true],
                    [6, false],
                ] as [number, boolean][]) {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    expect(
                        stateVariables[
                            await sectionOfG(core, resolvePathToNodeIdx, index)
                        ].stateValues.hidden,
                        `section ${index}`,
                    ).eq(hidden);
                }
            },
        );

        it(
            "a child searches its component's written descendants, then the component, ahead of a same-named sibling",
            { tags: [...principle("NAMES-2.1"), "internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="orig"><title>o</title></section>
<group name="G">
    <section name="k"><text name="k">inner</text><p name="q">$k</p></section>
    <section name="k2" copy="$orig"><text name="k2">inner</text><p name="q">$k2</p></section>
    <section name="m"><text name="v">first</text><p name="q">$m.v</p></section>
    <section name="m"><text name="v">second</text><p name="q">$m.v</p></section>
    <section name="n" copy="$orig"><text name="v">first</text><p name="q">$n.v</p></section>
    <section name="n" copy="$orig"><text name="v">second</text><p name="q">$n.v</p></section>
</group>
`,
                });

                expect(getDiagnosticsByType(core).errors).eqls([]);
                for (const [index, text] of [
                    [1, "inner"],
                    [2, "inner"],
                    [3, "first"],
                    [4, "second"],
                    [5, "first"],
                    [6, "second"],
                ] as [number, string][]) {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const section = await sectionOfG(
                        core,
                        resolvePathToNodeIdx,
                        index,
                    );
                    const q = stateVariables[section].activeChildren.find(
                        (child: any) => child.componentType === "p",
                    ).componentIdx;
                    expect(
                        stateVariables[q].stateValues.text,
                        `section ${index}`,
                    ).eq(text);
                }
            },
        );
    });
});
