// @vitest-environment jsdom
/**
 * The math input's preview, as `DoenetViewer`'s (#2928): with
 * `showPreview`, focusing a field that holds an expression shows it in a
 * popover beside the field, or why it could not be parsed; without it,
 * the field is drawn as before. The cells core sends neither `showPreview`
 * nor the parse error yet, so the props are given here.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, describe, expect, it } from "vitest";
import { MathInput } from "../src/renderers/doenet/math-input";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

afterEach(() => {
    document.body.innerHTML = "";
});

async function mount(props: Record<string, unknown>) {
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
                label: "",
                labelHasLatex: false,
                labelPosition: "start",
                shortDescription: "the answer",
                ...props,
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
    const textarea = container.querySelector("textarea")!;
    return { container, textarea };
}

/** The preview, while it is shown: once opened, Ariakit keeps it in the
 * page, hidden. */
const preview = () => {
    const el = document.querySelector<HTMLElement>(
        '[data-test="MathInput Preview"]',
    );
    return el && !el.hidden ? el : null;
};

describe("the math input's preview (#2928)", () => {
    it("shows the parsed expression while the field is focused", async () => {
        const { textarea } = await mount({
            text: "x^2",
            latex: "x^{2}",
            immediateValueLatex: "x^{2}",
            showPreview: true,
        });
        expect(preview()).toBeNull();
        await act(async () => textarea.focus());
        expect(preview()?.textContent).toContain("x^{2}");
        expect(textarea.closest("[aria-details]")).not.toBeNull();
        await act(async () => textarea.blur());
        // Ariakit closes it on the next tick.
        await act(() => new Promise((r) => setTimeout(r, 50)));
        expect(preview()).toBeNull();
    });

    it("says why what is typed could not be parsed", async () => {
        const { textarea } = await mount({
            text: "\uff3f",
            latex: "\\frac{1}{",
            immediateValueLatex: "\uff3f",
            errorMessageRawRenderer: "Expecting } (at 9)",
            showPreview: true,
        });
        await act(async () => textarea.focus());
        expect(
            preview()?.querySelector(".mathInputPreviewErrorMessage")
                ?.textContent,
        ).toBe("Invalid expression: Expecting } (at 9)");
    });

    it("is not drawn without showPreview", async () => {
        const { container, textarea } = await mount({
            text: "x^2",
            latex: "x^{2}",
            immediateValueLatex: "x^{2}",
        });
        await act(async () => textarea.focus());
        expect(preview()).toBeNull();
        const wrapper = container.querySelector(".mathInputWrapper")!;
        expect(wrapper.tagName).toBe("DIV");
        expect(wrapper.getAttributeNames().sort()).toEqual(["class", "style"]);
    });
});
