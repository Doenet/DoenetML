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
import { describe, expect, it } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { listStyleType } from "../src/renderers/doenet/_list-marker";
import { labeledTicks, sliderTicks } from "../src/renderers/doenet/slider";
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
    it("has a tick at each step, every one labeled up to eleven", () => {
        expect(sliderTicks(0, 1, 0.25)).toEqual([0, 0.25, 0.5, 0.75, 1]);
        expect(sliderTicks(0, 1, 0)).toEqual([]);
        expect(labeledTicks(5)).toEqual([true, true, true, true, true]);
        const many = labeledTicks(21);
        expect(many.filter(Boolean)).toHaveLength(11);
        expect(many[0] && many[20]).toBe(true);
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
        const labels = [
            ...container.querySelectorAll(".slider-tick-label"),
        ].map((e) => e.textContent);
        expect(labels).toEqual(["0", "1", "2", "3", "4"]);
        expect(container.querySelectorAll(".slider-control")).toHaveLength(2);
        expect(container.querySelector(".slider-value")).toBeNull();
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
        expect(container.querySelector("a.ref")).toBeNull();
    });
});

describe("a footnote", () => {
    it("shows its text on a press, announced, and hides it on the next", async () => {
        const container = await draw([
            {
                name: "footnote",
                props: { footnoteTag: "1", text: "A note." },
            },
        ]);
        const button = container.querySelector(
            "button.footnote-marker",
        ) as HTMLButtonElement;
        expect(button.textContent).toBe("[1]");
        const live = container.querySelector("[aria-live=polite]")!;
        expect(live.textContent).toBe("");
        await act(async () => button.click());
        expect(live.textContent).toBe("A note.");
        expect(button.getAttribute("aria-expanded")).toBe("true");
        await act(async () => button.click());
        expect(live.textContent).toBe("");
    });
});
