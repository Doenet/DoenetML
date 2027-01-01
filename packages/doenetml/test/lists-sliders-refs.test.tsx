// @vitest-environment jsdom
/**
 * How lists, sliders, refs and footnotes are drawn (#3348, #3350), as
 * `DoenetViewer` draws them: a list's marker by its `marker` or its level,
 * a slider's ticks, controls and value, a ref drawn as a button, and a
 * footnote whose text a press shows and hides. Drawn from a flat DAST made
 * by hand, with the props a core sends.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React from "react";
import { createRoot } from "react-dom/client";
import { act } from "react";
import { Provider } from "react-redux";
import { describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { listStyleType } from "../src/renderers/doenet/_list-marker";
import {
    sliderLabels,
    textSliderLabels,
} from "../src/renderers/doenet/_slider-labels";
// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has no IntersectionObserver, which the visibility sensor uses.
(globalThis as any).IntersectionObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

type Made = {
    name: string;
    props?: Record<string, unknown>;
    children?: (Made | string)[];
};

/** The store as a page in a browser reads it: not rendering on a server,
 * so inputs are drawn as controls. */
const browserStore = {
    ...store,
    getState: () => {
        const state = store.getState();
        return {
            ...state,
            global: { ...state.global, renderingOnServer: false },
        };
    },
};

/** Draw `made` as the document's only child; the container it is in. */
async function draw(made: Made[]) {
    const elements: unknown[] = [];
    const add = (m: Made | string): unknown => {
        if (typeof m === "string") return m;
        const id = elements.length;
        elements.push(null);
        const children = (m.children ?? []).map(add);
        elements[id] = {
            type: "element",
            name: m.name,
            children,
            data: { id, props: m.props ?? {} },
        };
        return { type: "element", id };
    };
    const root = add({ name: "document", children: made }) as { id: number };
    store.dispatch(
        _dastReducerActions._setFlatDastRoot({
            type: "root",
            children: [root],
            elements,
        } as any),
    );
    const container = document.createElement("div");
    container.className = "doenet-document";
    document.body.appendChild(container);
    await act(async () => {
        createRoot(container).render(
            <Provider store={browserStore as any}>
                <Element id={root.id} ancestors="" annotation="original" />
            </Provider>,
        );
    });
    return container;
}

describe("a list's marker", () => {
    it("is its marker as written, else its level's", () => {
        expect(listStyleType(true, "a", 1)).toBe("lower-alpha");
        expect(listStyleType(true, "I.", 1)).toBe("upper-roman");
        expect(listStyleType(true, "", 2)).toBe("lower-alpha");
        expect(listStyleType(true, "", 6)).toBe("decimal");
        expect(listStyleType(false, "Square", 1)).toBe("square");
        expect(listStyleType(false, "", 2)).toBe("circle");
        // A numbered marker on a bulleted list is its level's bullet.
        expect(listStyleType(false, "a", 1)).toBe("disc");
    });

    it("is drawn by the browser, the item's own label left out", async () => {
        const container = await draw([
            {
                name: "ol",
                props: { marker: "i", level: 1, listDepth: { Ol: 1 } },
                children: [
                    { name: "li", props: { label: "1." }, children: ["x"] },
                ],
            },
        ]);
        const ol = container.querySelector("ol")!;
        expect(ol.style.listStyleType).toBe("lower-roman");
        expect(ol.querySelector("li")!.textContent).toBe("x");
    });
});

describe("a slider", () => {
    it("labels its ticks as DoenetViewer does, as many as its track holds", () => {
        const text = (l: { label: string }[]) => l.map((x) => x.label);
        // Every step, when the labels fit the track.
        expect(text(sliderLabels(0, 1, 0.25, 300))).toEqual([
            "0",
            "0.25",
            "0.5",
            "0.75",
            "1",
        ]);
        // Too many to fit: a rounded spacing that does, from the first.
        const many = sliderLabels(0, 20, 1, 300);
        expect(text(many)).toEqual([
            "0",
            "2",
            "4",
            "6",
            "8",
            "10",
            "12",
            "14",
            "16",
            "18",
            "20",
        ]);
        expect(many[1].index).toBe(2);
        // Too narrow for even two: the first alone.
        expect(text(sliderLabels(0, 20, 1, 20))).toEqual(["0"]);
        expect(sliderLabels(0, 1, 0, 300)).toEqual([]);
    });

    it("draws its ticks, its controls and its value as it is told", async () => {
        const container = await draw([
            {
                name: "slider",
                props: {
                    from: 0,
                    to: 4,
                    step: 1,
                    value: 2,
                    label: "",
                    labelHasLatex: false,
                    showTicks: true,
                    showControls: true,
                    showValue: false,
                },
            },
        ]);
        // DoenetViewer's markup: tick labels as the datalist's options, the
        // previous and next buttons, and no label when the value isn't
        // shown and there is no label.
        const labels = [...container.querySelectorAll("datalist option")].map(
            (e) => e.getAttribute("label"),
        );
        expect(labels).toEqual(["0", "1", "2", "3", "4"]);
        expect(container.querySelectorAll("button")).toHaveLength(2);
        expect(container.querySelector("label")).toBeNull();
    });

    it("shows its value as the core rounds it, as DoenetViewer does (#2981)", async () => {
        // `<slider from="-2pi" to="2pi" step="pi/2" displayDigits="3">`
        // at -pi: DoenetViewer shows the core's valueForDisplay, -3.14,
        // not the value to six digits.
        const container = await draw([
            {
                name: "slider",
                props: {
                    from: -2 * Math.PI,
                    to: 2 * Math.PI,
                    step: Math.PI / 2,
                    value: -Math.PI,
                    valueForDisplay: -3.14,
                    label: "a",
                    labelHasLatex: false,
                    showValue: true,
                },
            },
        ]);
        expect(container.textContent).toContain("a = -3.14");
        expect(container.textContent).not.toContain("3.14159");
        // A screen reader reads out the same, and never calls it invalid,
        // as Chrome does where its own rounding of `from` is below `min`.
        const range = container.querySelector("input[type=range]")!;
        expect(range.getAttribute("aria-valuetext")).toBe("-3.14");
        expect(range.getAttribute("aria-invalid")).toBe("false");
    });

    it("spans its ticks over a finite width, over a huge range too", async () => {
        // `to="1e308"`: the width was Infinity (React: an invalid width; the
        // crash audit).
        const container = await draw([
            {
                name: "slider",
                props: {
                    from: 0,
                    to: 1e308,
                    step: 1,
                    value: 0,
                    label: "",
                    labelHasLatex: false,
                    showTicks: true,
                },
            },
        ]);
        const width =
            container.querySelector<HTMLElement>("datalist")!.style.width;
        expect(width).toMatch(/^\d+(\.\d+)?px$/);
    });

    it("of texts runs over their places, with its texts as ticks, as DoenetViewer does (#2997)", async () => {
        const container = await draw([
            {
                name: "slider",
                props: {
                    from: 0,
                    to: 10,
                    step: 1,
                    type: "text",
                    items: ["pear", "fig", "plum"],
                    index: 1,
                    value: "fig",
                    valueForDisplay: "fig",
                    label: "fruit",
                    labelHasLatex: false,
                    showValue: true,
                },
            },
        ]);
        const input = container.querySelector<HTMLInputElement>("input")!;
        expect([input.min, input.max, input.step, input.value]).toEqual([
            "0",
            "2",
            "1",
            "1",
        ]);
        expect(container.querySelector("label")!.textContent).toBe(
            "fruit = fig",
        );
        const labels = [...container.querySelectorAll("datalist option")].map(
            (e) => e.getAttribute("label"),
        );
        expect(labels).toEqual(["pear", "fig", "plum"]);
        // Too long for the track: three letters of each but the last.
        const cut = textSliderLabels(["a long text", "ab", "another one"], 300);
        expect(cut.map((l) => l.label)).toEqual([
            "a l...",
            "ab",
            "another one",
        ]);
        // Too many even for that: the first alone.
        expect(textSliderLabels(["pear", "fig", "plum"], 60)).toEqual([
            { index: 0, label: "pear" },
        ]);
    });

    it("turns its tick labels with rotateTickLabels, fitting more of them, as DoenetViewer does", async () => {
        const text = (l: { label: string }[]) => l.map((x) => x.label);
        // Three characters at 13px each don't fit eleven labels on 300px,
        // so the ticks are at a rounded spacing, tens here; turned, each
        // takes 20px, and they all fit.
        expect(text(sliderLabels(100, 110, 1, 300))).toEqual(["100", "110"]);
        expect(text(sliderLabels(100, 110, 1, 300, true))).toHaveLength(11);

        const drawn = async (rotateTickLabels: boolean) => {
            const container = await draw([
                {
                    name: "slider",
                    props: {
                        from: 100,
                        to: 110,
                        step: 1,
                        value: 100,
                        label: "",
                        labelHasLatex: false,
                        rotateTickLabels,
                    },
                },
            ]);
            return container.querySelector<HTMLElement>("datalist")!;
        };
        const turned = await drawn(true);
        expect(turned.style.writingMode).toBe("vertical-lr");
        expect(turned.style.flexDirection).toBe("column");
        expect(turned.querySelectorAll("option")).toHaveLength(11);
        expect(turned.querySelector<HTMLElement>("option")!.style.width).toBe(
            "",
        );
        const flat = await drawn(false);
        expect(flat.style.writingMode).toBe("");
        expect(flat.style.flexDirection).toBe("row");
        expect(flat.querySelectorAll("option")).toHaveLength(2);
    });
});

describe("a ref with createButton", () => {
    it("is drawn as a button", async () => {
        const container = await draw([
            {
                name: "ref",
                props: {
                    url: "https://doenet.org",
                    targetId: null,
                    createButton: true,
                },
                children: ["go"],
            },
        ]);
        const button = container.querySelector("button.ref-button")!;
        expect(button.textContent).toBe("go");
        expect(container.querySelector("a")).toBeNull();
    });
});

describe("a footnote", () => {
    it("shows its text on a press, announced, and hides it on the next, in DoenetViewer's markup", async () => {
        const container = await draw([
            {
                name: "footnote",
                props: { footnoteTag: "1", text: "A note." },
            },
        ]);
        // `DoenetViewer`'s markup: a bare button in a superscript, then
        // the live region its text is shown in.
        const button = container.querySelector(
            "sup > button[type=button]",
        ) as HTMLButtonElement;
        expect(button.className).toBe("");
        expect(button.style.backgroundColor).toBe("var(--canvas)");
        expect(button.textContent).toBe("[1]");
        // Hovered, a tooltip says what a press does, and describes it.
        await act(async () => {
            button.dispatchEvent(
                new MouseEvent("mouseover", { bubbles: true }),
            );
        });
        const tip = container.querySelector("[role=tooltip]")!;
        expect(tip.textContent).toBe("Show footnote");
        expect(button.getAttribute("aria-describedby")).toBe(tip.id);
        const live = container.querySelector("[aria-live=polite]")!;
        expect(live.textContent).toBe("");
        await act(async () => button.click());
        expect(live.textContent).toBe("A note.");
        expect(button.getAttribute("aria-expanded")).toBe("true");
        expect(container.querySelector("[role=tooltip]")?.textContent).toBe(
            "Hide footnote",
        );
        await act(async () => button.click());
        expect(live.textContent).toBe("");
    });
});

describe("a Parsons problem", () => {
    it("announces a move by the block's text, its math written out", async () => {
        const container = await draw([
            {
                name: "parsons",
                props: {
                    label: "",
                    labelHasLatex: false,
                    // The document is element 0, the problem 1.
                    blocks: [2],
                    blockTexts: ["x¹⁰/x³"],
                    initialOrder: [1],
                    allSolutionOrder: [],
                    allSolutionIndents: [],
                    indentationGraded: false,
                    maxIndent: 1,
                    layout: "vertical",
                    horizontalAlign: "left",
                    disabled: false,
                },
                children: [{ name: "p", children: ["drawn"] }],
            },
        ]);
        // Its renderer loads when first drawn.
        const block = await vi.waitFor(async () => {
            await act(async () => {});
            const li = container.querySelector("li[tabindex='0']");
            expect(li).not.toBeNull();
            return li!;
        });
        await act(async () => {
            block.dispatchEvent(
                new KeyboardEvent("keydown", { key: "Enter", bubbles: true }),
            );
        });
        expect(container.textContent).toContain(
            "Moved x¹⁰/x³ to solution position 1",
        );
    });
});
