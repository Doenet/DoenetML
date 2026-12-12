import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import {
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputValue,
    updateSelectedIndices,
    updateTextInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * An `<answer>`'s responses are a record, reached by name (ANSWERS-1.2,
 * Doenet/DoenetML#2721): a field is the path that reaches the response's
 * source, resolved from the answer as a reference written there would be; a
 * component with several values is one field holding a list; no index right
 * after the record; the singular names the one response of an answer that
 * has one; and the submitted event names each response's source.
 */
describe(
    "An answer's responses are a record reached by name (ANSWERS-1.2) @group4",
    { tags: principle("ANSWERS-1.2") },
    () => {
        function errors(core: any) {
            return getDiagnosticsByType(core).errors.map(
                (e) => `${e.code}: ${e.message}`,
            );
        }

        async function textOf(
            core: any,
            resolvePathToNodeIdx: (name: string) => Promise<number>,
            name: string,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues
                .text;
        }

        it("a field is reached by the name of the response's input, and the submitted one is a snapshot", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<answer name="a">
  <mathInput name="mi"/><textInput name="ti"/>
  <award><when>$mi = x and $ti = hi</when></award>
</answer>
<p name="cm">$a.currentResponses.mi</p>
<p name="ct">$a.currentResponses.ti</p>
<p name="sm">$a.submittedResponses.mi</p>
<p name="st"><text extend="$a.submittedResponses.ti"/></p>
`,
            });
            expect(errors(core)).eqls([]);
            await updateMathInputValue({
                latex: "x",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await updateTextInputValue({
                text: "hi",
                componentIdx: await resolvePathToNodeIdx("ti"),
                core,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "cm")).eq("x");
            expect(await textOf(core, resolvePathToNodeIdx, "ct")).eq("hi");
            expect(await textOf(core, resolvePathToNodeIdx, "sm")).eq("＿");

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "cm")).eq("y");
            expect(await textOf(core, resolvePathToNodeIdx, "sm")).eq("x");
            expect(await textOf(core, resolvePathToNodeIdx, "st")).eq("hi");
        });

        it("a name two responses share is reached by its path, and alone is ambiguous", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<section name="sec1"><mathInput name="m"/></section>
<section name="sec2"><mathInput name="m"/></section>
<answer name="a"><award><when>$sec1.m = 1 and $sec2.m = 2</when></award></answer>
<p name="p1">$a.currentResponses.sec1.m</p>
<p name="p2">$a.submittedResponses.sec2.m</p>
<p name="p3">$a.currentResponses.m</p>
<p name="p4">$a.currentResponses.nothing</p>
`,
            });
            expect(errors(core)).eqls([
                "doenet-e0101: `$a.currentResponses.m` names nothing: more than one component is named `m`, so `m` doesn't say which response it is. Write the path that reaches the one you mean, such as `$a.currentResponses.sec1.m`.",
                "doenet-e0101: `$a.currentResponses.nothing` names nothing: nothing named `nothing` is reached from the answer. A field of `currentResponses` is the name of an input, or of another component, whose value the answer records.",
            ]);
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("sec1.m"),
                core,
            });
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("sec2.m"),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq("1");
            expect(await textOf(core, resolvePathToNodeIdx, "p2")).eq("2");
        });

        it("a component that is not one of the answer's responses is no field", async () => {
            const { core } = await createTestCore({
                doenetML: `
<mathInput name="other"/>
<answer name="a">
  <mathInput name="mi"/>
  <choiceInput name="ci"><choice credit="1">x</choice><choice>y</choice></choiceInput>
  <award><when>$mi = 1</when></award>
</answer>
<p>$a.currentResponses.other</p>
<p>$a.currentResponses.mi.value</p>
<p>$a.currentResponses.ci[2]</p>
`,
            });
            // a property of a source is no response either, and a response
            // that holds no list (a choiceInput selecting one) has no entry
            expect(errors(core)).eqls([
                "doenet-e0101: `$a.currentResponses.other` names nothing: `other` isn't one of the answer's responses. A field of `currentResponses` is the name of an input, or of another component, whose value the answer records.",
                "doenet-e0101: `$a.currentResponses.mi.value` names nothing: `mi.value` isn't one of the answer's responses. A field of `currentResponses` is the name of an input, or of another component, whose value the answer records.",
                "doenet-e0101: `$a.currentResponses.ci[2]` names nothing: `ci` is a response holding one value, not a list, so it has no entry `[2]`. Write `$a.currentResponses.ci` for its value.",
            ]);
        });

        it("an input a repeat makes is reached through its iteration", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<answer name="a">
  <repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat>
  <considerAsResponses>$r[1].mi $r[2].mi</considerAsResponses>
  <award><when>$r[1].mi = 1 and $r[2].mi = 2</when></award>
</answer>
<p name="p1">$a.currentResponses.r[1].mi</p>
<p name="p2">$a.submittedResponses.r[2].mi</p>
<p name="p3"><math extend="$a.currentResponses.r[2].mi"/></p>
`,
            });
            expect(errors(core)).eqls([]);
            await updateMathInputValue({
                latex: "7",
                componentIdx: await resolvePathToNodeIdx("r[2].mi"),
                core,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq("＿");
            expect(await textOf(core, resolvePathToNodeIdx, "p3")).eq("7");
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "p2")).eq("7");
        });

        it("a source in a case not shown is a missing response until it is shown", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<booleanInput name="b"/>
<conditionalContent><case condition="$b"><mathInput name="m2"/></case></conditionalContent>
<answer name="a">
  <mathInput name="m1"/>
  <considerAsResponses>$m2</considerAsResponses>
  <award><when>$m1 = 1</when></award>
</answer>
<p name="p">$a.currentResponses.m2</p>
`,
            });
            expect(errors(core)).eqls([]);
            expect(await textOf(core, resolvePathToNodeIdx, "p")).eq("＿");
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });
            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("m2"),
                core,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "p")).eq("3");
            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "p")).eq("＿");
        });

        it("a choiceInput selecting several is one field holding a list", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<answer name="a">
  <choiceInput name="ci" selectMultiple>
    <choice credit="1">x</choice><choice>y</choice><choice>z</choice>
  </choiceInput>
</answer>
<p name="p1">$a.submittedResponses.ci</p>
<p name="p2">$a.submittedResponses.ci[2]</p>
<p name="p3">$a.submittedResponse</p>
<p name="n">$a.numResponses</p>
`,
            });
            expect(errors(core)).eqls([]);
            await updateSelectedIndices({
                componentIdx: await resolvePathToNodeIdx("ci"),
                selectedIndices: [1, 3],
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const answer =
                stateVariables[await resolvePathToNodeIdx("a")].stateValues;
            expect(answer.submittedResponses).eqls([["x", "z"]]);
            expect(answer.numResponses).eq(1);
            expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq("x, z");
            expect(await textOf(core, resolvePathToNodeIdx, "p2")).eq("z");
            expect(await textOf(core, resolvePathToNodeIdx, "p3")).eq("x, z");
            expect(await textOf(core, resolvePathToNodeIdx, "n")).eq("1");
        });

        it(
            "a mathInput list is one field holding a list of maths, also through considerAsResponses",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<answer name="a">
  <mathInput name="mi" list/>
  <award><when>$mi = <list>1 2</list></when></award>
</answer>
<mathInput name="mi2" list/>
<answer name="b">
  <considerAsResponses>$mi2</considerAsResponses>
  <award><when>$mi2 = <list>1 2</list></when></award>
</answer>
<p name="p1">$a.submittedResponses.mi</p>
<p name="p2">$a.submittedResponse</p>
<p name="p3">$b.currentResponses.mi2</p>
`,
                });
                expect(errors(core)).eqls([]);
                await updateMathInputValue({
                    latex: "1,2",
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });
                await updateMathInputValue({
                    latex: "3,4",
                    componentIdx: await resolvePathToNodeIdx("mi2"),
                    core,
                });
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("a"),
                    core,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const responsesOf = async (name: string, variable: string) =>
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues[variable].map((response: any) =>
                        response.map((entry: any) => entry.tree),
                    );
                expect(await responsesOf("a", "submittedResponses")).eqls([
                    [1, 2],
                ]);
                expect(await responsesOf("b", "currentResponses")).eqls([
                    [3, 4],
                ]);
                expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq(
                    "1, 2",
                );
                expect(await textOf(core, resolvePathToNodeIdx, "p2")).eq(
                    "1, 2",
                );
                expect(await textOf(core, resolvePathToNodeIdx, "p3")).eq(
                    "3, 4",
                );
                // a `<list type="math">` (D81 item 3)
                const p1 =
                    stateVariables[await resolvePathToNodeIdx("p1")]
                        .activeChildren;
                expect(
                    p1.map(
                        (child: any) =>
                            stateVariables[child.componentIdx]?.componentType,
                    ),
                ).eqls(["mathList"]);
                expect(
                    (core as any).core._components[
                        await resolvePathToNodeIdx("a")
                    ].doenetAttributes.propertyTypes.submittedResponses,
                ).eq("mathList");
            },
        );

        it("an index right after the record is an error at load", async () => {
            const { core } = await createTestCore({
                doenetML: `
<answer name="a">
  <mathInput name="mi"/><textInput name="ti"/>
  <award><when>$mi = x and $ti = hi</when></award>
</answer>
<p>$a.currentResponses[2]</p>
<p><math extend="$a.submittedResponses[1]"/></p>
<answer name="b"><mathInput/><mathInput name="n"/><award><when>true</when></award></answer>
<p>$b.currentResponses[1]</p>
`,
            });
            expect(errors(core)).eqls([
                "doenet-w0188: `$a.currentResponses[2]` names nothing: an `<answer>`'s responses are a record, reached by name, and an index never selects one of them. To refer to a response, write the name of its input after a `.`, such as `$a.currentResponses.ti`.",
                "doenet-w0188: `$a.submittedResponses[1]` names nothing: an `<answer>`'s responses are a record, reached by name, and an index never selects one of them. To refer to a response, write the name of its input after a `.`, such as `$a.submittedResponses.mi`.",
                // the response at that place comes from an input with no name
                'doenet-w0188: `$b.currentResponses[1]` names nothing: an `<answer>`\'s responses are a record, reached by name, and an index never selects one of them. To refer to a response, name its input, such as `name="x"`, and write `$b.currentResponses.x`.',
            ]);
        });

        it("the singular names the one response, is an error with several, and positional names are retired", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<answer name="one"><mathInput name="m1"/><award><when>$m1 = 1</when></award></answer>
<answer name="two">
  <mathInput name="mi"/><mathInput name="mj"/>
  <award><when>$mi = 1 and $mj = 2</when></award>
</answer>
<p name="p1">$one.currentResponse</p>
<p name="p2">$one.currentResponses</p>
<p>$two.submittedResponse</p>
<p>$one.submittedResponse1</p>
`,
            });
            expect(errors(core)).eqls([
                "doenet-e0102: `$two.submittedResponse` names nothing: `submittedResponse` is the one response of an answer that has one, and this answer has several. Write the name of the response's input after `submittedResponses`, such as `$two.submittedResponses.mi`, and name the input if it has no name.",
                "doenet-e0102: `$one.submittedResponse1` names nothing: an answer's responses are reached by name, not by position. Write the name of the response's input after `submittedResponses`, such as `$one.submittedResponses.m1`, and name the input if it has no name.",
            ]);
            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("m1"),
                core,
            });
            // a record of one response stands for it (LISTS-2.4)
            expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq("5");
            expect(await textOf(core, resolvePathToNodeIdx, "p2")).eq("5");
        });

        it(
            "responses of one type make a list",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<answer name="a">
  <mathInput name="x"/><mathInput name="y"/>
  <award><when>$x = 1 and $y = 2</when></award>
</answer>
<list name="l" extend="$a.submittedResponses"/>
`,
                });
                expect(errors(core)).eqls([]);
                for (const [name, latex] of [
                    ["x", "1"],
                    ["y", "2"],
                ]) {
                    await updateMathInputValue({
                        latex,
                        componentIdx: await resolvePathToNodeIdx(name),
                        core,
                    });
                }
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("a"),
                    core,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const l = stateVariables[await resolvePathToNodeIdx("l")];
                expect(l.componentType).eq("mathList");
                expect(l.stateValues.maths.map((m: any) => m.tree)).eqls([
                    1, 2,
                ]);
            },
        );

        it(
            "a submitted field is kept through a reload",
            { tags: ["internal"] },
            async () => {
                const doenetML = `
<answer name="a">
  <mathInput name="mi"/><choiceInput name="ci" selectMultiple><choice>p</choice><choice>q</choice></choiceInput>
  <award><when>$mi = x</when></award>
</answer>
<p name="p1">$a.submittedResponses.mi</p>
<p name="p2">$a.submittedResponses.ci</p>
`;
                let { core, resolvePathToNodeIdx, scoreState } =
                    await createTestCore({
                        doenetML,
                    });
                await updateMathInputValue({
                    latex: "x+1",
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });
                await updateSelectedIndices({
                    componentIdx: await resolvePathToNodeIdx("ci"),
                    selectedIndices: [1, 2],
                    core,
                });
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("a"),
                    core,
                });
                await updateMathInputValue({
                    latex: "y",
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });
                await core.saveImmediately();

                ({ core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                    initialState: scoreState.state,
                }));
                expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq(
                    "x + 1",
                );
                expect(await textOf(core, resolvePathToNodeIdx, "p2")).eq(
                    "p, q",
                );
                const answer = (core as any).core._components[
                    await resolvePathToNodeIdx("a")
                ];
                const fields =
                    await answer.stateValues._submittedResponseFields;
                expect(fields[0].tree).eqls(["+", "x", 1]);
                expect(fields[1]).eqls(["p", "q"]);
            },
        );

        it("a state saved before responses were a record loads", async () => {
            // Saved before ANSWERS-1.2: a `<choiceInput selectMultiple>` was one
            // response per selection, and a `<mathInput list>` one math (here
            // of one entry, `x`). Each is now one response holding a list, and
            // a saved value that isn't a list is read as a list of it.
            const choiceDoenetML = `
<answer name="a">
  <choiceInput name="ci" selectMultiple><choice>p</choice><choice>q</choice><choice>r</choice></choiceInput>
</answer>
<p name="p0">$a.submittedResponse</p>
<p name="p1">$a.submittedResponses</p>
`;
            const choiceState = JSON.stringify({
                __componentTypes: {
                    "/~a/~ci": "choiceInput",
                    "/~a": "answer",
                    "/~a/~ci/0": "choice",
                    "/~a/~ci/1": "choice",
                    "/~a/~ci/2": "choice",
                },
                "/~a/~ci": { valueChanged: true, allSelectedIndices: [1, 2] },
                "/~a": {
                    justSubmitted: true,
                    creditAchieved: 0,
                    responseHasBeenSubmitted: true,
                    numSubmittedResponses: 2,
                    submittedResponses: { 0: "p", 1: "q", mergeObject: true },
                    numSubmissions: 1,
                },
            });
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: choiceDoenetML,
                initialState: choiceState,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "p0")).eq("p");
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "p0")).eq("p, q");
            expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq("p, q");

            const listDoenetML = `
<answer name="a">
  <mathInput name="mi" list />
  <award><when>$mi = x</when></award>
</answer>
<p name="p0">$a.submittedResponse</p>
`;
            const listState = JSON.stringify({
                __componentTypes: {
                    "/~a/~mi": "_mathListInput",
                    "/~a": "answer",
                },
                "/~a": {
                    justSubmitted: true,
                    creditAchieved: 0,
                    responseHasBeenSubmitted: true,
                    numSubmittedResponses: 1,
                    submittedResponses: { 0: "x", mergeObject: true },
                    numSubmissions: 1,
                },
            });
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: listDoenetML,
                initialState: listState,
            }));
            expect(await textOf(core, resolvePathToNodeIdx, "p0")).eq("x");
        });

        it(
            "the submitted event gives the path of each response's source",
            { tags: ["internal"] },
            async () => {
                const events: Record<string, any>[] = [];
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<section name="sec1"><mathInput name="m"/></section>
<section name="sec2"><mathInput name="m"/></section>
<answer name="a">
  <mathInput name="mi"/>
  <repeat name="r" for="1" valueName="v"><mathInput name="ri"/></repeat>
  <considerAsResponses>$sec1.m $sec2.m $r[1].ri <math>1+1</math></considerAsResponses>
  <award><when>$mi = 1</when></award>
</answer>
`,
                    sendEvent: (payload) => events.push(payload),
                });
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("a"),
                    core,
                });
                await core.core!.processQueue.runExclusive(async () => {});
                const submitted = events
                    .filter((e) => e.verb === "submitted")
                    .map((e) => JSON.parse(e.result));
                expect(submitted.length).eq(1);
                expect(submitted[0].response.length).eq(5);
                expect(submitted[0].responseSources).eqls([
                    "mi",
                    "sec1.m",
                    "sec2.m",
                    "r[1].ri",
                    null,
                ]);
            },
        );
        it(
            "the submitted event gives a component with several values as one entry holding a list",
            { tags: ["internal"] },
            async () => {
                const events: Record<string, any>[] = [];
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<graph><point name="P">(1,2)</point></graph>
<answer name="a">
  <choiceInput name="ci" selectMultiple><choice>p</choice><choice>q</choice></choiceInput>
  <mathInput name="mi" list/>
  <award><when>true</when></award>
</answer>
<answer name="b"><award><when>$P.x > 0</when></award></answer>
`,
                    sendEvent: (payload) => events.push(payload),
                });
                await updateSelectedIndices({
                    componentIdx: await resolvePathToNodeIdx("ci"),
                    selectedIndices: [1, 2],
                    core,
                });
                await updateMathInputValue({
                    latex: "x,y",
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("a"),
                    core,
                });
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("b"),
                    core,
                });
                await core.core!.processQueue.runExclusive(async () => {});
                const submitted = events
                    .filter((e) => e.verb === "submitted")
                    .map((e) => JSON.parse(e.result));
                expect(submitted.length).eq(2);
                // one entry for each component, holding the list of its values
                expect(submitted[0].response).eqls([
                    ["p", "q"],
                    ["x", "y"],
                ]);
                expect(submitted[0].componentTypes).eqls([
                    "textList",
                    "mathList",
                ]);
                expect(submitted[0].responseText).eqls(["p, q", "x, y"]);
                expect(submitted[0].responseSources).eqls(["ci", "mi"]);
                // a property read as a response has no source to name
                expect(submitted[1].response).eqls([1]);
                expect(submitted[1].responseSources).eqls([null]);
            },
        );

        it(
            "a list field whose source isn't made is an empty list, also once submitted",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<booleanInput name="b"/>
<conditionalContent><case condition="$b">
  <mathInput name="ml" list/>
  <choiceInput name="cl" selectMultiple><choice>p</choice><choice>q</choice></choiceInput>
</case></conditionalContent>
<answer name="a">
  <mathInput name="m"/>
  <considerAsResponses>$ml $cl</considerAsResponses>
  <award><when>$m = 1</when></award>
</answer>
<p name="p1">$a.currentResponses.ml</p>
<p name="p2">$a.submittedResponses.cl</p>
`,
                });
                expect(errors(core)).eqls([]);
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("a"),
                    core,
                });
                // a missing value of a list type is an empty list, which a
                // submission writes as it is, not as a list of one blank
                const answer = (core as any).core._components[
                    await resolvePathToNodeIdx("a")
                ];
                expect(await answer.stateValues._currentResponseFields).eqls([
                    [],
                    [],
                ]);
                expect(await answer.stateValues._submittedResponseFields).eqls([
                    [],
                    [],
                ]);
                expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq("");
                expect(await textOf(core, resolvePathToNodeIdx, "p2")).eq("");
            },
        );

        it("a list input of one entry, recorded through considerAsResponses, is a list of one", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<mathInput name="mi" list/>
<answer name="a">
  <considerAsResponses>$mi</considerAsResponses>
  <award><when>true</when></award>
</answer>
<p name="p1">$a.currentResponses.mi</p>
<p name="p2">$a.submittedResponses.mi</p>
<p name="p3">$a.currentResponse</p>
`,
            });
            expect(errors(core)).eqls([]);
            const responses = async () => {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[
                    await resolvePathToNodeIdx("a")
                ].stateValues.currentResponses.map((response: any) =>
                    response.map((entry: any) => entry.tree),
                );
            };
            expect(await responses()).eqls([[]]);
            expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq("");
            for (const [latex, list, text] of [
                ["3", [3], "3"],
                ["3,4", [3, 4], "3, 4"],
                ["", [], ""],
                ["5", [5], "5"],
            ] as const) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("a"),
                    core,
                });
                expect(await responses()).eqls([list]);
                expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq(text);
                expect(await textOf(core, resolvePathToNodeIdx, "p2")).eq(text);
                expect(await textOf(core, resolvePathToNodeIdx, "p3")).eq(text);
            }
        });

        it("a list input of one entry, read whole, is a list of one where the responses' types aren't decided, and its first entry is the entry", async () => {
            // the text a repeat makes leaves the responses' types undecided at
            // load, so only the reference that read the list tells `$mi` from
            // `$mi[1]`
            for (const [reference, response, field] of [
                ["$mi", [3], "3"],
                ["$mi[1]", 3, ""],
            ] as const) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<text name="t">a b</text>
<mathInput name="mi" list prefill="3"/>
<answer name="a">
  <considerAsResponses>${reference} <repeat for="$t" valueName="v" type="text">$v</repeat></considerAsResponses>
  <award><when>true</when></award>
</answer>
<p name="p1">$a.currentResponses.mi</p>
<p name="p2">$a.submittedResponses.mi</p>
`,
                });
                expect(errors(core)).eqls([]);
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("a"),
                    core,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const tree = (value: any) =>
                    Array.isArray(value)
                        ? value.map((entry) => entry.tree)
                        : (value.tree ?? value);
                const answer =
                    stateVariables[await resolvePathToNodeIdx("a")].stateValues;
                expect(answer.currentResponses.map(tree)).eqls([
                    response,
                    "a b",
                ]);
                expect(answer.submittedResponses.map(tree)).eqls([
                    response,
                    "a b",
                ]);
                expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq(
                    field,
                );
                expect(await textOf(core, resolvePathToNodeIdx, "p2")).eq(
                    field,
                );
            }
        });

        it("a choiceInput recorded through considerAsResponses is its value when selecting one and a list when selecting several", async () => {
            // with and without the responses' types decided at load
            for (const repeat of [
                "",
                `<repeat for="$t" valueName="v" type="text">$v</repeat>`,
            ]) {
                for (const [multiple, response] of [
                    ["", "p"],
                    ["selectMultiple", ["p"]],
                ] as const) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `
<text name="t">a b</text>
<choiceInput name="ci" ${multiple}><choice>p</choice><choice>q</choice></choiceInput>
<answer name="a">
  <considerAsResponses>$ci ${repeat}</considerAsResponses>
  <award><when>true</when></award>
</answer>
<p name="p1">$a.currentResponses.ci</p>
`,
                        },
                    );
                    expect(errors(core)).eqls([]);
                    await updateSelectedIndices({
                        componentIdx: await resolvePathToNodeIdx("ci"),
                        selectedIndices: [1],
                        core,
                    });
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    expect(
                        stateVariables[await resolvePathToNodeIdx("a")]
                            .stateValues.currentResponses,
                    ).eqls(repeat ? [response, "a b"] : [response]);
                    expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq(
                        "p",
                    );
                }
            }
        });

        it("the references a repeat makes, one each iteration, are responses of their own", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<mathInput name="mi" list prefill="1,2"/>
<answer name="a">
  <considerAsResponses><repeat for="1 2" valueName="v">$mi[$v]</repeat></considerAsResponses>
  <award><when>true</when></award>
</answer>
`,
            });
            expect(errors(core)).eqls([]);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const answer =
                stateVariables[await resolvePathToNodeIdx("a")].stateValues;
            expect(answer.numResponses).eq(2);
            expect(answer.currentResponses.map((r: any) => r.tree)).eqls([
                1, 2,
            ]);
        });

        it("an index that is no position is an error at load, and one past the end names nothing now", async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<answer name="a">
  <choiceInput name="ci" selectMultiple><choice credit="1">x</choice><choice>y</choice></choiceInput>
</answer>
<p>$a.submittedResponses.ci[0]</p>
<p><text extend="$a.currentResponses.ci[1.5]"/></p>
<p name="p3">$a.currentResponses.ci[3]</p>
`,
            });
            expect(errors(core)).eqls([
                "doenet-e0101: `$a.submittedResponses.ci[0]` names nothing: `[0]` is no position: an index counts from 1, so it is a whole number, 1 or more.",
                "doenet-e0101: `$a.currentResponses.ci[1.5]` names nothing: `[1.5]` is no position: an index counts from 1, so it is a whole number, 1 or more.",
            ]);
            await updateSelectedIndices({
                componentIdx: await resolvePathToNodeIdx("ci"),
                selectedIndices: [1, 2],
                core,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "p3")).eq("＿");
        });

        it("the names before an index decided as the document runs are checked", async () => {
            const { core } = await createTestCore({
                doenetML: `
<mathInput name="i" prefill="1"/>
<answer name="a">
  <repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat>
  <considerAsResponses>$r[1].mi $r[2].mi</considerAsResponses>
  <award><when>true</when></award>
</answer>
<p>$a.currentResponses.r[$i].mi</p>
<p>$a.currentResponses.rr[$i].mi</p>
`,
            });
            expect(errors(core)).eqls([
                "doenet-e0101: `$a.currentResponses.rr[$i].mi` names nothing: nothing named `rr` is reached from the answer. A field of `currentResponses` is the name of an input, or of another component, whose value the answer records.",
            ]);
        });

        it("a field of an answer made with extend or copy is its own response, reached by its source's names", async () => {
            const doenetML = `
<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>
<answer name="a2" extend="$a"/>
<answer name="a3" copy="$a"/>
<answer name="a4" extend="$a2"/>
<p name="p1">$a2.currentResponses.mi</p>
<p name="p2">$a3.currentResponses.mi</p>
<p name="p3">$a4.submittedResponses.mi</p>
<p name="p4">$a3.submittedResponses.mi</p>
<p>$a2.currentResponses.nothing</p>
<p>$a3.submittedResponse1</p>
`;
            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });
            expect(errors(core)).eqls([
                "doenet-e0101: `$a2.currentResponses.nothing` names nothing: nothing named `nothing` is reached from the answer. A field of `currentResponses` is the name of an input, or of another component, whose value the answer records.",
                "doenet-e0102: `$a3.submittedResponse1` names nothing: an answer's responses are reached by name, not by position. Write the name of the response's input after `submittedResponses`, such as `$a3.submittedResponses.mi`, and name the input if it has no name.",
            ]);
            // an extend shares its responses with what it extends; a copy has
            // its own
            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("a2.mi"),
                core,
            });
            await updateMathInputValue({
                latex: "z",
                componentIdx: await resolvePathToNodeIdx("a3.mi"),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a4"),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a3"),
                core,
            });
            await updateMathInputValue({
                latex: "w",
                componentIdx: await resolvePathToNodeIdx("a.mi"),
                core,
            });
            expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq("w");
            expect(await textOf(core, resolvePathToNodeIdx, "p2")).eq("z");
            expect(await textOf(core, resolvePathToNodeIdx, "p3")).eq("y");
            expect(await textOf(core, resolvePathToNodeIdx, "p4")).eq("z");

            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            }));
            expect(await textOf(core, resolvePathToNodeIdx, "p1")).eq("w");
            expect(await textOf(core, resolvePathToNodeIdx, "p3")).eq("y");
            expect(await textOf(core, resolvePathToNodeIdx, "p4")).eq("z");
        });
    },
);
