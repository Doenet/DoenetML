// @vitest-environment jsdom
/**
 * The Doenet virtual keyboard drives the prototype's math input as it does
 * `DoenetViewer`'s (#2928): the keys go to the input that has focus, the
 * keyboard's Enter commits and submits, a blurred input takes no keys, and
 * on a touch device the device's own keyboard stays down until the reader
 * closes the tray. The keys come from an external keyboard here
 * (`externalVirtualKeyboardProvided`), as `keyboard` messages, which is
 * the path that needs no tray.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, describe, expect, it, vi } from "vitest";
import { MathInput } from "../src/renderers/doenet/math-input";
import { AnswerSubmitContext } from "../src/renderers/doenet/_input-credit";
import { coreActions } from "../src/state/redux-slices/core";
import {
    LEGACY_TRAY_RECLAIM_WINDOW_MS,
    WithVirtualKeyboard,
    claimsVirtualKeyboardKeys,
    type KeyCommand,
    type VirtualKeyboardHub,
} from "../src/viewer/virtual-keyboard";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

function stubPointer(coarse: boolean) {
    vi.stubGlobal("matchMedia", (query: string) => ({
        matches: query.includes("coarse") ? coarse : false,
        media: query,
        addEventListener: () => {},
        removeEventListener: () => {},
        addListener: () => {},
        removeListener: () => {},
    }));
}

afterEach(() => {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
    document.body.innerHTML = "";
});

/** A math input under an external keyboard, or the `keyboard` given, with a
 * store that records the actions it is sent. */
async function mount({
    submit,
    keyboard,
}: {
    submit?: () => void;
    keyboard?: Partial<React.ComponentProps<typeof WithVirtualKeyboard>>;
} = {}) {
    const actions: any[] = [];
    vi.spyOn(coreActions, "dispatchAction").mockImplementation(
        (action: any) => {
            actions.push(action);
            return { type: "test/action" } as any;
        },
    );
    const store = {
        getState: () => ({ global: { renderingOnServer: false } }),
        subscribe: () => () => {},
        dispatch: () => Promise.resolve(),
    } as any;
    const container = document.createElement("div");
    document.body.appendChild(container);
    const root = createRoot(container);
    const node = {
        type: "element",
        name: "mathInput",
        attributes: {},
        children: [],
        data: {
            id: 4,
            props: {
                text: "",
                latex: "",
                label: "",
                labelHasLatex: false,
                labelPosition: "start",
                shortDescription: "the answer",
            },
        },
    } as any;
    await act(() =>
        root.render(
            <Provider store={store}>
                <WithVirtualKeyboard
                    addVirtualKeyboard={true}
                    externalVirtualKeyboardProvided={true}
                    {...keyboard}
                >
                    <AnswerSubmitContext.Provider value={submit ?? null}>
                        <MathInput node={node} htmlId="mi" ancestors="" />
                    </AnswerSubmitContext.Provider>
                    <button id="elsewhere">elsewhere</button>
                </WithVirtualKeyboard>
            </Provider>,
        ),
    );
    const textarea = container.querySelector("textarea")!;
    const field = container.querySelector<HTMLElement>(
        "#mi .mq-editable-field",
    )!;
    const keys = (keyCommands: KeyCommand[]) =>
        act(() => {
            window.dispatchEvent(
                new MessageEvent("message", {
                    data: { subject: "keyboard", keyCommands },
                    source: window.parent,
                }),
            );
        });
    return { root, textarea, field, keys, actions };
}

const latexOf = (field: HTMLElement) =>
    (field.querySelector(".mq-root-block")?.textContent ?? "").replace(
        // MathQuill's cursor.
        /\u200b/g,
        "",
    );

describe("the virtual keyboard in the prototype", () => {
    it("types into the math input that has focus", async () => {
        const { root, textarea, field, keys, actions } = await mount();
        await keys([{ type: "write", command: "y" }]);
        // No input has focus: the keys go nowhere.
        expect(latexOf(field)).toBe("");
        await act(() => textarea.focus());
        await keys([
            { type: "write", command: "x" },
            { type: "cmd", command: "+" },
            { type: "type", command: "2" },
        ]);
        expect(latexOf(field)).toBe("x+2");
        await act(() =>
            document.querySelector<HTMLElement>("#elsewhere")!.focus(),
        );
        // Leaving commits what was typed, as the LaTeX typed then an
        // entry (CORE-REQUESTS row 65); the keys then go nowhere. (The
        // field then shows the core's value again, which this test's core
        // never changes.)
        expect(actions).toContainEqual(
            expect.objectContaining({
                actionName: "updateRawValue",
                args: { rawRendererValue: "x+2" },
            }),
        );
        expect(actions).toContainEqual(
            expect.objectContaining({ actionName: "updateValue", args: {} }),
        );
        await keys([{ type: "write", command: "z" }]);
        expect(latexOf(field)).not.toContain("z");
        await act(() => root.unmount());
    });

    it("commits and submits on the keyboard's Enter", async () => {
        const submit = vi.fn();
        const { root, textarea, keys, actions } = await mount({ submit });
        await act(() => textarea.focus());
        await keys([
            { type: "write", command: "x" },
            { type: "keystroke", command: "Enter" },
        ]);
        expect(submit).toHaveBeenCalledTimes(1);
        // Entered as typed: the LaTeX, then an entry (row 65).
        expect(actions).toContainEqual(
            expect.objectContaining({
                actionName: "updateRawValue",
                args: { rawRendererValue: "x" },
            }),
        );
        expect(actions).toContainEqual(
            expect.objectContaining({ actionName: "updateValue", args: {} }),
        );
        await act(() => root.unmount());
    });

    it("keeps a touch device's own keyboard down until the tray is closed", async () => {
        stubPointer(true);
        const { root, textarea, keys } = await mount();
        expect(textarea.inputMode).toBe("none");
        await keys([{ type: "keyboardChoice", command: "system" }]);
        expect(textarea.inputMode).toBe("text");
        await keys([{ type: "keyboardChoice", command: "virtual" }]);
        expect(textarea.inputMode).toBe("none");
        await act(() => root.unmount());
    });

    it("leaves a desktop's keyboard alone", async () => {
        stubPointer(false);
        const { root, textarea } = await mount();
        expect(textarea.inputMode).toBe("text");
        await act(() => root.unmount());
    });
});

describe("the math key strip", () => {
    const strip = () =>
        document.querySelector<HTMLElement>(".doenet-math-key-strip");
    const key = (name: string) =>
        strip()!.querySelector<HTMLElement>(`[aria-label="${name}"]`)!;
    /** The strip follows focus once it has landed, a tick later. */
    const settle = () => act(() => new Promise((ok) => setTimeout(ok, 0)));
    const committed = (actions: any[]) =>
        actions.some((action) => action.actionName === "updateValue");

    it("types into the input, which stays being edited while focus is in it", async () => {
        stubPointer(true);
        const { root, textarea, field, actions } = await mount({
            keyboard: {
                addVirtualKeyboard: false,
                externalVirtualKeyboardProvided: false,
                mathKeyStrip: true,
            },
        });
        expect(textarea.inputMode).toBe("text");
        await act(() => textarea.focus());
        await settle();
        await act(() => key("pi").click());
        expect(latexOf(field)).toBe("π");

        await act(() => key("pi").focus());
        await settle();
        expect(committed(actions)).toBe(false);
        await act(() => key("pi").click());
        expect(latexOf(field)).toBe("ππ");

        // Leaving the strip for elsewhere ends the edit.
        await act(() =>
            document.querySelector<HTMLElement>("#elsewhere")!.focus(),
        );
        expect(committed(actions)).toBe(true);
        await act(() => root.unmount());
        expect(strip()).toBe(null);
    });

    it("is drawn by the embedding page, whose keys arrive with no Doenet keyboard", async () => {
        stubPointer(true);
        const post = vi.spyOn(window.parent, "postMessage");
        const { root, textarea, field, keys } = await mount({
            keyboard: { addVirtualKeyboard: false, mathKeyStrip: true },
        });
        expect(strip()).toBe(null);
        // The device's keyboard stays up.
        expect(textarea.inputMode).toBe("text");
        await act(() => textarea.focus());
        await settle();
        expect(post).toHaveBeenCalledWith(
            expect.objectContaining({
                subject: "keyboard-focus",
                mathInputFocused: true,
                inputRect: { top: 0, bottom: 0 },
            }),
            "*",
        );
        await keys([{ type: "write", command: "y" }]);
        expect(latexOf(field)).toBe("y");
        await act(() => root.unmount());
    });

    it("takes no keys from the embedding page unless turned on", async () => {
        const { root, textarea, field, keys } = await mount({
            keyboard: { addVirtualKeyboard: false },
        });
        await act(() => textarea.focus());
        await keys([{ type: "write", command: "y" }]);
        expect(latexOf(field)).toBe("");
        await act(() => root.unmount());
    });
});

describe("an old tray's presses", () => {
    const input = document.createElement("span");
    const hub = (
        announced: boolean,
        releasedAt: number | null,
    ): VirtualKeyboardHub =>
        ({
            focused: { current: null },
            legacy: {
                current: {
                    announced,
                    release: releasedAt === null ? null : { input, releasedAt },
                },
            },
        }) as any;

    it("reach the input they blurred, only just after", () => {
        expect(claimsVirtualKeyboardKeys(hub(true, 1000), input, 1100)).toBe(
            true,
        );
        expect(
            claimsVirtualKeyboardKeys(
                hub(true, 1000),
                input,
                1000 + LEGACY_TRAY_RECLAIM_WINDOW_MS,
            ),
        ).toBe(false);
        // Not from a current tray, which never announces itself.
        expect(claimsVirtualKeyboardKeys(hub(false, 1000), input, 1100)).toBe(
            false,
        );
        expect(claimsVirtualKeyboardKeys(hub(true, null), input, 1100)).toBe(
            false,
        );
    });
});
