import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { data_format_version } from "@doenet/utils";
import {
    createJavascriptHeadlessCore,
    createJavascriptHeadlessCoreFactory,
    HEADLESS_DEFAULT_FLAGS,
} from "../../headless";
import { defaultFlags } from "../../../../doenetml-legacy/src/flags";
import { principle } from "../principles/principle";

const wasm = fs.readFileSync(
    path.resolve(
        import.meta.dirname,
        "../../../../doenetml-worker-rust/lib-js-wasm-binding/pkg/lib_doenetml_worker_bg.wasm",
    ),
);

function create(doenetML: string, options: Record<string, any> = {}) {
    return createJavascriptHeadlessCore({ doenetML, wasm, ...options });
}

async function typeMath(
    core: Awaited<ReturnType<typeof create>>,
    componentIdx: number,
    latex: string,
) {
    await core.dispatchAction({
        componentIdx,
        actionName: "updateRawValue",
        args: { rawRendererValue: latex },
    });
    await core.dispatchAction({ componentIdx, actionName: "updateValue" });
}

describe("JavaScript headless core @group4", () => {
    it("has a flag for every flag the viewer has", () => {
        expect(Object.keys(HEADLESS_DEFAULT_FLAGS).sort()).toEqual(
            Object.keys(defaultFlags).sort(),
        );
    });

    it("runs with the viewer's default flags but for the events it sends", () => {
        // A flag whose default differs is a document that behaves differently
        // when graded than when viewed, so a change to the viewer's defaults
        // fails here until it is decided for the headless core too.
        expect(HEADLESS_DEFAULT_FLAGS).toEqual({
            ...defaultFlags,
            allowSaveEvents: false,
        });
    });

    it(
        "reports what it is and that it loads state only at creation",
        { tags: ["internal"] },
        async () => {
            const core = await create(
                `<selectFromSequence name="s" from="1" to="4" />`,
                { variantIndex: 3 },
            );
            expect(core.capabilities.loadState).toBe(false);
            expect(core.loadState).toBeUndefined();
            expect(
                createJavascriptHeadlessCoreFactory({ wasm }).dataFormatVersion,
            ).toBe(data_format_version);
            expect(core.numVariants).toBe(4);
            expect(core.variantNames).toEqual(["a", "b", "c", "d"]);
            expect(core.variantIndex).toBe(3);
            await core.terminate();
        },
    );

    it(
        "reads answers with their stable keys, inputs, and stored and recomputed credit",
        { tags: ["internal"] },
        async () => {
            const core = await create(`
    <answer name="ans">x</answer>
    <section><answer>y</answer></section>
    <p name="d"><answer name="dup">1</answer></p>
    <p name="e"><answer name="dup">2</answer></p>
    <group name="h"><answer name="inGroup">z</answer></group>
    `);
            const answers = await core.getAnswers();
            expect(answers.map((a) => a.stableKey)).toEqual([
                "ans",
                null,
                "d.dup",
                "e.dup",
                "inGroup",
            ]);
            expect(answers[0].position?.start.line).toBe(2);
            for (const answer of answers) {
                expect(answer.componentType).toBe("answer");
                expect(answer.inputs.map((i) => i.componentType)).toEqual([
                    "mathInput",
                ]);
                expect(answer.creditAchievedIfSubmit).toBe(0);
                expect(answer.stored).toEqual({
                    creditAchieved: 0,
                    numSubmissions: 0,
                });
            }

            // Typing changes the recomputed credit and leaves the stored one
            await typeMath(core, answers[0].inputs[0].componentIdx, "x");
            const [typed] = await core.getAnswers();
            expect(typed.creditAchievedIfSubmit).toBe(1);
            expect(typed.stored).toEqual({
                creditAchieved: 0,
                numSubmissions: 0,
            });

            await core.dispatchAction({
                componentIdx: typed.componentIdx,
                actionName: "submitAnswer",
            });
            const [submitted] = await core.getAnswers();
            expect(submitted.stored).toEqual({
                creditAchieved: 1,
                numSubmissions: 1,
            });
            expect(await core.getDocumentCredit()).toEqual({
                creditAchievedIfSubmit: 0.2,
                stored: { creditAchieved: 0.2 },
            });
            await core.terminate();
        },
    );

    it(
        "reports answers in document order, not source order, and not a copy that shadows one",
        { tags: ["internal"] },
        async () => {
            const core = await create(`
    <repeat name="r" for="1 2" valueName="v">
        <answer name="a">$v</answer><answer name="b">$v</answer>
    </repeat>
    <answer name="c">x</answer>
    $c
    <answer name="d" copy="$c" />
    `);
            expect((await core.getAnswers()).map((a) => a.stableKey)).toEqual([
                "r[1].a",
                "r[1].b",
                "r[2].a",
                "r[2].b",
                "c",
                "d",
            ]);
            await core.terminate();

            // A select's options come in the order selected. Variant 1 selects
            // the second option and then the first.
            const select = await create(`
    <select name="s" numToSelect="2">
        <option><answer name="a">x</answer></option>
        <option><answer name="a">y</answer></option>
        <option><answer name="a">z</answer></option>
    </select>
    `);
            const answers = await select.getAnswers();
            expect(answers.map((a) => a.stableKey)).toEqual([
                "s[1].a",
                "s[2].a",
            ]);
            expect(answers[0].position!.start.offset).toBeGreaterThan(
                answers[1].position!.start.offset,
            );
            await select.terminate();
        },
    );

    it(
        "resolves paths from the root, telling missing from not unique",
        { tags: ["internal"] },
        async () => {
            const core = await create(`
    <text name="t" /><text name="t" />
    <repeatForSequence name="r" length="3" valueName="v">
      <group name="g"><p name="p">$v <mathInput name="mi" /></p></group>
    </repeatForSequence>
    `);
            expect(await core.resolvePath("t")).toEqual({
                status: "notUnique",
            });
            expect(await core.resolvePath("nothing")).toEqual({
                status: "notFound",
            });
            expect(await core.resolvePath("r[5].g.p")).toEqual({
                status: "notFound",
            });
            const resolved = await core.resolvePath("$r[2].g.mi");
            expect(resolved.status).toBe("resolved");
            if (resolved.status === "resolved") {
                expect(resolved.component.componentType).toBe("mathInput");
            }
            await expect(core.resolvePath("r[2]..g")).rejects.toThrow(
                "is not a path",
            );
            await core.terminate();
        },
    );

    it("reads children and properties", { tags: ["internal"] }, async () => {
        const core = await create(
            `<matrixInput name="m" numRows="2" numColumns="3" />`,
        );
        const resolved = await core.resolvePath("m");
        if (resolved.status !== "resolved") {
            throw Error("not resolved");
        }
        const idx = resolved.component.componentIdx;
        expect(await core.readProperties(idx, ["numRows", "noSuch"])).toEqual({
            numRows: 2,
        });
        const children = await core.getChildren(idx);
        expect(children.length).toBe(6);
        await core.terminate();
    });

    it("reads public properties only", { tags: ["internal"] }, async () => {
        const core = await create(
            `<choiceInput name="ci"><choice disabled>a</choice><choice>b</choice></choiceInput>`,
        );
        const resolved = await core.resolvePath("ci");
        if (resolved.status !== "resolved") {
            throw Error("not resolved");
        }
        const idx = resolved.component.componentIdx;
        // `choicesDisabled` is a state variable the core keeps for its
        // renderer, not a property of the document, so it is absent like
        // an unknown name.
        expect(
            await core.readProperties(idx, ["numChoices", "choicesDisabled"]),
        ).toEqual({ numChoices: 2 });
        await core.terminate();
    });

    it(
        "gives a value reference as the type it presents as, with its value",
        { tags: ["internal"] },
        async () => {
            // `$P.x` in a `<math>` is the core's own `_ref` component, which
            // stands in for a `<math>`: a caller sees a `<math>` and its
            // value, not the stand-in.
            const core = await create(
                `<graph><point name="P">(1,2)</point></graph><math name="m">$P.x+1</math>`,
            );
            const resolved = await core.resolvePath("m");
            if (resolved.status !== "resolved") {
                throw Error("not resolved");
            }
            const children = await core.getChildren(
                resolved.component.componentIdx,
            );
            expect(children.map((c) => c.componentType)).toEqual(["math"]);
            expect(
                await core.readProperties(children[0].componentIdx, ["value"]),
            ).toEqual({ value: 1 });
            await core.terminate();
        },
    );

    it(
        "gives the document as flat DAST, as its renderers draw it now",
        { tags: ["internal"] },
        async () => {
            const core = await create(
                `<p name="p">Value: <mathInput name="mi" /> <math name="m">$mi</math></p>`,
            );
            const resolved = await core.resolvePath("mi");
            if (resolved.status !== "resolved") {
                throw Error("not resolved");
            }
            const idx = resolved.component.componentIdx;
            const find = (dast: Awaited<ReturnType<typeof core.getFlatDast>>) =>
                dast.elements.find(
                    (element) =>
                        element?.type === "element" && element.data.id === idx,
                );

            const before = await core.getFlatDast();
            expect(before.type).toBe("root");
            expect(find(before)).toMatchObject({
                type: "element",
                name: "mathInput",
            });

            await typeMath(core, idx, "x^2");
            const after = await core.getFlatDast();
            const mathIdx = (await core.resolvePath("m")) as {
                status: "resolved";
                component: { componentIdx: number };
            };
            const math = after.elements.find(
                (element) =>
                    element?.type === "element" &&
                    element.data.id === mathIdx.component.componentIdx,
            );
            expect(math?.type === "element" && math.data.props?.latex).toBe(
                "x^{2}",
            );
            await core.terminate();
        },
    );

    it(
        "gives the flat DAST as the document stands after a drag step",
        { tags: ["internal"] },
        async () => {
            const core = await create(
                `<graph><point name="P">(1,2)</point></graph><p name="p">$P.x</p>`,
            );
            const idxOf = async (name: string) => {
                const resolved = await core.resolvePath(name);
                if (resolved.status !== "resolved") {
                    throw Error(`${name} not resolved`);
                }
                return resolved.component.componentIdx;
            };
            const P = await idxOf("P");
            const p = await idxOf("p");
            // A drag step: its dependents' renderer updates wait for the
            // drag to go quiet.
            await core.dispatchAction({
                componentIdx: P,
                actionName: "movePoint",
                args: { x: 5, y: 7, transient: true },
            });
            const dast = await core.getFlatDast();
            const byId = (id: number) =>
                dast.elements.find(
                    (element) =>
                        element?.type === "element" && element.data.id === id,
                );
            const paragraph = byId(p);
            const child =
                paragraph?.type === "element" ? paragraph.children[0] : null;
            const reference =
                child && typeof child === "object" && "id" in child
                    ? byId(child.id as number)
                    : undefined;
            expect(
                reference?.type === "element" && reference.data.props?.latex,
            ).toBe("5");
            await core.terminate();
        },
    );

    it(
        "restores a saved state, stored values as stored and credit recomputed",
        { tags: ["internal"] },
        async () => {
            const doenetML = `<answer name="ans">x</answer>`;
            const first = await create(doenetML);
            const [answer] = await first.getAnswers();
            await typeMath(first, answer.inputs[0].componentIdx, "x");
            await first.dispatchAction({
                componentIdx: answer.componentIdx,
                actionName: "submitAnswer",
            });
            // Edited after submitting
            await typeMath(first, answer.inputs[0].componentIdx, "y");
            const state = await first.serializeState();
            await first.terminate();

            expect(state.data_format_version).toBe(data_format_version);
            expect(typeof state.cid).toBe("string");

            const second = await create(doenetML, { savedState: state });
            const [restored] = await second.getAnswers();
            expect(restored.stored).toEqual({
                creditAchieved: 1,
                numSubmissions: 1,
            });
            expect(restored.creditAchievedIfSubmit).toBe(0);

            // Nothing changed since the load, so nothing was reported; the state
            // is still there to serialize, and it is the one loaded
            const again = await second.serializeState();
            expect(again.coreState).toBe(state.coreState);
            expect(again.data_format_version).toBe(data_format_version);
            await second.terminate();
        },
    );

    it(
        "reports diagnostics of every type it has",
        { tags: ["internal"] },
        async () => {
            const core = await create(
                // `$l[$z]`, an index below 1 from a value, is a warning; one
                // written as a number would be an error at load (DIAGNOSTICS-2.7)
                `<answer>x</answer><mathInput name="a" /><mathList name="l">x</mathList><number name="z">0</number><p>$l[$z]</p><bogus/>`,
            );
            const types = new Set(
                (await core.getDiagnostics()).map((d) => d.type),
            );
            expect(types.has("accessibility")).toBe(true);
            expect(types.has("error")).toBe(true);
            expect(types.has("warning")).toBe(true);
            await core.terminate();
        },
    );

    it(
        "reports the changes an action asked for that were refused as fixed",
        { tags: ["internal"] },
        async () => {
            const core = await create(`<graph>
            <point name="F" fixLocation>(5,5)</point>
            <point name="G" extend="$F" fixLocation="false" />
            <point name="H">(1,1)</point>
        </graph>`);
            const idx = async (name: string) => {
                const r = await core.resolvePath(name);
                if (r.status !== "resolved") throw Error(name);
                return r.component.componentIdx;
            };
            const move = async (name: string) =>
                core.dispatchAction({
                    componentIdx: await idx(name),
                    actionName: "movePoint",
                    args: { x: 8, y: 9 },
                });
            expect(await move("G")).toEqual({
                refusedChanges: [
                    {
                        componentIdx: await idx("F"),
                        stateVariable: "xs",
                        reason: "fixLocation",
                    },
                ],
            });
            // The next action starts with none
            expect(await move("H")).toEqual({ refusedChanges: [] });
            await core.terminate();
        },
    );

    it(
        "does not report a change refused in an action that an action set off",
        { tags: ["internal"] },
        async () => {
            const core = await create(`<booleanInput name="b" />
            <number name="n" fixed>1</number>
            <updateValue name="u" target="$n" newValue="5" triggerWhen="$b" />`);
            const r = await core.resolvePath("b");
            if (r.status !== "resolved") throw Error("b");
            expect(
                await core.dispatchAction({
                    componentIdx: r.component.componentIdx,
                    actionName: "updateBoolean",
                    args: { boolean: true },
                }),
            ).toEqual({ refusedChanges: [] });
            await core.terminate();
        },
    );

    it(
        "refuses an action on a component that does not exist, and use after terminate",
        { tags: ["internal"] },
        async () => {
            const core = await create(`<p name="p">hi</p>`);
            await expect(
                core.dispatchAction({ componentIdx: 9999, actionName: "x" }),
            ).rejects.toThrow("No component with index 9999");
            const p = await core.resolvePath("p");
            if (p.status !== "resolved") throw Error("p");
            await expect(
                core.dispatchAction({
                    componentIdx: p.component.componentIdx,
                    actionName: "submitAnswer",
                }),
            ).rejects.toThrow('A <p> has no action "submitAnswer"');
            await core.terminate();
            await expect(core.getAnswers()).rejects.toThrow("terminated");
            // A second terminate does nothing
            await core.terminate();
        },
    );

    describe("an action on an entry of a list", () => {
        type Core = Awaited<ReturnType<typeof create>>;

        /** The index the renderer of each point (or `name`) drawn has, in order. */
        async function drawnEntries(core: Core, name = "point") {
            const { children, elements } = await core.getFlatDast();
            const points: number[] = [];
            const visit = (child: any) => {
                const element: any = elements[child?.id ?? child];
                if (element?.name === name) points.push(element.data.id);
                element?.children?.forEach(visit);
            };
            children.forEach(visit);
            return points;
        }

        async function valueOf(core: Core, path: string) {
            const found = await core.resolvePath(path);
            if (found.status !== "resolved") throw Error(path);
            const { value } = await core.readProperties(
                found.component.componentIdx,
                ["value"],
            );
            return value;
        }

        it(
            "reaches the entry: a drag of a point moves it, and a click fires what names it",
            { tags: ["internal"] },
            async () => {
                const core = await create(`
    <graph><list type="point" name="l"><point>(1,2)</point> <point>(3,4)</point></list></graph>
    <number name="x">$l[2].x</number><number name="n">0</number>
    <updateValue triggerWhenObjectsClicked="$l[2]" target="$n" newValue="$n+1" />`);
                const points = await drawnEntries(core);
                expect(points).toHaveLength(2);
                const { refusedChanges } = await core.dispatchAction({
                    componentIdx: points[1],
                    actionName: "movePoint",
                    args: { x: 5, y: 6 },
                });
                expect(refusedChanges).toEqual([]);
                expect(await valueOf(core, "x")).toBe(5);
                for (const componentIdx of points) {
                    await core.dispatchAction({
                        componentIdx,
                        actionName: "pointClicked",
                        args: { componentIdx },
                    });
                }
                expect(await valueOf(core, "n")).toBe(1);
                await core.terminate();
            },
        );

        it(
            "is refused where the entry's list doesn't take it",
            { tags: ["internal"] },
            async () => {
                const core = await create(
                    `<graph><sequence length="2" /></graph>`,
                );
                const [componentIdx] = await drawnEntries(core, "number");
                await expect(
                    core.dispatchAction({
                        componentIdx,
                        actionName: "numberClicked",
                    }),
                ).rejects.toThrow('has no action "numberClicked"');
                await core.terminate();
            },
        );

        it(
            "is refused where the entry has no such action or isn't drawn",
            { tags: ["internal"] },
            async () => {
                const core = await create(`
    <number name="k">3</number>
    <graph><list type="point" name="l">
      <repeatForSequence length="$k" valueName="v"><point>($v,1)</point></repeatForSequence>
      $nothing
    </list></graph>
    <number name="x">$l[4].x</number>
    <updateValue name="b" target="$k" newValue="1" />`);
                const points = await drawnEntries(core);
                expect(points).toHaveLength(4);
                const act = (componentIdx: number, actionName: string) =>
                    core.dispatchAction({
                        componentIdx,
                        actionName,
                        args: { x: 5, y: 6 },
                    });
                // The last, a blank, takes the action, and doesn't move.
                await act(points[3], "movePoint");
                expect(await valueOf(core, "x")).toBeNaN();
                // One no point has, and one of the list's own.
                for (const actionName of [
                    "submitAnswer",
                    "copyDoenetMLToClipboard",
                ]) {
                    await expect(act(points[2], actionName)).rejects.toThrow(
                        `A <point> has no action "${actionName}"`,
                    );
                }
                // An index nothing has.
                await expect(
                    act(Math.max(...points) + 1000, "movePoint"),
                ).rejects.toThrow("No component with index");

                const b = await core.resolvePath("b");
                if (b.status !== "resolved") throw Error("b");
                await core.dispatchAction({
                    componentIdx: b.component.componentIdx,
                    actionName: "updateValue",
                });
                expect(await drawnEntries(core)).toEqual(points.slice(0, 2));
                await expect(act(points[2], "movePoint")).rejects.toThrow(
                    "entry 3 of a list, which isn't drawn",
                );
                await act(points[0], "movePoint");
                await core.terminate();
                await expect(act(points[0], "movePoint")).rejects.toThrow(
                    "terminated",
                );
            },
        );
    });

    it(
        "loads a document that stops on a circular dependency, as the viewer does",
        { tags: principle("DIAGNOSTICS-2.5") },
        async () => {
            // The run-time backstop rebuilds the load from the resolver as it
            // was before the conversion; without the resolver's save and
            // restore hooks the load throws "Circular dependency".
            const core = await create(`$cc.q.x
<conditionalContent name="cc"><case condition="true"><point name="q">($s.sectionNumber,1)</point></case></conditionalContent>
<section name="s"><p name="p">hi</p><answer name="a">x</answer></section>`);
            const errors = (await core.getDiagnostics()).filter(
                (d) => d.type === "error",
            );
            expect(errors.map((d) => d.code)).toEqual(["doenet-e0005"]);
            expect(
                (await core.getDocumentCredit()).creditAchievedIfSubmit,
            ).toBe(0);
            await core.terminate();
        },
    );

    describe("its clock", { tags: ["internal"] }, () => {
        const animated = (number: string) =>
            `${number}<animateFromSequence name="a" target="$n" from="1" to="9000000" animationInterval="1"/><callAction name="start" target="$a" actionName="startAnimation"/>`;
        async function idx(
            core: Awaited<ReturnType<typeof create>>,
            name: string,
        ) {
            const found = await core.resolvePath(name);
            if (found.status !== "resolved") throw Error(`no ${name}`);
            return found.component.componentIdx;
        }
        async function start(core: Awaited<ReturnType<typeof create>>) {
            return core.dispatchAction({
                componentIdx: await idx(core, "start"),
                actionName: "callAction",
            });
        }

        it("asking about a running animation doesn't change its steps", async () => {
            const core = await create(animated('<number name="n">1</number>'));
            await start(core);
            await core.showReference("$a");
            await core.advanceTime!(3);
            expect(
                (await core.readProperties(await idx(core, "n"), ["value"]))
                    .value,
            ).toBe(4);
            await core.terminate();
        });

        it("rejects a time in which too many steps are due, and goes on from the last it took", async () => {
            const core = await create(animated('<number name="n">1</number>'));
            await start(core);
            const n = await idx(core, "n");
            const value = async () =>
                (await core.readProperties(n, ["value"])).value;
            await expect(core.advanceTime!(10_001)).rejects.toThrow(
                /More than 10000 animation steps/,
            );
            expect(await value()).toBe(10_001);
            await core.advanceTime!(2);
            expect(await value()).toBe(10_003);
            await core.terminate();
        }, 120_000);

        it("what a step is refused isn't added to an action's result", async () => {
            const core = await create(
                animated('<number name="n" fixed>1</number>'),
            );
            const { refusedChanges } = await start(core);
            const atStart = [...refusedChanges];
            await core.advanceTime!(5);
            expect(refusedChanges).toEqual(atStart);
            await core.terminate();
        });
    });
});
