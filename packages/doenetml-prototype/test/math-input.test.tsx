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
import { describe, expect, it } from "vitest";
import me from "math-expressions";
import { MathInput, latexToText } from "../src/renderers/doenet/math-input";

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
                    <MathInput node={node} htmlId="mi" />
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
        // Named, as in DoenetViewer, by a visually hidden copy of its short
        // description, first in its `aria-labelledby` (#2927).
        const labelledBy = textarea?.getAttribute("aria-labelledby") ?? "";
        expect(labelledBy.split(" ")[0]).toBe("mi-short-description");
        expect(
            container.querySelector("#mi-short-description")?.textContent,
        ).toBe("the answer");
        await act(() => root.unmount());
        container.remove();
    });
});
