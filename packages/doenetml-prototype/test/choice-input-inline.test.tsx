// @vitest-environment jsdom
/**
 * An inline choice input (#3343), as `DoenetViewer`'s: a dropdown in a
 * sentence, its placeholder shown while no choice is chosen, its choices
 * drawn in it, its border and name telling a just-submitted answer's
 * credit, all of it disabled when the input is.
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
import { ChoiceInput } from "../src/renderers/doenet/choice-input";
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
});

type Flat = {
    children: { id: number }[];
    elements: ({ name: string; data: { id: number } } | null)[];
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
                <Element
                    id={flat.children[0].id}
                    ancestors=""
                    annotation="original"
                />
            </Provider>,
        ),
    );
    const idOf = (name: string) =>
        flat.elements.find((e) => e?.name === name)!.data.id;
    return {
        submit: () =>
            act(() =>
                send({
                    component: "answer",
                    componentIdx: idOf("answer"),
                    actionName: "submitAnswer",
                    args: {},
                }),
            ),
    };
}

const select = (id: string) =>
    container.querySelector<HTMLElement>(`#${id}.custom-select`)!;
const input = (id: string) =>
    container.querySelector<HTMLInputElement>(`#${id}_input`)!;
/** What the dropdown shows: its value, or its placeholder. (react-select
 * names its parts by classes only where its styles label them.) */
const shown = (id: string) =>
    select(id)
        .querySelector('[class*="-control"] > div:first-child')!
        .textContent!.trim();

/** The open menu's options: it is portaled to `document.body`, out of a
 * viewer that may clip it, as `DoenetViewer`'s is. */
const menuOptions = () =>
    document.body.querySelectorAll<HTMLElement>(
        '[id^="react-select-"][id$="-listbox"] [class*="-option"]',
    );

/** Open the dropdown and choose the option showing `text`. */
async function choose(id: string, text: string) {
    await act(async () => {
        input(id).focus();
        input(id).dispatchEvent(
            new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true }),
        );
    });
    const option = [...menuOptions()].find(
        (o) => o.textContent!.trim() === text,
    );
    expect(option, `option ${text}`).toBeDefined();
    await act(async () => {
        option!.click();
    });
}

describe("an inline choice input", () => {
    test("is a dropdown showing its placeholder until a choice is chosen", async () => {
        await open(
            `<p>The sky is <choiceInput inline name="ci" placeHolder="pick one"><choice>blue</choice><choice>green</choice></choiceInput>.</p>`,
        );
        expect(container.querySelector('#ci input[type="radio"]')).toBeNull();
        expect(input("ci")).not.toBeNull();
        expect(shown("ci")).toBe("pick one");
        // Every choice is drawn unseen, so the dropdown is as wide as the
        // widest.
        expect(
            container.querySelector(
                "#ci-container [style*='visibility: hidden']",
            )!.textContent,
        ).toBe("bluegreen");

        await choose("ci", "green");
        expect(shown("ci")).toBe("green");
        await choose("ci", "blue");
        expect(shown("ci")).toBe("blue");
    });

    test("names its options by their choices' text, which typing finds", async () => {
        await open(
            `<choiceInput inline name="ci"><choice>dark <em>blue</em></choice><choice>green</choice></choiceInput>`,
        );
        await act(async () => {
            const field = input("ci");
            field.focus();
            Object.getOwnPropertyDescriptor(
                HTMLInputElement.prototype,
                "value",
            )!.set!.call(field, "dark b");
            field.dispatchEvent(new Event("input", { bubbles: true }));
        });
        const options = [...menuOptions()].map((o) => o.textContent!.trim());
        expect(options).toEqual(["dark blue"]);
    });

    test("chooses several when it selects multiple", async () => {
        await open(
            `<choiceInput inline selectMultiple name="ci"><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>`,
        );
        await choose("ci", "c");
        await choose("ci", "a");
        const values = [
            ...select("ci").querySelectorAll(
                '[class*="-multiValue"] > div:first-child',
            ),
        ].map((v) => v.textContent);
        expect(values).toEqual(["c", "a"]);
        // Each remove button is named by its choice's text (#3972).
        const removes = [
            ...select("ci").querySelectorAll(
                '[class*="-multiValue"] > [role="button"]',
            ),
        ].map((b) => b.getAttribute("aria-label"));
        expect(removes).toEqual(["Remove c", "Remove a"]);
    });

    test("leaves out only its hidden choice (#3693)", async () => {
        await open(
            `<choiceInput inline name="ci"><choice>cat</choice><choice hide>monkey</choice><choice>dog</choice><choice>mouse</choice></choiceInput>`,
        );
        await choose("ci", "dog");
        expect(shown("ci")).toBe("dog");
        await choose("ci", "mouse");
        expect(shown("ci")).toBe("mouse");
        await act(async () => input("ci").focus());
        await act(async () => {
            input("ci").dispatchEvent(
                new KeyboardEvent("keydown", {
                    key: "ArrowDown",
                    bubbles: true,
                }),
            );
        });
        expect([...menuOptions()].map((o) => o.textContent!.trim())).toEqual([
            "cat",
            "dog",
            "mouse",
        ]);
    });

    test("tells its answer's credit once submitted, by its border and its name", async () => {
        const doc = await open(
            `<answer><choiceInput inline name="ci"><shortDescription>color</shortDescription><choice credit="1">blue</choice><choice>green</choice></choiceInput></answer>`,
        );
        await choose("ci", "green");
        doc.submit();
        expect(select("ci").classList).toContain("custom-select-incorrect");
        expect(input("ci").getAttribute("aria-label")).toBe(
            "color (Incorrect)",
        );
        await choose("ci", "blue");
        // A changed response is not the one checked.
        expect(select("ci").classList).not.toContain("custom-select-incorrect");
        doc.submit();
        expect(select("ci").classList).toContain("custom-select-correct");
        expect(input("ci").getAttribute("aria-label")).toBe("color (Correct)");
    });

    test("with its answer's colorCorrectness false, its border takes no credit class, as DoenetViewer's", async () => {
        const doc = await open(
            `<answer colorCorrectness="false"><choiceInput inline name="ci"><choice credit="1">blue</choice><choice>green</choice></choiceInput></answer>`,
        );
        expect(select("ci").className).not.toMatch(
            /custom-select-(unvalidated|correct|incorrect|partialcorrect)/,
        );
        await choose("ci", "blue");
        doc.submit();
        expect(select("ci").className).not.toMatch(
            /custom-select-(unvalidated|correct|incorrect|partialcorrect)/,
        );
    });
});

describe("a block choice input", () => {
    test("leaves out only its hidden choice, whose place still counts (#3693)", async () => {
        await open(
            `<p><choiceInput name="ci"><choice hide>cat</choice><choice>dog</choice><choice>mouse</choice></choiceInput></p>`,
        );
        const labels = [...container.querySelectorAll("#ci li > label")];
        expect(labels.map((l) => l.textContent!.trim())).toEqual([
            "dog",
            "mouse",
        ]);
        await act(async () => (labels[1] as HTMLElement).click());
        const radios = container.querySelectorAll<HTMLInputElement>(
            "#ci input[type=radio]",
        );
        expect([...radios].map((r) => r.checked)).toEqual([false, true]);
    });
});

describe("an inline choice input inside a block choice", () => {
    test("is picked without choosing the outer choice (#3972)", async () => {
        await open(
            `<choiceInput name="outer"><choice><choiceInput inline name="inner"><choice>red</choice><choice>blue</choice></choiceInput></choice><choice>dog</choice></choiceInput>`,
        );
        // A click on the inline dropdown itself, as a reader opens it.
        await act(async () => {
            select("inner")
                .querySelector<HTMLElement>('[class*="-control"]')!
                .click();
        });
        await choose("inner", "red");
        expect(shown("inner")).toBe("red");
        const radios = container.querySelectorAll<HTMLInputElement>(
            "#outer li > label > input[type=radio]",
        );
        expect(radios).toHaveLength(2);
        expect([...radios].map((r) => r.checked)).toEqual([false, false]);
        // A click on the choice's own text still chooses it.
        await act(async () => {
            (radios[1].parentElement as HTMLElement).click();
        });
        expect(radios[1].checked).toBe(true);
    });
});

describe("an inline choice input without a core", () => {
    test("is disabled whole when the input is", () => {
        const s = {
            getState: () => ({
                global: { renderingOnServer: false },
                dast: { elements: [] },
            }),
            subscribe: () => () => {},
            dispatch: () => Promise.resolve(),
        } as any;
        act(() =>
            root.render(
                <Provider store={s}>
                    <ChoiceInput
                        node={
                            {
                                type: "element",
                                name: "choiceInput",
                                attributes: {},
                                children: [],
                                data: {
                                    id: 1,
                                    props: {
                                        shortDescription: "",
                                        label: "",
                                        labelHasLatex: false,
                                        selectedIndices: [],
                                        selectMultiple: false,
                                        choiceOrder: [],
                                        choicesDisabled: [],
                                        choicesHidden: [],
                                        inline: true,
                                        placeHolder: "",
                                        disabled: true,
                                    },
                                },
                            } as any
                        }
                        htmlId="ci"
                        ancestors=""
                    />
                </Provider>,
            ),
        );
        expect(select("ci").classList).toContain("custom-select-disabled");
        expect(input("ci").disabled).toBe(true);
    });
});
