import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { cleanLatex } from "../utils/math";
import {
    moveButton,
    movePoint,
    clickPoint,
    focusPoint,
    triggerActions,
    updateBooleanInputValue,
    updateMathInputValue,
    updateSelectedIndices,
    updateValue,
} from "../utils/actions";
import me from "math-expressions";
import { test_in_graph } from "../utils/in-graph";
import {
    getDiagnosticsByType,
    withoutTypedListTagDeprecations,
} from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("UpdateValue tag tests @group1", async () => {
    it("incrementing graph of line segments", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <number name="step">20/$count</number>
    <number name="count">2</number>
    <graph>
    <setup><sequence name="s" from="-10" to="10-$step" length="$count" /></setup>
    <repeat name="l" for="$s" valueName="x">
    <lineSegment name="ls" endpoints="($x, sin($x)) ($x+$step, sin($x+$step))" />
    </repeat>
    </graph>
    <updateValue name="uv" target="$count" newValue="2$count" >
      <label>double</label>
    </updateValue>
    `,
        });

        let left = -10;

        let stateVariables = await core.returnAllStateVariables(false, true);

        let count = 2;
        let step = 20 / count;

        expect(
            stateVariables[await resolvePathToNodeIdx("count")].stateValues
                .value,
        ).eq(count);
        expect(
            stateVariables[await resolvePathToNodeIdx("step")].stateValues
                .value,
        ).eq(step);

        for (let ind = 1; ind <= count; ind++) {
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[0][0],
                    )
                    .evaluate_to_constant(),
            ).closeTo(left + (ind - 1) * step, 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[0][1],
                    )
                    .evaluate_to_constant(),
            ).closeTo(Math.sin(left + (ind - 1) * step), 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[1][0],
                    )
                    .evaluate_to_constant(),
            ).closeTo(left + ind * step, 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[1][1],
                    )
                    .evaluate_to_constant(),
            ).closeTo(Math.sin(left + ind * step), 1e-12);
        }

        // double number
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        count = 4;
        step = 20 / count;

        expect(
            stateVariables[await resolvePathToNodeIdx("count")].stateValues
                .value,
        ).eq(count);
        expect(
            stateVariables[await resolvePathToNodeIdx("step")].stateValues
                .value,
        ).eq(step);

        for (let ind = 1; ind <= count; ind++) {
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[0][0],
                    )
                    .evaluate_to_constant(),
            ).closeTo(left + (ind - 1) * step, 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[0][1],
                    )
                    .evaluate_to_constant(),
            ).closeTo(Math.sin(left + (ind - 1) * step), 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[1][0],
                    )
                    .evaluate_to_constant(),
            ).closeTo(left + ind * step, 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[1][1],
                    )
                    .evaluate_to_constant(),
            ).closeTo(Math.sin(left + ind * step), 1e-12);
        }

        // double number a second time
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        count = 8;
        step = 20 / count;

        expect(
            stateVariables[await resolvePathToNodeIdx("count")].stateValues
                .value,
        ).eq(count);
        expect(
            stateVariables[await resolvePathToNodeIdx("step")].stateValues
                .value,
        ).eq(step);

        for (let ind = 1; ind <= count; ind++) {
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[0][0],
                    )
                    .evaluate_to_constant(),
            ).closeTo(left + (ind - 1) * step, 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[0][1],
                    )
                    .evaluate_to_constant(),
            ).closeTo(Math.sin(left + (ind - 1) * step), 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[1][0],
                    )
                    .evaluate_to_constant(),
            ).closeTo(left + ind * step, 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[1][1],
                    )
                    .evaluate_to_constant(),
            ).closeTo(Math.sin(left + ind * step), 1e-12);
        }

        // double number a third time
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        count = 16;
        step = 20 / count;

        expect(
            stateVariables[await resolvePathToNodeIdx("count")].stateValues
                .value,
        ).eq(count);
        expect(
            stateVariables[await resolvePathToNodeIdx("step")].stateValues
                .value,
        ).eq(step);

        for (let ind = 1; ind <= count; ind++) {
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[0][0],
                    )
                    .evaluate_to_constant(),
            ).closeTo(left + (ind - 1) * step, 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[0][1],
                    )
                    .evaluate_to_constant(),
            ).closeTo(Math.sin(left + (ind - 1) * step), 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[1][0],
                    )
                    .evaluate_to_constant(),
            ).closeTo(left + ind * step, 1e-12);
            expect(
                me
                    .fromAst(
                        stateVariables[
                            await resolvePathToNodeIdx("l[" + ind + "].ls")
                        ].stateValues.endpoints[1][1],
                    )
                    .evaluate_to_constant(),
            ).closeTo(Math.sin(left + ind * step), 1e-12);
        }
    });

    it("update boolean", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <boolean name="b" />
    <updateValue name="uv" target="$b" newValue="not$b" type="boolean" >
      <label>change mind</label>
    </updateValue>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
    });

    // catch bug where componentWithSelectableType wasn't
    // converting strings to booleans correctly
    it("update boolean using string value", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <boolean name="b" />
    <updateValue name="setTrue" target="$b" newValue="true" type="boolean" >
      <label>set true</label>
    </updateValue>
    <updateValue name="setFalse" target="$b" newValue="false" type="boolean" >
      <label>set false</label>
    </updateValue>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("setTrue"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("setTrue"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("setFalse"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("setFalse"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("setTrue"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
    });

    it("update number using string value with operator", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <number name="n" >1</number>
    <updateValue name="setToSum" target="$n" newValue="1+1" type="number" >
      <label>set to 1+1</label>
    </updateValue>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(1);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("setToSum"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);
    });

    it("update property", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <point name="P">(1,2)</point>

    <updateValue name="uv1" target="$P.x" newValue="2$(P.x)" >
      <label>double</label>
    </updateValue>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .latex,
            ),
        ).eq("(1,2)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .latex,
            ),
        ).eq("(2,2)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .latex,
            ),
        ).eq("(4,2)");
    });

    async function test_update_component_index_points(
        core,
        resolvePathToNodeIdx,
    ) {
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .latex,
            ),
        ).eq("(3,2)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .latex,
            ),
        ).eq("(1,5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .latex,
            ),
        ).eq("(7,0)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .latex,
            ),
        ).eq("(3,2)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .latex,
            ),
        ).eq("(6,5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .latex,
            ),
        ).eq("(7,0)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .latex,
            ),
        ).eq("(3,2)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .latex,
            ),
        ).eq("(6,5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .latex,
            ),
        ).eq("(7,0)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .latex,
            ),
        ).eq("(3,2)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .latex,
            ),
        ).eq("(6,5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .latex,
            ),
        ).eq("(6,0)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .latex,
            ),
        ).eq("(3,2)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .latex,
            ),
        ).eq("(6,5)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .latex,
            ),
        ).eq("(6,0)");
    }

    it("update sourceIndex", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <group name="grp">
      <point name="p">(3,2)</point>
      <point name="p2">(1,5)</point>
      <point name="p3">(7,0)</point>
    </group>
    
    <collect componentType="point" from="$grp" name="col" />
  
    <updateValue name="uv1" target="$col[2].x" newValue="2$(p.x)" />
    <updateValue name="uv2" target="$col[3].x" newValue="2$(p.x)" />
    `,
        });

        await test_update_component_index_points(core, resolvePathToNodeIdx);
    });

    it("update sourceIndex of group names nothing", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <group name="grp">
      <point name="p">(3,2)</point>
      ignore me
      <point name="p2">(1,5)</point>
      ignore me too
      <point name="p3">(7,0)</point>
    </group>
    
  
    <updateValue name="uv1" target="$grp[3].x" newValue="2$(grp[1].x)" />
    <updateValue name="uv2" target="$grp[5].x" newValue="2$(grp[1].x)" />
    `,
        });

        // An index never selects a child of a `<group>` (NAMES-1.3): the targets
        // name nothing, so updating changes no point. (A `<collect>` of the
        // points is indexed in "update sourceIndex".)
        async function points() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const result: string[] = [];
            for (const name of ["p", "p2", "p3"]) {
                result.push(
                    cleanLatex(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.latex,
                    ),
                );
            }
            return result;
        }
        expect(await points()).eqls(["(3,2)", "(1,5)", "(7,0)"]);
        for (const uv of ["uv1", "uv2"]) {
            await updateValue({
                componentIdx: await resolvePathToNodeIdx(uv),
                core,
            });
            expect(await points()).eqls(["(3,2)", "(1,5)", "(7,0)"]);
        }
        const { errors, warnings } = getDiagnosticsByType(core);
        expect(errors).eqls([]);
        expect(
            warnings
                .filter((w) => w.code === "doenet-w0188")
                .map((w) => w.args?.reference)
                .sort(),
        ).eqls(["$grp[1]", "$grp[1]", "$grp[3]", "$grp[5]"]);
    });

    it("update target subnames of a group", async () => {
        // An index never selects a child of a `<group>` (NAMES-1.3), so the
        // paragraphs are reached by name
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <group name="grp">
      <p name="p1">Number <number name="n">1</number> and point <point name="p">(3,2)</point>.</p>
      <p name="p2">Text <text name="t">hello</text> and line <line name="l" through="(2,3) (1,2)" />.</p>
    </group>
    
    <updateValue name="uv1" target="$grp.p1.n" newValue="3" />
    <updateValue name="uv2" target="$grp.p1.p.y" newValue="5" />
    <updateValue name="uv3" target="$grp.p2.t.value" newValue="bye" type="text" />
    <updateValue name="uv4" target="$grp.p2.l.points[2].x" newValue="2" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("Number 1 and point (3, 2).");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("Text hello and line 0 = x - y + 1.");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("Number 3 and point (3, 2).");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("Text hello and line 0 = x - y + 1.");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("Number 3 and point (3, 5).");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("Text hello and line 0 = x - y + 1.");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv3"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("Number 3 and point (3, 5).");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("Text bye and line 0 = x - y + 1.");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv4"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq("Number 3 and point (3, 5).");
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq("Text bye and line 0 = x - 2.");
    });

    it("update propIndex", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <point name="p">(3,2,1)</point>
    
    <collect componentTypes="point" target="$grp" name="col" />
  
    <updateValue name="uv1" target="$p.xs[2]" newValue="2$(p.x)" />
    <updateValue name="uv2" target="$p.xs[3]" newValue="2$(p.x)" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .latex,
            ),
        ).eq("(3,2,1)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .latex,
            ),
        ).eq("(3,6,1)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .latex,
            ),
        ).eq("(3,6,1)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .latex,
            ),
        ).eq("(3,6,6)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .latex,
            ),
        ).eq("(3,6,6)");
    });

    it("a property after a collect names nothing; an index reaches one item (LISTS-2.3)", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <group name="grp">
      <point name="p">(3,2)</point>
      <point name="p2">(1,5)</point>
      <point name="p3">(7,0)</point>
    </group>
    
    <collect componentType="point" from="$grp" name="col" />
  
    <updateValue name="uv1" target="$col.x" newValue="2$(p.x)" />
    <updateValue name="uv2" target="$col[2].x" newValue="2$(p.x)" />
    `,
        });

        async function latexes() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return Promise.all(
                ["p", "p2", "p3"].map(async (name) =>
                    cleanLatex(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.latex,
                    ),
                ),
            );
        }

        expect(await latexes()).eqls(["(3,2)", "(1,5)", "(7,0)"]);

        // `$col.x` was every point's x (LISTS-1.3); it names nothing, reported
        // once at load (`doenet-w0200`), and the action changes nothing.
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });
        expect(await latexes()).eqls(["(3,2)", "(1,5)", "(7,0)"]);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv2"),
            core,
        });
        expect(await latexes()).eqls(["(3,2)", "(6,5)", "(7,0)"]);

        expect(
            core
                .core!.diagnostics.filter(
                    (d: any) => !d.code?.startsWith("doenet-a"),
                )
                .map((d: any) => d.code),
        ).eqls(["doenet-w0200"]);
    });

    it("update property of property", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <line through="$P $Q" name="l" />
    <point name="P">(1,2)</point>
    <point name="Q">(3,4)</point>

    <updateValue name="uv1" target="$l.point1.x" newValue="2$(P.x)" >
      <label>double</label>
    </updateValue>
    <updateValue name="uv2" target="$l.points[1].x" newValue="2$(P.x)" >
      <label>also double</label>
    </updateValue>
    <updateValue name="uv3" target="$l.points[1]" newValue="(3,7)" >
      <label>set point</label>
    </updateValue>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .latex,
            ),
        ).eq("(1,2)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .latex,
            ),
        ).eq("(2,2)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .latex,
            ),
        ).eq("(4,2)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv3"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .latex,
            ),
        ).eq("(3,7)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .latex,
            ),
        ).eq("(6,7)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .latex,
            ),
        ).eq("(12,7)");
    });

    it("chained updates", { tags: principle("ACTIONS-1.1") }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="x">x</math>
    <math name="y">y</math>
    
    <updateValue name="trip" target="$x" newValue="3$x" simplify >
      <label>update</label>
    </updateValue>
    <updateValue name="quad" target="$y" newValue="4$y" triggerWith="$trip" simplify />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("y");
        expect(
            stateVariables[await resolvePathToNodeIdx("quad")].stateValues
                .hidden,
        ).eq(true);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("trip"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("trip"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("9x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("16y");
    });

    it("chained updates on multiple sources", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="x">x</math>
    <math name="y">y</math>
    <math name="z">z</math>
    
    <updateValue name="doub" target="$z" newValue="2$z" simplify >
      <label>update</label>
    </updateValue>
    <updateValue name="trip" target="$x" newValue="3$x" simplify >
      <label>update</label>
    </updateValue>
    <updateValue name="quad" target="$y" newValue="4$y" triggerWith="$doub $trip" simplify />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("y");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("z")].stateValues
                    .latex,
            ),
        ).eq("z");
        expect(
            stateVariables[await resolvePathToNodeIdx("quad")].stateValues
                .hidden,
        ).eq(true);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("trip"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("z")].stateValues
                    .latex,
            ),
        ).eq("z");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("doub"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("16y");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("z")].stateValues
                    .latex,
            ),
        ).eq("2z");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("trip"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("9x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("64y");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("z")].stateValues
                    .latex,
            ),
        ).eq("2z");
    });

    it(
        "chained updates, copies don't copy triggers",
        { tags: [...principle("ACTIONS-2.2"), "internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p>n: <number name="n">1</number></p>
    <p>m1: <number name="m1">1</number></p>
    <p>m2: <number name="m2">1</number></p>
    
    <p><updateValue name="uv" target="$n" newValue="$n+1" /></p>
    <p><updateValue name="uv2" extend="$uv" /></p>
    <p><updateValue name="uv3" extend="$uv" /></p>
    <p name="pmacro">$uv</p>
    <updateValue triggerWith="$uv" target="$m1" newValue="$m1+1" />
    <updateValue triggerWith="$uv2" target="$m2" newValue="$m2+1" />
                    
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .value,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                    .value,
            ).eq(1);

            await updateValue({
                componentIdx: await resolvePathToNodeIdx("uv"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .value,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                    .value,
            ).eq(1);

            await updateValue({
                componentIdx: await resolvePathToNodeIdx("uv2"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .value,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                    .value,
            ).eq(2);

            await updateValue({
                componentIdx: await resolvePathToNodeIdx("uv3"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value,
            ).eq(4);
            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .value,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                    .value,
            ).eq(2);

            // Note: we expect the macro to trigger the updateValue with triggerWith="$uv"
            // because it doesn't have a name.
            let macroIdx =
                stateVariables[await resolvePathToNodeIdx("pmacro")]
                    .activeChildren[0].componentIdx;

            await updateValue({ componentIdx: macroIdx, core });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value,
            ).eq(5);
            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .value,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                    .value,
            ).eq(2);
        },
    );

    it(
        "update based on trigger",
        { tags: principle("ACTIONS-1.1") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P">(-1,2)</point>
    </graph>
    <math name="x">x</math>
    
    <updateValue name="trip" target="$x" newValue="3$x" simplify triggerWhen="$(P.x)>0 and $(P.y)>0" />
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("x");
            expect(
                stateVariables[await resolvePathToNodeIdx("trip")].stateValues
                    .hidden,
            ).eq(true);

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: -1,
                y: -7,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 3,
                y: -4,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 1,
                y: 7,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 5,
                y: 9,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: -4,
                y: 4,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: -6,
                y: 5,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 4,
                y: 2,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("9x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 9,
                y: 7,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("9x");
        },
    );

    it(
        "update triggered when click",
        { tags: principle("ACTIONS-1.1") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P">(-1,2)</point>
    </graph>
    <math name="x">x</math>
    
    <updateValue name="trip" target="$x" newValue="3$x" simplify triggerWhenObjectsClicked="$P" />
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("x");
            expect(
                stateVariables[await resolvePathToNodeIdx("trip")].stateValues
                    .hidden,
            ).eq(true);

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: -1,
                y: -7,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("x");

            await clickPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 5,
                y: 9,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            await clickPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("9x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 9,
                y: 7,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("9x");
        },
    );

    it(
        "one click on two overlapping objects of a triggered action runs it once",
        { tags: principle("ACTIONS-2.2") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <rectangle name="r" vertices="(0,0) (4,2)" filled />
      <text name="t" anchor="(2,1)">label</text>
    </graph>
    <number name="n">0</number>
    <number name="m">0</number>
    <number name="f">0</number>
    <updateValue name="incN" triggerWhenObjectsClicked="$r $t" target="$n" newValue="$n+1" />
    <updateValue name="incM" triggerWhenObjectsClicked="$t $r" target="$m" newValue="$m+1" />
    <updateValue name="incF" triggerWhenObjectsFocused="$t" triggerWhenObjectsClicked="$r" target="$f" newValue="$f+1" />
    `,
            });

            const rIdx = await resolvePathToNodeIdx("r");
            const tIdx = await resolvePathToNodeIdx("t");

            async function check(n: number, m: number, f: number) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("n")].stateValues
                        .value,
                ).eq(n);
                expect(
                    stateVariables[await resolvePathToNodeIdx("m")].stateValues
                        .value,
                ).eq(m);
                expect(
                    stateVariables[await resolvePathToNodeIdx("f")].stateValues
                        .value,
                ).eq(f);
            }

            // what the renderers send for one pointer click on the label
            async function clickLabel(gestureId?: string) {
                const extra = gestureId === undefined ? {} : { gestureId };
                await core.requestAction({
                    componentIdx: tIdx,
                    actionName: "textClicked",
                    args: { componentIdx: tIdx, ...extra },
                });
                await core.requestAction({
                    componentIdx: rIdx,
                    actionName: "polygonClicked",
                    args: { componentIdx: rIdx, ...extra },
                });
            }

            await check(0, 0, 0);

            // one gesture: each triggered action runs once
            await clickLabel("1|100");
            await check(1, 1, 1);

            // another gesture runs them again
            await clickLabel("1|200");
            await check(2, 2, 2);

            // a repeat of a gesture already handled runs nothing
            await clickLabel("1|200");
            await check(2, 2, 2);

            // without a gesture id, each object's click runs the action
            await clickLabel();
            await check(4, 4, 3);

            // a focus and a click of one gesture are not repeats of each other
            await core.requestAction({
                componentIdx: tIdx,
                actionName: "textFocused",
                args: { componentIdx: tIdx, gestureId: "1|300" },
            });
            await check(4, 4, 4);
            await core.requestAction({
                componentIdx: rIdx,
                actionName: "polygonClicked",
                args: { componentIdx: rIdx, gestureId: "1|300" },
            });
            await check(5, 5, 5);
        },
    );

    it(
        "one pointer down on two overlapping objects of a focus-triggered action runs it once",
        { tags: principle("ACTIONS-2.2") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <rectangle name="r" vertices="(0,0) (4,2)" filled />
      <text name="t" anchor="(2,1)">label</text>
    </graph>
    <number name="n">0</number>
    <updateValue triggerWhenObjectsFocused="$r $t" target="$n" newValue="$n+1" />
    `,
            });

            const rIdx = await resolvePathToNodeIdx("r");
            const tIdx = await resolvePathToNodeIdx("t");

            async function check(n: number) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("n")].stateValues
                        .value,
                ).eq(n);
            }

            // what the renderers send for one pointer down on the label
            async function pressLabel(gestureId: string) {
                await core.requestAction({
                    componentIdx: tIdx,
                    actionName: "textFocused",
                    args: { componentIdx: tIdx, gestureId },
                });
                await core.requestAction({
                    componentIdx: rIdx,
                    actionName: "polygonFocused",
                    args: { componentIdx: rIdx, gestureId },
                });
            }

            await pressLabel("1|100");
            await check(1);

            await pressLabel("1|200");
            await check(2);
        },
    );

    it(
        "update triggered when object focused",
        { tags: principle("ACTIONS-1.1") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P">(-1,2)</point>
    </graph>
    <math name="x">x</math>
    
    <updateValue name="trip" target="$x" newValue="3$x" simplify triggerWhenObjectsFocused="$P" />
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("x");
            expect(
                stateVariables[await resolvePathToNodeIdx("trip")].stateValues
                    .hidden,
            ).eq(true);

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: -1,
                y: -7,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("x");

            await focusPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 5,
                y: 9,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            await focusPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("9x");

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 9,
                y: 7,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("9x");
        },
    );

    it(
        "update triggered when objects clicked, trigger with unnamed copies",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <setup>
      <point name="P">(-1,2)</point>
    </setup>
    <graph name="graph1">
      $P
    </graph>
    <graph>
      <point extend="$P" name="P2" />
    </graph>
    <graph>
      <point extend="$P" name="point2" />
    </graph>

    <math name="x">x</math>
    
    <updateValue name="trip" target="$x" newValue="3$x" simplify triggerWhenObjectsClicked="$P" />

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let PcopyIdx =
                stateVariables[await resolvePathToNodeIdx("graph1")]
                    .activeChildren[0].componentIdx;

            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("x");
            expect(
                stateVariables[await resolvePathToNodeIdx("trip")].stateValues
                    .hidden,
            ).eq(true);

            // clicking unnamed copy triggers update

            await clickPoint({ componentIdx: PcopyIdx, core });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            // clicking extended point does not trigger update
            await clickPoint({
                componentIdx: await resolvePathToNodeIdx("P2"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            // clicking point with copySource does not trigger update
            await clickPoint({
                componentIdx: await resolvePathToNodeIdx("point2"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("3x");

            // clicking unnamed copy triggers update again
            await clickPoint({ componentIdx: PcopyIdx, core });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("x")].stateValues
                        .latex,
                ),
            ).eq("9x");
        },
    );

    it("chained updates based on trigger", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P">(-1,2)</point>
    </graph>
    <math name="x">x</math>
    <math name="y">y</math>
    
    <updateValue name="trip" target="$x" newValue="3$x" simplify triggerWhen="$(P.x)>0 and $(P.y)>0" />
    <updateValue name="quad" target="$y" newValue="4$y" simplify triggerWith="$trip"  />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("y");
        expect(
            stateVariables[await resolvePathToNodeIdx("trip")].stateValues
                .hidden,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("quad")].stateValues
                .hidden,
        ).eq(true);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1,
            y: -7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 5,
            y: 9,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -3,
            y: 4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -6,
            y: 5,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 4,
            y: 2,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("9x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("16y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 9,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("9x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("16y");
    });

    it("chained updates based on trigger on same object", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P">(-1,2)</point>
    </graph>
    <math name="x">x</math>
    
    <updateValue name="trip" target="$x" newValue="3$x" simplify triggerWhen="$(P.x)>0 and $(P.y)>0" />
    <updateValue name="quad" target="$x" newValue="4$x" simplify triggerWith="$trip"  />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            stateVariables[await resolvePathToNodeIdx("trip")].stateValues
                .hidden,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("quad")].stateValues
                .hidden,
        ).eq(true);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1,
            y: -7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("12x");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 5,
            y: 9,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("12x");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -3,
            y: 4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("12x");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -6,
            y: 5,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("12x");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 4,
            y: 2,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("144x");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 9,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("144x");
    });

    it("triggerWhen supersedes chaining", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P">(-1,2)</point>
    </graph>
    <math name="x">x</math>
    <math name="y">y</math>
    
    <updateValue name="trip" target="$x" newValue="3$x" simplify triggerWhen="$(P.x)>0 and $(P.y)>0" />
    <updateValue name="quad" target="$y" newValue="4$y" simplify triggerWith="$trip" triggerWhen="$(P.x)<0 and $(P.y)<0" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("y");
        expect(
            stateVariables[await resolvePathToNodeIdx("trip")].stateValues
                .hidden,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("quad")].stateValues
                .hidden,
        ).eq(true);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1,
            y: -7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 5,
            y: 9,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("16y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -6,
            y: -5,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("16y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 4,
            y: 2,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("9x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("16y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 9,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("9x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("16y");
    });

    async function test_trigger_set(core, resolvePathToNodeIdx) {
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(1);

        await triggerActions({
            componentIdx: await resolvePathToNodeIdx("ts"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);

        await triggerActions({
            componentIdx: await resolvePathToNodeIdx("ts"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(3);

        await triggerActions({
            componentIdx: await resolvePathToNodeIdx("ts"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello hello hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(4);
    }

    it("triggerSet", { tags: principle("ACTIONS-2.1") }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>Boolean to swap: <boolean name="b" /></p>
    <p>Say hello: <text name="hello"></text></p>
    <p>Count: <number name="n">1</number></p>

    <triggerSet name="ts">
      <label>perform updates</label>
      <updateValue target="$b" newValue="not$b" type="boolean" />
      <updateValue target="$hello" newValue="$hello hello" type="text" />
      <updateValue target="$n" newValue="$n+1" type="number" />

    </triggerSet>
    `,
        });

        await test_trigger_set(core, resolvePathToNodeIdx);
    });

    it("triggerSet and chain to updateValue", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>Boolean to swap: <boolean name="b" /></p>
    <p>Say hello: <text name="hello"></text></p>
    <p>Count: <number name="n">1</number></p>

    <triggerSet name="ts">
      <label>perform updates</label>
      <updateValue target="$b" newValue="not$b" type="boolean" />
      <updateValue target="$hello" newValue="$hello hello" type="text" />

    </triggerSet>

    <updateValue target="$n" newValue="$n+1" type="number" triggerWith="$ts" />

    `,
        });

        await test_trigger_set(core, resolvePathToNodeIdx);
    });

    it("triggerSet and chain to triggerSet", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>Boolean to swap: <boolean name="b" /></p>
    <p>Say hello: <text name="hello"></text></p>
    <p>Count: <number name="n">1</number></p>
    <p>Count down: <number name="m">5</number></p>

    <triggerSet name="ts">
      <label>perform updates</label>
      <updateValue target="$b" newValue="not$b" type="boolean" />
      <updateValue target="$hello" newValue="$hello hello" type="text" />
    </triggerSet>

    <triggerSet name="ts2" triggerWith="$ts" >
      <label>perform updates</label>
      <updateValue target="$n" newValue="$n+1" type="number"  />
      <updateValue target="$m" newValue="$m-1" type="number"  />
    </triggerSet>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("ts2")].stateValues
                .hidden,
        ).eq(true);

        await triggerActions({
            componentIdx: await resolvePathToNodeIdx("ts"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(4);

        await triggerActions({
            componentIdx: await resolvePathToNodeIdx("ts"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(3);

        await triggerActions({
            componentIdx: await resolvePathToNodeIdx("ts"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello hello hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(2);
    });

    it("triggerSet based on trigger", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <graph>
    <point name="P">(-1,2)</point>
  </graph>
  <math name="x">x</math>
  <math name="y">y</math>
  
  <triggerSet triggerWhen="$(P.x)>0 and $(P.y)>0" >
    <updateValue name="trip" target="$x" newValue="3$x" simplify />
    <updateValue name="quad" target="$y" newValue="4$y" simplify />
  </triggerSet>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("y");
        expect(
            stateVariables[await resolvePathToNodeIdx("trip")].stateValues
                .hidden,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("quad")].stateValues
                .hidden,
        ).eq(true);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1,
            y: -7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 5,
            y: 9,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -3,
            y: 4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -6,
            y: 5,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("3x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("4y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 4,
            y: 2,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("9x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("16y");

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 9,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .latex,
            ),
        ).eq("9x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .latex,
            ),
        ).eq("16y");
    });

    it("triggerWhen supersedes chaining for triggerSet", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P">(-1,2)</point>
    </graph>

    <p>Boolean to swap: <boolean name="b" /></p>
    <p>Say hello: <text name="hello"></text></p>
    <p>Count: <number name="n">1</number></p>
    <p>Count down: <number name="m">5</number></p>

    <triggerSet name="ts1" triggerWhen="$(P.x)>0 and $(P.y)>0">
      <label>perform updates</label>
      <updateValue target="$b" newValue="not$b" type="boolean" />
      <updateValue target="$hello" newValue="$hello hello" type="text" />
    </triggerSet>

    <triggerSet name="ts2" triggerWith="$ts1" triggerWhen="$(P.x)<0 and $(P.y)<0" >
      <label>perform updates</label>
      <updateValue target="$n" newValue="$n+1" type="number"  />
      <updateValue target="$m" newValue="$m-1" type="number"  />
    </triggerSet>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("ts1")].stateValues
                .hidden,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ts2")].stateValues
                .hidden,
        ).eq(true);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1,
            y: -7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(4);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(4);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(4);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 5,
            y: 9,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(4);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(3);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -6,
            y: -5,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(3);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 4,
            y: 2,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(3);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 9,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(3);
    });

    it("triggerSet supersedes triggerWhen for updateValue children", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P">(-1,2)</point>
    </graph>

    <p>Boolean to swap: <boolean name="b" /></p>
    <p>Say hello: <text name="hello"></text></p>
    <p>Count: <number name="n">1</number></p>

    <triggerSet triggerWhen="$(P.x)>0 and $(P.y)>0">
      <label>perform updates</label>
      <updateValue target="$b" newValue="not$b" type="boolean" />
      <updateValue target="$hello" newValue="$hello hello" type="text" />
      <updateValue target="$n" newValue="$n+1" type="number" triggerWhen="$(P.x)<0 and $(P.y)<0" />
    </triggerSet>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(1);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1,
            y: -7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(1);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(1);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 5,
            y: 9,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -6,
            y: -5,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 9,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(3);
    });

    it("triggerSet supersedes chaining for updateValue children", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P">(-1,2)</point>
    </graph>

    <p>Boolean to swap: <boolean name="b" /></p>
    <p>Say hello: <text name="hello"></text></p>
    <p>Count: <number name="n">1</number></p>
    <p>Count down: <number name="m">5</number></p>

    <triggerSet name="ts" triggerWhen="$(P.x)>0 and $(P.y)>0">
      <label>perform updates</label>
      <updateValue target="$b" newValue="not$b" type="boolean" />
      <updateValue target="$hello" newValue="$hello hello" type="text" />
      <updateValue target="$n" newValue="$n+1" type="number" triggerWith="$uv" />
    </triggerSet>

    <updateValue name="uv" target="$m" newValue="$m-1" type="number" triggerWhen="$(P.x)<0 and $(P.y)<0" />

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("ts")].stateValues.hidden,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("uv")].stateValues.hidden,
        ).eq(true);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1,
            y: -7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(4);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(4);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(4);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 5,
            y: 9,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(4);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -3,
            y: -4,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(3);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -6,
            y: -5,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(3);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 4,
            y: 2,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(3);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 9,
            y: 7,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("hello")].stateValues
                .value,
        ).eq(" hello hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n")].stateValues.value,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("m")].stateValues.value,
        ).eq(3);
    });

    it("update value to blank string", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <text name="t">something</text>
    <updateValue name="toBlank" type="text" target="$t" newValue="" >
      <label>setToBlank</label>
    </updateValue>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues.text,
        ).eq("something");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("toBlank"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues.text,
        ).eq("");
    });

    it("update a property that holds a whole list of coordinates", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <point name="P">(1,2)</point>
    <circle name="c" center="(3,4)" />
    <point name="Q">9</point>
    <updateValue name="uvXs" target="$P.xs" newValue="(5,6)" />
    <updateValue name="uvCenter" target="$c.center" newValue="(7,8)" />
    <updateValue name="uvOneDim" target="$Q.xs" newValue="10" />
    `,
        });

        async function check_coords(
            xs: number[],
            center: number[],
            oneDimXs: number[],
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls(xs);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("c")
                ].stateValues.center.map((v) => v.tree),
            ).eqls(center);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("Q")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls(oneDimXs);
        }

        await check_coords([1, 2], [3, 4], [9]);

        for (const name of ["uvXs", "uvCenter", "uvOneDim"]) {
            await updateValue({
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }

        // a one-entry coordinate property takes the new value whole
        await check_coords([5, 6], [7, 8], [10]);
    });

    it(
        "set a list as a whole; a property after a list names nothing (LISTS-2.3)",
        { tags: principle("ACTIONS-1.4") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <numberList name="nl">1 2</numberList>
    <textList name="tl">a b</textList>
    <pointList name="pl">(1,2) (3,4)</pointList>
    <updateValue name="uvNumbers" target="$nl" newValue="5 6" type="number" />
    <updateValue name="uvTexts" target="$tl" newValue="z" type="text" />
    <updateValue name="uvX" target="$pl.x" newValue="7" />
    <updateValue name="uvOne" target="$nl[2]" newValue="9" type="number" />
    <updateValue name="uvYs" target="$pl.xs[2]" newValue="8" />
    <updateValue name="uvOneX" target="$pl[2].x" newValue="7" />
    <graph><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
    <collect name="c" componentType="point" from="$_graph1" />
    <updateValue name="uvCollectedYs" target="$c.xs[2]" newValue="6" />
    <updateValue name="uvCollectedOneY" target="$c[1].xs[2]" newValue="6" />
    <p name="p">$nl | $tl | $pl</p>
    <p name="pAB">$A $B</p>
    `,
            });

            async function text(name = "p") {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues.text;
            }

            // A list is set as a whole, of any count (ACTIONS-1.4; each entry was set
            // to the value, LISTS-1.3). `$pl.x` was every entry's x (LISTS-1.3); it names
            // nothing now.
            for (const name of ["uvNumbers", "uvTexts", "uvX"]) {
                await updateValue({
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            expect(await text()).eq("5, 6 | z | (1, 2), (3, 4)");

            // an index picks one entry
            for (const name of ["uvOne", "uvOneX"]) {
                await updateValue({
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            expect(await text()).eq("5, 9 | z | (1, 2), (7, 4)");

            // an index on a property after a list, or a collect, names nothing
            // too; after an index into the items, it is that item's
            for (const name of ["uvYs", "uvCollectedYs", "uvCollectedOneY"]) {
                await updateValue({
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            expect(await text()).eq("5, 9 | z | (1, 2), (7, 4)");
            expect(await text("pAB")).eq("(1, 6) (3, 4)");

            expect(
                withoutTypedListTagDeprecations(core.core!.diagnostics)
                    .filter((d: any) => !d.code?.startsWith("doenet-a"))
                    .map((d: any) => d.code),
            ).eqls(["doenet-w0200", "doenet-w0200", "doenet-w0200"]);
        },
    );

    it("set a math list to blank entries", { tags: ["internal"] }, async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathList name="ml">() 3 () x+1</mathList>
    <updateValue name="uvOne" target="$ml[1]" newValue="5" />
    <updateValue name="uvReset" target="$ml" newValue="() () () ()" />
    <updateValue name="uvOneBlank" target="$ml" newValue="()" />
    `,
        });

        async function trees() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[
                await resolvePathToNodeIdx("ml")
            ].stateValues.maths.map((m) => m.tree);
        }

        expect(await trees()).eqls(["＿", 3, "＿", ["+", "x", 1]]);

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uvOne"),
            core,
        });
        expect(await trees()).eqls([5, 3, "＿", ["+", "x", 1]]);

        // the list is set as a whole (ACTIONS-1.4): four blank entries, then one
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uvReset"),
            core,
        });
        expect(await trees()).eqls(["＿", "＿", "＿", "＿"]);
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uvOneBlank"),
            core,
        });
        expect(await trees()).eqls(["＿"]);
    });

    it("updateValue warnings with invalid targets", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <number name="n">1</number>
  <p name="p">1</p>
  <line name="l" through="(1,2) (3,4)" />
  <updateValue name="uv1" target='$n.invalid' newValue="1" />
  <updateValue name="uv2" target='$p' newValue="1" />
  <updateValue name="uv3" target='$l.points[1].bad' newValue="1" />
  `,
        });

        // click the update value buttons
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv2"),
            core,
        });
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv3"),
            core,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(3);

        expect(diagnosticsByType.warnings[0].message).contain(
            'Invalid target for `<updateValue>`: cannot find a state variable named "invalid" on a `<number>`',
        );
        expect(diagnosticsByType.warnings[0].position.start.line).eq(5);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(5);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(62);

        expect(diagnosticsByType.warnings[1].message).contain(
            'Invalid target for `<updateValue>`: cannot find a state variable named "value" on a `<p>`',
        );
        expect(diagnosticsByType.warnings[1].position.start.line).eq(6);
        expect(diagnosticsByType.warnings[1].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[1].position.end.line).eq(6);
        expect(diagnosticsByType.warnings[1].position.end.column).eq(54);

        expect(diagnosticsByType.warnings[2].message).contain(
            "Invalid target for `<updateValue>`: cannot find target",
        );
        expect(diagnosticsByType.warnings[2].position.start.line).eq(7);
        expect(diagnosticsByType.warnings[2].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[2].position.end.line).eq(7);
        expect(diagnosticsByType.warnings[2].position.end.column).eq(68);
    });

    it("math in label", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <boolean name="b" />
    <updateValue target="$b" newValue="not$b" type="boolean" name="update">
      <label>we have <m>\\prod_{i=1}^3 y_i</m></label>
    </updateValue>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("update")].stateValues
                .label,
        ).eq("we have \\(\\prod_{i=1}^3 y_i\\)");
    });

    it("label is name", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <boolean name="b" />
    <updateValue target="$b" newValue="not$b" type="boolean" name="SwapIt" labelIsName />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("SwapIt")].stateValues
                .label,
        ).eq("Swap It");
    });

    it("update essential label value", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <updateValue target="$uv.label" newValue="Hello!" type="text" name="uv"  />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("uv")].stateValues.label,
        ).eq("");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("uv")].stateValues.label,
        ).eq("Hello!");
    });

    it("bug fix: no duplicate name error, #1921", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <updateValue name="uv1" target="$vt.coords" newValue="(3,4)"><label>Move tail</label></updateValue>
    <triggerSet name="ts1">
      <label>Move both</label>
      <updateValue target="$vh.coords" newValue="(5,6)" />
      <updateValue target="$vt.coords" newValue="(7,2)" />
    </triggerSet><graph>
      <vector name="v" />
    </graph><point extend="$v.tail" name="vt" /><point extend="$v.head" name="vh" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("uv1")].stateValues.label,
        ).eq("Move tail");
        expect(
            stateVariables[await resolvePathToNodeIdx("ts1")].stateValues.label,
        ).eq("Move both");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("vh")].stateValues
                    .latex,
            ),
        ).eq("(1,0)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("vt")].stateValues
                    .latex,
            ),
        ).eq("(0,0)");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("vh")].stateValues
                    .latex,
            ),
        ).eq("(4,4)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("vt")].stateValues
                    .latex,
            ),
        ).eq("(3,4)");

        await triggerActions({
            componentIdx: await resolvePathToNodeIdx("ts1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("vh")].stateValues
                    .latex,
            ),
        ).eq("(9,4)");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("vt")].stateValues
                    .latex,
            ),
        ).eq("(7,2)");
    });

    it("updateValue in graph", async () => {
        const doenetMLsnippet = `
    <p>n: <number name="n">1</number></p>
    <graph >
      <updateValue anchor="$anchorCoords1" name="item1" positionFromAnchor="$positionFromAnchor1" draggable="$draggable1" disabled="$disabled1" fixed="$fixed1" fixLocation="$fixLocation1" target="$n" newValue="$n+1"><label>increment</label></updateValue>
      <updateValue name="item2" target="$n" newValue="$n-1"><label>decrement</label></updateValue>
    </graph>
    `;
        // TODO: how to click on the buttons and test if they are disabled?

        await test_in_graph(doenetMLsnippet, moveButton);
    });

    it(
        "handle removed updateValue when shadowing",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <section name="sec">
    <group extend="$grp" name="grp2" />

    <setup>
        <group name="grp">
            <p name="p"><boolean name="show">true</boolean></p>

            <conditionalContent name="cc">
                <case condition="$show">
                    <updateValue name="uv" target="$show" type="boolean" newValue="!$show" />
                </case>
            </conditionalContent>

        </group>
    </setup>
    </section>
                    
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("grp2.p")].stateValues
                    .text,
            ).eq("true");
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("sec")
                ].activeChildren.filter((x) => x.componentIdx).length,
            ).eq(3);

            await updateValue({
                componentIdx: await resolvePathToNodeIdx("grp2.cc.uv"),
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);

            expect(
                stateVariables[await resolvePathToNodeIdx("grp2.p")].stateValues
                    .text,
            ).eq("false");
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("sec")
                ].activeChildren.filter((x) => x.componentIdx).length,
            ).eq(2);
        },
    );

    it("buttons can be styled", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup>
        <styleDefinition styleNumber="1" fillColor="green" />
        <styleDefinition styleNumber="2" fillColor="yellow" />
    </setup>

    <updateValue name="uv1" />
    <updateValue name="uv2" styleNumber="2" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("uv1")].stateValues
                .selectedStyle.fillColor,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("uv2")].stateValues
                .selectedStyle.fillColor,
        ).eq("yellow");
    });

    it(
        "a disabled updateValue does not update, whether clicked or triggered",
        { tags: principle("ACTIONS-1.1") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P">(1,2)</point>
    </graph>
    <booleanInput name="dis" prefill="true" />
    <booleanInput name="b" />
    <number name="n1">0</number>
    <number name="n2">0</number>
    <number name="n3">0</number>
    <number name="n4">0</number>
    <number name="n5">0</number>
    <number name="n6">0</number>

    <updateValue name="uv1" target="$n1" newValue="$n1+1" disabled="$dis" />
    <updateValue target="$n2" newValue="$n2+1" triggerWhen="$b" disabled="$dis" />
    <updateValue target="$n3" newValue="$n3+1" triggerWhenObjectsClicked="$P" disabled="$dis" />
    <updateValue target="$n4" newValue="$n4+1" triggerWhenObjectsFocused="$P" disabled="$dis" />
    <updateValue target="$n5" newValue="$n5+1" triggerWith="$b" disabled="$dis" />
    <updateValue target="$n6" newValue="$n6+1" triggerWith="$uv1" />
    `,
            });

            const PIdx = await resolvePathToNodeIdx("P");
            const bIdx = await resolvePathToNodeIdx("b");

            async function check(expected: number[]) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (const [ind, value] of expected.entries()) {
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(`n${ind + 1}`)
                        ].stateValues.value,
                        `n${ind + 1}`,
                    ).eq(value);
                }
            }

            async function fireAll() {
                await updateValue({
                    componentIdx: await resolvePathToNodeIdx("uv1"),
                    core,
                });
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: bIdx,
                    core,
                });
                await updateBooleanInputValue({
                    boolean: false,
                    componentIdx: bIdx,
                    core,
                });
                await clickPoint({ componentIdx: PIdx, core });
                await focusPoint({ componentIdx: PIdx, core });
            }

            // Disabled: neither the button nor any trigger updates, and the
            // updateValue chained to the disabled button does not run either.
            await fireAll();
            await check([0, 0, 0, 0, 0, 0]);

            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("dis"),
                core,
            });

            // `triggerWith="$b"` fires on both changes of `b`
            await fireAll();
            await check([1, 1, 1, 1, 2, 1]);
        },
    );

    describe(
        "a target that is a container of several things is a warning at load (#2554 item 2)",
        { tags: principle("LISTS-2.4") },
        () => {
            // A `<group>` of several components, or a `<repeat>`, which makes an
            // item for each iteration, has no one value (LISTS-2.4), so the
            // `<updateValue>` does nothing, and says so when the document loads
            // (DIAGNOSTICS-2.1), once, not again when it acts.
            const cases = [
                {
                    name: "a group of two inputs",
                    target: "$g",
                    content: `<group name="g"><mathInput name="a" prefill="1"/><mathInput name="b" prefill="2"/></group>`,
                    container: "group",
                    count: 2,
                },
                {
                    name: "a group of two numbers",
                    target: "$g",
                    content: `<group name="g"><number name="a">1</number><number name="b">2</number></group>`,
                    container: "group",
                    count: 2,
                },
                {
                    name: "a repeat of inputs",
                    target: "$r",
                    content: `<repeat name="r" for="1 2" valueName="v"><mathInput name="a" prefill="1"/></repeat>`,
                    container: "repeat",
                    count: 0,
                },
                {
                    name: "a repeatForSequence of numbers",
                    target: "$r",
                    content: `<repeatForSequence name="r" from="1" to="2" valueName="v"><number name="a">1</number></repeatForSequence>`,
                    container: "repeat",
                    count: 0,
                },
            ];
            for (const { name, target, content, container, count } of cases) {
                it(name, async () => {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `${content}
    <updateValue name="uv" target="${target}" newValue="7" />`,
                        },
                    );
                    function warnings() {
                        return getDiagnosticsByType(core).warnings.filter(
                            (w: any) =>
                                w.code === "doenet-w0195" ||
                                w.code === "doenet-w0044",
                        );
                    }
                    const atLoad = warnings();
                    expect(atLoad.map((w: any) => w.code)).eqls([
                        "doenet-w0195",
                    ]);
                    expect(atLoad[0].args).toMatchObject({
                        componentType: "updateValue",
                        reference: target,
                        container,
                        count,
                    });
                    expect(atLoad[0].position.start.line).eq(2);

                    await updateValue({
                        componentIdx: await resolvePathToNodeIdx("uv"),
                        core,
                    });
                    expect(warnings().map((w: any) => w.code)).eqls([
                        "doenet-w0195",
                    ]);
                });
            }

            it("a target that names what it changes is not", async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
    <group name="g"><number name="a">1</number><number name="b">2</number></group>
    <group name="g1"><number name="c">1</number></group>
    <repeat name="r" for="1 2" valueName="v"><number name="x">3</number></repeat>
    <updateValue name="uv1" target="$g.a" newValue="7" />
    <updateValue name="uv2" target="$r[1].x" newValue="8" />
    <updateValue name="uv3" target="$g1" newValue="9" />
    <updateValue name="uv4" target="$g.value" newValue="9" />
    `,
                });
                expect(
                    getDiagnosticsByType(core).warnings.filter(
                        (w: any) => w.code === "doenet-w0195",
                    ),
                ).eqls([]);
                await updateValue({
                    componentIdx: await resolvePathToNodeIdx("uv1"),
                    core,
                });
                await updateValue({
                    componentIdx: await resolvePathToNodeIdx("uv2"),
                    core,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("g.a")]
                        .stateValues.value,
                ).eq(7);
                expect(
                    stateVariables[await resolvePathToNodeIdx("r[1].x")]
                        .stateValues.value,
                ).eq(8);
            });
        },
    );

    describe(
        "newValue is read as the target's type (ACTIONS-1.3, #2607)",
        { tags: principle("ACTIONS-1.3") },
        () => {
            /** Act on each `<updateValue>` in `acts`, in order, and read `names`. */
            async function run(
                doenetML: string,
                acts: string[],
                names: string[],
            ) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                for (const name of acts) {
                    await updateValue({
                        componentIdx: await resolvePathToNodeIdx(name),
                        core,
                    });
                }
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const values: any[] = [];
                for (const name of names) {
                    const value =
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.value;
                    values.push(value?.tree ?? value);
                }
                const diagnostics = getDiagnosticsByType(core);
                return {
                    values,
                    stateVariables,
                    resolvePathToNodeIdx,
                    errors: diagnostics.errors.map((d: any) => d.code),
                    warnings: diagnostics.warnings.map((d: any) => d.code),
                    warningMessages: diagnostics.warnings.map(
                        (d: any) => d.message,
                    ),
                };
            }

            it("a boolean, without type", async () => {
                const r = await run(
                    `
    <boolean name="b">false</boolean>
    <boolean name="c">true</boolean>
    <updateValue name="u1" target="$b" newValue="true"/>
    <updateValue name="u2" target="$c" newValue="false"/>
    `,
                    ["u1", "u2"],
                    ["b", "c"],
                );
                expect(r.values).eqls([true, false]);
                expect(r.errors).eqls([]);
                expect(r.warnings).eqls([]);
            });

            it("a boolean input, as itself, its value, and through a boolean", async () => {
                const r = await run(
                    `
    <booleanInput name="bi1" prefill="true"/>
    <booleanInput name="bi2" prefill="true"/>
    <booleanInput name="bi3" prefill="true"/>
    <boolean name="b">$bi3</boolean>
    <updateValue name="u1" target="$bi1" newValue="false"/>
    <updateValue name="u2" target="$bi2.value" newValue="false"/>
    <updateValue name="u3" target="$b" newValue="false"/>
    `,
                    ["u1", "u2", "u3"],
                    ["bi1", "bi2", "bi3", "b"],
                );
                expect(r.values).eqls([false, false, false, false]);
                expect(r.errors).eqls([]);
            });

            it("a text, a text input and a code editor", async () => {
                for (const target of [
                    "$t",
                    "$ti",
                    "$ti.value",
                    "$ti.immediateValue",
                    "$ce",
                ]) {
                    const r = await run(
                        `
    <text name="t">hi</text>
    <textInput name="ti" prefill="hi"/>
    <codeEditor name="ce" prefill="hi"/>
    <updateValue name="uv" target="${target}" newValue="bye now"/>
    `,
                        ["uv"],
                        ["t", "ti", "ce"],
                    );
                    const name = target.slice(1).split(".")[0];
                    // an input's `immediateValue` is what is typed, not yet
                    // entered as its `value`
                    const entered = target !== "$ti.immediateValue";
                    const expected = ["t", "ti", "ce"].map((n) =>
                        n === name && entered ? "bye now" : "hi",
                    );
                    expect(r.values, target).eqls(expected);
                    expect(r.errors, target).eqls([]);
                    if (name === "ti") {
                        const ti =
                            r.stateVariables[await r.resolvePathToNodeIdx("ti")]
                                .stateValues;
                        expect(ti.immediateValue, target).eq("bye now");
                        expect(ti.numWords, target).eq(entered ? 2 : 1);
                    }
                }
            });

            it("a number, a math and a property keep working", async () => {
                const r = await run(
                    `
    <number name="n">1</number>
    <math name="m">x</math>
    <point name="P">(1,2)</point>
    <updateValue name="u1" target="$n" newValue="$n+1"/>
    <updateValue name="u2" target="$m" newValue="$m+y"/>
    <updateValue name="u3" target="$P.x" newValue="5"/>
    `,
                    ["u1", "u2", "u3"],
                    ["n", "m"],
                );
                expect(r.values).eqls([2, ["+", "x", "y"]]);
                const P =
                    r.stateVariables[await r.resolvePathToNodeIdx("P")]
                        .stateValues;
                expect(P.xs.map((x: any) => x.tree)).eqls([5, 2]);
                expect(r.errors).eqls([]);
            });

            it("a label, its own and a point's", async () => {
                const r = await run(
                    `
    <label name="l">Hello</label>
    <point name="P"><label>A</label></point>
    <updateValue name="u1" target="$l" newValue="Bye now"/>
    <updateValue name="u2" target="$P.label" newValue="B c"/>
    `,
                    ["u1", "u2"],
                    ["l"],
                );
                expect(r.values).eqls(["Bye now"]);
                expect(
                    r.stateVariables[await r.resolvePathToNodeIdx("P")]
                        .stateValues.label,
                ).eq("B c");
                expect(r.errors).eqls([]);
            });

            it("a math read into a text target is its text", async () => {
                const r = await run(
                    `
    <math name="m">x^2</math>
    <text name="t">hi</text>
    <updateValue name="uv" target="$t" newValue="$m"/>
    `,
                    ["uv"],
                    ["t"],
                );
                expect(r.values).eqls(["x²"]);
                expect(r.errors).eqls([]);
            });

            it("true on a number target is a type mix, a blank", async () => {
                const r = await run(
                    `
    <number name="n">1</number>
    <number name="n2">1</number>
    <boolean name="b">true</boolean>
    <updateValue name="u1" target="$n" newValue="true"/>
    <updateValue name="u2" target="$n2" newValue="$b"/>
    `,
                    ["u1", "u2"],
                    ["n", "n2"],
                );
                expect(r.values).eqls([NaN, NaN]);
                expect(r.warnings).eqls(["doenet-w0203", "doenet-w0203"]);
            });

            it("true on a math target is a blank too, not the product of its letters", async () => {
                const r = await run(
                    `
    <math name="m">1</math>
    <point name="P">(1,2)</point>
    <updateValue name="u1" target="$m" newValue=" TRUE "/>
    <updateValue name="u2" target="$P.x" newValue="false"/>
    `,
                    ["u1", "u2"],
                    ["m"],
                );
                expect(r.values).eqls(["＿"]);
                const P =
                    r.stateVariables[await r.resolvePathToNodeIdx("P")]
                        .stateValues;
                expect(P.xs.map((x: any) => x.tree)).eqls(["＿", 2]);
                expect(r.warnings).eqls(["doenet-w0203", "doenet-w0203"]);
                // quoted as written
                expect(r.warningMessages[0]).contains("`TRUE`");
            });

            it("a written type that agrees is allowed; one that disagrees is an error and ignored", async () => {
                const r = await run(
                    `
    <boolean name="b">false</boolean>
    <number name="n">1</number>
    <math name="m">1</math>
    <text name="t">a</text>
    <updateValue name="u1" target="$b" newValue="true" type="boolean"/>
    <updateValue name="u2" target="$n" newValue="1+1" type="math"/>
    <updateValue name="u3" target="$m" newValue="x+y" type="number"/>
    <updateValue name="u4" target="$t" newValue="b c" type="Text"/>
    <updateValue name="u5" target="$t" newValue="d e" type="math"/>
    <updateValue name="u6" target="$t" newValue="f g" type="banana"/>
    `,
                    ["u1", "u2", "u3", "u4"],
                    ["b", "n", "m", "t"],
                );
                // a number and a math agree, and the target's type is used
                expect(r.values).eqls([true, 2, ["+", "x", "y"], "b c"]);
                expect(r.errors).eqls(["doenet-e0096", "doenet-e0096"]);

                const r2 = await run(
                    `
    <text name="t">a</text>
    <updateValue name="u5" target="$t" newValue="d e" type="math"/>
    `,
                    ["u5"],
                    ["t"],
                );
                expect(r2.values).eqls(["d e"]);
            });

            it("targets of two types are an error at load, and change nothing", async () => {
                const r = await run(
                    `
    <booleanInput name="bi"/>
    <conditionalContent name="cc">
      <case condition="$bi"><number name="n">1</number></case>
      <else><boolean name="b">false</boolean></else>
    </conditionalContent>
    <updateValue name="uv" target="$cc" newValue="true"/>
    `,
                    ["uv"],
                    ["cc.b"],
                );
                expect(r.values).eqls([false]);
                expect(r.errors).eqls(["doenet-e0097"]);

                // with the number shown, a value it would take is not set either
                const r2 = await run(
                    `
    <booleanInput name="bi" prefill="true"/>
    <conditionalContent name="cc">
      <case condition="$bi"><number name="n">1</number></case>
      <else><boolean name="b">false</boolean></else>
    </conditionalContent>
    <updateValue name="uv" target="$cc" newValue="5"/>
    `,
                    ["uv"],
                    ["cc.n"],
                );
                expect(r2.values).eqls([1]);
                expect(r2.errors).eqls(["doenet-e0097"]);
            });

            it("cases and options of one type decide it", async () => {
                const r = await run(
                    `
    <booleanInput name="bi" prefill="true"/>
    <conditionalContent name="cc">
      <case condition="$bi"><boolean name="b">false</boolean></case>
      <else><boolean name="c">false</boolean></else>
    </conditionalContent>
    <select name="s"><option><text name="t">a</text></option></select>
    <updateValue name="u1" target="$cc" newValue="true"/>
    <updateValue name="u2" target="$s" newValue="b c"/>
    `,
                    ["u1", "u2"],
                    ["cc.b", "s.t"],
                );
                expect(r.values).eqls([true, "b c"]);
                expect(r.errors).eqls([]);
            });

            it(
                "through a wrapper, an iteration and a list",
                { tags: ["internal"] },
                async () => {
                    const r = await run(
                        `
    <group name="g"><boolean name="b1">false</boolean></group>
    <repeat name="r" for="1 2" valueName="v"><boolean name="b">false</boolean></repeat>
    <booleanList name="bl">false false</booleanList>
    <textList name="tl">a b</textList>
    <updateValue name="u1" target="$g" newValue="true"/>
    <updateValue name="u2" target="$r[1]" newValue="true"/>
    <updateValue name="u3" target="$r[2].b" newValue="true"/>
    <updateValue name="u4" target="$bl" newValue="true"/>
    <updateValue name="u5" target="$tl[2]" newValue="c d"/>
    <number name="i">2</number>
    <repeat name="r2" for="1 2" valueName="v"><p><boolean name="b">false</boolean></p></repeat>
    <updateValue name="u6" target="$r2[$i].b" newValue="true"/>
    `,
                        ["u1", "u2", "u3", "u4", "u5", "u6"],
                        ["b1", "r[1].b", "r[2].b", "r2[1].b", "r2[2].b"],
                    );
                    // an index that is not a literal, and a name held deeper in
                    // the iteration
                    expect(r.values).eqls([true, true, true, false, true]);
                    const lists = (name: string) =>
                        r
                            .resolvePathToNodeIdx(name)
                            .then(
                                (idx: number) =>
                                    r.stateVariables[idx].stateValues,
                            );
                    // a list is set as a whole (ACTIONS-1.4): `true` is one entry
                    expect((await lists("bl")).booleans).eqls([true]);
                    expect((await lists("tl")).texts).eqls(["a", "c d"]);
                    expect(r.errors).eqls([]);
                },
            );

            it("a target whose content is made as the document runs is read as the written type, or as a math", async () => {
                // what a `<collect>` holds is not known when the document
                // loads; an item of it is a target (the whole collect takes no
                // value, ACTIONS-1.4: `updateValueList.test.ts`)
                const r = await run(
                    `
    <p name="p"><math name="m">1</math><text name="t">a</text></p>
    <collect name="cm" from="$p" componentType="math"/>
    <collect name="ct" from="$p" componentType="text"/>
    <updateValue name="u1" target="$cm[1]" newValue="x+1"/>
    <updateValue name="u2" target="$ct[1]" newValue="b c" type="text"/>
    `,
                    ["u1", "u2"],
                    ["m", "t"],
                );
                expect(r.values).eqls([["+", "x", 1], "b c"]);
                expect(r.errors).eqls([]);
            });
        },
    );

    describe("a target reaches the component a wrapper stands for, and an item by index (#2598 items 1 and 2, LISTS-2.3)", () => {
        // A wrapper holding one component stands for it (LISTS-2.4), and a name
        // or a property after a collection is the collection's own (LISTS-2.3,
        // LISTS-2.3), so anything else names nothing, reported once at load
        // (`doenet-w0200`), and an index reaches one item: an action's
        // target is no exception.
        async function setup(doenetML: string) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            return {
                core,
                idx: (name: string) => resolvePathToNodeIdx(name),
                async act(name: string) {
                    await updateValue({
                        componentIdx: await resolvePathToNodeIdx(name),
                        core,
                    });
                },
                async values(names: string[]) {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const values = [];
                    for (const name of names) {
                        const value =
                            stateVariables[await resolvePathToNodeIdx(name)]
                                .stateValues.value;
                        values.push(value?.tree ?? value);
                    }
                    return values;
                },
                warnings() {
                    return getDiagnosticsByType(core).warnings.map(
                        (w: any) => w.code,
                    );
                },
            };
        }

        it(
            "a group holding one input, and its value",
            { tags: principle("LISTS-2.4") },
            async () => {
                const h = await setup(`
    <group name="g"><mathInput name="a" prefill="1"/></group>
    <group name="g2">
      <number name="n">1</number>
    </group>
    <updateValue name="uv1" target="$g" newValue="7" />
    <updateValue name="uv2" target="$g2.value" newValue="8" />
    `);
                await h.act("uv1");
                await h.act("uv2");
                expect(await h.values(["a", "n"])).eqls([7, 8]);
                expect(h.warnings()).eqls([]);
            },
        );

        it(
            "a group of one holding a group of one",
            { tags: principle("LISTS-2.4") },
            async () => {
                const h = await setup(`
    <group name="g"><group><number name="n">1</number></group></group>
    <updateValue name="uv" target="$g" newValue="7" />
    `);
                await h.act("uv");
                expect(await h.values(["n"])).eqls([7]);
                expect(h.warnings()).eqls([]);
            },
        );

        it(
            "an iteration holding one number",
            { tags: principle("LISTS-2.4") },
            async () => {
                const h = await setup(`
    <repeat name="r" for="1 2" valueName="v"><number name="n">$v</number></repeat>
    <repeatForSequence name="s" from="1" to="2"><number name="m">0</number></repeatForSequence>
    <updateValue name="uv1" target="$r[1]" newValue="7" />
    <updateValue name="uv2" target="$s[2]" newValue="8" />
    `);
                await h.act("uv1");
                await h.act("uv2");
                expect(
                    await h.values(["r[1].n", "r[2].n", "s[1].m", "s[2].m"]),
                ).eqls([7, 2, 0, 8]);
                expect(h.warnings()).eqls([]);
            },
        );

        it(
            "a pick holding one number, and a shown case holding one",
            { tags: principle("LISTS-2.4") },
            async () => {
                const h = await setup(`
    <select name="s"><option><number name="n">1</number></option></select>
    <booleanInput name="b" prefill="true"/>
    <conditionalContent name="cc"><case condition="$b"><number name="m">2</number></case></conditionalContent>
    <updateValue name="uv1" target="$s" newValue="7" />
    <updateValue name="uv2" target="$cc" newValue="8" />
    `);
                await h.act("uv1");
                await h.act("uv2");
                expect(await h.values(["s.n", "cc.m"])).eqls([7, 8]);
                expect(h.warnings()).eqls([]);
            },
        );

        it(
            "a name after a repeat names nothing; an index reaches one iteration's component",
            { tags: principle("LISTS-2.3", "ACTIONS-1.4") },
            async () => {
                const h = await setup(`
    <repeat name="r" for="1 2 3" valueName="v"><mathInput name="mi" prefill="$v"/><text>x</text></repeat>
    <updateValue name="uv1" target="$r.mi" newValue="7" />
    <updateValue name="uv2" target="$r.mi.value" newValue="8" />
    <updateValue name="uv3" target="$r[2].mi" newValue="7" />
    <updateValue name="uv4" target="$r[3].mi.value" newValue="8" />
    `);
                // `$r.mi` was every iteration's `mi` (#2611)
                await h.act("uv1");
                await h.act("uv2");
                expect(await h.values(["r[1].mi", "r[2].mi", "r[3].mi"])).eqls([
                    1, 2, 3,
                ]);
                await h.act("uv3");
                await h.act("uv4");
                expect(await h.values(["r[1].mi", "r[2].mi", "r[3].mi"])).eqls([
                    1, 7, 8,
                ]);
                expect(h.warnings()).eqls(["doenet-w0200", "doenet-w0200"]);
            },
        );

        it(
            "a name after a select of several names nothing; an index reaches one pick's component",
            { tags: principle("LISTS-2.3") },
            async () => {
                const h = await setup(`
    <select name="s" numToSelect="2">
      <option><number name="n">1</number><text>a</text></option>
      <option><number name="n">2</number><text>b</text></option>
    </select>
    <updateValue name="uv1" target="$s.n" newValue="7" />
    <updateValue name="uv2" target="$s[2].n" newValue="7" />
    `);
                const before = await h.values(["s[1].n", "s[2].n"]);
                await h.act("uv1");
                expect(await h.values(["s[1].n", "s[2].n"])).eqls(before);
                await h.act("uv2");
                expect(await h.values(["s[1].n", "s[2].n"])).eqls([
                    before[0],
                    7,
                ]);
                expect(h.warnings()).eqls(["doenet-w0200"]);
            },
        );

        it(
            "a property after a repeat names nothing; after an index it is the iteration's one component's",
            { tags: principle("LISTS-2.3") },
            async () => {
                const h = await setup(`
    <repeat name="r" for="1 2" valueName="v"><number name="n">$v</number></repeat>
    <updateValue name="uv1" target="$r.value" newValue="7" />
    <updateValue name="uv2" target="$r[2].value" newValue="7" />
    `);
                await h.act("uv1");
                expect(await h.values(["r[1].n", "r[2].n"])).eqls([1, 2]);
                await h.act("uv2");
                expect(await h.values(["r[1].n", "r[2].n"])).eqls([1, 7]);
                expect(h.warnings()).eqls(["doenet-w0200"]);
            },
        );

        it(
            "a name an iteration lacks changes nothing, with a warning",
            { tags: principle("LISTS-2.3") },
            async () => {
                const h = await setup(`
    <repeat name="r" for="1 2" valueName="v"><number name="n">$v</number></repeat>
    <updateValue name="uv" target="$r[1].n.nope" newValue="7" />
    `);
                await h.act("uv");
                expect(await h.values(["r[1].n", "r[2].n"])).eqls([1, 2]);
                expect(h.warnings()).contains("doenet-w0044");
            },
        );

        it(
            "a wrapper of several is still only a container",
            { tags: principle("LISTS-2.4") },
            async () => {
                // `$g.value` and `$r[1].value` name nothing in a wrapper of
                // several (LISTS-2.4), and a bare `$r` is `w0195` at load
                const h = await setup(`
    <group name="g"><number name="a">1</number><number name="b">2</number></group>
    <repeat name="r" for="1 2" valueName="v"><number name="n">$v</number><number name="m">0</number></repeat>
    <repeat name="r1" for="1 2" valueName="v"><number name="k">$v</number></repeat>
    <updateValue name="uv1" target="$g.value" newValue="7" />
    <updateValue name="uv2" target="$r[1].value" newValue="7" />
    <updateValue name="uv3" target="$r1" newValue="7" />
    `);
                expect(h.warnings()).eqls(["doenet-w0195"]);
                await h.act("uv1");
                await h.act("uv2");
                await h.act("uv3");
                expect(
                    await h.values([
                        "g.a",
                        "g.b",
                        "r[1].n",
                        "r[2].m",
                        "r1[1].k",
                        "r1[2].k",
                    ]),
                ).eqls([1, 2, 1, 0, 1, 2]);
                expect(
                    h.warnings().filter((c) => c === "doenet-w0044").length,
                ).gt(0);
            },
        );

        it(
            "an animateFromSequence follows the same rules",
            { tags: principle("LISTS-2.3", "LISTS-2.4") },
            async () => {
                const h = await setup(`
    <group name="g"><number name="n">1</number></group>
    <repeat name="r" for="1 2" valueName="v"><number name="m">0</number></repeat>
    <animateFromSequence name="a1" target="$g" from="1" to="5" animationOn />
    <animateFromSequence name="a2" target="$r.m" from="1" to="5" animationOn />
    <animateFromSequence name="a3" target="$r[2].m" from="1" to="5" animationOn />
    `);
                for (const name of ["a1", "a2", "a3"]) {
                    await h.core.requestAction({
                        componentIdx: await h.idx(name),
                        actionName: "advanceAnimation",
                        args: { previousAnimationId: "a frame" },
                    });
                }
                // `$r.m` names nothing (LISTS-2.3); it was every iteration's `m`
                expect(await h.values(["n", "r[1].m", "r[2].m"])).eqls([
                    2, 0, 2,
                ]);
                expect(h.warnings()).eqls(["doenet-w0200"]);
            },
        );

        it(
            "a setting of the wrapper's own is the wrapper's",
            { tags: principle("LISTS-2.4") },
            async () => {
                const h = await setup(`
    <group name="g"><number name="n">1</number></group>
    <updateValue name="uv" target="$g.hide" newValue="true" type="boolean" />
    `);
                await h.act("uv");
                const stateVariables = await h.core.returnAllStateVariables(
                    false,
                    true,
                );
                const g = Object.values(stateVariables).find(
                    (c: any) => c.componentType === "group",
                ) as any;
                expect(g.stateValues.hide).eq(true);
                expect(h.warnings()).eqls([]);
            },
        );
    });
});
