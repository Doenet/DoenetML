/**
 * The descriptions of how a submission's correctness is shown
 * (`./correctness.ts`), on flat DAST written by hand in the form each core
 * sends it, as the probe of both cores recorded it. The cases run them on
 * both cores' own flat DAST.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDast } from "@doenet/utils";
import { describeCorrectness, elementDrawn } from "./correctness";
import { rendersDifferences } from "./graphics";

/** A flat DAST of `elements`, each `[name, props, children ids]`, the
 * first at the root; ids are places in the list. */
function dast(
    elements: [string, Record<string, unknown>, number[]?][],
): HeadlessFlatDast {
    return {
        type: "root",
        children: [{ id: 0, annotation: "original" }],
        elements: elements.map(([name, props, children], id) => ({
            type: "element",
            name,
            attributes: {},
            children: (children ?? []).map((c) => ({
                id: c,
                annotation: "original",
            })),
            data: { id, props },
        })),
    } as unknown as HeadlessFlatDast;
}

/** The description of element `id` of `d`. */
function described(d: HeadlessFlatDast, id: number) {
    return describeCorrectness(d, (d.elements as any)[id]);
}

describe("a slider", () => {
    const js = {
        label: "a",
        labelHasLatex: false,
        value: 1 / 3,
        valueForDisplay: 0.333,
        showValue: true,
        showTicks: true,
        width: { size: 50, isAbsolute: false },
    };

    it("is described by its value, how that is shown, its label, ticks and width", () => {
        expect(described(dast([["slider", js]]), 0)).toEqual({
            kind: "slider",
            label: "a",
            labelHasLatex: false,
            value: 1 / 3,
            valueShown: "0.333",
            ticks: true,
            width: "50%",
        });
    });

    it("shows no value when showValue is off, and what isn't sent is undefined", () => {
        expect(
            described(dast([["slider", { ...js, showValue: false }]]), 0),
        ).toMatchObject({ valueShown: "" });
        const cells = described(dast([["slider", { value: 2 }]]), 0)!;
        expect(cells).toMatchObject({ value: 2 });
        expect(rendersDifferences({ valueShown: "2" }, cells)).toEqual([
            'valueShown is not sent, expected "2"',
        ]);
    });
});

/** The JavaScript core's props for an answer or input, as sent. */
const jsProps = {
    showCheckWork: false,
    justSubmitted: false,
    creditAchieved: 0,
    showCorrectness: true,
    colorCorrectness: true,
    numAttemptsLeft: null,
    submitLabel: "Check Work",
    disabled: false,
};

/** The cells core's props for an answer, as sent. */
const cellsAnswer = {
    justSubmitted: false,
    creditAchieved: 0,
    numAttemptsLeft: null,
    submitLabel: "Check Work",
    submitLabelNoCorrectness: "Submit Response",
    numSubmissions: 0,
    delegateCheckWork: true,
    delegateCheckWorkToInput: true,
    disabled: false,
};

describe("an answer's check-work button, on the JavaScript core", () => {
    it("is drawn by the one input beside it, or by the answer itself", () => {
        const byInput = dast([
            ["document", {}, [1]],
            ["answer", { ...jsProps }, [2]],
            ["mathInput", { ...jsProps, showCheckWork: true }],
        ]);
        expect(described(byInput, 1)).toEqual({
            kind: "answer",
            checkWork: {
                state: "unsubmitted",
                label: "Check Work",
                disabled: false,
            },
        });
        const byAnswer = dast([
            ["document", {}, [1]],
            [
                "answer",
                {
                    ...jsProps,
                    showCheckWork: true,
                    submitLabel: "Go",
                },
                [2],
            ],
            ["mathInput", { ...jsProps }],
        ]);
        expect(described(byAnswer, 1)).toMatchObject({
            checkWork: { label: "Go" },
        });
        // In a container whose check work submits it: no button.
        const none = dast([
            ["document", {}, [1]],
            ["answer", { ...jsProps }, [2]],
            ["mathInput", { ...jsProps }],
        ]);
        expect(described(none, 1)).toEqual({
            kind: "answer",
            checkWork: null,
        });
    });

    it("says correct, incorrect, or partial with its percent once just submitted, and submitted where correctness isn't shown", () => {
        const button = (props: Record<string, unknown>) =>
            described(
                dast([
                    ["document", {}, [1]],
                    ["answer", { ...jsProps, showCheckWork: true, ...props }],
                ]),
                1,
            );
        expect(button({ creditAchieved: 1 })).toMatchObject({
            checkWork: { state: "unsubmitted" },
        });
        expect(
            button({ justSubmitted: true, creditAchieved: 1 }),
        ).toMatchObject({ checkWork: { state: "correct" } });
        expect(
            button({ justSubmitted: true, creditAchieved: 0 }),
        ).toMatchObject({ checkWork: { state: "incorrect" } });
        expect(
            button({ justSubmitted: true, creditAchieved: 0.666 }),
        ).toMatchObject({ checkWork: { state: "partial", percent: 67 } });
        expect(
            button({
                justSubmitted: true,
                creditAchieved: 1,
                showCorrectness: false,
            }),
        ).toMatchObject({ checkWork: { state: "submitted" } });
        // The JavaScript renderer shows exactly 1 as correct and exactly 0
        // as incorrect; any other credit is a percent.
        expect(
            button({ justSubmitted: true, creditAchieved: 2 }),
        ).toMatchObject({ checkWork: { state: "partial", percent: 200 } });
        // No attempts left: it shows the last result, disabled.
        expect(button({ numAttemptsLeft: 0, creditAchieved: 0 })).toMatchObject(
            {
                checkWork: { state: "incorrect", disabled: true },
            },
        );
        expect(button({ disabled: true })).toMatchObject({
            checkWork: { state: "unsubmitted", disabled: true },
        });
    });
});

describe("a list input and a container known by what it sends, on the JavaScript core", () => {
    it("describes a list math input as a mathInput, and finds the answer's button on it", () => {
        const d = dast([
            ["document", {}, [1]],
            ["answer", { ...jsProps }, [2]],
            [
                "_mathListInput",
                {
                    ...jsProps,
                    showCheckWork: true,
                    justSubmitted: true,
                    creditAchieved: 1,
                },
            ],
        ]);
        expect(described(d, 1)).toMatchObject({
            checkWork: { state: "correct" },
        });
        expect(described(d, 2)).toEqual({
            kind: "mathInput",
            correctness: "correct",
        });
    });

    it("describes a statement the cells core sends with no props as a container drawing no button", () => {
        const d = dast([
            ["document", {}, [1]],
            ["statement", {}],
        ]);
        expect(described(d, 1)).toEqual({
            kind: "statement",
            checkWork: null,
        });
    });

    it("describes any element that sends createSubmitAllButton as a container", () => {
        const d = dast([
            ["document", {}, [1]],
            [
                "statement",
                {
                    ...jsProps,
                    showCheckWork: true,
                    createSubmitAllButton: true,
                },
            ],
        ]);
        expect(described(d, 1)).toMatchObject({
            kind: "statement",
            checkWork: { state: "unsubmitted" },
        });
    });
});

describe("an answer's check-work button, on the cells core", () => {
    const button = (props: Record<string, unknown>) =>
        described(
            dast([
                ["document", {}, [1]],
                ["answer", { ...cellsAnswer, ...props }, [2]],
                ["mathInput", { creditAchieved: 0 }],
            ]),
            1,
        );

    it("is submitted once it has a submission and was just submitted", () => {
        expect(button({ justSubmitted: true })).toMatchObject({
            checkWork: { state: "unsubmitted" },
        });
        expect(
            button({ justSubmitted: true, numSubmissions: 1 }),
        ).toMatchObject({ checkWork: { state: "incorrect" } });
        expect(
            button({
                justSubmitted: true,
                numSubmissions: 1,
                creditAchieved: 0.5,
            }),
        ).toMatchObject({ checkWork: { state: "partial", percent: 50 } });
        expect(
            button({
                justSubmitted: false,
                numSubmissions: 1,
                creditAchieved: 1,
            }),
        ).toMatchObject({ checkWork: { state: "unsubmitted" } });
    });

    it("says submitted, with the other label, when the core sends showCorrectness false; a credit it doesn't send is 0", () => {
        expect(
            button({
                justSubmitted: true,
                numSubmissions: 1,
                showCorrectness: false,
                creditAchieved: undefined,
            }),
        ).toEqual({
            kind: "answer",
            checkWork: {
                state: "submitted",
                label: "Submit Response",
                disabled: false,
            },
        });
        expect(
            button({
                justSubmitted: true,
                numSubmissions: 1,
                creditAchieved: undefined,
            }),
        ).toMatchObject({ checkWork: { state: "incorrect" } });
    });

    it("draws none in a container whose check work submits it, and is disabled with no attempts left", () => {
        expect(button({ delegateCheckWorkToInput: false })).toEqual({
            kind: "answer",
            checkWork: null,
        });
        expect(
            button({
                delegateCheckWork: false,
                delegateCheckWorkToInput: false,
            }),
        ).toMatchObject({ checkWork: { state: "unsubmitted" } });
        expect(button({ numAttemptsLeft: 0, numSubmissions: 1 })).toMatchObject(
            {
                checkWork: { state: "incorrect", disabled: true },
            },
        );
    });
});

describe("an input's correctness", () => {
    it("on the JavaScript core: by its own credit, when it colors and was just submitted", () => {
        const input = (props: Record<string, unknown>) =>
            described(
                dast([
                    ["document", {}, [1]],
                    ["mathInput", { ...jsProps, ...props }],
                ]),
                1,
            );
        expect(input({ creditAchieved: 1 })).toEqual({
            kind: "mathInput",
            correctness: "none",
        });
        expect(input({ justSubmitted: true, creditAchieved: 1 })).toMatchObject(
            { correctness: "correct" },
        );
        expect(
            input({ justSubmitted: true, creditAchieved: 0.5 }),
        ).toMatchObject({ correctness: "partial" });
        expect(input({ justSubmitted: true, creditAchieved: 0 })).toMatchObject(
            { correctness: "incorrect" },
        );
        expect(input({ justSubmitted: true, creditAchieved: 2 })).toMatchObject(
            { correctness: "partial" },
        );
        expect(
            input({
                justSubmitted: true,
                creditAchieved: 1,
                colorCorrectness: false,
            }),
        ).toMatchObject({ correctness: "none" });
        expect(input({ numAttemptsLeft: 0, creditAchieved: 0 })).toMatchObject({
            correctness: "incorrect",
        });
    });

    it("on the cells core: by its credit, while the answer around it was just submitted; none outside an answer", () => {
        const around = (answer: Record<string, unknown>, credit: unknown) =>
            described(
                dast([
                    ["document", {}, [1]],
                    ["answer", { ...cellsAnswer, ...answer }, [2]],
                    ["textInput", { creditAchieved: credit }],
                ]),
                2,
            );
        expect(around({}, 1)).toMatchObject({
            kind: "textInput",
            correctness: "none",
        });
        expect(
            around({ justSubmitted: true, numSubmissions: 1 }, 1),
        ).toMatchObject({ correctness: "correct" });
        expect(
            around({ justSubmitted: true, numSubmissions: 1 }, 0.5),
        ).toMatchObject({ correctness: "partial" });
        expect(
            around({ justSubmitted: true, numSubmissions: 1 }, 0),
        ).toMatchObject({ correctness: "incorrect" });
        // The prototype's renderer: 1 or more is correct.
        expect(
            around({ justSubmitted: true, numSubmissions: 1 }, 2),
        ).toMatchObject({ correctness: "correct" });
        // Credit held back (the host's showCorrectness flag).
        expect(
            around({ justSubmitted: true, numSubmissions: 1 }, undefined),
        ).toMatchObject({ correctness: "none" });
        // An input outside the answer, which names it in forAnswer.
        const outside = dast([
            ["document", {}, [1, 2]],
            ["mathInput", { creditAchieved: 1 }],
            [
                "answer",
                { ...cellsAnswer, justSubmitted: true, numSubmissions: 1 },
            ],
        ]);
        expect(described(outside, 1)).toMatchObject({ correctness: "none" });
    });
});

describe("a container's check work and title", () => {
    it("on the JavaScript core: its creditAchievedForCheckWork when it sends one", () => {
        const p = (props: Record<string, unknown>) =>
            described(
                dast([
                    ["document", {}, [1]],
                    [
                        "p",
                        {
                            ...jsProps,
                            showCheckWork: true,
                            createSubmitAllButton: true,
                            ...props,
                        },
                    ],
                ]),
                1,
            );
        expect(
            p({
                justSubmitted: true,
                creditAchieved: 1,
                creditAchievedForCheckWork: 0.5,
            }),
        ).toMatchObject({
            kind: "p",
            checkWork: { state: "partial", percent: 50 },
        });
        expect(
            p({
                justSubmitted: true,
                creditAchieved: 0.5,
                creditAchievedForCheckWork: null,
            }),
        ).toMatchObject({ checkWork: { state: "partial", percent: 50 } });
        expect(p({ showCheckWork: false })).toMatchObject({
            checkWork: null,
        });
    });

    it("on the cells core: a button where it sends createSubmitAllButton, submitted once just submitted with a submission", () => {
        const section = (props: Record<string, unknown>) =>
            described(
                dast([
                    ["document", {}, [1]],
                    [
                        "division",
                        {
                            justSubmitted: false,
                            creditAchieved: 0,
                            numAttemptsLeft: null,
                            submitLabel: "Check Work",
                            submitLabelNoCorrectness: "Submit Response",
                            numSubmissions: 0,
                            createSubmitAllButton: true,
                            boxed: false,
                            collapsible: false,
                            ...props,
                        },
                    ],
                ]),
                1,
            );
        // With its heading and frame (`./divisions.test.ts`).
        expect(section({})).toEqual({
            kind: "division",
            checkWork: {
                state: "unsubmitted",
                label: "Check Work",
                disabled: false,
            },
            division: "division",
            heading: "",
            depth: undefined,
            boxed: false,
            collapsible: false,
            open: true,
        });
        expect(
            section({
                justSubmitted: true,
                numSubmissions: 1,
                creditAchieved: 1,
            }),
        ).toMatchObject({ checkWork: { state: "correct" } });
        expect(section({ createSubmitAllButton: undefined })).toMatchObject({
            checkWork: null,
        });
    });

    it("describes each sectioning element as a division, under its own name on the JavaScript core", () => {
        for (const name of [
            "problem",
            "subsection",
            "exercise",
            "definition",
            "part",
            "problems",
            "division",
        ]) {
            expect(
                described(
                    dast([
                        ["document", {}, [1]],
                        [
                            name,
                            {
                                ...jsProps,
                                showCheckWork: true,
                                createSubmitAllButton: true,
                            },
                        ],
                    ]),
                    1,
                ),
            ).toMatchObject({
                kind: "division",
                checkWork: { state: "unsubmitted" },
            });
        }
    });

    it("on the cells core: a container's button is disabled with no attempts left", () => {
        expect(
            described(
                dast([
                    ["document", {}, [1]],
                    [
                        "division",
                        {
                            justSubmitted: true,
                            numSubmissions: 1,
                            creditAchieved: 0,
                            numAttemptsLeft: 0,
                            createSubmitAllButton: true,
                        },
                    ],
                ]),
                1,
            ),
        ).toMatchObject({
            checkWork: { state: "incorrect", disabled: true },
        });
    });

    it("has a title color only when boxed or collapsible", () => {
        const section = (props: Record<string, unknown>) =>
            described(
                dast([
                    ["document", {}, [1]],
                    [
                        "division",
                        {
                            ...jsProps,
                            titleColor: "var(--lightGreen)",
                            titleColorDarkMode: "#1a5e20",
                            ...props,
                        },
                    ],
                ]),
                1,
            );
        expect(section({ boxed: true })).toMatchObject({
            titleColor: "var(--lightGreen)",
            titleColorDarkMode: "#1a5e20",
        });
        expect(section({ collapsible: true })).toMatchObject({
            titleColor: "var(--lightGreen)",
        });
        expect(section({ boxed: false })).not.toHaveProperty("titleColor");
    });

    it("describes a slider by its short description: sent, sent empty, or not sent", () => {
        const slider = (props: Record<string, unknown>) =>
            described(
                dast([
                    ["document", {}, [1]],
                    ["slider", props],
                ]),
                1,
            ) as Record<string, unknown>;
        // The cells core sends one, empty when it reads none.
        expect(slider({ shortDescription: "Speed", value: 1 })).toMatchObject({
            kind: "slider",
            shortDescription: "Speed",
        });
        expect(slider({ shortDescription: "", value: 1 })).toMatchObject({
            kind: "slider",
            shortDescription: "",
        });
        // The JavaScript core sends none: not sent.
        const none = slider({ value: 1 });
        expect(none.kind).toBe("slider");
        expect(none.shortDescription).toBeUndefined();
        expect(
            rendersDifferences({ shortDescription: "" }, none as any),
        ).toEqual(['shortDescription is not sent, expected ""']);
    });

    it("describes none of what shows no correctness", () => {
        const d = dast([
            ["document", {}, [1]],
            ["text", { value: "hi" }],
        ]);
        expect(described(d, 1)).toBe(null);
    });
});

/** What an input's description has of its label when none is sent. */
const NO_LABEL_SENT = {
    label: undefined,
    labelHasLatex: undefined,
    labelPosition: undefined,
};

describe("how an input is labeled", () => {
    const labeled = (labelPosition: string, more: object = {}) => ({
        ...jsProps,
        label: "L \\(x\\)",
        labelHasLatex: true,
        labelPosition,
        ...more,
    });

    it("its label and the side of the box it is on, as sent, and no side for a list of buttons", () => {
        const d = dast([
            ["document", {}, [1, 2, 3]],
            ["mathInput", labeled("start")],
            ["choiceInput", labeled("end", { inline: true })],
            ["choiceInput", labeled("start", { inline: false })],
        ]);
        const label = { label: "L \\(x\\)", labelHasLatex: true };
        expect(described(d, 1)).toMatchObject({
            ...label,
            labelPosition: "start",
        });
        expect(described(d, 2)).toMatchObject({
            ...label,
            labelPosition: "end",
        });
        expect(described(d, 2)).toMatchObject({ inline: true });
        expect(described(d, 3)).toMatchObject({ ...label, inline: false });
        expect(described(d, 1)).not.toHaveProperty("inline");
        expect(described(d, 3)).not.toHaveProperty("labelPosition");
        expect(
            rendersDifferences({ labelPosition: "start" }, described(d, 3)!),
        ).toEqual([
            "it is drawn as a list of buttons, with its label above them: no labelPosition",
        ]);
        expect(
            rendersDifferences(
                { label: "L", labelPosition: "start" },
                described(d, 2)!,
            ),
        ).toEqual([
            'label is "L \\\\(x\\\\)", expected "L"',
            'labelPosition is "end", expected "start"',
        ]);
    });

    it("no side for a toggle button, whose label is in it", () => {
        const d = dast([
            ["document", {}, [1, 2, 3]],
            ["booleanInput", labeled("start", { asToggleButton: true })],
            ["booleanInput", labeled("start", { asToggleButton: false })],
            ["answer", { ...jsProps }, [4]],
            ["booleanInput", labeled("start", { asToggleButton: true })],
        ]);
        for (const toggle of [1, 3]) {
            expect(
                rendersDifferences(
                    { labelPosition: "start" },
                    described(d, toggle)!,
                ),
            ).toEqual([
                "it is drawn as a toggle button, with its label in it: no labelPosition",
            ]);
        }
        expect(rendersDifferences({ inline: true }, described(d, 3)!)).toEqual([
            "its input isn't a choice input: no inline",
        ]);
        expect(described(d, 2)).toMatchObject({ labelPosition: "start" });
    });

    it("an answer's is that of a matrix input, not of its boxes, and of an input that shows no correctness", () => {
        const d = dast([
            ["document", {}, [1, 5]],
            ["answer", { ...jsProps }, [2]],
            ["matrixInput", labeled("start", { label: "M" }), [3, 4]],
            ["mathInput", labeled("start", { label: "" })],
            ["mathInput", labeled("start", { label: "" })],
            ["answer", { ...jsProps }, [6]],
            ["subsetOfRealsInput", labeled("start", { label: "S" })],
        ]);
        expect(described(d, 1)).toMatchObject({ label: "M" });
        expect(described(d, 5)).toMatchObject({ label: "S" });
    });

    it("an answer in a graph has no description, whatever input it has", () => {
        expect(rendersDifferences({ label: "L" }, { kind: "answer" })).toEqual([
            "it is drawn as an answer, which has no description yet: no label to check",
        ]);
    });

    it("an answer's is that of the one input drawn in it, and it has none with no input or several", () => {
        const d = dast([
            ["document", {}, [1, 3, 6, 7, 10]],
            ["answer", { ...jsProps, label: "the answer's" }, [2]],
            ["mathInput", labeled("end")],
            ["answer", { ...jsProps }, [4, 5]],
            ["mathInput", labeled("start")],
            ["mathInput", labeled("start")],
            ["answer", { ...jsProps, label: "the answer's" }, []],
            ["answer", { ...jsProps }, [8, 9]],
            ["textInput", labeled("start", { hidden: true })],
            ["textInput", labeled("end", { label: "shown" })],
            ["answer", { ...jsProps }, [11]],
            ["choiceInput", labeled("start", { inline: false })],
        ]);
        expect(described(d, 1)).toMatchObject({
            label: "L \\(x\\)",
            labelPosition: "end",
        });
        for (const several of [3, 6]) {
            expect(
                rendersDifferences({ label: "L" }, described(d, several)!),
            ).toEqual([
                "it has no one input drawn in it (none, or several): no label",
            ]);
        }
        expect(described(d, 7)).toMatchObject({ label: "shown" });
        expect(
            rendersDifferences({ labelPosition: "start" }, described(d, 10)!),
        ).toEqual([
            "it is drawn as a list of buttons, with its label above them: no labelPosition",
        ]);
    });
});

describe("how an input is presented", () => {
    it("on the JavaScript core: a text input's expanded, width and, when expanded, height, and a math input's minWidth, as CSS lengths", () => {
        const d = dast([
            ["document", {}, [1, 2, 3, 4]],
            [
                "textInput",
                {
                    ...jsProps,
                    expanded: true,
                    width: { size: 50, isAbsolute: false },
                    height: { size: 200, isAbsolute: true },
                },
            ],
            [
                "textInput",
                {
                    ...jsProps,
                    expanded: false,
                    width: { size: 300, isAbsolute: true },
                    height: { size: 200, isAbsolute: true },
                },
            ],
            ["mathInput", { ...jsProps, minWidth: 120 }],
            ["mathInput", { ...jsProps, minWidth: -5 }],
        ]);
        expect(described(d, 1)).toEqual({
            kind: "textInput",
            correctness: "none",
            expanded: true,
            width: "50%",
            height: "200px",
        });
        // A one-line input is a line tall: it has no height, not even one
        // not sent (toStrictEqual tells the two apart).
        expect(described(d, 2)).toStrictEqual({
            kind: "textInput",
            correctness: "none",
            expanded: false,
            width: "300px",
            shortDescription: undefined,
            ...NO_LABEL_SENT,
        });
        expect(described(d, 3)).toMatchObject({ minWidth: "120px" });
        expect(described(d, 4)).toMatchObject({ minWidth: "0px" });
    });

    it("reads a size as its renderer does: a percentage unless it is absolute", () => {
        const d = dast([
            ["document", {}, [1]],
            [
                "textInput",
                {
                    ...jsProps,
                    expanded: true,
                    width: { size: 50 },
                    height: { size: 200, isAbsolute: true },
                },
            ],
        ]);
        expect(described(d, 1)).toMatchObject({
            width: "50%",
            height: "200px",
        });
    });

    it("on the cells core: a text input's expanded as sent, and a size it doesn't send is not sent", () => {
        const d = dast([
            ["document", {}, [1, 2]],
            ["textInput", { expanded: true }],
            ["mathInput", {}],
        ]);
        // toStrictEqual: a size not sent is there, `undefined`, which
        // `rendersDifferences` reads as "not sent", not as a field the
        // kind lacks.
        expect(described(d, 1)).toStrictEqual({
            kind: "textInput",
            correctness: "none",
            expanded: true,
            width: undefined,
            height: undefined,
            shortDescription: undefined,
            ...NO_LABEL_SENT,
        });
        expect(described(d, 2)).toStrictEqual({
            kind: "mathInput",
            correctness: "none",
            minWidth: undefined,
            shortDescription: undefined,
            ...NO_LABEL_SENT,
        });
    });

    it("passes on the values drawn, and fails on another value, on a size not sent, and on a height of a one-line input", () => {
        const js = {
            kind: "textInput",
            correctness: "none" as const,
            expanded: true,
            width: "50%",
            height: "200px",
        };
        expect(
            rendersDifferences(
                { expanded: true, width: "50%", height: "200px" },
                js,
            ),
        ).toEqual([]);
        expect(
            rendersDifferences({ width: "300px", height: "120px" }, js),
        ).toEqual([
            'width is "50%", expected "300px"',
            'height is "200px", expected "120px"',
        ]);
        // A core that ignores the attributes sends no size.
        expect(
            rendersDifferences(
                { expanded: true, width: "50%", height: "200px" },
                {
                    kind: "textInput",
                    correctness: "none",
                    expanded: true,
                    width: undefined,
                    height: undefined,
                },
            ),
        ).toEqual([
            'width is not sent, expected "50%"',
            'height is not sent, expected "200px"',
        ]);
        expect(
            rendersDifferences(
                { expanded: true, height: "200px" },
                {
                    kind: "textInput",
                    correctness: "none",
                    expanded: false,
                    width: "100px",
                },
            ),
        ).toEqual([
            "expanded is false, expected true",
            "it isn't expanded: a one-line input is drawn a line tall, with no height",
        ]);
        expect(
            rendersDifferences(
                { minWidth: "100px" },
                { kind: "mathInput", correctness: "none", minWidth: "50px" },
            ),
        ).toEqual(['minWidth is "50px", expected "100px"']);
        expect(
            rendersDifferences(
                { minWidth: "100px" },
                { kind: "mathInput", correctness: "none", minWidth: undefined },
            ),
        ).toEqual(['minWidth is not sent, expected "100px"']);
        expect(
            rendersDifferences(
                { width: "100px" },
                { kind: "mathInput", correctness: "none", minWidth: "50px" },
            ),
        ).toEqual(["it is drawn as a mathInput, which has no width"]);
    });
});

describe("elementDrawn", () => {
    it("finds an element anywhere, but not inside something hidden", () => {
        const d = dast([
            ["document", {}, [1, 3]],
            ["division", {}, [2]],
            ["answer", {}],
            ["division", { hidden: true }, [4]],
            ["answer", {}],
        ]);
        expect(elementDrawn(d, 2)?.name).toBe("answer");
        expect(elementDrawn(d, 4)).toBe(null);
        expect(elementDrawn(d, 9)).toBe(null);
    });
});

describe("rendersDifferences of a correctness description", () => {
    const answer = {
        kind: "answer",
        checkWork: {
            state: "partial" as const,
            percent: 50,
            label: "Check Work",
            disabled: false,
        },
    };

    it("compares the fields of checkWork named, and says when there is no button or one was expected none", () => {
        expect(
            rendersDifferences({ checkWork: { state: "partial" } }, answer),
        ).toEqual([]);
        expect(
            rendersDifferences(
                { checkWork: { state: "correct", percent: 40 } },
                answer,
            ),
        ).toEqual([
            'checkWork.state is "partial", expected "correct"',
            "checkWork.percent is 50, expected 40",
        ]);
        expect(rendersDifferences({ checkWork: null }, answer)).toEqual([
            "it draws a check-work button (partial), expected none",
        ]);
        expect(
            rendersDifferences(
                { checkWork: { state: "unsubmitted" } },
                { kind: "answer", checkWork: null },
            ),
        ).toEqual(["it draws no check-work button"]);
        expect(
            rendersDifferences(
                { checkWork: { percent: 100 } },
                {
                    kind: "answer",
                    checkWork: {
                        state: "correct",
                        label: "Check Work",
                        disabled: false,
                    },
                },
            ),
        ).toEqual([
            "checkWork.percent: it shows no percent (correct), expected 100",
        ]);
    });

    it("compares an input's correctness, a title's color without case, and says when a title isn't in a bar", () => {
        expect(
            rendersDifferences(
                { correctness: "correct" },
                { kind: "mathInput", correctness: "none" },
            ),
        ).toEqual(['correctness is "none", expected "correct"']);
        expect(
            rendersDifferences(
                { titleColor: "#1A5E20" },
                {
                    kind: "division",
                    checkWork: null,
                    titleColor: "#1a5e20",
                },
            ),
        ).toEqual([]);
        expect(
            rendersDifferences(
                { titleColor: "var(--lightGreen)" },
                { kind: "division", checkWork: null },
            ),
        ).toEqual([
            "its title isn't drawn in a colored bar (it is neither boxed nor collapsible): no titleColor",
        ]);
        expect(
            rendersDifferences(
                { checkWork: null },
                { kind: "mathInput", correctness: "none" },
            ),
        ).toEqual(["it is drawn as a mathInput, which has no checkWork"]);
    });
});
