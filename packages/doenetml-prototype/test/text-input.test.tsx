// @vitest-environment jsdom
/**
 * A `<textInput>` sends every keystroke to the core, and the core answers
 * each with the text it holds. The answers come later than the keystrokes,
 * so the field must not go back to an answer that is older than what was
 * typed (which lost keystrokes on every core), and must still show a change
 * the core makes on its own.
 */
import "../src/index";
import React from "react";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { TextInput } from "../src/renderers/doenet/text-input";
import { takeFromCore } from "../src/renderers/doenet/_typed-text";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

describe("takeFromCore", () => {
    it("waits for the last text sent", () => {
        expect(takeFromCore(["w", "wo"], "w")).toEqual({
            stillPending: ["wo"],
            show: false,
        });
        expect(takeFromCore(["wo"], "wo")).toEqual({
            stillPending: [],
            show: true,
        });
    });

    it("takes an answer that skipped texts sent before it", () => {
        expect(takeFromCore(["w", "wo", "wor"], "wor")).toEqual({
            stillPending: [],
            show: true,
        });
    });

    it("shows a text it never sent at once", () => {
        expect(takeFromCore(["w", "wo"], "reset")).toEqual({
            stillPending: [],
            show: true,
        });
    });
});

/** A store that only counts the actions dispatched to it. */
function countingStore() {
    let count = 0;
    const store = {
        getState: () => ({ global: { renderingOnServer: false } }),
        subscribe: () => () => {},
        dispatch: () => {
            count++;
            return Promise.resolve();
        },
    };
    return { store: store as any, sent: () => count };
}

function node(immediateValue: string) {
    return {
        type: "element",
        name: "textInput",
        attributes: {},
        children: [],
        data: {
            id: 3,
            props: {
                immediateValue,
                expanded: false,
                validationState: "unvalidated",
                label: "",
                labelHasLatex: false,
                labelPosition: "start",
            },
        },
    } as any;
}

let container: HTMLDivElement;
beforeEach(() => {
    container = document.createElement("div");
    document.body.appendChild(container);
});
afterEach(() => {
    container.remove();
});

/** Type `text` into the field as the browser would: set it and fire input. */
function typeInto(input: HTMLInputElement, text: string) {
    const setValue = Object.getOwnPropertyDescriptor(
        HTMLInputElement.prototype,
        "value",
    )!.set!;
    setValue.call(input, text);
    input.dispatchEvent(new Event("input", { bubbles: true }));
}

describe("the textInput renderer", () => {
    it("keeps what was typed while the core's answers catch up", async () => {
        const { store, sent } = countingStore();
        const root = createRoot(container);
        const render = (value: string) =>
            act(() =>
                root.render(
                    <Provider store={store}>
                        <TextInput node={node(value)} ancestors="" />
                    </Provider>,
                ),
            );

        await render("");
        const input = container.querySelector("input")!;
        await act(() => typeInto(input, "w"));
        await act(() => typeInto(input, "wo"));
        expect(sent()).toBe(2);
        expect(input.value).toBe("wo");

        // The answer to the first keystroke arrives after the second.
        await render("w");
        expect(input.value).toBe("wo");

        await render("wo");
        expect(input.value).toBe("wo");

        // A change the core makes on its own is shown.
        await render("reset");
        expect(input.value).toBe("reset");

        await act(() => root.unmount());
    });
});
