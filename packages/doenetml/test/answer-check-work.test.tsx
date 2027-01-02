// @vitest-environment jsdom
/**
 * An answer's check-work button (#3342), as `DoenetViewer`'s: a compact
 * button beside the one input it delegates its check work to, else a
 * labelled one; its verdict once submitted, back to its label once the
 * response changes; the attempts left, disabled when none are; "Response
 * Saved" when correctness is hidden; a spinner while a slow submission is
 * checked.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import {
    afterEach,
    beforeAll,
    beforeEach,
    describe,
    expect,
    test,
    vi,
} from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element, loadAllLazyRenderers } from "../src/renderers";
import { Answer } from "../src/renderers/doenet/answer";
import {
    CheckWorkButton,
    PENDING_DELAY_MS,
    useSubmitWithPending,
} from "../src/renderers/doenet/_check-work";
import { AnswerSubmitContext } from "../src/renderers/doenet/_input-credit";
import { WithVirtualKeyboard } from "../src/viewer/virtual-keyboard";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

// The thunk sending an action to the worker becomes a plain action the
// test store hands to the bridge.
vi.mock("../src/state/redux-slices/core", async (original) => {
    const actual = (await original()) as any;
    return {
        ...actual,
        coreActions: {
            ...actual.coreActions,
            dispatchAction: (action: unknown) => ({
                type: "test/dispatchAction",
                payload: action,
            }),
        },
    };
});

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has none; a section watches whether it is seen.
(globalThis as any).IntersectionObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

const packages = resolve(__dirname, "../..");

beforeAll(async () => {
    // The input renderers load when first drawn (`lazy-renderers.ts`);
    // this test draws at once, so it loads them first.
    await loadAllLazyRenderers();
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

let container: HTMLDivElement;
let root: Root;
beforeEach(() => {
    container = document.createElement("div");
    container.className = "doenet-document";
    document.body.appendChild(container);
    root = createRoot(container);
});
afterEach(() => {
    act(() => root.unmount());
    container.remove();
    vi.useRealTimers();
});

type Flat = {
    children: { id: number }[];
    elements: ({
        name: string;
        data: { id: number; htmlId?: string };
    } | null)[];
};

/** Draw `source` through the cells core, its actions sent to the bridge. */
async function open(source: string) {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const flat = bridge.flatDast() as unknown as Flat;
    store.dispatch(_dastReducerActions._setFlatDastRoot(flat as any));
    const send = (action: any) => {
        const response = bridge.dispatch(action);
        store.dispatch(
            _dastReducerActions.processElementUpdates(response.payload as any),
        );
    };
    const testStore = {
        ...store,
        // A page in a browser.
        getState: () => {
            const state = store.getState();
            return {
                ...state,
                global: { ...state.global, renderingOnServer: false },
            };
        },
        dispatch: (a: any) => {
            if (a?.type === "test/dispatchAction") {
                send(a.payload);
                return Promise.resolve();
            }
            return store.dispatch(a);
        },
    };
    act(() =>
        root.render(
            <Provider store={testStore as any}>
                <WithVirtualKeyboard
                    addVirtualKeyboard={true}
                    externalVirtualKeyboardProvided={true}
                >
                    <Element
                        id={flat.children[0].id}
                        ancestors=""
                        annotation="original"
                    />
                </WithVirtualKeyboard>
            </Provider>,
        ),
    );
    const idOf = (name: string, nth = 0) =>
        flat.elements.filter((e) => e?.name === name)[nth]!.data.id;
    return {
        /** Submit the first answer, as a press of Enter in an input sends it. */
        enter: () =>
            act(() =>
                send({
                    component: "answer",
                    componentIdx: idOf("answer"),
                    actionName: "submitAnswer",
                    args: { ifChanged: true },
                }),
            ),
        /** Type `text` into the `nth` math input, as a commit sends it. */
        type: (text: string, nth = 0) =>
            act(() =>
                send({
                    component: "mathInput",
                    componentIdx: idOf("mathInput", nth),
                    actionName: "updateValue",
                    args: { text },
                }),
            ),
        choose: (index: number) =>
            act(() =>
                send({
                    component: "choiceInput",
                    componentIdx: idOf("choiceInput"),
                    actionName: "updateSelectedIndices",
                    args: { selectedIndices: [index] },
                }),
            ),
    };
}

function button(id: string) {
    const found = container.querySelector<HTMLButtonElement>(`#${id}`);
    expect(found, `#${id}`).not.toBeNull();
    return found!;
}

/** What a sighted reader sees on the button: its text, not the tooltips
 * (`<title>`) of its icons. */
const shown = (b: HTMLButtonElement) => {
    const seen = b
        .querySelector('[aria-hidden="true"]')!
        .cloneNode(true) as Element;
    seen.querySelectorAll("title").forEach((t) => t.remove());
    return seen.textContent!.replace(/\s+/g, " ").trim();
};
/** What a screen reader is told as the button changes. */
const announced = (b: HTMLButtonElement) =>
    b.querySelector('[aria-live="polite"]')!.textContent;

async function click(b: HTMLButtonElement) {
    await act(async () => {
        b.click();
    });
}

describe("an answer's check-work button", () => {
    test("sits compact beside its one input, as the input's, and reports its verdict", async () => {
        const doc = await open(
            `<answer name="ans"><mathInput name="mi"/><award><math>x</math></award></answer>`,
        );
        expect(container.querySelector("#ans_button")).toBeNull();
        const b = button("mi_button");
        expect(b.className).toBe("check-work check-work-unvalidated");
        // The icon alone; its label only for a screen reader.
        expect(shown(b)).toBe("");
        expect(b.querySelector(".visually-hidden")!.textContent).toBe(
            "Check Work",
        );

        doc.type("y");
        await click(b);
        expect(b.className).toBe("check-work check-work-incorrect");
        expect(announced(b)).toBe("Incorrect");

        doc.type("x");
        // A changed response is not the one checked.
        expect(b.className).toBe("check-work check-work-unvalidated");
        await click(b);
        expect(b.className).toBe("check-work check-work-correct");
        expect(announced(b)).toBe("Correct");
        expect(shown(b)).toBe("");
    });

    test("is labelled, as the answer's, with several inputs, and gives partial credit as a percent", async () => {
        const doc = await open(
            `<answer name="ans"><mathInput name="a"/><mathInput name="b"/>
<award><when>$a = x and $b = y</when></award>
<award credit="0.5"><when>$a = x</when></award></answer>`,
        );
        expect(container.querySelector("#a_button")).toBeNull();
        const b = button("ans_button");
        expect(shown(b)).toBe("Check Work");
        doc.type("x", 0);
        await click(b);
        expect(b.className).toBe("check-work check-work-partialcorrect");
        expect(shown(b)).toBe("50% Correct");
        expect(announced(b)).toBe("50% Correct");
        doc.type("y", 1);
        await click(b);
        expect(shown(b)).toBe("Correct");
    });

    test("is submitted by Enter in its input, as DoenetViewer's", async () => {
        await open(
            `<answer name="ans" type="text"><textInput name="ti"/><award><text>hi</text></award></answer>`,
        );
        const b = button("ti_button");
        const field = container.querySelector<HTMLInputElement>("#ti_input")!;
        // What a reader types: the field's value, then its input event.
        await act(async () => {
            Object.getOwnPropertyDescriptor(
                HTMLInputElement.prototype,
                "value",
            )!.set!.call(field, "hi");
            field.dispatchEvent(new Event("input", { bubbles: true }));
        });
        expect(b.className).toBe("check-work check-work-unvalidated");
        await act(async () => {
            field.dispatchEvent(
                new KeyboardEvent("keydown", { key: "Enter", bubbles: true }),
            );
        });
        expect(b.className).toBe("check-work check-work-correct");
        expect(announced(b)).toBe("Correct");
    });

    test("is not submitted by Enter where another box may be empty, as DoenetViewer's", async () => {
        // The virtual keyboard's Enter, which a math field takes as the
        // keyboard's; a text field takes the key itself.
        const enter = (field: HTMLElement) =>
            act(async () => {
                field.focus();
                if (field.tagName === "TEXTAREA") {
                    window.dispatchEvent(
                        new MessageEvent("message", {
                            data: {
                                subject: "keyboard",
                                keyCommands: [
                                    { type: "keystroke", command: "Enter" },
                                ],
                            },
                            source: window.parent,
                        }),
                    );
                } else {
                    field.dispatchEvent(
                        new KeyboardEvent("keydown", {
                            key: "Enter",
                            bubbles: true,
                        }),
                    );
                }
            });
        for (const [inputs, when, id] of [
            [
                `<textInput name="t1"/><textInput name="t2"/>`,
                `$t1 = hi and $t2 = you`,
                "ans_button",
            ],
            [`<fractionInput name="fi"/>`, `$fi = 1/2`, "fi_button"],
            [`<matrixInput name="ma"/>`, `$ma = $ma`, "ma_button"],
        ]) {
            await open(
                `<answer name="ans">${inputs}<award><when>${when}</when></award></answer>`,
            );
            const fields = container.querySelectorAll<HTMLElement>(
                "input.text-input, textarea",
            );
            expect(fields.length).toBeGreaterThan(0);
            await enter(fields[0]);
            expect(button(id).className).toBe(
                "check-work check-work-unvalidated",
            );
        }
        // While in an answer's one math input, it submits.
        await open(
            `<answer name="ans"><mathInput name="mi"/><award>x</award></answer>`,
        );
        await enter(container.querySelector("textarea")!);
        expect(button("mi_button").className).toBe(
            "check-work check-work-incorrect",
        );
    });

    test.each([
        ["a p", (i: string) => `<p>In ${i}</p>`],
        ["a div", (i: string) => `<div>In ${i}</div>`],
        ["a span", (i: string) => `<span>In ${i}</span>`],
        ["a p in a div", (i: string) => `<div><p>In ${i}</p></div>`],
    ])("is submitted by Enter in its only input, in %s", async (_, inside) => {
        const enter = () =>
            act(async () => {
                container.querySelector("#t1_input")!.dispatchEvent(
                    new KeyboardEvent("keydown", {
                        key: "Enter",
                        bubbles: true,
                    }),
                );
            });
        await open(
            `<answer name="ans">${inside(`<textInput name="t1"/>`)}<award><when>$t1 = a</when></award></answer>`,
        );
        await enter();
        expect(button("ans_button").className).toBe(
            "check-work check-work-incorrect",
        );
        // With two there, the other may still be empty.
        await open(
            `<answer name="ans">${inside(`<textInput name="t1"/><textInput name="t2"/>`)}<award><when>$t1 = a and $t2 = b</when></award></answer>`,
        );
        await enter();
        expect(button("ans_button").className).toBe(
            "check-work check-work-unvalidated",
        );
    });

    test("is submitted by Enter in the one input a case shows", async () => {
        await open(
            `<answer name="ans"><conditionalContent condition="true"><textInput name="t1"/></conditionalContent><award><when>false</when></award></answer>`,
        );
        const input = container.querySelector("input.text-input")!;
        await act(async () => {
            input.dispatchEvent(
                new KeyboardEvent("keydown", { key: "Enter", bubbles: true }),
            );
        });
        // Its button is the input's own.
        expect(container.querySelector("#ans_button")).toBeNull();
        expect(
            container.querySelector("button.check-work-incorrect"),
        ).not.toBeNull();
    });

    test("counts down the attempts left, and is disabled once none are", async () => {
        const doc = await open(
            `<answer name="ans" maxNumAttempts="2"><mathInput name="mi"/><award><math>x</math></award></answer>`,
        );
        const b = button("mi_button");
        const attempts = () =>
            container.querySelector('[data-test="attempts-remaining"]')
                ?.textContent;
        expect(attempts()).toBe("(2 attempts remaining)");
        doc.type("y");
        await click(b);
        expect(attempts()).toBe("(1 attempt remaining)");
        expect(b.disabled).toBe(false);
        doc.type("z");
        await click(b);
        expect(attempts()).toBe("(no attempts remaining)");
        expect(b.disabled).toBe(true);
        // Its last verdict stays, though the response changes.
        doc.type("x");
        expect(b.className).toBe("check-work check-work-incorrect");
    });

    test("is labelled beneath a choice input that takes a block, and small beside an inline one", async () => {
        const doc = await open(
            `<answer name="ans"><choiceInput name="ci"><choice credit="1">yes</choice><choice>no</choice></choiceInput></answer>
<answer name="ans2"><choiceInput inline name="ci2"><choice credit="1">yes</choice><choice>no</choice></choiceInput></answer>`,
        );
        const b = button("ci_button");
        expect(shown(b)).toBe("Check Work");
        expect(shown(button("ci2_button"))).toBe("");
        doc.choose(1);
        await click(b);
        expect(shown(b)).toBe("Correct");
    });

    test("takes its label and size from the answer's attributes", async () => {
        await open(
            `<answer name="ans" submitLabel="Go" forceFullCheckWorkButton><mathInput name="mi"/><award><math>x</math></award></answer>
<answer name="ans2" forceSmallCheckWorkButton><mathInput name="m1"/><mathInput name="m2"/><award><when>$m1 = $m2</when></award></answer>`,
        );
        expect(shown(button("mi_button"))).toBe("Go");
        expect(shown(button("ans2_button"))).toBe("");
    });

    test("is none of the answer's under a section-wide check work", async () => {
        await open(
            `<section name="sec" sectionWideCheckWork><answer name="ans"><mathInput name="mi"/><award><math>x</math></award></answer></section>`,
        );
        expect(container.querySelector("#mi_button")).toBeNull();
        expect(container.querySelector("#ans_button")).toBeNull();
        expect(shown(button("sec_button"))).toBe("Check Work");
    });

    test("a second Enter in its input, with nothing changed, uses no attempt (answer.resubmit)", async () => {
        const doc = await open(
            `<answer name="ans" maxNumAttempts="3"><mathInput name="mi"/><award><math>x</math></award></answer>`,
        );
        const left = () =>
            container.querySelector("[data-test=attempts-remaining]")!
                .textContent;
        doc.type("y");
        doc.enter();
        doc.enter();
        expect(left()).toContain("2 attempts remaining");
        // One changed is submitted, though it is what was submitted.
        doc.type("z");
        doc.type("y");
        doc.enter();
        doc.enter();
        expect(left()).toContain("1 attempt remaining");
    });

    test.each([
        "section",
        "problem",
        "aside",
        "proof",
        "document",
        "div",
        "p",
        "ol",
        "li",
    ])(
        "a %s's says the response was saved, not how it did, when correctness is hidden (#5846)",
        async (tag) => {
            const answer = `<answer name="ans"><mathInput name="mi"/><award><math>x</math></award></answer>`;
            const open_ = `<${tag} name="c" sectionWideCheckWork documentWideCheckWork startOpen showCorrectness="false">`;
            const inner = tag === "ol" ? `<li>${answer}</li>` : answer;
            const source = `${open_}${inner}</${tag}>`.replace(
                tag === "document"
                    ? " sectionWideCheckWork"
                    : " documentWideCheckWork",
                "",
            );
            const doc = await open(
                tag === "li" ? `<ol>${source}</ol>` : source,
            );
            const b = button("c_button");
            expect(shown(b)).toBe("Submit Response");
            for (const entry of ["y", "x"]) {
                doc.type(entry);
                await click(b);
                expect(b.className).toBe(
                    "check-work check-work-response-saved",
                );
                expect(shown(b)).toBe("Response Saved");
                expect(announced(b)).toBe("Response Saved");
                // Nothing drawn, titled or said around it tells which.
                expect(
                    container.innerHTML.match(/(?<!auto)correct(?!ness)/gi),
                ).toBeNull();
            }
        },
    );

    test("a matching's name says how it did only where it shows it (#5846)", async () => {
        for (const [written, expected] of [
            ["", "Match the items (Incorrect)"],
            [' showCorrectness="false"', "Match the items"],
        ]) {
            await open(
                `<matching name="m"${written}><match><premise>one</premise><response>uno</response></match><match><premise>two</premise><response>dos</response></match></matching>`,
            );
            await click(button("m_button"));
            expect(
                container
                    .querySelector("[data-test=matching-root]")!
                    .getAttribute("aria-label"),
            ).toBe(expected);
        }
    });

    test("a section's, showing its verdict, uses no attempt when pressed again (#3973)", async () => {
        const doc = await open(
            `<section name="sec" sectionWideCheckWork maxNumAttempts="2"><answer name="ans"><mathInput name="mi"/><award><math>x</math></award></answer></section>`,
        );
        const b = button("sec_button");
        const left = () =>
            container.querySelector("[data-test=attempts-remaining]")!
                .textContent;
        doc.type("y");
        await click(b);
        expect(shown(b)).toBe("Incorrect");
        expect(left()).toContain("1 attempt remaining");
        await click(b);
        expect(left()).toContain("1 attempt remaining");
        expect(b.disabled).toBe(false);
        // Changed, even back to what was submitted, it is submitted.
        doc.type("z");
        doc.type("y");
        await click(b);
        expect(left()).toContain("no attempts remaining");
        expect(b.disabled).toBe(true);
    });
});

describe("an answer's description", () => {
    const infoButtons = (within: Element) =>
        within.querySelectorAll("button.description-popover-button").length;

    test("is drawn at the answer, not in an input the author wrote in it", async () => {
        await open(
            `<answer name="ans"><mathInput name="m"/><description>D</description><award><when>$m=1</when></award></answer>`,
        );
        expect(infoButtons(container.querySelector("#m")!)).toBe(0);
        expect(infoButtons(container.querySelector("#ans")!)).toBe(1);
    });

    test("is drawn in the input the answer makes, once", async () => {
        await open(
            `<answer name="ans"><description>D</description><award>x</award></answer>`,
        );
        // The made input is the answer's first child (`ans:1`).
        const input = container.querySelector('[id="ans:1"]')!;
        expect(infoButtons(input)).toBe(1);
        expect(infoButtons(container.querySelector("#ans")!)).toBe(1);
    });
});

/** An answer of one input, drawn without a core. */
function answerNode(props: Record<string, unknown>) {
    return {
        type: "element",
        name: "answer",
        attributes: {},
        children: [],
        data: {
            id: 1,
            props: {
                creditAchieved: 0,
                numSubmissions: 0,
                justSubmitted: false,
                numAttemptsLeft: null,
                disabled: false,
                delegateCheckWork: false,
                submitLabel: "Check Work",
                submitLabelNoCorrectness: "Submit Response",
                ...props,
            },
        },
    } as any;
}

/** A store of a page in a browser, whose every dispatch waits to be
 * answered. */
function waitingStore() {
    const waiting: (() => void)[] = [];
    return {
        store: {
            getState: () => ({
                global: { renderingOnServer: false },
                dast: { flatDastRoot: { elements: [] } },
            }),
            subscribe: () => () => {},
            dispatch: () =>
                new Promise<void>((resolve) => waiting.push(resolve)),
        } as any,
        sent: () => waiting.length,
        answer: () => act(async () => waiting.shift()!()),
    };
}

describe("the check-work button without a core", () => {
    test("is not drawn when the document submits each entry itself", () => {
        const { store: s } = waitingStore();
        const draw = (props: Record<string, unknown>) =>
            act(() =>
                root.render(
                    <Provider store={s}>
                        <Answer
                            node={answerNode(props)}
                            htmlId="ans"
                            ancestors=""
                        />
                    </Provider>,
                ),
            );
        draw({ showCheckWork: false });
        expect(container.querySelector("#ans")).not.toBeNull();
        expect(container.querySelector("#ans_button")).toBeNull();
        // A core that doesn't say shows it.
        draw({});
        expect(shown(button("ans_button"))).toBe("Check Work");
    });

    test("says the response was saved, not how it did, when correctness is hidden", () => {
        const { store: s } = waitingStore();
        const draw = (props: Record<string, unknown>) =>
            act(() =>
                root.render(
                    <Provider store={s}>
                        <Answer
                            node={answerNode({
                                showCorrectness: false,
                                creditAchieved: undefined,
                                ...props,
                            })}
                            htmlId="ans"
                            ancestors=""
                        />
                    </Provider>,
                ),
            );
        draw({});
        expect(shown(button("ans_button"))).toBe("Submit Response");
        draw({ numSubmissions: 1, justSubmitted: true });
        const b = button("ans_button");
        expect(b.className).toBe("check-work check-work-response-saved");
        expect(announced(b)).toBe("Response Saved");
    });

    test("shows a slow submission pending, and sends it once", async () => {
        vi.useFakeTimers();
        const core = waitingStore();
        act(() =>
            root.render(
                <Provider store={core.store}>
                    <Answer node={answerNode({})} htmlId="ans" ancestors="" />
                </Provider>,
            ),
        );
        const b = button("ans_button");
        await click(b);
        await click(b);
        expect(core.sent()).toBe(1);
        // Not before the delay, so a quick answer does not flicker.
        act(() => vi.advanceTimersByTime(PENDING_DELAY_MS - 1));
        expect(b.className).toBe("check-work check-work-unvalidated");
        act(() => vi.advanceTimersByTime(1));
        expect(b.className).toBe("check-work check-work-pending");
        expect(shown(b)).toBe("Checking...");
        expect(announced(b)).toBe("Checking answer");
        await core.answer();
        expect(b.className).toBe("check-work check-work-unvalidated");
    });

    test("sends an entry made while the one before is still being checked, or its verdict still shows", async () => {
        const { store: s, sent, answer } = waitingStore();
        const Enter = () => {
            const submit = React.useContext(AnswerSubmitContext);
            return <button id="enter" onClick={() => submit?.()} />;
        };
        const draw = (props: Record<string, unknown>) =>
            act(() =>
                root.render(
                    <Provider store={s}>
                        <SubmitButton props={props} />
                    </Provider>,
                ),
            );
        const SubmitButton = ({ props }: { props: any }) => {
            const { submitEntry, submitWithPending } = useSubmitWithPending(
                React.useCallback(() => s.dispatch({}), []),
            );
            return (
                <AnswerSubmitContext.Provider value={submitEntry}>
                    <Enter />
                    <CheckWorkButton
                        id="b"
                        label="Check Work"
                        showText={true}
                        pending={false}
                        {...props}
                        onSubmit={submitWithPending}
                    />
                </AnswerSubmitContext.Provider>
            );
        };
        draw({ state: "incorrect", coreChecksChanged: true });
        await click(button("enter"));
        await click(button("enter"));
        expect(sent()).toBe(2);
        await answer();
        await answer();
        await click(button("b"));
        expect(sent()).toBe(1);
        await answer();
        // A container's goes by its verdict.
        draw({ state: "incorrect" });
        await click(button("b"));
        expect(sent()).toBe(0);
    });
});

describe("an input in an answer that locks as Enter submits it (#2577)", () => {
    test.each([
        ["mathInput", "textarea", `<answer maxNumAttempts="1">4</answer>`],
        [
            "textInput",
            "input",
            `<answer type="text" maxNumAttempts="1">4</answer>`,
        ],
    ])("a %s keeps the focus, and takes no edit", async (_, tag, source) => {
        const { enter } = await open(source);
        const field = container.querySelector<
            HTMLInputElement | HTMLTextAreaElement
        >(tag)!;
        act(() => field.focus());
        enter();
        expect(document.activeElement).toBe(field);
        expect(field.disabled).toBe(false);
        expect(field.readOnly).toBe(true);
        expect(field.getAttribute("aria-disabled")).toBe("true");
        act(() => field.blur());
        expect(field.disabled).toBe(true);
        expect(field.hasAttribute("aria-disabled")).toBe(false);
    });
});
