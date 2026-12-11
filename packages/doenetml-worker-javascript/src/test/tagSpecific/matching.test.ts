import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { clearMatches, setMatch, submitAnswer } from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { calculateMatchingCredit } from "../../components/Matching";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * The Runestone "dates" cardsort plus a distractor response and a
 * distractor premise. Premises (authored order): Louisiana Purchase,
 * Gettysburg, Moon landing (distractor). Responses: 1803, 1863, 1776
 * (distractor).
 */
function dates(attributes = "") {
    return `
    <matching name="m"${attributes ? " " + attributes : ""}>
        <label>Match each event with its year</label>
        <match><premise>Louisiana Purchase</premise><response>1803</response></match>
        <match><premise>Battle of Gettysburg</premise><response>1863</response></match>
        <match><response>1776</response></match>
        <premise>The Moon landing</premise>
    </matching>
    <p>Credit: <number extend="$m.creditAchieved" name="ca" /></p>
    `;
}

async function stateValuesOf(core: any, componentIdx: number) {
    return (await core.returnAllStateVariables(false, true))[componentIdx]
        .stateValues;
}

describe("calculateMatchingCredit", () => {
    it("scores each premise by set overlap", { tags: ["internal"] }, () => {
        const correct = [[1], [2], []];
        expect(
            calculateMatchingCredit({
                matched: [[1], [2], []],
                correct,
                matchPartial: true,
            }),
        ).eq(1);
        expect(
            calculateMatchingCredit({
                matched: [[1], [3], []],
                correct,
                matchPartial: true,
            }),
        ).closeTo(2 / 3, 1e-12);
        expect(
            calculateMatchingCredit({
                matched: [[1], [3], []],
                correct,
                matchPartial: false,
            }),
        ).eq(0);
        // a distractor premise that was matched loses its share
        expect(
            calculateMatchingCredit({
                matched: [[1], [2], [3]],
                correct,
                matchPartial: true,
            }),
        ).closeTo(2 / 3, 1e-12);
    });

    it(
        "many-to-many uses intersection over union",
        { tags: ["internal"] },
        () => {
            expect(
                calculateMatchingCredit({
                    matched: [[1, 3]],
                    correct: [[1, 2]],
                    matchPartial: true,
                }),
            ).closeTo(1 / 3, 1e-12);
            expect(
                calculateMatchingCredit({
                    matched: [],
                    correct: [],
                    matchPartial: true,
                }),
            ).eq(0);
        },
    );
});

describe("Matching tag tests @group1", async () => {
    it(
        "structure: <match> is unwrapped, correct matches, distractors",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: dates(),
            });
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("m"),
            );

            expect(sv.numPremises).eq(3);
            expect(sv.numResponses).eq(3);
            expect(sv.correctMatches).eqls([[1], [2], []]);
            expect(sv.premiseTexts).eqls([
                "Louisiana Purchase",
                "Battle of Gettysburg",
                "The Moon landing",
            ]);
            expect(sv.responseTexts).eqls(["1803", "1863", "1776"]);
            expect(sv.premisesLabel).eq("Items");
            expect(sv.responsesLabel).eq("Matches");
            expect(sv.matchPartial).eq(true);
            expect(sv.matchedResponses).eqls([[], [], []]);
            // nothing matched earns nothing, though the distractor premise is
            // right while unmatched
            expect(sv.creditAchievedIfSubmit).eq(0);
            expect(sv.premiseChildIndices.length).eq(3);
            expect(sv.responseChildIndices.length).eq(3);
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
            expect(getDiagnosticsByType(core).accessibility.length).eq(0);
        },
    );

    it(
        "setMatch replaces in single mode; submit records credit and responses",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: dates(),
            });
            const mIdx = await resolvePathToNodeIdx("m");

            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 2,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 1,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 2,
                response: 2,
                core,
            });
            let sv = await stateValuesOf(core, mIdx);
            expect(sv.matchedResponses).eqls([[1], [2], []]);
            expect(sv.currentResponses).eqls([[1], [2], []]);
            expect(sv.creditAchievedIfSubmit).eq(1);
            expect(sv.creditAchieved).eq(0);

            await submitAnswer({ componentIdx: mIdx, core });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.creditAchieved).eq(1);
            expect(sv.submittedResponses).eqls([[1], [2], []]);
            expect(sv.numSubmissions).eq(1);

            // matching the distractor premise costs its share
            await setMatch({
                componentIdx: mIdx,
                premise: 3,
                response: 3,
                core,
            });
            await submitAnswer({ componentIdx: mIdx, core });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.creditAchieved).closeTo(2 / 3, 1e-12);

            await setMatch({
                componentIdx: mIdx,
                premise: 3,
                response: 3,
                matched: false,
                core,
            });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.matchedResponses).eqls([[1], [2], []]);

            await clearMatches({ componentIdx: mIdx, core });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.matchedResponses).eqls([[], [], []]);
        },
    );

    it("a blank submission earns 0; once anything is matched, distractors count", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: dates(),
        });
        let mIdx = await resolvePathToNodeIdx("m");
        await submitAnswer({ componentIdx: mIdx, core });
        let sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchieved).eq(0);

        // one wrong match: only the untouched distractor premise's share
        await setMatch({ componentIdx: mIdx, premise: 1, response: 2, core });
        await submitAnswer({ componentIdx: mIdx, core });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchieved).closeTo(1 / 3, 1e-12);

        // one right match: its share and the distractor's
        await setMatch({ componentIdx: mIdx, premise: 1, response: 1, core });
        await submitAnswer({ componentIdx: mIdx, core });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchieved).closeTo(2 / 3, 1e-12);

        // unmatching everything again earns 0
        await clearMatches({ componentIdx: mIdx, core });
        await submitAnswer({ componentIdx: mIdx, core });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchieved).eq(0);

        // every premise a distractor: blank is 0, a match loses its share
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <matching name="m" shuffleOrder="false">
        <label>Match</label>
        <premise>a</premise><premise>b</premise>
        <response>1</response>
    </matching>`,
        }));
        mIdx = await resolvePathToNodeIdx("m");
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchievedIfSubmit).eq(0);
        await setMatch({ componentIdx: mIdx, premise: 1, response: 1, core });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchievedIfSubmit).closeTo(1 / 2, 1e-12);

        // every real premise right, the distractor untouched: full credit
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <matching name="m" shuffleOrder="false">
        <label>Match</label>
        <match><premise>a</premise><response>1</response></match>
        <premise>distractor</premise>
    </matching>`,
        }));
        mIdx = await resolvePathToNodeIdx("m");
        await setMatch({ componentIdx: mIdx, premise: 1, response: 1, core });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchievedIfSubmit).eq(1);
    });

    it("matchPartial false is all-or-nothing", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: dates(`matchPartial="false"`),
        });
        const mIdx = await resolvePathToNodeIdx("m");
        await setMatch({ componentIdx: mIdx, premise: 1, response: 1, core });
        let sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchievedIfSubmit).eq(0);
        await setMatch({ componentIdx: mIdx, premise: 2, response: 2, core });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchievedIfSubmit).eq(1);
    });

    it(
        "many-one: several premises share one response",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
            <matching name="m" shuffleOrder="false">
                <shortDescription>Sums</shortDescription>
                <match><premise>2+3</premise><premise>4+1</premise><response>5</response></match>
                <match><premise>12+2</premise><response>14</response></match>
            </matching>`,
            });
            const mIdx = await resolvePathToNodeIdx("m");
            let sv = await stateValuesOf(core, mIdx);
            expect(sv.correctMatches).eqls([[1], [1], [2]]);
            for (const [premise, response] of [
                [1, 1],
                [2, 1],
                [3, 2],
            ]) {
                await setMatch({ componentIdx: mIdx, premise, response, core });
            }
            sv = await stateValuesOf(core, mIdx);
            expect(sv.creditAchievedIfSubmit).eq(1);
        },
    );

    it(
        "many-to-many with matches references",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
            <matching name="m" allowMultipleMatches shuffleOrder="false">
                <label>Cards</label>
                <premise matches="$jack $heart">Jack of Hearts</premise>
                <premise matches="$queen $spade">Queen of Spades</premise>
                <premise>Joker</premise>
                <response name="jack">Jack</response>
                <response name="queen">Queen</response>
                <response name="heart">Heart</response>
                <response name="spade">Spade</response>
                <response name="club">Club</response>
            </matching>`,
            });
            const mIdx = await resolvePathToNodeIdx("m");
            let sv = await stateValuesOf(core, mIdx);
            expect(sv.correctMatches).eqls([[1, 3], [2, 4], []]);

            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 3,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 1,
                core,
            });
            sv = await stateValuesOf(core, mIdx);
            // multiple mode adds rather than replaces, kept sorted
            expect(sv.matchedResponses[0]).eqls([1, 3]);
            await setMatch({
                componentIdx: mIdx,
                premise: 2,
                response: 2,
                core,
            });
            sv = await stateValuesOf(core, mIdx);
            // premise 2 has 1 of 2: 1/2; premise 1: 1; joker: 1
            expect(sv.creditAchievedIfSubmit).closeTo((1 + 0.5 + 1) / 3, 1e-12);
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
        },
    );

    it("warnings: no premises, no responses, bad reference, multiple matches, missing name", async () => {
        let { core } = await createTestCore({
            doenetML: `<matching><label>x</label><response>a</response></matching>`,
        });
        expect(
            getDiagnosticsByType(core).warnings.map((w: any) => w.code),
        ).toContain("doenet-w0242");

        ({ core } = await createTestCore({
            doenetML: `<matching><label>x</label><premise>a</premise></matching>`,
        }));
        expect(
            getDiagnosticsByType(core).warnings.map((w: any) => w.code),
        ).toContain("doenet-w0228");

        ({ core } = await createTestCore({
            doenetML: `<matching><label>x</label><premise matches="$p2">a</premise><premise name="p2">b</premise><response>c</response></matching>`,
        }));
        expect(
            getDiagnosticsByType(core).warnings.map((w: any) => w.code),
        ).toContain("doenet-w0229");

        ({ core } = await createTestCore({
            doenetML: `<matching><label>x</label><premise matches="$r1 $r2">a</premise><response name="r1">1</response><response name="r2">2</response></matching>`,
        }));
        expect(
            getDiagnosticsByType(core).warnings.map((w: any) => w.code),
        ).toContain("doenet-w0230");

        ({ core } = await createTestCore({
            doenetML: `<matching><match><premise>a</premise><response>1</response><response>2</response></match></matching>`,
        }));
        const diagnostics = getDiagnosticsByType(core);
        expect(diagnostics.warnings.map((w: any) => w.code)).toContain(
            "doenet-w0231",
        );
        expect(diagnostics.accessibility.length).eq(1);
    });

    it(
        "items a composite makes inside a <match> belong to that match",
        { tags: ["internal"] },
        async () => {
            for (const [label, firstMatch] of [
                [
                    "repeat",
                    `<match><repeat for="1 2" valueName="v"><premise>p$v</premise></repeat><response>r1</response></match>`,
                ],
                [
                    "group",
                    `<match><group><premise>p1</premise><premise>p2</premise></group><response>r1</response></match>`,
                ],
                [
                    "conditionalContent",
                    `<match><premise>p1</premise><conditionalContent condition="true"><premise>p2</premise><response>r1</response></conditionalContent></match>`,
                ],
                ["reference", `<match>$q0<premise>p2</premise>$s0</match>`],
                [
                    "extended premise",
                    `<match><premise extend="$q0" /><premise>p2</premise><response>r1</response></match>`,
                ],
                [
                    "response in a group",
                    `<match><premise>p1</premise><premise>p2</premise><group><response>r1</response></group></match>`,
                ],
            ]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
    <setup><premise name="q0">p1</premise><response name="s0">r1</response></setup>
    <matching name="m" shuffleOrder="false">
        <label>Match</label>
        ${firstMatch}
        <match><premise>p3</premise><response>r2</response></match>
    </matching>`,
                });
                const sv = await stateValuesOf(
                    core,
                    await resolvePathToNodeIdx("m"),
                );
                expect(sv.premiseTexts, label).eqls(["p1", "p2", "p3"]);
                expect(sv.responseTexts, label).eqls(["r1", "r2"]);
                expect(sv.correctMatches, label).eqls([[1], [1], [2]]);
                expect(
                    getDiagnosticsByType(core).warnings.map((w: any) => w.code),
                    label,
                ).eqls([]);
            }

            // two responses made in one match: the first is the match
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <matching name="m" shuffleOrder="false">
        <label>Match</label>
        <match><premise>p1</premise><repeat for="1 2" valueName="v"><response>r$v</response></repeat></match>
    </matching>`,
            });
            let sv = await stateValuesOf(core, await resolvePathToNodeIdx("m"));
            expect(sv.correctMatches).eqls([[1]]);

            // a repeat of whole matches
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <matching name="m" shuffleOrder="false">
        <label>Match</label>
        <repeat for="1 2 3" valueName="v"><match><premise>p$v</premise><response>r$v</response></match></repeat>
    </matching>`,
            }));
            sv = await stateValuesOf(core, await resolvePathToNodeIdx("m"));
            expect(sv.correctMatches).eqls([[1], [2], [3]]);

            // a match inside a match: its items go together, with a warning
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <matching name="m" shuffleOrder="false">
        <label>Match</label>
        <match><premise>p1</premise><response>r1</response>
            <match><premise>p2</premise><response>r2</response></match>
        </match>
    </matching>`,
            }));
            sv = await stateValuesOf(core, await resolvePathToNodeIdx("m"));
            expect(sv.correctMatches).eqls([[1], [2]]);
            const nested = getDiagnosticsByType(core).warnings.filter(
                (w: any) => w.code === "doenet-w0240",
            );
            expect(nested.length).eq(1);
            expect(nested[0].position?.start?.line).eq(5);

            // a match holding only a match
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <matching name="m" shuffleOrder="false">
        <label>Match</label>
        <match><match><premise>p1</premise><response>r1</response></match></match>
    </matching>`,
            }));
            sv = await stateValuesOf(core, await resolvePathToNodeIdx("m"));
            expect(sv.correctMatches).eqls([[1]]);
            expect(
                getDiagnosticsByType(core).warnings.map((w: any) => w.code),
            ).eqls(["doenet-w0240"]);
        },
    );

    it(
        "an item copied out of a <match> is in no match; extra responses a composite made are reported",
        { tags: ["internal"] },
        async () => {
            // a premise and a response written outside the match, extending
            // ones inside it, are a distractor premise and a distractor response
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<matching name="m" shuffleOrder="false"><label>x</label>
            <match><premise name="p">a</premise><response name="r">1</response></match>
            <premise extend="$p" />
            <response extend="$r" />
            </matching>`,
            });
            let sv = await stateValuesOf(core, await resolvePathToNodeIdx("m"));
            expect(sv.correctMatches).eqls([[1], []]);
            expect(
                getDiagnosticsByType(core).warnings.map((w: any) => w.code),
            ).not.toContain("doenet-w0230");

            // more than one response in a match, made by a composite, is
            // reported at the match, once
            for (const inner of [
                `<group><response>1</response><response>2</response></group>`,
                `<repeat for="1 2" valueName="v"><response>$v</response></repeat>`,
                `<response>1</response><response>2</response>`,
            ]) {
                ({ core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `<matching name="m" shuffleOrder="false"><label>x</label>

<match><premise>a</premise>${inner}</match>
            </matching>`,
                }));
                sv = await stateValuesOf(core, await resolvePathToNodeIdx("m"));
                expect(sv.correctMatches, inner).eqls([[1]]);
                const warnings = getDiagnosticsByType(core).warnings.filter(
                    (w: any) => w.code === "doenet-w0231",
                );
                expect(warnings.length, inner).eq(1);
                expect(warnings[0].position?.start?.line, inner).eq(3);
            }
        },
    );

    it(
        "a stray list child does not move the items out of their slots",
        { tags: ["internal"] },
        async () => {
            for (const stray of [
                `<numberList>1 2</numberList>`,
                `$nl`,
                `<match><premise>a</premise><response>A</response></match><mathList>x y</mathList>`,
            ]) {
                for (const requestedVariantIndex of [1, 2]) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `
    <numberList name="nl">7 8 9</numberList>
    <matching name="m">
        <label>Match</label>
        ${stray}
        <match><premise>b</premise><response>B</response></match>
        <match><premise>c</premise><response>C</response></match>
        <description><p>About</p></description>
    </matching>`,
                            requestedVariantIndex,
                        },
                    );
                    const mIdx = await resolvePathToNodeIdx("m");
                    const rendererState = (core as any).core
                        .rendererInstructionBuilder.rendererState;
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const { stateValues, childrenInstructions } =
                        rendererState[mIdx];
                    for (const [kind, childIndices, texts] of [
                        [
                            "premise",
                            stateValues.premiseSlotChildIndices,
                            stateValues.premiseSlotTexts,
                        ],
                        [
                            "response",
                            stateValues.responseSlotChildIndices,
                            stateValues.responseSlotTexts,
                        ],
                    ]) {
                        (texts as string[]).forEach((text, ind) => {
                            const child =
                                childrenInstructions[childIndices[ind]];
                            expect(child?.componentType, `${stray} ${kind}`).eq(
                                kind,
                            );
                            expect(
                                stateVariables[child.componentIdx].stateValues
                                    .text,
                            ).eq(text);
                        });
                    }
                    expect(
                        childrenInstructions[stateValues.descriptionChildInd]
                            ?.componentType,
                    ).eq("description");

                    // a move by slot moves the items shown in those slots
                    await core.requestAction({
                        componentIdx: mIdx,
                        actionName: "setMatch",
                        args: {
                            premiseSlot: 1,
                            responseSlot: 1,
                            matched: true,
                        },
                    });
                    const sv = await stateValuesOf(core, mIdx);
                    expect(
                        sv.matchedResponses[sv.premiseOrder[0] - 1],
                        stray,
                    ).eqls([sv.responseOrder[0]]);
                }
            }
        },
    );

    it(
        "the record holds response indices; the text is only in responseText",
        { tags: ["internal"] },
        async () => {
            const events: any[] = [];
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <matching name="m" shuffleOrder="false" allowMultipleMatches>
        <label>Match</label>
        <premise matches="$five">two plus three</premise>
        <premise matches="$mfive">four plus one</premise>
        <premise matches="$ab $pic">letters</premise>
        <premise>
            written
            across lines
        </premise>
        <response name="five">5</response>
        <response name="mfive"><m>5</m></response>
        <response name="ab">a,   b</response>
        <response name="pic"><image source="x.png" description="a cat" /></response>
    </matching>
    <p name="p1">$m.submittedResponse3</p>`,
                sendEvent: (payload: any) => events.push(payload),
            });
            const mIdx = await resolvePathToNodeIdx("m");
            let sv = await stateValuesOf(core, mIdx);
            expect(sv.premiseTexts[3]).eq("written across lines");
            expect(sv.responseTexts).eqls(["5", "5", "a, b", ""]);

            // the two "5"s swapped, and "letters" to "a, b" and the picture
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 2,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 2,
                response: 1,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 3,
                response: 3,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 3,
                response: 4,
                core,
            });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.currentResponses).eqls([[2], [1], [3, 4], []]);

            await submitAnswer({ componentIdx: mIdx, core });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.submittedResponses).eqls([[2], [1], [3, 4], []]);
            expect(sv.creditAchieved).closeTo(2 / 4, 1e-12);
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .text,
            ).eq("3, 4");

            await core.core!.processQueue.runExclusive(async () => {});
            const submitted = events
                .filter((e) => e.verb === "submitted")
                .map((e) => JSON.parse(e.result));
            expect(submitted.length).eq(1);
            expect(submitted[0].response).eqls([[2], [1], [3, 4], []]);
            // the picture has no text: named by the letter it is shown with
            expect(submitted[0].responseText).eqls(["5", "5", "a, b, D", ""]);
            expect(submitted[0].componentTypes).eqls(
                Array(4).fill("numberList"),
            );

            // the submitted record stays while the matches change
            await clearMatches({ componentIdx: mIdx, core });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.currentResponses).eqls([[], [], [], []]);
            expect(sv.submittedResponses).eqls([[2], [1], [3, 4], []]);

            // the interacted event says which response changed, and the matches
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 1,
                core,
            });
            await core.core!.processQueue.runExclusive(async () => {});
            const interacted = events
                .filter((e) => e.verb === "interacted")
                .map((e) => JSON.parse(e.result));
            expect(interacted[interacted.length - 1]).eqls({
                premise: 1,
                response: 1,
                matched: true,
                matches: [[1], [], [], []],
            });
            expect(interacted[interacted.length - 2]).eqls({
                cleared: true,
                matches: [[], [], [], []],
            });
        },
    );

    it(
        "a saved state restores in any variant, and a tampered one is normalized",
        { tags: ["internal"] },
        async () => {
            const first = await createTestCore({
                doenetML: dates(),
                requestedVariantIndex: 1,
            });
            let mIdx = await first.resolvePathToNodeIdx("m");
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 1,
                core: first.core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 3,
                response: 2,
                core: first.core,
            });
            await submitAnswer({ componentIdx: mIdx, core: first.core });
            await first.core.saveImmediately();
            const saved = first.scoreState.state as string;

            for (const requestedVariantIndex of [1, 2, 3]) {
                const again = await createTestCore({
                    doenetML: dates(),
                    requestedVariantIndex,
                    initialState: saved,
                });
                mIdx = await again.resolvePathToNodeIdx("m");
                const sv = await stateValuesOf(again.core, mIdx);
                expect(sv.matchedResponses).eqls([[1], [], [2]]);
                expect(sv.submittedResponses).eqls([[1], [], [2]]);
                expect(sv.creditAchieved).closeTo(1 / 3, 1e-12);
            }

            // duplicates, junk, and two matches in single mode
            const tampered = saved.replace(
                /"matchState":\[[^\]]*\](,\[[^\]]*\])*\]/,
                `"matchState":[[1,2,2,"x",null,99,-1,1.5],[3,3],null]`,
            );
            expect(tampered).not.eq(saved);
            let again = await createTestCore({
                doenetML: dates(),
                initialState: tampered,
            });
            mIdx = await again.resolvePathToNodeIdx("m");
            expect(
                (await stateValuesOf(again.core, mIdx)).matchedResponses,
            ).eqls([[1], [3], []]);
            again = await createTestCore({
                doenetML: dates("allowMultipleMatches"),
                initialState: tampered,
            });
            mIdx = await again.resolvePathToNodeIdx("m");
            expect(
                (await stateValuesOf(again.core, mIdx)).matchedResponses,
            ).eqls([[1, 2], [3], []]);
        },
    );

    it(
        "an extended <matching> keeps its matches keys",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <matching name="m" allowMultipleMatches shuffleOrder="false">
        <label>Cards</label>
        <premise matches="$r1 $r2">a</premise>
        <premise matches="$r3">b</premise>
        <match><premise>c</premise><response>4</response></match>
        <response name="r1">1</response>
        <response name="r2">2</response>
        <response name="r3">3</response>
    </matching>
    <matching name="m2" extend="$m" />`,
            });
            for (const name of ["m", "m2"]) {
                const sv = await stateValuesOf(
                    core,
                    await resolvePathToNodeIdx(name),
                );
                expect(sv.correctMatches, name).eqls([[2, 3], [4], [1]]);
            }
            expect(
                getDiagnosticsByType(core).warnings.map((w: any) => w.code),
            ).not.toContain("doenet-w0229");
        },
    );

    it(
        "a fixed matching records no submission; matched must be a boolean",
        { tags: ["internal"] },
        async () => {
            const events: any[] = [];
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML:
                    dates(`fixed`) + dates().replace(`name="m"`, `name="m3"`),
                sendEvent: (payload: any) => events.push(payload),
            });
            const mIdx = await resolvePathToNodeIdx("m");
            await submitAnswer({ componentIdx: mIdx, core });
            await core.core!.processQueue.runExclusive(async () => {});
            expect(events.filter((e) => e.verb === "submitted").length).eq(0);
            expect((await stateValuesOf(core, mIdx)).numSubmissions).eq(0);

            const m3 = await resolvePathToNodeIdx("m3");
            await core.requestAction({
                componentIdx: m3,
                actionName: "setMatch",
                args: { premiseSlot: 1, responseSlot: 1, matched: "false" },
            });
            expect((await stateValuesOf(core, m3)).matchedResponses).eqls([
                [],
                [],
                [],
            ]);
        },
    );

    it("warnings say where: a bad reference, too many matches, every premise hidden", async () => {
        let { core } = await createTestCore({
            doenetML: `<matching><label>x</label>
<premise>z</premise>
<premise matches="$p2">a</premise><premise name="p2">b</premise><response>c</response></matching>`,
        });
        let warning = getDiagnosticsByType(core).warnings.find(
            (w: any) => w.code === "doenet-w0229",
        );
        expect(warning?.position?.start?.line).eq(3);

        ({ core } = await createTestCore({
            doenetML: `<matching><label>x</label>

<premise matches="$r1 $r2">a</premise><response name="r1">1</response><response name="r2">2</response></matching>`,
        }));
        warning = getDiagnosticsByType(core).warnings.find(
            (w: any) => w.code === "doenet-w0230",
        );
        expect(warning?.position?.start?.line).eq(3);

        ({ core } = await createTestCore({
            doenetML: `<matching><label>x</label><premise hide>a</premise><response>1</response></matching>`,
        }));
        expect(
            getDiagnosticsByType(core).warnings.map((w: any) => w.code),
        ).toContain("doenet-w0241");
        expect(
            getDiagnosticsByType(core).warnings.find(
                (w: any) => w.code === "doenet-w0241",
            )?.message,
        ).eq(
            "Every `<premise>` in the `<matching>` is hidden, so the reader has nothing to match and can earn no credit.",
        );
    });

    it(
        "orders are variant-seeded permutations, stable per variant",
        { tags: ["internal"] },
        async () => {
            const seen = new Set<string>();
            for (const requestedVariantIndex of [1, 2, 3, 4, 5]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: dates(),
                    requestedVariantIndex,
                });
                const sv = await stateValuesOf(
                    core,
                    await resolvePathToNodeIdx("m"),
                );
                expect([...sv.premiseOrder].sort()).eqls([1, 2, 3]);
                expect([...sv.responseOrder].sort()).eqls([1, 2, 3]);
                expect(sv.generatedVariantInfo.indices).eqls([
                    ...sv.premiseOrder,
                    ...sv.responseOrder,
                ]);
                seen.add([...sv.premiseOrder, ...sv.responseOrder].join(","));
            }
            // 3! * 3! = 36 unique variants, so five requests are five orders
            expect(seen.size).eq(5);
        },
    );

    it("a variant far into millions of unique variants gives the same orders", async () => {
        // Seven premises (one holding a `<select>` of two) and six
        // responses: 7! × 6! × 2 = 7,257,600 unique variants, under the ten
        // million at which variants stop being unique. The orders were
        // recorded when each unique variant was found by enumerating every
        // combination before it; working it out directly must give the
        // same ones.
        let matches = "";
        for (let i = 1; i <= 6; i++) {
            matches += `<match><premise>p${i}</premise><response>r${i}</response></match>`;
        }
        const doenetML = `
    <matching name="m">
        <label>Match each</label>
        ${matches}
        <premise><select>1 2</select></premise>
    </matching>
    `;
        const expected = [
            {
                ind: 1,
                premiseOrder: [2, 3, 7, 5, 6, 1, 4],
                responseOrder: [5, 6, 4, 2, 1, 3],
            },
            {
                ind: 2,
                premiseOrder: [5, 2, 6, 7, 1, 3, 4],
                responseOrder: [3, 2, 4, 1, 6, 5],
            },
            {
                ind: 3,
                premiseOrder: [2, 6, 7, 4, 1, 3, 5],
                responseOrder: [3, 1, 6, 4, 5, 2],
            },
            {
                ind: 4,
                premiseOrder: [3, 4, 6, 2, 5, 7, 1],
                responseOrder: [1, 5, 2, 4, 3, 6],
            },
            {
                ind: 1000,
                premiseOrder: [5, 7, 4, 6, 2, 1, 3],
                responseOrder: [4, 5, 6, 2, 1, 3],
            },
        ];
        for (const { ind, premiseOrder, responseOrder } of expected) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                requestedVariantIndex: ind,
            });
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("m"),
            );
            expect(sv.premiseOrder).eqls(premiseOrder);
            expect(sv.responseOrder).eqls(responseOrder);
        }
    });

    it("shuffleOrder false keeps document order", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: dates(`shuffleOrder="false"`),
            requestedVariantIndex: 2,
        });
        const sv = await stateValuesOf(core, await resolvePathToNodeIdx("m"));
        expect(sv.premiseOrder).eqls([1, 2, 3]);
        expect(sv.responseOrder).eqls([1, 2, 3]);
    });

    it(
        "setMatch does not take authored indices",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: dates(),
            });
            const mIdx = await resolvePathToNodeIdx("m");
            // premise k to response k for every k would be the answer
            for (const k of [1, 2]) {
                await core.requestAction({
                    componentIdx: mIdx,
                    actionName: "setMatch",
                    args: { premise: k, response: k, matched: true },
                });
            }
            const sv = await stateValuesOf(core, mIdx);
            expect(sv.matchedResponses).eqls([[], [], []]);
        },
    );

    it(
        "in the markup, items made by a named <repeat> get random ids",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
            <matching name="m">
                <label>x</label>
                <repeat name="r" for="1 2 3" valueName="v">
                    <match><premise>p$v</premise><response>r$v</response></match>
                </repeat>
            </matching>`,
            });
            const rendererState = (core as any).core.rendererInstructionBuilder
                .rendererState;
            const items = rendererState[
                await resolvePathToNodeIdx("m")
            ].childrenInstructions.filter(
                (child: any) =>
                    child?.componentType === "premise" ||
                    child?.componentType === "response",
            );
            expect(items.length).eq(6);
            for (const item of items) {
                expect(item.id).toMatch(/^_oid_[0-9a-f]{12}$/);
            }
        },
    );

    it("hidden items take no part", { tags: ["internal"] }, async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
            <matching name="m" shuffleOrder="false">
                <label>x</label>
                <match><premise>a</premise><response>1</response></match>
                <match><premise hide>b</premise><response>2</response></match>
            </matching>`,
        });
        const mIdx = await resolvePathToNodeIdx("m");
        await setMatch({ componentIdx: mIdx, premise: 2, response: 2, core });
        await setMatch({ componentIdx: mIdx, premise: 1, response: 1, core });
        const sv = await stateValuesOf(core, mIdx);
        expect(sv.activePremiseIndices).eqls([1]);
        expect(sv.matchedResponses).eqls([[1], []]);
        expect(sv.creditAchievedIfSubmit).eq(1);
    });

    it(
        "a premise whose only correct response is hidden is a distractor; so is one in a match with no response",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
            <matching name="m" shuffleOrder="false">
                <label>x</label>
                <match><premise>a</premise><response>1</response></match>
                <match><premise>b</premise><response hide>2</response></match>
                <match><premise>c</premise></match>
                <response>3</response>
            </matching>`,
            });
            const mIdx = await resolvePathToNodeIdx("m");
            let sv = await stateValuesOf(core, mIdx);
            expect(sv.activeResponseIndices).eqls([1, 3]);
            expect(sv.correctMatches).eqls([[1], [], []]);

            // b and c are right left unmatched
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 1,
                core,
            });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.creditAchievedIfSubmit).eq(1);

            // matching either one costs its share
            await setMatch({
                componentIdx: mIdx,
                premise: 3,
                response: 3,
                core,
            });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.creditAchievedIfSubmit).closeTo(2 / 3, 1e-12);
            expect(
                getDiagnosticsByType(core).warnings.map((w: any) => w.code),
            ).eqls([]);
        },
    );

    it(
        "the renderer variables and markup name items by display slot only",
        { tags: ["internal"] },
        async () => {
            // Unnamed items with markup, written pair by pair as a `<match>`
            // does, so authored order is the key.
            const doenetML = `
    <matching name="m">
        <label>Match</label>
        <match><premise><p>one <m>x</m></p></premise><response><p>uno</p></response></match>
        <match><premise><p>two</p></premise><response><p>dos</p></response></match>
        <match><premise><p>three</p></premise><response><p>tres</p></response></match>
        <match><premise><p>four</p></premise><response><p>cuatro</p></response></match>
        <premise hide><p>hidden</p></premise>
    </matching>
    `;
            let sawShuffle = false;
            for (const requestedVariantIndex of [1, 2, 3, 4, 5]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                    requestedVariantIndex,
                });
                const mIdx = await resolvePathToNodeIdx("m");
                const rendererState = (core as any).core
                    .rendererInstructionBuilder.rendererState;
                const { stateValues, childrenInstructions } =
                    rendererState[mIdx];

                // No authored-order variable reaches the renderer.
                for (const leaky of [
                    "premiseOrder",
                    "responseOrder",
                    "premiseChildIndices",
                    "responseChildIndices",
                    "activePremiseIndices",
                    "activeResponseIndices",
                    "premiseTexts",
                    "responseTexts",
                    "matchedResponses",
                    "correctMatches",
                    "matchState",
                    "currentResponses",
                ]) {
                    expect(stateValues[leaky], leaky).eq(undefined);
                }

                const sv = await stateValuesOf(core, mIdx);
                if (
                    sv.premiseOrder.join(",") !== "1,2,3,4,5" ||
                    sv.responseOrder.join(",") !== "1,2,3,4"
                ) {
                    sawShuffle = true;
                }

                // Slots are display positions: the active ones, in order.
                const hiddenSlot = sv.premiseOrder.indexOf(5) + 1;
                expect(stateValues.activePremiseSlots).eqls(
                    [1, 2, 3, 4, 5].filter((s) => s !== hiddenSlot),
                );
                expect(stateValues.activeResponseSlots).eqls([1, 2, 3, 4]);
                // what each slot shows is the item at that display position
                for (let slot = 1; slot <= 5; slot++) {
                    expect(stateValues.premiseSlotTexts[slot - 1]).eq(
                        sv.premiseTexts[sv.premiseOrder[slot - 1] - 1],
                    );
                    expect(stateValues.premiseSlotChildIndices[slot - 1]).eq(
                        sv.premiseChildIndices[sv.premiseOrder[slot - 1] - 1],
                    );
                }
                for (let slot = 1; slot <= 4; slot++) {
                    expect(stateValues.responseSlotTexts[slot - 1]).eq(
                        sv.responseTexts[sv.responseOrder[slot - 1] - 1],
                    );
                }

                // No DOM id of an item, or of anything in one, counts up in the
                // order written: unnamed ones are random.
                const ids: string[] = [];
                function collectIds(instructions: any) {
                    for (const child of instructions ?? []) {
                        if (child && typeof child === "object") {
                            ids.push(child.id);
                            collectIds(
                                rendererState[child.componentIdx]
                                    ?.childrenInstructions,
                            );
                        }
                    }
                }
                const items = childrenInstructions.filter(
                    (child: any) =>
                        child?.componentType === "premise" ||
                        child?.componentType === "response",
                );
                expect(items.length).eq(8);
                collectIds(items);
                expect(ids.length).toBeGreaterThan(16);
                for (const id of ids) {
                    expect(id).toMatch(/^_oid_[0-9a-f]{12}$/);
                }
                expect(new Set(ids).size).eq(ids.length);

                // Matching by slot matches the items shown in those slots, and
                // the renderer hears back in slots; the state is authored.
                const premiseSlot = stateValues.activePremiseSlots[0];
                await core.requestAction({
                    componentIdx: mIdx,
                    actionName: "setMatch",
                    args: { premiseSlot, responseSlot: 3, matched: true },
                });
                const after = await stateValuesOf(core, mIdx);
                const premise = sv.premiseOrder[premiseSlot - 1];
                const response = sv.responseOrder[2];
                expect(after.matchedResponses[premise - 1]).eqls([response]);
                expect(
                    rendererState[mIdx].stateValues.matchedResponseSlots[
                        premiseSlot - 1
                    ],
                ).eqls([3]);

                // Slots out of range, or not whole numbers, are ignored.
                for (const [p, r] of [
                    [0, 1],
                    [premiseSlot, 5],
                    [1.5, 1],
                    ["1", 1],
                ]) {
                    await core.requestAction({
                        componentIdx: mIdx,
                        actionName: "setMatch",
                        args: {
                            premiseSlot: p,
                            responseSlot: r,
                            matched: true,
                        },
                    });
                }
                expect((await stateValuesOf(core, mIdx)).matchedResponses).eqls(
                    after.matchedResponses,
                );
            }
            expect(sawShuffle).eq(true);
        },
    );
});

describe("Matching item feedback @group1", async () => {
    async function feedback(core: any, componentIdx: number) {
        const rendererState = (core as any).core.rendererInstructionBuilder
            .rendererState;
        const rendered = rendererState[componentIdx].stateValues;
        const sv = await stateValuesOf(core, componentIdx);
        expect(rendered.itemFeedback).eqls(sv.itemFeedback);
        expect(rendered.numItemFeedback).eq(sv.itemFeedback.length);
        return sv.itemFeedback;
    }

    it(
        "marks matched premises that are not right; never an unmatched one",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: dates(`showItemFeedback shuffleOrder="false"`),
            });
            const mIdx = await resolvePathToNodeIdx("m");
            let sv = await stateValuesOf(core, mIdx);
            expect(sv.showItemFeedback).eq(true);
            expect(await feedback(core, mIdx)).eqls([]);

            // Louisiana Purchase wrong, Gettysburg right, the distractor matched
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 2,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 2,
                response: 2,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 3,
                response: 3,
                core,
            });
            expect(await feedback(core, mIdx)).eqls([]);
            await submitAnswer({ componentIdx: mIdx, core });
            expect(await feedback(core, mIdx)).eqls([1, 3]);

            // any change clears the marks
            await setMatch({
                componentIdx: mIdx,
                premise: 3,
                response: 3,
                matched: false,
                core,
            });
            expect(await feedback(core, mIdx)).eqls([]);

            // unmatched premises are not marked, even the one that is wrong
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 2,
                matched: false,
                core,
            });
            await submitAnswer({ componentIdx: mIdx, core });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.creditAchieved).closeTo(2 / 3, 1e-12);
            expect(await feedback(core, mIdx)).eqls([]);
        },
    );

    it(
        "many-to-many: a premise with only some of its matches is marked",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
            <matching name="m" allowMultipleMatches shuffleOrder="false" showItemFeedback>
                <label>Cards</label>
                <premise matches="$jack $heart">Jack of Hearts</premise>
                <premise matches="$queen">Queen</premise>
                <response name="jack">Jack</response>
                <response name="queen">Queen</response>
                <response name="heart">Heart</response>
            </matching>`,
            });
            const mIdx = await resolvePathToNodeIdx("m");
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 3,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 2,
                response: 2,
                core,
            });
            await submitAnswer({ componentIdx: mIdx, core });
            expect(await feedback(core, mIdx)).eqls([1]);
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 1,
                core,
            });
            await submitAnswer({ componentIdx: mIdx, core });
            expect(await feedback(core, mIdx)).eqls([]);
        },
    );

    it(
        "marks by response index: responses with the same text, or with no text, are told apart",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
            <matching name="m" shuffleOrder="false" showItemFeedback>
                <label>Match</label>
                <premise matches="$five">two plus three</premise>
                <premise matches="$mfive">four plus one</premise>
                <premise matches="$cat">meows</premise>
                <premise matches="$dog">barks</premise>
                <response name="five">5</response>
                <response name="mfive"><m>5</m></response>
                <response name="cat"><image source="cat.png" description="a cat" /></response>
                <response name="dog"><image source="dog.png" description="a dog" /></response>
            </matching>`,
            });
            const mIdx = await resolvePathToNodeIdx("m");
            let sv = await stateValuesOf(core, mIdx);
            expect(sv.responseTexts).eqls(["5", "5", "", ""]);

            // the two "5"s swapped and the two pictures swapped: all wrong
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 2,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 2,
                response: 1,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 3,
                response: 4,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 4,
                response: 3,
                core,
            });
            await submitAnswer({ componentIdx: mIdx, core });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.creditAchieved).eq(0);
            expect(await feedback(core, mIdx)).eqls([1, 2, 3, 4]);

            // all right: no marks
            await setMatch({
                componentIdx: mIdx,
                premise: 1,
                response: 1,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 2,
                response: 2,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 3,
                response: 3,
                core,
            });
            await setMatch({
                componentIdx: mIdx,
                premise: 4,
                response: 4,
                core,
            });
            await submitAnswer({ componentIdx: mIdx, core });
            sv = await stateValuesOf(core, mIdx);
            expect(sv.creditAchieved).eq(1);
            expect(await feedback(core, mIdx)).eqls([]);
        },
    );

    it(
        "marks are display slots; none without showItemFeedback, showCorrectness, or with handGraded",
        { tags: ["internal"] },
        async () => {
            for (const requestedVariantIndex of [2, 3]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: dates(`showItemFeedback`),
                    requestedVariantIndex,
                });
                const mIdx = await resolvePathToNodeIdx("m");
                await setMatch({
                    componentIdx: mIdx,
                    premise: 1,
                    response: 2,
                    core,
                });
                await submitAnswer({ componentIdx: mIdx, core });
                const { premiseOrder } = await stateValuesOf(core, mIdx);
                expect(await feedback(core, mIdx)).eqls([
                    premiseOrder.indexOf(1) + 1,
                ]);
            }

            for (const attributes of [
                ``,
                `showItemFeedback showCorrectness="false"`,
                `showItemFeedback handGraded`,
            ]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: dates(attributes),
                });
                const mIdx = await resolvePathToNodeIdx("m");
                await setMatch({
                    componentIdx: mIdx,
                    premise: 1,
                    response: 2,
                    core,
                });
                await submitAnswer({ componentIdx: mIdx, core });
                expect(await feedback(core, mIdx), attributes).eqls([]);
            }
        },
    );
});
