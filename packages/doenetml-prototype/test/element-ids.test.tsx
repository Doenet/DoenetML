// @vitest-environment jsdom
/**
 * Every element the prototype draws carries its html id on its root, so a
 * test or a host can find it (#3352): the flat DAST's `htmlId`, which the
 * cells core builds from the author's name, else `doenet-id-<id>`.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, test } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import {
    Element,
    loadAllLazyRenderers,
    loadGraphRenderers,
    loadPrefigureRenderers,
} from "../src/renderers";
import { generateHtmlId } from "../src/renderers/utils";
import { TextInput } from "../src/renderers/doenet/text-input";
import { BooleanInput } from "../src/renderers/doenet/boolean-input";
import { Slider } from "../src/renderers/doenet/slider";
import { Button } from "../src/renderers/doenet/_button";
import { OrbitalDiagram } from "../src/renderers/doenet/orbital-diagram";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

/** A store of a page in a browser, that ignores what is dispatched. */
function clientStore() {
    return {
        getState: () => ({ global: { renderingOnServer: false } }),
        subscribe: () => () => {},
        dispatch: () => Promise.resolve(),
    } as any;
}
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

const packages = resolve(__dirname, "../..");
const VOCABULARY = resolve(__dirname, "cells-vocabulary.doenet");

type FlatElement = {
    type: "element";
    name: string;
    children: ({ id: number } | string)[];
    data: { id: number; htmlId?: string };
};

/**
 * Elements drawn as their children alone, as characters, or as nothing,
 * which have no element of their own to carry an id: `DoenetViewer` gives
 * none to the quotation marks and dashes either.
 */
const NO_ELEMENT_OF_THEIR_OWN = new Set([
    // Drawn as their children.
    "pretext",
    "article",
    "book",
    "choice",
    // Drawn as their children in quotation marks.
    "q",
    "sq",
    // Drawn as characters.
    "lq",
    "rq",
    "lsq",
    "rsq",
    "mdash",
    "ndash",
    "nbsp",
    // Drawn as nothing: it is its animation's clock.
    "animateFromSequence",
]);

beforeAll(async () => {
    // The graph renderers, and the PreFigure renderers a chart is drawn
    // by, load when one is first drawn; this test draws at once, so it
    // loads them first.
    await loadGraphRenderers();
    await loadAllLazyRenderers();
    await loadPrefigureRenderers();
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

async function render(source: string) {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const root = bridge.flatDast() as unknown as {
        children: { id: number }[];
        elements: FlatElement[];
    };
    store.dispatch(_dastReducerActions._setFlatDastRoot(root as any));
    const html = renderToString(
        <Provider store={store}>
            <Element
                id={root.children[0].id}
                ancestors=""
                annotation="original"
            />
        </Provider>,
    );
    return { html, elements: root.elements };
}

/** The elements outside a graph that the page draws as it loads. */
function textModeElements(elements: FlatElement[], rootId: number) {
    const found: FlatElement[] = [];
    const visit = (id: number) => {
        const element = elements[id];
        if (!element || element.type !== "element") return;
        found.push(element);
        // A graph draws its objects on its board, not as elements (a chart
        // its values in its picture, as PreFigure draws it), and a
        // hint or a solution draws its content only once it is opened. A
        // matching draws its premises and responses itself, by the order
        // shown, and for now not at all (a note in their place, #3349).
        if (
            ["graph", "chart", "hint", "solution", "matching"].includes(
                element.name,
            )
        )
            return;
        // A closed collapsible division draws its content only once it is
        // opened too, as `DoenetViewer`'s does.
        const props = (element.data as any).props;
        if (props?.collapsible && !props?.open) return;
        // A spreadsheet, which the cells core sends as a `tabular` with its
        // grid of cells, draws the grid itself (Handsontable), not its rows
        // and cells, as DoenetViewer's does.
        if (element.name === "tabular" && props?.cells) return;
        for (const child of element.children) {
            if (typeof child !== "object") continue;
            // A matrix input draws each row the core sends as a table row,
            // with no id, as DoenetViewer's does; its boxes keep theirs.
            if (element.name === "matrixInput") {
                const row = elements[child.id];
                if (row?.type === "element") {
                    for (const box of row.children) {
                        if (typeof box === "object") visit(box.id);
                    }
                }
                continue;
            }
            visit(child.id);
        }
    };
    visit(rootId);
    return found;
}

describe("element ids", () => {
    test("generateHtmlId takes the flat DAST's htmlId when it has one", () => {
        const node = { data: { id: 7, htmlId: "s1.z" } } as any;
        expect(generateHtmlId(node, "original", "")).toBe("s1.z");
        expect(generateHtmlId({ data: { id: 7 } } as any, "original", "")).toBe(
            "doenet-id-7",
        );
        expect(generateHtmlId(node, "duplicate", "")).toBeUndefined();
    });

    test("every element of the vocabulary outside a graph has its id", async () => {
        const { html, elements } = await render(
            readFileSync(VOCABULARY, "utf8"),
        );
        const missing = new Set<string>();
        for (const element of textModeElements(elements, 0)) {
            if (NO_ELEMENT_OF_THEIR_OWN.has(element.name)) continue;
            const id = element.data.htmlId ?? `doenet-id-${element.data.id}`;
            if (!html.includes(`id="${id}"`)) {
                missing.add(element.name);
            }
        }
        expect([...missing].sort()).toEqual([]);
    });
    test("no id repeats on the vocabulary's page", async () => {
        const { html } = await render(readFileSync(VOCABULARY, "utf8"));
        const ids = [...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]);
        const count = new Map<string, number>();
        for (const id of ids) count.set(id, (count.get(id) ?? 0) + 1);
        expect([...count].filter(([, n]) => n > 1)).toEqual([]);
    });
    test("a renderer with no htmlId gives its parts ids of their own", () => {
        // A duplicate claims no id, and a renderer drawn outside an
        // `Element` is given none: its parts' ids must not then repeat
        // another instance's, as `doenet-id-<id>` would.
        const node = {
            type: "element",
            name: "orbitalDiagram",
            children: [],
            data: {
                id: 3,
                props: { value: [{ orbitalText: "1s", boxes: ["UD"] }] },
            },
        } as any;
        const html = renderToString(
            <Provider store={clientStore()}>
                <OrbitalDiagram node={node} ancestors="" />
                <OrbitalDiagram node={node} ancestors="" />
            </Provider>,
        );
        const ids = [...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]);
        expect(ids.length).toBeGreaterThan(1);
        expect(new Set(ids).size).toBe(ids.length);
    });

    test("a copy's elements take ids of their own, apart from the original's", async () => {
        // Unnamed elements inside a copied group: the copy draws each a
        // second time, which must not take the original's id.
        const { html } = await render(
            `<group name="g">` +
                `<p>Hi</p>` +
                `<orbitalDiagram/>` +
                `<orbitalDiagramInput/>` +
                `<image source="a.png"><shortDescription>A</shortDescription></image>` +
                `<choiceInput><choice>a</choice><choice>b</choice></choiceInput>` +
                `<mathInput/>` +
                `<matching><match><premise>A</premise><response>1</response></match></matching>` +
                `<graph><point>(1,2)</point></graph>` +
                `<div>d</div>` +
                `</group>` +
                `$g`,
        );
        const ids = [...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]);
        const seen = new Set<string>();
        const repeated = new Set<string>();
        for (const id of ids) (seen.has(id) ? repeated : seen).add(id);
        expect(ids.length).toBeGreaterThan(10);
        expect([...repeated].sort()).toEqual([]);
    });
    test("an author's name is the element's id; a name a repeat gives each instance is not", async () => {
        const { html } = await render(
            `<p name="intro">Hi <text name="who">you</text></p>` +
                `<repeat for="1 2" valueName="v"><p name="line">$v</p></repeat>`,
        );
        expect(html).toContain(
            '<div class="para" id="intro" role="paragraph">',
        );
        expect(html).toMatch(/<span id="who"[^>]*>you<\/span>/);
        expect(html).not.toContain('id="line"');
        expect(
            html.match(/<div class="para" id="_id_\d+" role="paragraph">/g),
        ).toHaveLength(2);
    });

    test("a copy or a reference leaves the original its name", async () => {
        const copied = await render(
            `<group name="g"><p name="P">hi</p></group><group extend="$g"/>`,
        );
        // The copy's clone keeps the name `P` in the core; only the
        // original takes it as its id.
        expect(copied.html.match(/id="P"/g)).toHaveLength(1);
        expect(
            copied.html.match(
                /<div class="para" id="_id_\d+" role="paragraph">hi/g,
            ),
        ).toHaveLength(1);

        const referenced = await render(
            `<p name="P">hi</p><p>again: $P</p><math name="m">x</math><p>$m</p>`,
        );
        expect(referenced.html.match(/id="P"/g)).toHaveLength(1);
        expect(referenced.html.match(/id="m"/g)).toHaveLength(1);
    });

    test("an input's field and a button carry DoenetViewer's suffixes", async () => {
        const label = {
            label: "",
            labelHasLatex: false,
            labelPosition: "start",
        };
        const node = (name: string, props: object) =>
            ({
                type: "element",
                name,
                attributes: {},
                children: [],
                data: { id: 1, props: { ...label, ...props } },
            }) as any;
        const container = document.createElement("div");
        const root = createRoot(container);
        await act(() =>
            root.render(
                <Provider store={clientStore()}>
                    <TextInput
                        node={node("textInput", {
                            immediateValue: "",
                            expanded: false,
                        })}
                        htmlId="ti"
                        ancestors=""
                    />
                    <BooleanInput
                        node={node("booleanInput", {
                            immediateValue: false,
                            asToggleButton: false,
                        })}
                        htmlId="bi"
                        ancestors=""
                    />
                    <Slider
                        node={node("slider", {
                            from: 0,
                            to: 10,
                            step: 1,
                            value: 2,
                        })}
                        htmlId="s"
                        ancestors=""
                    />
                    <Button
                        node={node("button", { disabled: false })}
                        htmlId="b"
                        ancestors=""
                    />
                </Provider>,
            ),
        );
        for (const [id, tag] of [
            ["ti_input", "INPUT"],
            ["bi_input", "INPUT"],
            ["s_input", "INPUT"],
            ["b_button", "BUTTON"],
        ]) {
            expect(container.querySelector(`#${id}`)?.tagName).toBe(tag);
        }
        // DoenetViewer's inline-block wrapper.
        expect(container.querySelector("#b")?.tagName).toBe("DIV");
        await act(() => root.unmount());
    });

    for (const [prop, attr, fallback] of [
        ["from", "min", "0"],
        ["to", "max", "10"],
        ["step", "step", "1"],
    ] as const) {
        test(`a slider whose ${prop} isn't a number yet reads it as not written`, async () => {
            const container = document.createElement("div");
            const root = createRoot(container);
            const node = {
                type: "element",
                name: "slider",
                attributes: {},
                children: [],
                data: {
                    id: 1,
                    props: {
                        label: "",
                        labelHasLatex: false,
                        from: 0,
                        to: 10,
                        step: 1,
                        value: 4,
                        [prop]: null,
                    },
                },
            } as any;
            await act(() =>
                root.render(
                    <Provider store={clientStore()}>
                        <Slider node={node} htmlId="s" ancestors="" />
                    </Provider>,
                ),
            );
            const input = container.querySelector("#s_input")!;
            expect(input.getAttribute(attr)).toBe(fallback);
            expect((input as HTMLInputElement).value).toBe("4");
            expect(container.textContent).toContain("4");
            await act(() => root.unmount());
        });
    }

    test("a slider of number items runs over its items, as DoenetViewer's", async () => {
        const container = document.createElement("div");
        const root = createRoot(container);
        const node = {
            type: "element",
            name: "slider",
            attributes: {},
            children: [],
            data: {
                id: 1,
                props: {
                    label: "",
                    labelHasLatex: false,
                    from: null,
                    to: null,
                    step: null,
                    value: 3,
                    items: [1, 3, 4],
                },
            },
        } as any;
        await act(() =>
            root.render(
                <Provider store={clientStore()}>
                    <Slider node={node} htmlId="s" ancestors="" />
                </Provider>,
            ),
        );
        const input = container.querySelector("#s_input") as HTMLInputElement;
        expect([input.min, input.max, input.value]).toEqual(["1", "4", "3"]);
        expect(
            [...container.querySelectorAll("#s-datalist option")].map((o) =>
                o.getAttribute("label"),
            ),
        ).toEqual(["1", "3", "4"]);
        await act(() => root.unmount());
    });

    test("a slider's track box takes its authored width, else DoenetViewer's default", async () => {
        const node = (props: object) =>
            ({
                type: "element",
                name: "slider",
                attributes: {},
                children: [],
                data: {
                    id: 1,
                    props: {
                        label: "",
                        labelHasLatex: false,
                        from: 0,
                        to: 10,
                        step: 1,
                        value: 2,
                        ...props,
                    },
                },
            }) as any;
        const container = document.createElement("div");
        const root = createRoot(container);
        await act(() =>
            root.render(
                <Provider store={clientStore()}>
                    <Slider
                        node={node({ width: { size: 50, isAbsolute: false } })}
                        htmlId="pct"
                        ancestors=""
                    />
                    <Slider node={node({})} htmlId="dflt" ancestors="" />
                </Provider>,
            ),
        );
        const box = (id: string) =>
            (
                container.querySelector(`#${id}_input`)!
                    .parentElement as HTMLElement
            ).style;
        expect(box("pct").width).toBe("50%");
        expect(box("pct").maxWidth).toBe("100%");
        expect(box("dflt").width).toBe("300px");
        await act(() => root.unmount());
    });
});
