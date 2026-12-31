import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { submitAnswer, updateTextInputValue } from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { componentOrListEntry } from "../utils/list-entries";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

const PRETZEL_CHILD_STRIDE = 3;
const ANSWER_CHILD_OFFSET = 0;
const INPUT_CHILD_OFFSET = 1;

function expectSingleChildString({
    children,
    expected,
}: {
    children: any;
    expected: string;
}) {
    return expect(children).eqls([expected]);
}

async function expectNamedChildText({
    stateVariables,
    resolvePathToNodeIdx,
    name,
    expected,
}: {
    stateVariables: Record<number, any>;
    resolvePathToNodeIdx: (name: string) => Promise<number>;
    name: string;
    expected: string;
}) {
    expect(
        stateVariables[
            stateVariables[await resolvePathToNodeIdx(name)].activeChildren[0]
                .componentIdx
        ].stateValues.text,
    ).eq(expected);
}

async function expectNamedChildrenTextMap({
    stateVariables,
    resolvePathToNodeIdx,
    textByName,
}: {
    stateVariables: Record<number, any>;
    resolvePathToNodeIdx: (name: string) => Promise<number>;
    textByName: Record<string, string>;
}) {
    for (const [name, text] of Object.entries(textByName)) {
        await expectNamedChildText({
            stateVariables,
            resolvePathToNodeIdx,
            name,
            expected: text,
        });
    }
}

async function expectNamedSingleStringChildren({
    stateVariables,
    resolvePathToNodeIdx,
    textByName,
}: {
    stateVariables: Record<number, any>;
    resolvePathToNodeIdx: (name: string) => Promise<number>;
    textByName: Record<string, string>;
}) {
    for (const [name, text] of Object.entries(textByName)) {
        expectSingleChildString({
            children:
                stateVariables[await resolvePathToNodeIdx(name)].activeChildren,
            expected: text,
        });
    }
}

// The text a component shows: its `text`, or, for a component without one
// (such as a statement or a span), the text of its children
function shownText({
    stateVariables,
    componentIdx,
}: {
    stateVariables: Record<number, any>;
    componentIdx: number;
}): string {
    const component = stateVariables[componentIdx];
    return (
        component.stateValues.text ??
        component.activeChildren
            .map((child: any) =>
                typeof child === "string"
                    ? child
                    : shownText({
                          stateVariables,
                          componentIdx: child.componentIdx,
                      }),
            )
            .join("")
    );
}

function getPretzelChild({
    pretzel,
    problemOrder,
    problemNumber,
    childOffset,
}: {
    pretzel: any;
    problemOrder: number[];
    problemNumber: number;
    childOffset: number;
}) {
    const indexInOrder = problemOrder.indexOf(problemNumber);
    return pretzel.activeChildren[
        indexInOrder * PRETZEL_CHILD_STRIDE + childOffset
    ];
}

describe("Pretzel tag tests @group1", async () => {
    it("basic pretzel", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <pretzel name="p">
        <problem>
            <statement name="s1"><p>What is 1+1?</p></statement>
            <answer name="a1">2</answer>
        </problem>
        <problem>
            <statement name="s2"><p>What is 1+2?</p></statement>
            <answer name="a2">3</answer>
        </problem>
        <problem>
            <statement name="s3"><p>What is 1+3?</p></statement>
            <answer name="a3">4</answer>
        </problem>
        <problem>
            <statement name="s4"><p>What is 1+4?</p></statement>
            <answer name="a4">5</answer>
        </problem>
    </pretzel>
    `,
        });

        const textMapping = {
            s1: "What is 1+1?",
            s2: "What is 1+2?",
            s3: "What is 1+3?",
            s4: "What is 1+4?",
        };

        let stateVariables = await core.returnAllStateVariables(false, true);

        await expectNamedChildrenTextMap({
            stateVariables,
            resolvePathToNodeIdx,
            textByName: textMapping,
        });

        await expectNamedSingleStringChildren({
            stateVariables,
            resolvePathToNodeIdx,
            textByName: {
                a1: "2",
                a2: "3",
                a3: "4",
                a4: "5",
            },
        });

        const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
        const problemOrder = pretzel.stateValues.problemOrder;

        // make sure pretzel is still correct even if add an offset to the numbers
        for (const offset of [0, 1, 11]) {
            for (let i = 1; i <= 4; i++) {
                const input = getPretzelChild({
                    pretzel,
                    problemOrder,
                    problemNumber: i,
                    childOffset: INPUT_CHILD_OFFSET,
                });

                await updateTextInputValue({
                    text: `${offset + i}`,
                    componentIdx: input.componentIdx,
                    core,
                });

                await submitAnswer({
                    componentIdx: pretzel.componentIdx,
                    core,
                });

                stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                // when i==4, then all answer correspond, so it should be correct
                expect(
                    stateVariables[pretzel.componentIdx].stateValues
                        .creditAchieved,
                ).eq(i === 4 ? 1 : 0);
            }
        }
    });

    it(
        "pretzel with missing statements and answers",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pretzel name="p">
        <problem>
        </problem>
        <problem>
            <answer name="a2">3</answer>
        </problem>
        <problem>
            <statement name="s3"><p>What is 1+3?</p></statement>
        </problem>
        <problem>
            <statement name="s4"><p>What is 1+4?</p></statement>
            <answer name="a4">5</answer>
        </problem>
    </pretzel>
    `,
            });

            let diagnosticsByType = getDiagnosticsByType(core);

            expect(diagnosticsByType.errors.length).eq(0);
            expect(diagnosticsByType.warnings.length).eq(1);

            expect(diagnosticsByType.warnings[0].message).contain(
                "Invalid pretzel: each `<problem>` must contain one `<statement>` and one `<answer>`.",
            );
            expect(diagnosticsByType.warnings[0].position.start.line).eq(2);
            expect(diagnosticsByType.warnings[0].position.start.column).eq(5);
            expect(diagnosticsByType.warnings[0].position.end.line).eq(15);
            expect(diagnosticsByType.warnings[0].position.end.column).eq(15);

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            await expectNamedChildrenTextMap({
                stateVariables,
                resolvePathToNodeIdx,
                textByName: {
                    s3: "What is 1+3?",
                    s4: "What is 1+4?",
                },
            });

            await expectNamedSingleStringChildren({
                stateVariables,
                resolvePathToNodeIdx,
                textByName: {
                    a2: "3",
                    a4: "5",
                },
            });

            const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
            const problemOrder = pretzel.stateValues.problemOrder;

            // make sure pretzel is still correct even if add an offset to the numbers
            for (const offset of [0, 1, 11]) {
                for (let i = 1; i <= 4; i++) {
                    const input = getPretzelChild({
                        pretzel,
                        problemOrder,
                        problemNumber: i,
                        childOffset: INPUT_CHILD_OFFSET,
                    });

                    await updateTextInputValue({
                        text: `${offset + i}`,
                        componentIdx: input.componentIdx,
                        core,
                    });

                    await submitAnswer({
                        componentIdx: pretzel.componentIdx,
                        core,
                    });

                    stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );

                    // when i==4, then all answer correspond, so it should be correct
                    expect(
                        stateVariables[pretzel.componentIdx].stateValues
                            .creditAchieved,
                    ).eq(i === 4 ? 1 : 0);
                }
            }
        },
    );

    it("pretzel with distractors", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <pretzel name="p">
        <problem>
            <statement name="s1"><p>What is 1+1?</p></statement>
            <answer name="a1">2</answer>
        </problem>
        <problem isDistractor>
            <statement name="ds1"><p>What is 2-10?</p></statement>
            <answer name="da1">6</answer>
        </problem>
        <problem>
            <statement name="s2"><p>What is 1+2?</p></statement>
            <answer name="a2">3</answer>
        </problem>
        <problem isDistractor>
            <statement name="ds2"><p>What is 2-11?</p></statement>
            <answer name="da2">7</answer>
        </problem>
        <problem>
            <statement name="s3"><p>What is 1+3?</p></statement>
            <answer name="a3">4</answer>
        </problem>
        <problem>
            <statement name="s4"><p>What is 1+4?</p></statement>
            <answer name="a4">5</answer>
        </problem>
        <problem isDistractor>
            <statement name="ds3"><p>What is 2-12?</p></statement>
            <answer name="da3">8</answer>
        </problem>
        <problem isDistractor>
            <statement name="ds4"><p>What is 2-13?</p></statement>
            <answer name="da4">9</answer>
        </problem>
    </pretzel>
    `,
        });
        const textMapping = {
            s1: "What is 1+1?",
            s2: "What is 1+2?",
            s3: "What is 1+3?",
            s4: "What is 1+4?",
            ds1: "What is 2-10?",
            ds2: "What is 2-11?",
            ds3: "What is 2-12?",
            ds4: "What is 2-13?",
        };

        let stateVariables = await core.returnAllStateVariables(false, true);

        await expectNamedChildrenTextMap({
            stateVariables,
            resolvePathToNodeIdx,
            textByName: textMapping,
        });

        await expectNamedSingleStringChildren({
            stateVariables,
            resolvePathToNodeIdx,
            textByName: {
                a1: "2",
                a2: "3",
                a3: "4",
                a4: "5",
                da1: "6",
                da2: "7",
                da3: "8",
                da4: "9",
            },
        });

        const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
        const problemOrder = pretzel.stateValues.problemOrder;
        const distractors = pretzel.stateValues.distractors;
        const numProblems = problemOrder.length;

        // make sure pretzel is still correct even if add an offset to the numbers
        for (const offset of [0, 1, 11]) {
            let numDistractorsEncountered = 0;

            // clear out distractors to make sure, on repeats, don't get problem right
            // until all responses are entered

            for (let i = 1; i <= numProblems; i++) {
                const isDistractor = distractors.includes(i - 1);
                if (isDistractor) {
                    const input = getPretzelChild({
                        pretzel,
                        problemOrder,
                        problemNumber: i,
                        childOffset: INPUT_CHILD_OFFSET,
                    });

                    await updateTextInputValue({
                        text: ``,
                        componentIdx: input.componentIdx,
                        core,
                    });
                }
            }

            for (let i = 1; i <= numProblems; i++) {
                const input = getPretzelChild({
                    pretzel,
                    problemOrder,
                    problemNumber: i,
                    childOffset: INPUT_CHILD_OFFSET,
                });

                const isDistractor = distractors.includes(i - 1);
                let response;
                if (isDistractor) {
                    response = `X`;
                    numDistractorsEncountered++;
                } else {
                    response = `${offset + i - numDistractorsEncountered}`;
                }

                await updateTextInputValue({
                    text: response,
                    componentIdx: input.componentIdx,
                    core,
                });

                await submitAnswer({
                    componentIdx: pretzel.componentIdx,
                    core,
                });

                stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                // when all responses correspond, it should be correct
                expect(
                    stateVariables[pretzel.componentIdx].stateValues
                        .creditAchieved,
                ).eq(i === numProblems ? 1 : 0);
            }
        }
    });

    it(
        "pretzel with all distractors requires all X",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pretzel name="p">
        <problem isDistractor>
            <statement><p>Distractor 1</p></statement>
            <answer>one</answer>
        </problem>
        <problem isDistractor>
            <statement><p>Distractor 2</p></statement>
            <answer>two</answer>
        </problem>
        <problem isDistractor>
            <statement><p>Distractor 3</p></statement>
            <answer>three</answer>
        </problem>
    </pretzel>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
            const problemOrder = pretzel.stateValues.problemOrder;
            const distractors = pretzel.stateValues.distractors;
            const numProblems = problemOrder.length;

            expect(distractors.length).eq(numProblems);

            async function enterResponsesAndSubmit(
                responsesByProblemNum: string[],
            ) {
                for (let i = 1; i <= numProblems; i++) {
                    const input = getPretzelChild({
                        pretzel,
                        problemOrder,
                        problemNumber: i,
                        childOffset: INPUT_CHILD_OFFSET,
                    });

                    await updateTextInputValue({
                        text: responsesByProblemNum[i - 1],
                        componentIdx: input.componentIdx,
                        core,
                    });
                }

                await submitAnswer({
                    componentIdx: pretzel.componentIdx,
                    core,
                });

                stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[pretzel.componentIdx].stateValues
                    .creditAchieved;
            }

            expect(await enterResponsesAndSubmit(["X", "X", "X"])).eq(1);
            expect(await enterResponsesAndSubmit(["X", "9", "X"])).eq(0);
        },
    );

    it(
        "pretzel filters label and shortDescription from displayed answers",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pretzel name="p">
        <problem>
            <statement><p>S1</p></statement>
            <answer>
                <label>Ignore label 1</label>
                <text>Keep 1a</text>
                <text>Keep 1b</text>
            </answer>
        </problem>
        <problem>
            <statement><p>S2</p></statement>
            <answer>
                <shortDescription>Ignore short description 2</shortDescription>
                <text>Keep 2</text>
            </answer>
        </problem>
        <problem>
            <statement><p>S3</p></statement>
            <answer>
                <label>Ignore label 3</label>
                <shortDescription>Ignore short description 3</shortDescription>
                <text>Keep 3a</text>
                <text>Keep 3b</text>
            </answer>
        </problem>
    </pretzel>
    `,
            });

            const expectedAnswerTextsByIndex = [
                ["Keep 1a", "Keep 1b"],
                ["Keep 2"],
                ["Keep 3a", "Keep 3b"],
            ];
            const ignoredTextsByIndex = [
                ["Ignore label 1"],
                ["Ignore short description 2"],
                ["Ignore label 3", "Ignore short description 3"],
            ];

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
            const problemOrder = pretzel.stateValues.problemOrder;
            const numProblems = problemOrder.length;

            for (let i = 0; i < numProblems; i++) {
                const problemIdx = problemOrder[i] - 1;
                const answerIdx = (problemIdx - 1 + numProblems) % numProblems;

                const displayedAnswer =
                    stateVariables[
                        getPretzelChild({
                            pretzel,
                            problemOrder,
                            problemNumber: problemOrder[i],
                            childOffset: ANSWER_CHILD_OFFSET,
                        }).componentIdx
                    ];
                const displayedAnswerChildComponents =
                    displayedAnswer.activeChildren
                        .map(
                            (child) =>
                                stateVariables[child.componentIdx] ?? child,
                        )
                        .filter(
                            (child) =>
                                child && child.componentType !== "_error",
                        );

                expect(
                    displayedAnswerChildComponents.map(
                        (child) => child.componentType,
                    ),
                ).not.toContain("label");
                expect(
                    displayedAnswerChildComponents.map(
                        (child) => child.componentType,
                    ),
                ).not.toContain("shortDescription");

                const displayedAnswerText = displayedAnswerChildComponents
                    .map(
                        (child) =>
                            child.stateValues?.text ?? child.stateValues?.value,
                    )
                    .filter((text) => typeof text === "string")
                    .join(" ");
                for (const expectedText of expectedAnswerTextsByIndex[
                    answerIdx
                ]) {
                    expect(displayedAnswerText).contain(expectedText);
                }
                for (const ignoredText of ignoredTextsByIndex[answerIdx]) {
                    expect(displayedAnswerText).not.contain(ignoredText);
                }
            }
        },
    );

    it(
        "pretzel circuit mode keeps first problem fixed",
        { tags: ["internal"] },
        async () => {
            for (let variantIndex = 1; variantIndex <= 6; variantIndex++) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
    <pretzel name="p" mode="circuit">
        <problem><statement><p>P1</p></statement><answer>A1</answer></problem>
        <problem><statement><p>P2</p></statement><answer>A2</answer></problem>
        <problem><statement><p>P3</p></statement><answer>A3</answer></problem>
        <problem><statement><p>P4</p></statement><answer>A4</answer></problem>
    </pretzel>
    `,
                    requestedVariantIndex: variantIndex,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const pretzel = stateVariables[await resolvePathToNodeIdx("p")];

                expect(pretzel.stateValues.mode).eq("circuit");
                expect(pretzel.stateValues.problemOrder[0]).eq(1);
            }
        },
    );

    it(
        "pretzel circuit mode uses fixed offset 1 and X distractors",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pretzel name="p" mode="circuit">
        <problem>
            <statement><p>P1</p></statement>
            <answer>A1</answer>
        </problem>
        <problem>
            <statement><p>P2</p></statement>
            <answer>A2</answer>
        </problem>
        <problem isDistractor>
            <statement><p>P3 distractor</p></statement>
            <answer>AD</answer>
        </problem>
        <problem>
            <statement><p>P4</p></statement>
            <answer>A4</answer>
        </problem>
    </pretzel>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
            const problemOrder = pretzel.stateValues.problemOrder;
            const distractors = pretzel.stateValues.distractors;

            const distractorSet = new Set(distractors);
            const effectiveProblemNumbers = new Map<number, number>();
            let effectiveProblemNum = 0;
            for (
                let problemNum = 0;
                problemNum < problemOrder.length;
                problemNum++
            ) {
                if (!distractorSet.has(problemNum)) {
                    effectiveProblemNumbers.set(
                        problemNum,
                        effectiveProblemNum,
                    );
                    effectiveProblemNum++;
                }
            }

            for (let i = 1; i <= problemOrder.length; i++) {
                const input = getPretzelChild({
                    pretzel,
                    problemOrder,
                    problemNumber: i,
                    childOffset: INPUT_CHILD_OFFSET,
                });
                const problemNum = i - 1;

                const response = distractorSet.has(problemNum)
                    ? "X"
                    : `${effectiveProblemNumbers.get(problemNum)! + 1}`;

                await updateTextInputValue({
                    text: response,
                    componentIdx: input.componentIdx,
                    core,
                });
            }

            await submitAnswer({
                componentIdx: pretzel.componentIdx,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[pretzel.componentIdx].stateValues.creditAchieved,
            ).eq(1);

            const secondProblemInput = getPretzelChild({
                pretzel,
                problemOrder,
                problemNumber: 2,
                childOffset: INPUT_CHILD_OFFSET,
            });
            await updateTextInputValue({
                text: "3",
                componentIdx: secondProblemInput.componentIdx,
                core,
            });
            await submitAnswer({
                componentIdx: pretzel.componentIdx,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[pretzel.componentIdx].stateValues.creditAchieved,
            ).eq(0);
        },
    );

    it("the host's maxNumAttempts flag caps a pretzel", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <pretzel name="p">
        <problem><statement><p>P1</p></statement><answer>A1</answer></problem>
        <problem><statement><p>P2</p></statement><answer>A2</answer></problem>
    </pretzel>
    `,
            flags: { maxNumAttempts: 1 },
        });
        const pretzelIdx = await resolvePathToNodeIdx("p");
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[pretzelIdx].stateValues.maxNumAttempts).eq(1);
        expect(stateVariables[pretzelIdx].stateValues.numAttemptsLeft).eq(1);

        await submitAnswer({ componentIdx: pretzelIdx, core });
        await submitAnswer({ componentIdx: pretzelIdx, core });

        // The second submission is refused.
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[pretzelIdx].stateValues.numSubmissions).eq(1);
        expect(stateVariables[pretzelIdx].stateValues.numAttemptsLeft).eq(0);
        expect(stateVariables[pretzelIdx].stateValues.disabled).eq(true);
    });

    it(
        "pretzel circuit mode pre-fills and disables first input",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pretzel name="p" mode="circuit">
        <problem><statement><p>P1</p></statement><answer>A1</answer></problem>
        <problem><statement><p>P2</p></statement><answer>A2</answer></problem>
        <problem><statement><p>P3</p></statement><answer>A3</answer></problem>
    </pretzel>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
            const firstInput =
                stateVariables[pretzel.activeChildren[1].componentIdx];

            expect(firstInput.componentType).eq("textInput");
            expect(firstInput.stateValues.value).eq("1");
            expect(firstInput.stateValues.disabled).eq(true);
        },
    );

    it(
        "pretzel circuit mode errors when first problem is distractor",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pretzel name="p" mode="circuit">
        <problem isDistractor>
            <statement><p>Bad first distractor</p></statement>
            <answer>AD1</answer>
        </problem>
        <problem>
            <statement><p>P2</p></statement>
            <answer>A2</answer>
        </problem>
    </pretzel>
    `,
            });

            const diagnosticsByType = getDiagnosticsByType(core);

            expect(diagnosticsByType.errors.length).eq(1);
            expect(diagnosticsByType.errors[0].message).contain(
                'Invalid pretzel: in mode="circuit", the first `<problem>` cannot be a distractor.',
            );

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
            expect(pretzel.stateValues.numProblems).eq(2);
            expect(pretzel.activeChildren.length).eq(6);
        },
    );

    for (const kind of ["copy", "extend"]) {
        it(
            `pretzel ignores a <problem ${kind}> child, with a warning`,
            { tags: ["internal"] },
            async () => {
                // A `<problem copy>` or `<problem extend>` is a composite with no
                // statement or answer for the pretzel to arrange, so it is
                // neither arranged nor counted for unique variants.
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
    <setup>
        <problem name="q3"><statement><p>P3</p></statement><answer>A3</answer></problem>
        <problem name="q4"><statement><p>P4</p></statement><answer>A4</answer></problem>
    </setup>
    <pretzel name="p">
        <problem><statement><p>P1</p></statement><answer>A1</answer></problem>
        <problem><statement><p>P2</p></statement><answer>A2</answer></problem>
        <problem ${kind}="$q3" />
        <problem ${kind}="$q4" />
    </pretzel>
    `,
                });

                const diagnosticsByType = getDiagnosticsByType(core);
                expect(diagnosticsByType.errors.length).eq(0);
                expect(diagnosticsByType.warnings.length).eq(1);
                expect(diagnosticsByType.warnings[0].message).contain(
                    "A `<problem>` that copies or extends another problem is not supported in a `<pretzel>` and is ignored.",
                );

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
                expect(pretzel.stateValues.numProblems).eq(2);
                expect(pretzel.stateValues.problemOrder.length).eq(2);
                expect(pretzel.activeChildren.length).eq(6);

                // Two arranged problems give 2! = 2 unique orders.
                expect(
                    stateVariables[await resolvePathToNodeIdx("_document1")]
                        .sharedParameters.allPossibleVariants,
                ).eqls(["a", "b"]);
            },
        );
    }

    it(
        "pretzel whose only problems are copies arranges nothing, with one warning",
        { tags: ["internal"] },
        async () => {
            // With no problem written out, the pretzel has no problems to arrange
            // and contributes a single variant. (Counting the three copies would
            // give 2! = 2 circuit orders.)
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <setup>
        <problem name="q1"><statement><p>P1</p></statement><answer>A1</answer></problem>
        <problem name="q2"><statement><p>P2</p></statement><answer>A2</answer></problem>
    </setup>
    <pretzel name="p" mode="circuit">
        <problem copy="$q1" />
        <problem extend="$q2" />
        <problem copy="$q2" />
    </pretzel>
    `,
            });

            const diagnosticsByType = getDiagnosticsByType(core);
            expect(diagnosticsByType.errors.length).eq(0);
            expect(diagnosticsByType.warnings.length).eq(1);
            expect(diagnosticsByType.warnings[0].message).contain(
                "A `<problem>` that copies or extends another problem is not supported in a `<pretzel>` and is ignored.",
            );

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
            expect(pretzel.stateValues.numProblems).eq(0);
            expect(pretzel.stateValues.problemOrder).eqls([]);
            expect(pretzel.activeChildren.length).eq(0);
            expect(
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .sharedParameters.allPossibleVariants,
            ).eqls(["a"]);
        },
    );

    it(
        "pretzel does not count the variants of a <problem extend>'s own children",
        { tags: ["internal"] },
        async () => {
            // The `<selectFromSequence>` inside the ignored `<problem extend>` is
            // never shown, so it does not multiply the variants: 3 values of `n`
            // times 2! orders give 6 variants, not 30.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <setup>
        <problem name="q3"><statement><p>P3</p></statement><answer>A3</answer></problem>
    </setup>
    <pretzel name="p">
        <problem extend="$q3"><statement><p><selectFromSequence from="1" to="5" /></p></statement></problem>
        <problem><statement><p>P1 <selectFromSequence name="n" from="1" to="3" /></p></statement><answer>A1</answer></problem>
        <problem><statement><p>P2</p></statement><answer>A2</answer></problem>
    </pretzel>
    `,
            });

            const diagnosticsByType = getDiagnosticsByType(core);
            expect(diagnosticsByType.warnings.length).eq(1);

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .numProblems,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .sharedParameters.allPossibleVariants.length,
            ).eq(6);
        },
    );

    async function getProblemOrderAndValues({
        doenetML,
        variantIndex,
        names,
    }: {
        doenetML: string;
        variantIndex: number;
        names: string[];
    }) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            requestedVariantIndex: variantIndex,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const values = [];
        for (const name of names) {
            values.push(
                (
                    await componentOrListEntry(
                        core,
                        stateVariables,
                        resolvePathToNodeIdx,
                        `${name}[1]`,
                    )
                ).stateValues.value,
            );
        }
        return {
            problemOrder: stateVariables[await resolvePathToNodeIdx("p")]
                .stateValues.problemOrder as number[],
            values,
            numVariants:
                stateVariables[await resolvePathToNodeIdx("_document1")]
                    .sharedParameters.allPossibleVariants.length,
        };
    }

    async function expectDistinctVariants({
        doenetML,
        names,
        numVariants,
    }: {
        doenetML: string;
        names: string[];
        numVariants: number;
    }) {
        const seen = new Set<string>();
        for (
            let variantIndex = 1;
            variantIndex <= numVariants;
            variantIndex++
        ) {
            const result = await getProblemOrderAndValues({
                doenetML,
                variantIndex,
                names,
            });
            expect(result.numVariants).eq(numVariants);
            seen.add(JSON.stringify([result.problemOrder, result.values]));

            // Requesting the same variant again reproduces it.
            const again = await getProblemOrderAndValues({
                doenetML,
                variantIndex,
                names,
            });
            expect(again.problemOrder).eqls(result.problemOrder);
            expect(again.values).eqls(result.values);
        }
        expect(seen.size).eq(numVariants);
    }

    it(
        "each pretzel variant gives a different problem order or random value",
        { tags: ["internal"] },
        async () => {
            // 3 values of `n` times 2! orders give 6 variants, all different.
            await expectDistinctVariants({
                doenetML: `
    <pretzel name="p">
        <problem><statement><p>P1 <selectFromSequence name="n" from="1" to="3"/></p></statement><answer>A1</answer></problem>
        <problem><statement><p>P2</p></statement><answer>A2</answer></problem>
    </pretzel>
    `,
                names: ["n"],
                numVariants: 6,
            });
        },
    );

    it(
        "each pretzel variant is different with random values in several statements and answers",
        { tags: ["internal"] },
        async () => {
            // 2 values of `m` times 3 values of `k` times 2 values of `j`
            // times 2! circuit orders of the last two problems give 24 variants.
            await expectDistinctVariants({
                doenetML: `
    <pretzel name="p" mode="circuit">
        <problem><statement><p>P1 <selectFromSequence name="m" from="1" to="2"/></p></statement><answer>A1</answer></problem>
        <problem><statement><p>P2</p></statement><answer><selectFromSequence name="k" from="4" to="6"/></answer></problem>
        <problem isDistractor><statement><p>P3 <selectFromSequence name="j" from="7" to="8"/></p></statement><answer>A3</answer></problem>
    </pretzel>
    `,
                names: ["m", "k", "j"],
                numVariants: 24,
            });
        },
    );

    it(
        "pretzel does not count random content outside a problem's statement and answer",
        { tags: ["internal"] },
        async () => {
            // The `<selectFromSequence>`s in the hint and directly in the problem
            // are not displayed, so they do not multiply the variants:
            // 3 values of `n` times 2! orders give 6 variants, all different.
            await expectDistinctVariants({
                doenetML: `
    <pretzel name="p">
        <problem>
            <selectFromSequence from="1" to="5"/>
            <hint><p><selectFromSequence from="1" to="7"/></p></hint>
            <statement><p>P1 <selectFromSequence name="n" from="1" to="3"/></p></statement>
            <answer>A1</answer>
        </problem>
        <problem><statement><p>P2</p></statement><answer>A2</answer></problem>
    </pretzel>
    `,
                names: ["n"],
                numVariants: 6,
            });
        },
    );

    it(
        "pretzel ignores a problem's <variantControl>",
        { tags: ["internal"] },
        async () => {
            // The `<variantControl>` is dropped with the rest of the problem
            // outside its statement and answer, so it does not set the number of
            // variants: 3 values of `n` times 2! orders give 6 variants.
            await expectDistinctVariants({
                doenetML: `
    <pretzel name="p">
        <problem>
            <variantControl numVariants="10"/>
            <statement><p>P1 <selectFromSequence name="n" from="1" to="3"/></p></statement>
            <answer>A1</answer>
        </problem>
        <problem><statement><p>P2</p></statement><answer>A2</answer></problem>
    </pretzel>
    `,
                names: ["n"],
                numVariants: 6,
            });
        },
    );

    it(
        "pretzel reports its subvariants in the order it assigns them",
        { tags: ["internal"] },
        async () => {
            // A desired variant gives the pretzel's subvariants to the random
            // choices in its statements and answers in problem order (`a`, `b`,
            // `c`), whatever order the problems are shown in. The variant it
            // reports, which a host passes back to restore a saved variant, must
            // list them in that same order.
            const doenetML = `
    <pretzel name="p">
        <problem><statement><p>P1 <selectFromSequence name="a" from="1" to="5"/></p></statement><answer><selectFromSequence name="b" from="11" to="12"/></answer></problem>
        <problem><statement><p>P2 <selectFromSequence name="c" from="21" to="23"/></p></statement><answer>A2</answer></problem>
    </pretzel>
    `;
            const problemOrders = new Set<string>();
            for (let variantIndex = 1; variantIndex <= 6; variantIndex++) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                    requestedVariantIndex: variantIndex,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const pretzel = stateVariables[await resolvePathToNodeIdx("p")];
                problemOrders.add(
                    JSON.stringify(pretzel.stateValues.problemOrder),
                );

                const arranger = Object.values(stateVariables).find(
                    (component) =>
                        component.componentType === "_pretzelArranger",
                )!;
                const subvariants =
                    arranger.stateValues.generatedVariantInfo.subvariants;

                const expected = [];
                for (const name of ["a", "b", "c"]) {
                    const idx = await resolvePathToNodeIdx(name);
                    expected.push({
                        createdBy: idx,
                        indices:
                            stateVariables[idx].stateValues.selectedIndices,
                    });
                }
                expect(
                    subvariants.map((subvariant) => ({
                        createdBy: subvariant.meta.createdBy,
                        indices: subvariant.indices,
                    })),
                ).eqls(expected);

                // Passing the document's reported variant back, as a host does
                // to reload a saved variant, reproduces the same document.
                const reloaded = await createTestCore({
                    doenetML,
                    requestedVariant:
                        stateVariables[await resolvePathToNodeIdx("_document1")]
                            .stateValues.generatedVariantInfo,
                });
                const reloadedStateVariables =
                    await reloaded.core.returnAllStateVariables(false, true);
                expect(
                    reloadedStateVariables[
                        await reloaded.resolvePathToNodeIdx("p")
                    ].stateValues.problemOrder,
                ).eqls(pretzel.stateValues.problemOrder);
                for (const { createdBy, indices } of expected) {
                    expect(
                        reloadedStateVariables[createdBy].stateValues
                            .selectedIndices,
                    ).eqls(indices);
                }
            }
            // Both problem orders occur, so the check covers an order in which
            // the problems are shown out of their own order.
            expect(problemOrders.size).eq(2);
        },
    );

    it(
        "a copy of a pretzel reports the subvariants of its own random choices",
        { tags: ["internal"] },
        async () => {
            // A copy's arranger reports the subvariants of its own copies of the
            // random choices, in the order its source reports them: problem
            // order, though this variant shows the problems out of that order.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pretzel name="p">
        <problem><statement><p>P1 <selectFromSequence from="1" to="5"/></p></statement><answer>A1</answer></problem>
        <problem><statement><p>P2 <selectFromSequence from="21" to="23"/></p></statement><answer>A2</answer></problem>
    </pretzel>
    <section>$p</section>
    `,
                requestedVariantIndex: 1,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .problemOrder,
            ).eqls([2, 1]);

            const arrangers = Object.values(stateVariables).filter(
                (component) => component.componentType === "_pretzelArranger",
            );
            expect(arrangers.length).eq(2);
            const [sourceSubvariants, copySubvariants] = arrangers.map(
                (arranger) =>
                    arranger.stateValues.generatedVariantInfo.subvariants,
            );
            expect(copySubvariants.length).eq(2);
            for (const [i, subvariant] of copySubvariants.entries()) {
                const sourceCreatedBy = sourceSubvariants[i].meta.createdBy;
                expect(subvariant.meta.createdBy).not.eq(sourceCreatedBy);
                expect(
                    stateVariables[subvariant.meta.createdBy].componentType,
                ).eq("selectFromSequence");
                expect(
                    stateVariables[subvariant.meta.createdBy].stateValues
                        .selectedValues,
                ).eqls(
                    stateVariables[sourceCreatedBy].stateValues.selectedValues,
                );
            }
            // The first is from the first problem's range.
            expect(
                stateVariables[copySubvariants[0].meta.createdBy].stateValues
                    .selectedValues[0],
            ).lte(5);
        },
    );

    describe("copies of a pretzel", () => {
        const pretzelDoenetML = `
    <pretzel name="p">
        <problem><statement name="s1"><p>P1 <selectFromSequence name="n" from="1" to="100"/></p></statement><answer name="a1">A1</answer></problem>
        <problem><statement><p>P2</p></statement><answer>A2</answer></problem>
        <problem><statement><p>P3</p></statement><answer>A3</answer></problem>
    </pretzel>`;

        // Each case is a document copying the pretzel `p`, with the path of
        // the copied pretzel, and whether the copy is linked to `p`. A
        // reference such as `$p` cannot be given a name, so for it `copyPath`
        // is that of the section it is the only child of, and the names
        // inside the copy cannot be resolved.
        const cases: {
            description: string;
            doenetML: string;
            sourcePath: string;
            copyPath: string;
            copyIsChildOfPath?: boolean;
            linked: boolean;
        }[] = [
            {
                description: "$p",
                doenetML: `${pretzelDoenetML}\n    <section name="s2">$p</section>`,
                sourcePath: "p",
                copyPath: "s2",
                copyIsChildOfPath: true,
                linked: true,
            },
            {
                description: "<pretzel extend>",
                doenetML: `${pretzelDoenetML}\n    <pretzel extend="$p" name="p2"/>`,
                sourcePath: "p",
                copyPath: "p2",
                linked: true,
            },
            {
                description: "<pretzel copyWithState>",
                doenetML: `${pretzelDoenetML}\n    <pretzel copyWithState="$p" name="p2"/>`,
                sourcePath: "p",
                copyPath: "p2",
                linked: false,
            },
            {
                description: "<section extend>",
                doenetML: `<section name="s">${pretzelDoenetML}</section>\n    <section extend="$s" name="s2"/>`,
                sourcePath: "s.p",
                copyPath: "s2.p",
                linked: true,
            },
            {
                description: "<section copyWithState>",
                doenetML: `<section name="s">${pretzelDoenetML}</section>\n    <section copyWithState="$s" name="s2"/>`,
                sourcePath: "s.p",
                copyPath: "s2.p",
                linked: false,
            },
        ];

        for (const {
            description,
            doenetML,
            sourcePath,
            copyPath,
            copyIsChildOfPath,
            linked,
        } of cases) {
            it(
                `a ${description} copy shows and grades the same problems in the same order`,
                { tags: ["internal"] },
                async () => {
                    // Variant 2 shows the problems out of their written order.
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML,
                            requestedVariantIndex: 2,
                        },
                    );

                    const diagnosticsByType = getDiagnosticsByType(core);
                    expect(diagnosticsByType.errors.length).eq(0);
                    expect(diagnosticsByType.warnings.length).eq(0);

                    let stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const source =
                        stateVariables[await resolvePathToNodeIdx(sourcePath)];
                    const copyOrParent =
                        stateVariables[await resolvePathToNodeIdx(copyPath)];
                    if (copyIsChildOfPath) {
                        expect(copyOrParent.activeChildren.length).eq(1);
                    }
                    const copy = copyIsChildOfPath
                        ? stateVariables[
                              copyOrParent.activeChildren[0].componentIdx
                          ]
                        : copyOrParent;
                    expect(copy.componentType).eq("pretzel");

                    function childTypesAndTexts(pretzel: any) {
                        return pretzel.activeChildren.map((child: any) => [
                            stateVariables[child.componentIdx].componentType,
                            shownText({
                                stateVariables,
                                componentIdx: child.componentIdx,
                            }),
                        ]);
                    }

                    expect(source.stateValues.problemOrder).not.eqls([1, 2, 3]);
                    expect(copy.stateValues.problemOrder).eqls(
                        source.stateValues.problemOrder,
                    );
                    expect(copy.stateValues.numProblems).eq(3);
                    expect(copy.activeChildren.length).eq(9);
                    expect(childTypesAndTexts(copy)).eqls(
                        childTypesAndTexts(source),
                    );

                    if (!copyIsChildOfPath) {
                        // The names in the copy resolve to its own statement and
                        // answer, which show the same random value as the source's.
                        const copyStatement =
                            stateVariables[
                                await resolvePathToNodeIdx(`${copyPath}.s1`)
                            ];
                        const sourceStatement =
                            stateVariables[
                                await resolvePathToNodeIdx(`${sourcePath}.s1`)
                            ];
                        expect(copyStatement.componentType).eq("statement");
                        expect(copyStatement.componentIdx).not.eq(
                            sourceStatement.componentIdx,
                        );
                        expect(
                            shownText({
                                stateVariables,
                                componentIdx: copyStatement.componentIdx,
                            }),
                        ).eq(
                            shownText({
                                stateVariables,
                                componentIdx: sourceStatement.componentIdx,
                            }),
                        );
                        expect(
                            stateVariables[
                                await resolvePathToNodeIdx(`${copyPath}.a1`)
                            ].activeChildren,
                        ).eqls(["A1"]);
                    }

                    // Answer the copy.
                    const problemOrder = copy.stateValues.problemOrder;
                    for (let i = 1; i <= 3; i++) {
                        const input = getPretzelChild({
                            pretzel: copy,
                            problemOrder,
                            problemNumber: i,
                            childOffset: INPUT_CHILD_OFFSET,
                        });
                        await updateTextInputValue({
                            text: `${i}`,
                            componentIdx: input.componentIdx,
                            core,
                        });
                    }
                    await submitAnswer({
                        componentIdx: copy.componentIdx,
                        core,
                    });

                    stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    expect(
                        stateVariables[copy.componentIdx].stateValues
                            .creditAchieved,
                    ).eq(1);

                    // A linked copy's responses are its source's; an unlinked
                    // copy's are its own.
                    expect(
                        stateVariables[source.componentIdx].stateValues
                            .currentResponses,
                    ).eqls(
                        linked
                            ? stateVariables[copy.componentIdx].stateValues
                                  .currentResponses
                            : ["", "", ""],
                    );
                },
            );
        }

        // The problem order, and the text of each statement and answer, that
        // each of the pretzels at `paths` shows
        async function shownProblems({
            core,
            resolvePathToNodeIdx,
            paths,
        }: {
            core: any;
            resolvePathToNodeIdx: (name: string) => Promise<number>;
            paths: string[];
        }) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const result: Record<string, any> = {};
            for (const path of paths) {
                const pretzel =
                    stateVariables[await resolvePathToNodeIdx(path)];
                result[path] = {
                    problemOrder: pretzel.stateValues.problemOrder,
                    texts: pretzel.activeChildren
                        .filter(
                            (_: any, i: number) =>
                                i % PRETZEL_CHILD_STRIDE !== INPUT_CHILD_OFFSET,
                        )
                        .map((child: any) =>
                            shownText({
                                stateVariables,
                                componentIdx: child.componentIdx,
                            }),
                        ),
                    currentResponses: pretzel.stateValues.currentResponses,
                };
            }
            return result;
        }

        it(
            "copies of copies of a pretzel show the same problems",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `${pretzelDoenetML}
    <pretzel extend="$p" name="p2"/>
    <pretzel extend="$p2" name="p3"/>
    <pretzel copyWithState="$p2" name="p4"/>
    <pretzel extend="$p4" name="p5"/>
    <pretzel copyWithState="$p4" name="p6"/>`,
                    requestedVariantIndex: 2,
                });

                const diagnosticsByType = getDiagnosticsByType(core);
                expect(diagnosticsByType.errors.length).eq(0);
                expect(diagnosticsByType.warnings.length).eq(0);

                const paths = ["p", "p2", "p3", "p4", "p5", "p6"];
                const shown = await shownProblems({
                    core,
                    resolvePathToNodeIdx,
                    paths,
                });
                expect(shown.p.problemOrder).not.eqls([1, 2, 3]);
                expect(shown.p.texts.length).eq(6);
                for (const path of paths) {
                    expect(shown[path], path).eqls(shown.p);
                }
            },
        );

        for (const kind of ["extend", "copy", "copyWithState"]) {
            it(
                `a <pretzel ${kind}> copy keeps its problems and responses when reloaded`,
                { tags: ["internal"] },
                async () => {
                    const doenetML = `${pretzelDoenetML}\n    <pretzel ${kind}="$p" name="p2"/>`;
                    let { core, resolvePathToNodeIdx, scoreState } =
                        await createTestCore({
                            doenetML,
                            requestedVariantIndex: 2,
                        });

                    const copy = (
                        await core.returnAllStateVariables(false, true)
                    )[await resolvePathToNodeIdx("p2")];
                    await updateTextInputValue({
                        text: "2",
                        componentIdx: getPretzelChild({
                            pretzel: copy,
                            problemOrder: copy.stateValues.problemOrder,
                            problemNumber: 1,
                            childOffset: INPUT_CHILD_OFFSET,
                        }).componentIdx,
                        core,
                    });
                    await submitAnswer({
                        componentIdx: copy.componentIdx,
                        core,
                    });

                    const paths = ["p", "p2"];
                    const before = await shownProblems({
                        core,
                        resolvePathToNodeIdx,
                        paths,
                    });
                    expect(before.p2.currentResponses).includes("2");

                    await core.saveImmediately();
                    ({ core, resolvePathToNodeIdx } = await createTestCore({
                        doenetML,
                        requestedVariantIndex: 2,
                        initialState: scoreState.state,
                    }));

                    expect(
                        await shownProblems({
                            core,
                            resolvePathToNodeIdx,
                            paths,
                        }),
                    ).eqls(before);
                },
            );
        }

        // Answer each problem of the pretzel at `path` with its number, as a
        // student who solved it would, submit, and return the credit
        async function answerInOrder({
            core,
            resolvePathToNodeIdx,
            path,
        }: {
            core: any;
            resolvePathToNodeIdx: (name: string) => Promise<number>;
            path: string;
        }) {
            const pretzel = (await core.returnAllStateVariables(false, true))[
                await resolvePathToNodeIdx(path)
            ];
            const problemOrder = pretzel.stateValues.problemOrder;
            for (const problemNumber of problemOrder) {
                const input = getPretzelChild({
                    pretzel,
                    problemOrder,
                    problemNumber,
                    childOffset: INPUT_CHILD_OFFSET,
                });
                if (input.stateValues?.disabled) {
                    continue;
                }
                await updateTextInputValue({
                    text: `${problemNumber}`,
                    componentIdx: input.componentIdx,
                    core,
                });
            }
            await submitAnswer({ componentIdx: pretzel.componentIdx, core });
            return (await core.returnAllStateVariables(false, true))[
                pretzel.componentIdx
            ].stateValues.creditAchieved;
        }

        it(
            "a <pretzel copy> given more problems arranges all of them together",
            { tags: ["internal"] },
            async () => {
                // A copy is a new pretzel (COPIES-1.1): it arranges all four problems
                // together, and its problems draw their own random values.
                for (const requestedVariantIndex of [1, 2, 3]) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `${pretzelDoenetML}
    <pretzel copy="$p" name="p2">
        <problem><statement><p>P4</p></statement><answer>A4</answer></problem>
    </pretzel>`,
                            requestedVariantIndex,
                        },
                    );

                    const diagnosticsByType = getDiagnosticsByType(core);
                    expect(diagnosticsByType.errors.length).eq(0);
                    expect(diagnosticsByType.warnings.length).eq(0);

                    const shown = await shownProblems({
                        core,
                        resolvePathToNodeIdx,
                        paths: ["p", "p2"],
                    });
                    expect(shown.p.problemOrder.length).eq(3);
                    expect([...shown.p2.problemOrder].sort()).eqls([
                        1, 2, 3, 4,
                    ]);
                    expect(shown.p2.texts.length).eq(8);

                    expect(
                        await answerInOrder({
                            core,
                            resolvePathToNodeIdx,
                            path: "p2",
                        }),
                    ).eq(1);
                }
            },
        );

        it(
            "a <pretzel copy> given problems or a mode leaves other copies of its source unchanged",
            { tags: ["internal"] },
            async () => {
                // A `copyWithState` starts from its source's order and random
                // choices. Making new pretzels with `copy` must not change them.
                for (const requestedVariantIndex of [1, 2, 3]) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `${pretzelDoenetML}
    <pretzel copy="$p" name="p2">
        <problem><statement><p>P4</p></statement><answer>A4</answer></problem>
    </pretzel>
    <pretzel copy="$p" name="p3" mode="circuit"/>
    <pretzel copyWithState="$p" name="p4"/>`,
                            requestedVariantIndex,
                        },
                    );

                    const shown = await shownProblems({
                        core,
                        resolvePathToNodeIdx,
                        paths: ["p", "p4"],
                    });
                    expect(shown.p4.problemOrder).eqls(shown.p.problemOrder);
                    expect(shown.p4.texts).eqls(shown.p.texts);
                }
            },
        );

        it(
            "a <pretzel copy> given more problems chooses its random values anew, and keeps them when reloaded",
            { tags: ["internal"] },
            async () => {
                // A copy is a new pretzel (COPIES-1.1): its problems, those of the
                // source and those added, draw their own random values.
                const doenetML = `
    <pretzel name="p">
        <problem><statement><p>P1 <selectFromSequence name="n1" from="1" to="1000"/></p></statement><answer>A1</answer></problem>
        <problem><statement><p>P2 <selectFromSequence name="n2" from="1" to="1000"/></p></statement><answer>A2</answer></problem>
    </pretzel>
    <pretzel copy="$p" name="p2">
        <problem><statement><p>P3 <selectFromSequence name="m1" from="1" to="1000"/></p></statement><answer>A3</answer></problem>
        <problem><statement><p>P4 <selectFromSequence name="m2" from="1" to="1000"/></p></statement><answer>A4</answer></problem>
    </pretzel>`;

                async function selectedValues({
                    core,
                    resolvePathToNodeIdx,
                }: {
                    core: any;
                    resolvePathToNodeIdx: (name: string) => Promise<number>;
                }) {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const values: Record<string, number> = {};
                    for (const name of [
                        "n1",
                        "n2",
                        "p2.n1",
                        "p2.n2",
                        "p2.m1",
                        "p2.m2",
                    ]) {
                        values[name] =
                            stateVariables[
                                await resolvePathToNodeIdx(name)
                            ].stateValues.selectedValues[0];
                    }
                    return values;
                }

                for (const requestedVariantIndex of [1, 2, 3]) {
                    let { core, resolvePathToNodeIdx, scoreState } =
                        await createTestCore({
                            doenetML,
                            requestedVariantIndex,
                        });
                    const values = await selectedValues({
                        core,
                        resolvePathToNodeIdx,
                    });
                    expect(values["p2.n1"]).not.eq(values.n1);
                    expect(values["p2.n2"]).not.eq(values.n2);
                    expect([values.n1, values.n2]).not.include(values["p2.m1"]);
                    expect([values.n1, values.n2]).not.include(values["p2.m2"]);

                    const before = await shownProblems({
                        core,
                        resolvePathToNodeIdx,
                        paths: ["p", "p2"],
                    });
                    await core.saveImmediately();
                    ({ core, resolvePathToNodeIdx } = await createTestCore({
                        doenetML,
                        requestedVariantIndex,
                        initialState: scoreState.state,
                    }));
                    expect(
                        await selectedValues({ core, resolvePathToNodeIdx }),
                    ).eqls(values);
                    expect(
                        await shownProblems({
                            core,
                            resolvePathToNodeIdx,
                            paths: ["p", "p2"],
                        }),
                    ).eqls(before);
                }
            },
        );

        it(
            "a <pretzel copy> given only a <problem copy> adds no problem",
            { tags: ["internal"] },
            async () => {
                // The `<problem copy>` is ignored, with a warning, so no problem
                // is added. The copy is a new pretzel, which arranges its own.
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `${pretzelDoenetML}
    <problem name="q"><statement><p>Q</p></statement><answer>AQ</answer></problem>
    <pretzel copy="$p" name="p2"><problem copy="$q"/></pretzel>`,
                    requestedVariantIndex: 2,
                });
                const diagnosticsByType = getDiagnosticsByType(core);
                expect(diagnosticsByType.warnings.length).eq(1);
                expect(diagnosticsByType.warnings[0].message).contain(
                    "A `<problem>` that copies or extends another problem is not supported",
                );

                const shown = await shownProblems({
                    core,
                    resolvePathToNodeIdx,
                    paths: ["p", "p2"],
                });
                expect([...shown.p2.problemOrder].sort()).eqls([1, 2, 3]);
            },
        );

        it(
            "a <pretzel copy> given a mode arranges the problems in that mode",
            { tags: ["internal"] },
            async () => {
                for (const requestedVariantIndex of [1, 2, 3]) {
                    // From pretzel to circuit mode: the copy, a new pretzel,
                    // starts with problem 1.
                    let { core, resolvePathToNodeIdx } = await createTestCore({
                        doenetML: `${pretzelDoenetML}
    <pretzel copy="$p" name="p2" mode="circuit"/>`,
                        requestedVariantIndex,
                    });
                    let diagnosticsByType = getDiagnosticsByType(core);
                    expect(diagnosticsByType.errors.length).eq(0);
                    expect(diagnosticsByType.warnings.length).eq(0);

                    let stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const sourceOrder =
                        stateVariables[await resolvePathToNodeIdx("p")]
                            .stateValues.problemOrder;
                    let copy = stateVariables[await resolvePathToNodeIdx("p2")];
                    expect(copy.stateValues.mode).eq("circuit");
                    expect(copy.stateValues.problemOrder[0]).eq(1);
                    expect([...sourceOrder].sort()).eqls(
                        [...copy.stateValues.problemOrder].sort(),
                    );
                    expect(
                        await answerInOrder({
                            core,
                            resolvePathToNodeIdx,
                            path: "p2",
                        }),
                    ).eq(1);

                    // From circuit to pretzel mode: the copy arranges the
                    // problems as a pretzel.
                    ({ core, resolvePathToNodeIdx } = await createTestCore({
                        doenetML: `${pretzelDoenetML.replace(
                            '<pretzel name="p">',
                            '<pretzel name="p" mode="circuit">',
                        )}
    <pretzel copy="$p" name="p2" mode="pretzel"/>`,
                        requestedVariantIndex,
                    }));
                    diagnosticsByType = getDiagnosticsByType(core);
                    expect(diagnosticsByType.errors.length).eq(0);
                    expect(diagnosticsByType.warnings.length).eq(0);

                    stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    copy = stateVariables[await resolvePathToNodeIdx("p2")];
                    expect(copy.stateValues.mode).eq("pretzel");
                    expect([...copy.stateValues.problemOrder].sort()).eqls([
                        1, 2, 3,
                    ]);
                    expect(
                        await answerInOrder({
                            core,
                            resolvePathToNodeIdx,
                            path: "p2",
                        }),
                    ).eq(1);
                }
            },
        );

        for (const { description, given, code, message } of [
            {
                description: "problems",
                given: `>
        <problem><statement><p>P4</p></statement><answer>A4</answer></problem>
    </pretzel>`,
                code: "doenet-e0057",
                message:
                    "Children written inside an `extend` of a `<pretzel>` would be new problems, but an extend shows the same problems as `$p`, arranged the same way. To arrange more problems, use `copy`.",
            },
            {
                description: "a mode",
                given: ` mode="circuit"/>`,
                code: "doenet-e0056",
                message:
                    "A `<pretzel>` makes its content from `mode`. An `extend` shows the same content as `$p`, so it can't change `mode`. To show the content of `$p` again, remove `mode`. To make a new `<pretzel>` with a different `mode`, use `copy`.",
            },
        ]) {
            it(
                `a <pretzel extend> given ${description} is an error`,
                { tags: ["internal"] },
                async () => {
                    // A linked copy shows its source's arrangement, so it cannot
                    // be given problems or a mode of its own (#2404).
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `${pretzelDoenetML}
    <pretzel extend="$p" name="p2"${given}
    <p name="after">after</p>`,
                            requestedVariantIndex: 2,
                        },
                    );

                    const diagnosticsByType = getDiagnosticsByType(core);
                    expect(diagnosticsByType.warnings.length).eq(0);
                    expect(
                        diagnosticsByType.errors.map((error) => [
                            error.code,
                            error.message,
                        ]),
                    ).eqls([[code, message]]);

                    // The error takes the extend's place, and the rest of the
                    // document, the source among it, renders as before.
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    expect(
                        stateVariables[await resolvePathToNodeIdx("p2")]
                            .componentType,
                    ).eq("_error");
                    expect(
                        stateVariables[await resolvePathToNodeIdx("after")]
                            .stateValues.text,
                    ).eq("after");
                    expect(
                        await answerInOrder({
                            core,
                            resolvePathToNodeIdx,
                            path: "p",
                        }),
                    ).eq(1);
                },
            );
        }

        it(
            "a <pretzel extend> with no problems or mode shows its source's, as do copies of it",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `<section name="s">${pretzelDoenetML}
    <pretzel extend="$p" name="p2" showCorrectness="false"/></section>
    <pretzel extend="$s.p2" name="p3"/>
    <pretzel copyWithState="$s.p2" name="p4"/>
    <section extend="$s" name="t"/>
    <section copyWithState="$s" name="u"/>`,
                    requestedVariantIndex: 2,
                });

                const diagnosticsByType = getDiagnosticsByType(core);
                expect(diagnosticsByType.errors.length).eq(0);
                expect(diagnosticsByType.warnings.length).eq(0);

                const paths = ["s.p", "s.p2", "p3", "p4", "t.p2", "u.p2"];
                const shown = await shownProblems({
                    core,
                    resolvePathToNodeIdx,
                    paths,
                });
                for (const path of paths) {
                    expect(shown[path], path).eqls(shown["s.p"]);
                }
            },
        );
    });
});
