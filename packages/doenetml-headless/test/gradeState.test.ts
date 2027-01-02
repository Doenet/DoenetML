import { describe, expect, it } from "vitest";
import { gradeState, HeadlessError, loadDefaultCoreFactory } from "../src";
import { answerIdx, stateAfter, submitAnswerAt, typeMath } from "./helpers";

/** The `data_format_version` the default core writes and reads. */
const data_format_version = (await loadDefaultCoreFactory()).dataFormatVersion;

async function refusal(promise: Promise<unknown>) {
    try {
        await promise;
    } catch (e) {
        expect(e).toBeInstanceOf(HeadlessError);
        return e as HeadlessError;
    }
    throw Error("expected a refusal");
}

const twoAnswers = `
    <answer name="a">x</answer>
    <answer name="b">y</answer>
    `;

describe("gradeState", () => {
    it("recomputes each answer's credit from the stored inputs, with the stored values beside it", async () => {
        const state = await stateAfter(twoAnswers, async (core) => {
            const a = await answerIdx(core, "a");
            await typeMath(core, a.inputs[0].componentIdx, "x");
            await submitAnswerAt(core, a.componentIdx);
            const b = await answerIdx(core, "b");
            await typeMath(core, b.inputs[0].componentIdx, "z");
            await submitAnswerAt(core, b.componentIdx);
        });

        const result = await gradeState(twoAnswers, 1, state);
        expect(
            result.answers.map(({ stableKey, credit, stored }) => ({
                stableKey,
                credit,
                stored,
            })),
        ).toEqual([
            {
                stableKey: "a",
                credit: 1,
                stored: { creditAchieved: 1, numSubmissions: 1 },
            },
            {
                stableKey: "b",
                credit: 0,
                stored: { creditAchieved: 0, numSubmissions: 1 },
            },
        ]);
        expect(result.document).toEqual({
            credit: 0.5,
            stored: { creditAchieved: 0.5 },
        });
        expect(result.savedState).toEqual({
            dataFormatVersion: data_format_version,
            onSubmission: true,
        });
        expect(result.numVariants).toBe(1);
        expect(result.variantIndex).toBe(1);
    });

    it("grades the other answers when one is there only for the attempts left, and says which", async () => {
        // The grader ignores the host's limit, under which `r[2].b` is there.
        const doenetML = `
            <number name="k"><conditionalContent><case condition="$a.numAttemptsLeft = 0">2</case><else>1</else></conditionalContent></number>
            <answer name="a">x</answer>
            <repeatForSequence name="r" length="$k"><answer name="b">y</answer></repeatForSequence>
            <answer name="z">z</answer>`;
        const flags = { maxNumAttempts: 1 };
        const state = await stateAfter(
            doenetML,
            async (core) => {
                for (const [key, latex] of [
                    ["a", "x"],
                    ["z", "w"],
                    ["r[2].b", "y"],
                ]) {
                    const answer = await answerIdx(core, key);
                    await typeMath(core, answer.inputs[0].componentIdx, latex);
                    await submitAnswerAt(core, answer.componentIdx);
                }
            },
            { flags },
        );

        const { answers } = await gradeState(doenetML, 1, state, { flags });
        expect(
            answers.map(({ stableKey, credit, stored, error }) => [
                stableKey,
                credit,
                stored.creditAchieved,
                error !== undefined,
            ]),
        ).toEqual([
            ["a", 1, 1, false],
            ["r[1].b", 0, 0, false],
            ["r[2].b", 1, 1, true],
            ["z", 0, 0, false],
        ]);
    });

    it("accepts the state as stored JSON text", async () => {
        const state = await stateAfter(twoAnswers, async () => {});
        const result = await gradeState(twoAnswers, 1, JSON.stringify(state));
        expect(result.answers.map((a) => a.credit)).toEqual([0, 0]);
    });

    it("grades what the state holds when an input changed after the submission", async () => {
        const doenetML = `<answer name="a">x</answer>`;
        const state = await stateAfter(doenetML, async (core) => {
            const a = await answerIdx(core, "a");
            await typeMath(core, a.inputs[0].componentIdx, "x");
            await submitAnswerAt(core, a.componentIdx);
            await typeMath(core, a.inputs[0].componentIdx, "y");
        });

        const result = await gradeState(doenetML, 1, state);
        expect(result.answers[0].credit).toBe(0);
        expect(result.answers[0].stored).toEqual({
            creditAchieved: 1,
            numSubmissions: 1,
        });
        // Not the report of the submission, so a host should not grade it
        expect(result.savedState.onSubmission).toBe(false);
    });

    describe("with a submitted answer's credit changed in the state", () => {
        const doenetML = `<answer name="a">x</answer>`;

        /** Submit a wrong answer, and grade its state with the credit made 1. */
        async function gradeChangedState() {
            const state = await stateAfter(doenetML, async (core) => {
                const a = await answerIdx(core, "a");
                await typeMath(core, a.inputs[0].componentIdx, "y");
                await submitAnswerAt(core, a.componentIdx);
            });
            const snapshot = JSON.parse(state.coreState as string);
            const saved = JSON.parse(snapshot.state);
            saved.state.push([[], "a", "credit", "n", 1]);
            snapshot.state = JSON.stringify(saved);

            const result = await gradeState(doenetML, 1, {
                ...state,
                coreState: JSON.stringify(snapshot),
            });
            return result.answers[0];
        }

        // Without this, the test below could fail for another reason.
        it("reads the changed credit as the stored one", async () => {
            expect((await gradeChangedState()).stored).toEqual({
                creditAchieved: 1,
                numSubmissions: 1,
            });
        });

        // The cells core takes no second submission of an answer that hasn't
        // changed since its last, so its credit is what the state says (see the
        // README).
        it.fails("works out the credit from the inputs", async () => {
            expect((await gradeChangedState()).credit).toBe(0);
        });
    });

    it("grades an answer whose attempts are used up", async () => {
        const doenetML = `<answer name="a" maxNumAttempts="2">x</answer>`;
        const state = await stateAfter(doenetML, async (core) => {
            const a = await answerIdx(core, "a");
            await typeMath(core, a.inputs[0].componentIdx, "y");
            await submitAnswerAt(core, a.componentIdx);
            await typeMath(core, a.inputs[0].componentIdx, "x");
            await submitAnswerAt(core, a.componentIdx);
            // No attempt left: the input no longer takes a value
            await typeMath(core, a.inputs[0].componentIdx, "z");
            const [after] = await core.getAnswers();
            expect(after.creditAchievedIfSubmit).toBe(1);
        });

        const result = await gradeState(doenetML, 1, state);
        expect(result.answers[0].stored).toEqual({
            creditAchieved: 1,
            numSubmissions: 2,
        });
        expect(result.answers[0].credit).toBe(1);
    });

    it("grades from the state an input that is not in the answer's response", async () => {
        // Duane's example on #2499: `b` decides the credit but the author
        // left it out of the response, so no event carries it.
        const doenetML = `
    <mathInput name="a" forAnswer="$ans" />
    <mathInput name="b" />
    <answer name="ans"><award><when>$a = $b</when></award></answer>
    `;
        async function stateWith(aValue: string, bValue: string) {
            return stateAfter(doenetML, async (core) => {
                for (const [name, latex] of [
                    ["a", aValue],
                    ["b", bValue],
                ]) {
                    const r = await core.resolvePath(name);
                    if (r.status !== "resolved") throw Error(name);
                    await typeMath(core, r.component.componentIdx, latex);
                }
                await submitAnswerAt(
                    core,
                    (await answerIdx(core, "ans")).componentIdx,
                );
            });
        }
        expect(
            (await gradeState(doenetML, 1, await stateWith("3", "3")))
                .answers[0].credit,
        ).toBe(1);
        expect(
            (await gradeState(doenetML, 1, await stateWith("3", "4")))
                .answers[0].credit,
        ).toBe(0);
    });

    it("reads the document's credit with a pretzel, rather than summing answers", async () => {
        const doenetML = `
    <answer name="x1">1</answer>
    <pretzel name="p">
        <problem><statement><p>1+1?</p></statement><answer>2</answer></problem>
        <problem><statement><p>1+2?</p></statement><answer>3</answer></problem>
        <problem><statement><p>1+3?</p></statement><answer>4</answer></problem>
    </pretzel>
    `;
        const state = await stateAfter(doenetML, async (core) => {
            const x1 = await answerIdx(core, "x1");
            await typeMath(core, x1.inputs[0].componentIdx, "1");
            await submitAnswerAt(core, x1.componentIdx);
        });
        const result = await gradeState(doenetML, 1, state);
        // The answer and the pretzel are the document's two scored parts,
        // and both are among the answers; the problems' own answers are not
        expect(result.document.credit).toBe(0.5);
        expect(
            result.answers.map((a) => [a.stableKey, a.componentType, a.credit]),
        ).toEqual([
            ["x1", "answer", 1],
            ["p", "pretzel", 0],
        ]);
        const pretzel = result.answers[1];
        expect(pretzel.inputs).toEqual([]);
        expect(pretzel.stored).toEqual({
            creditAchieved: 0,
            numSubmissions: 0,
        });
    });

    it("reads the document's credit with a section-wide check work", async () => {
        const doenetML = `
    <answer name="out">1</answer>
    <section name="sec" sectionWideCheckWork>
        <answer name="in1">x</answer>
        <answer name="in2">y</answer>
    </section>
    `;
        const state = await stateAfter(doenetML, async (core) => {
            for (const [key, latex] of [
                ["out", "1"],
                ["in1", "x"],
                ["in2", "z"],
            ]) {
                const answer = await answerIdx(core, key);
                await typeMath(core, answer.inputs[0].componentIdx, latex);
            }
        });
        const result = await gradeState(doenetML, 1, state);
        expect(result.answers.map((a) => a.credit)).toEqual([1, 1, 0]);
        // The section is one scored part, worth its answers' mean: (1 + 0.5) / 2
        expect(result.document.credit).toBe(0.75);
        expect(result.document.stored.creditAchieved).toBe(0);
    });

    it("gives the same credit whatever the display flags", async () => {
        const doenetML = `<problem>
        <p><answer name="a">x</answer></p>
        <hint><p>Think.</p></hint>
        <solution><p>It is x.</p></solution>
        <p><answer name="b"><award>y</award><award credit="0.5">z</award></answer></p>
        <feedback condition="$a.creditAchieved = 1"><p>Good.</p></feedback>
    </problem>`;
        const state = await stateAfter(doenetML, async (core) => {
            const a = await answerIdx(core, "a");
            await typeMath(core, a.inputs[0].componentIdx, "x");
            await submitAnswerAt(core, a.componentIdx);
            const b = await answerIdx(core, "b");
            await typeMath(core, b.inputs[0].componentIdx, "z");
            await submitAnswerAt(core, b.componentIdx);
        });
        const credits = async (flags?: Record<string, unknown>) => {
            const result = await gradeState(doenetML, 1, state, { flags });
            return {
                answers: result.answers.map((a) => [a.credit, a.stored]),
                document: result.document,
            };
        };
        const expected = await credits();
        expect(expected.document.credit).toBe(0.75);
        for (const flags of [
            { showCorrectness: false },
            { showFeedback: false },
            { showHints: false },
            { solutionDisplayMode: "none" },
            { readOnly: true },
        ]) {
            expect(await credits(flags), JSON.stringify(flags)).toEqual(
                expected,
            );
        }
    });

    it("gives full credit for whatever weighs nothing", async () => {
        // The document's own value, passed through (see the README)
        for (const [doenetML, credit] of [
            [`<p>No answers.</p>`, 1],
            [`<answer name="a" weight="0">x</answer>`, 1],
            // The empty problem has full credit of its own but weighs nothing
            // beside the unanswered answer, so it adds nothing to the document
            [
                `<problem><p>Nothing to answer.</p></problem><answer name="a">x</answer>`,
                0,
            ],
        ] as const) {
            const state = await stateAfter(doenetML, async () => {});
            const result = await gradeState(doenetML, 1, state);
            expect(result.document.credit, doenetML).toBe(credit);
        }
    });

    describe("refuses", () => {
        it("a state whose data_format_version the core does not read", async () => {
            const state = await stateAfter(twoAnswers, async () => {});
            const error = await refusal(
                gradeState(twoAnswers, 1, {
                    ...state,
                    data_format_version: "0.7.0",
                }),
            );
            expect(error.code).toBe("dataFormatVersion");
            expect(error.message).toContain('"0.7.0"');
            expect(error.message).toContain(`"${data_format_version}"`);
        });

        it("a state for another variant", async () => {
            const doenetML = `<selectFromSequence name="n" from="1" to="5" /><answer name="a">$n</answer>`;
            const state = await stateAfter(doenetML, async () => {}, {
                variantIndex: 2,
            });
            expect((await gradeState(doenetML, 2, state)).variantIndex).toBe(2);
            const error = await refusal(gradeState(doenetML, 3, state));
            expect(error.code).toBe("variantMismatch");
            expect(error.message).toContain("variant 2");
            expect(error.message).toContain("variant 3");
        });

        it("a state for another attempt, when the attempt is given", async () => {
            const state = await stateAfter(twoAnswers, async () => {});
            await gradeState(twoAnswers, 1, state, { attemptNumber: 1 });
            const error = await refusal(
                gradeState(twoAnswers, 1, state, { attemptNumber: 2 }),
            );
            expect(error.code).toBe("attemptMismatch");

            // A state that records no attempt is not checked against one
            const { attemptNumber, ...noAttempt } = state;
            expect(attemptNumber).toBe(1);
            await gradeState(twoAnswers, 1, noAttempt, { attemptNumber: 2 });
        });

        it("a variant the document does not have, even when the state names it", async () => {
            // With no cid to tie the state to its source, the state's own
            // variant passes the first check; the core then runs the only
            // variant there is.
            const state = await stateAfter(twoAnswers, async () => {});
            const coreInfo = JSON.parse(state.coreInfo as string);
            coreInfo.variantIndex = 2;
            const error = await refusal(
                gradeState(twoAnswers, 2, {
                    ...state,
                    cid: "",
                    coreInfo: JSON.stringify(coreInfo),
                }),
            );
            expect(error.code).toBe("variantMismatch");
            expect(error.message).toContain("ran as variant 1");
        });

        it("a state written for a different document source", async () => {
            const state = await stateAfter(twoAnswers, async () => {});
            const error = await refusal(gradeState(twoAnswers + " ", 1, state));
            expect(error.code).toBe("documentMismatch");
        });

        it("something that is not a state report", async () => {
            for (const bad of ["not json", "[1]", { data_format_version }]) {
                const error = await refusal(
                    gradeState(twoAnswers, 1, bad as any),
                );
                expect(error.code).toBe("invalidState");
            }
            // The right fields, but a `coreState` that is no state
            const state = await stateAfter(twoAnswers, async () => {});
            for (const coreState of ["not json", "null", "[]", "3"]) {
                const error = await refusal(
                    gradeState(twoAnswers, 1, { ...state, coreState }),
                );
                expect(error.code, coreState).toBe("invalidState");
                expect(error.message).toContain("coreState");
            }
        });
    });
});
