import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import {
    submitAnswer,
    updateMathInputValue,
    updateSelectedIndices,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Create a core that collects every recorded event, and return the
 * "submitted" ones with `result` and `object` parsed.
 *
 * Events are recorded through the core's process queue, after the action that
 * requested them has resolved, so `submittedEvents` first waits for the queue
 * to drain.
 */
async function createCoreRecordingEvents(
    doenetML: string,
    flags: Record<string, unknown> = {},
) {
    const events: Record<string, any>[] = [];
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML,
        flags,
        sendEvent: (payload) => events.push(payload),
    });

    async function submittedEvents() {
        await core.core!.processQueue.runExclusive(async () => {});
        return events
            .filter((e) => e.verb === "submitted")
            .map((e) => ({
                ...e,
                object: JSON.parse(e.object),
                result: JSON.parse(e.result),
            }));
    }

    return { core, resolvePathToNodeIdx, submittedEvents };
}

describe("Submitted event attempt counts @group1", async () => {
    it(
        "answer with maxNumAttempts reports submissions and attempts left",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <answer name="ans" maxNumAttempts="3"><mathInput name="mi" />x</answer>
    `);
            const ansIdx = await resolvePathToNodeIdx("ans");
            const miIdx = await resolvePathToNodeIdx("mi");

            await updateMathInputValue({
                latex: "y",
                componentIdx: miIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });
            await updateMathInputValue({
                latex: "x",
                componentIdx: miIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });

            const events = await submittedEvents();
            expect(events.length).eq(2);

            expect(events[0].result.creditAchieved).eq(0);
            expect(events[0].result.numSubmissions).eq(1);
            expect(events[0].result.maxNumAttempts).eq(3);
            expect(events[0].result.numAttemptsLeft).eq(2);

            expect(events[1].result.creditAchieved).eq(1);
            expect(events[1].result.numSubmissions).eq(2);
            expect(events[1].result.maxNumAttempts).eq(3);
            expect(events[1].result.numAttemptsLeft).eq(1);

            // The event agrees with the answer's own state after the submission.
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[ansIdx].stateValues.numSubmissions).eq(2);
            expect(stateVariables[ansIdx].stateValues.numAttemptsLeft).eq(1);
        },
    );

    it(
        "last allowed submission reports zero attempts left, and no event after it",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <answer name="ans" maxNumAttempts="1"><mathInput name="mi" />x</answer>
    `);
            const ansIdx = await resolvePathToNodeIdx("ans");
            const miIdx = await resolvePathToNodeIdx("mi");

            await updateMathInputValue({
                latex: "y",
                componentIdx: miIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });
            await updateMathInputValue({
                latex: "x",
                componentIdx: miIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });

            const events = await submittedEvents();
            expect(events.length).eq(1);
            expect(events[0].result.numSubmissions).eq(1);
            expect(events[0].result.maxNumAttempts).eq(1);
            expect(events[0].result.numAttemptsLeft).eq(0);
        },
    );

    it(
        "answer with unlimited attempts reports null cap and attempts left",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <answer name="ans"><mathInput name="mi" />x</answer>
    `);
            const ansIdx = await resolvePathToNodeIdx("ans");
            const miIdx = await resolvePathToNodeIdx("mi");

            await updateMathInputValue({
                latex: "y",
                componentIdx: miIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });
            await updateMathInputValue({
                latex: "x",
                componentIdx: miIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });

            const events = await submittedEvents();
            expect(events.length).eq(2);
            for (const [i, event] of events.entries()) {
                expect(event.result.numSubmissions).eq(i + 1);
                expect(event.result.maxNumAttempts).eq(null);
                expect(event.result.numAttemptsLeft).eq(null);
                // Present as explicit nulls, not missing, so the shape is fixed.
                expect("maxNumAttempts" in event.result).eq(true);
                expect("numAttemptsLeft" in event.result).eq(true);
            }
        },
    );

    it(
        "section-wide check work reports the section's attempts",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <section name="sec" sectionWideCheckWork maxNumAttempts="2">
        <answer name="ans"><mathInput name="mi" />x</answer>
    </section>
    `);
            const secIdx = await resolvePathToNodeIdx("sec");
            const miIdx = await resolvePathToNodeIdx("mi");

            await updateMathInputValue({
                latex: "y",
                componentIdx: miIdx,
                core,
            });
            await core.requestAction({
                componentIdx: secIdx,
                actionName: "submitAllAnswers",
                args: {},
            });

            const events = await submittedEvents();
            const sectionEvent = events.find(
                (e) => e.object.componentType === "section",
            )!;
            expect(sectionEvent.result.numSubmissions).eq(1);
            expect(sectionEvent.result.maxNumAttempts).eq(2);
            expect(sectionEvent.result.numAttemptsLeft).eq(1);

            // The answer's own cap does not apply inside the section; its attempts
            // left are the section's.
            const answerEvent = events.find(
                (e) => e.object.componentType === "answer",
            )!;
            expect(answerEvent.result.numSubmissions).eq(1);
            expect(answerEvent.result.maxNumAttempts).eq(null);
            expect(answerEvent.result.numAttemptsLeft).eq(1);
        },
    );

    it(
        "pretzel with maxNumAttempts reports submissions and attempts left",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <pretzel name="p" maxNumAttempts="2">
        <problem><statement><p>1+1</p></statement><answer>2</answer></problem>
        <problem><statement><p>1+2</p></statement><answer>3</answer></problem>
    </pretzel>
    `);
            const pIdx = await resolvePathToNodeIdx("p");

            await submitAnswer({ componentIdx: pIdx, core });
            await submitAnswer({ componentIdx: pIdx, core });
            // Attempts are used up, so this one is not recorded.
            await submitAnswer({ componentIdx: pIdx, core });

            const events = await submittedEvents();
            expect(events.map((e) => e.result.numSubmissions)).eqls([1, 2]);
            expect(events.map((e) => e.result.maxNumAttempts)).eqls([2, 2]);
            expect(events.map((e) => e.result.numAttemptsLeft)).eqls([1, 0]);
        },
    );

    it(
        "answer submitted on its own inside a section-wide check work leaves the section's attempts unchanged",
        { tags: ["internal"] },
        async () => {
            // An answer submitted by itself (as auto-submit does) does not count
            // against the section, so the event reports the section's count as
            // it stands. A later section-wide submission does use an attempt.
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <section name="sec" sectionWideCheckWork maxNumAttempts="2">
        <answer name="ans"><mathInput name="mi" />x</answer>
    </section>
    `);
            const secIdx = await resolvePathToNodeIdx("sec");
            const ansIdx = await resolvePathToNodeIdx("ans");
            const miIdx = await resolvePathToNodeIdx("mi");

            await updateMathInputValue({
                latex: "y",
                componentIdx: miIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });

            let events = await submittedEvents();
            expect(events.length).eq(1);
            expect(events[0].result.numSubmissions).eq(1);
            expect(events[0].result.numAttemptsLeft).eq(2);
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[secIdx].stateValues.numAttemptsLeft).eq(2);
            expect(stateVariables[ansIdx].stateValues.numAttemptsLeft).eq(2);

            await updateMathInputValue({
                latex: "x",
                componentIdx: miIdx,
                core,
            });
            await core.requestAction({
                componentIdx: secIdx,
                actionName: "submitAllAnswers",
                args: {},
            });

            events = await submittedEvents();
            expect(
                events.map((e) => [
                    e.object.componentType,
                    e.result.numSubmissions,
                    e.result.numAttemptsLeft,
                ]),
            ).eqls([
                ["answer", 1, 2],
                ["section", 1, 1],
                ["answer", 2, 1],
            ]);
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[secIdx].stateValues.numAttemptsLeft).eq(1);
            expect(stateVariables[ansIdx].stateValues.numAttemptsLeft).eq(1);
        },
    );

    it(
        "pretzel submitted with its own button inside a section-wide check work leaves the section's attempts unchanged",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <section name="sec" sectionWideCheckWork maxNumAttempts="2">
        <pretzel name="p">
            <problem><statement><p>1+1</p></statement><answer>2</answer></problem>
            <problem><statement><p>1+2</p></statement><answer>3</answer></problem>
        </pretzel>
    </section>
    `);
            const secIdx = await resolvePathToNodeIdx("sec");
            const pIdx = await resolvePathToNodeIdx("p");

            await submitAnswer({ componentIdx: pIdx, core });

            const events = await submittedEvents();
            expect(events.length).eq(1);
            expect(events[0].object.componentType).eq("pretzel");
            expect(events[0].result.numSubmissions).eq(1);
            expect(events[0].result.numAttemptsLeft).eq(2);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[secIdx].stateValues.numAttemptsLeft).eq(2);
            expect(stateVariables[pIdx].stateValues.numAttemptsLeft).eq(2);
        },
    );

    it(
        "section-wide check work uses one of its attempts for each answer and pretzel it submits",
        { tags: ["internal"] },
        async () => {
            // Each reports the section's attempts left, one fewer, and its own
            // `maxNumAttempts`, which the section's limit overrides.
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <section name="sec" sectionWideCheckWork maxNumAttempts="2">
        <answer name="ans" maxNumAttempts="3"><mathInput name="mi" />x</answer>
        <pretzel name="p">
            <problem><statement><p>1+1</p></statement><answer>2</answer></problem>
            <problem><statement><p>1+2</p></statement><answer>3</answer></problem>
        </pretzel>
    </section>
    `);
            const secIdx = await resolvePathToNodeIdx("sec");
            const pIdx = await resolvePathToNodeIdx("p");

            await core.requestAction({
                componentIdx: secIdx,
                actionName: "submitAllAnswers",
                args: {},
            });

            const events = await submittedEvents();
            expect(
                events.map((e) => [
                    e.object.componentType,
                    e.result.numSubmissions,
                    e.result.maxNumAttempts,
                    e.result.numAttemptsLeft,
                ]),
            ).eqls([
                ["section", 1, 2, 1],
                ["answer", 1, 3, 1],
                ["pretzel", 1, null, 1],
            ]);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[secIdx].stateValues.numAttemptsLeft).eq(1);
            expect(stateVariables[pIdx].stateValues.numAttemptsLeft).eq(1);
        },
    );

    it(
        "container nested in a section-wide check work does not use the outer section's attempts",
        { tags: ["internal"] },
        async () => {
            // The inner section's own check-work button is not shown, but an
            // author's `<callAction>` can still submit it. That does not count
            // against the outer section, whose count both report.
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <section name="outer" sectionWideCheckWork maxNumAttempts="2">
        <section name="inner" sectionWideCheckWork>
            <answer name="ans"><mathInput name="mi" />x</answer>
        </section>
    </section>
    `);
            const outerIdx = await resolvePathToNodeIdx("outer");
            const innerIdx = await resolvePathToNodeIdx("inner");

            await core.requestAction({
                componentIdx: innerIdx,
                actionName: "submitAllAnswers",
                args: {},
            });

            const events = await submittedEvents();
            expect(
                events.map((e) => [
                    e.object.componentType,
                    e.result.numAttemptsLeft,
                ]),
            ).eqls([
                ["section", 2],
                ["answer", 2],
            ]);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[outerIdx].stateValues.numAttemptsLeft).eq(2);
            expect(stateVariables[innerIdx].stateValues.numAttemptsLeft).eq(2);
        },
    );

    it(
        "section-wide check work sends no event once its attempts are used up",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <section name="sec" sectionWideCheckWork maxNumAttempts="1">
        <answer name="ans"><mathInput name="mi" />x</answer>
    </section>
    `);
            const secIdx = await resolvePathToNodeIdx("sec");
            const miIdx = await resolvePathToNodeIdx("mi");

            await updateMathInputValue({
                latex: "y",
                componentIdx: miIdx,
                core,
            });
            await core.requestAction({
                componentIdx: secIdx,
                actionName: "submitAllAnswers",
                args: {},
            });

            let events = await submittedEvents();
            expect(events.map((e) => e.object.componentType)).eqls([
                "section",
                "answer",
            ]);
            expect(events.every((e) => e.result.numAttemptsLeft === 0)).eq(
                true,
            );

            // A changed response, so the answer is not skipped as just submitted.
            await updateMathInputValue({
                latex: "x",
                componentIdx: miIdx,
                core,
            });
            await core.requestAction({
                componentIdx: secIdx,
                actionName: "submitAllAnswers",
                args: {},
            });

            events = await submittedEvents();
            expect(events.length).eq(2);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[secIdx].stateValues.numSubmissions).eq(1);
        },
    );

    it(
        "pretzel's own button sends no event once the enclosing section-wide check work is used up",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <section name="sec" sectionWideCheckWork maxNumAttempts="1">
        <pretzel name="p">
            <problem><statement><p>1+1</p></statement><answer>2</answer></problem>
            <problem><statement><p>1+2</p></statement><answer>3</answer></problem>
        </pretzel>
    </section>
    `);
            const secIdx = await resolvePathToNodeIdx("sec");
            const pIdx = await resolvePathToNodeIdx("p");

            await core.requestAction({
                componentIdx: secIdx,
                actionName: "submitAllAnswers",
                args: {},
            });

            let events = await submittedEvents();
            expect(events.map((e) => e.object.componentType)).eqls([
                "section",
                "pretzel",
            ]);
            expect(events.every((e) => e.result.numAttemptsLeft === 0)).eq(
                true,
            );

            await submitAnswer({ componentIdx: pIdx, core });

            events = await submittedEvents();
            expect(events.length).eq(2);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[pIdx].stateValues.numSubmissions).eq(1);
        },
    );

    it(
        "an answer's event reports the limit the host's maxNumAttempts flag sets",
        { tags: ["internal"] },
        async () => {
            // The author allows 5; the host's flag caps it at 2.
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(
                    `
    <answer name="ans" maxNumAttempts="5"><mathInput name="mi" />x</answer>
    `,
                    { maxNumAttempts: 2 },
                );
            const ansIdx = await resolvePathToNodeIdx("ans");
            const miIdx = await resolvePathToNodeIdx("mi");

            await updateMathInputValue({
                latex: "y",
                componentIdx: miIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });
            await updateMathInputValue({
                latex: "x",
                componentIdx: miIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });
            await updateMathInputValue({
                latex: "z",
                componentIdx: miIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });

            const events = await submittedEvents();
            expect(
                events.map((e) => [
                    e.result.numSubmissions,
                    e.result.maxNumAttempts,
                    e.result.numAttemptsLeft,
                ]),
            ).eqls([
                [1, 2, 1],
                [2, 2, 0],
            ]);
        },
    );

    it(
        "a section-wide check work's event reports the limit the host's maxNumAttempts flag sets",
        { tags: ["internal"] },
        async () => {
            // The flag caps the section's button; a section without
            // `sectionWideCheckWork` reports its own value, which the flag does
            // not change.
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(
                    `
    <section name="sec" sectionWideCheckWork maxNumAttempts="5">
        <answer name="ans"><mathInput name="mi" />x</answer>
    </section>
    <section name="plain" maxNumAttempts="5">
        <answer name="ans2"><mathInput name="mi2" />x</answer>
    </section>
    `,
                    { maxNumAttempts: 2 },
                );
            const secIdx = await resolvePathToNodeIdx("sec");
            const plainIdx = await resolvePathToNodeIdx("plain");

            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await core.requestAction({
                componentIdx: secIdx,
                actionName: "submitAllAnswers",
                args: {},
            });
            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("mi2"),
                core,
            });
            await core.requestAction({
                componentIdx: plainIdx,
                actionName: "submitAllAnswers",
                args: {},
            });

            const events = await submittedEvents();
            const counts = (idx: number) => {
                const e = events.find((e) => e.object.componentIdx === idx)!;
                return [
                    e.result.numSubmissions,
                    e.result.maxNumAttempts,
                    e.result.numAttemptsLeft,
                ];
            };
            expect(counts(secIdx)).eqls([1, 2, 1]);
            expect(counts(plainIdx)).eqls([1, 5, 4]);

            // The answer inside the section-wide check work reports the section's
            // attempts left, and its own `maxNumAttempts`: with no attribute, the
            // flag's cap, which the section's limit overrides.
            const answerEvent = events.find(
                (e) =>
                    e.object.componentType === "answer" &&
                    e.object.rootName === "ans",
            )!;
            expect(answerEvent.result.maxNumAttempts).eq(2);
            expect(answerEvent.result.numAttemptsLeft).eq(1);
        },
    );

    it(
        "a section-wide check work with only weight-0 answers records full credit",
        { tags: ["internal"] },
        async () => {
            // Nothing under the button carries weight, so the event records the
            // section's `creditAchievedIfSubmit` of 1, the `creditAchieved` it will
            // show, rather than the `NaN` of an average over no weight.
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <section name="sec" sectionWideCheckWork>
        <answer weight="0"><mathInput name="mi1" />x</answer>
        <answer weight="0"><mathInput name="mi2" />y</answer>
    </section>
    `);
            const secIdx = await resolvePathToNodeIdx("sec");

            await updateMathInputValue({
                latex: "x",
                componentIdx: await resolvePathToNodeIdx("mi1"),
                core,
            });
            await core.requestAction({
                componentIdx: secIdx,
                actionName: "submitAllAnswers",
                args: {},
            });

            const events = await submittedEvents();
            const sectionEvent = events.find(
                (e) => e.object.componentIdx === secIdx,
            )!;
            expect(sectionEvent.result.creditAchieved).eq(1);

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[secIdx].stateValues.creditAchieved).eq(1);
        },
    );

    it(
        "event carries an ISO 8601 UTC timestamp and version 0.2.0",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <answer name="ans"><mathInput name="mi" />x</answer>
    `);
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans"),
                core,
            });

            const [event] = await submittedEvents();
            expect(event.version).eq("0.2.0");
            expect(event.timestamp).match(
                /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$/,
            );
            // A real instant, which a host can parse with `new Date`.
            expect(new Date(event.timestamp).toISOString()).eq(event.timestamp);
        },
    );
});

describe("Submitted event response types @group1", async () => {
    it(
        "names the type of each response, one per entry, which a host reads to show them",
        { tags: ["internal"] },
        async () => {
            // The editor's responses tab shows a submission only when
            // `componentTypes` has one type per response.
            const { core, resolvePathToNodeIdx, submittedEvents } =
                await createCoreRecordingEvents(`
    <answer name="shared"><mathInput name="mi1" /><mathInput name="mi2" /><award><when>$mi1 = x and $mi2 = y</when></award></answer>
    <answer name="each"><mathInput name="mi3" /><textInput name="ti" /><award><when>$mi3 = x and $ti = a</when></award></answer>
    <group name="g" hide><math>x</math><math>y</math></group>
    <answer name="undecided"><award><when><collect isResponse componentType="math" from="$g"/> = (x,y) and <text isResponse>a</text> = a</when></award></answer>
    `);
            for (const name of ["shared", "each", "undecided"]) {
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            const events = await submittedEvents();
            expect(events.map((e) => e.result.componentTypes)).eqls([
                // decided at load: one type, given for each entry
                ["math", "math"],
                ["math", "text"],
                // not decided (TYPES-2.3): each named by the value it holds
                ["math", "math", "text"],
            ]);
            for (const event of events) {
                expect(event.result.componentTypes.length).eq(
                    event.result.response.length,
                );
            }
        },
    );
});

/**
 * An answer's `submitted` event names it by `rootName`, which a host such as
 * doenet.org records each submission under. An answer with no name path is
 * named by its `stateId`, which is the same on every load of the document
 * with the same saved state, where its index is not (D30, D65 decision 3,
 * #2365, the Tier 3 note in saving.md).
 */
describe("The rootName of a submitted answer across a reload @group1", async () => {
    it(
        "an unnamed answer made by a copy keeps its rootName when the page is loaded again",
        { tags: [...principle("SAVING-2.3"), "internal"] },
        async () => {
            // #2349's document: on the first load `ci` has no selection when the
            // copy of `a` is made; loaded again with one, the copy's components
            // are made in another order and get other indices
            const doenetML = `
<mathInput name="mi"/>
<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
<p name="a">$ci <mathInput/> <answer>z</answer></p>
<p copy="$a"/>
<problem><answer>x</answer></problem>
<answer name="named">y</answer>
<repeatForSequence length="2"><answer>w</answer></repeatForSequence>
`;
            /** The indices of the answers, in the order they were made. */
            function answerIndices(core: any): number[] {
                return core
                    .core!._components.filter(
                        (component: any) =>
                            component?.componentType === "answer",
                    )
                    .map((answer: any) => answer.componentIdx);
            }

            const events: Record<string, any>[] = [];
            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                    requestedVariantIndex: 1,
                    sendEvent: (payload) => events.push(payload),
                });
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await updateSelectedIndices({
                componentIdx: await resolvePathToNodeIdx("ci"),
                selectedIndices: [2],
                core,
            });
            const generatedVariantInfo = (
                await core.returnAllStateVariables(false, true)
            )[await resolvePathToNodeIdx("_document1")].stateValues
                .generatedVariantInfo;
            await core.saveImmediately();

            async function submitEach() {
                const indices = answerIndices(core);
                for (const componentIdx of indices) {
                    await submitAnswer({ componentIdx, core });
                }
                await core.core!.processQueue.runExclusive(async () => {});
                const submitted = events
                    .filter((e) => e.verb === "submitted")
                    .map((e) => JSON.parse(e.object));
                events.length = 0;
                // the viewer's answer response button asks the host for the
                // responses recorded under the same name
                const rendererState =
                    core.core!.rendererInstructionBuilder.rendererState;
                const instructionRootNames: Record<number, string> = {};
                for (const state of Object.values(rendererState) as any[]) {
                    for (const child of state?.childrenInstructions ?? []) {
                        if (child?.componentType === "answer") {
                            instructionRootNames[child.componentIdx] =
                                child.rootName;
                        }
                    }
                }
                for (const object of submitted) {
                    expect(instructionRootNames[object.componentIdx]).eq(
                        object.rootName,
                    );
                }
                return {
                    indices,
                    rootNames: submitted.map((object) => object.rootName),
                };
            }
            const firstLoad = await submitEach();

            // loaded again as the viewer loads a saved page
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                requestedVariant: JSON.parse(
                    JSON.stringify(generatedVariantInfo),
                ),
                initialState: scoreState.state,
                sendEvent: (payload) => events.push(payload),
            }));
            const loadedAgain = await submitEach();

            // the indices of the answers the copy and the repeat made moved
            expect(loadedAgain.indices).not.eqls(firstLoad.indices);
            // but each answer is reported as it was
            expect(firstLoad.rootNames.length).eq(6);
            expect(loadedAgain.rootNames).eqls(firstLoad.rootNames);
            expect(new Set(firstLoad.rootNames).size).eq(6);
            expect(firstLoad.rootNames).toContain("named");
            for (const rootName of firstLoad.rootNames) {
                expect(rootName).not.toMatch(/^_id_/);
            }
        },
    );
});
