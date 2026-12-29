// @vitest-environment jsdom
/**
 * The prototype's `<mathInput>` is a MathQuill field (#2928): it shows the
 * value the core holds as LaTeX, and sends what was typed as text the cells
 * core parses until the core parses an input's LaTeX itself (#3359).
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, describe, expect, it, vi } from "vitest";
import me from "math-expressions";
import { MathInput, latexToText } from "../src/renderers/doenet/math-input";
import { coreActions } from "../src/state/redux-slices/core";
import {
    WithVirtualKeyboard,
    type KeyCommand,
} from "../src/viewer/virtual-keyboard";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

describe("latexToText", () => {
    it.each([
        ["x^{2}+\\alpha", "x^2+alpha"],
        ["\\frac{x^{2}}{2}", "x^2/2"],
        ["\\sin\\left(x\\right)", "sin(x)"],
        ["\\sqrt{y}", "sqrt(y)"],
    ])("%s is the expression %s", (latex, text) => {
        expect(me.fromText(latexToText(latex)).equals(me.fromText(text))).toBe(
            true,
        );
    });

    it("sends nothing typed as the blank text", () => {
        expect(latexToText("  ")).toBe("");
    });

    it("sends LaTeX that does not parse as it is", () => {
        expect(latexToText("\\frac{")).toBe("\\frac{");
    });
});

describe("the mathInput renderer", () => {
    it("is a MathQuill field showing the core's value, its textarea named as DoenetViewer names it", async () => {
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
                    text: "x^2",
                    latex: "x^{2}",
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
                    <MathInput node={node} htmlId="mi" ancestors="" />
                </Provider>,
            ),
        );
        const field = container.querySelector("#mi .mq-editable-field");
        expect(field).not.toBeNull();
        expect(field!.querySelector(".mq-root-block")?.textContent).toContain(
            "x",
        );
        const textarea = container.querySelector("textarea");
        expect(textarea?.id).toBe("mi_input");
        // With no label, it is labelled by a hidden copy of its short
        // description, as `DoenetViewer`'s.
        const labelledBy = textarea?.getAttribute("aria-labelledby") ?? "";
        expect(labelledBy.split(" ")).toContain("mi-short-description");
        expect(
            container.querySelector("#mi-short-description")?.textContent,
        ).toBe("the answer");
        await act(() => root.unmount());
        container.remove();
    });
    it("mounts with the entry as typed, which the core saves, not the value's LaTeX (row 92)", async () => {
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
                    text: "(2 x^2)/3",
                    latex: "\\frac{2 x^{2}}{3}",
                    // As a reload from a saved state draws it
                    rawRendererValue: "\\frac{02x^{2}}{3}",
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
                    <MathInput node={node} htmlId="mi" ancestors="" />
                </Provider>,
            ),
        );
        const numerator = container.querySelector(
            "#mi .mq-editable-field .mq-numerator",
        );
        expect(numerator?.textContent).toBe("02x2");
        await act(() => root.unmount());
        container.remove();
    });
    it("names its textarea by a <label for> written apart from it, then MathQuill's description (#2927)", async () => {
        const store = {
            getState: () => ({
                global: { renderingOnServer: false },
                dast: {
                    flatDastRoot: {
                        elements: { 7: { data: { id: 7, htmlId: "lbl" } } },
                    },
                },
            }),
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
                    text: "y^3",
                    latex: "y^{3}",
                    label: "",
                    labelHasLatex: false,
                    labelPosition: "start",
                    externalLabel: "External label for math:",
                    externalLabelElementId: 7,
                },
            },
        } as any;
        await act(() =>
            root.render(
                <Provider store={store}>
                    <MathInput node={node} htmlId="mi" ancestors="" />
                </Provider>,
            ),
        );
        const ids = (
            container
                .querySelector("textarea")
                ?.getAttribute("aria-labelledby") ?? ""
        ).split(" ");
        // The label first, no id twice, and no short description of its own.
        expect(ids[0]).toBe("lbl");
        expect(ids.length).toBeGreaterThan(1);
        expect(new Set(ids).size).toBe(ids.length);
        expect(container.querySelector("#mi-short-description")).toBeNull();
        await act(() => root.unmount());
        container.remove();
    });

    describe("keeps what the student typed, as DoenetViewer's field does", () => {
        afterEach(() => vi.restoreAllMocks());

        async function setup() {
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
            // `raw`: the core's rawRendererValue, which is what was typed
            // while the core's view follows the typing.
            const node = (latex: string, raw?: string) =>
                ({
                    type: "element",
                    name: "mathInput",
                    attributes: {},
                    children: [],
                    data: {
                        id: 4,
                        props: {
                            text: latex,
                            latex,
                            rawRendererValue: raw ?? latex,
                            label: "x",
                        },
                    },
                }) as any;
            const render = (latex: string, raw?: string) =>
                root.render(
                    <Provider store={store}>
                        <WithVirtualKeyboard
                            addVirtualKeyboard={true}
                            externalVirtualKeyboardProvided={true}
                        >
                            <MathInput
                                node={node(latex, raw)}
                                htmlId="mi"
                                ancestors=""
                            />
                        </WithVirtualKeyboard>
                    </Provider>,
                );
            const shown = () =>
                (
                    container.querySelector("#mi .mq-root-block")
                        ?.textContent ?? ""
                ).replace(/\u200b/g, "");
            const keys = (keyCommands: KeyCommand[]) =>
                window.dispatchEvent(
                    new MessageEvent("message", {
                        data: { subject: "keyboard", keyCommands },
                        source: window.parent,
                    }),
                );
            // Types `text` at the end of the field.
            const type = (text: string) => {
                container.querySelector("textarea")!.focus();
                keys(
                    [...text].map((c): KeyCommand => ({
                        type: "write",
                        command: c,
                    })),
                );
            };
            // Types `text` at the end of the field and presses Enter.
            const typeAndEnter = (text: string) => {
                container.querySelector("textarea")!.focus();
                keys([
                    ...[...text].map((c): KeyCommand => ({
                        type: "write",
                        command: c,
                    })),
                    { type: "keystroke", command: "Enter" },
                ]);
            };
            await act(() => render("x"));
            // What was entered: the keystrokes sent as typed aside.
            const entries = () =>
                actions.filter((a) => a.actionName === "updateValue");
            return {
                actions,
                entries,
                render,
                shown,
                type,
                typeAndEnter,
                root,
                container,
            };
        }
        const settle = () =>
            act(() => new Promise((resolve) => setTimeout(resolve, 10)));
        const done = async (t: { root: any; container: HTMLElement }) => {
            await act(() => t.root.unmount());
            t.container.remove();
        };

        it("the core's answer to an entry doesn't rewrite the field", async () => {
            const t = await setup();
            expect(t.shown()).toBe("x");
            await act(() => {
                t.typeAndEnter("2x");
                // The core's LaTeX for it, which the field must not take:
                // a blank in it would come back as a character. The core
                // keeps the entry as typed (its raw value).
                t.render("x\\cdot2x", "x2x");
            });
            await settle();
            expect(t.entries()).toHaveLength(1);
            expect(t.shown()).toBe("x2x");
            // Entering it again changes nothing, so sends nothing.
            await act(() => t.typeAndEnter(""));
            await settle();
            expect(t.entries()).toHaveLength(1);
            await done(t);
        });

        it("a value from elsewhere replaces the field", async () => {
            const t = await setup();
            await act(() => t.render("y+1"));
            expect(t.shown()).toBe("y+1");
            await done(t);
        });

        it("sends each keystroke as typed, and nothing for the core's own value", async () => {
            const t = await setup();
            const typed = () =>
                t.actions
                    .filter((a) => a.actionName === "updateRawValue")
                    .map((a) => a.args.rawRendererValue);
            t.container.querySelector("textarea")!.focus();
            await act(() =>
                window.dispatchEvent(
                    new MessageEvent("message", {
                        data: {
                            subject: "keyboard",
                            keyCommands: [
                                { type: "write", command: "2" },
                                { type: "write", command: "y" },
                            ],
                        },
                        source: window.parent,
                    }),
                ),
            );
            await settle();
            expect(typed()).toEqual(["x2", "x2y"]);
            expect(t.entries()).toHaveLength(0);
            // A value from elsewhere is set into the field, not sent back.
            await act(() => t.render("z"));
            await settle();
            expect(t.shown()).toBe("z");
            expect(typed()).toEqual(["x2", "x2y"]);
            await done(t);
        });

        it("takes the core's view of its own typing as no value from elsewhere", async () => {
            const t = await setup();
            t.container.querySelector("textarea")!.focus();
            await act(() =>
                window.dispatchEvent(
                    new MessageEvent("message", {
                        data: {
                            subject: "keyboard",
                            keyCommands: [{ type: "write", command: "2" }],
                        },
                        source: window.parent,
                    }),
                ),
            );
            // The core's view follows the typing, in the core's LaTeX.
            await act(() => t.render("\\operatorname{x2}", "x2"));
            await settle();
            expect(t.shown()).toBe("x2");
            // So Enter still enters it.
            await act(() => t.typeAndEnter(""));
            await settle();
            expect(t.entries()).toHaveLength(1);
            // Entered as typed: the LaTeX, then an entry with no text,
            // which the core reads as `DoenetViewer`'s does (row 65).
            expect(t.entries()[0].args.text).toBeUndefined();
            expect(
                t.actions
                    .filter((a) => a.actionName === "updateRawValue")
                    .at(-1)?.args.rawRendererValue,
            ).toBe("x2");
            await done(t);
        });

        it("keeps an entry the core takes when its LaTeX already followed the typing", async () => {
            const t = await setup();
            // The core's view of the typing, then its answer to the entry:
            // the same LaTeX, the entry still its raw value, as the core
            // keeps an entry it takes (mathInput.box).
            await act(() => {
                t.type("2");
                t.render("2x", "x2");
            });
            await act(() => {
                t.typeAndEnter("");
                t.render("2x", "x2");
            });
            await settle();
            expect(t.entries()).toHaveLength(1);
            expect(t.shown()).toBe("x2");
            await done(t);
        });

        it("an entry the core refuses shows the core's value again", async () => {
            const t = await setup();
            await act(() => t.typeAndEnter("2"));
            await settle();
            expect(t.entries()).toHaveLength(1);
            expect(t.shown()).toBe("x");
            await done(t);
        });
    });
});
