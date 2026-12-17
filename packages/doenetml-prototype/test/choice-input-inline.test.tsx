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
import { Provider } from "react-redux";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { Element } from "../src/renderers";
import { ChoiceInput } from "../src/renderers/doenet/choice-input";
import { coreActions } from "../src/state/redux-slices/core";
import { browserStore, openWithCells } from "./utils/cells-viewer";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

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

/** Draw `source` through the core API, as the prototype draws it. */
async function open(source: string) {
    const doc = await openWithCells(source);
    act(() =>
        root.render(
            <Provider store={browserStore}>
                <Element
                    id={doc.flat().children[0].id}
                    ancestors=""
                    annotation="original"
                />
            </Provider>,
        ),
    );
    return {
        /** Submit the answer, as its button does. */
        submit: () =>
            act(async () => {
                await browserStore.dispatch(
                    coreActions.submit(doc.idOf("answer")),
                );
            }),
    };
}

const select = (id: string) =>
    container.querySelector<HTMLElement>(`#${id} .choice-input-select`)!;
const input = (id: string) =>
    container.querySelector<HTMLInputElement>(`#${id}_input`)!;
/** What the dropdown shows: its value, or its placeholder. */
const shown = (id: string) =>
    select(id)
        .querySelector(".choice-input-select__value-container")!
        .textContent!.trim();

/** Open the dropdown and choose the option showing `text`. */
async function choose(id: string, text: string) {
    await act(async () => {
        input(id).focus();
        input(id).dispatchEvent(
            new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true }),
        );
    });
    const option = [
        ...select(id).querySelectorAll<HTMLElement>(
            ".choice-input-select__option",
        ),
    ].find((o) => o.textContent!.trim() === text);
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
            container.querySelector("#ci .choice-input-ghost")!.textContent,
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
        const options = [
            ...select("ci").querySelectorAll(".choice-input-select__option"),
        ].map((o) => o.textContent!.trim());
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
                ".choice-input-select__multi-value__label",
            ),
        ].map((v) => v.textContent);
        expect(values).toEqual(["c", "a"]);
    });

    test("tells its answer's credit once submitted, by its border and its name", async () => {
        const doc = await open(
            `<answer><choiceInput inline name="ci" shortDescription="color"><choice credit="1">blue</choice><choice>green</choice></choiceInput></answer>`,
        );
        await choose("ci", "green");
        await doc.submit();
        expect(select("ci").classList).toContain("input-credit-incorrect");
        expect(input("ci").getAttribute("aria-label")).toBe(
            "color (Incorrect)",
        );
        await choose("ci", "blue");
        // A changed response is not the one checked.
        expect(select("ci").classList).not.toContain("input-credit-incorrect");
        await doc.submit();
        expect(select("ci").classList).toContain("input-credit-correct");
        expect(input("ci").getAttribute("aria-label")).toBe("color (Correct)");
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
        expect(select("ci").classList).toContain(
            "choice-input-select-disabled",
        );
        expect(input("ci").disabled).toBe(true);
    });
});
