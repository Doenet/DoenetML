import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import { responseTypes } from "../utils/responseTypes";
import { cleanLatex } from "../utils/math";
import {
    focusChanged,
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputImmediateValue,
    updateMathInputValue,
    updateMatrixInputValue,
    updateSelectedIndices,
    updateTextInputValue,
    updateValue,
} from "../utils/actions";
import { latexToMathFactory, normalizeLatexString } from "../../utils/math";
import { PublicDoenetMLCore } from "../../CoreWorker";
import me, { Expression } from "math-expressions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { instanceOf } from "../utils/instance-children";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * The tree of a response of an answer: of a response holding a list of maths
 * (a `<mathInput list>`'s, ANSWERS-1.2), the list as one tree (`＿` when empty), to
 * compare with what is entered.
 */
function responseTree(response: any) {
    if (Array.isArray(response)) {
        const trees = response.map((entry: Expression) => entry.tree);
        return trees.length === 0
            ? "\uff3f"
            : trees.length === 1
              ? trees[0]
              : ["list", ...trees];
    }
    return response.tree;
}

async function test_math_answer({
    doenetML,
    answers,
    answerName = "answer1",
    mathInputName,
}: {
    doenetML: string;
    answers: {
        latex: string;
        credit: number;
        preAction?: {
            name: string;
            value: string;
            type: "math" | "text" | "boolean" | "choice";
        };
        submissionPrevented?: boolean;
        overrideResponse?: any;
        awardsUsed?: string[];
    }[];
    answerName?: string;
    mathInputName?: string;
}) {
    let fromLatexBase = latexToMathFactory();
    let fromLatex = (x: string) => fromLatexBase(normalizeLatexString(x));
    let currentResponse = "\uff3f";
    let submittedResponses: any[] = [];
    let submittedCredit = 0;
    let numSubmissions = 0;

    const { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    const answerIdx = await resolvePathToNodeIdx(answerName);

    let stateVariables = await core.returnAllStateVariables(false, true);
    const mathInputIdx = mathInputName
        ? await resolvePathToNodeIdx(mathInputName)
        : stateVariables[answerIdx].stateValues.inputChildren[0].componentIdx;

    if (mathInputIdx == undefined) {
        throw Error("Don't have mathInput name");
    }

    expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
        submittedCredit,
    );
    expect(
        stateVariables[answerIdx].stateValues.currentResponses.map(
            responseTree,
        ),
    ).eqls([currentResponse]);
    expect(
        stateVariables[answerIdx].stateValues.submittedResponses.map(
            responseTree,
        ),
    ).eqls(submittedResponses);
    expect(stateVariables[mathInputIdx].stateValues.value.tree).eqls(
        currentResponse,
    );

    for (let response of answers) {
        if (response.preAction) {
            const actionIdx = await resolvePathToNodeIdx(
                response.preAction.name,
            );
            if (response.preAction.type === "math") {
                await updateMathInputValue({
                    latex: response.preAction.value,
                    componentIdx: actionIdx,
                    core,
                });
            } else if (response.preAction.type === "text") {
                await updateTextInputValue({
                    text: response.preAction.value,
                    componentIdx: actionIdx,
                    core,
                });
            } else if (response.preAction.type === "boolean") {
                await updateBooleanInputValue({
                    boolean: response.preAction.value === "true",
                    componentIdx: actionIdx,
                    core,
                });
            } else {
                await updateSelectedIndices({
                    componentIdx: actionIdx,
                    selectedIndices: [parseInt(response.preAction.value)],
                    core,
                });
            }
        }

        const latex = response.latex;
        if (!response.submissionPrevented) {
            currentResponse =
                response.overrideResponse || fromLatex(latex).tree;
        }
        const credit = response.credit;

        // Type answer in

        await updateMathInputValue({
            latex,
            componentIdx: mathInputIdx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
        );
        expect(
            stateVariables[answerIdx].stateValues.currentResponses.map(
                responseTree,
            ),
        ).eqls([currentResponse]);
        expect(
            stateVariables[answerIdx].stateValues.submittedResponses.map(
                responseTree,
            ),
        ).eqls(submittedResponses);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[mathInputIdx].stateValues.value.tree).eqls(
            currentResponse,
        );
        if (response.awardsUsed) {
            const awardsUsed: number[] = [];
            for (const award of response.awardsUsed) {
                awardsUsed.push(await resolvePathToNodeIdx(award));
            }
            expect(
                stateVariables[answerIdx].stateValues.awardsUsedIfSubmit,
            ).eqls(awardsUsed);
        }

        // submit
        await submitAnswer({ componentIdx: answerIdx, core });
        if (!response.submissionPrevented) {
            submittedResponses = [currentResponse];
            numSubmissions++;
        }
        submittedCredit = credit;

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
            `Expected response ${currentResponse} to have credit ${submittedCredit}, got credit ${stateVariables[answerIdx].stateValues.creditAchieved}`,
        );
        expect(
            stateVariables[answerIdx].stateValues.currentResponses.map(
                responseTree,
            ),
        ).eqls([currentResponse]);
        expect(
            stateVariables[answerIdx].stateValues.submittedResponses.map(
                responseTree,
            ),
        ).eqls(submittedResponses);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[mathInputIdx].stateValues.value.tree).eqls(
            currentResponse,
        );
    }
}

async function test_text_answer({
    doenetML,
    answers,
    answerName = "answer1",
    textInputName,
}: {
    doenetML: string;
    answers: { text: string; credit: number }[];
    answerName?: string;
    textInputName?: string;
}) {
    let currentResponse = "";
    let submittedResponses: any[] = [];
    let submittedCredit = 0;
    let numSubmissions = 0;

    let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    const answerIdx = await resolvePathToNodeIdx(answerName);

    let stateVariables = await core.returnAllStateVariables(false, true);
    const textInputIdx = textInputName
        ? await resolvePathToNodeIdx(textInputName)
        : stateVariables[answerIdx].stateValues.inputChildren[0].componentIdx;

    if (!textInputIdx) {
        throw Error("Don't have textInput name");
    }

    expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
        submittedCredit,
    );
    expect(stateVariables[answerIdx].stateValues.currentResponses).eqls([
        currentResponse,
    ]);
    expect(stateVariables[answerIdx].stateValues.submittedResponses).eqls(
        submittedResponses,
    );
    expect(stateVariables[textInputIdx].stateValues.value).eqls(
        currentResponse,
    );

    for (let response of answers) {
        currentResponse = response.text;
        const credit = response.credit;

        // Type answer in

        await updateTextInputValue({
            text: currentResponse,
            componentIdx: textInputIdx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
        );
        expect(stateVariables[answerIdx].stateValues.currentResponses).eqls([
            currentResponse,
        ]);
        expect(stateVariables[answerIdx].stateValues.submittedResponses).eqls(
            submittedResponses,
        );
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[textInputIdx].stateValues.value).eqls(
            currentResponse,
        );

        // submit
        await submitAnswer({ componentIdx: answerIdx, core });
        submittedResponses = [currentResponse];
        submittedCredit = credit;
        numSubmissions++;

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
            `Expected response ${currentResponse} to have credit ${submittedCredit}, got credit ${stateVariables[answerIdx].stateValues.creditAchieved}`,
        );
        expect(stateVariables[answerIdx].stateValues.currentResponses).eqls([
            currentResponse,
        ]);
        expect(stateVariables[answerIdx].stateValues.submittedResponses).eqls(
            submittedResponses,
        );
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[textInputIdx].stateValues.value).eqls(
            currentResponse,
        );
    }
}

async function test_boolean_answer({
    doenetML,
    answers,
    answerName = "answer1",
    booleanInputName,
}: {
    doenetML: string;
    answers: { boolean: boolean; credit: number }[];
    answerName?: string;
    booleanInputName?: string;
}) {
    let currentResponse = false;
    let submittedResponses: any[] = [];
    let submittedCredit = 0;
    let numSubmissions = 0;

    let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    const answerIdx = await resolvePathToNodeIdx(answerName);

    let stateVariables = await core.returnAllStateVariables(false, true);
    const booleanInputIdx = booleanInputName
        ? await resolvePathToNodeIdx(booleanInputName)
        : stateVariables[answerIdx].stateValues.inputChildren[0].componentIdx;

    if (!booleanInputIdx) {
        throw Error("Don't have booleanInput name");
    }

    expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
        submittedCredit,
    );
    expect(stateVariables[answerIdx].stateValues.currentResponses).eqls([
        currentResponse,
    ]);
    expect(stateVariables[answerIdx].stateValues.submittedResponses).eqls(
        submittedResponses,
    );
    expect(stateVariables[booleanInputIdx].stateValues.value).eqls(
        currentResponse,
    );

    for (let response of answers) {
        currentResponse = response.boolean;
        const credit = response.credit;

        // Type answer in

        await updateBooleanInputValue({
            boolean: currentResponse,
            componentIdx: booleanInputIdx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
        );
        expect(stateVariables[answerIdx].stateValues.currentResponses).eqls([
            currentResponse,
        ]);
        expect(stateVariables[answerIdx].stateValues.submittedResponses).eqls(
            submittedResponses,
        );
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[booleanInputIdx].stateValues.value).eqls(
            currentResponse,
        );

        // submit
        await submitAnswer({ componentIdx: answerIdx, core });
        submittedResponses = [currentResponse];
        submittedCredit = credit;
        numSubmissions++;

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
            `Expected response ${currentResponse} to have credit ${submittedCredit}, got credit ${stateVariables[answerIdx].stateValues.creditAchieved}`,
        );
        expect(stateVariables[answerIdx].stateValues.currentResponses).eqls([
            currentResponse,
        ]);
        expect(stateVariables[answerIdx].stateValues.submittedResponses).eqls(
            submittedResponses,
        );
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[booleanInputIdx].stateValues.value).eqls(
            currentResponse,
        );
    }
}

async function test_choice_answer({
    doenetML,
    answers,
    answerName = "answer1",
    choiceInputName,
    indexByName = {},
    submitFirst = false,
    skipInitialCheck = false,
}: {
    doenetML: string;
    answers: {
        choices: string[];
        credit: number;
        preAction?: {
            name: string;
            value: string;
            recomputeIndices: boolean;
            type: "math" | "text";
        };
    }[];
    answerName?: string;
    choiceInputName?: string;
    indexByName?: { [key: string]: number };
    submitFirst?: boolean;
    skipInitialCheck?: boolean;
}) {
    let submittedResponses: (string | string[])[] = [];
    let submittedCredit = 0;
    let selectedValues: string[] = [];
    let selectedIndices: number[] = [];
    let numSubmissions = 0;

    let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    const answerIdx = await resolvePathToNodeIdx(answerName);

    let stateVariables = await core.returnAllStateVariables(false, true);
    const choiceInputIdx = choiceInputName
        ? await resolvePathToNodeIdx(choiceInputName)
        : stateVariables[answerIdx].stateValues.inputChildren[0].componentIdx;

    if (!choiceInputIdx) {
        throw Error("Don't have choiceInput name");
    }

    // A `<choiceInput>` is one response (ANSWERS-1.2): what is selected, a list of
    // it when it selects several, and a blank when nothing is.
    const selectMultiple =
        stateVariables[choiceInputIdx].stateValues.selectMultiple;
    function asRecorded(values: string[]) {
        return selectMultiple ? [values] : [values[0] ?? "\uff3f"];
    }

    indexByName = { ...indexByName };

    for (let [ind, val] of stateVariables[
        choiceInputIdx
    ].stateValues.choiceTexts.entries()) {
        if (val in indexByName) {
            expect(indexByName[val]).eq(
                ind + 1,
                `Expected choice ${val} to have index ${ind + 1}, got index ${indexByName[val]}`,
            );
        } else {
            indexByName[val] = ind + 1;
        }
    }

    // in a case where have invalid logic, got math expressions
    // for current responses before submitting anything
    if (!skipInitialCheck) {
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
        );
        expect(stateVariables[answerIdx].stateValues.currentResponses).eqls(
            asRecorded(selectedValues),
        );
        expect(stateVariables[answerIdx].stateValues.submittedResponses).eqls(
            submittedResponses,
        );
        expect(stateVariables[choiceInputIdx].stateValues.selectedValues).eqls(
            selectedValues,
        );
        expect(stateVariables[choiceInputIdx].stateValues.selectedIndices).eqls(
            selectedIndices,
        );
    }

    if (submitFirst) {
        // submit no answer
        await submitAnswer({ componentIdx: answerIdx, core });
        submittedResponses = asRecorded(selectedValues);
        submittedCredit = 0;
        numSubmissions++;

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
            `Expected response ${selectedValues} to have credit ${submittedCredit}, got credit ${stateVariables[answerIdx].stateValues.creditAchieved}`,
        );
        expect(stateVariables[answerIdx].stateValues.currentResponses).eqls(
            asRecorded(selectedValues),
        );
        expect(stateVariables[answerIdx].stateValues.submittedResponses).eqls(
            submittedResponses,
        );
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[choiceInputIdx].stateValues.selectedValues).eqls(
            selectedValues,
        );
        expect(stateVariables[choiceInputIdx].stateValues.selectedIndices).eqls(
            selectedIndices,
        );
    }

    for (let response of answers) {
        if (response.preAction) {
            const actionIdx = await resolvePathToNodeIdx(
                response.preAction.name,
            );
            if (response.preAction.type === "math") {
                await updateMathInputValue({
                    latex: response.preAction.value,
                    componentIdx: actionIdx,
                    core,
                });
            } else {
                await updateTextInputValue({
                    text: response.preAction.value,
                    componentIdx: actionIdx,
                    core,
                });
            }

            if (response.preAction.recomputeIndices) {
                stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                indexByName = {};
                for (let [ind, val] of stateVariables[
                    choiceInputIdx
                ].stateValues.choiceTexts.entries()) {
                    indexByName[val] = ind + 1;
                }
            }
        }

        selectedValues = response.choices;
        selectedIndices = selectedValues.map((val) => indexByName[val]);
        const credit = response.credit;

        // select responses

        await updateSelectedIndices({
            componentIdx: choiceInputIdx,
            selectedIndices,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
        );
        expect(stateVariables[answerIdx].stateValues.currentResponses).eqls(
            asRecorded(selectedValues),
        );
        expect(stateVariables[answerIdx].stateValues.submittedResponses).eqls(
            submittedResponses,
        );
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[choiceInputIdx].stateValues.selectedValues).eqls(
            selectedValues,
        );
        expect(stateVariables[choiceInputIdx].stateValues.selectedIndices).eqls(
            selectedIndices,
        );

        // submit
        await submitAnswer({ componentIdx: answerIdx, core });
        submittedResponses = asRecorded(selectedValues);
        submittedCredit = credit;
        numSubmissions++;

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
            `Expected response ${selectedValues} to have credit ${submittedCredit}, got credit ${stateVariables[answerIdx].stateValues.creditAchieved}`,
        );
        expect(stateVariables[answerIdx].stateValues.currentResponses).eqls(
            asRecorded(selectedValues),
        );
        expect(stateVariables[answerIdx].stateValues.submittedResponses).eqls(
            submittedResponses,
        );
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[choiceInputIdx].stateValues.selectedValues).eqls(
            selectedValues,
        );
        expect(stateVariables[choiceInputIdx].stateValues.selectedIndices).eqls(
            selectedIndices,
        );
    }
}

async function test_matrix_answer({
    doenetML,
    answers,
    answerName = "answer1",
    matrixInputName,
    originalEffectiveResponse,
}: {
    doenetML: string;
    answers: {
        entries: { latex: string; rowInd: number; colInd: number }[];
        credit: number;
        preAction?: {
            name: string;
            value: string;
            type: "math" | "text" | "boolean";
        };
        submissionPrevented?: boolean;
        overrideResponse: any;
        awardsUsed?: string[];
    }[];
    answerName?: string;
    matrixInputName?: string;
    originalEffectiveResponse: any;
}) {
    let currentResponse = originalEffectiveResponse;
    let submittedResponses: any[] = [];
    let submittedCredit = 0;
    let numSubmissions = 0;

    let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    const answerIdx = await resolvePathToNodeIdx(answerName);

    let stateVariables = await core.returnAllStateVariables(false, true);
    const matrixInputIdx = matrixInputName
        ? await resolvePathToNodeIdx(matrixInputName)
        : stateVariables[answerIdx].stateValues.inputChildren[0].componentIdx;

    if (!matrixInputIdx) {
        throw Error("Don't have matrixInput name");
    }

    expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
        submittedCredit,
    );
    expect(
        stateVariables[answerIdx].stateValues.currentResponses.map(
            (x: Expression) => x.tree,
        ),
    ).eqls([currentResponse]);
    expect(
        stateVariables[answerIdx].stateValues.submittedResponses.map(
            (x: Expression) => x.tree,
        ),
    ).eqls(submittedResponses);
    expect(stateVariables[matrixInputIdx].stateValues.value.tree).eqls(
        currentResponse,
    );

    for (let response of answers) {
        if (response.preAction) {
            const actionIdx = await resolvePathToNodeIdx(
                response.preAction.name,
            );
            if (response.preAction.type === "math") {
                await updateMathInputValue({
                    latex: response.preAction.value,
                    componentIdx: actionIdx,
                    core,
                });
            } else if (response.preAction.type === "text") {
                await updateTextInputValue({
                    text: response.preAction.value,
                    componentIdx: actionIdx,
                    core,
                });
            } else {
                await updateBooleanInputValue({
                    boolean: response.preAction.value === "true",
                    componentIdx: actionIdx,
                    core,
                });
            }
        }

        if (!response.submissionPrevented) {
            currentResponse = response.overrideResponse;
        }
        const credit = response.credit;

        // Type answers in

        for (let entry of response.entries) {
            await updateMatrixInputValue({
                latex: entry.latex,
                rowInd: entry.rowInd,
                colInd: entry.colInd,
                componentIdx: matrixInputIdx,
                stateVariables,
                core,
            });
        }

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
        );
        expect(
            stateVariables[answerIdx].stateValues.currentResponses.map(
                (x: Expression) => x.tree,
            ),
        ).eqls([currentResponse]);
        expect(
            stateVariables[answerIdx].stateValues.submittedResponses.map(
                (x: Expression) => x.tree,
            ),
        ).eqls(submittedResponses);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[matrixInputIdx].stateValues.value.tree).eqls(
            currentResponse,
        );
        if (response.awardsUsed) {
            const awardsUsed: number[] = [];
            for (const award of response.awardsUsed) {
                awardsUsed.push(await resolvePathToNodeIdx(award));
            }
            expect(
                stateVariables[answerIdx].stateValues.awardsUsedIfSubmit,
            ).eqls(awardsUsed);
        }

        // submit
        await submitAnswer({ componentIdx: answerIdx, core });
        if (!response.submissionPrevented) {
            submittedResponses = [currentResponse];
            numSubmissions++;
        }
        submittedCredit = credit;

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
            `Expected response ${currentResponse} to have credit ${submittedCredit}, got credit ${stateVariables[answerIdx].stateValues.creditAchieved}`,
        );
        expect(
            stateVariables[answerIdx].stateValues.currentResponses.map(
                (x: Expression) => x.tree,
            ),
        ).eqls([currentResponse]);
        expect(
            stateVariables[answerIdx].stateValues.submittedResponses.map(
                (x: Expression) => x.tree,
            ),
        ).eqls(submittedResponses);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(
            numSubmissions,
        );
        expect(stateVariables[matrixInputIdx].stateValues.value.tree).eqls(
            currentResponse,
        );
    }
}

async function test_action_answer({
    doenetML,
    answers,
    answerName = "answer1",
    originalEffectiveResponses,
}: {
    doenetML: string;
    answers: {
        actionArgs: any;
        actionName: string;
        actionComponentName: string;
        effectiveResponses: any[];
        credit: number;
        preAction?: {
            name: string;
            value: string;
            type: "math" | "text";
        };
    }[];
    answerName?: string;
    originalEffectiveResponses: any[];
}) {
    let currentResponses = originalEffectiveResponses;
    let submittedResponses: any[] = [];
    let submittedCredit = 0;

    let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    const answerIdx = await resolvePathToNodeIdx(answerName);

    let stateVariables = await core.returnAllStateVariables(false, true);

    expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
        submittedCredit,
    );
    expect(
        stateVariables[answerIdx].stateValues.currentResponses.map(
            (x: Expression) => x.tree,
        ),
    ).eqls(currentResponses);
    expect(
        stateVariables[answerIdx].stateValues.submittedResponses.map(
            (x: Expression) => x.tree,
        ),
    ).eqls(submittedResponses);

    for (let response of answers) {
        if (response.preAction) {
            const actionIdx = await resolvePathToNodeIdx(
                response.preAction.name,
            );
            if (response.preAction.type === "math") {
                await updateMathInputValue({
                    latex: response.preAction.value,
                    componentIdx: actionIdx,
                    core,
                });
            } else {
                await updateTextInputValue({
                    text: response.preAction.value,
                    componentIdx: actionIdx,
                    core,
                });
            }
        }

        currentResponses = response.effectiveResponses;
        const credit = response.credit;

        // do action for answer

        await core.requestAction({
            componentIdx: await resolvePathToNodeIdx(
                response.actionComponentName,
            ),
            actionName: response.actionName,
            args: response.actionArgs,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
        );
        expect(
            stateVariables[answerIdx].stateValues.currentResponses.map(
                (x: Expression) => x.tree,
            ),
        ).eqls(currentResponses);
        expect(
            stateVariables[answerIdx].stateValues.submittedResponses.map(
                (x: Expression) => x.tree,
            ),
        ).eqls(submittedResponses);
        // submit
        await submitAnswer({ componentIdx: answerIdx, core });
        submittedResponses = currentResponses;
        submittedCredit = credit;

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
            submittedCredit,
            `Expected response ${currentResponses} to have credit ${submittedCredit}, got credit ${stateVariables[answerIdx].stateValues.creditAchieved}`,
        );
        expect(
            stateVariables[answerIdx].stateValues.currentResponses.map(
                (x: Expression) => x.tree,
            ),
        ).eqls(currentResponses);
        expect(
            stateVariables[answerIdx].stateValues.submittedResponses.map(
                (x: Expression) => x.tree,
            ),
        ).eqls(submittedResponses);
    }
}

async function test_answer_multiple_inputs({
    doenetML,
    answers,
    answerName = "answer1",
    inputs,
    listResponse = false,
}: {
    doenetML: string;
    answers: {
        values: string[];
        credit: number;
        preAction?: {
            name: string;
            value: string;
            type: "math" | "text";
        };
        awardsUsed?: string[];
    }[];
    answerName?: string;
    inputs: { type: "math" | "number" | "text" | "boolean"; name?: string }[];
    /**
     * Whether the inputs' values are one response holding a list of them
     * (a list marked `isResponse`, ANSWERS-1.2), rather than one response each.
     */
    listResponse?: boolean;
}) {
    // the responses, one per input: of one response holding a list, its
    // entries
    function asResponses(responses: any[]) {
        if (!listResponse || responses.length === 0) {
            return responses;
        }
        expect(responses.length).eq(1);
        expect(Array.isArray(responses[0])).eq(true);
        return [...responses[0]];
    }

    let fromLatexBase = latexToMathFactory();
    let fromLatex = (x: string) => fromLatexBase(normalizeLatexString(x));
    let currentResponses = inputs.map((input) => {
        if (input.type === "math") {
            return "\uff3f";
        } else if (input.type === "number") {
            return NaN;
        } else if (input.type === "text") {
            return "";
        } else {
            return false;
        }
    });
    let submittedResponses: any[] = [];
    let submittedCredit = 0;

    let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    const answerIdx = await resolvePathToNodeIdx(answerName);

    let stateVariables = await core.returnAllStateVariables(false, true);
    let inputIndices: number[] = [];

    for (const [i, input] of inputs.entries()) {
        let cIdx = input.name
            ? await resolvePathToNodeIdx(input.name)
            : stateVariables[answerIdx].stateValues.inputChildren[i]
                  .componentIdx;

        if (!cIdx) {
            throw Error(`Don't have name for input ${i}.`);
        }

        inputIndices.push(cIdx);
    }

    function transformOutputValues(values: any[]) {
        return values.map((val, i) => {
            if (
                (inputs[i].type === "math" || inputs[i].type === "number") &&
                val.tree !== undefined
            ) {
                val = val.tree;
            }
            return val;
        });
    }

    function transformInputValues(values: any[]) {
        return values.map((val, i) => {
            if (inputs[i].type === "math") {
                val = fromLatex(val).tree;
            } else if (inputs[i].type === "number") {
                // A number input reports "not a number" as `NaN`, and so does
                // `evaluate_to_constant()` for the blank an empty entry parses
                // to. The `??` is belt and braces — it was load-bearing while
                // the engine declined with `null`. Translate it the way the
                // component does.
                val = fromLatex(val).evaluate_to_constant() ?? NaN;
            } else if (inputs[i].type === "boolean") {
                val = val === "true";
            }
            return val;
        });
    }

    expect(stateVariables[answerIdx].stateValues.creditAchieved).closeTo(
        submittedCredit,
        1e-14,
    );
    expect(
        asResponses(stateVariables[answerIdx].stateValues.currentResponses).map(
            (x: Expression, i: number) =>
                inputs[i].type === "math" ? x.tree : x,
        ),
    ).eqls(currentResponses);
    expect(
        asResponses(
            stateVariables[answerIdx].stateValues.submittedResponses,
        ).map((x: Expression, i: number) =>
            inputs[i].type === "math" ? x.tree : x,
        ),
    ).eqls(submittedResponses);
    if (inputs.every((x) => x.type !== "number")) {
        expect(
            transformOutputValues(
                inputIndices.map(
                    (cIdx) => stateVariables[cIdx].stateValues.value,
                ),
            ),
        ).eqls(currentResponses);
    }

    for (let response of answers) {
        if (response.preAction) {
            const actionIdx = await resolvePathToNodeIdx(
                response.preAction.name,
            );
            if (response.preAction.type === "math") {
                await updateMathInputValue({
                    latex: response.preAction.value,
                    componentIdx: actionIdx,
                    core,
                });
            } else {
                await updateTextInputValue({
                    text: response.preAction.value,
                    componentIdx: actionIdx,
                    core,
                });
            }
        }

        const values = response.values;

        currentResponses = transformInputValues(values);
        const credit = response.credit;

        // Type answers in

        for (let [ind, input] of inputs.entries()) {
            if (input.type === "math" || input.type === "number") {
                await updateMathInputValue({
                    latex: values[ind],
                    componentIdx: inputIndices[ind],
                    core,
                });
            } else if (input.type === "text") {
                await updateTextInputValue({
                    text: values[ind],
                    componentIdx: inputIndices[ind],
                    core,
                });
            } else {
                await updateBooleanInputValue({
                    boolean: values[ind] === "true",
                    componentIdx: inputIndices[ind],
                    core,
                });
            }
        }

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[answerIdx].stateValues.creditAchieved).closeTo(
            submittedCredit,
            1e-14,
        );
        expect(
            transformOutputValues(
                asResponses(
                    stateVariables[answerIdx].stateValues.currentResponses,
                ),
            ),
        ).eqls(currentResponses);
        expect(
            transformOutputValues(
                asResponses(
                    stateVariables[answerIdx].stateValues.submittedResponses,
                ),
            ),
        ).eqls(submittedResponses);

        if (response.awardsUsed) {
            if (response.awardsUsed) {
                const awardsUsed: number[] = [];
                for (const award of response.awardsUsed) {
                    awardsUsed.push(await resolvePathToNodeIdx(award));
                }
                expect(
                    stateVariables[answerIdx].stateValues.awardsUsedIfSubmit,
                ).eqls(awardsUsed);
            }
        }

        // submit
        await submitAnswer({ componentIdx: answerIdx, core });
        submittedResponses = currentResponses;
        submittedCredit = credit;

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).closeTo(
            submittedCredit,
            1e-14,
            `Expected response ${currentResponses} to have credit ${submittedCredit}, got credit ${stateVariables[answerIdx].stateValues.creditAchieved}`,
        );
        expect(
            transformOutputValues(
                asResponses(
                    stateVariables[answerIdx].stateValues.currentResponses,
                ),
            ),
        ).eqls(currentResponses);
        expect(
            transformOutputValues(
                asResponses(
                    stateVariables[answerIdx].stateValues.submittedResponses,
                ),
            ),
        ).eqls(submittedResponses);
    }
}

describe("Answer tag tests @group4", async () => {
    it("answer sugar from one string", { tags: ["internal"] }, async () => {
        const doenetML = `<answer name="answer1">x+y</answer>`;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });
    });

    it("answer sugar from one macro", { tags: ["internal"] }, async () => {
        const doenetML = `
    <math name="xy" hide>x+y</math>
    <answer name="answer1">$xy</answer>`;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });
    });

    it("answer sugar from one math", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><math>x+y</math></answer>
  `;
        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });
    });

    it("answer sugar from one m", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><m>x+y</m></answer>
  `;
        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });
    });

    it(
        "answer sugar from one macro of an m",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <m name="xy" hide>x+y</m>
    <answer name="answer1">$xy</answer>`;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x+y", credit: 1 },
                    { latex: "x", credit: 0 },
                ],
            });
        },
    );

    it("answer sugar from one me", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><me>x+y</me></answer>
  `;
        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });
    });

    it(
        "answer sugar from one macro of an me",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <me name="xy" hide>x+y</me>
    <answer name="answer1">$xy</answer>`;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x+y", credit: 1 },
                    { latex: "x", credit: 0 },
                ],
            });
        },
    );

    it(
        "answer sugar from macros and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <setup><math name="x">x</math><math name="y">y</math></setup>
    <answer name="answer1"><math>$x+$y</math></answer>
  `;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x+y", credit: 1 },
                    { latex: "x", credit: 0 },
                ],
            });
        },
    );

    it(
        "answer sugar from maths and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1"><math>x</math>+<math>y</math></answer>
  `;
            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x+y", credit: 1 },
                    { latex: "x", credit: 0 },
                ],
            });
        },
    );

    it(
        "answer sugar from math, macro, and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <setup><math name="y">y</math></setup>
    <answer name="answer1"><math>x</math>+$y</answer>
  `;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x+y", credit: 1 },
                    { latex: "x", credit: 0 },
                ],
            });
        },
    );

    it(
        "answer sugar from one string, set to text",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
        <answer name="answer1" type="text">hello there</answer>
        `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer sugar from one string, set to text, expanded",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1" type="text" expanded>hello there</answer>
  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer sugar from one macro, set to text",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <text name='h'>hello there</text>
    <answer name="answer1" type="text">$h</answer>
  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it("answer sugar from one text", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><text>hello there</text></answer>
  `;

        await test_text_answer({
            doenetML,
            answers: [
                { text: " hello there ", credit: 1 },
                { text: "hellothere", credit: 0 },
                { text: "hello  there", credit: 1 },
            ],
        });
    });

    it(
        "answer sugar from text with copySource",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <text name='h'>hello there</text>
    <answer name="answer1"><text extend="$h" /></answer>
  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer sugar from macro and string, set to text",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <setup><text name="h">hello</text></setup>
    <answer name="answer1" type="text">$h there</answer>
  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer sugar from text and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1"><text>hello</text> there</answer>
  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer sugar from macros and string, does not ignore blank string, set to text",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <setup><text name="h">hello</text><text name="t">there</text></setup>
    <answer name="answer1" type="text">$h $t</answer>
  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer sugar from macro, text, and string, does not ignore blank string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <setup><text name="h">hello</text></setup>
    <answer name="answer1">$h <text>there</text></answer>
  `;
            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    // test for bug where submitted response was not initially text
    // when had only one copy of referring to all submitted responses
    it(
        "answer sugar from one string, set to text, copy all responses",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1" type="text">hello there</answer>
    Submitted responses: <text extend="$answer1.submittedResponses" name="sr1" />
  `;

            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let textInputName =
                stateVariables[await resolvePathToNodeIdx("answer1")]
                    .stateValues.inputChildren[0].componentIdx;

            await updateTextInputValue({
                text: " hello there ",
                componentIdx: textInputName,
                core,
            });

            // submit
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("answer1"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("sr1")].stateValues
                    .value,
            ).eq(" hello there ");

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer sugar from one string, set to boolean",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1" type="boolean">true</answer>
  `;

            await test_boolean_answer({
                doenetML,
                answers: [
                    { boolean: true, credit: 1 },
                    { boolean: false, credit: 0 },
                ],
            });
        },
    );

    it(
        "answer sugar from one string, set to boolean 2",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1" type="boolean">not false</answer>
  `;

            await test_boolean_answer({
                doenetML,
                answers: [
                    { boolean: true, credit: 1 },
                    { boolean: false, credit: 0 },
                ],
            });
        },
    );

    it("answer sugar from one boolean", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><boolean>true</boolean></answer>
  `;

        await test_boolean_answer({
            doenetML,
            answers: [
                { boolean: true, credit: 1 },
                { boolean: false, credit: 0 },
            ],
        });
    });

    it(
        "answer sugar from macro and string, set to boolean",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <boolean hide name="b">false</boolean>
    <answer name="answer1" type="boolean">not $b</answer>
  `;

            await test_boolean_answer({
                doenetML,
                answers: [
                    { boolean: true, credit: 1 },
                    { boolean: false, credit: 0 },
                ],
            });
        },
    );

    it(
        "answer sugar from boolean and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1">not <boolean>false</boolean></answer>
  `;

            await test_boolean_answer({
                doenetML,
                answers: [
                    { boolean: true, credit: 1 },
                    { boolean: false, credit: 0 },
                ],
            });
        },
    );

    it(
        "warning for sugar with invalid type",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <p><answer type="bad" name="answer1"><shortDescription>bad type</shortDescription>x</answer></p>
  `,
            });

            const diagnosticsByType = getDiagnosticsByType(core);

            expect(diagnosticsByType.errors.length).eq(0);
            expect(diagnosticsByType.warnings.length).eq(1);

            expect(diagnosticsByType.warnings[0].message).contain(
                "Invalid type for answer: bad",
            );
            // at the `type` attribute (D67 decision 5)
            expect(diagnosticsByType.warnings[0].position.start.line).eq(2);
            expect(diagnosticsByType.warnings[0].position.start.column).eq(14);
            expect(diagnosticsByType.warnings[0].position.end.line).eq(2);
            expect(diagnosticsByType.warnings[0].position.end.column).eq(24);

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let mathInputIdx =
                stateVariables[await resolvePathToNodeIdx("answer1")]
                    .stateValues.inputChildren[0].componentIdx;

            await updateMathInputValue({
                latex: "x",
                componentIdx: mathInputIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("answer1"),
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("answer1")]
                    .stateValues.creditAchieved,
            ).eq(1);
        },
    );

    it(
        "warning for award depending on submitted response",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `
    <answer name="ans">
        <mathInput><shortDescription>Enter answer</shortDescription></mathInput>
        <award><when>$ans</when></award>
    </answer>`,
                `
    <answer name="ans">
        <mathInput><shortDescription>Enter answer</shortDescription></mathInput>
        <award><when>$ans.submittedResponse=5</when></award>
    </answer>`,
                `
    <answer name="ans">
        <mathInput><shortDescription>Enter answer</shortDescription></mathInput>
        <award><when>$ans.submittedResponses=5</when></award>
    </answer>`,
            ];

            async function check_award_based_on_submitted_response(
                core: PublicDoenetMLCore,
                resolvePathToNodeIdx: ResolvePathToNodeIdx,
                eventually_correct = true,
            ) {
                let diagnosticsByType = getDiagnosticsByType(core);

                expect(diagnosticsByType.errors.length).eq(0);
                expect(diagnosticsByType.warnings.length).eq(1);

                expect(diagnosticsByType.warnings[0].message).contain(
                    "An award for this answer is based on the answer tag's own submitted response",
                );
                expect(diagnosticsByType.warnings[0].position.start.line).eq(2);
                expect(diagnosticsByType.warnings[0].position.start.column).eq(
                    5,
                );
                expect(diagnosticsByType.warnings[0].position.end.line).eq(5);
                expect(diagnosticsByType.warnings[0].position.end.column).eq(
                    14,
                );

                let stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                let mathInputIdx =
                    stateVariables[await resolvePathToNodeIdx("ans")]
                        .stateValues.inputChildren[0].componentIdx;

                // have to submit the correct answer twice before it is marked correct
                await updateMathInputValue({
                    latex: "5",
                    componentIdx: mathInputIdx,
                    core,
                });
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("ans"),
                    core,
                });
                stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                // answer is not correct because the submitted response was initially blank
                expect(
                    stateVariables[await resolvePathToNodeIdx("ans")]
                        .stateValues.creditAchieved,
                ).eq(0);
                // justSubmitted becomes false at the criteria (based on submitted response)
                // change when the answer is submitted
                expect(
                    stateVariables[await resolvePathToNodeIdx("ans")]
                        .stateValues.justSubmitted,
                ).eq(false);

                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("ans"),
                    core,
                });
                stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                // if `eventually correct` is set to `true`, then
                // the second time, the answer is marked correct and justSubmitted stays true
                // because the submitted response starts off correct and doesn't change
                expect(
                    stateVariables[await resolvePathToNodeIdx("ans")]
                        .stateValues.creditAchieved,
                ).eq(eventually_correct ? 1 : 0);
                expect(
                    stateVariables[await resolvePathToNodeIdx("ans")]
                        .stateValues.justSubmitted,
                ).eq(true);
            }

            for (let doenetML of doenetMLs) {
                let { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                await check_award_based_on_submitted_response(
                    core,
                    resolvePathToNodeIdx,
                );
            }

            // a field of the record, reached by the input's name (ANSWERS-1.2)
            let doenetML = `
    <answer name="ans">
        <mathInput name="mi"><shortDescription>Enter answer</shortDescription></mathInput>
        <award><when>$ans.submittedResponses.mi=5</when></award>
    </answer>`;

            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            await check_award_based_on_submitted_response(
                core,
                resolvePathToNodeIdx,
            );
        },
    );

    // The answer reads every value written in its awards to find its
    // responses, so an award reading them is a cycle, found at load
    // (Doenet/DoenetML#2515): an error at the reference, and the rest renders.
    it("award depending on current response is an error at load", async () => {
        const doenetMLs = [
            `<answer name="ans"><mathInput /><award><when>$ans.currentResponse=5</when></award></answer>`,
            `<answer name="ans"><mathInput /><award><when>$ans.currentResponses=5</when></award></answer>`,
            `<answer name="ans"><mathInput name="mi" /><award><when>$ans.currentResponses.mi=5</when></award></answer>`,
        ];

        for (let doenetML of doenetMLs) {
            const { core } = await createTestCore({ doenetML });
            const errors = getDiagnosticsByType(core).errors;
            expect(errors.map((error) => error.code)).eqls(["doenet-e0005"]);
        }

        // a positional name is retired (ANSWERS-1.2): an error at load, before any
        // cycle
        for (const name of ["currentResponse1", "currentResponse2"]) {
            const { core } = await createTestCore({
                doenetML: `<answer name="ans"><mathInput /><award><when>$ans.${name}=5</when></award></answer>`,
            });
            const errors = getDiagnosticsByType(core).errors;
            expect(errors.map((error) => error.code)).eqls(["doenet-e0102"]);
        }
    });

    it("answer award with math", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><award><math>x+y</math></award></answer>
  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });
    });

    it("answer award with sugared string", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><award>x+y</award></answer>
  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });
    });

    it("answer award with sugared macro", { tags: ["internal"] }, async () => {
        const doenetML = `
    <math name="xy" hide>x+y</math>
    <answer name="answer1"><award>$xy</award></answer>
  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });
    });

    it(
        "answer award with sugared macros and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <setup><math name="x">x</math><math name="y">y</math></setup>
    <answer name="answer1"><award>$x+$y</award></answer>
  `;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x+y", credit: 1 },
                    { latex: "x", credit: 0 },
                ],
            });
        },
    );

    it(
        "answer award with sugared macro, math, and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <setup><math name="x">x</math></setup>
    <answer name="answer1"><award>$x+<math>y</math></award></answer>
  `;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x+y", credit: 1 },
                    { latex: "x", credit: 0 },
                ],
            });
        },
    );

    it(
        "answer award with math, initially unresolved",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1"><award><math>x+y-3+$n</math></award></answer>


    <number extend="$n3" name="n2" />
    <math extend="$num1" name="n" />
    <math name="num1">$n2+$num2</math>
    <math name="num2">$n3+$num3</math>
    <number extend="$num3" name="n3" />
    <number name="num3">1</number>

  `;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x+y", credit: 1 },
                    { latex: "x", credit: 0 },
                ],
            });
        },
    );

    it("answer sugar from mathList", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1" matchPartial><mathList>x+y z</mathList></answer>

  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y, z", credit: 1 },
                { latex: "x, z", credit: 0.5 },
                { latex: "x", credit: 0 },
                { latex: "z", credit: 0.5 },
                { latex: "z, x+y", credit: 0.5 },
                { latex: "abc, x+y", credit: 0.5 },
            ],
        });
    });

    it("answer award with mathList", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1" matchPartial><award><mathList>x+y z</mathList></award></answer>

  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y, z", credit: 1 },
                { latex: "x, z", credit: 0.5 },
                { latex: "x", credit: 0 },
                { latex: "z", credit: 0.5 },
                { latex: "z, x+y", credit: 0.5 },
                { latex: "abc, x+y", credit: 0.5 },
            ],
        });
    });

    it("answer from mathList", async () => {
        const doenetML = `
    <mathInput name="mi1" /> <mathInput name="mi2" />
    <answer matchPartial name="answer1"><award><when>
      <mathList isResponse>$mi1 $mi2</mathList> = <mathList>x+y z</mathList>
    </when></award></answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["x+y", "z"], credit: 1 },
                { values: ["x", "z"], credit: 0.5 },
                { values: ["x", ""], credit: 0 },
                { values: ["z", ""], credit: 0.5 },
                { values: ["", "z"], credit: 0.5 },
                { values: ["", "x"], credit: 0 },
                { values: ["", "x+y"], credit: 0.5 },
                { values: ["x+y", ""], credit: 0.5 },
                { values: ["z", "x+y"], credit: 0.5 },
            ],
            inputs: [
                { type: "math", name: "mi1" },
                { type: "math", name: "mi2" },
            ],
            listResponse: true,
        });
    });

    it("answer from mathList, no response indicated", async () => {
        const doenetML = `
    <mathInput name="mi1" /> <mathInput name="mi2" />
    <answer matchPartial name="answer1"><award><when>
      <mathList>$mi1 $mi2</mathList> = <mathList>x+y z</mathList>
    </when></award></answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["x+y", "z"], credit: 1 },
                { values: ["x", "z"], credit: 0.5 },
                { values: ["x", ""], credit: 0 },
                { values: ["z", ""], credit: 0.5 },
                { values: ["", "z"], credit: 0.5 },
                { values: ["", "x"], credit: 0 },
                { values: ["", "x+y"], credit: 0.5 },
                { values: ["x+y", ""], credit: 0.5 },
                { values: ["z", "x+y"], credit: 0.5 },
            ],
            inputs: [
                { type: "math", name: "mi1" },
                { type: "math", name: "mi2" },
            ],
        });
    });

    it("answer sugar from numberList", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1" matchPartial><numberList>1 2</numberList></answer>

  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "1,2", credit: 1 },
                { latex: "31,2", credit: 0.5 },
                { latex: "31", credit: 0 },
                { latex: "1", credit: 0.5 },
                { latex: "2, 1", credit: 0.5 },
            ],
        });
    });

    it("answer award with numberList", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1" matchPartial><award><numberList>1 2</numberList></award></answer>

  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "1,2", credit: 1 },
                { latex: "31,2", credit: 0.5 },
                { latex: "31", credit: 0 },
                { latex: "1", credit: 0.5 },
                { latex: "2, 1", credit: 0.5 },
            ],
        });
    });

    it("answer from numberList", async () => {
        const doenetML = `
    <mathInput name="mi1" /> <mathInput name="mi2" />
    <answer matchPartial name="answer1"><award><when>
      <numberList isResponse>$mi1 $mi2</numberList> = <numberList>1 2</numberList>
    </when></award></answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["1", "2"], credit: 1 },
                { values: ["3", "2"], credit: 0.5 },
                { values: ["3", ""], credit: 0 },
                { values: ["2", ""], credit: 0.5 },
                { values: ["", "2"], credit: 0.5 },
                { values: ["", "3"], credit: 0 },
                { values: ["", "1"], credit: 0.5 },
                { values: ["1", ""], credit: 0.5 },
                { values: ["2", "1"], credit: 0.5 },
            ],
            inputs: [
                { type: "number", name: "mi1" },
                { type: "number", name: "mi2" },
            ],
            listResponse: true,
        });
    });

    it("answer from numberList, no response indicated", async () => {
        const doenetML = `
    <mathInput name="mi1" /> <mathInput name="mi2" />
    <answer matchPartial name="answer1"><award><when>
      <numberList>$mi1 $mi2</numberList> = <numberList>1 2</numberList>
    </when></award></answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["1", "2"], credit: 1 },
                { values: ["3", "2"], credit: 0.5 },
                { values: ["3", ""], credit: 0 },
                { values: ["2", ""], credit: 0.5 },
                { values: ["", "2"], credit: 0.5 },
                { values: ["", "3"], credit: 0 },
                { values: ["", "1"], credit: 0.5 },
                { values: ["1", ""], credit: 0.5 },
                { values: ["2", "1"], credit: 0.5 },
            ],
            inputs: [
                { type: "math", name: "mi1" },
                { type: "math", name: "mi2" },
            ],
        });
    });

    it("answer award with text", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><award><text>  hello there </text></award></answer>

  `;

        await test_text_answer({
            doenetML,
            answers: [
                { text: " hello there ", credit: 1 },
                { text: "hellothere", credit: 0 },
                { text: "hello  there", credit: 1 },
            ],
        });
    });

    it(
        "answer set to text, award with text",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1" type="text"><award><text>  hello there </text></award></answer>

  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer set to text, award with sugared string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1" type="text"><award>  hello there </award></answer>

  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer set to text, award with sugared macro and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <setup><text name="h">hello</text></setup>
    <answer name="answer1" type="text"><award>$h there</award></answer>

  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer award with text and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1"><award><text>hello</text> there</award></answer>

  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer award with text, macro, and string, does not ignore blank string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <setup><text name="h">hello</text></setup>
    <answer name="answer1"><award>$h <text>there</text></award></answer>

  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it(
        "answer award with text, initially unresolved",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1"><award><text>$n</text></award></answer>

    <text extend="$n3" name="n2"/>
    <text extend="$text1" name="n"/>
    <text name="text1">$n2 $text2</text>
    <text name="text2">$n4</text>
    <text extend="$text3" name="n3"/>
    <text name="text3">hello</text>
    <text extend="$text4" name="n4"/>
    <text name="text4">there</text>
  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "hellothere", credit: 0 },
                    { text: "hello  there", credit: 1 },
                ],
            });
        },
    );

    it("answer sugar from textList", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1" matchPartial><textList>  hello there </textList></answer>

  `;

        await test_text_answer({
            doenetML,
            answers: [
                { text: " hello  , there ", credit: 1 },
                { text: "hello,then", credit: 0.5 },
                { text: "hello there", credit: 0 },
                { text: "there", credit: 0.5 },
            ],
        });
    });

    it("answer award with textList", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><award matchPartial><textList>  hello there </textList></award></answer>

  `;

        await test_text_answer({
            doenetML,
            answers: [
                { text: " hello  , there ", credit: 1 },
                { text: "hello,then", credit: 0.5 },
                { text: "hello there", credit: 0 },
                { text: "there", credit: 0.5 },
            ],
        });
    });

    it("answer from textList", async () => {
        const doenetML = `
    <textInput name="ti1" /> <textInput name="ti2" />
    <answer name="answer1"><award matchPartial><when>
      <textList isResponse>$ti1 $ti2</textList>=<textList>  hello there </textList>
    </when></award></answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: [" hello  ", " there "], credit: 1 },
                { values: ["hello", "then"], credit: 0.5 },
                { values: ["hello,there", ""], credit: 0 },
                { values: ["there", ""], credit: 0.5 },
            ],
            inputs: [
                { type: "text", name: "ti1" },
                { type: "text", name: "ti2" },
            ],
            listResponse: true,
        });
    });

    it("answer from textList, no response indicated", async () => {
        const doenetML = `
    <textInput name="ti1" /> <textInput name="ti2" />
    <answer name="answer1"><award matchPartial><when>
      <textList>$ti1 $ti2</textList>=<textList>  hello there </textList>
    </when></award></answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: [" hello  ", " there "], credit: 1 },
                { values: ["hello", "then"], credit: 0.5 },
                { values: ["hello,there", ""], credit: 0 },
                { values: ["there", ""], credit: 0.5 },
            ],
            inputs: [
                { type: "text", name: "ti1" },
                { type: "text", name: "ti2" },
            ],
        });
    });

    it("answer award with boolean", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><award><boolean>true</boolean></award></answer>
  `;

        await test_boolean_answer({
            doenetML,
            answers: [
                { boolean: true, credit: 1 },
                { boolean: false, credit: 0 },
            ],
        });
    });

    it(
        "answer set to boolean, award with boolean",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1" type="boolean"><award><boolean>true</boolean></award></answer>
  `;

            await test_boolean_answer({
                doenetML,
                answers: [
                    { boolean: true, credit: 1 },
                    { boolean: false, credit: 0 },
                ],
            });
        },
    );

    it(
        "answer set to boolean, award with sugared macro and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <boolean hide name="b">false</boolean>
    <answer name="answer1" type="boolean"><award>not $b</award></answer>
  `;

            await test_boolean_answer({
                doenetML,
                answers: [
                    { boolean: true, credit: 1 },
                    { boolean: false, credit: 0 },
                ],
            });
        },
    );

    it(
        "answer set to boolean, award with sugared string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1" type="boolean"><award>not false</award></answer>
  `;

            await test_boolean_answer({
                doenetML,
                answers: [
                    { boolean: true, credit: 1 },
                    { boolean: false, credit: 0 },
                ],
            });
        },
    );

    it(
        "answer award with sugared boolean and string",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <boolean hide name="b">false</boolean>
    <answer name="answer1" type="boolean"><award>not <boolean>false</boolean></award></answer>
  `;

            await test_boolean_answer({
                doenetML,
                answers: [
                    { boolean: true, credit: 1 },
                    { boolean: false, credit: 0 },
                ],
            });
        },
    );

    it("answer from booleanList", async () => {
        const doenetML = `
    <booleanInput name="bi1" /> <booleanInput name="bi2" />
    <answer name="answer1"><award matchPartial matchByExactPositions><when>
      <booleanList isResponse>$bi1 $bi2</booleanList>=<booleanList>  false true </booleanList>
    </when></award></answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["false", "true"], credit: 1 },
                { values: ["false", "false"], credit: 0.5 },
                { values: ["true", "false"], credit: 0 },
                { values: ["true", "true"], credit: 0.5 },
            ],
            inputs: [
                { type: "boolean", name: "bi1" },
                { type: "boolean", name: "bi2" },
            ],
            listResponse: true,
        });
    });

    it("answer from booleanList, no response indicated", async () => {
        const doenetML = `
    <booleanInput name="bi1" /> <booleanInput name="bi2" />
    <answer name="answer1"><award matchPartial matchByExactPositions><when>
      <booleanList>$bi1 $bi2</booleanList>=<booleanList>  false true </booleanList>
    </when></award></answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["false", "true"], credit: 1 },
                { values: ["false", "false"], credit: 0.5 },
                { values: ["true", "false"], credit: 0 },
                { values: ["true", "true"], credit: 0.5 },
            ],
            inputs: [
                { type: "boolean", name: "bi1" },
                { type: "boolean", name: "bi2" },
            ],
        });
    });

    it("answer with multiple booleans", async () => {
        const doenetML = `

    <booleanInput name="bi1" /> <booleanInput name="bi2" />
    <boolean hide name="b">false</boolean>
    <answer name="answer1"><award><when>
        <boolean extend="$bi1" isResponse /> = not $b and <boolean extend="$bi2" isResponse />=$b
    </when></award></answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["true", "false"], credit: 1 },
                { values: ["false", "true"], credit: 0 },
                { values: ["false", "false"], credit: 0 },
                { values: ["true", "true"], credit: 0 },
            ],
            inputs: [
                { type: "boolean", name: "bi1" },
                { type: "boolean", name: "bi2" },
            ],
        });
    });

    it("answer multiple shortcut awards", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><award><math>x+y</math></award><award credit="0.5"><math>x</math></award></answer>
  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+y", credit: 1 },
                { latex: "x", credit: 0.5 },
                { latex: "y", credit: 0 },
            ],
        });
    });

    it(
        "answer multiple shortcut awards, initially unresolved",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1"><award><math>$rightAnswer</math></award><award credit="0.5"><math>x-3+$n</math></award></answer>

    <math name="rightAnswer">x+y-3+$n</math>
    <number extend="$n3" name="n2" />
    <math extend="$num1" name="n" />
    <math name="num1">$n2+$num2</math>
    <math name="num2">$n3+$num3</math>
    <number extend="$num3" name="n3" />
    <number name="num3">1</number>
  `;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x+y", credit: 1 },
                    { latex: "x", credit: 0.5 },
                    { latex: "y", credit: 0 },
                ],
            });
        },
    );

    it("answer multiple text awards", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="answer1"><award><text>hello there</text></award><award credit="0.5"><text>bye</text></award></answer>

  `;

        await test_text_answer({
            doenetML,
            answers: [
                { text: " hello there ", credit: 1 },
                { text: "bye", credit: 0.5 },
                { text: "y", credit: 0 },
            ],
        });
    });

    it(
        "answer multiple awards, set to text",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1" type="text"><award><text>hello there</text></award><award credit="0.5"><text>bye</text></award></answer>

  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "bye", credit: 0.5 },
                    { text: "y", credit: 0 },
                ],
            });
        },
    );

    it(
        "answer multiple string awards, set to text",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="answer1" type="text"><award>hello there</award><award credit="0.5">bye</award></answer>

  `;

            await test_text_answer({
                doenetML,
                answers: [
                    { text: " hello there ", credit: 1 },
                    { text: "bye", credit: 0.5 },
                    { text: "y", credit: 0 },
                ],
            });
        },
    );

    it("full answer tag", async () => {
        const doenetML = `
  Enter values that sum to <m>3x</m>: <mathInput name="mi1"/> <mathInput name="mi2"/>
  <answer name="answer1">
    <award><when><math><math extend="$mi1" isResponse />+<math extend="$mi2" isResponse /></math> = <math>3x</math></when></award>
    <award credit="0.5"><when><math>$mi1+$mi2</math> = <math>3</math></when></award>
  </answer>
  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["x+y", "2x-y"], credit: 1 },
                { values: ["x", "3-x"], credit: 0.5 },
                { values: ["y", "3-x"], credit: 0 },
            ],
            inputs: [
                { type: "math", name: "mi1" },
                { type: "math", name: "mi2" },
            ],
        });
    });

    it(
        "full answer tag, two inputs inside answer, shorter form",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
  Enter values that sum to <m>3x</m>:
  <answer name="answer1">
    <mathInput name="mi1"/> <mathInput name="mi2"/>
    <award><when>$mi1+$mi2 = 3x</when></award>
    <award credit="0.5"><when>$mi1+$mi2 = 3</when></award>
  </answer>
  `;

            await test_answer_multiple_inputs({
                doenetML,
                answers: [
                    { values: ["x+y", "2x-y"], credit: 1 },
                    { values: ["x", "3-x"], credit: 0.5 },
                    { values: ["y", "3-x"], credit: 0 },
                ],
                inputs: [{ type: "math" }, { type: "math" }],
            });
        },
    );

    it("full answer tag, copied in awards, shorter form", async () => {
        const doenetML = `
<setup>
    <award name="aw1" referencesAreResponses="$mi1 $mi2"><when>$mi1+$mi2 = 3x</when></award>
    <award name="aw2" credit="0.5"><when>$mi1+$mi2 = 3</when></award>
</setup>
Enter values that sum to <m>3x</m>:
<mathInput name="mi1" /> <mathInput name="mi2"/>
<answer name="answer1">
    <award copy="$aw1" />
    <award copy="$aw2" />
</answer>
  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["x+y", "2x-y"], credit: 1 },
                { values: ["x", "3-x"], credit: 0.5 },
                { values: ["y", "3-x"], credit: 0 },
            ],
            inputs: [
                { type: "math", name: "mi1" },
                { type: "math", name: "mi2" },
            ],
        });
    });

    it("full answer tag, text inputs", async () => {
        const doenetML = `
  >Enter rain and snow in either order: <textInput name="ti1"/> <textInput name="ti2"/>
  <answer name="answer1">
    <award><when><text><text extend="$ti1" isResponse /> <text extend="$ti2" isResponse /></text> = <text>rain snow</text></when></award>
    <award><when><text>$ti1 $ti2</text> = <text>snow rain</text></when></award>
    <award credit="0.5"><when>$ti1 = rain</when></award>
    <award credit="0.5"><when>$ti1 = snow</when></award>
    <award credit="0.5"><when>$ti2 = rain</when></award>
    <award credit="0.5"><when>$ti2 = snow</when></award>
  </answer>
  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["rain", "snow"], credit: 1 },
                { values: ["rain", "rain"], credit: 0.5 },
                { values: ["snow", "rain"], credit: 1 },
                { values: ["snow", "snow"], credit: 0.5 },
                { values: ["fog", "hail"], credit: 0 },
            ],
            inputs: [
                { type: "text", name: "ti1" },
                { type: "text", name: "ti2" },
            ],
        });
    });

    it("answer inequalities", { tags: ["internal"] }, async () => {
        const doenetML = `
Enter enter number larger than 5 or less than 2: 
<answer name="answer1">
    <mathInput name="m" />
    <award><when>$m > 5</when></award>
    <award><when>$m < <math>2</math></when></award>
</answer>
  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "6", credit: 1 },
                { latex: "5", credit: 0 },
                { latex: "-3", credit: 1 },
                { latex: "5xy-5xy+9", credit: 1 },
            ],
        });
    });

    it("answer extended inequalities", { tags: ["internal"] }, async () => {
        // Number between -1 and 1, inclusive
        let doenetML = `
<answer name="answer1">
    <mathInput name="m" />
    <award><when>-1 <= $m <= 1 </when></award>
</answer>
  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "1", credit: 1 },
                { latex: "-1", credit: 1 },
                { latex: "0.5", credit: 1 },
                { latex: "1.1", credit: 0 },
                { latex: "-2", credit: 0 },
                { latex: "x-x", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });

        // Number between -1 and 1, exclusive
        doenetML = `
             <answer name="answer1">
                 <mathInput name="m" />
                 <award><when>-1 < $m < 1 </when></award>
             </answer>
               `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "1", credit: 0 },
                { latex: "-1", credit: 0 },
                { latex: "0.5", credit: 1 },
                { latex: "0.99", credit: 1 },
                { latex: "-2", credit: 0 },
                { latex: "x-x", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });

        // Number between -1 and 1, as greater than
        doenetML = `
             <answer name="answer1">
                 <mathInput name="m" />
                 <award><when>1 > $m >= -1 </when></award>
             </answer>
               `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "1", credit: 0 },
                { latex: "-1", credit: 1 },
                { latex: "0.5", credit: 1 },
                { latex: "0.99", credit: 1 },
                { latex: "-2", credit: 0 },
                { latex: "x-x", credit: 1 },
                { latex: "x", credit: 0 },
            ],
        });
    });

    it("compound logic", async () => {
        const doenetML = `
Enter enter number larger than 5 or less than 2: 
  <mathInput name="mi1"/> <mathInput name="mi2"/> <mathInput name="mi3"/>

<answer name="answer1">
    <award><when>
      ((<math extend="$mi1" isResponse /> = x
      and <math extend="$mi2" isResponse /> != $mi1)
      or
      ($mi1 = <math>y</math>
      and $mi2 != z
      and $mi2 != q))
      and <math extend="$mi3" isResponse /> > 5
   </when></award>
  </answer>
  `;

        await test_answer_multiple_inputs({
            doenetML,
            answers: [
                { values: ["x", "z", "6"], credit: 1 },
                { values: ["x", "x", "6"], credit: 0 },
                { values: ["x", "z", "5"], credit: 0 },
                { values: ["y", "y", "7"], credit: 1 },
                { values: ["y", "z", "7"], credit: 0 },
                { values: ["y", "q", "7"], credit: 0 },
                { values: ["y", "y^2", "7"], credit: 1 },
                { values: ["y", "y", "a"], credit: 0 },
            ],
            inputs: [
                { type: "math", name: "mi1" },
                { type: "math", name: "mi2" },
                { type: "math", name: "mi3" },
            ],
        });
    });

    it("answer inside repeat", { tags: ["internal"] }, async () => {
        const doenetML = `
    <repeat name="r" for="1 2 3" valueName="n">
        <p>Enter <m>x^$n</m>: <answer name="answer1"><award><math>x^$n</math></award></answer></p>
    </repeat>
  `;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x", credit: 1 },
                { latex: "u", credit: 0 },
            ],
            answerName: "r[1].answer1",
        });

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x^2", credit: 1 },
                { latex: "v", credit: 0 },
            ],
            answerName: "r[2].answer1",
        });

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x^3", credit: 1 },
                { latex: "w", credit: 0 },
            ],
            answerName: "r[3].answer1",
        });
    });

    it("answer with shuffled choiceInput", { tags: ["internal"] }, async () => {
        const doenetML = `
The animal is a <answer name="answer1">
<choiceInput shuffleOrder>
    <choice credit="0.5">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</choiceInput>
</answer>
  `;

        await test_choice_answer({
            doenetML,
            answers: [
                { choices: ["dog"], credit: 1 },
                { choices: ["monkey"], credit: 0 },
                { choices: ["cat"], credit: 0.5 },
            ],
        });
    });

    it(
        "answer with shuffled sugared choices",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1" shuffleOrder>
    <choice credit="0.5">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["cat"], credit: 0.5 },
                ],
            });
        },
    );

    it(
        "answer with shuffled sugared choices, preserve last choice",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1" shuffleOrder preserveLastChoice>
    <choice credit="0.5">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["cat"], credit: 0.5 },
                ],
                indexByName: {
                    monkey: 3,
                },
            });
        },
    );

    it(
        "answer with shuffled sugared choices, preserveLastChoice='false' does not preserve last choice",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1" shuffleOrder preserveLastChoice="false">
    <choice credit="0.5">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
    <choice>rabbit</choice>
    <choice>squirrel</choice>
    <choice>none of the above</choice>
</answer>
  `;

            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const answerIdx = await resolvePathToNodeIdx("answer1");

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const choiceInputIdx =
                stateVariables[answerIdx].stateValues.inputChildren[0]
                    .componentIdx;

            expect(
                stateVariables[choiceInputIdx].stateValues.choiceTexts[5],
            ).not.eq("none of the above");
        },
    );

    it(
        "answer with choiceInput, fixed order",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1">
<choiceInput>
    <choice credit="0.5">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</choiceInput>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["cat"], credit: 0.5 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });
        },
    );

    it(
        "answer with sugared choices, fixed order",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1">
    <choice credit="0.5">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["cat"], credit: 0.5 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });
        },
    );

    it(
        "answer with sugared choices, fixed order specified with attribute",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1" shuffleOrder="false">
    <choice credit="0.5">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["cat"], credit: 0.5 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });
        },
    );

    it(
        "answer with select-multiple choiceInput, fixed order",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1">
<choiceInput selectMultiple>
    <choice credit="1">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</choiceInput>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 0 },
                    { choices: ["dog", "cat"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["monkey", "cat", "dog"], credit: 0 },
                    { choices: ["monkey", "dog"], credit: 0 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });
        },
    );

    it(
        "answer with select-multiple choiceInput, fixed order, match partial",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1">
<choiceInput selectMultiple matchPartial>
    <choice credit="1">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</choiceInput>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 0.5 },
                    { choices: ["dog", "cat"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["monkey", "cat", "dog"], credit: 2 / 3 },
                    { choices: ["monkey", "dog"], credit: 1 / 3 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });
        },
    );

    it("award and choice credit state variables are capped to 0 to 1", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <answer>
      <mathInput />
      <award name="aw1" credit="2"><when>true</when></award>
      <award name="aw2" credit="-1"><when>true</when></award>
      <award name="aw3" credit="abc"><when>true</when></award>
      <award name="aw4" credit="0.4"><when>true</when></award>
      <award name="aw5"><when>true</when></award>
    </answer>
    <choiceInput>
      <choice name="c1" credit="2">a</choice>
      <choice name="c2" credit="-1">b</choice>
      <choice name="c3" credit="0.4">c</choice>
      <choice name="c4">d</choice>
    </choiceInput>
    <p name="p">$aw1.credit, $aw2.credit, $aw3.credit, $aw4.credit, $aw5.credit, $c1.credit, $c2.credit, $c3.credit, $c4.credit</p>
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const expected = {
            aw1: 1,
            aw2: 0,
            aw3: 0,
            aw4: 0.4,
            aw5: 1,
            c1: 1,
            c2: 0,
            c3: 0.4,
            c4: 0,
        };
        for (const [name, credit] of Object.entries(expected)) {
            expect(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .credit,
                name,
            ).eq(credit);
        }
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("1, 0, 0, 0.4, 1, 1, 0, 0.4, 0");
    });

    it("award and choice credit follow changes and writes, capped to 0 to 1", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="mi" prefill="0.5" />
    <answer name="ans">
      <mathInput name="x" />
      <award name="aw1" credit="$mi"><when>true</when></award>
    </answer>
    <answer name="ans2">
      <mathInput name="y" />
      <award name="aw2"><when>true</when></award>
    </answer>
    <updateValue name="uv1" target="$aw2.credit" newValue="2" />
    <updateValue name="uv2" target="$aw2.credit" newValue="0.3" />
    <choiceInput><choice name="c">a</choice></choiceInput>
    <mathInput name="bind" bindValueTo="$c.credit" />
    <p name="p">$aw1.credit, $aw2.credit, $c.credit</p>
    `,
        });

        async function check(text: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq(text);
        }

        await check("0.5, 1, 0");

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await check("1, 1, 0");

        await updateMathInputValue({
            latex: "0.2",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await check("0.2, 1, 0");

        // `<updateValue>` writes a math value by default
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv1"),
            core,
        });
        await check("0.2, 1, 0");
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv2"),
            core,
        });
        await check("0.2, 0.3, 0");

        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("bind"),
            core,
        });
        await check("0.2, 0.3, 1");
        await updateMathInputValue({
            latex: "0.5",
            componentIdx: await resolvePathToNodeIdx("bind"),
            core,
        });
        await check("0.2, 0.3, 0.5");

        for (const [input, answer, credit] of [
            ["x", "ans", 0.2],
            ["y", "ans2", 0.3],
        ] as const) {
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx(input),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx(answer),
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx(answer)].stateValues
                    .creditAchieved,
            ).eq(credit);
        }
    });

    it("award and choice credit are set as numbers, whatever type is written (ACTIONS-1.3)", async () => {
        // `newValue` is read as the target's type, a number: a `type` that
        // disagrees is an error at load (`doenet-e0096`), and ignored.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <answer name="ans">
      <mathInput name="x" />
      <award name="aw"><when>true</when></award>
    </answer>
    <updateValue name="uv0" target="$aw.credit" newValue="0" />
    <updateValue name="uvBool" target="$aw.credit" newValue="1" type="boolean" />
    <choiceInput><choice name="c">a</choice></choiceInput>
    <updateValue name="uvText" target="$c.credit" newValue="0.25" type="text" />
    <p name="p">$aw.credit, $c.credit</p>
    `,
        });
        expect(getDiagnosticsByType(core).errors.map((e: any) => e.code)).eqls([
            "doenet-e0096",
            "doenet-e0096",
        ]);

        async function check(text: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq(text);
        }

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv0"),
            core,
        });
        await check("0, 0");

        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uvBool"),
            core,
        });
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uvText"),
            core,
        });
        await check("1, 0.25");

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("x"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans"),
            core,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .creditAchieved,
        ).eq(1);
    });

    it(
        "answer with choiceInput, choice credit outside 0 to 1 is capped",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1">
<choiceInput>
    <choice credit="2">cat</choice>
    <choice credit="-1">dog</choice>
    <choice>monkey</choice>
</choiceInput>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["cat"], credit: 1 },
                    { choices: ["dog"], credit: 0 },
                    { choices: ["monkey"], credit: 0 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });
        },
    );

    it(
        "answer with select-multiple choiceInput, choice credit above 1 counts as correct",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1">
<choiceInput selectMultiple>
    <choice credit="2">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</choiceInput>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 0 },
                    { choices: ["dog", "cat"], credit: 1 },
                    { choices: ["monkey", "cat", "dog"], credit: 0 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });
        },
    );

    it(
        "answer with select-multiple sugared choices, fixed order",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1" selectMultiple matchPartial>
    <choice credit="1">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 0.5 },
                    { choices: ["dog", "cat"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["monkey", "cat", "dog"], credit: 2 / 3 },
                    { choices: ["monkey", "dog"], credit: 1 / 3 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });
        },
    );

    it(
        "answer with select-multiple choiceInput, fixed order, match partial in answer",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1" matchPartial>
<choiceInput selectMultiple>
    <choice credit="1">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</choiceInput>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 0.5 },
                    { choices: ["dog", "cat"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["monkey", "cat", "dog"], credit: 2 / 3 },
                    { choices: ["monkey", "dog"], credit: 1 / 3 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });
        },
    );

    it(
        "answer with choiceInput, no bug when submit first",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1">
<choiceInput>
    <choice credit="0.5">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</choiceInput>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["cat"], credit: 0.5 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
                submitFirst: true,
            });
        },
    );

    it(
        "answer with variable number of choices",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <p>Num: <mathInput name="num" prefill="3"/></p>

    <answer name="answer1">
    <choiceInput shuffleOrder>
      <repeatForSequence from="0" to="$num-1" valueName="m">
          <choice credit="$m/($num-1)">Get <number displayDigits="3">$m/($num-1)</number></choice>
      </repeatForSequence>
    </choiceInput>
    </answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["Get 1"], credit: 1 },
                    { choices: ["Get 0"], credit: 0 },
                    { choices: ["Get 0.5"], credit: 0.5 },
                    {
                        choices: ["Get 1"],
                        credit: 1,
                        preAction: {
                            name: "num",
                            value: "4",
                            recomputeIndices: true,
                            type: "math",
                        },
                    },
                    { choices: ["Get 0"], credit: 0 },
                    { choices: ["Get 0.333"], credit: 1 / 3 },
                    { choices: ["Get 0.667"], credit: 2 / 3 },
                    {
                        choices: ["Get 1"],
                        credit: 1,
                        preAction: {
                            name: "num",
                            value: "3",
                            recomputeIndices: true,
                            type: "math",
                        },
                    },
                    { choices: ["Get 0"], credit: 0 },
                    { choices: ["Get 0.5"], credit: 0.5 },
                    {
                        choices: ["Get 1"],
                        credit: 1,
                        preAction: {
                            name: "num",
                            value: "6",
                            recomputeIndices: true,
                            type: "math",
                        },
                    },
                    { choices: ["Get 0"], credit: 0 },
                    { choices: ["Get 0.2"], credit: 0.2 },
                    { choices: ["Get 0.4"], credit: 0.4 },
                    { choices: ["Get 0.6"], credit: 0.6 },
                    { choices: ["Get 0.8"], credit: 0.8 },
                ],
            });
        },
    );

    it(
        "answer with user-defined choice and credit",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
      <p>Credit for cat: <mathInput name="catCredit" prefill="0.3" /> </p>
      <p>Last option: <textInput prefill="bird" name="last" /></p>
      <answer name="answer1">
        <choiceInput>
        <choice credit="$catCredit">cat</choice>
        <choice credit="1">dog</choice>
        <choice>monkey</choice>
        <choice>$last.value</choice>
        </choiceInput>
      </answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 1 },
                    { choices: ["cat"], credit: 0.3 },
                    {
                        choices: ["dog"],
                        credit: 1,
                        preAction: {
                            name: "catCredit",
                            value: "0.4",
                            recomputeIndices: true,
                            type: "math",
                        },
                    },
                    { choices: ["bird"], credit: 0 },
                    {
                        choices: ["cat"],
                        credit: 0.4,
                        preAction: {
                            name: "last",
                            value: "mouse",
                            recomputeIndices: true,
                            type: "text",
                        },
                    },
                    { choices: ["mouse"], credit: 0 },
                    {
                        choices: ["cat"],
                        credit: 0.2,
                        preAction: {
                            name: "catCredit",
                            value: "0.2",
                            recomputeIndices: true,
                            type: "math",
                        },
                    },
                    { choices: ["monkey"], credit: 0 },
                    {
                        choices: ["rabbit"],
                        credit: 0,
                        preAction: {
                            name: "last",
                            value: "rabbit",
                            recomputeIndices: true,
                            type: "text",
                        },
                    },
                ],
            });
        },
    );

    it(
        "answer with choices sugars choiceInput even with label",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1">
    <label>Which animal is a canine?</label>
    <choice credit="0.5">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["cat"], credit: 0.5 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });

            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            const stateVariables = await core.returnAllStateVariables();
            const answerIdx = await resolvePathToNodeIdx("answer1");
            const choiceInputIdx =
                stateVariables[answerIdx].stateValues.inputChildren[0]
                    .componentIdx;

            expect(stateVariables[choiceInputIdx].componentType).eq(
                "choiceInput",
            );
            expect(stateVariables[choiceInputIdx].stateValues.label).eq(
                "Which animal is a canine?",
            );
            expect(stateVariables[answerIdx].stateValues.label).eq(
                "Which animal is a canine?",
            );
        },
    );

    it(
        "answer with choices sugars choiceInput even with short description",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
The animal is a <answer name="answer1">
    <shortDescription>Which animal is a canine?</shortDescription>
    <choice credit="0.5">cat</choice>
    <choice credit="1">dog</choice>
    <choice>monkey</choice>
</answer>
  `;

            await test_choice_answer({
                doenetML,
                answers: [
                    { choices: ["dog"], credit: 1 },
                    { choices: ["monkey"], credit: 0 },
                    { choices: ["cat"], credit: 0.5 },
                ],
                indexByName: {
                    cat: 1,
                    dog: 2,
                    monkey: 3,
                },
            });

            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            const stateVariables = await core.returnAllStateVariables();
            const answerIdx = await resolvePathToNodeIdx("answer1");
            const choiceInputIdx =
                stateVariables[answerIdx].stateValues.inputChildren[0]
                    .componentIdx;

            expect(stateVariables[choiceInputIdx].componentType).eq(
                "choiceInput",
            );
            expect(
                stateVariables[choiceInputIdx].stateValues.shortDescription,
            ).eq("Which animal is a canine?");
        },
    );

    it("answer, any letter", { tags: ["internal"] }, async () => {
        const doenetML = `
Enter any letter:
  <answer name='userx'>
  <mathInput name="userx_input"/>
  <award><when>
    $userx_input elementof {a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s,t,u,v,w,x,y,z,A,B,C,D,E,F,G,H,I,J,K,L,M,N,O,P,Q,R,S,T,U,V,W,X,Y,Z}
    </when>
  </award>
  </answer>
  `;

        await test_math_answer({
            doenetML,
            answerName: "userx",
            answers: [
                { latex: "a", credit: 1 },
                // a list, which a plain `<mathInput>` refuses (D81 item 3)
                { latex: "c,d", credit: 0, overrideResponse: "\uff3f" },
                { latex: "q", credit: 1 },
                { latex: "1", credit: 0 },
                { latex: "R", credit: 1 },
            ],
        });
    });

    it(
        "answer element of user defined set",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
  <p>Enter a set <mathInput name="set" prefill="{1,2,3}" /></p>
  <p>Enter an element of that set: 
  <answer name="answer1">
  <mathInput name="element" />
  <award>
    <when>$element elementof $set.value</when>
  </award>
  </answer>
  </p>
  `;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "2", credit: 1 },
                    { latex: "c", credit: 0 },
                    {
                        latex: "c",
                        credit: 1,
                        preAction: {
                            name: "set",
                            value: "\\{a,b,c,d,e,f,g\\}",
                            type: "math",
                        },
                    },
                    { latex: "g", credit: 1 },
                    { latex: "2", credit: 0 },
                    {
                        latex: "2",
                        credit: 0,
                        preAction: {
                            name: "set",
                            value: "\\{(x+y)/2, e^{x^2+y}, (1,2,3) \\}",
                            type: "math",
                        },
                    },
                    { latex: "(1,2,3)", credit: 1 },
                    { latex: "e^{x^2+y}", credit: 1 },
                    { latex: "e^{x^2}", credit: 0 },
                    { latex: "x+2y-x/2-3y/2", credit: 1 },
                ],
            });
        },
    );

    it("answer based on math and text", async () => {
        const doenetML = `
<p>Enter a number larger than one <mathInput name="mi"/></p>
<p>Say hello: <textInput name="ti"/></p>

<answer name="a"> 
    <award matchPartial><when>
    $mi > 1 
    and
    $ti = hello
    </when></award>
</answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answerName: "a",
            answers: [
                { values: ["2", ""], credit: 0.5 },
                { values: ["2", "hello"], credit: 1 },
                { values: ["0", "hello"], credit: 0.5 },
                { values: ["0", "bye"], credit: 0 },
            ],
            inputs: [
                { type: "math", name: "mi" },
                { type: "text", name: "ti" },
            ],
        });
    });

    it("answer based on math and text, match partial in answer", async () => {
        const doenetML = `
<p>Enter a number larger than one <mathInput name="mi"/></p>
<p>Say hello: <textInput name="ti"/></p>

<answer name="a" matchPartial> 
    <award><when>
    $mi > 1 
    and
    $ti = hello
    </when></award>
</answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answerName: "a",
            answers: [
                { values: ["2", ""], credit: 0.5 },
                { values: ["2", "hello"], credit: 1 },
                { values: ["0", "hello"], credit: 0.5 },
                { values: ["0", "bye"], credit: 0 },
            ],
            inputs: [
                { type: "math", name: "mi" },
                { type: "text", name: "ti" },
            ],
        });
    });

    it.skip("answer based on point, nonstandard case for isResponse", async () => {
        const doenetML = `
        <p>Criterion: <mathInput name="mi" prefill="1" /></p>
        <p>Move point so that its x-coordinate is larger than $mi.value.</p>
        
        <graph>
          <point name="P">(0,0)</point>
        </graph>

        <answer name="a"> 
          <award><when>
            $mi < <math extend="$P.x" isresPoNse />
          </when></award>
        </answer>

  `;

        await test_action_answer({
            doenetML,
            answerName: "a",
            originalEffectiveResponses: [0],
            answers: [
                {
                    actionArgs: { x: 3, y: -3 },
                    actionName: "movePoint",
                    actionComponentName: "P",
                    effectiveResponses: [3],
                    credit: 1,
                },
                {
                    preAction: {
                        type: "math",
                        name: "mi",
                        value: "4",
                    },
                    actionArgs: { x: 3, y: -3 },
                    actionName: "movePoint",
                    actionComponentName: "P",
                    effectiveResponses: [3],
                    credit: 0,
                },
                {
                    actionArgs: { x: 8, y: 9 },
                    actionName: "movePoint",
                    actionComponentName: "P",
                    effectiveResponses: [8],
                    credit: 1,
                },
            ],
        });
    });

    it("answer with unicode", { tags: ["internal"] }, async () => {
        const doenetML = `<answer name="answer1">x+2pi+3gamma+4mu+5xi+6eta</answer>`;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x+2\\pi+3\\gamma+4\\mu+5\\xi+6\\eta", credit: 1 },
                { latex: "x", credit: 0 },
                { latex: "x+2π+3γ+4μ+5ξ+6η", credit: 1 },
            ],
        });
    });

    it("mark references as responses", async () => {
        const doenetML = `
        <p>Enter minimum: <mathInput name="min" /></p>
        <p>Enter value larger than $min: <mathInput name="val" /></p>
        
        <answer name="a"> 
            <award referencesAreResponses="$val"><when>$val > $min</when></award>
        </answer>`;

        await test_math_answer({
            doenetML,
            mathInputName: "val",
            answerName: "a",
            answers: [
                {
                    latex: "",
                    credit: 0,
                    preAction: {
                        name: "min",
                        value: "2",
                        type: "math",
                    },
                },
                { latex: "3", credit: 1 },
                { latex: "2", credit: 0 },
                {
                    latex: "2",
                    credit: 1,
                    preAction: {
                        name: "min",
                        value: "1.9",
                        type: "math",
                    },
                },
            ],
        });
    });

    it("consider as responses", async () => {
        const doenetML = `
        <p>Enter two 2D points, where second to upward and to the right of the first:
         <mathInput name="P" /> <mathInput name="Q" /></p>

        <answer name="a">
            <considerAsResponses>$P $Q</considerAsResponses>
            <award><when>$Q.x > $P.x and $Q.y > $P.y</when></award>
        </answer>

  `;

        await test_answer_multiple_inputs({
            doenetML,
            answerName: "a",
            answers: [
                { values: ["(2,3)", "(3,4)"], credit: 1 },
                { values: ["(5,3)", "(3,1)"], credit: 0 },
            ],
            inputs: [
                { type: "math", name: "P" },
                { type: "math", name: "Q" },
            ],
        });
    });

    it("isResponse is not copied", async () => {
        const doenetML = `
        <mathInput name="mi" />
        <answer name="ans">
          <award>
            <when><math extend="$mi" isResponse name="v" /> = x</when>
          </award>
          <award credit="0.9">
            <when>$v = y</when>
          </award>
          <award credit="0.8">
            <when>$v = z</when>
          </award>
        </answer>`;

        await test_math_answer({
            doenetML,
            mathInputName: "mi",
            answerName: "ans",
            answers: [
                { latex: "x", credit: 1 },
                { latex: "y", credit: 0.9 },
                { latex: "z", credit: 0.8 },
            ],
        });
    });

    it("isResponse from referencesAreResponses is not copied", async () => {
        const doenetML = `
        <mathInput name="mi" />
        <answer name="ans">
          <award referencesAreResponses="$mi">
            <when><math extend="$mi" name="v" /> = x</when>
          </award>
          <award credit="0.9">
            <when>$v = y</when>
          </award>
          <award credit="0.8">
            <when>$v = z</when>
          </award>
        </answer>
        `;

        await test_math_answer({
            doenetML,
            mathInputName: "mi",
            answerName: "ans",
            answers: [
                { latex: "x", credit: 1 },
                { latex: "y", credit: 0.9 },
                { latex: "z", credit: 0.8 },
            ],
        });
    });

    // An index that is itself a reference — `$mis[$k]` rather than `$mis[1]` —
    // is two separate components where the author wrote the same thing twice,
    // once in the attribute and once in the `<when>`. Matching the attribute
    // against the descendant it points at therefore has to compare what those
    // two components refer to; comparing them as values says an index differs
    // from itself, and the input is graded but never recorded.
    it("referencesAreResponses recognizes an index that is itself a reference", async () => {
        async function submitAndGetResponses(index: string) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
        <p name="inputs"><mathInput name="mi1" /> <mathInput name="mi2" /></p>
        <setup>
          <collect name="mis" componentType="mathInput" from="$inputs" />
          <number name="k">1</number>
          <number name="j">2</number>
        </setup>
        <answer name="ans">
          <award referencesAreResponses="$mis${index}"><when>$mis${index} = 1</when></award>
        </answer>
        `,
            });

            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("mi1"),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans"),
                core,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const answer =
                stateVariables[await resolvePathToNodeIdx("ans")].stateValues;
            return {
                credit: answer.creditAchieved,
                current: answer.currentResponses.map((r: any) => r.tree),
                submitted: answer.submittedResponses.map((r: any) => r.tree),
            };
        }

        expect(await submitAndGetResponses("[$k]")).eqls({
            credit: 1,
            current: [1],
            submitted: [1],
        });

        // The literal index, which worked all along, for contrast.
        expect(await submitAndGetResponses("[1]")).eqls({
            credit: 1,
            current: [1],
            submitted: [1],
        });

        // An index that is an expression rather than a bare reference — the
        // `$i - 1` an author writes inside a `<repeat>`. Here the index is
        // built out of children (a reference and the text after it) rather
        // than being a reference itself, so it is the children that have to
        // agree.
        expect(await submitAndGetResponses("[$j - 1]")).eqls({
            credit: 1,
            current: [1],
            submitted: [1],
        });
    });

    // An index is compared by where its reference lands, not by how it was
    // spelled. `$holder.k` and `$k` reach one number by two routes, so they
    // name one index, and the reference *around* the index is already matched
    // that way.
    it("referencesAreResponses recognizes an index reference written two ways", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <p name="inputs"><mathInput name="mi1" /> <mathInput name="mi2" /></p>
        <setup>
          <collect name="mis" componentType="mathInput" from="$inputs" />
          <group name="holder"><number name="k">1</number></group>
        </setup>
        <answer name="ans">
          <award referencesAreResponses="$mis[$holder.k]"><when>$mis[$k] = 1</when></award>
        </answer>
        `,
        });

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans"),
            core,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const answer =
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues;
        expect(answer.creditAchieved).eq(1);
        expect(answer.currentResponses.map((r: any) => r.tree)).eqls([1]);
    });

    // The comparison must still tell two different indices apart.
    it("referencesAreResponses does not recognize a different reference index", async () => {
        async function submitAndGetResponses(
            attributeIndex: string,
            whenIndex: string,
        ) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
        <p name="inputs"><mathInput name="mi1" /> <mathInput name="mi2" /></p>
        <setup>
          <collect name="mis" componentType="mathInput" from="$inputs" />
          <number name="k">1</number>
          <number name="j">2</number>
        </setup>
        <answer name="ans">
          <award referencesAreResponses="$mis${attributeIndex}"><when>$mis${whenIndex} = 1</when></award>
        </answer>
        `,
            });

            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("mi1"),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans"),
                core,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const answer =
                stateVariables[await resolvePathToNodeIdx("ans")].stateValues;
            return {
                credit: answer.creditAchieved,
                current: answer.currentResponses,
            };
        }

        // `$mis[$j]` names the second input, so the first one is not its
        // response: the two indices refer to different components.
        expect(await submitAndGetResponses("[$j]", "[$k]")).eqls({
            credit: 1,
            current: [],
        });

        // A bare reference against an expression built around the same
        // reference: `$k` alone and `$k + 1` are not even the same kind of
        // component.
        expect(await submitAndGetResponses("[$k + 1]", "[$k]")).eqls({
            credit: 1,
            current: [],
        });

        // Two expressions around the *same* reference, so neither the kind of
        // component nor the referent tells them apart — only the text written
        // after `$j`, which is where the children have to be compared.
        expect(await submitAndGetResponses("[$j + 0]", "[$j - 1]")).eqls({
            credit: 1,
            current: [],
        });
    });

    // The form the fix is for: the index is the `<repeat>`'s iteration value,
    // which is the only thing an author has to write there. Each iteration
    // gets its own copy of both references, renumbered as the body is
    // duplicated, so the match has to hold up per iteration rather than once
    // for the document.
    it("referencesAreResponses recognizes a repeat's iteration value as an index", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <setup><group name="ig"><mathInput name="a" /><mathInput name="b" /></group><collect name="inputs" componentType="mathInput" from="$ig" /></setup>
        <repeat name="r" for="1 2" valueName="i">
          <answer name="ans">
            <award referencesAreResponses="$inputs[$i]"><when>$inputs[$i] = 1</when></award>
          </answer>
        </repeat>
        `,
        });

        for (const input of ["a", "b"]) {
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx(input),
                core,
            });
        }

        for (const iteration of [1, 2]) {
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx(`r[${iteration}].ans`),
                core,
            });
        }

        const stateVariables = await core.returnAllStateVariables(false, true);
        for (const iteration of [1, 2]) {
            const answer =
                stateVariables[
                    await resolvePathToNodeIdx(`r[${iteration}].ans`)
                ].stateValues;
            expect({
                credit: answer.creditAchieved,
                current: answer.currentResponses.map((r: any) => r.tree),
                submitted: answer.submittedResponses.map((r: any) => r.tree),
            }).eqls({ credit: 1, current: [1], submitted: [1] });
        }
    });

    it("isResponse from referencesAreResponses is not recursively copied", async () => {
        const doenetML = `
        <mathInput name="mi" />
        <answer name="ans">
          <award referencesAreResponses="$mi">
            <when><math name="m">$mi</math> = x</when>
          </award>
          <award credit="0.9">
            <when>$m = y</when>
          </award>
          <award credit="0.8">
            <when>$m.value = z</when>
          </award>
        </answer>
        `;

        await test_math_answer({
            doenetML,
            mathInputName: "mi",
            answerName: "ans",
            answers: [
                { latex: "x", credit: 1 },
                { latex: "y", credit: 0.9 },
                { latex: "z", credit: 0.8 },
            ],
        });
    });

    // An award made by `copy`, or reached through an `extend` of the answer
    // or section holding it, records the references its
    // `referencesAreResponses` names as the same award written out in full
    // does, from load and after an update, whatever kind of reference each
    // is in the source award: a value reference, a copy made at build time
    // or at run time, a reference to a whole component read through its
    // adapter (`$P` in a comparison), or a number read inside a `<math>`.
    // An award can't itself be extended (ANSWERS-2.2).
    describe(
        "referencesAreResponses of an award made by copy or reached through an extend",
        { tags: principle("ANSWERS-2.1") },
        () => {
            async function recordedResponses({
                doenetML,
                update,
                answer = "a2",
            }: {
                doenetML: string;
                update?: { name: string; latex: string };
                answer?: string;
            }) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                expect(getDiagnosticsByType(core).errors).eqls([]);
                const a2 = await resolvePathToNodeIdx(answer);

                async function submitAndRead() {
                    await submitAnswer({ componentIdx: a2, core });
                    const stateValues = (
                        await core.returnAllStateVariables(false, true)
                    )[a2].stateValues;
                    return {
                        credit: stateValues.creditAchieved,
                        numResponses: stateValues.numResponses,
                        submitted: stateValues.submittedResponses.map(
                            (x: any) => (x instanceof me.class ? x.tree : x),
                        ),
                        // decided at load (TYPES-2.2)
                        types: await responseTypes(core, a2),
                    };
                }

                if (doenetML.includes(`name="mi"`)) {
                    await updateMathInputValue({
                        latex: "x",
                        componentIdx: await resolvePathToNodeIdx("mi"),
                        core,
                    });
                }
                const atLoad = await submitAndRead();
                if (!update) {
                    return { atLoad };
                }
                await updateMathInputValue({
                    latex: update.latex,
                    componentIdx: await resolvePathToNodeIdx(update.name),
                    core,
                });
                return { atLoad, afterUpdate: await submitAndRead() };
            }

            /**
             * Check that `<award copy="$aw">`, and an award reached through an
             * `extend` of its `<answer>` or of a `<section>` holding it, record
             * what `<award><when>{when}</when></award>`, written out in an answer
             * of its own, records (`expected`), with `refs` as their
             * `referencesAreResponses`.
             */
            async function checkAgainstWrittenOut({
                setup,
                when,
                refs,
                expected,
                update,
                a1HasInput = true,
            }: {
                setup: string;
                when: string;
                refs: string;
                expected: Awaited<ReturnType<typeof recordedResponses>>;
                update?: { name: string; latex: string };
                a1HasInput?: boolean;
            }) {
                // An input of `a1`'s own, unless `a1HasInput` is false, makes the
                // references in its award not potential responses. (One outside it,
                // with `forAnswer`, does not.)
                const input = a1HasInput ? `<mathInput name="dummy" />` : "";
                const a1 = `<answer name="a1">${input}<award name="aw"><when>${when}</when></award></answer>`;
                const writtenOut = await recordedResponses({
                    doenetML: `${setup}${a1}<answer name="a2"><award referencesAreResponses="${refs}"><when>${when}</when></award></answer>`,
                    update,
                });
                expect(writtenOut).eqls(expected);
                const copied = await recordedResponses({
                    doenetML: `${setup}${a1}<answer name="a2"><award copy="$aw" referencesAreResponses="${refs}" /></answer>`,
                    update,
                });
                expect(copied, "copy").eqls(expected);

                // The award in an extend of what holds it is a shadow of the
                // award written out.
                const answerExtended = await recordedResponses({
                    doenetML: `${setup}${a1}<setup><answer name="a2s"><award referencesAreResponses="${refs}"><when>${when}</when></award></answer></setup><answer name="a2" extend="$a2s" />`,
                    update,
                });
                expect(answerExtended, "answer extend").eqls(expected);
                const sectionExtended = await recordedResponses({
                    doenetML: `${setup}${a1}<setup><section name="sec"><answer name="a2"><award referencesAreResponses="${refs}"><when>${when}</when></award></answer></section></setup><section name="sec2" extend="$sec" />`,
                    update,
                    answer: "sec2.a2",
                });
                expect(sectionExtended, "section extend").eqls(expected);
            }

            const definitions = `
            <number name="n">3</number>
            <mathInput name="mi" />
            <point name="P">(1,2)</point>`;

            it(
                "a value reference to an input",
                { tags: ["internal"] },
                async () => {
                    await checkAgainstWrittenOut({
                        setup: definitions,
                        when: "$n = 3 and $mi = x and $P = (1,2)",
                        refs: "$mi",
                        expected: {
                            atLoad: {
                                credit: 1,
                                numResponses: 1,
                                submitted: ["x"],
                                types: ["math"],
                            },
                        },
                    });
                },
            );

            it(
                "a value reference to a number",
                { tags: ["internal"] },
                async () => {
                    await checkAgainstWrittenOut({
                        setup: definitions,
                        when: "$n = 3 and $mi = x and $P = (1,2)",
                        refs: "$n",
                        expected: {
                            atLoad: {
                                credit: 1,
                                numResponses: 1,
                                submitted: [3],
                                types: ["number"],
                            },
                        },
                    });
                },
            );

            it(
                "a number read inside a math",
                { tags: ["internal"] },
                async () => {
                    await checkAgainstWrittenOut({
                        setup: definitions,
                        when: "<math>$n</math> = 3 and $mi = x",
                        refs: "$n",
                        expected: {
                            atLoad: {
                                credit: 1,
                                numResponses: 1,
                                submitted: [3],
                                types: ["number"],
                            },
                        },
                    });
                },
            );

            it(
                "a whole point read through its adapter",
                { tags: ["internal"] },
                async () => {
                    for (const when of [
                        "$n = 3 and $mi = x and $P = (1,2)",
                        "<math>$P</math> = (1,2)",
                    ]) {
                        await checkAgainstWrittenOut({
                            setup: definitions,
                            when,
                            refs: "$P",
                            expected: {
                                atLoad: {
                                    credit: 1,
                                    numResponses: 1,
                                    submitted: [["vector", 1, 2]],
                                    types: ["point"],
                                },
                            },
                        });
                    }
                },
            );

            it(
                "a copy made at build time",
                { tags: ["internal"] },
                async () => {
                    await checkAgainstWrittenOut({
                        setup: definitions,
                        when: `<math extend="$mi" simplify /> = x`,
                        refs: "$mi",
                        expected: {
                            atLoad: {
                                credit: 1,
                                numResponses: 1,
                                submitted: ["x"],
                                types: ["math"],
                            },
                        },
                    });
                },
            );

            it(
                "copies made at run time, before and after one is remade",
                { tags: ["internal"] },
                async () => {
                    // What each reference names is known only as the document runs,
                    // so the response's type isn't decided (TYPES-2.3): a reference to
                    // the answer's responses would be an error at load.
                    const runTimeDefinitions = `
            <mathInput name="i" prefill="1" />
            <repeatForSequence name="r" length="3" valueName="v"><point name="q">($v,2)</point></repeatForSequence>
            <select name="s"><option><point>(1,2)</point></option></select>`;
                    for (const ref of ["$r[1].q.x", "$s.x"]) {
                        await checkAgainstWrittenOut({
                            setup: runTimeDefinitions,
                            when: `${ref} = 1`,
                            refs: ref,
                            expected: {
                                atLoad: {
                                    credit: 1,
                                    numResponses: 1,
                                    submitted: [1],
                                    types: undefined,
                                },
                            },
                        });
                    }
                    await checkAgainstWrittenOut({
                        setup: runTimeDefinitions,
                        when: "$r[$i].q.x = 1",
                        refs: "$r[$i].q.x",
                        update: { name: "i", latex: "2" },
                        expected: {
                            atLoad: {
                                credit: 1,
                                numResponses: 1,
                                submitted: [1],
                                types: undefined,
                            },
                            afterUpdate: {
                                credit: 0,
                                numResponses: 1,
                                submitted: [2],
                                types: undefined,
                            },
                        },
                    });
                },
            );

            // #2538 item 1: a path through a `<group>`, and the math a `<select>`
            // holds, are marked as the reference names them, in an award written
            // out, in one made by `copy`, and in one reached through an `extend`
            // of the answer or section holding it, whether or not the source
            // award's references are potential responses. `$n` is in
            // each comparison and not named, so it is not recorded.
            it(
                "a path through a group, and the math of a select",
                { tags: ["internal"] },
                async () => {
                    const setup = `
            <number name="n">3</number>
            <group name="g"><text>a</text><point name="gp">(1,2)</point></group>
            <group name="g2" extend="$g" />
            <select name="s"><option><math>x</math></option></select>`;
                    // A path the document resolves when it loads (`$g.gp.x`) is
                    // typed then; one through an extend (`$g2.gp.x`), or the math a
                    // `<select>` picks, is known only as the document runs, so the
                    // response's type isn't decided (TYPES-2.3).
                    const math = (submitted: any, decided: boolean) => ({
                        atLoad: {
                            credit: 1,
                            numResponses: 1,
                            submitted: [submitted],
                            types: decided ? ["math"] : undefined,
                        },
                    });
                    for (const a1HasInput of [true, false]) {
                        for (const [when, refs, expected] of [
                            [
                                "$g.gp.x = 1 and $n = 3",
                                "$g.gp.x",
                                math(1, true),
                            ],
                            [
                                "$g2.gp.x = 1 and $n = 3",
                                "$g2.gp.x",
                                math(1, false),
                            ],
                            [
                                "<math>$g.gp.x + 1</math> = 2 and $n = 3",
                                "$g.gp.x",
                                math(1, true),
                            ],
                            ["$s = x and $n = 3", "$s", math("x", false)],
                            [
                                "<math>$s</math> = x and $n = 3",
                                "$s",
                                math("x", false),
                            ],
                            [
                                "<math>$s + 1</math> = x + 1 and $n = 3",
                                "$s",
                                math("x", false),
                            ],
                        ] as const) {
                            await checkAgainstWrittenOut({
                                a1HasInput,
                                setup,
                                when,
                                refs,
                                expected,
                            });
                        }
                    }
                },
            );

            it(
                "only the named reference, when the source award's references are potential responses",
                { tags: ["internal"] },
                async () => {
                    // `a1` has no input, so its references are potential responses.
                    await checkAgainstWrittenOut({
                        a1HasInput: false,
                        setup: `
            <numberList name="l">4 5 6</numberList>
            <mathInput name="i" prefill="1" />
            <mathInput name="m" />`,
                        when: "$l[$i] = $m",
                        refs: "$l[$i]",
                        update: { name: "i", latex: "2" },
                        expected: {
                            atLoad: {
                                credit: 0,
                                numResponses: 1,
                                submitted: [4],
                                types: ["number"],
                            },
                            afterUpdate: {
                                credit: 0,
                                numResponses: 1,
                                submitted: [5],
                                types: ["number"],
                            },
                        },
                    });
                },
            );
        },
    );

    it("all composites are responses if no responses indicated", async () => {
        const doenetML = `
        <p>Enter minimum: <mathInput name="min" /></p>
        <p>Enter value larger than $min: <mathInput name="val" /></p>
        
        <answer name="a"> 
            <award ><when>$val > $min</when></award>
        </answer>
        `;

        await test_answer_multiple_inputs({
            doenetML,
            answerName: "a",
            answers: [
                { values: ["", "2"], credit: 0 },
                { values: ["3", "2"], credit: 1 },
            ],
            inputs: [
                { type: "math", name: "val" },
                { type: "math", name: "min" },
            ],
        });
    });

    it("choiceInput credit from boolean", async () => {
        let options = ["meow", "woof", "squeak", "blub"];
        for (let ind = 1; ind <= 4; ind++) {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
        <variantControl numVariants="4" variantNames="cat dog mouse fish"/>
  
        <select name="animal" hide>
          <option selectForVariants="cat">
            <text>cat</text>
          </option>
          <option selectForVariants="dog">
            <text>dog</text>
          </option>
          <option selectForVariants="mouse">
            <text>mouse</text>
          </option>
          <option selectForVariants="fish">
            <text>fish</text>
          </option>
        </select>
        
        <p>What does the $animal say?
          <answer name="ans">
            <choiceInput shuffleOrder name="ci">
            <choice credit="$animal=cat" >meow</choice>
            <choice credit="$animal=dog" >woof</choice>
            <choice credit="$animal=mouse" >squeak</choice>
            <choice credit="$animal=fish" >blub</choice>
            </choiceInput>
          </answer>
        </p>
        `,
                requestedVariantIndex: ind,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            let indexByName: Record<string, number> = {};
            for (let [ind, val] of stateVariables[
                await resolvePathToNodeIdx("ci")
            ].stateValues.choiceTexts.entries()) {
                indexByName[val] = ind + 1;
            }

            for (let ind2 = 1; ind2 <= 4; ind2++) {
                let selectedIndices = [indexByName[options[ind2 - 1]]];
                await updateSelectedIndices({
                    componentIdx: await resolvePathToNodeIdx("ci"),
                    selectedIndices,
                    core,
                });

                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("ans"),
                    core,
                });

                stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                if (ind2 === ind) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx("ans")]
                            .stateValues.creditAchieved,
                    ).eq(1);
                } else {
                    expect(
                        stateVariables[await resolvePathToNodeIdx("ans")]
                            .stateValues.creditAchieved,
                    ).eq(0);
                }
            }
        }
    });

    // `credit` on an award or a choice takes a boolean, as in 0.7: true is
    // full credit and false none. It is made as a `<number convertBoolean>`,
    // the author asking for 1 or 0, so it is no type mix (D47 decision 3,
    // #2582).
    it("credit takes a boolean, a boolean expression, true, or a booleanInput", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <boolean name="t">true</boolean>
    <boolean name="f">false</boolean>
    <number name="n">3</number>
    <booleanInput name="bi" prefill="true"><label>bi</label></booleanInput>
    <answer name="a1"><award credit="$t"><when>true</when></award></answer>
    <answer name="a2"><award credit="$f"><when>true</when></award></answer>
    <answer name="a3"><award credit="$n > 2"><when>true</when></award></answer>
    <answer name="a4"><award credit="$t and not $f"><when>true</when></award></answer>
    <answer name="a5"><award credit="true"><when>true</when></award></answer>
    <answer name="a6"><award credit="$bi"><when>true</when></award></answer>
    <answer name="a7">
        <choiceInput name="ci"><label>ci</label>
            <choice credit="$t">yes</choice>
            <choice credit="$f">no</choice>
        </choiceInput>
    </answer>
    `,
        });

        async function creditOf(name: string) {
            const answerIdx = await resolvePathToNodeIdx(name);
            await submitAnswer({ componentIdx: answerIdx, core });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[answerIdx].stateValues.creditAchieved;
        }

        expect(await creditOf("a1")).eq(1);
        expect(await creditOf("a2")).eq(0);
        expect(await creditOf("a3")).eq(1);
        expect(await creditOf("a4")).eq(1);
        expect(await creditOf("a5")).eq(1);
        expect(await creditOf("a6")).eq(1);

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("bi"),
            core,
        });
        expect(await creditOf("a6")).eq(0);

        await updateSelectedIndices({
            componentIdx: await resolvePathToNodeIdx("ci"),
            selectedIndices: [1],
            core,
        });
        expect(await creditOf("a7")).eq(1);
        await updateSelectedIndices({
            componentIdx: await resolvePathToNodeIdx("ci"),
            selectedIndices: [2],
            core,
        });
        expect(await creditOf("a7")).eq(0);

        // none of them is a type mix
        expect(
            core.core!.diagnostics.filter((d: any) =>
                ["doenet-w0203", "doenet-e0065"].includes(d.code),
            ),
        ).eqls([]);
    });

    // A mix in an award's condition is a blank, and a condition made from a
    // blank is missing, so it equals no response, "false" included (VALUES-1.2,
    // #2656): before, `$b = 1` was false, which a `<booleanInput>` answer
    // credited for "false".
    it(
        "a boolean answer whose award holds a type mix compares a blank in its place (VALUES-1.2, VALUES-1.3)",
        { tags: [...principle("VALUES-1.2"), "changed"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <boolean name="b">true</boolean>
    <number name="n">2</number>
    <answer name="a1"><booleanInput name="bi1"><label>1</label></booleanInput><award>$b = 1</award></answer>
    <answer name="a2"><booleanInput name="bi2"><label>2</label></booleanInput><award>$n + 0</award></answer>
    <answer name="a3"><booleanInput name="bi3"><label>3</label></booleanInput><award><boolean>$n + 0</boolean></award></answer>
    <answer name="a4"><booleanInput name="bi4"><label>4</label></booleanInput><award><when>$bi4 = not ($b = 1)</when></award></answer>
    <answer name="a5"><booleanInput name="bi5"><label>5</label></booleanInput><award>$b = true</award></answer>
    <answer name="a6"><award><when>not ($b = 1)</when></award></answer>
    `,
            });

            async function creditFor(ind: number, response: boolean) {
                await updateBooleanInputValue({
                    boolean: response,
                    componentIdx: await resolvePathToNodeIdx(`bi${ind}`),
                    core,
                });
                const answerIdx = await resolvePathToNodeIdx(`a${ind}`);
                await submitAnswer({ componentIdx: answerIdx, core });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[answerIdx].stateValues.creditAchieved;
            }

            // the mix is a blank, so the award is false, never blank (VALUES-1.3): a
            // response of false matches it
            for (const ind of [1, 2, 3]) {
                expect(await creditFor(ind, false), `a${ind} false`).eq(1);
                expect(await creditFor(ind, true), `a${ind} true`).eq(0);
            }
            // a boolean compared with logic is not valid, so never satisfied
            expect(await creditFor(4, false), "a4 false").eq(0);
            expect(await creditFor(4, true), "a4 true").eq(0);
            // what the warning suggests works
            expect(await creditFor(5, false)).eq(0);
            expect(await creditFor(5, true)).eq(1);

            // a `<when>` holding a mix compares a blank: `$b = 1` is false, so
            // `not ($b = 1)` is true (VALUES-1.3), and the award credits as its
            // condition says; its response, `$b`, is not blank (ANSWERS-1.9)
            const a6Idx = await resolvePathToNodeIdx("a6");
            await submitAnswer({ componentIdx: a6Idx, core });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[a6Idx].stateValues.creditAchieved).eq(1);
        },
    );

    // A credit is a `<number convertBoolean>`, so a blank one counts as 0
    // (VALUES-1.2, #2656): before, a blank counted as true, full credit. A
    // boolean is never blank, so `not $l[2]` is true, full credit (VALUES-1.3).
    // The blank is an index past the end of a list, which names nothing now
    // (`$nothing`, which names nothing whatever the document does, is the
    // error in its place, DIAGNOSTICS-2.7).
    it(
        "a blank credit gives no credit, and a boolean computed from a blank is two-valued (VALUES-1.2, VALUES-1.3)",
        { tags: [...principle("VALUES-1.2"), "changed"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <boolean name="b">true</boolean>
    <mathList name="l">1</mathList>
    <boolean name="bm">not $l[2]</boolean>
    <answer name="a1"><award credit="$l[2]"><when>true</when></award></answer>
    <answer name="a2"><award credit="$bm"><when>true</when></award></answer>
    <answer name="a3"><award credit="$b"><when>true</when></award></answer>
    `,
            });

            for (const [name, credit] of [
                ["a1", 0],
                ["a2", 1],
                ["a3", 1],
            ] as const) {
                const answerIdx = await resolvePathToNodeIdx(name);
                await submitAnswer({ componentIdx: answerIdx, core });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[answerIdx].stateValues.creditAchieved,
                    name,
                ).eq(credit);
            }
        },
    );

    it("award credit from boolean", { tags: ["internal"] }, async () => {
        let options = ["meow", "woof", "squeak", "blub"];
        for (let ind = 1; ind <= 4; ind++) {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
        <variantControl numVariants="4" variantNames="cat dog mouse fish"/>
  
        <select name="s" hide>
          <option selectForVariants="cat">
            <text name="animal">cat</text><text name="sound">meow</text>
          </option>
          <option selectForVariants="dog">
            <text name="animal">dog</text><text name="sound">woof</text>
          </option>
          <option selectForVariants="mouse">
            <text name="animal">mouse</text><text name="sound">squeak</text>
          </option>
          <option selectForVariants="fish">
            <text name="animal">fish</text><text name="sound">blub</text>
          </option>
        </select>
        
        <p>What does the $s.animal say?
          <answer name="ans" type="text">
            <award credit="$s.animal=cat" ><text>meow</text></award>
            <award credit="$s.animal=dog" ><text>woof</text></award>
            <award credit="$s.animal=mouse" ><text>squeak</text></award>
            <award credit="$s.animal=fish" ><text>blub</text></award>
          </answer>
        </p>
        `,
                requestedVariantIndex: ind,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            let textInputIdx =
                stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                    .inputChildren[0].componentIdx;

            for (let ind2 = 1; ind2 <= 4; ind2++) {
                await updateTextInputValue({
                    text: options[ind2 - 1],
                    componentIdx: textInputIdx,
                    core,
                });

                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx("ans"),
                    core,
                });

                stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                if (ind2 === ind) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx("ans")]
                            .stateValues.creditAchieved,
                    ).eq(1);
                } else {
                    expect(
                        stateVariables[await resolvePathToNodeIdx("ans")]
                            .stateValues.creditAchieved,
                    ).eq(0);
                }
            }
        }
    });

    it("number of awards credited", { tags: ["internal"] }, async () => {
        const doenetML = `
        <p>Number of awards credited: <mathInput name="nAwards" prefill="1" /></p>
        <p>Credit for combined award: <mathInput name="creditForCombined" prefill="1" /></p>
        <p>Distinct numbers greater than 3:
        <mathInput name="mi1" />
        <mathInput name="mi2" />
        <answer numAwardsCredited="$nAwards" name="a">
          <award name="FirstGreater3" credit="0.4" referencesAreResponses="$mi1"><when>$mi1 > 3</when></award>
          <award name="SecondGreater3" credit="0.4" referencesAreResponses="$mi2"><when>$mi2 > 3</when></award>
          <award name="DistinctGreater3" credit="$creditForCombined"><when>$mi1 > 3 and $mi2 > 3 and $mi1 != $mi2</when></award>
          <award name="FirstNumber" credit="0"><when><isNumber>$mi1</isNumber></when></award>
          <award name="SecondNumber" credit="0"><when>isnumber($mi2)</when></award>
        </answer>
        </p>
  `;

        await test_answer_multiple_inputs({
            doenetML,
            answerName: "a",
            answers: [
                { values: ["", ""], credit: 0, awardsUsed: [] },
                { values: ["", "1"], credit: 0, awardsUsed: ["SecondNumber"] },
                { values: ["0", "1"], credit: 0, awardsUsed: ["FirstNumber"] },
                {
                    values: ["0", "1"],
                    credit: 0,
                    preAction: {
                        type: "math",
                        name: "nAwards",
                        value: "3",
                    },
                    awardsUsed: ["FirstNumber", "SecondNumber"],
                },
                {
                    values: ["4", "1"],
                    credit: 0.4,
                    awardsUsed: [
                        "FirstGreater3",
                        "FirstNumber",
                        "SecondNumber",
                    ],
                },
                {
                    values: ["4", "1"],
                    credit: 0.4,
                    preAction: {
                        type: "math",
                        name: "nAwards",
                        value: "1",
                    },
                    awardsUsed: ["FirstGreater3"],
                },
                {
                    values: ["4", "4"],
                    credit: 0.4,
                    awardsUsed: ["FirstGreater3"],
                },
                {
                    values: ["4", "4"],
                    credit: 0.8,
                    preAction: {
                        type: "math",
                        name: "nAwards",
                        value: "3",
                    },
                    awardsUsed: [
                        "FirstGreater3",
                        "SecondGreater3",
                        "FirstNumber",
                    ],
                },
                {
                    values: ["4", "5"],
                    credit: 1,
                    awardsUsed: [
                        "DistinctGreater3",
                        "FirstGreater3",
                        "SecondGreater3",
                    ],
                },
                {
                    values: ["4", "5"],
                    credit: 1,
                    preAction: {
                        type: "math",
                        name: "nAwards",
                        value: "1",
                    },
                    awardsUsed: ["DistinctGreater3"],
                },
                {
                    values: ["4", "5"],
                    credit: 0.4,
                    preAction: {
                        type: "math",
                        name: "creditForCombined",
                        value: "0.2",
                    },
                    awardsUsed: ["FirstGreater3"],
                },
                {
                    values: ["4", "5"],
                    credit: 0.8,
                    preAction: {
                        type: "math",
                        name: "nAwards",
                        value: "2",
                    },
                    awardsUsed: ["FirstGreater3", "SecondGreater3"],
                },
                {
                    values: ["4", "5"],
                    credit: 1,
                    preAction: {
                        type: "math",
                        name: "nAwards",
                        value: "3",
                    },
                    awardsUsed: [
                        "FirstGreater3",
                        "SecondGreater3",
                        "DistinctGreater3",
                    ],
                },
            ],
            inputs: [
                { type: "math", name: "mi1" },
                { type: "math", name: "mi2" },
            ],
        });
    });

    it("number of awards credited 2", { tags: ["internal"] }, async () => {
        const doenetML = `
        <mathInput name="mi1" />
        <mathInput name="mi2" />
        <mathInput name="mi3" />
        <answer numAwardsCredited="3" name="a">
          <award name="FirstPositive" credit="0.2" referencesAreResponses="$mi1"><when>$mi1 > 0</when></award>
          <award name="SecondPositive" credit="0.2" referencesAreResponses="$mi2"><when>$mi2 > 0</when></award>
          <award name="ThirdPositive" credit="0.2" referencesAreResponses="$mi3"><when>$mi3 > 0</when></award>
          <award name="FirstLargerSecond" credit="0.1"><when>$mi1 > $mi2</when></award>
          <award name="FirstLargerThird" credit="0.1"><when>$mi1 > $mi3</when></award>
          <award name="SecondLargerThird" credit="0.1"><when>$mi2 > $mi3</when></award>
          <award name="SumFirstSecondLarger5" credit="0.35"><when>$mi1 + $mi2 > 5</when></award>
          <award name="SumFirstThirdLarger5" credit="0.35"><when>$mi1 + $mi3 > 5</when></award>
          <award name="SumSecondThirdLarger5" credit="0.35"><when>$mi2 + $mi3 > 5</when></award>
          <award name="FirstShouldNumber" credit="0"><when><not><isNumber>$mi1</isNumber></not></when></award>
          <award name="SecondShouldNumber" credit="0"><when>not isnumber($mi2)</when></award>
          <award name="ThirdShouldNumber" credit="0"><when><not>isnumber($mi3)</not></when></award>
          </answer>
  `;

        await test_answer_multiple_inputs({
            doenetML,
            answerName: "a",
            answers: [
                {
                    values: ["", "", ""],
                    credit: 0,
                    awardsUsed: [
                        "FirstShouldNumber",
                        "SecondShouldNumber",
                        "ThirdShouldNumber",
                    ],
                },
                {
                    values: ["-5", "", ""],
                    credit: 0,
                    awardsUsed: ["SecondShouldNumber", "ThirdShouldNumber"],
                },
                {
                    values: ["-5", "-5", ""],
                    credit: 0,
                    awardsUsed: ["ThirdShouldNumber"],
                },
                { values: ["-5", "-5", "-5"], credit: 0, awardsUsed: [] },
                {
                    values: ["-5", "-4", "-5"],
                    credit: 0.1,
                    awardsUsed: ["SecondLargerThird"],
                },
                {
                    values: ["-4", "-4", "-5"],
                    credit: 0.2,
                    awardsUsed: ["FirstLargerThird", "SecondLargerThird"],
                },
                {
                    values: ["-3", "-4", "-5"],
                    credit: 0.3,
                    awardsUsed: [
                        "FirstLargerSecond",
                        "FirstLargerThird",
                        "SecondLargerThird",
                    ],
                },
                {
                    values: ["8", "-4", "-5"],
                    credit: 0.4,
                    awardsUsed: [
                        "FirstPositive",
                        "FirstLargerSecond",
                        "FirstLargerThird",
                    ],
                },
                {
                    values: ["8", "-2", "-5"],
                    credit: 0.65,
                    awardsUsed: [
                        "SumFirstSecondLarger5",
                        "FirstPositive",
                        "FirstLargerSecond",
                    ],
                },
                {
                    values: ["8", "9", "-5"],
                    credit: 0.75,
                    awardsUsed: [
                        "SumFirstSecondLarger5",
                        "FirstPositive",
                        "SecondPositive",
                    ],
                },
                {
                    values: ["8", "11", "-5"],
                    credit: 0.9,
                    awardsUsed: [
                        "SumFirstSecondLarger5",
                        "SumSecondThirdLarger5",
                        "FirstPositive",
                    ],
                },
                {
                    values: ["8", "11", "-1"],
                    credit: 1,
                    awardsUsed: [
                        "SumFirstSecondLarger5",
                        "SumFirstThirdLarger5",
                        "SumSecondThirdLarger5",
                    ],
                },
                {
                    values: ["8", "11", "6"],
                    credit: 1,
                    awardsUsed: [
                        "SumFirstSecondLarger5",
                        "SumFirstThirdLarger5",
                        "SumSecondThirdLarger5",
                    ],
                },
                {
                    values: ["15", "11", "6"],
                    credit: 1,
                    awardsUsed: [
                        "SumFirstSecondLarger5",
                        "SumFirstThirdLarger5",
                        "SumSecondThirdLarger5",
                    ],
                },
            ],
            inputs: [
                { type: "math", name: "mi1" },
                { type: "math", name: "mi2" },
                { type: "math", name: "mi3" },
            ],
        });
    });

    it(
        "award credits adding up to 1 give full credit despite round-off",
        { tags: ["internal"] },
        async () => {
            // Six additions of 1/6 come to 0.9999999999999999 in floating point.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
        <booleanInput name="bi1" /> <booleanInput name="bi2" />
        <booleanInput name="bi3" /> <booleanInput name="bi4" />
        <booleanInput name="bi5" /> <booleanInput name="bi6" />
        <answer name="a" numAwardsCredited="6">
          <award credit="1/6"><when>$bi1</when></award>
          <award credit="1/6"><when>$bi2</when></award>
          <award credit="1/6"><when>$bi3</when></award>
          <award credit="1/6"><when>$bi4</when></award>
          <award credit="1/6"><when>$bi5</when></award>
          <award credit="1/6"><when>$bi6</when></award>
        </answer>
  `,
            });
            const answerIdx = await resolvePathToNodeIdx("a");

            for (let i = 1; i <= 5; i++) {
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: await resolvePathToNodeIdx(`bi${i}`),
                    core,
                });
            }
            await submitAnswer({ componentIdx: answerIdx, core });
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[answerIdx].stateValues.creditAchieved,
            ).closeTo(5 / 6, 1e-14);
            expect(stateVariables[answerIdx].stateValues.hasBeenCorrect).eq(
                false,
            );
            expect(
                stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
            ).eq(1);

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("bi6"),
                core,
            });
            await submitAnswer({ componentIdx: answerIdx, core });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(1);
            expect(stateVariables[answerIdx].stateValues.hasBeenCorrect).eq(
                true,
            );
            // The full-credit submission is not counted as incorrect.
            expect(
                stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
            ).eq(1);
        },
    );

    it(
        "number of awards credited, zero credits are triggered",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
        <mathInput name="mi1" />
        <mathInput name="mi2" />
        <mathInput name="mi3" />
        <answer numAwardsCredited="3" name="a">
          <award referencesAreResponses="$mi1 $mi2 $mi3" matchPartial name="right">
            <when>$mi1=x and $mi2=y and $mi3=z</when>
          </award>
          <award credit="0" name="NothingRight">
            <when>$mi1!=x and $mi2!=y and $mi3!=z</when>
          </award>
          <award credit="0" name="xWrongSpot">
            <when>$mi2=x or $mi3=x</when>
          </award>
          <award credit="0" name="yWrongSpot">
            <when>$mi1=y or $mi3=y</when>
          </award>
          <award credit="0" name="zWrongSpot">
            <when>$mi1=z or $mi2=z</when>
          </award>
          </answer>
  `;

            await test_answer_multiple_inputs({
                doenetML,
                answerName: "a",
                answers: [
                    {
                        values: ["", "", ""],
                        credit: 0,
                        awardsUsed: ["NothingRight"],
                    },
                    {
                        values: ["z", "", ""],
                        credit: 0,
                        awardsUsed: ["NothingRight", "zWrongSpot"],
                    },
                    {
                        values: ["z", "y", ""],
                        credit: 1 / 3,
                        awardsUsed: ["right", "zWrongSpot"],
                    },
                    {
                        values: ["z", "y", "x"],
                        credit: 1 / 3,
                        awardsUsed: ["right", "xWrongSpot", "zWrongSpot"],
                    },
                    {
                        values: ["y", "y", "x"],
                        credit: 1 / 3,
                        awardsUsed: ["right", "xWrongSpot", "yWrongSpot"],
                    },
                    {
                        values: ["y", "z", "x"],
                        credit: 0,
                        awardsUsed: [
                            "NothingRight",
                            "xWrongSpot",
                            "yWrongSpot",
                        ],
                    },
                    {
                        values: ["y", "y", "z"],
                        credit: 2 / 3,
                        awardsUsed: ["right", "yWrongSpot"],
                    },
                    {
                        values: ["x", "y", "z"],
                        credit: 1,
                        awardsUsed: ["right"],
                    },
                ],
                inputs: [
                    { type: "math", name: "mi1" },
                    { type: "math", name: "mi2" },
                    { type: "math", name: "mi3" },
                ],
            });
        },
    );

    it("answer with choiceInput inside invalid child logic", async () => {
        const doenetML = `
  <problem>
    <sideBySide>
    
      <choiceInput name='choice1'>
        <choice>1</choice>
        <choice>2</choice>
        <choice>3</choice>
        <choice>4</choice>
        <choice>5</choice>
      </choiceInput>
    
    </sideBySide>
    
    <answer name="answer1">
      <award><when>$choice1.selectedValue = 4</when></award>
    </answer>
  
  </problem>
  `;

        await test_choice_answer({
            doenetML,
            answers: [
                { choices: ["4"], credit: 1 },
                { choices: ["3"], credit: 0 },
            ],
            indexByName: {
                1: 1,
                2: 2,
                3: 3,
                4: 4,
                5: 5,
            },
            choiceInputName: "choice1",
            skipInitialCheck: true, // avoid dealing with case where start with math expressions for current responses
        });
    });

    it(
        "maximum number of attempts",
        { tags: [...principle("ANSWERS-1.4"), "internal"] },
        async () => {
            const doenetML = `<answer name="answer1" maxNumAttempts="2">x</answer>`;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x", credit: 1 },
                    { latex: "y", credit: 0 },
                    { latex: "x", credit: 0, submissionPrevented: true },
                    { latex: "y", credit: 0, submissionPrevented: true },
                ],
            });

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "y", credit: 0 },
                    { latex: "x", credit: 1 },
                    { latex: "y", credit: 1, submissionPrevented: true },
                    { latex: "x", credit: 1, submissionPrevented: true },
                ],
            });
        },
    );

    it(
        "numAttemptsLeft does not go negative when maxNumAttempts is reduced",
        { tags: [...principle("ANSWERS-1.4"), "internal"] },
        async () => {
            const doenetML = `
    <p>Attempt limit: <mathInput name="limit" prefill="3" /></p>
    <answer name="answer1" maxNumAttempts="$limit">x</answer>
  `;

            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            const answerIdx = await resolvePathToNodeIdx("answer1");
            const limitIdx = await resolvePathToNodeIdx("limit");

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const mathInputIdx =
                stateVariables[answerIdx].stateValues.inputChildren[0]
                    .componentIdx;
            expect(stateVariables[answerIdx].stateValues.numAttemptsLeft).eq(3);

            await updateMathInputValue({
                latex: "y",
                componentIdx: mathInputIdx,
                core,
            });
            await submitAnswer({ componentIdx: answerIdx, core });
            await updateMathInputValue({
                latex: "z",
                componentIdx: mathInputIdx,
                core,
            });
            await submitAnswer({ componentIdx: answerIdx, core });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(2);
            expect(stateVariables[answerIdx].stateValues.numAttemptsLeft).eq(1);

            await updateMathInputValue({
                latex: "1",
                componentIdx: limitIdx,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[answerIdx].stateValues.numAttemptsLeft).eq(0);
        },
    );

    describe(
        "host's maxNumAttempts flag",
        { tags: principle("ANSWERS-1.4") },
        () => {
            /**
             * Submit `answer1` with each response in turn, then report how many
             * submissions were counted, the attempts left, and whether it is
             * disabled.
             */
            async function submitResponses({
                doenetML,
                flags,
                responses,
                initialState,
            }: {
                doenetML: string;
                flags: Record<string, any>;
                responses: string[];
                initialState?: string;
            }) {
                const { core, resolvePathToNodeIdx, scoreState } =
                    await createTestCore({ doenetML, flags, initialState });
                const answerIdx = await resolvePathToNodeIdx("answer1");
                let stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const mathInputIdx =
                    stateVariables[answerIdx].stateValues.inputChildren[0]
                        .componentIdx;
                const initialNumAttemptsLeft =
                    stateVariables[answerIdx].stateValues.numAttemptsLeft;
                for (const latex of responses) {
                    await updateMathInputValue({
                        latex,
                        componentIdx: mathInputIdx,
                        core,
                    });
                    await submitAnswer({ componentIdx: answerIdx, core });
                }
                stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv = stateVariables[answerIdx].stateValues;
                return {
                    core,
                    scoreState,
                    initialNumAttemptsLeft,
                    numSubmissions: sv.numSubmissions,
                    numAttemptsLeft: sv.numAttemptsLeft,
                    disabled: sv.disabled,
                    maxNumAttempts: sv.maxNumAttempts,
                    inputDisabled:
                        stateVariables[mathInputIdx].stateValues.disabled,
                };
            }

            it(
                "caps an answer with no maxNumAttempts",
                { tags: ["internal"] },
                async () => {
                    const result = await submitResponses({
                        doenetML: `<answer name="answer1">x</answer>`,
                        flags: { maxNumAttempts: 2 },
                        responses: ["y", "z", "x"],
                    });
                    expect(result.initialNumAttemptsLeft).eq(2);
                    // The third submission is refused.
                    expect(result.numSubmissions).eq(2);
                    expect(result.numAttemptsLeft).eq(0);
                    expect(result.disabled).eq(true);
                    expect(result.inputDisabled).eq(true);
                    // The public limit reports the cap.
                    expect(result.maxNumAttempts).eq(2);
                },
            );

            it(
                "the author's smaller maxNumAttempts wins over the flag",
                { tags: ["internal"] },
                async () => {
                    const result = await submitResponses({
                        doenetML: `<answer name="answer1" maxNumAttempts="1">x</answer>`,
                        flags: { maxNumAttempts: 2 },
                        responses: ["y", "x"],
                    });
                    expect(result.initialNumAttemptsLeft).eq(1);
                    expect(result.numSubmissions).eq(1);
                    expect(result.numAttemptsLeft).eq(0);
                    expect(result.disabled).eq(true);
                },
            );

            it(
                "a larger flag does not raise the author's maxNumAttempts",
                { tags: ["internal"] },
                async () => {
                    const result = await submitResponses({
                        doenetML: `<answer name="answer1" maxNumAttempts="3">x</answer>`,
                        flags: { maxNumAttempts: 5 },
                        responses: ["a", "b", "c", "x"],
                    });
                    expect(result.initialNumAttemptsLeft).eq(3);
                    expect(result.numSubmissions).eq(3);
                    expect(result.numAttemptsLeft).eq(0);
                    expect(result.disabled).eq(true);
                },
            );

            for (const flagValue of [null, Infinity, undefined, "", "abc"]) {
                it(
                    `flag ${typeof flagValue === "string" ? `"${flagValue}"` : String(flagValue)} means no cap`,
                    { tags: ["internal"] },
                    async () => {
                        const result = await submitResponses({
                            doenetML: `<answer name="answer1">x</answer>`,
                            flags: { maxNumAttempts: flagValue },
                            responses: ["a", "b", "c", "d"],
                        });
                        expect(result.numSubmissions).eq(4);
                        expect(result.numAttemptsLeft).eq(Infinity);
                        expect(result.disabled).eq(false);
                    },
                );
            }

            it(
                "a numeric string flag is a cap; a fraction rounds down",
                { tags: ["internal"] },
                async () => {
                    const fromString = await submitResponses({
                        doenetML: `<answer name="answer1">x</answer>`,
                        flags: { maxNumAttempts: "1" },
                        responses: ["a", "b"],
                    });
                    expect(fromString.numSubmissions).eq(1);
                    expect(fromString.disabled).eq(true);

                    const fraction = await submitResponses({
                        doenetML: `<answer name="answer1">x</answer>`,
                        flags: { maxNumAttempts: 1.7 },
                        responses: ["a", "b"],
                    });
                    expect(fraction.initialNumAttemptsLeft).eq(1);
                    expect(fraction.numSubmissions).eq(1);
                },
            );

            it(
                "a flag of 0 allows no submissions",
                { tags: ["internal"] },
                async () => {
                    const result = await submitResponses({
                        doenetML: `<answer name="answer1">x</answer>`,
                        flags: { maxNumAttempts: 0 },
                        responses: ["x"],
                    });
                    expect(result.initialNumAttemptsLeft).eq(0);
                    expect(result.numSubmissions).eq(0);
                    expect(result.disabled).eq(true);
                },
            );

            it(
                "a flag of -Infinity allows no submissions",
                { tags: ["internal"] },
                async () => {
                    const result = await submitResponses({
                        doenetML: `<answer name="answer1">x</answer>`,
                        flags: { maxNumAttempts: -Infinity },
                        responses: ["x"],
                    });
                    expect(result.maxNumAttempts).eq(0);
                    expect(result.numSubmissions).eq(0);
                    expect(result.disabled).eq(true);
                },
            );

            it(
                "caps an answer whose maxNumAttempts is not a number",
                { tags: ["internal"] },
                async () => {
                    // `maxNumAttempts="x"` sets no limit of its own (the value is
                    // NaN), so the flag's cap applies.
                    const result = await submitResponses({
                        doenetML: `<answer name="answer1" maxNumAttempts="x">x</answer>`,
                        flags: { maxNumAttempts: 2 },
                        responses: ["a", "b", "c"],
                    });
                    expect(result.initialNumAttemptsLeft).eq(2);
                    expect(result.numSubmissions).eq(2);
                    expect(result.numAttemptsLeft).eq(0);
                    expect(result.disabled).eq(true);
                    expect(result.maxNumAttempts).eq(2);
                },
            );

            // Before the flag, `maxNumAttempts` was the attribute's own state
            // variable and could be changed by the document; it still can.
            for (const { attr, flags, expected } of [
                { attr: "", flags: {}, expected: 1 },
                { attr: ` maxNumAttempts="$n"`, flags: {}, expected: 1 },
                {
                    attr: ` maxNumAttempts="$n"`,
                    flags: { maxNumAttempts: 2 },
                    expected: 1,
                },
                { attr: "", flags: { maxNumAttempts: 2 }, expected: 1 },
            ]) {
                it(`an updateValue can change maxNumAttempts (attribute "${attr}", flags ${JSON.stringify(flags)})`, async () => {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `
    <number name="n">3</number>
    <answer name="ans"${attr}>x</answer>
    <updateValue name="uv" target="$ans.maxNumAttempts" newValue="1" />
  `,
                            flags,
                        },
                    );
                    const ansIdx = await resolvePathToNodeIdx("ans");
                    await updateValue({
                        componentIdx: await resolvePathToNodeIdx("uv"),
                        core,
                    });
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const sv = stateVariables[ansIdx].stateValues;
                    expect(sv.maxNumAttempts).eq(expected);
                    expect(sv.numAttemptsLeft).eq(expected);
                    if (attr) {
                        // The change reaches the referenced number.
                        expect(
                            stateVariables[await resolvePathToNodeIdx("n")]
                                .stateValues.value,
                        ).eq(1);
                    }
                });
            }

            it("an updateValue cannot raise maxNumAttempts above the flag", async () => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
    <answer name="ans" maxNumAttempts="1">x</answer>
    <updateValue name="uv" target="$ans.maxNumAttempts" newValue="5" />
  `,
                    flags: { maxNumAttempts: 2 },
                });
                const ansIdx = await resolvePathToNodeIdx("ans");
                await updateValue({
                    componentIdx: await resolvePathToNodeIdx("uv"),
                    core,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(stateVariables[ansIdx].stateValues.maxNumAttempts).eq(2);
                expect(stateVariables[ansIdx].stateValues.numAttemptsLeft).eq(
                    2,
                );
            });

            // A changed limit is a whole number, with or without the attribute:
            // the attribute's `<integer>` rounds a write, and so does the stored
            // value used without one.
            for (const attr of ["", ` maxNumAttempts="5"`]) {
                it(`an updateValue to a fraction rounds maxNumAttempts (attribute "${attr}")`, async () => {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `
    <answer name="ans"${attr}>x</answer>
    <section name="sec" sectionWideCheckWork${attr}>
        <answer>x</answer>
    </section>
    <updateValue name="uv1" target="$ans.maxNumAttempts" newValue="2.5" type="number" />
    <updateValue name="uv2" target="$sec.maxNumAttempts" newValue="2.5" type="number" />
    <p name="p">$ans.maxNumAttempts</p>
  `,
                        },
                    );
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
                    for (const name of ["ans", "sec"]) {
                        const sv =
                            stateVariables[await resolvePathToNodeIdx(name)]
                                .stateValues;
                        expect(sv.maxNumAttempts).eq(3);
                        expect(sv.numAttemptsLeft).eq(3);
                    }
                    expect(
                        stateVariables[await resolvePathToNodeIdx("p")]
                            .stateValues.text,
                    ).eq("3");
                });
            }

            for (const flags of [{ maxNumAttempts: 2 }, {}]) {
                it(`$ans.maxNumAttempts reports the limit that applies (flags ${JSON.stringify(flags)})`, async () => {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `
    <answer name="ans" maxNumAttempts="3">x</answer>
    <p name="p">You have $ans.maxNumAttempts attempts; $ans.numAttemptsLeft left.</p>
  `,
                            flags,
                        },
                    );
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const expected = "maxNumAttempts" in flags ? 2 : 3;
                    expect(
                        stateVariables[await resolvePathToNodeIdx("p")]
                            .stateValues.text,
                    ).eq(`You have ${expected} attempts; ${expected} left.`);
                });
            }

            it("a maxNumAttempts changed by an updateValue survives a reload", async () => {
                // With no attribute, the changed limit is a stored value.
                const doenetML = `
    <answer name="ans">x</answer>
    <updateValue name="uv" target="$ans.maxNumAttempts" newValue="1" />
  `;
                const first = await createTestCore({ doenetML });
                await updateValue({
                    componentIdx: await first.resolvePathToNodeIdx("uv"),
                    core: first.core,
                });
                await first.core.saveImmediately();

                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                    initialState: first.scoreState.state,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv =
                    stateVariables[await resolvePathToNodeIdx("ans")]
                        .stateValues;
                expect(sv.maxNumAttempts).eq(1);
                expect(sv.numAttemptsLeft).eq(1);
            });

            it(
                "the cap still holds after reloading saved state",
                { tags: ["internal"] },
                async () => {
                    const doenetML = `<answer name="answer1">x</answer>`;
                    const first = await submitResponses({
                        doenetML,
                        flags: { maxNumAttempts: 2 },
                        responses: ["y"],
                    });
                    expect(first.numAttemptsLeft).eq(1);
                    await first.core.saveImmediately();

                    const reloaded = await submitResponses({
                        doenetML,
                        flags: { maxNumAttempts: 2 },
                        responses: ["z", "x"],
                        initialState: first.scoreState.state,
                    });
                    expect(reloaded.initialNumAttemptsLeft).eq(1);
                    expect(reloaded.numSubmissions).eq(2);
                    expect(reloaded.numAttemptsLeft).eq(0);
                    expect(reloaded.disabled).eq(true);
                },
            );
        },
    );

    it(
        "disable after correct",
        { tags: [...principle("INHERITANCE-1.10"), "internal"] },
        async () => {
            const doenetML = `<answer name="answer1" disableAfterCorrect>x</answer>`;

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "x", credit: 1 },
                    { latex: "y", credit: 1, submissionPrevented: true },
                    { latex: "x", credit: 1, submissionPrevented: true },
                    { latex: "y", credit: 1, submissionPrevented: true },
                ],
            });

            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "y", credit: 0 },
                    { latex: "x", credit: 1 },
                    { latex: "y", credit: 1, submissionPrevented: true },
                    { latex: "x", credit: 1, submissionPrevented: true },
                ],
            });
        },
    );

    it("award based on choice text", async () => {
        const doenetML = `
  <answer name="answer1">
    <choiceInput name="ci">
      <choice name="ca">cat</choice>
      <choice credit="1">dog</choice>
      <choice>monkey</choice>
    </choiceInput>
    <award><when>$ci = $ca.text</when></award>
  </answer>
  `;

        await test_choice_answer({
            doenetML,
            answers: [
                { choices: ["dog"], credit: 0 },
                { choices: ["cat"], credit: 1 },
                { choices: ["monkey"], credit: 0 },
            ],
            indexByName: {
                cat: 1,
                dog: 2,
                monkey: 3,
            },
            choiceInputName: "ci",
        });
    });

    it(
        "error expressions are not matched",
        { tags: ["internal"] },
        async () => {
            await test_math_answer({
                doenetML: `<answer name="answer1">x^</answer>`,
                answers: [
                    { latex: "", credit: 0 },
                    { latex: "x^", credit: 0 },
                    { latex: "x^2", credit: 0 },
                ],
            });

            await test_math_answer({
                doenetML: `<answer name="answer1" symbolicEquality>x^</answer>`,
                answers: [
                    { latex: "", credit: 0 },
                    { latex: "x^", credit: 0 },
                    { latex: "x^2", credit: 0 },
                ],
            });
        },
    );

    it(
        "answer-level symbolicEquality propagates to an explicit award",
        { tags: ["internal"] },
        async () => {
            // symbolicEquality is set on the <answer>, not on the <award>.
            // The award's symbolicEquality falls back to the answer's value,
            // so a numerically-equal but syntactically-different response
            // (commuted terms, or the factored form) is rejected. Without the
            // fall-back, the default numerical checker would give full credit
            // to all three responses below.
            await test_math_answer({
                doenetML: `
<answer name="answer1" symbolicEquality>
    <award>x^2 + 2x + 1</award>
</answer>
  `,
                answers: [
                    { latex: "x^2+2x+1", credit: 1 },
                    { latex: "1+2x+x^2", credit: 0 },
                    { latex: "(x+1)^2", credit: 0 },
                ],
            });
        },
    );

    it(
        "answer-level allowedErrorInNumbers propagates to an explicit award",
        { tags: ["internal"] },
        async () => {
            // allowedErrorInNumbers is set on the <answer>, not on the <award>.
            // The default tolerance is 0 (exact match), so 100.5 earns credit
            // only because the award inherits the answer's 1% tolerance; 102 is
            // outside that tolerance and earns nothing.
            await test_math_answer({
                doenetML: `
<answer name="answer1" allowedErrorInNumbers="0.01">
    <award>100</award>
</answer>
  `,
                answers: [
                    { latex: "100", credit: 1 },
                    { latex: "100.5", credit: 1 },
                    { latex: "102", credit: 0 },
                ],
            });
        },
    );

    it(
        "default is to split symbols, sugared answer",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
<answer name="answer1">xyz</answer>
  `;
            await test_math_answer({
                doenetML,
                answers: [
                    {
                        latex: "xyza",
                        credit: 0,
                    },
                    { latex: "xyz", credit: 1 },
                    { latex: "x y z", credit: 1 },
                ],
            });
        },
    );

    it(
        "default is to split symbols, shortcut award, sugared math",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
<answer name="answer1"><award>xyz</award></answer>
  `;
            await test_math_answer({
                doenetML,
                answers: [
                    {
                        latex: "xyza",
                        credit: 0,
                    },
                    { latex: "xyz", credit: 1 },
                    { latex: "x y z", credit: 1 },
                ],
            });
        },
    );

    it(
        "default is to split symbols, explicit mathInput and math",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
<answer name="answer1">
    <mathInput name="mi" />
    <award><math>xyz</math></award>
</answer>
  `;
            await test_math_answer({
                doenetML,
                answers: [
                    {
                        latex: "xyza",
                        credit: 0,
                    },
                    { latex: "xyz", credit: 1 },
                    { latex: "x y z", credit: 1 },
                ],
            });
        },
    );

    it(
        "with split symbols, specified directly on mathInput and math",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
<p>split symbols: <booleanInput name="split" /></p>
<p>Answer: <math name="ans" splitSymbols="$split">xyz</math></p>
<answer name="answer1">
    <mathInput name="mi" splitSymbols="$ans.splitSymbols" />
    <award>$ans</award>
</answer>
  `;
            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "xyz", credit: 1, overrideResponse: "xyz" },
                    { latex: "x y z", credit: 0 },
                    {
                        latex: "xyza",
                        credit: 0,
                        preAction: {
                            type: "boolean",
                            value: "true",
                            name: "split",
                        },
                    },
                    { latex: "xyz", credit: 1 },
                    { latex: "x y z", credit: 1 },
                    {
                        latex: "xyzb",
                        credit: 0,
                        preAction: {
                            type: "boolean",
                            value: "false",
                            name: "split",
                        },
                        overrideResponse: "xyzb",
                    },
                    { latex: "xyz", credit: 1, overrideResponse: "xyz" },
                    { latex: "x y z", credit: 0 },
                ],
            });
        },
    );

    it(
        "with split symbols, sugared answer",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
<p>split symbols: <booleanInput name="split" /></p>
<answer splitSymbols="$split" name="answer1">xyz</answer>
  `;
            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "xyz", credit: 1, overrideResponse: "xyz" },
                    { latex: "x y z", credit: 0 },
                    {
                        latex: "xyza",
                        credit: 0,
                        preAction: {
                            type: "boolean",
                            value: "true",
                            name: "split",
                        },
                    },
                    { latex: "xyz", credit: 1 },
                    { latex: "x y z", credit: 1 },
                    {
                        latex: "xyzb",
                        credit: 0,
                        preAction: {
                            type: "boolean",
                            value: "false",
                            name: "split",
                        },
                        overrideResponse: "xyzb",
                    },
                    { latex: "xyz", credit: 1, overrideResponse: "xyz" },
                    { latex: "x y z", credit: 0 },
                ],
            });
        },
    );

    it(
        "with split symbols, shortcut award, sugared math",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
  <p>split symbols: <booleanInput name="split" /></p>
  <answer splitSymbols="$split" name="answer1">
    <award>xyz</award>
  </answer>
  `;
            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "xyz", credit: 1, overrideResponse: "xyz" },
                    { latex: "x y z", credit: 0 },
                    {
                        latex: "xyza",
                        credit: 0,
                        preAction: {
                            type: "boolean",
                            value: "true",
                            name: "split",
                        },
                    },
                    { latex: "xyz", credit: 1 },
                    { latex: "x y z", credit: 1 },
                    {
                        latex: "xyzb",
                        credit: 0,
                        preAction: {
                            type: "boolean",
                            value: "false",
                            name: "split",
                        },
                        overrideResponse: "xyzb",
                    },
                    { latex: "xyz", credit: 1, overrideResponse: "xyz" },
                    { latex: "x y z", credit: 0 },
                ],
            });
        },
    );

    it(
        "with split symbols, explicit mathInput and math, but inferred split symbols",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
  <p>split symbols: <booleanInput name="split" /></p>
  <answer splitSymbols="$split" name="answer1">
    <mathInput name="mi" />
    <award><math name="ans">xyz</math></award>
  </answer>
  `;
            await test_math_answer({
                doenetML,
                answers: [
                    { latex: "xyz", credit: 1, overrideResponse: "xyz" },
                    { latex: "x y z", credit: 0 },
                    {
                        latex: "xyza",
                        credit: 0,
                        preAction: {
                            type: "boolean",
                            value: "true",
                            name: "split",
                        },
                    },
                    { latex: "xyz", credit: 1 },
                    { latex: "x y z", credit: 1 },
                    {
                        latex: "xyzb",
                        credit: 0,
                        preAction: {
                            type: "boolean",
                            value: "false",
                            name: "split",
                        },
                        overrideResponse: "xyzb",
                    },
                    { latex: "xyz", credit: 1, overrideResponse: "xyz" },
                    { latex: "x y z", credit: 0 },
                ],
            });
        },
    );

    it("justSubmitted with expression containing NaN", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <answer name="a"><mathInput name="mi" /><award><math><number>0/0</number>+1</math></award></answer>
   `,
        });

        await updateMathInputValue({
            latex: "x",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });

        // submit
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("a"),
            core,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(0);
    });

    it("copy justSubmitted attribute", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <answer name="ans">
    <mathInput name="mi" />
    <award>1</award>
  </answer>
  <conditionalContent condition="$ans.justSubmitted" name="cond"><p name="note">The answer was just submitted.</p></conditionalContent>
   `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("cond")].replacements,
        ).eqls([]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .creditAchieved,
        ).eq(0);

        // submit
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        // The case shown. An index after a `<conditionalContent>` reaches
        // into what it shows (CHOICES-1.8), so no path names the case; it is the
        // same group while it is withheld below.
        const caseIdx = await instanceOf(core, resolvePathToNodeIdx, "cond");
        expect(caseIdx).not.eq(-1);
        expect(
            stateVariables[await resolvePathToNodeIdx("cond")].replacements,
        ).eqls([
            {
                componentIdx: caseIdx,
                componentType: "group",
            },
        ]);
        expect(
            stateVariables[await resolvePathToNodeIdx("cond")]
                .replacementsToWithhold,
        ).eq(0);

        expect(
            stateVariables[await resolvePathToNodeIdx("cond.note")].stateValues
                .text,
        ).eq("The answer was just submitted.");
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .creditAchieved,
        ).eq(0);

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("cond")].replacements,
        ).eqls([
            {
                componentIdx: caseIdx,
                componentType: "group",
            },
        ]);
        expect(
            stateVariables[await resolvePathToNodeIdx("cond")]
                .replacementsToWithhold,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .creditAchieved,
        ).eq(0);

        // submit
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("cond")]
                .replacementsToWithhold,
        ).eq(0);
        expect(
            stateVariables[await resolvePathToNodeIdx("cond")].replacements,
        ).eqls([
            {
                componentIdx: caseIdx,
                componentType: "group",
            },
        ]);
        expect(
            stateVariables[await resolvePathToNodeIdx("cond")]
                .replacementsToWithhold,
        ).eq(0);
        expect(
            stateVariables[await resolvePathToNodeIdx("cond.note")].stateValues
                .text,
        ).eq("The answer was just submitted.");
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .creditAchieved,
        ).eq(1);

        await updateMathInputImmediateValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await updateMathInputImmediateValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("cond")].replacements,
        ).eqls([
            {
                componentIdx: caseIdx,
                componentType: "group",
            },
        ]);
        expect(
            stateVariables[await resolvePathToNodeIdx("cond")]
                .replacementsToWithhold,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .creditAchieved,
        ).eq(1);
    });

    it.skip("empty mathLists always equal", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <answer name="ans1">
        <award>
            <when>
            <mathList/> = <mathList/>
            </when>
        </award>
    </answer>
    <answer name="ans2">
        <award>
        <when unorderedCompare>
            <mathList/> = <mathList/>
        </when>
        </award>
    </answer>
    <answer name="ans3">
        <award>
        <when matchPartial>
            <mathList/> = <mathList/>
        </when>
        </award>
    </answer>
    <answer name="ans4">
        <award>
        <when unorderedCompare matchPartial>
            <mathList/> = <mathList/>
        </when>
        </award>
    </answer>`,
        });

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans1"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans2"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans3"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans4"),
            core,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans3")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans4")].stateValues
                .creditAchieved,
        ).eq(1);
    });

    it("cannot change submitted or changed response", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <answer name="a"><mathInput name="mia" />x</answer>

  <p>Current Response: <math extend="$a.currentResponse" name="cr" /></p>
  <p>Submitted Response: <math extend="$a.submittedResponse" name="sr" /></p>
  
  <p>Change current response: <mathInput bindValueTo="$a.currentResponse" name="micr" /></p>
  <p>Change submitted response: <mathInput bindValueTo="$a.submittedResponse" name="misr"  /></p>
   `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("cr")].stateValues.value
                .tree,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("sr")].stateValues.value
                .tree,
        ).eq("\uff3f");

        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("micr"),
            core,
        });
        await updateMathInputValue({
            latex: "z",
            componentIdx: await resolvePathToNodeIdx("misr"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("cr")].stateValues.value
                .tree,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("sr")].stateValues.value
                .tree,
        ).eq("\uff3f");

        // submit response
        await updateMathInputValue({
            latex: "x",
            componentIdx: await resolvePathToNodeIdx("mia"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("a"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("cr")].stateValues.value
                .tree,
        ).eq("x");
        expect(
            stateVariables[await resolvePathToNodeIdx("sr")].stateValues.value
                .tree,
        ).eq("x");

        // cannot change from mathInputs

        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("micr"),
            core,
        });
        await updateMathInputValue({
            latex: "z",
            componentIdx: await resolvePathToNodeIdx("misr"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("cr")].stateValues.value
                .tree,
        ).eq("x");
        expect(
            stateVariables[await resolvePathToNodeIdx("sr")].stateValues.value
                .tree,
        ).eq("x");
    });

    it(
        "answer award with sugared string, copy award and overwrite properties",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
<answer name="an">
    <award name="aw">1.1</award>
    <award copy="$aw" name="aw2" credit="0.5" allowedErrorInNumbers="0.001" />
</answer>
  `;

            await test_math_answer({
                doenetML,
                answerName: "an",
                answers: [
                    { latex: "", credit: 0, awardsUsed: [] },
                    { latex: "1.1", credit: 1, awardsUsed: ["aw"] },
                    { latex: "1.11", credit: 0, awardsUsed: [] },
                    { latex: "1.101", credit: 0.5, awardsUsed: ["aw2"] },
                ],
            });
        },
    );

    it(
        "answer award with full award, copy award and overwrite properties",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
<answer name="an">
    <mathInput name="mi" />
    <award name="aw"><when>$mi=1.1</when></award>
    <award copy="$aw" name="aw2" credit="0.5" allowedErrorInNumbers="0.001" />
</answer>
  `;

            await test_math_answer({
                doenetML,
                answerName: "an",
                answers: [
                    { latex: "", credit: 0, awardsUsed: [] },
                    { latex: "1.1", credit: 1, awardsUsed: ["aw"] },
                    { latex: "1.11", credit: 0, awardsUsed: [] },
                    { latex: "1.101", credit: 0.5, awardsUsed: ["aw2"] },
                ],
            });
        },
    );

    it("copied answer mirrors original", { tags: ["internal"] }, async () => {
        const doenetML = `
  <answer name="ans1">x+y</answer>
  <answer extend="$ans1" name="ans2" />
  `;

        let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });

        let stateVariables = await core.returnAllStateVariables(false, true);

        const mathInput1Idx =
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .inputChildren[0].componentIdx;

        const mathInput2Idx =
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .inputChildren[0].componentIdx;

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["\uff3f"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .submittedResponses,
        ).eqls([]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["\uff3f"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .submittedResponses,
        ).eqls([]);

        // Type correct answer in first blank
        await updateMathInputValue({
            latex: "x+y",
            componentIdx: mathInput1Idx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .submittedResponses,
        ).eqls([]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .submittedResponses,
        ).eqls([]);

        // submit second answer
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);

        // type incorrect answer into second blank
        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInput2Idx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);

        // submit first answer
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
    });

    it("copy answer with no link", { tags: ["internal"] }, async () => {
        const doenetML = `
  <answer name="ans1">x+y</answer>
  <answer copy="$ans1" name="ans2" />
  `;

        let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });

        let stateVariables = await core.returnAllStateVariables(false, true);

        const mathInput1Idx =
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .inputChildren[0].componentIdx;

        const mathInput2Idx =
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .inputChildren[0].componentIdx;

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["\uff3f"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .submittedResponses,
        ).eqls([]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["\uff3f"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .submittedResponses,
        ).eqls([]);

        // Type correct answer in first blank
        await updateMathInputValue({
            latex: "x+y",
            componentIdx: mathInput1Idx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .submittedResponses,
        ).eqls([]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["\uff3f"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .submittedResponses,
        ).eqls([]);

        // submit first answer
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["\uff3f"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .submittedResponses,
        ).eqls([]);

        // type correct answer into second blank
        await updateMathInputValue({
            latex: "x+y",
            componentIdx: mathInput2Idx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .submittedResponses,
        ).eqls([]);

        // submit second answer
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);

        // type incorrect answer into second blank
        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInput2Idx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);

        // submit second answer
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);

        // type incorrect answer into first blank
        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInput1Idx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(1);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls([["+", "x", "y"]]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);

        // submit first answer
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans1")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .justSubmitted,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                .creditAchieved,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.currentResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("ans2")
            ].stateValues.submittedResponses.map((x: Expression) => x.tree),
        ).eqls(["x"]);
    });

    it(
        "credit achieved not calculated before submit",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <answer name="ans">
    <award name="aw1">x^2-2x+3</award>
    <award name="aw2" credit="0.5" numSignErrorsMatched="1">x^2-2x+3</award>
  </answer>

  `,
            });

            function check_have_getter(
                stateVarObj: Record<string, any>,
                have_getter = true,
            ) {
                expect(
                    Boolean(
                        //@ts-ignore
                        Object.getOwnPropertyDescriptor(stateVarObj, "value")
                            .get || stateVarObj.immutable,
                    ),
                ).eq(have_getter);
            }

            let components: Record<string, any> = core.core!.components || {};

            const ansIdx = await resolvePathToNodeIdx("ans");
            const mathInputIdx =
                components[ansIdx].stateValues.inputChildren[0].componentIdx;

            expect(components[ansIdx].stateValues.justSubmitted).eq(false);
            expect(components[ansIdx].stateValues.creditAchieved).eq(0);
            expect(
                (await components[ansIdx].stateValues.currentResponses).map(
                    (x: Expression) => x.tree,
                ),
            ).eqls(["\uff3f"]);
            expect(
                await components[ansIdx].stateValues.submittedResponses,
            ).eqls([]);

            const award1Idx = await resolvePathToNodeIdx("aw1");
            const award2Idx = await resolvePathToNodeIdx("aw2");

            expect(await components[award1Idx].stateValues.creditAchieved).eq(
                0,
            );
            expect(
                await components[award1Idx].stateValues.fractionSatisfied,
            ).eq(0);
            expect(await components[award2Idx].stateValues.creditAchieved).eq(
                0,
            );
            expect(
                await components[award2Idx].stateValues.fractionSatisfied,
            ).eq(0);

            //check that have getters for creditAchievedIfSubmit/fractionSatisfiedIfSubmit

            check_have_getter(
                components[award1Idx].state.creditAchievedIfSubmit,
            );
            check_have_getter(
                components[award1Idx].state.fractionSatisfiedIfSubmit,
            );
            check_have_getter(
                components[award2Idx].state.creditAchievedIfSubmit,
            );
            check_have_getter(
                components[award2Idx].state.fractionSatisfiedIfSubmit,
            );
            check_have_getter(components[ansIdx].state.creditAchievedIfSubmit);

            // type correct answer
            await updateMathInputValue({
                latex: "x^2-2x+3",
                componentIdx: mathInputIdx,
                core,
            });

            expect(components[ansIdx].stateValues.justSubmitted).eq(false);
            expect(components[ansIdx].stateValues.creditAchieved).eq(0);
            expect(
                (await components[ansIdx].stateValues.currentResponses).map(
                    (x: Expression) => cleanLatex(x.toLatex()),
                ),
            ).eqls(["x^{2}-2x+3"]);
            expect(
                await components[ansIdx].stateValues.submittedResponses,
            ).eqls([]);
            expect(await components[award1Idx].stateValues.creditAchieved).eq(
                0,
            );
            expect(
                await components[award1Idx].stateValues.fractionSatisfied,
            ).eq(0);
            expect(await components[award2Idx].stateValues.creditAchieved).eq(
                0,
            );
            expect(
                await components[award2Idx].stateValues.fractionSatisfied,
            ).eq(0);

            //check that still have getters for creditAchievedIfSubmit/fractionSatisfiedIfSubmit

            check_have_getter(
                components[award1Idx].state.creditAchievedIfSubmit,
            );
            check_have_getter(
                components[award1Idx].state.fractionSatisfiedIfSubmit,
            );
            check_have_getter(
                components[award2Idx].state.creditAchievedIfSubmit,
            );
            check_have_getter(
                components[award2Idx].state.fractionSatisfiedIfSubmit,
            );
            check_have_getter(components[ansIdx].state.creditAchievedIfSubmit);

            //  submit

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans"),
                core,
            });

            expect(components[ansIdx].stateValues.justSubmitted).eq(true);
            expect(components[ansIdx].stateValues.creditAchieved).eq(1);
            expect(
                (await components[ansIdx].stateValues.currentResponses).map(
                    (x: Expression) => cleanLatex(x.toLatex()),
                ),
            ).eqls(["x^{2}-2x+3"]);
            expect(
                (await components[ansIdx].stateValues.submittedResponses).map(
                    (x: Expression) => cleanLatex(x.toLatex()),
                ),
            ).eqls(["x^{2}-2x+3"]);

            // check that no longer have getters for creditAchievedIfSubmit/fractionSatisfiedIfSubmit

            check_have_getter(
                components[award1Idx].state.creditAchievedIfSubmit,
                false,
            );
            check_have_getter(
                components[award1Idx].state.fractionSatisfiedIfSubmit,
                false,
            );
            check_have_getter(
                components[award2Idx].state.creditAchievedIfSubmit,
                false,
            );
            check_have_getter(
                components[award2Idx].state.fractionSatisfiedIfSubmit,
                false,
            );
            check_have_getter(
                components[ansIdx].state.creditAchievedIfSubmit,
                false,
            );

            expect(components[award1Idx].stateValues.creditAchievedIfSubmit).eq(
                1,
            );
            expect(
                components[award1Idx].stateValues.fractionSatisfiedIfSubmit,
            ).eq(1);
            expect(components[award2Idx].stateValues.creditAchievedIfSubmit).eq(
                0.5,
            );
            expect(
                components[award2Idx].stateValues.fractionSatisfiedIfSubmit,
            ).eq(1);
            expect(components[ansIdx].stateValues.creditAchievedIfSubmit).eq(1);

            // type partially correct answer
            await updateMathInputValue({
                latex: "x^2-2x-3",
                componentIdx: mathInputIdx,
                core,
            });

            expect(components[ansIdx].stateValues.justSubmitted).eq(false);
            expect(components[ansIdx].stateValues.creditAchieved).eq(1);
            expect(
                (await components[ansIdx].stateValues.currentResponses).map(
                    (x: Expression) => cleanLatex(x.toLatex()),
                ),
            ).eqls(["x^{2}-2x-3"]);
            expect(
                (await components[ansIdx].stateValues.submittedResponses).map(
                    (x: Expression) => cleanLatex(x.toLatex()),
                ),
            ).eqls(["x^{2}-2x+3"]);
            expect(await components[award1Idx].stateValues.creditAchieved).eq(
                1,
            );
            expect(
                await components[award1Idx].stateValues.fractionSatisfied,
            ).eq(1);
            expect(await components[award2Idx].stateValues.creditAchieved).eq(
                0.5,
            );
            expect(
                await components[award2Idx].stateValues.fractionSatisfied,
            ).eq(1);

            //check that still have getters for creditAchievedIfSubmit/fractionSatisfiedIfSubmit

            check_have_getter(
                components[award1Idx].state.creditAchievedIfSubmit,
            );
            check_have_getter(
                components[award1Idx].state.fractionSatisfiedIfSubmit,
            );
            check_have_getter(
                components[award2Idx].state.creditAchievedIfSubmit,
            );
            check_have_getter(
                components[award2Idx].state.fractionSatisfiedIfSubmit,
            );
            check_have_getter(components[ansIdx].state.creditAchievedIfSubmit);

            // submit

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans"),
                core,
            });

            expect(components[ansIdx].stateValues.justSubmitted).eq(true);
            expect(components[ansIdx].stateValues.creditAchieved).eq(0.5);
            expect(
                (await components[ansIdx].stateValues.currentResponses).map(
                    (x: Expression) => cleanLatex(x.toLatex()),
                ),
            ).eqls(["x^{2}-2x-3"]);
            expect(
                (await components[ansIdx].stateValues.submittedResponses).map(
                    (x: Expression) => cleanLatex(x.toLatex()),
                ),
            ).eqls(["x^{2}-2x-3"]);

            // check that no longer have getters for creditAchievedIfSubmit/fractionSatisfiedIfSubmit

            check_have_getter(
                components[award1Idx].state.creditAchievedIfSubmit,
                false,
            );
            check_have_getter(
                components[award1Idx].state.fractionSatisfiedIfSubmit,
                false,
            );
            check_have_getter(
                components[award2Idx].state.creditAchievedIfSubmit,
                false,
            );
            check_have_getter(
                components[award2Idx].state.fractionSatisfiedIfSubmit,
                false,
            );
            check_have_getter(
                components[ansIdx].state.creditAchievedIfSubmit,
                false,
            );

            expect(components[award1Idx].stateValues.creditAchievedIfSubmit).eq(
                0,
            );
            expect(
                components[award1Idx].stateValues.fractionSatisfiedIfSubmit,
            ).eq(0);
            expect(components[award2Idx].stateValues.creditAchievedIfSubmit).eq(
                0.5,
            );
            expect(
                components[award2Idx].stateValues.fractionSatisfiedIfSubmit,
            ).eq(1);
            expect(components[ansIdx].stateValues.creditAchievedIfSubmit).eq(
                0.5,
            );
        },
    );

    it("short award and full award combined", async () => {
        const doenetML = `
  <graph>
    <point name="P" />
  </graph>
  <answer numAwardsCredited="2" name="a">
    <mathInput name="mi" />
    <award credit="0.6"><math>x^2</math></award>
    <award credit="0.4" referencesAreResponses="$P.x">
      <when>$P.x > 0</when>
    </award>
  </answer>
  `;

        await test_action_answer({
            doenetML,
            answerName: "a",
            originalEffectiveResponses: ["\uff3f", 0],
            answers: [
                {
                    preAction: {
                        type: "math",
                        name: "mi",
                        value: "x^2",
                    },
                    actionArgs: { x: 0, y: 0 },
                    actionName: "movePoint",
                    actionComponentName: "P",
                    effectiveResponses: [["^", "x", 2], 0],
                    credit: 0.6,
                },
                {
                    actionArgs: { x: 2, y: -7 },
                    actionName: "movePoint",
                    actionComponentName: "P",
                    effectiveResponses: [["^", "x", 2], 2],
                    credit: 1,
                },
                {
                    preAction: {
                        type: "math",
                        name: "mi",
                        value: "y^2",
                    },
                    actionArgs: { x: 2, y: -7 },
                    actionName: "movePoint",
                    actionComponentName: "P",
                    effectiveResponses: [["^", "y", 2], 2],
                    credit: 0.4,
                },
            ],
        });
    });

    it("derivative works without award", { tags: ["internal"] }, async () => {
        const doenetML = `
What is the derivative of <function name="f">x^2</function>?
<answer name="answer1"><derivative>$f</derivative></answer>
  `;
        await test_math_answer({
            doenetML,
            answers: [
                { latex: "2x", credit: 1 },
                { latex: "2x/2", credit: 0 },
            ],
        });
    });

    it("case-insensitive match, math", { tags: ["internal"] }, async () => {
        await test_math_answer({
            doenetML: `<answer name="defSugar">x+Y</answer>`,
            answers: [
                { latex: "x+y", credit: 0 },
                { latex: "x+Y", credit: 1 },
                { latex: "X+Y", credit: 0 },
                { latex: "X", credit: 0 },
                { latex: "X+y", credit: 0 },
            ],
            answerName: "defSugar",
        });

        await test_math_answer({
            doenetML: `<answer caseInsensitiveMatch name="insSugar">x+Y</answer>`,
            answers: [
                { latex: "x+y", credit: 1 },
                { latex: "x+Y", credit: 1 },
                { latex: "X+Y", credit: 1 },
                { latex: "X", credit: 0 },
                { latex: "X+y", credit: 1 },
            ],
            answerName: "insSugar",
        });

        await test_math_answer({
            doenetML: `
    <answer name="shortAwards">
      <award>x+Y</award>
      <award caseInsensitiveMatch credit="0.5">x+Y</award>
    </answer>`,
            answers: [
                { latex: "x+y", credit: 0.5 },
                { latex: "x+Y", credit: 1 },
                { latex: "X+Y", credit: 0.5 },
                { latex: "X", credit: 0 },
                { latex: "X+y", credit: 0.5 },
            ],
            answerName: "shortAwards",
        });

        await test_math_answer({
            doenetML: `
    <answer name="full">
      <mathInput name="mi" />
      <award><when>$mi = x+Y</when></award>
      <award credit="0.5"><when caseInsensitiveMatch>$mi = x+Y</when></award>
    </answer>`,
            answers: [
                { latex: "x+y", credit: 0.5 },
                { latex: "x+Y", credit: 1 },
                { latex: "X+Y", credit: 0.5 },
                { latex: "X", credit: 0 },
                { latex: "X+y", credit: 0.5 },
            ],
            answerName: "full",
        });
    });

    it("case-insensitive match, text", { tags: ["internal"] }, async () => {
        await test_text_answer({
            doenetML: `<answer type="text" name="defSugar">Hello there!</answer>`,
            answers: [
                { text: "hello there!", credit: 0 },
                { text: "Hello there!", credit: 1 },
                { text: "Hello There!", credit: 0 },
                { text: "Hello", credit: 0 },
                { text: "hello There!", credit: 0 },
            ],
            answerName: "defSugar",
        });

        await test_text_answer({
            doenetML: `<answer type="text" caseInsensitiveMatch name="insSugar">Hello there!</answer>`,
            answers: [
                { text: "hello there!", credit: 1 },
                { text: "Hello there!", credit: 1 },
                { text: "Hello There!", credit: 1 },
                { text: "Hello", credit: 0 },
                { text: "hello There!", credit: 1 },
            ],
            answerName: "insSugar",
        });

        await test_text_answer({
            doenetML: `
    <answer type="text" name="shortAwards">
      <award>Hello there!</award>
      <award caseInsensitiveMatch credit="0.5">Hello there!</award>
    </answer>`,
            answers: [
                { text: "hello there!", credit: 0.5 },
                { text: "Hello there!", credit: 1 },
                { text: "Hello There!", credit: 0.5 },
                { text: "Hello", credit: 0 },
                { text: "hello There!", credit: 0.5 },
            ],
            answerName: "shortAwards",
        });

        await test_text_answer({
            doenetML: `
    <answer name="full">
      <textInput name="ti" />
      <award><when>$ti = <text>Hello there!</text></when></award>
      <award credit="0.5"><when caseInsensitiveMatch>$ti = <text>Hello there!</text></when></award>
    </answer>`,
            answers: [
                { text: "hello there!", credit: 0.5 },
                { text: "Hello there!", credit: 1 },
                { text: "Hello There!", credit: 0.5 },
                { text: "Hello", credit: 0 },
                { text: "hello There!", credit: 0.5 },
            ],
            answerName: "full",
        });
    });

    it("match blanks", { tags: ["internal"] }, async () => {
        await test_math_answer({
            doenetML: `<answer name="defSugar">_6^14C</answer>`,
            answers: [
                { latex: "C_6^{14}", credit: 0 },
                { latex: "_6^{14}C", credit: 0 },
            ],
            answerName: "defSugar",
        });

        await test_math_answer({
            doenetML: `<answer matchBlanks name="blankSugar">_6^14C</answer>`,
            answers: [
                { latex: "C_6^{14}", credit: 0 },
                { latex: "_6^{14}C", credit: 1 },
            ],
            answerName: "blankSugar",
        });

        await test_math_answer({
            doenetML: `<answer name="defShort"><award>_6^14C</award></answer>`,
            answers: [
                { latex: "C_6^{14}", credit: 0 },
                { latex: "_6^{14}C", credit: 0 },
            ],
            answerName: "defShort",
        });

        await test_math_answer({
            doenetML: `<answer name="blankShort" matchBlanks><award>_6^14C</award></answer>`,
            answers: [
                { latex: "C_6^{14}", credit: 0 },
                { latex: "_6^{14}C", credit: 1 },
            ],
            answerName: "blankShort",
        });

        await test_math_answer({
            doenetML: `
    <answer name="defFull">
      <mathInput name="mi" />
      <award><when>$mi = _6^14C</when></award>
    </answer>`,
            answers: [
                { latex: "C_6^{14}", credit: 0 },
                { latex: "_6^{14}C", credit: 0 },
            ],
            answerName: "defFull",
        });

        await test_math_answer({
            doenetML: `
    <answer name="blankFull">
      <mathInput name="mi" />
      <award><when matchBlanks>$mi = _6^14C</when></award>
    </answer>`,
            answers: [
                { latex: "C_6^{14}", credit: 0 },
                { latex: "_6^{14}C", credit: 1 },
            ],
            answerName: "blankFull",
        });
    });

    it("submitted responses from copy source", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  
  <p><answer name="x"><mathInput name="mi"/>x</answer> 
    <math name="xsr" extend="$x" />
    <math name="xcr" extend="$x.currentResponse" />
  </p>
  <p><answer name="hello" type="text"><textInput name="ti"/>hello</answer>
    <text name="hellosr" extend="$hello" />
    <text name="hellocr" extend="$hello.currentResponse" />
  </p>
  <p><answer name="b" type="boolean"><booleanInput name="bi"/>true</answer> 
    <boolean name="bsr" extend="$b" />
    <boolean name="bcr" extend="$b.currentResponse" />
  </p>

  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("xsr")].stateValues.value
                .tree,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("xcr")].stateValues.value
                .tree,
        ).eq("\uff3f");

        await updateMathInputValue({
            latex: "x",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("xsr")].stateValues.value
                .tree,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("xcr")].stateValues.value
                .tree,
        ).eq("x");

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("x"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("xsr")].stateValues.value
                .tree,
        ).eq("x");
        expect(
            stateVariables[await resolvePathToNodeIdx("xcr")].stateValues.value
                .tree,
        ).eq("x");

        expect(
            stateVariables[await resolvePathToNodeIdx("hellosr")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("hellocr")].stateValues
                .value,
        ).eq("");

        await updateTextInputValue({
            text: "hello",
            componentIdx: await resolvePathToNodeIdx("ti"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("hellosr")].stateValues
                .value,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("hellocr")].stateValues
                .value,
        ).eq("hello");

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("hello"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("hellosr")].stateValues
                .value,
        ).eq("hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("hellocr")].stateValues
                .value,
        ).eq("hello");

        expect(
            stateVariables[await resolvePathToNodeIdx("bsr")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("bcr")].stateValues.value,
        ).eq(false);

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("bi"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("bsr")].stateValues.value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("bcr")].stateValues.value,
        ).eq(true);

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("bsr")].stateValues.value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("bcr")].stateValues.value,
        ).eq(true);
    });

    it("parse scientific notation", { tags: ["internal"] }, async () => {
        await test_math_answer({
            doenetML: `<answer name="ans">4E3</answer>`,
            answers: [
                { latex: "4E3", credit: 1 },
                { latex: "4000", credit: 0 },
            ],
            answerName: "ans",
        });

        await test_math_answer({
            doenetML: `<answer name="ans"><math>4E3</math></answer>`,
            answers: [
                { latex: "4E3", credit: 1 },
                { latex: "4000", credit: 0 },
            ],
            answerName: "ans",
        });

        await test_math_answer({
            doenetML: `<answer name="ans"><award><math>4E3</math></award></answer>`,
            answers: [
                { latex: "4E3", credit: 1 },
                { latex: "4000", credit: 0 },
            ],
            answerName: "ans",
        });

        await test_math_answer({
            doenetML: `<answer name="ans"><mathInput name="mi" /><award><when><math>4E3</math>=$mi</when></award></answer>`,
            answers: [
                { latex: "4E3", credit: 1 },
                { latex: "4000", credit: 0 },
            ],
            answerName: "ans",
        });

        await test_math_answer({
            doenetML: `<answer parseScientificNotation name="ans">4E3</answer>`,
            answers: [
                { latex: "4E3", credit: 1, overrideResponse: 4000 },
                { latex: "4000", credit: 1 },
            ],
            answerName: "ans",
        });

        await test_math_answer({
            doenetML: `<answer parseScientificNotation name="ans"><math>4E3</math></answer>`,
            answers: [
                { latex: "4E3", credit: 1, overrideResponse: 4000 },
                { latex: "4000", credit: 1 },
            ],
            answerName: "ans",
        });

        await test_math_answer({
            doenetML: `<answer parseScientificNotation name="ans"><award><math>4E3</math></award></answer>`,
            answers: [
                { latex: "4E3", credit: 1, overrideResponse: 4000 },
                { latex: "4000", credit: 1 },
            ],
            answerName: "ans",
        });

        await test_math_answer({
            doenetML: `<answer parseScientificNotation name="ans"><mathInput name="mi" /><award><when><math parseScientificNotation>4E3</math>=$mi</when></award></answer>`,
            answers: [
                { latex: "4E3", credit: 1, overrideResponse: 4000 },
                { latex: "4000", credit: 1 },
            ],
            answerName: "ans",
        });
    });

    it(
        "submitted response from matrixInput",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
  <answer name="ans">
    <matrixInput name="mi" numColumns="2" numRows="2" showSizeControls="false" />
    <award><matrix><row>a b</row><row>c d</row></matrix></award>
  </answer>
  `;

            let fromLatex = latexToMathFactory();
            await test_matrix_answer({
                doenetML,
                answerName: "ans",
                originalEffectiveResponse: fromLatex(
                    "\\begin{matrix}{}&{}\\\\{}&{}\\end{matrix}",
                ).tree,
                answers: [
                    {
                        entries: [{ latex: "x", rowInd: 0, colInd: 0 }],
                        credit: 0,
                        overrideResponse: fromLatex(
                            "\\begin{matrix}x&{}\\\\{}&{}\\end{matrix}",
                        ).tree,
                    },
                    {
                        entries: [
                            { latex: "y", rowInd: 0, colInd: 1 },
                            { latex: "z", rowInd: 1, colInd: 0 },
                            { latex: "0", rowInd: 1, colInd: 1 },
                        ],
                        credit: 0,
                        overrideResponse: fromLatex(
                            "\\begin{matrix}x&y\\\\z&0\\end{matrix}",
                        ).tree,
                    },
                    {
                        entries: [
                            { latex: "a", rowInd: 0, colInd: 0 },
                            { latex: "b", rowInd: 0, colInd: 1 },
                            { latex: "c", rowInd: 1, colInd: 0 },
                            { latex: "d", rowInd: 1, colInd: 1 },
                        ],
                        credit: 1,
                        overrideResponse: fromLatex(
                            "\\begin{matrix}a&b\\\\c&d\\end{matrix}",
                        ).tree,
                    },
                ],
            });
        },
    );

    it("a function defined by formula uses formula for a response", async () => {
        const doenetML = `
<p>Type the function <m>f(x) = <function name="correctFunction">x^2</function></m></p>
<p><m>f(x) = </m><mathInput name="userFormula"/>
<function hide name="userFunction">$userFormula</function>
</p>


<answer name="answer1">
    <award>
      <when><function extend="$userFunction" isResponse /> = $correctFunction</when>
    </award>
</answer>`;

        await test_math_answer({
            doenetML,
            answers: [
                { latex: "x^2", credit: 1 },
                { latex: "3x^2", credit: 0 },
            ],
            mathInputName: "userFormula",
        });
    });

    it("hand-graded answers", { tags: ["internal"] }, async () => {
        await test_math_answer({
            doenetML: `<answer handGraded name="a" />`,
            answers: [
                { latex: "x", credit: 0 },
                { latex: "y", credit: 0 },
            ],
            answerName: "a",
        });
        await test_math_answer({
            doenetML: `<answer handGraded name="a" type="math" />`,
            answers: [
                { latex: "x", credit: 0 },
                { latex: "y", credit: 0 },
            ],
            answerName: "a",
        });
        await test_math_answer({
            doenetML: `<answer handGraded name="a"><mathInput /></answer>`,
            answers: [
                { latex: "x", credit: 0 },
                { latex: "y", credit: 0 },
            ],
            answerName: "a",
        });
        await test_math_answer({
            doenetML: `<answer handGraded name="a">x</answer>`,
            answers: [
                { latex: "x", credit: 0 },
                { latex: "y", credit: 0 },
            ],
            answerName: "a",
        });
        await test_math_answer({
            doenetML: `<answer handGraded name="a"><math>x</math></answer>`,
            answers: [
                { latex: "x", credit: 0 },
                { latex: "y", credit: 0 },
            ],
            answerName: "a",
        });
        await test_math_answer({
            doenetML: `<answer handGraded name="a"><award><math>x</math></award></answer>`,
            answers: [
                { latex: "x", credit: 0 },
                { latex: "y", credit: 0 },
            ],
            answerName: "a",
        });
        await test_math_answer({
            doenetML: `<answer handGraded name="a"><mathInput /><award><math>x</math></award></answer>`,
            answers: [
                { latex: "x", credit: 0 },
                { latex: "y", credit: 0 },
            ],
            answerName: "a",
        });

        await test_text_answer({
            doenetML: `<answer handGraded name="a" type="text" />`,
            answers: [
                { text: "hello", credit: 0 },
                { text: "bye", credit: 0 },
            ],
            answerName: "a",
        });
        await test_text_answer({
            doenetML: `<answer handGraded name="a"><textInput/></answer>`,
            answers: [
                { text: "hello", credit: 0 },
                { text: "bye", credit: 0 },
            ],
            answerName: "a",
        });
        await test_text_answer({
            doenetML: `<answer handGraded name="a"><text>hello</text></answer>`,
            answers: [
                { text: "hello", credit: 0 },
                { text: "bye", credit: 0 },
            ],
            answerName: "a",
        });
        await test_text_answer({
            doenetML: `<answer handGraded name="a"><award><text>hello</text></award></answer>`,
            answers: [
                { text: "hello", credit: 0 },
                { text: "bye", credit: 0 },
            ],
            answerName: "a",
        });

        await test_answer_multiple_inputs({
            doenetML: `<answer handGraded name="a"><mathInput /><mathInput /></answer>`,
            answers: [
                { values: ["x", "a"], credit: 0 },
                { values: ["y", "b"], credit: 0 },
            ],
            answerName: "a",
            inputs: [{ type: "math" }, { type: "math" }],
        });

        await test_answer_multiple_inputs({
            doenetML: `<answer handGraded name="a"><textInput /><textInput /></answer>`,
            answers: [
                { values: ["hello", "there"], credit: 0 },
                { values: ["bye", "now"], credit: 0 },
            ],
            answerName: "a",
            inputs: [{ type: "text" }, { type: "text" }],
        });

        await test_answer_multiple_inputs({
            doenetML: `<answer handGraded name="a"><mathInput /><textInput /></answer>`,
            answers: [
                { values: ["x", "hello"], credit: 0 },
                { values: ["y", "bye"], credit: 0 },
            ],
            answerName: "a",
            inputs: [{ type: "math" }, { type: "text" }],
        });

        await test_answer_multiple_inputs({
            doenetML: `<mathInput name="mi1" /><mathInput name="mi2" /><answer handGraded name="a"><considerAsResponses>$mi1$mi2</considerAsResponses></answer>`,
            answers: [
                { values: ["x", "a"], credit: 0 },
                { values: ["y", "b"], credit: 0 },
            ],
            answerName: "a",
            inputs: [
                { type: "math", name: "mi1" },
                { type: "math", name: "mi2" },
            ],
        });

        await test_answer_multiple_inputs({
            doenetML: `<textInput name="ti1" /><textInput name="ti2" /><answer handGraded name="a"><considerAsResponses>$ti1$ti2</considerAsResponses></answer>`,
            answers: [
                { values: ["hello", "there"], credit: 0 },
                { values: ["bye", "now"], credit: 0 },
            ],
            answerName: "a",
            inputs: [
                { type: "text", name: "ti1" },
                { type: "text", name: "ti2" },
            ],
        });

        await test_answer_multiple_inputs({
            doenetML: `<mathInput name="mi" /><textInput name="ti" /><answer handGraded name="a"><considerAsResponses>$mi$ti</considerAsResponses></answer>`,
            answers: [
                { values: ["x", "hello"], credit: 0 },
                { values: ["y", "bye"], credit: 0 },
            ],
            answerName: "a",
            inputs: [
                { type: "math", name: "mi" },
                { type: "text", name: "ti" },
            ],
        });
    });

    it("hand-graded answers have showCorrectness false by default", async () => {
        const doenetML = `
<answer handGraded name="a1">x</answer>
<answer handGraded name="a2" showCorrectness="true">x</answer>
<answer handGraded name="a3" showCorrectness="false">x</answer>
`;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("a1")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues
                .showCorrectness,
        ).eq(false);
    });

    it("show correctness propagates from section to paragraph to answer", async () => {
        const doenetML = `
<section showCorrectness="false" name="sec1">
    <p>
        <answer name="a1">x</answer>
        <answer name="a2" showCorrectness="true">x</answer>
        <answer name="a3" showCorrectness="false">x</answer>
    </p>
    <p showCorrectness="true">
        <answer name="a4">x</answer>
        <answer name="a5" showCorrectness="true">x</answer>
        <answer name="a6" showCorrectness="false">x</answer>
    </p>
</section>

<section name="sec2">
    <p>
        <answer name="a7">x</answer>
        <answer name="a8" showCorrectness="true">x</answer>
        <answer name="a9" showCorrectness="false">x</answer>
    </p>
    <p showCorrectness="false">
        <answer name="a10">x</answer>
        <answer name="a11" showCorrectness="true">x</answer>
        <answer name="a12" showCorrectness="false">x</answer>
    </p>
</section>
`;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("a1")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a4")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a5")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a6")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a7")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a8")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a9")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a10")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a11")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a12")].stateValues
                .showCorrectness,
        ).eq(false);

        expect(
            stateVariables[await resolvePathToNodeIdx("sec1")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("sec2")].stateValues
                .showCorrectness,
        ).eq(true);

        // document
        expect(stateVariables[0].stateValues.showCorrectness).eq(true);
    });

    it("show correctness propagates from document section to li to answer", async () => {
        const doenetML = `
<document showCorrectness="false">
    <section showCorrectness="true" name="sec1">
        <ol>
            <li>
                <answer name="a1">x</answer>
                <answer name="a2" showCorrectness="true">x</answer>
                <answer name="a3" showCorrectness="false">x</answer>
            </li>
            <li showCorrectness="false">
                <answer name="a4">x</answer>
                <answer name="a5" showCorrectness="true">x</answer>
                <answer name="a6" showCorrectness="false">x</answer>
            </li>
        </ol>
    </section>

    <section name="sec2">
        <ol>
            <li>
                <answer name="a7">x</answer>
                <answer name="a8" showCorrectness="true">x</answer>
                <answer name="a9" showCorrectness="false">x</answer>
            </li>
            <li showCorrectness="true">
                <answer name="a10">x</answer>
                <answer name="a11" showCorrectness="true">x</answer>
                <answer name="a12" showCorrectness="false">x</answer>
            </li>
        </ol>
    </section>
</document>
`;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("a1")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a4")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a5")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a6")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a7")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a8")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a9")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a10")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a11")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a12")].stateValues
                .showCorrectness,
        ).eq(false);

        expect(
            stateVariables[await resolvePathToNodeIdx("sec1")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("sec2")].stateValues
                .showCorrectness,
        ).eq(false);

        // document
        expect(stateVariables[0].stateValues.showCorrectness).eq(false);
    });

    it("show correctness propagates from flag", async () => {
        const doenetML = `
    <section showCorrectness="true" name="sec1">
        <answer name="a1">x</answer>
        <answer name="a2" showCorrectness="true">x</answer>
        <answer name="a3" showCorrectness="false">x</answer>
    </section>

    <section name="sec2">
        <answer name="a4">x</answer>
        <answer name="a5" showCorrectness="true">x</answer>
        <answer name="a6" showCorrectness="false">x</answer>
    </section>
`;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            flags: { showCorrectness: false },
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("a1")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a4")].stateValues
                .showCorrectness,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("a5")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a6")].stateValues
                .showCorrectness,
        ).eq(false);

        expect(
            stateVariables[await resolvePathToNodeIdx("sec1")].stateValues
                .showCorrectness,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("sec2")].stateValues
                .showCorrectness,
        ).eq(false);

        // document
        expect(stateVariables[0].stateValues.showCorrectness).eq(false);
    });

    it(
        "display digits for credit achieved",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
  <p><answer name="default">
    <mathInput name="miDefault" />
    <award>x</award>
    <award credit="1/3">y</award>
  </answer>
  Credit: <number extend="$default.creditAchieved" name="default_credit" />
  </p>

  <p><answer displayDigitsForCreditAchieved="8" name="long">
    <mathInput name="miLong" />
    <award>x</award>
    <award credit="1/3">y</award>
  </answer>
  Credit: <number extend="$long.creditAchieved" name="long_credit" />
  </p>
`;

            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("miDefault"),
                core,
            });
            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("miLong"),
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("default"),
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("long"),
                core,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("default_credit")]
                    .stateValues.valueForDisplay,
            ).eq(0.333);
            expect(
                stateVariables[await resolvePathToNodeIdx("long_credit")]
                    .stateValues.valueForDisplay,
            ).eq(0.33333333);
        },
    );

    it("display digits for responses", { tags: ["internal"] }, async () => {
        const doenetML = `
  <p><answer name="default">
    <mathInput name="miDefault" />
    1.23456789
  </answer
  >Current response: <math extend="$default.currentResponse" name="default_cr" />
  Submitted response: <math extend="$default.submittedResponse" name="default_sr" />
  
  </p>

  <p><answer displayDigitsForResponses="3" name="short">
    <mathInput name="miShort" />
    1.23456789
  </answer>
  >Current response: <math extend="$short.currentResponse" name="short_cr" />
  Submitted response: <math extend="$short.submittedResponse" name="short_sr" />
  </p>
`;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        await updateMathInputValue({
            latex: "1.23456789",
            componentIdx: await resolvePathToNodeIdx("miDefault"),
            core,
        });
        await updateMathInputValue({
            latex: "1.23456789",
            componentIdx: await resolvePathToNodeIdx("miShort"),
            core,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("default_cr")].stateValues
                .valueForDisplay.tree,
        ).eq(1.23456789);
        expect(
            stateVariables[await resolvePathToNodeIdx("default_sr")].stateValues
                .valueForDisplay.tree,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("short_cr")].stateValues
                .valueForDisplay.tree,
        ).eq(1.23);
        expect(
            stateVariables[await resolvePathToNodeIdx("short_sr")].stateValues
                .valueForDisplay.tree,
        ).eq("\uff3f");

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("default"),
            core,
        });

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("short"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("default_cr")].stateValues
                .valueForDisplay.tree,
        ).eq(1.23456789);
        expect(
            stateVariables[await resolvePathToNodeIdx("default_sr")].stateValues
                .valueForDisplay.tree,
        ).eq(1.23456789);
        expect(
            stateVariables[await resolvePathToNodeIdx("short_cr")].stateValues
                .valueForDisplay.tree,
        ).eq(1.23);
        expect(
            stateVariables[await resolvePathToNodeIdx("short_sr")].stateValues
                .valueForDisplay.tree,
        ).eq(1.23);
    });

    it(
        "display digits for responses, turn math to number",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
  <p><answer name="default">
    <mathInput name="miDefault" />
    1.23456789
  </answer
  >Current response: <number extend="$default.currentResponse" name="default_cr" />
  Submitted response: <number extend="$default.submittedResponse" name="default_sr" />
  
  </p>

  <p><answer displayDigitsForResponses="3" name="short">
    <mathInput name="miShort" />
    1.23456789
  </answer>
  >Current response: <number extend="$short.currentResponse" name="short_cr" />
  Submitted response: <number extend="$short.submittedResponse" name="short_sr" />
  </p>
`;

            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            await updateMathInputValue({
                latex: "1.23456789",
                componentIdx: await resolvePathToNodeIdx("miDefault"),
                core,
            });
            await updateMathInputValue({
                latex: "1.23456789",
                componentIdx: await resolvePathToNodeIdx("miShort"),
                core,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("default_cr")]
                    .stateValues.valueForDisplay,
            ).eq(1.23456789);
            expect(
                stateVariables[await resolvePathToNodeIdx("default_sr")]
                    .stateValues.valueForDisplay,
            ).eqls(NaN);
            expect(
                stateVariables[await resolvePathToNodeIdx("short_cr")]
                    .stateValues.valueForDisplay,
            ).eq(1.23);
            expect(
                stateVariables[await resolvePathToNodeIdx("short_sr")]
                    .stateValues.valueForDisplay,
            ).eqls(NaN);

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("default"),
                core,
            });

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("short"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);

            expect(
                stateVariables[await resolvePathToNodeIdx("default_cr")]
                    .stateValues.valueForDisplay,
            ).eq(1.23456789);
            expect(
                stateVariables[await resolvePathToNodeIdx("default_sr")]
                    .stateValues.valueForDisplay,
            ).eq(1.23456789);
            expect(
                stateVariables[await resolvePathToNodeIdx("short_cr")]
                    .stateValues.valueForDisplay,
            ).eq(1.23);
            expect(
                stateVariables[await resolvePathToNodeIdx("short_sr")]
                    .stateValues.valueForDisplay,
            ).eq(1.23);
        },
    );

    it("conditional text used as correct answer", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>Enter a slope: <mathInput name="m" /></p>

  <p>If this is the slope at an equilibrium of a discrete dynamical system, the equilibrium is
  <answer name="a">
    <choiceInput name="ci" inline="true" shuffleOrder><choice>stable</choice><choice>unstable</choice></choiceInput>
    <award><when>
      $ci.selectedValue
      =
      <text>
        <conditionalContent condition="abs($m) < 1" >
          stable
        </conditionalContent>
        <conditionalContent condition="abs($m) > 1" >
          unstable
        </conditionalContent>
      </text>
    </when></award>
  </answer>
  </p>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        let indexByName: Record<string, number> = {};
        for (let [ind, val] of stateVariables[
            await resolvePathToNodeIdx("ci")
        ].stateValues.choiceTexts.entries()) {
            indexByName[val] = ind + 1;
        }

        async function submit_selection(name: string) {
            await updateSelectedIndices({
                componentIdx: await resolvePathToNodeIdx("ci"),
                selectedIndices: [indexByName[name]],
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
        }

        await submit_selection("stable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(0);
        await submit_selection("unstable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(0);

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });
        await submit_selection("stable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(0);
        await submit_selection("unstable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(1);

        await updateMathInputValue({
            latex: "-0.8",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });
        await submit_selection("stable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(1);
        await submit_selection("unstable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(0);

        await updateMathInputValue({
            latex: "1/3",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });
        await submit_selection("stable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(1);
        await submit_selection("unstable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(0);

        await updateMathInputValue({
            latex: "-7/5",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });
        await submit_selection("stable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(0);
        await submit_selection("unstable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(1);

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("m"),
            core,
        });
        await submit_selection("stable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(0);
        await submit_selection("unstable");
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("a")].stateValues
                .creditAchieved,
        ).eq(0);
    });

    it(
        "conditional math used as correct answer",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
  <p>Require <choiceInput inline="true" name="c"><choice>positive</choice><choice>negative</choice></choiceInput>.</p>

  <p>Condition on <m>x</m>:
  <answer name="a">
    <mathInput name="x" />
    <award><when>
      $x
      =
      <math>
        <conditionalContent condition="$c = positive" >
          x > 0
        </conditionalContent>
        <conditionalContent condition="$c = negative" >
          x < 0
        </conditionalContent>
      </math>
    </when></award>
  </answer>
  </p>
  `;

            await test_math_answer({
                doenetML,
                answerName: "a",
                answers: [
                    { latex: "x > 0", credit: 0 },
                    { latex: "x < 0", credit: 0 },
                    {
                        latex: "x < 0",
                        credit: 1,
                        preAction: {
                            name: "c",
                            type: "choice",
                            value: "2",
                        },
                    },
                    { latex: "x > 0", credit: 0 },
                    {
                        latex: "x > 0",
                        credit: 1,
                        preAction: {
                            name: "c",
                            type: "choice",
                            value: "1",
                        },
                    },
                    { latex: "x < 0", credit: 0 },
                ],
            });
        },
    );

    it("bugfix: answer with select in award", async () => {
        const doenetML = `
    <select name="c">30</select>

    <mathInput name="userAns" />

    <answer name="ans">
        <award name="correct">
        <when>$userAns = $c</when> </award>
    </answer>
  `;

        let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });

        await updateMathInputValue({
            latex: "30",
            componentIdx: await resolvePathToNodeIdx("userAns"),
            core,
        });

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans"),
            core,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .creditAchieved,
        ).eq(1);
    });

    it("credit by attempt", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="ans" creditByAttempt="1 0.8 0.7">x</answer>
  `;

        let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });

        let stateVariables = await core.returnAllStateVariables(false, true);

        const answerIdx = await resolvePathToNodeIdx("ans");
        const mathInputIdx =
            stateVariables[answerIdx].stateValues.inputChildren[0].componentIdx;

        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInputIdx,
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(1);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(1);
        expect(
            stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
        ).eq(0);
        expect(
            stateVariables[answerIdx].stateValues
                .numPreviousIncorrectSubmissions,
        ).eq(0);
        expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(1);
        expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(1);

        // resubmitting correct answer does not reduce credit
        await updateMathInputValue({
            latex: "y",
            componentIdx: mathInputIdx,
            core,
        });
        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInputIdx,
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(1);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(2);
        expect(
            stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
        ).eq(0);
        expect(
            stateVariables[answerIdx].stateValues
                .numPreviousIncorrectSubmissions,
        ).eq(0);
        expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(1);
        expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(1);

        // submit incorrect answer
        await updateMathInputValue({
            latex: "y",
            componentIdx: mathInputIdx,
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(3);
        expect(
            stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
        ).eq(1);
        expect(
            stateVariables[answerIdx].stateValues
                .numPreviousIncorrectSubmissions,
        ).eq(0);
        expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(1);
        expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(0.8);

        // credit for correct answer is reduced
        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInputIdx,
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0.8);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(4);
        expect(
            stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
        ).eq(1);
        expect(
            stateVariables[answerIdx].stateValues
                .numPreviousIncorrectSubmissions,
        ).eq(1);
        expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(0.8);
        expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(0.8);

        // resubmitting correct answer does not reduce credit
        await updateMathInputValue({
            latex: "z",
            componentIdx: mathInputIdx,
            core,
        });
        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInputIdx,
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0.8);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(5);
        expect(
            stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
        ).eq(1);
        expect(
            stateVariables[answerIdx].stateValues
                .numPreviousIncorrectSubmissions,
        ).eq(1);
        expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(0.8);
        expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(0.8);

        // submit incorrect answer
        await updateMathInputValue({
            latex: "y",
            componentIdx: mathInputIdx,
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(6);
        expect(
            stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
        ).eq(2);
        expect(
            stateVariables[answerIdx].stateValues
                .numPreviousIncorrectSubmissions,
        ).eq(1);
        expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(0.8);
        expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(0.7);

        // credit for correct answer is further reduced
        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInputIdx,
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0.7);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(7);
        expect(
            stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
        ).eq(2);
        expect(
            stateVariables[answerIdx].stateValues
                .numPreviousIncorrectSubmissions,
        ).eq(2);
        expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(0.7);
        expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(0.7);

        // submit incorrect answer
        await updateMathInputValue({
            latex: "z",
            componentIdx: mathInputIdx,
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(8);
        expect(
            stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
        ).eq(3);
        expect(
            stateVariables[answerIdx].stateValues
                .numPreviousIncorrectSubmissions,
        ).eq(2);
        expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(0.7);
        expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(0.7);

        // credit for correct answer is not reduced further
        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInputIdx,
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0.7);
        expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(9);
        expect(
            stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
        ).eq(3);
        expect(
            stateVariables[answerIdx].stateValues
                .numPreviousIncorrectSubmissions,
        ).eq(3);
        expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(0.7);
        expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(0.7);
    });

    it(
        "credit by attempt, disable after correct",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="ans" disableAfterCorrect creditByAttempt="1 0.8 0.7">x</answer>
  `;

            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const answerIdx = await resolvePathToNodeIdx("ans");
            const mathInputIdx =
                stateVariables[answerIdx].stateValues.inputChildren[0]
                    .componentIdx;

            // submit incorrect answer
            await updateMathInputValue({
                latex: "y",
                componentIdx: mathInputIdx,
                core,
            });
            await submitAnswer({ componentIdx: answerIdx, core });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0);
            expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(1);
            expect(
                stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
            ).eq(1);
            expect(
                stateVariables[answerIdx].stateValues
                    .numPreviousIncorrectSubmissions,
            ).eq(0);
            expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(
                1,
            );
            expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(
                0.8,
            );
            expect(stateVariables[answerIdx].stateValues.disabled).eq(false);

            // credit for correct answer is reduced
            // answer is still disabled
            await updateMathInputValue({
                latex: "x",
                componentIdx: mathInputIdx,
                core,
            });
            await submitAnswer({ componentIdx: answerIdx, core });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
                0.8,
            );
            expect(stateVariables[answerIdx].stateValues.numSubmissions).eq(2);
            expect(
                stateVariables[answerIdx].stateValues.numIncorrectSubmissions,
            ).eq(1);
            expect(
                stateVariables[answerIdx].stateValues
                    .numPreviousIncorrectSubmissions,
            ).eq(1);
            expect(stateVariables[answerIdx].stateValues.creditFactorUsed).eq(
                0.8,
            );
            expect(stateVariables[answerIdx].stateValues.nextCreditFactor).eq(
                0.8,
            );
            expect(stateVariables[answerIdx].stateValues.disabled).eq(true);
        },
    );

    it(
        "disable wrong choices disables a choice with non-numeric credit",
        { tags: ["internal"] },
        async () => {
            // A non-numeric credit counts as 0, so the choice is a wrong one.
            const doenetML = `
    <answer name="ans" disableWrongChoices>
        <choice credit="abc">A</choice>
        <choice credit="1">B</choice>
    </answer>
  `;

            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const answerIdx = await resolvePathToNodeIdx("ans");
            const choiceInputIdx =
                stateVariables[answerIdx].stateValues.inputChildren[0]
                    .componentIdx;
            const choiceIndices = stateVariables[
                choiceInputIdx
            ].activeChildren.map((child) => child.componentIdx);

            await updateSelectedIndices({
                componentIdx: choiceInputIdx,
                selectedIndices: [1],
                core,
            });
            await submitAnswer({ componentIdx: answerIdx, core });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0);
            expect(
                choiceIndices.map(
                    (idx) => stateVariables[idx].stateValues.disabled,
                ),
            ).eqls([true, false]);
        },
    );

    it("disable wrong choices", { tags: ["internal"] }, async () => {
        const doenetML = `
    <answer name="ans" disableWrongChoices>
        <choice>A</choice>
        <choice credit="1">B</choice>
        <choice>C</choice>
    </answer>
  `;

        let { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });

        let stateVariables = await core.returnAllStateVariables(false, true);

        const answerIdx = await resolvePathToNodeIdx("ans");
        const choiceInputIdx =
            stateVariables[answerIdx].stateValues.inputChildren[0].componentIdx;
        const choiceIndices = stateVariables[choiceInputIdx].activeChildren.map(
            (child) => child.componentIdx,
        );

        expect(
            choiceIndices.map(
                (idx) => stateVariables[idx].stateValues.disabled,
            ),
        ).eqls([false, false, false]);

        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0);
        expect(
            choiceIndices.map(
                (idx) => stateVariables[idx].stateValues.disabled,
            ),
        ).eqls([false, false, false]);

        // submit correct answer
        await updateSelectedIndices({
            componentIdx: choiceInputIdx,
            selectedIndices: [2],
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(1);
        expect(
            choiceIndices.map(
                (idx) => stateVariables[idx].stateValues.disabled,
            ),
        ).eqls([false, false, false]);

        // submitting incorrect answer disables choice
        await updateSelectedIndices({
            componentIdx: choiceInputIdx,
            selectedIndices: [1],
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0);
        expect(
            choiceIndices.map(
                (idx) => stateVariables[idx].stateValues.disabled,
            ),
        ).eqls([true, false, false]);

        // submit correct answer again
        await updateSelectedIndices({
            componentIdx: choiceInputIdx,
            selectedIndices: [2],
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(1);
        expect(
            choiceIndices.map(
                (idx) => stateVariables[idx].stateValues.disabled,
            ),
        ).eqls([true, false, false]);

        // submit other incorrect answer disables that choice
        await updateSelectedIndices({
            componentIdx: choiceInputIdx,
            selectedIndices: [3],
            core,
        });
        await submitAnswer({ componentIdx: answerIdx, core });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(0);
        expect(
            choiceIndices.map(
                (idx) => stateVariables[idx].stateValues.disabled,
            ),
        ).eqls([true, false, true]);
    });

    it(
        "answer label is applied to sugared input and retained by answer",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <answer name="ans1">
        <label>Enter x:</label>
        <award>x</award>
    </answer>
    <answer name="ans2">
        <label>Enter <m>y</m>:</label>
        <award>y</award>
    </answer>
    <answer name="enterZ" labelIsName>z</answer>
    <p name="pans1">ans1 label: $ans1.label</p>
    <p name="pans2">ans2 label: $ans2.label</p>
    <p name="penterZ">enterZ label: $enterZ.label</p>
     `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                    .label,
            ).eq("Enter x:");
            expect(
                stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                    .label,
            ).eq("Enter \\(y\\):");
            expect(
                stateVariables[await resolvePathToNodeIdx("enterZ")].stateValues
                    .label,
            ).eq("enter z");

            const mathInput1Idx =
                stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                    .inputChildren[0].componentIdx;
            const mathInput2Idx =
                stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                    .inputChildren[0].componentIdx;
            const mathInput3Idx =
                stateVariables[await resolvePathToNodeIdx("enterZ")].stateValues
                    .inputChildren[0].componentIdx;

            expect(stateVariables[mathInput1Idx].stateValues.label).eq(
                "Enter x:",
            );
            expect(stateVariables[mathInput1Idx].stateValues.labelHasLatex).eq(
                false,
            );
            expect(stateVariables[mathInput2Idx].stateValues.label).eq(
                "Enter \\(y\\):",
            );
            expect(stateVariables[mathInput2Idx].stateValues.labelHasLatex).eq(
                true,
            );
            expect(stateVariables[mathInput3Idx].stateValues.label).eq(
                "enter z",
            );
            expect(stateVariables[mathInput3Idx].stateValues.labelHasLatex).eq(
                false,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("pans1")].stateValues
                    .text,
            ).eq("ans1 label: Enter x:");
            expect(
                stateVariables[await resolvePathToNodeIdx("pans2")].stateValues
                    .text,
            ).eq("ans2 label: Enter y:");
            expect(
                stateVariables[await resolvePathToNodeIdx("penterZ")]
                    .stateValues.text,
            ).eq("enterZ label: enter z");
        },
    );

    it(
        "answer label is applied to its one explicit input (D66 decision 2)",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <answer name="ans1">
        <mathInput name="mi1" />
        <label>Enter x:</label>
        <award>x</award>
    </answer>
    <answer name="ans2">
        <mathInput name="mi2" />
        <label>Enter <m>y</m>:</label>
        <award>y</award>
    </answer>
    <answer name="enterZ" labelIsName><mathInput name="mi3" />z</answer>
    <p name="pans1">ans1 label: $ans1.label</p>
    <p name="pans2">ans2 label: $ans2.label</p>
    <p name="penterZ">enterZ label: $enterZ.label</p>
     `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("ans1")].stateValues
                    .label,
            ).eq("Enter x:");
            expect(
                stateVariables[await resolvePathToNodeIdx("ans2")].stateValues
                    .label,
            ).eq("Enter \\(y\\):");
            expect(
                stateVariables[await resolvePathToNodeIdx("enterZ")].stateValues
                    .label,
            ).eq("enter z");

            const mathInput1Idx = await resolvePathToNodeIdx("mi1");
            const mathInput2Idx = await resolvePathToNodeIdx("mi2");
            const mathInput3Idx = await resolvePathToNodeIdx("mi3");

            // A `<label>` of the answer labels its one input written out, which
            // has no label of its own (#1674). A label from `labelIsName` is
            // not a `<label>`, so it doesn't.
            expect(stateVariables[mathInput1Idx].stateValues.label).eq(
                "Enter x:",
            );
            expect(stateVariables[mathInput1Idx].stateValues.labelHasLatex).eq(
                false,
            );
            expect(stateVariables[mathInput2Idx].stateValues.label).eq(
                "Enter \\(y\\):",
            );
            expect(stateVariables[mathInput2Idx].stateValues.labelHasLatex).eq(
                true,
            );
            expect(stateVariables[mathInput3Idx].stateValues.label).eq("");
            expect(stateVariables[mathInput3Idx].stateValues.labelHasLatex).eq(
                false,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("pans1")].stateValues
                    .text,
            ).eq("ans1 label: Enter x:");
            expect(
                stateVariables[await resolvePathToNodeIdx("pans2")].stateValues
                    .text,
            ).eq("ans2 label: Enter y:");
            expect(
                stateVariables[await resolvePathToNodeIdx("penterZ")]
                    .stateValues.text,
            ).eq("enterZ label: enter z");
        },
    );

    it("accessibility diagnostics if no short description or label when generates input", async () => {
        let { core } = await createTestCore({
            doenetML: `
                <answer>x</answer>
                <answer type="text">hello</answer>
                <answer type="boolean">true</answer>
                <answer>
                    <choice credit="1">cat</choice>
                    <choice>dog</choice>
                    <choice>monkey</choice>
                </answer>
                <point name="P" /><answer><award><when>$P.x > 0</when></award></answer>
                <answer><math>x</math></answer>
                <answer><award>x</award></answer>
                <answer><award><math>x</math></award></answer>
                <answer name="enterX" labelIsName>x</answer>
                <answer name="myAnswer">x</answer>
                <answer labelIsName>x</answer>
            `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
        expect(diagnosticsByType.accessibility.length).eq(9);
        expect(
            diagnosticsByType.accessibility.every(
                (diagnostic) => diagnostic.level === 1,
            ),
        ).eq(true);

        expect(diagnosticsByType.accessibility[0].message).contain(
            `an \`<answer>\` creating an input must have a short description or a label`,
        );
        expect(diagnosticsByType.accessibility[0].position.start.line).eq(2);
        expect(diagnosticsByType.accessibility[0].position.end.line).eq(2);

        expect(diagnosticsByType.accessibility[1].message).contain(
            `an \`<answer>\` creating an input must have a short description or a label`,
        );
        expect(diagnosticsByType.accessibility[1].position.start.line).eq(3);
        expect(diagnosticsByType.accessibility[1].position.end.line).eq(3);

        expect(diagnosticsByType.accessibility[2].message).contain(
            `an \`<answer>\` creating an input must have a short description or a label`,
        );
        expect(diagnosticsByType.accessibility[2].position.start.line).eq(4);
        expect(diagnosticsByType.accessibility[2].position.end.line).eq(4);

        expect(diagnosticsByType.accessibility[3].message).contain(
            `an \`<answer>\` creating an input must have a short description or a label`,
        );
        expect(diagnosticsByType.accessibility[3].position.start.line).eq(5);
        expect(diagnosticsByType.accessibility[3].position.end.line).eq(5);

        expect(diagnosticsByType.accessibility[4].message).contain(
            `an \`<answer>\` creating an input must have a short description or a label`,
        );
        expect(diagnosticsByType.accessibility[4].position.start.line).eq(11);
        expect(diagnosticsByType.accessibility[4].position.end.line).eq(11);

        expect(diagnosticsByType.accessibility[5].message).contain(
            `an \`<answer>\` creating an input must have a short description or a label`,
        );
        expect(diagnosticsByType.accessibility[5].position.start.line).eq(12);
        expect(diagnosticsByType.accessibility[5].position.end.line).eq(12);

        expect(diagnosticsByType.accessibility[6].message).contain(
            `an \`<answer>\` creating an input must have a short description or a label`,
        );
        expect(diagnosticsByType.accessibility[6].position.start.line).eq(13);
        expect(diagnosticsByType.accessibility[6].position.end.line).eq(13);

        expect(diagnosticsByType.accessibility[7].message).contain(
            `an \`<answer>\` creating an input must have a short description or a label`,
        );
        expect(diagnosticsByType.accessibility[7].position.start.line).eq(15);
        expect(diagnosticsByType.accessibility[7].position.end.line).eq(15);

        expect(diagnosticsByType.accessibility[8].message).contain(
            `an \`<answer>\` creating an input must have a short description or a label`,
        );
        expect(diagnosticsByType.accessibility[8].position.start.line).eq(16);
        expect(diagnosticsByType.accessibility[8].position.end.line).eq(16);
    });

    it(
        "regression: input accessibility diagnostic climbs to displayable ancestor",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
                <p name="container">
                    <answer name="ans">x</answer>
                </p>
            `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const answerIdx = await resolvePathToNodeIdx("ans");

            const diagnosticsByType = getDiagnosticsByType(core);
            expect(diagnosticsByType.errors.length).eq(0);
            expect(diagnosticsByType.warnings.length).eq(0);
            expect(diagnosticsByType.accessibility.length).eq(1);
            expect(diagnosticsByType.accessibility[0].level).eq(1);
            expect(diagnosticsByType.accessibility[0].message).contain(
                `an \`<answer>\` creating an input must have a short description or a label`,
            );

            const renderedError = Object.values(stateVariables).find(
                (component: any) =>
                    component.componentType === "_error" &&
                    component.stateValues?.message?.includes(
                        `an \`<answer>\` creating an input must have a short description or a label`,
                    ),
            );
            expect(renderedError).eq(undefined);

            const answerChildComponentTypes = stateVariables[
                answerIdx
            ].activeChildren.map((child: any) => child.componentType);
            expect(answerChildComponentTypes.includes("_error")).eq(false);
        },
    );

    it("with no inputs, a label is optional", async () => {
        let { core } = await createTestCore({
            doenetML: `
        <answer>
            <label>Hello!</label>
            <award><when>true</when></award>
        </answer>
        <answer>
            <award><when>true</when></award>
        </answer>

            `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
    });

    it("ignore initial blank string in answer sugar", async () => {
        // Fix bug where the initial blank string child of the answer
        // prevented the sugar from wrapping the text after the mathInput correctly.
        const doenetML = `
    <p><answer name="ans">
    <mathInput name="mi"><label>x</label></mathInput>
    x    
    </answer></p>
  `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        await updateMathInputValue({
            latex: "x",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans"),
            core,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ans")].stateValues
                .creditAchieved,
        ).eq(1);
    });

    it(
        "description, not label, added to sugared input",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p><answer name="ans">
        <award>x</award>
        <label>Hi</label>
        <description>
            <p>Hello!</p>
        </description>
    </answer></p>

     `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("ans")].activeChildren
                    .length,
            ).eq(3);

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("ans")
                ].activeChildren.map((x) => x.componentType),
            ).eqls(["mathInput", "label", "award"]);

            const mathInputIdx =
                stateVariables[await resolvePathToNodeIdx("ans")]
                    .activeChildren[0].componentIdx;

            expect(stateVariables[mathInputIdx].activeChildren.length).eq(1);
            expect(
                stateVariables[mathInputIdx].activeChildren[0].componentType,
            ).eq("description");
        },
    );

    it(
        "answer sugar is OK reordering children",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p><answer name="ans">
        <label>Hi</label>
        <award><when>true</when></award>
        <description>
            <p>Hello!</p>
        </description>
    </answer></p>

     `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("ans")].activeChildren
                    .length,
            ).eq(3);

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("ans")
                ].activeChildren.map((child) => child.componentType),
            ).eqls(["description", "label", "award"]);
        },
    );

    it(
        "exposes the resolved correctness settings, not the raw attribute values (DIAGNOSTICS-2.1)",
        { tags: [...principle("DIAGNOSTICS-2.1"), "changed"] },
        async () => {
            // Each attribute writes a `…Preliminary` variable so the resolved
            // definition can tell an unspecified attribute from a specified one
            // and fall back to the ancestor. Those raw variables are plumbing;
            // the resolved names are the properties an author references.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <answer name="ans" colorCorrectness="false" showCorrectness="false">x</answer>
    <text name="colorResolved" extend="$ans.colorCorrectness" />
    <text name="colorRaw" extend="$ans.colorCorrectnessPreliminary" />
    <text name="showResolved" extend="$ans.showCorrectness" />
    <text name="showRaw" extend="$ans.showCorrectnessPreliminary" />
  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const value = async (name) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .value;

            expect(await value("colorResolved")).eq("false");
            expect(await value("showResolved")).eq("false");
            // A tag written with `extend` of a property its source's tag does
            // not have is the error `doenet-e0106` at load, in its place (DIAGNOSTICS-2.7).
            expect(
                getDiagnosticsByType(core).errors.map((e) => [
                    e.code,
                    e.args.property,
                ]),
            ).eqls([
                ["doenet-e0106", "colorCorrectnessPreliminary"],
                ["doenet-e0106", "showCorrectnessPreliminary"],
            ]);
        },
    );

    it(
        "color correctness set on sugared inputs",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="ans1">x</answer>
    <answer name="ans2" colorCorrectness="false">x</answer>
    <answer name="ans3" colorCorrectness="true">x</answer>

    <div colorCorrectness="false" name="div">
        <answer name="ans4">x</answer>
        <answer name="ans5" colorCorrectness="false">x</answer>
        <answer name="ans6" colorCorrectness="true">x</answer>

        <span colorCorrectness="true" name="span">
            <answer name="ans7">x</answer>
            <answer name="ans8" colorCorrectness="false">x</answer>
            <answer name="ans9" colorCorrectness="true">x</answer>
        </span>
    </div>


  `;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const answer1Idx = await resolvePathToNodeIdx("ans1");
            const answer2Idx = await resolvePathToNodeIdx("ans2");
            const answer3Idx = await resolvePathToNodeIdx("ans3");
            const answer4Idx = await resolvePathToNodeIdx("ans4");
            const answer5Idx = await resolvePathToNodeIdx("ans5");
            const answer6Idx = await resolvePathToNodeIdx("ans6");
            const answer7Idx = await resolvePathToNodeIdx("ans7");
            const answer8Idx = await resolvePathToNodeIdx("ans8");
            const answer9Idx = await resolvePathToNodeIdx("ans9");

            const mathInput1Idx =
                stateVariables[answer1Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput2Idx =
                stateVariables[answer2Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput3Idx =
                stateVariables[answer3Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput4Idx =
                stateVariables[answer4Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput5Idx =
                stateVariables[answer5Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput6Idx =
                stateVariables[answer6Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput7Idx =
                stateVariables[answer7Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput8Idx =
                stateVariables[answer8Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput9Idx =
                stateVariables[answer9Idx].stateValues.inputChildren[0]
                    .componentIdx;

            expect(stateVariables[answer1Idx].stateValues.colorCorrectness).eq(
                true,
            );
            expect(stateVariables[answer2Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer3Idx].stateValues.colorCorrectness).eq(
                true,
            );
            expect(stateVariables[answer4Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer5Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer6Idx].stateValues.colorCorrectness).eq(
                true,
            );
            expect(stateVariables[answer7Idx].stateValues.colorCorrectness).eq(
                true,
            );
            expect(stateVariables[answer8Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer9Idx].stateValues.colorCorrectness).eq(
                true,
            );
            expect(
                stateVariables[mathInput1Idx].stateValues.colorCorrectness,
            ).eq(true);
            expect(
                stateVariables[mathInput2Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput3Idx].stateValues.colorCorrectness,
            ).eq(true);
            expect(
                stateVariables[mathInput4Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput5Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput6Idx].stateValues.colorCorrectness,
            ).eq(true);
            expect(
                stateVariables[mathInput7Idx].stateValues.colorCorrectness,
            ).eq(true);
            expect(
                stateVariables[mathInput8Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput9Idx].stateValues.colorCorrectness,
            ).eq(true);

            // check document
            expect(stateVariables[0].stateValues.colorCorrectness).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("div")].stateValues
                    .colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("span")].stateValues
                    .colorCorrectness,
            ).eq(true);
        },
    );

    it(
        "color correctness set on sugared inputs, influenced by document",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <document colorCorrectness="false">
        <answer name="ans1">x</answer>
        <answer name="ans2" colorCorrectness="false">x</answer>
        <answer name="ans3" colorCorrectness="true">x</answer>

        <section colorCorrectness="true" name="sec">
            <answer name="ans4">x</answer>
            <answer name="ans5" colorCorrectness="false">x</answer>
            <answer name="ans6" colorCorrectness="true">x</answer>
        </section>
    </document>

  `;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const answer1Idx = await resolvePathToNodeIdx("ans1");
            const answer2Idx = await resolvePathToNodeIdx("ans2");
            const answer3Idx = await resolvePathToNodeIdx("ans3");
            const answer4Idx = await resolvePathToNodeIdx("ans4");
            const answer5Idx = await resolvePathToNodeIdx("ans5");
            const answer6Idx = await resolvePathToNodeIdx("ans6");

            const mathInput1Idx =
                stateVariables[answer1Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput2Idx =
                stateVariables[answer2Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput3Idx =
                stateVariables[answer3Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput4Idx =
                stateVariables[answer4Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput5Idx =
                stateVariables[answer5Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput6Idx =
                stateVariables[answer6Idx].stateValues.inputChildren[0]
                    .componentIdx;

            expect(stateVariables[answer1Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer2Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer3Idx].stateValues.colorCorrectness).eq(
                true,
            );
            expect(stateVariables[answer4Idx].stateValues.colorCorrectness).eq(
                true,
            );
            expect(stateVariables[answer5Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer6Idx].stateValues.colorCorrectness).eq(
                true,
            );
            expect(
                stateVariables[mathInput1Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput2Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput3Idx].stateValues.colorCorrectness,
            ).eq(true);
            expect(
                stateVariables[mathInput4Idx].stateValues.colorCorrectness,
            ).eq(true);
            expect(
                stateVariables[mathInput5Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput6Idx].stateValues.colorCorrectness,
            ).eq(true);

            // check document
            expect(stateVariables[0].stateValues.colorCorrectness).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("sec")].stateValues
                    .colorCorrectness,
            ).eq(true);
        },
    );

    it(
        "color correctness turned off when show correctness is false",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="ans1" showCorrectness="false">x</answer>
    <answer name="ans2" showCorrectness="false" colorCorrectness="false">x</answer>
    <answer name="ans3" showCorrectness="false" colorCorrectness="true">x</answer>

    <section showCorrectness="false" name="sec">
        <answer name="ans4">x</answer>
        <answer name="ans5" colorCorrectness="false">x</answer>
        <answer name="ans6" colorCorrectness="true">x</answer>
    </section>

  `;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const answer1Idx = await resolvePathToNodeIdx("ans1");
            const answer2Idx = await resolvePathToNodeIdx("ans2");
            const answer3Idx = await resolvePathToNodeIdx("ans3");
            const answer4Idx = await resolvePathToNodeIdx("ans4");
            const answer5Idx = await resolvePathToNodeIdx("ans5");
            const answer6Idx = await resolvePathToNodeIdx("ans6");

            const mathInput1Idx =
                stateVariables[answer1Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput2Idx =
                stateVariables[answer2Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput3Idx =
                stateVariables[answer3Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput4Idx =
                stateVariables[answer4Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput5Idx =
                stateVariables[answer5Idx].stateValues.inputChildren[0]
                    .componentIdx;
            const mathInput6Idx =
                stateVariables[answer6Idx].stateValues.inputChildren[0]
                    .componentIdx;

            expect(stateVariables[answer1Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer2Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer3Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer4Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer5Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(stateVariables[answer6Idx].stateValues.colorCorrectness).eq(
                false,
            );
            expect(
                stateVariables[mathInput1Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput2Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput3Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput4Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput5Idx].stateValues.colorCorrectness,
            ).eq(false);
            expect(
                stateVariables[mathInput6Idx].stateValues.colorCorrectness,
            ).eq(false);

            // check document
            expect(stateVariables[0].stateValues.colorCorrectness).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("sec")].stateValues
                    .colorCorrectness,
            ).eq(false);
        },
    );

    it("correctness state variables propagated when forAnswer set on input", async () => {
        // The state variables colorCorrectness, showCorrectness, justSubmitted, creditAchieved
        // should be propagated from answer to input when forAnswer is set.
        const doenetML = `
    <mathInput name="mi1" forAnswer="$ans1" />
    <answer name="ans1"><award><when>$mi1=x</when></award></answer>

    <mathInput name="mi2" forAnswer="$ans2" />
    <answer name="ans2" colorCorrectness="false"><award><when>$mi2=x</when></award></answer>

    <mathInput name="mi3" forAnswer="$ans3" />
    <answer name="ans3" showCorrectness="false"><award><when>$mi3=x</when></award></answer>

  `;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        const answer1Idx = await resolvePathToNodeIdx("ans1");

        const mathInput1Idx = await resolvePathToNodeIdx("mi1");
        const mathInput2Idx = await resolvePathToNodeIdx("mi2");
        const mathInput3Idx = await resolvePathToNodeIdx("mi3");

        expect(stateVariables[mathInput1Idx].stateValues.showCorrectness).eq(
            true,
        );
        expect(stateVariables[mathInput1Idx].stateValues.colorCorrectness).eq(
            true,
        );

        expect(stateVariables[mathInput2Idx].stateValues.showCorrectness).eq(
            true,
        );
        expect(stateVariables[mathInput2Idx].stateValues.colorCorrectness).eq(
            false,
        );

        expect(stateVariables[mathInput3Idx].stateValues.showCorrectness).eq(
            false,
        );
        expect(stateVariables[mathInput3Idx].stateValues.colorCorrectness).eq(
            false,
        );

        expect(stateVariables[mathInput1Idx].stateValues.justSubmitted).eq(
            false,
        );
        expect(stateVariables[mathInput2Idx].stateValues.justSubmitted).eq(
            false,
        );
        expect(stateVariables[mathInput3Idx].stateValues.justSubmitted).eq(
            false,
        );
        expect(stateVariables[mathInput1Idx].stateValues.creditAchieved).eq(0);
        expect(stateVariables[mathInput2Idx].stateValues.creditAchieved).eq(0);
        expect(stateVariables[mathInput3Idx].stateValues.creditAchieved).eq(0);

        await submitAnswer({ componentIdx: answer1Idx, core });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[mathInput1Idx].stateValues.justSubmitted).eq(
            true,
        );
        expect(stateVariables[mathInput2Idx].stateValues.justSubmitted).eq(
            false,
        );
        expect(stateVariables[mathInput3Idx].stateValues.justSubmitted).eq(
            false,
        );
        expect(stateVariables[mathInput1Idx].stateValues.creditAchieved).eq(0);
        expect(stateVariables[mathInput2Idx].stateValues.creditAchieved).eq(0);
        expect(stateVariables[mathInput3Idx].stateValues.creditAchieved).eq(0);

        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInput1Idx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[mathInput1Idx].stateValues.justSubmitted).eq(
            false,
        );
        expect(stateVariables[mathInput1Idx].stateValues.creditAchieved).eq(0);

        await submitAnswer({ componentIdx: answer1Idx, core });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[mathInput1Idx].stateValues.justSubmitted).eq(
            true,
        );
        expect(stateVariables[mathInput2Idx].stateValues.justSubmitted).eq(
            false,
        );
        expect(stateVariables[mathInput3Idx].stateValues.justSubmitted).eq(
            false,
        );
        expect(stateVariables[mathInput1Idx].stateValues.creditAchieved).eq(1);
        expect(stateVariables[mathInput2Idx].stateValues.creditAchieved).eq(0);
        expect(stateVariables[mathInput3Idx].stateValues.creditAchieved).eq(0);
    });

    it(
        "responses determined by forAnswer on input",
        { tags: principle("ANSWERS-1.2") },
        async () => {
            const doenetML = `
    <mathInput name="mi1" forAnswer="$ans1" />
    <mathInput name="mi2" forAnswer="$ans1" />
    <math name="a">x</math>
    <math name="b">y</math>
    <answer name="ans1">
        <award><when>$mi1=$a and $mi2=$b</when></award>
    </answer>
    `;

            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            async function checkResponse(
                currentResponses: string[],
                submittedResponses: string[],
            ) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const answerIdx = await resolvePathToNodeIdx("ans1");
                expect(stateVariables[answerIdx].stateValues.numResponses).eq(
                    currentResponses.length,
                );
                expect(
                    stateVariables[answerIdx].stateValues.currentResponses.map(
                        (x: Expression) => x.tree,
                    ),
                ).eqls(currentResponses);
                expect(
                    stateVariables[
                        answerIdx
                    ].stateValues.submittedResponses.map(
                        (x: Expression) => x.tree,
                    ),
                ).eqls(submittedResponses);
            }

            await checkResponse(["\uff3f", "\uff3f"], []);

            await updateMathInputValue({
                latex: "x",
                componentIdx: await resolvePathToNodeIdx("mi1"),
                core,
            });
            await checkResponse(["x", "\uff3f"], []);

            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("mi2"),
                core,
            });
            await checkResponse(["x", "y"], []);

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans1"),
                core,
            });
            await checkResponse(["x", "y"], ["x", "y"]);
        },
    );

    it(
        "responses determined by forAnswer on input, change dynamically",
        { tags: principle("ANSWERS-1.2") },
        async () => {
            const doenetML = `
    <booleanInput name="bi" />
    <conditionalContent name="cc">
        <case condition="$bi">
            <mathInput name="mi1" forAnswer="$ans1" />
            <mathInput name="mi2" forAnswer="$ans1" />
            <math name="a">x</math>
            <math name="b">y</math>
        </case>
        <else>
            <mathInput name="mi1" forAnswer="$ans1" prefill="u" />
            <mathInput name="mi2" forAnswer="$ans1" prefill="v" />
            <math name="a">u</math>
            <math name="b">v</math>
        </else>
    </conditionalContent>

    <answer name="ans1">
        <award><when>$cc.mi1=$cc.a and $cc.mi2=$cc.b</when></award>
    </answer>
    `;

            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            async function checkResponse(
                currentResponses: string[],
                submittedResponses: string[],
                creditAchieved: number,
            ) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const answerIdx = await resolvePathToNodeIdx("ans1");
                expect(stateVariables[answerIdx].stateValues.numResponses).eq(
                    currentResponses.length,
                );
                expect(
                    stateVariables[answerIdx].stateValues.currentResponses.map(
                        (x: Expression) => x.tree,
                    ),
                ).eqls(currentResponses);
                expect(
                    stateVariables[
                        answerIdx
                    ].stateValues.submittedResponses.map(
                        (x: Expression) => x.tree,
                    ),
                ).eqls(submittedResponses);
                expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
                    creditAchieved,
                );
            }

            await checkResponse(["u", "v"], [], 0);

            await updateMathInputValue({
                latex: "x",
                componentIdx: await resolvePathToNodeIdx("cc.mi1"),
                core,
            });
            await checkResponse(["x", "v"], [], 0);

            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("cc.mi2"),
                core,
            });
            await checkResponse(["x", "y"], [], 0);

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans1"),
                core,
            });
            await checkResponse(["x", "y"], ["x", "y"], 0);

            // now change condition so different inputs are used
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("bi"),
                core,
            });
            await checkResponse(["\uff3f", "\uff3f"], ["x", "y"], 0);

            await updateMathInputValue({
                latex: "x",
                componentIdx: await resolvePathToNodeIdx("cc.mi1"),
                core,
            });
            await checkResponse(["x", "\uff3f"], ["x", "y"], 0);

            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("cc.mi2"),
                core,
            });
            await checkResponse(["x", "y"], ["x", "y"], 0);
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans1"),
                core,
            });
            await checkResponse(["x", "y"], ["x", "y"], 1);

            await updateMathInputValue({
                latex: "z",
                componentIdx: await resolvePathToNodeIdx("cc.mi2"),
                core,
            });
            await checkResponse(["x", "z"], ["x", "y"], 1);
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans1"),
                core,
            });
            await checkResponse(["x", "z"], ["x", "z"], 0);

            // switch back to other condition, whose inputs keep what was typed
            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("bi"),
                core,
            });
            await checkResponse(["x", "y"], ["x", "z"], 0);

            await updateMathInputValue({
                latex: "u",
                componentIdx: await resolvePathToNodeIdx("cc.mi1"),
                core,
            });
            await updateMathInputValue({
                latex: "v",
                componentIdx: await resolvePathToNodeIdx("cc.mi2"),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans1"),
                core,
            });
            await checkResponse(["u", "v"], ["u", "v"], 1);

            // switch back again
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("bi"),
                core,
            });
            await checkResponse(["x", "z"], ["u", "v"], 1);
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans1"),
                core,
            });
            await checkResponse(["x", "z"], ["x", "z"], 0);
        },
    );

    it("responses determined by forAnswer on input plus referencesAreResponses", async () => {
        const doenetML = `
    <mathInput name="mi1" forAnswer="$ans1" />
    <mathInput name="mi2" />
    <math name="a">x</math>
    <math name="b">y</math>
    <answer name="ans1">
        <award referencesAreResponses="$mi2"><when>$mi1=$a and $mi2=$b</when></award>
    </answer>
    `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        async function checkResponse(
            currentResponses: string[],
            submittedResponses: string[],
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const answerIdx = await resolvePathToNodeIdx("ans1");
            expect(stateVariables[answerIdx].stateValues.numResponses).eq(
                currentResponses.length,
            );
            expect(
                stateVariables[answerIdx].stateValues.currentResponses.map(
                    (x: Expression) => x.tree,
                ),
            ).eqls(currentResponses);
            expect(
                stateVariables[answerIdx].stateValues.submittedResponses.map(
                    (x: Expression) => x.tree,
                ),
            ).eqls(submittedResponses);
        }

        await checkResponse(["\uff3f", "\uff3f"], []);

        await updateMathInputValue({
            latex: "x",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });
        await checkResponse(["x", "\uff3f"], []);

        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("mi2"),
            core,
        });
        await checkResponse(["x", "y"], []);

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans1"),
            core,
        });
        await checkResponse(["x", "y"], ["x", "y"]);
    });

    it("responses determined by forAnswer on inputs, redundant since children", async () => {
        const doenetML = `
    <math name="a">x</math>
    <math name="b">y</math>
    <answer name="ans1">
        <mathInput name="mi1" forAnswer="$ans1" />
        <mathInput name="mi2" forAnswer="$ans1" />
        <award><when>$mi1=$a and $mi2=$b</when></award>
    </answer>
    `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        async function checkResponse(
            currentResponses: string[],
            submittedResponses: string[],
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const answerIdx = await resolvePathToNodeIdx("ans1");
            expect(stateVariables[answerIdx].stateValues.numResponses).eq(
                currentResponses.length,
            );
            expect(
                stateVariables[answerIdx].stateValues.currentResponses.map(
                    (x: Expression) => x.tree,
                ),
            ).eqls(currentResponses);
            expect(
                stateVariables[answerIdx].stateValues.submittedResponses.map(
                    (x: Expression) => x.tree,
                ),
            ).eqls(submittedResponses);
        }

        await checkResponse(["\uff3f", "\uff3f"], []);

        await updateMathInputValue({
            latex: "x",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });
        await checkResponse(["x", "\uff3f"], []);

        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("mi2"),
            core,
        });
        await checkResponse(["x", "y"], []);

        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans1"),
            core,
        });
        await checkResponse(["x", "y"], ["x", "y"]);
    });

    it(
        "invalid forAnswer ignored (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.1",
                    "DIAGNOSTICS-2.5",
                    "DIAGNOSTICS-2.7",
                ),
                "changed",
            ],
        },
        async () => {
            // A `forAnswer` naming nothing is the error at load, at the
            // reference (DIAGNOSTICS-2.7); the input is made, with a blank in its place,
            // so it is for no answer (DIAGNOSTICS-2.8, DIAGNOSTICS-2.5).
            {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `<mathInput name="mi1" forAnswer="$ansDoesNotExist" /><p name="p">rest</p>`,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("mi1")]
                        .componentType,
                ).eq("mathInput");
                expect(
                    getDiagnosticsByType(core).errors.map((e) => [
                        e.code,
                        e.args.reference,
                    ]),
                ).eqls([["doenet-e0104", "$ansDoesNotExist"]]);
            }

            // One naming a tag that is not an answer is ignored.
            const doenetML = `
    <mathInput name="mi1" forAnswer="$a" />
    <mathInput name="mi2" forAnswer="$ans1" />
    <math name="a">x</math>
    <math name="b">y</math>
    <answer name="ans1">
        <award><when>$mi1=$a and $mi2=$b</when></award>
    </answer>
    `;

            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            async function checkResponse(
                currentResponses: string[],
                submittedResponses: string[],
                creditAchieved: number,
            ) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const answerIdx = await resolvePathToNodeIdx("ans1");
                expect(stateVariables[answerIdx].stateValues.numResponses).eq(
                    currentResponses.length,
                );
                expect(
                    stateVariables[answerIdx].stateValues.currentResponses.map(
                        (x: Expression) => x.tree,
                    ),
                ).eqls(currentResponses);
                expect(
                    stateVariables[
                        answerIdx
                    ].stateValues.submittedResponses.map(
                        (x: Expression) => x.tree,
                    ),
                ).eqls(submittedResponses);
                expect(stateVariables[answerIdx].stateValues.creditAchieved).eq(
                    creditAchieved,
                );
            }

            await checkResponse(["\uff3f"], [], 0);

            await updateMathInputValue({
                latex: "x",
                componentIdx: await resolvePathToNodeIdx("mi1"),
                core,
            });
            await checkResponse(["\uff3f"], [], 0);
            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("mi2"),
                core,
            });
            await checkResponse(["y"], [], 0);
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans1"),
                core,
            });
            await checkResponse(["y"], ["y"], 1);
        },
    );

    it("answer coloring based on section-wide check work by default", async () => {
        const doenetML = `
    <section name="sec" sectionWideCheckWork>
        <answer name="ans1">
            <mathInput name="mi1"/>
                x
            </answer>
        <mathInput name="mi2" forAnswer="$ans2"/>
        <answer name="ans2">
            <award><when>$mi2=a</when></award>
        </answer>
    </section>
  `;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        const secIdx = await resolvePathToNodeIdx("sec");
        const answer1Idx = await resolvePathToNodeIdx("ans1");
        const answer2Idx = await resolvePathToNodeIdx("ans2");
        const mathInput1Idx = await resolvePathToNodeIdx("mi1");
        const mathInput2Idx = await resolvePathToNodeIdx("mi2");

        await core.requestAction({
            componentIdx: secIdx,
            actionName: "submitAllAnswers",
            args: {},
        });

        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInput1Idx,
            core,
        });

        await core.requestAction({
            componentIdx: secIdx,
            actionName: "submitAllAnswers",
            args: {},
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[secIdx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[secIdx].stateValues.creditAchieved).eq(0.5);

        // answer credit credit achieved are their individual credit achieved
        expect(stateVariables[answer1Idx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[answer1Idx].stateValues.creditAchieved).eq(1);
        expect(stateVariables[answer2Idx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[answer2Idx].stateValues.creditAchieved).eq(0);

        // since math input are supposed to show the color of the section,
        // they should reflect the credit achieved of the section as a whole
        expect(stateVariables[mathInput1Idx].stateValues.justSubmitted).eq(
            true,
        );
        expect(stateVariables[mathInput1Idx].stateValues.creditAchieved).eq(
            0.5,
        );

        expect(stateVariables[mathInput2Idx].stateValues.justSubmitted).eq(
            true,
        );
        expect(stateVariables[mathInput2Idx].stateValues.creditAchieved).eq(
            0.5,
        );
    });

    it("force individual answer coloring  with section-wide check work", async () => {
        const doenetML = `
    <section name="sec" sectionWideCheckWork colorAnswersSeparately>
        <answer name="ans1">
            <mathInput name="mi1"/>
                x
            </answer>
        <mathInput name="mi2" forAnswer="$ans2"/>
        <answer name="ans2">
            <award><when>$mi2=a</when></award>
        </answer>
    </section>
  `;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        const secIdx = await resolvePathToNodeIdx("sec");
        const answer1Idx = await resolvePathToNodeIdx("ans1");
        const answer2Idx = await resolvePathToNodeIdx("ans2");
        const mathInput1Idx = await resolvePathToNodeIdx("mi1");
        const mathInput2Idx = await resolvePathToNodeIdx("mi2");

        await core.requestAction({
            componentIdx: secIdx,
            actionName: "submitAllAnswers",
            args: {},
        });

        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInput1Idx,
            core,
        });

        await core.requestAction({
            componentIdx: secIdx,
            actionName: "submitAllAnswers",
            args: {},
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[secIdx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[secIdx].stateValues.creditAchieved).eq(0.5);

        // answer credit credit achieved are their individual credit achieved
        expect(stateVariables[answer1Idx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[answer1Idx].stateValues.creditAchieved).eq(1);
        expect(stateVariables[answer2Idx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[answer2Idx].stateValues.creditAchieved).eq(0);

        // since colorAnswersSeparately is set,
        // math inputs should reflect their own answer credit achieved
        expect(stateVariables[mathInput1Idx].stateValues.justSubmitted).eq(
            true,
        );
        expect(stateVariables[mathInput1Idx].stateValues.creditAchieved).eq(1);

        expect(stateVariables[mathInput2Idx].stateValues.justSubmitted).eq(
            true,
        );
        expect(stateVariables[mathInput2Idx].stateValues.creditAchieved).eq(0);
    });

    it("answer coloring based on document-wide check work by default", async () => {
        const doenetML = `
    <document name="doc" sectionWideCheckWork>
        <answer name="ans1">
            <mathInput name="mi1"/>
                x
            </answer>
        <mathInput name="mi2" forAnswer="$ans2"/>
        <answer name="ans2">
            <award><when>$mi2=a</when></award>
        </answer>
    </document>
  `;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        const docIdx = await resolvePathToNodeIdx("doc");
        const answer1Idx = await resolvePathToNodeIdx("ans1");
        const answer2Idx = await resolvePathToNodeIdx("ans2");
        const mathInput1Idx = await resolvePathToNodeIdx("mi1");
        const mathInput2Idx = await resolvePathToNodeIdx("mi2");

        await core.requestAction({
            componentIdx: docIdx,
            actionName: "submitAllAnswers",
            args: {},
        });

        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInput1Idx,
            core,
        });

        await core.requestAction({
            componentIdx: docIdx,
            actionName: "submitAllAnswers",
            args: {},
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[docIdx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[docIdx].stateValues.creditAchieved).eq(0.5);

        // answer credit credit achieved are their individual credit achieved
        expect(stateVariables[answer1Idx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[answer1Idx].stateValues.creditAchieved).eq(1);
        expect(stateVariables[answer2Idx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[answer2Idx].stateValues.creditAchieved).eq(0);

        // since math input are supposed to show the color of the document,
        // they should reflect the credit achieved of the document as a whole
        expect(stateVariables[mathInput1Idx].stateValues.justSubmitted).eq(
            true,
        );
        expect(stateVariables[mathInput1Idx].stateValues.creditAchieved).eq(
            0.5,
        );

        expect(stateVariables[mathInput2Idx].stateValues.justSubmitted).eq(
            true,
        );
        expect(stateVariables[mathInput2Idx].stateValues.creditAchieved).eq(
            0.5,
        );
    });

    it("force individual answer coloring  with document-wide check work", async () => {
        const doenetML = `
    <document name="doc" sectionWideCheckWork colorAnswersSeparately>
        <answer name="ans1">
            <mathInput name="mi1"/>
                x
            </answer>
        <mathInput name="mi2" forAnswer="$ans2"/>
        <answer name="ans2">
            <award><when>$mi2=a</when></award>
        </answer>
    </document>
  `;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        const docIdx = await resolvePathToNodeIdx("doc");
        const answer1Idx = await resolvePathToNodeIdx("ans1");
        const answer2Idx = await resolvePathToNodeIdx("ans2");
        const mathInput1Idx = await resolvePathToNodeIdx("mi1");
        const mathInput2Idx = await resolvePathToNodeIdx("mi2");

        await core.requestAction({
            componentIdx: docIdx,
            actionName: "submitAllAnswers",
            args: {},
        });

        await updateMathInputValue({
            latex: "x",
            componentIdx: mathInput1Idx,
            core,
        });

        await core.requestAction({
            componentIdx: docIdx,
            actionName: "submitAllAnswers",
            args: {},
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[docIdx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[docIdx].stateValues.creditAchieved).eq(0.5);

        // answer credit credit achieved are their individual credit achieved
        expect(stateVariables[answer1Idx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[answer1Idx].stateValues.creditAchieved).eq(1);
        expect(stateVariables[answer2Idx].stateValues.justSubmitted).eq(true);
        expect(stateVariables[answer2Idx].stateValues.creditAchieved).eq(0);

        // since colorAnswersSeparately is set,
        // math inputs should reflect their own answer credit achieved
        expect(stateVariables[mathInput1Idx].stateValues.justSubmitted).eq(
            true,
        );
        expect(stateVariables[mathInput1Idx].stateValues.creditAchieved).eq(1);

        expect(stateVariables[mathInput2Idx].stateValues.justSubmitted).eq(
            true,
        );
        expect(stateVariables[mathInput2Idx].stateValues.creditAchieved).eq(0);
    });

    it(
        "focused state variable: implicit math input",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <answer name="ans">x+y</answer>
    <boolean extend="$ans.focused" name="f" />
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const ansIdx = await resolvePathToNodeIdx("ans");
            expect(stateVariables[ansIdx].stateValues.focused).eq(false);

            // Get the implicit mathInput child
            const implicitMathInputIdx =
                stateVariables[ansIdx].activeChildren[0].componentIdx;

            // Focus the implicit input
            await focusChanged({
                focused: true,
                componentIdx: implicitMathInputIdx,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[ansIdx].stateValues.focused).eq(true);

            // Blur the implicit input
            await focusChanged({
                focused: false,
                componentIdx: implicitMathInputIdx,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[ansIdx].stateValues.focused).eq(false);
        },
    );

    it(
        "focused state variable: implicit text input",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <answer name="ans" type="text">hello</answer>
    <boolean extend="$ans.focused" name="f" />
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const ansIdx = await resolvePathToNodeIdx("ans");
            expect(stateVariables[ansIdx].stateValues.focused).eq(false);

            // Get the implicit textInput child
            const implicitTextInputIdx =
                stateVariables[ansIdx].activeChildren[0].componentIdx;

            // Focus the implicit input
            await focusChanged({
                focused: true,
                componentIdx: implicitTextInputIdx,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[ansIdx].stateValues.focused).eq(true);

            // Blur the implicit input
            await focusChanged({
                focused: false,
                componentIdx: implicitTextInputIdx,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[ansIdx].stateValues.focused).eq(false);
        },
    );

    it("focused state variable: explicit inputs via forAnswer", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="mi" forAnswer="$ans" />
    <textInput name="ti" forAnswer="$ans" />
    <answer name="ans"><award><when>$mi = x and $ti = hello</when></award></answer>
    <boolean extend="$ans.focused" name="f" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        const ansIdx = await resolvePathToNodeIdx("ans");
        const miIdx = await resolvePathToNodeIdx("mi");
        const tiIdx = await resolvePathToNodeIdx("ti");

        expect(stateVariables[ansIdx].stateValues.focused).eq(false);

        // Focus mathInput: answer should be focused
        await focusChanged({
            focused: true,
            componentIdx: miIdx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[ansIdx].stateValues.focused).eq(true);

        // Blur mathInput; focus textInput: answer should still be focused
        await focusChanged({
            focused: false,
            componentIdx: miIdx,
            core,
        });
        await focusChanged({
            focused: true,
            componentIdx: tiIdx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[ansIdx].stateValues.focused).eq(true);

        // Blur textInput: answer should be unfocused
        await focusChanged({
            focused: false,
            componentIdx: tiIdx,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[ansIdx].stateValues.focused).eq(false);
    });

    it(
        "focused state variable: implicit choice input",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <answer name="ans">
      <choice>cat</choice>
      <choice>dog</choice>
    </answer>
    <boolean extend="$ans.focused" name="f" />
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const ansIdx = await resolvePathToNodeIdx("ans");
            expect(stateVariables[ansIdx].stateValues.focused).eq(false);

            // Get the implicit choiceInput child
            const implicitChoiceInputIdx =
                stateVariables[ansIdx].activeChildren[0].componentIdx;

            // Focus the implicit input
            await focusChanged({
                focused: true,
                componentIdx: implicitChoiceInputIdx,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[ansIdx].stateValues.focused).eq(true);

            // Blur the implicit input
            await focusChanged({
                focused: false,
                componentIdx: implicitChoiceInputIdx,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[ansIdx].stateValues.focused).eq(false);
        },
    );

    it("focused state variable: answer with no inputs", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <answer name="ans"><award><when>true</when></award></answer>
    <boolean extend="$ans.focused" name="f" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        const ansIdx = await resolvePathToNodeIdx("ans");
        // Should be false since there are no inputs
        expect(stateVariables[ansIdx].stateValues.focused).eq(false);
    });

    it("colorInputsSeparately with two mathInputs and separate awards", async () => {
        // Each award references a different input; per-input coloring should
        // color each box independently based on which award(s) it is covered by.
        const doenetML = `
  <mathInput name="mi1" forAnswer="$ans" />
  <mathInput name="mi2" forAnswer="$ans" />
  <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
    <award name="aw1" credit="0.5"><when>$mi1 = x</when></award>
    <award name="aw2" credit="0.5"><when>$mi2 = y</when></award>
    <award name="aw3" credit="0"><when>$mi1 = z</when></award>
  </answer>
  `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const ansIdx = await resolvePathToNodeIdx("ans");
        const mi1Idx = await resolvePathToNodeIdx("mi1");
        const mi2Idx = await resolvePathToNodeIdx("mi2");

        // Helper: submit and check per-input creditAchieved
        async function checkCreditAfterSubmit({
            mi1Latex,
            mi2Latex,
            expectedCredit,
            expectedMi1Credit,
            expectedMi2Credit,
        }: {
            mi1Latex: string;
            mi2Latex: string;
            expectedCredit: number;
            expectedMi1Credit: number;
            expectedMi2Credit: number;
        }) {
            await updateMathInputValue({
                latex: mi1Latex,
                componentIdx: mi1Idx,
                core,
            });
            await updateMathInputValue({
                latex: mi2Latex,
                componentIdx: mi2Idx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });

            const sv = await core.returnAllStateVariables(false, true);

            expect(sv[ansIdx].stateValues.creditAchieved).closeTo(
                expectedCredit,
                1e-12,
            );
            expect(sv[mi1Idx].stateValues.creditAchieved).closeTo(
                expectedMi1Credit,
                1e-12,
                `mi1 credit: expected ${expectedMi1Credit}`,
            );
            expect(sv[mi2Idx].stateValues.creditAchieved).closeTo(
                expectedMi2Credit,
                1e-12,
                `mi2 credit: expected ${expectedMi2Credit}`,
            );
        }

        // Both correct: both get full credit
        await checkCreditAfterSubmit({
            mi1Latex: "x",
            mi2Latex: "y",
            expectedCredit: 1,
            expectedMi1Credit: 1,
            expectedMi2Credit: 1,
        });

        // mi1 correct, mi2 wrong: mi1 green, mi2 red
        await checkCreditAfterSubmit({
            mi1Latex: "x",
            mi2Latex: "z",
            expectedCredit: 0.5,
            expectedMi1Credit: 1,
            expectedMi2Credit: 0,
        });

        // mi1 wrong, mi2 correct: mi1 red, mi2 green
        await checkCreditAfterSubmit({
            mi1Latex: "a",
            mi2Latex: "y",
            expectedCredit: 0.5,
            expectedMi1Credit: 0,
            expectedMi2Credit: 1,
        });

        // Both wrong: both red
        await checkCreditAfterSubmit({
            mi1Latex: "a",
            mi2Latex: "b",
            expectedCredit: 0,
            expectedMi1Credit: 0,
            expectedMi2Credit: 0,
        });

        // mi1 = z matches aw3 (credit=0 award): maxCredit for mi1 = 0.5 (aw1),
        // aw3 is awarded but contributes 0 — so mi1 shows 0/0.5 = 0
        await checkCreditAfterSubmit({
            mi1Latex: "z",
            mi2Latex: "y",
            expectedCredit: 0.5,
            expectedMi1Credit: 0,
            expectedMi2Credit: 1,
        });
    });

    it("colorInputsSeparately: award credit above 1 is capped for per-input credit", async () => {
        // An award's earned credit is capped at 1, so the per-input maximum
        // must be capped the same way or a correct input would get only 1/2.
        const doenetML = `
  <answer name="ans" colorInputsSeparately>
    <mathInput name="mi" />
    <award credit="2" referencesAreResponses="$mi"><when>$mi = x</when></award>
    <award credit="0.5" referencesAreResponses="$mi"><when>$mi = y</when></award>
  </answer>
  `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const ansIdx = await resolvePathToNodeIdx("ans");
        const miIdx = await resolvePathToNodeIdx("mi");

        for (const [latex, expectedCredit] of [
            ["x", 1],
            ["y", 0.5],
            ["z", 0],
        ] as const) {
            await updateMathInputValue({ latex, componentIdx: miIdx, core });
            await submitAnswer({ componentIdx: ansIdx, core });

            const sv = await core.returnAllStateVariables(false, true);
            expect(sv[ansIdx].stateValues.creditAchieved).eq(expectedCredit);
            expect(sv[miIdx].stateValues.creditAchieved).eq(expectedCredit);
        }
    });

    it("colorInputsSeparately: award credit above 1 with matchPartial gives each input the fraction satisfied", async () => {
        const doenetML = `
  <mathInput name="mi1" forAnswer="$ans" />
  <mathInput name="mi2" forAnswer="$ans" />
  <answer name="ans" colorInputsSeparately>
    <award credit="2" matchPartial><when>$mi1 = x and $mi2 = y</when></award>
  </answer>
  `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const ansIdx = await resolvePathToNodeIdx("ans");
        const mi1Idx = await resolvePathToNodeIdx("mi1");
        const mi2Idx = await resolvePathToNodeIdx("mi2");

        await updateMathInputValue({ latex: "x", componentIdx: mi1Idx, core });
        await updateMathInputValue({ latex: "z", componentIdx: mi2Idx, core });
        await submitAnswer({ componentIdx: ansIdx, core });

        const sv = await core.returnAllStateVariables(false, true);
        expect(sv[ansIdx].stateValues.creditAchieved).eq(0.5);
        expect(sv[mi1Idx].stateValues.creditAchieved).eq(0.5);
        expect(sv[mi2Idx].stateValues.creditAchieved).eq(0.5);
    });

    it("colorInputsSeparately: award with non-numeric credit does not block a later award's per-input credit", async () => {
        // Before the clamp, the NaN credit stuck as mi1's maximum, so mi1 fell
        // back to the overall credit (0.5) instead of its own credit (1).
        const doenetML = `
  <mathInput name="mi1" forAnswer="$ans" />
  <mathInput name="mi2" forAnswer="$ans" />
  <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
    <award credit="abc"><when>$mi1 = x</when></award>
    <award credit="0.5"><when>$mi1 = y</when></award>
    <award credit="0.5"><when>$mi2 = z</when></award>
  </answer>
  `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const ansIdx = await resolvePathToNodeIdx("ans");
        const mi1Idx = await resolvePathToNodeIdx("mi1");
        const mi2Idx = await resolvePathToNodeIdx("mi2");

        await updateMathInputValue({ latex: "y", componentIdx: mi1Idx, core });
        await updateMathInputValue({ latex: "w", componentIdx: mi2Idx, core });
        await submitAnswer({ componentIdx: ansIdx, core });

        const sv = await core.returnAllStateVariables(false, true);
        expect(sv[ansIdx].stateValues.creditAchieved).eq(0.5);
        expect(sv[mi1Idx].stateValues.creditAchieved).eq(1);
        expect(sv[mi2Idx].stateValues.creditAchieved).eq(0);
    });

    it("colorInputsSeparately: input with no covering award falls back to overall credit", async () => {
        // mi3 is not referenced by any award, so it should fall back to the
        // answer's overall creditAchieved rather than getting a per-input value.
        const doenetML = `
  <mathInput name="mi1" forAnswer="$ans" />
  <mathInput name="mi2" forAnswer="$ans" />
  <mathInput name="mi3" forAnswer="$ans" />
  <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
    <award name="aw1" credit="0.5"><when>$mi1 = x</when></award>
    <award name="aw2" credit="0.5"><when>$mi2 = y</when></award>
  </answer>
  `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const ansIdx = await resolvePathToNodeIdx("ans");
        const mi1Idx = await resolvePathToNodeIdx("mi1");
        const mi2Idx = await resolvePathToNodeIdx("mi2");
        const mi3Idx = await resolvePathToNodeIdx("mi3");

        await updateMathInputValue({ latex: "x", componentIdx: mi1Idx, core });
        await updateMathInputValue({ latex: "y", componentIdx: mi2Idx, core });
        await updateMathInputValue({ latex: "q", componentIdx: mi3Idx, core });
        await submitAnswer({ componentIdx: ansIdx, core });

        const sv = await core.returnAllStateVariables(false, true);
        expect(sv[ansIdx].stateValues.creditAchieved).closeTo(1, 1e-12);
        // mi1 and mi2 get per-input coloring
        expect(sv[mi1Idx].stateValues.creditAchieved).closeTo(1, 1e-12);
        expect(sv[mi2Idx].stateValues.creditAchieved).closeTo(1, 1e-12);
        // mi3 has no covering award → falls back to overall answer credit (1)
        expect(sv[mi3Idx].stateValues.creditAchieved).closeTo(1, 1e-12);
    });

    it("colorInputsSeparately: partial credit per input with multiple awards covering one input", async () => {
        // Two awards cover mi1 (different correctness levels); the best awarded
        // one determines actualCredit; maxCredit is the best overall.
        const doenetML = `
  <mathInput name="mi1" forAnswer="$ans" />
  <mathInput name="mi2" forAnswer="$ans" />
  <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
    <award name="aw1" credit="0.4"><when>$mi1 = x</when></award>
    <award name="aw2" credit="0.2"><when>$mi1 = x^2</when></award>
    <award name="aw3" credit="0.6"><when>$mi2 = y</when></award>
  </answer>
  `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const ansIdx = await resolvePathToNodeIdx("ans");
        const mi1Idx = await resolvePathToNodeIdx("mi1");
        const mi2Idx = await resolvePathToNodeIdx("mi2");

        // mi1 = x^2 (partial): aw2 awarded (credit=0.2), maxCredit for mi1=0.4
        // mi2 = y (full): aw3 awarded (credit=0.6), maxCredit for mi2=0.6
        await updateMathInputValue({
            latex: "x^2",
            componentIdx: mi1Idx,
            core,
        });
        await updateMathInputValue({ latex: "y", componentIdx: mi2Idx, core });
        await submitAnswer({ componentIdx: ansIdx, core });

        const sv = await core.returnAllStateVariables(false, true);
        // Overall: top-2 awards selected are aw3 (0.6) + aw2 (0.2) = 0.8
        expect(sv[ansIdx].stateValues.creditAchieved).closeTo(0.8, 1e-12);
        // mi1: actualCredit = 0.2 (aw2 awarded), maxCredit = 0.4 → ratio = 0.5
        expect(sv[mi1Idx].stateValues.creditAchieved).closeTo(0.5, 1e-12);
        // mi2: actualCredit = 0.6 (aw3 awarded), maxCredit = 0.6 → ratio = 1
        expect(sv[mi2Idx].stateValues.creditAchieved).closeTo(1, 1e-12);
    });

    it("colorInputsSeparately: input reference nested inside <math> inside <when> is still detected", async () => {
        // Verifies that referencedStateVars uses descendant traversal, not just
        // direct children. <when><math>$mi1</math>=x</when> puts the shadow of
        // mi1 inside <math>, not as a direct child of <when>.
        const doenetML = `
  <mathInput name="mi1" forAnswer="$ans" />
  <mathInput name="mi2" forAnswer="$ans" />
  <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
    <award name="aw1" credit="0.5"><when><math>$mi1</math>=x</when></award>
    <award name="aw2" credit="0.5"><when><math>$mi2</math>=y</when></award>
  </answer>
  `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const ansIdx = await resolvePathToNodeIdx("ans");
        const mi1Idx = await resolvePathToNodeIdx("mi1");
        const mi2Idx = await resolvePathToNodeIdx("mi2");

        // Both correct
        await updateMathInputValue({ latex: "x", componentIdx: mi1Idx, core });
        await updateMathInputValue({ latex: "y", componentIdx: mi2Idx, core });
        await submitAnswer({ componentIdx: ansIdx, core });

        let sv = await core.returnAllStateVariables(false, true);
        expect(sv[ansIdx].stateValues.creditAchieved).closeTo(1, 1e-12);
        expect(sv[mi1Idx].stateValues.creditAchieved).closeTo(1, 1e-12);
        expect(sv[mi2Idx].stateValues.creditAchieved).closeTo(1, 1e-12);

        // mi1 wrong, mi2 correct
        await updateMathInputValue({ latex: "z", componentIdx: mi1Idx, core });
        await submitAnswer({ componentIdx: ansIdx, core });

        sv = await core.returnAllStateVariables(false, true);
        expect(sv[ansIdx].stateValues.creditAchieved).closeTo(0.5, 1e-12);
        expect(sv[mi1Idx].stateValues.creditAchieved).closeTo(0, 1e-12);
        expect(sv[mi2Idx].stateValues.creditAchieved).closeTo(1, 1e-12);
    });

    it("colorInputsSeparately works for choiceInput implicit values", async () => {
        const doenetML = `
  <choiceInput name="ci" forAnswer="$ans">
    <choice>A</choice>
    <choice>B</choice>
  </choiceInput>
  <mathInput name="mi" forAnswer="$ans" />
  <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
    <award credit="0.5"><when>$ci = B</when></award>
    <award credit="0.5"><when>$mi = x</when></award>
  </answer>
  `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const ansIdx = await resolvePathToNodeIdx("ans");
        const choiceInputIdx = await resolvePathToNodeIdx("ci");
        const mathInputIdx = await resolvePathToNodeIdx("mi");

        await updateSelectedIndices({
            componentIdx: choiceInputIdx,
            selectedIndices: [2],
            core,
        });
        await updateMathInputValue({
            latex: "z",
            componentIdx: mathInputIdx,
            core,
        });
        await submitAnswer({ componentIdx: ansIdx, core });

        const sv = await core.returnAllStateVariables(false, true);
        expect(sv[ansIdx].stateValues.creditAchieved).closeTo(0.5, 1e-12);
        expect(sv[choiceInputIdx].stateValues.creditAchieved).closeTo(1, 1e-12);
        expect(sv[mathInputIdx].stateValues.creditAchieved).closeTo(0, 1e-12);
    });

    it("without colorInputsSeparately all linked inputs use overall credit", async () => {
        const doenetML = `
  <mathInput name="mi1" forAnswer="$ans" />
  <mathInput name="mi2" forAnswer="$ans" />
  <answer name="ans" numAwardsCredited="2">
    <award credit="0.5"><when>$mi1 = x</when></award>
    <award credit="0.5"><when>$mi2 = y</when></award>
  </answer>
  `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const ansIdx = await resolvePathToNodeIdx("ans");
        const mi1Idx = await resolvePathToNodeIdx("mi1");
        const mi2Idx = await resolvePathToNodeIdx("mi2");

        await updateMathInputValue({ latex: "x", componentIdx: mi1Idx, core });
        await updateMathInputValue({ latex: "z", componentIdx: mi2Idx, core });
        await submitAnswer({ componentIdx: ansIdx, core });

        const sv = await core.returnAllStateVariables(false, true);
        expect(sv[ansIdx].stateValues.creditAchieved).closeTo(0.5, 1e-12);
        expect(sv[mi1Idx].stateValues.creditAchieved).closeTo(0.5, 1e-12);
        expect(sv[mi2Idx].stateValues.creditAchieved).closeTo(0.5, 1e-12);
    });
});

describe("An answer's submitted responses through a reload @group4", async () => {
    async function submitAndReload({
        doenetML,
        inputs,
    }: {
        doenetML: string;
        inputs: (
            core: PublicDoenetMLCore,
            resolvePathToNodeIdx: ResolvePathToNodeIdx,
        ) => Promise<void>;
    }) {
        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });
        await inputs(core, resolvePathToNodeIdx);
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans"),
            core,
        });
        const before = await core.returnAllStateVariables(false, true);
        const coreBefore = core;

        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
        const after = await core.returnAllStateVariables(false, true);
        const coreAfter = core;
        /**
         * The types of the submitted responses of `name`, before the reload
         * and after it: those the DoenetML decides (TYPES-2.2, TYPES-2.4).
         */
        async function typesOf(name: string) {
            const idx = await resolvePathToNodeIdx(name);
            return [
                await responseTypes(coreBefore, idx),
                await responseTypes(coreAfter, idx),
            ];
        }
        return { before, after, resolvePathToNodeIdx, typesOf };
    }

    it("a math response is read as a math by expressions outside the answer", async () => {
        const doenetML = `
    <answer name="ans">
        <mathInput name="mi" />
        <award><when>$mi = x</when></award>
    </answer>
    <feedback name="fb" condition="$ans.submittedResponse = z">You typed z</feedback>
    <boolean name="b">$ans.submittedResponse = z</boolean>
    <math name="m">$ans.submittedResponse + 1</math>
    `;

        const { before, after, resolvePathToNodeIdx } = await submitAndReload({
            doenetML,
            async inputs(core, resolvePathToNodeIdx) {
                await updateMathInputValue({
                    latex: "z",
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });
            },
        });

        for (const sv of [before, after]) {
            const stateValues = async (name: string) =>
                sv[await resolvePathToNodeIdx(name)].stateValues;
            expect((await stateValues("fb")).hide).eq(false);
            expect((await stateValues("b")).value).eq(true);
            expect((await stateValues("m")).value.tree).eqls(["+", "z", 1]);
            expect((await stateValues("ans")).submittedResponses[0].tree).eq(
                "z",
            );
        }
    });

    it(
        "responses of each type come back as they were submitted",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <answer name="ans">
        <mathInput name="mi" />
        <textInput name="ti" />
        <booleanInput name="bi" />
        <award><when>
            $mi = x and $ti = hello and $bi
            and <number isResponse>2$mi</number> = 6
            and <point isResponse>($mi, 2)</point> = (3, 2)
        </when></award>
    </answer>
    `;

            const { before, after, resolvePathToNodeIdx, typesOf } =
                await submitAndReload({
                    doenetML,
                    async inputs(core, resolvePathToNodeIdx) {
                        await updateMathInputValue({
                            latex: "3",
                            componentIdx: await resolvePathToNodeIdx("mi"),
                            core,
                        });
                        await updateTextInputValue({
                            text: "hello",
                            componentIdx: await resolvePathToNodeIdx("ti"),
                            core,
                        });
                        await updateBooleanInputValue({
                            boolean: true,
                            componentIdx: await resolvePathToNodeIdx("bi"),
                            core,
                        });
                    },
                });

            const ansIdx = await resolvePathToNodeIdx("ans");
            for (const types of await typesOf("ans")) {
                expect(types).eqls([
                    "math",
                    "text",
                    "boolean",
                    "number",
                    "point",
                ]);
            }
            for (const sv of [before, after]) {
                const { submittedResponses } = sv[ansIdx].stateValues;
                expect(submittedResponses[0].tree).eq(3);
                expect(submittedResponses[1]).eq("hello");
                expect(submittedResponses[2]).eq(true);
                expect(submittedResponses[3]).eq(6);
                expect(submittedResponses[4].tree).eqls(["vector", 3, 2]);
            }
        },
    );

    it(
        "a label, a subset, a matrix and an angle response keep their kinds of value",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <label name="L">hello</label>
    <subsetOfRealsInput name="S" />
    <matrix name="M"><row>1 2</row></matrix>
    <angle name="A">pi/3</angle>
    <answer name="ans">
        <considerAsResponses>$L $S $M $A</considerAsResponses>
        <award><when>true</when></award>
    </answer>
    `;

            const { before, after, resolvePathToNodeIdx, typesOf } =
                await submitAndReload({
                    doenetML,
                    async inputs(core, resolvePathToNodeIdx) {
                        await core.requestAction({
                            componentIdx: await resolvePathToNodeIdx("S"),
                            actionName: "setToR",
                            args: {},
                        });
                    },
                });

            const ansIdx = await resolvePathToNodeIdx("ans");
            for (const types of await typesOf("ans")) {
                expect(types).eqls([
                    "label",
                    "subsetOfReals",
                    "matrix",
                    "angle",
                ]);
            }
            for (const sv of [before, after]) {
                const { submittedResponses } = sv[ansIdx].stateValues;
                expect(submittedResponses[0]).eq("hello");
                expect(submittedResponses[1]).not.toBeInstanceOf(me.class);
                expect(submittedResponses[1].toString()).eq("ℝ");
                expect(submittedResponses[2].tree).eqls([
                    "matrix",
                    ["tuple", 1, 2],
                    ["tuple", ["tuple", 1, 2]],
                ]);
                expect(submittedResponses[3].tree).eqls(["/", "pi", 3]);
            }
        },
    );

    it(
        "a subsetOfReals written or extended as a response is recorded as its subset",
        { tags: ["internal"] },
        async () => {
            // A `$sor` is a value reference presenting as a math, and is
            // recorded as the math (CHOICES-1.5)
            const doenetML = `
    <subsetOfReals name="sor">(0,1)</subsetOfReals>
    <answer name="ans">
        <considerAsResponses>
            <subsetOfReals>[2,3)</subsetOfReals>
            <subsetOfReals extend="$sor" />
            $sor
        </considerAsResponses>
        <award><when>true</when></award>
    </answer>
    <answer name="ans2">
        <award><when><subsetOfReals extend="$sor" isResponse /> = (0,1)</when></award>
    </answer>
    `;

            const { before, after, resolvePathToNodeIdx, typesOf } =
                await submitAndReload({
                    doenetML,
                    async inputs(core, resolvePathToNodeIdx) {
                        await submitAnswer({
                            componentIdx: await resolvePathToNodeIdx("ans2"),
                            core,
                        });
                    },
                });

            const ansIdx = await resolvePathToNodeIdx("ans");
            const ans2Idx = await resolvePathToNodeIdx("ans2");
            for (const types of await typesOf("ans")) {
                expect(types).eqls(["subsetOfReals", "subsetOfReals", "math"]);
            }
            for (const types of await typesOf("ans2")) {
                expect(types).eqls(["subsetOfReals"]);
            }
            for (const sv of [before, after]) {
                const { submittedResponses } = sv[ansIdx].stateValues;
                expect(submittedResponses[0]).not.toBeInstanceOf(me.class);
                expect(submittedResponses[0].toString()).eq("(2,3) U {2}");
                expect(submittedResponses[1]).not.toBeInstanceOf(me.class);
                expect(submittedResponses[1].toString()).eq("(0,1)");
                expect(submittedResponses[2].tree).eqls([
                    "interval",
                    ["tuple", 0, 1],
                    ["tuple", false, false],
                ]);

                expect(sv[ans2Idx].stateValues.creditAchieved).eq(1);
                expect(
                    sv[ans2Idx].stateValues.submittedResponses[0],
                ).not.toBeInstanceOf(me.class);
                expect(
                    sv[ans2Idx].stateValues.submittedResponses[0].toString(),
                ).eq("(0,1)");
            }
        },
    );

    it("a submitted angle response is read as that angle through a reference", async () => {
        const doenetML = `
    <angle name="A">pi/3</angle>
    <answer name="ans">
        <considerAsResponses>$A</considerAsResponses>
        <award><when>true</when></award>
    </answer>
    <math name="m">$ans.submittedResponse</math>
    <math name="m2" extend="$ans.submittedResponse" />
    <angle name="A2" extend="$ans.submittedResponse" />
    <boolean name="b">$ans.submittedResponse = pi/3</boolean>
    <feedback name="fb" condition="$ans.submittedResponse = pi/3">matched</feedback>
    `;

        const { before, after, resolvePathToNodeIdx } = await submitAndReload({
            doenetML,
            async inputs() {},
        });

        for (const sv of [before, after]) {
            const stateValues = async (name: string) =>
                sv[await resolvePathToNodeIdx(name)].stateValues;
            expect((await stateValues("m")).value.tree).eqls(["/", "pi", 3]);
            expect((await stateValues("m2")).value.tree).eqls(["/", "pi", 3]);
            expect((await stateValues("A2")).radians.tree).eqls(["/", "pi", 3]);
            expect((await stateValues("b")).value).eq(true);
            expect((await stateValues("fb")).hide).eq(false);
        }
    });

    it("an angle extending a submitted angle response draws it unless its attributes, points or lines give the angle", async () => {
        const doenetML = `
    <mathInput name="mi" />
    <angle name="A" radians="$mi" />
    <answer name="ans">
        <considerAsResponses>$A</considerAsResponses>
        <award><when>true</when></award>
    </answer>
    <graph>
        <line name="l1" through="(0,0) (1,0)" />
        <line name="l2" through="(0,0) (1,1)" />
        <angle name="A2" extend="$ans.submittedResponse" />
        <angle name="A3" extend="$ans.submittedResponse" through="(1,1) (0,0)" />
        <angle name="A4" extend="$ans.submittedResponse" degrees="30" />
        <angle name="A5" extend="$ans.submittedResponse" through="(1,0) (0,0) (-1,1)" />
        <angle name="A6" extend="$ans.submittedResponse" betweenLines="$l1 $l2" />
        <angle name="A7" extend="$ans.submittedResponse" betweenLines="$l2" />
    </graph>
    `;

        // A2's third point for each response. A3's first point is (1,1),
        // and A7's first arm lies along l2, so their third points are A2's
        // rotated by π/4. A blank or symbolic response gives no third point.
        for (const { latex, radians, third } of [
            {
                latex: "\\pi/3",
                radians: ["/", "pi", 3],
                third: [Math.cos(Math.PI / 3), Math.sin(Math.PI / 3)],
            },
            { latex: "", radians: "\uff3f", third: null },
            { latex: "x", radians: "x", third: null },
        ]) {
            const { before, after, resolvePathToNodeIdx } =
                await submitAndReload({
                    doenetML,
                    async inputs(core, resolvePathToNodeIdx) {
                        await updateMathInputValue({
                            latex,
                            componentIdx: await resolvePathToNodeIdx("mi"),
                            core,
                        });
                    },
                });

            for (const sv of [before, after]) {
                const stateValues = async (name: string) =>
                    sv[await resolvePathToNodeIdx(name)].stateValues;

                for (const [name, offset] of [
                    ["A2", 0],
                    ["A3", Math.PI / 4],
                    ["A7", Math.PI / 4],
                ] as const) {
                    const { radians: r, points } = await stateValues(name);
                    expect(r.tree).eqls(radians);
                    if (third) {
                        const [x, y] = points[2].map((c: any) =>
                            c.evaluate_to_constant(),
                        );
                        const [c, s] = [Math.cos(offset), Math.sin(offset)];
                        expect(x).closeTo(c * third[0] - s * third[1], 1e-12);
                        expect(y).closeTo(s * third[0] + c * third[1], 1e-12);
                    } else {
                        expect(points[2].map((c: any) => c.tree)).eqls([
                            "\uff3f",
                            "\uff3f",
                        ]);
                    }
                }

                expect((await stateValues("A4")).radians.tree).eqls([
                    "/",
                    "pi",
                    6,
                ]);
                expect(
                    (await stateValues("A5")).radians.evaluate_to_constant(),
                ).closeTo((3 * Math.PI) / 4, 1e-12);
                expect(
                    (await stateValues("A6")).radians.evaluate_to_constant(),
                ).closeTo(Math.PI / 4, 1e-12);
            }
        }
    });

    it("a copy of an angle extending a submitted angle response keeps the response for when its points drop below three", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="n" prefill="3" />
    <angle name="A">pi/3</angle>
    <answer name="ans">
        <considerAsResponses>$A</considerAsResponses>
        <award><when>true</when></award>
    </answer>
    <graph>
        <repeatForSequence name="pts" length="$n" valueName="i"><point>($i, $i^2)</point></repeatForSequence>
        <angle name="C" extend="$ans.submittedResponse" through="$pts" />
        <conditionalContent name="cc" condition="$ans.creditAchieved = 1">
            <angle name="D" copy="$C" />
        </conditionalContent>
    </graph>
    `,
        });

        // D is made once the response is submitted
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans"),
            core,
        });

        async function check_items(radians: number) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["C", "cc.D"]) {
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.radians.evaluate_to_constant(),
                ).closeTo(radians, 1e-12);
            }
        }

        const r3 = 2 * Math.PI - Math.atan2(5, 1) + Math.atan2(-3, -1);
        await check_items(r3);

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items(Math.PI / 3);

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items(r3);
    });
});
