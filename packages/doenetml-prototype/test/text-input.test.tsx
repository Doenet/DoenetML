// @vitest-environment jsdom
/**
 * A `<textInput>` sends every keystroke to the core, and the core answers
 * each with the text it holds. The answers come later than the keystrokes,
 * so the field must not go back to an answer older than what was typed
 * (which lost keystrokes on every core). It matches each answer to its own
 * send, not to a text: once every send is answered it shows what the core
 * holds, even when that differs from what was typed, and a change the core
 * makes on its own shows at once.
 */
import "../src/index";
import React from "react";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { TextInput } from "../src/renderers/doenet/text-input";

// The thunk sending an action to the worker becomes a plain action, so the
// test store can tell which it is.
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

/** A store whose every dispatch is a send the test answers by hand, but for
 * the reader's focus, which these cases don't look at (#3677). */
function answeringStore() {
    const waiting: (() => void)[] = [];
    const store = {
        getState: () => ({ global: { renderingOnServer: false } }),
        subscribe: () => () => {},
        dispatch: (a: any) =>
            a.payload?.actionName === "focusChanged"
                ? Promise.resolve()
                : new Promise<void>((resolve) => waiting.push(resolve)),
    };
    return {
        store: store as any,
        sent: () => waiting.length,
        /** Answer the oldest send still waiting. */
        answer: () => act(async () => waiting.shift()!()),
    };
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

function setup() {
    const core = answeringStore();
    const root = createRoot(container);
    const render = (value: string) =>
        act(() =>
            root.render(
                <Provider store={core.store}>
                    <TextInput node={node(value)} ancestors="" />
                </Provider>,
            ),
        );
    return { ...core, root, render };
}

describe("the textInput renderer", () => {
    it("keeps what was typed while the core's answers catch up", async () => {
        const { root, render, sent, answer } = setup();
        await render("");
        const input = container.querySelector("input")!;
        await act(() => typeInto(input, "w"));
        await act(() => typeInto(input, "wo"));
        expect(sent()).toBe(2);
        expect(input.value).toBe("wo");

        // The answer to the first keystroke arrives after the second.
        await render("w");
        await answer();
        expect(input.value).toBe("wo");

        await render("wo");
        await answer();
        expect(input.value).toBe("wo");

        // A change the core makes on its own is shown at once.
        await render("reset");
        expect(input.value).toBe("reset");
        await act(() => root.unmount());
    });

    it("shows the core's answer when it differs from what was typed", async () => {
        const { root, render, answer } = setup();
        await render("");
        const input = container.querySelector("input")!;
        await act(() => typeInto(input, " hi "));
        // The core holds the text trimmed.
        await render("hi");
        expect(input.value).toBe(" hi ");
        await answer();
        expect(input.value).toBe("hi");
        await act(() => root.unmount());
    });

    it("leaves nothing waiting after keystrokes that changed nothing", async () => {
        const { root, render, sent, answer } = setup();
        await render("x");
        const input = container.querySelector("input")!;
        // A letter typed and deleted: the core's text ends as it began, so
        // no answer changes what the renderer is given.
        await act(() => typeInto(input, "xa"));
        await act(() => typeInto(input, "x"));
        expect(sent()).toBe(2);
        await answer();
        await answer();
        expect(input.value).toBe("x");
        // Nothing is left waiting: a change from elsewhere shows at once.
        await render("y");
        expect(input.value).toBe("y");
        await act(() => root.unmount());
    });

    // DoenetViewer's core ignores a commit that changes nothing, so a blur
    // that changes nothing triggers no `triggerWith` (CORE-REQUESTS row
    // 145): here no commit is sent for it.
    describe("a blur commits only what was typed since the last commit", () => {
        const blur = (input: HTMLInputElement) =>
            act(() => {
                input.dispatchEvent(
                    new FocusEvent("focusout", { bubbles: true }),
                );
            });
        const enter = (input: HTMLInputElement) =>
            act(() => {
                input.dispatchEvent(
                    new KeyboardEvent("keydown", {
                        key: "Enter",
                        bubbles: true,
                    }),
                );
            });

        it("sends nothing for a blur with nothing typed", async () => {
            const { root, render, sent } = setup();
            await render("x");
            const input = container.querySelector("input")!;
            await blur(input);
            expect(sent()).toBe(0);
            await act(() => root.unmount());
        });

        it("commits what was typed, once", async () => {
            const { root, render, sent } = setup();
            await render("x");
            const input = container.querySelector("input")!;
            await act(() => typeInto(input, "xy"));
            expect(sent()).toBe(1);
            await blur(input);
            expect(sent()).toBe(2);
            // Blurred again with nothing typed since: nothing more.
            await blur(input);
            expect(sent()).toBe(2);
            await act(() => root.unmount());
        });

        it("sends nothing for a blur after Enter has committed", async () => {
            const { root, render, sent } = setup();
            await render("x");
            const input = container.querySelector("input")!;
            await act(() => typeInto(input, "x+1"));
            await enter(input);
            expect(sent()).toBe(2);
            await blur(input);
            expect(sent()).toBe(2);
            await act(() => root.unmount());
        });

        it("sends nothing for a blur after a change typed and undone", async () => {
            const { root, render, sent } = setup();
            await render("x");
            const input = container.querySelector("input")!;
            await act(() => typeInto(input, "xa"));
            await act(() => typeInto(input, "x"));
            expect(sent()).toBe(2);
            await blur(input);
            expect(sent()).toBe(2);
            await act(() => root.unmount());
        });

        it("does not commit again a change the core made on its own", async () => {
            const { root, render, sent } = setup();
            await render("x");
            const input = container.querySelector("input")!;
            await render("from the core");
            expect(input.value).toBe("from the core");
            await blur(input);
            expect(sent()).toBe(0);
            await act(() => root.unmount());
        });
    });
});
