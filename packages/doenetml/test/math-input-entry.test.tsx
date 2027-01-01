// @vitest-environment jsdom
/**
 * A math input's entry, typed in its field and entered with Enter, read
 * by the cells core as `DoenetViewer`'s core reads it (CORE-REQUESTS row
 * 65): the field sends the LaTeX typed, not text, so a word of letters and
 * digits stays one symbol (`x2x`), as docs/tags/mathInput.md says.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element, loadAllLazyRenderers } from "../src/renderers";
import { WithVirtualKeyboard } from "../src/viewer/virtual-keyboard";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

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
    document.body.appendChild(container);
    root = createRoot(container);
});
afterEach(() => {
    act(() => root.unmount());
    container.remove();
});

async function open(
    source: string,
    savedState?: unknown,
    Mode: React.ElementType = React.Fragment,
) {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    // A reload: the document restores a state another load saved.
    if (savedState !== undefined) {
        const restored = bridge.doc.restore(savedState);
        if (!restored.ok) throw Error("the saved state did not restore");
    }
    const flat = bridge.flatDast() as any;
    store.dispatch(_dastReducerActions._setFlatDastRoot(flat));
    const testStore = {
        ...store,
        getState: () => {
            const state = store.getState();
            return {
                ...state,
                global: { ...state.global, renderingOnServer: false },
            };
        },
        dispatch: (a: any) => {
            if (a?.type === "test/dispatchAction") {
                sent.push(a.payload?.actionName);
                const response = bridge.dispatch(a.payload);
                store.dispatch(
                    _dastReducerActions.processElementUpdates(
                        response.payload as any,
                    ),
                );
                return Promise.resolve();
            }
            return store.dispatch(a);
        },
    };
    act(() =>
        root.render(
            <Mode>
                <Provider store={testStore as any}>
                    <WithVirtualKeyboard
                        addVirtualKeyboard={true}
                        externalVirtualKeyboardProvided={true}
                    >
                        <Element id={flat.children[0].id} ancestors="" />
                    </WithVirtualKeyboard>
                </Provider>
            </Mode>,
        ),
    );
    return bridge;
}

/** Sends the virtual keyboard's `keyCommands` to the focused field. */
function keys(keyCommands: { type: string; command: string }[], field = 0) {
    container.querySelectorAll("textarea")[field]!.focus();
    window.dispatchEvent(
        new MessageEvent("message", {
            data: { subject: "keyboard", keyCommands },
            source: window.parent,
        }),
    );
}

/** Writes `latex` into the focused field, then presses Enter. */
const writeAndEnter = (latex: string) =>
    keys([
        { type: "write", command: latex },
        { type: "keystroke", command: "Enter" },
    ]);

/** The actions the field has sent the core, by name. */
const sent: string[] = [];
beforeEach(() => {
    sent.length = 0;
});
const settle = () =>
    act(() => new Promise((resolve) => setTimeout(resolve, 20)));

test("an entry x2x^2/3 keeps x2x one symbol, as DoenetViewer's core reads it", async () => {
    await open(
        `<mathInput name="mi"/><p name="p"><math name="m" simplify="none">$mi</math></p><p name="t">$mi.text</p>`,
    );
    await act(async () => writeAndEnter("\\frac{x2x^{2}}{3}"));
    await settle();
    const text = container.querySelector("#t")!.textContent!.trim();
    // One symbol `x2x`, squared, over 3; not `x * 2 x^2/3`. A math input's
    // text writes its scripts with `^`, as the JS core's `toString()` does
    // (#3603, docs/tags/mathInput.md).
    expect(text.replace(/\s+/g, "")).toBe("x2x^2/3");
});

test("after an entry the core takes, the next keystrokes edit it (a backspace isn't lost)", async () => {
    await open(`<mathInput name="mi"/><p name="t">$mi.text</p>`);
    await act(async () => writeAndEnter("x"));
    await settle();
    expect(container.querySelector("#t")!.textContent!.trim()).toBe("x");
    await act(async () =>
        keys([
            { type: "keystroke", command: "Backspace" },
            { type: "write", command: "y" },
            { type: "keystroke", command: "Enter" },
        ]),
    );
    await settle();
    expect(container.querySelector("#t")!.textContent!.trim()).toBe("y");
});

test("under StrictMode, which mounts a field twice in development, it is one field that takes an entry", async () => {
    await open(
        `<mathInput name="mi" prefill="x"><label>L</label></mathInput><p name="t">$mi.text</p>`,
        undefined,
        React.StrictMode,
    );
    await settle();
    expect(container.querySelector("[role=alert]")).toBeNull();
    expect(container.querySelectorAll("textarea")).toHaveLength(1);
    expect(container.querySelectorAll(".mq-root-block")).toHaveLength(1);
    // Drawing it is no change by the reader.
    expect(sent.filter((name) => /Value/.test(name))).toEqual([]);
    // Labelled by elements that are there: the label and its speech text.
    const ids = container
        .querySelector("textarea")!
        .getAttribute("aria-labelledby")!
        .split(" ");
    expect(ids.length).toBeGreaterThan(1);
    for (const id of ids) {
        expect(document.getElementById(id), id).not.toBeNull();
    }
    await act(async () =>
        keys([
            { type: "keystroke", command: "Backspace" },
            { type: "write", command: "y" },
            { type: "keystroke", command: "Enter" },
        ]),
    );
    await settle();
    expect(container.querySelector("#t")!.textContent!.trim()).toBe("y");
});

test("a blur that changes nothing sends no entry, as DoenetViewer's core ignores one (row 145)", async () => {
    await open(
        `<mathInput name="mi" prefill="x+1"/><button name="b">b</button><p name="t">$mi.text</p>`,
    );
    const textarea = container.querySelector("textarea")!;
    // Focused and left without typing: nothing is entered.
    await act(async () => textarea.focus());
    await act(async () => textarea.blur());
    await settle();
    expect(sent).not.toContain("updateValue");
    // After an entry, focusing and leaving again sends nothing more.
    await act(async () => writeAndEnter("y"));
    await settle();
    const entries = sent.filter((name) => name === "updateValue").length;
    expect(entries).toBe(1);
    await act(async () => textarea.focus());
    await act(async () => textarea.blur());
    await settle();
    expect(sent.filter((name) => name === "updateValue").length).toBe(entries);
});

test("a reload shows the entry as typed, and a blur then sends nothing (row 92)", async () => {
    const source = `<mathInput name="mi"/>`;
    const bridge = await open(source);
    await act(async () => writeAndEnter("\\frac{02x^{2}}{3}"));
    await settle();
    const saved = bridge.doc.snapshot();
    act(() => root.unmount());
    root = createRoot(container);
    await open(source, saved);
    await settle();
    const field = () =>
        container
            .querySelector(".mq-root-block")!
            .textContent!.replace(/[\s\u200b]/g, "");
    expect(field()).toBe("02x23");
    sent.length = 0;
    const textarea = container.querySelector("textarea")!;
    await act(async () => {
        textarea.focus();
        textarea.blur();
    });
    await settle();
    expect(sent).toEqual(["focusChanged", "focusChanged"]);
    expect(field()).toBe("02x23");
});

test("a field follows what is typed into another sharing its state, and a bound one the value (row 92)", async () => {
    await open(
        `<p><mathInput name="mi"/><mathInput extend="$mi" name="mi2"/><mathInput name="b" bindValueTo="$mi"/></p>`,
    );
    const shown = (id: string) =>
        container
            .querySelector(`#${id} .mq-root-block`)!
            .textContent!.replace(/[\s\u200b]+/g, "");
    // Typed and entered in the second box.
    await act(async () =>
        keys(
            [
                { type: "write", command: "\\frac{02x^{2}}{3}" },
                { type: "keystroke", command: "Enter" },
            ],
            1,
        ),
    );
    await settle();
    // The first shows it as typed, as DoenetViewer's does; the one bound
    // to its value shows the value.
    expect(shown("mi")).toBe("02x23");
    expect(shown("b")).toBe("2x23");
    // And the first agrees with the core on it: a blur commits
    // nothing.
    sent.length = 0;
    const first = container.querySelectorAll("textarea")[0]!;
    await act(async () => first.focus());
    await act(async () => first.blur());
    await settle();
    // Only the focus: leaving the second, then entering and leaving the first.
    expect(sent).toEqual(["focusChanged", "focusChanged", "focusChanged"]);
});

test("Enter pressed again on a response already submitted uses no attempt, and an edit entered at once does (answer.resubmit)", async () => {
    await open(
        `<answer maxNumAttempts="4"><mathInput name="mi"/><award><math>x</math></award></answer>`,
    );
    const left = () =>
        container.querySelector('[data-test="attempts-remaining"]')!
            .textContent;
    const enter = { type: "keystroke", command: "Enter" };
    await act(async () => writeAndEnter("y"));
    await settle();
    expect(left()).toBe("(3 attempts remaining)");
    await act(async () => keys([enter, enter]));
    await settle();
    expect(left()).toBe("(3 attempts remaining)");
    // Typed and entered with no draw between: the page still shows the last
    // verdict, but what was typed is a new response.
    await act(async () => writeAndEnter("z"));
    await settle();
    expect(left()).toBe("(2 attempts remaining)");
});

test("a focused math input shows a ring, as DoenetViewer's, and loses it on blur", async () => {
    await open(`<p><mathInput name="mi"/></p>`);
    const field = container.querySelector<HTMLElement>(".mq-editable-field")!;
    const textarea = container.querySelector("textarea")!;
    expect(field.style.outlineStyle).not.toBe("solid");
    act(() => textarea.focus());
    expect(field.style.outlineStyle).toBe("solid");
    act(() => textarea.blur());
    expect(field.style.outlineStyle).not.toBe("solid");
});
