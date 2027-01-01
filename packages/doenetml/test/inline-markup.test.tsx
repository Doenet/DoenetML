// @vitest-environment jsdom
/**
 * Inline values and markup are drawn as `DoenetViewer` draws them (#2862):
 * a number's text in an inline span inside the span with its id (a missing
 * one as the blank `＿`, announced as a blank), a click
 * target as a `span.doenet-click-target` button around the text or number,
 * `<c>` and `<attr>` as `<code>` with a 12px block margin, and `<tag>`,
 * `<tage>` and `<tagc>` as `code.doenet-tag` holding the tag as text.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, it } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element, loadAllLazyRenderers } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";
import {
    describeSlotsAsBlanks,
    substituteSlots,
} from "../src/renderers/doenet/_math-slots";

const packages = resolve(__dirname, "../..");
const store = createDoenetStore();

beforeAll(async () => {
    // The input renderers load when first drawn (`lazy-renderers.ts`);
    // this test draws at once, so it loads them first.
    await loadAllLazyRenderers();
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

async function render(source: string) {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    store.dispatch(_dastReducerActions._setFlatDastRoot(bridge.flatDast()));
    const container = document.createElement("div");
    container.innerHTML = renderToString(
        <Provider store={store}>
            <Element id={0} ancestors="" annotation="original" />
        </Provider>,
    );
    return container;
}

describe("inline values", () => {
    it("draws a number's text in an inline span inside its own span", async () => {
        const doc = await render(`<p><number name="n">13</number></p>`);
        const n = doc.querySelector("#n")!;
        expect(n.tagName).toBe("SPAN");
        expect(n.children).toHaveLength(1);
        const inner = n.children[0] as HTMLElement;
        expect(inner.tagName).toBe("SPAN");
        expect(inner.style.display).toBe("inline");
        expect(inner.textContent).toBe("13");
    });

    it("draws a number whose value is missing as a blank announced as one", async () => {
        const doc = await render(
            `<p><mathInput name="mi" /> <number name="n">$mi</number> <text name="t">$mi</text></p>`,
        );
        const n = doc.querySelector("#n")!;
        expect(n.getAttribute("role")).toBe("img");
        expect(n.getAttribute("aria-label")).toBe("blank");
        expect(n.innerHTML).toBe('<span aria-hidden="true">＿</span>');
        // A missing text is its text, as the JS viewer draws it.
        expect(doc.querySelector("#t")!.getAttribute("role")).toBeNull();
    });

    it("draws a bare selectedValue before a choice as a blank announced as one, inside the text's span", async () => {
        const doc = await render(
            `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p name="p">C $ci.selectedValue D</p>`,
        );
        const blank = doc.querySelector("#p [role=img]")!;
        expect(blank.getAttribute("aria-label")).toBe("blank");
        expect(blank.innerHTML).toBe('<span aria-hidden="true">＿</span>');
        expect(blank.parentElement!.tagName).toBe("SPAN");
        expect(blank.parentElement!.id).not.toBe("");
    });

    it("draws a text as a span with its id", async () => {
        const doc = await render(`<p><text name="t">hi</text></p>`);
        const t = doc.querySelector("#t")!;
        expect(t.tagName).toBe("SPAN");
        expect(t.innerHTML).toBe("hi");
    });

    it("wraps a click target in a span.doenet-click-target button", async () => {
        const doc = await render(
            `<p><text name="t">here</text> <text name="t2">there</text> <number name="k">5</number></p>
<p><number name="n">0</number></p>
<updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t $k" hide />`,
        );
        for (const name of ["t", "k"]) {
            const button = doc.querySelector(`#${name}`)!.parentElement!;
            expect(button.className).toBe("doenet-click-target");
            expect(button.getAttribute("role")).toBe("button");
            expect(button.getAttribute("tabindex")).toBe("0");
        }
        expect(doc.querySelector("#t2")!.parentElement!.className).toBe("para");
        expect(doc.querySelectorAll(".doenet-click-target")).toHaveLength(2);
        expect(doc.querySelector("#t")!.getAttribute("role")).toBeNull();
    });
});

describe("values drawn as text or numbers", () => {
    it("draws an integer as a number and an intComma as a text", async () => {
        const doc = await render(
            `<p><integer name="i">7</integer> <intComma name="ic">12345</intComma></p>`,
        );
        const i = doc.querySelector("#i")!;
        expect(i.children).toHaveLength(1);
        expect((i.children[0] as HTMLElement).style.display).toBe("inline");
        expect(i.textContent).toBe("7");
        const ic = doc.querySelector("#ic")!;
        expect(ic.children).toHaveLength(0);
        expect(ic.textContent).toBe("12,345");
    });

    it("colors a value by the style number written on it, and leaves the rest the page's color", async () => {
        const doc = await render(
            `<setup><styleDefinition styleNumber="7" textColor="green" backgroundColor="yellow" /></setup>
<p><text name="t">hi</text> <text name="t7" styleNumber="7">styled</text> <number name="n7" styleNumber="7">4</number> <math name="x7" styleNumber="7">z</math> <intComma name="ic" styleNumber="7">12345</intComma></p>
<ol><li><text name="inLi">listed</text></li></ol>`,
        );
        for (const name of ["t7", "n7", "x7", "ic"]) {
            const el = doc.querySelector(`#${name}`) as HTMLElement;
            expect(el.style.color, name).toBe("green");
            expect(el.style.backgroundColor, name).toBe("yellow");
        }
        for (const name of ["t", "inLi"]) {
            const el = doc.querySelector(`#${name}`) as HTMLElement;
            expect(el.style.color, name).toBe("");
        }
    });
});

describe("inline markup", () => {
    it("draws c and attr as code with a 12px block margin", async () => {
        const doc = await render(
            `<p><c name="c">x = 1</c> <attr name="a">name</attr></p>`,
        );
        for (const name of ["c", "a"]) {
            const code = doc.querySelector(`#${name}`) as HTMLElement;
            expect(code.tagName).toBe("CODE");
            expect(code.style.margin).toBe("12px 0px");
        }
        expect(doc.querySelector("#c")!.textContent).toBe("x = 1");
    });

    it("draws tag, tage and tagc as code.doenet-tag with the tag as text", async () => {
        const doc = await render(
            `<p><tag name="t">math</tag> <tage name="e">point</tage> <tagc name="c">p</tagc></p>`,
        );
        const expected: Record<string, string> = {
            t: "<math>",
            e: "<point/>",
            c: "</p>",
        };
        for (const [name, text] of Object.entries(expected)) {
            const code = doc.querySelector(`#${name}`)!;
            expect(code.tagName).toBe("CODE");
            expect(code.className).toBe("doenet-tag");
            expect(code.children).toHaveLength(0);
            expect(code.textContent).toBe(text);
        }
    });
});

describe("inputs written in math", () => {
    it("draws an m's inputs in slots over its expression", async () => {
        const doc = await render(
            `<p><m name="a">x = <mathInput name="mi" /> + 3</m> <m name="b">y</m></p>`,
        );
        const a = doc.querySelector("#a")!;
        expect(a.className).toBe("doenet-math-root");
        const layer = a.querySelector(":scope > .doenet-math-slot-layer")!;
        expect(layer).not.toBeNull();
        const slots = layer.querySelectorAll(":scope > .doenet-math-slot");
        expect(slots).toHaveLength(1);
        // Laid out hidden until the expression is typeset around it.
        expect((slots[0] as HTMLElement).style.visibility).toBe("hidden");
        expect(slots[0].querySelector("#mi")).not.toBeNull();
        // An m with no input keeps its plain markup.
        expect(doc.querySelector("#b")!.className).toBe("");
    });

    it("reads sums and integrals as DoenetViewer's core does in a slot's description", () => {
        expect([
            ...describeSlotsAsBlanks(
                "\\int_0^1 x dx + \\sum_{k=1}^{n} a_k = \\doenetInputSlot{3}",
                [3],
                () => "blank",
            ),
        ]).toEqual([[3, "∫₀¹ x dx + sum_(k = 1)^n(a_k) = blank"]]);
    });

    it("describes each slot's input by the expression it is a gap in, as DoenetViewer's core does", () => {
        const describe = (ordinal: number, total: number) =>
            total > 1 ? `blank ${ordinal} of ${total}` : "blank";
        expect([
            ...describeSlotsAsBlanks(
                "x^2 + \\doenetInputSlot{7} = \\doenetInputSlot{9} - 3",
                [7, 9],
                describe,
            ),
        ]).toEqual([
            [7, "x² + blank 1 of 2 = blank - 3"],
            [9, "x² + blank = blank 2 of 2 - 3"],
        ]);
        expect(
            describeSlotsAsBlanks(
                "\\frac{1}{2} y_1 &= \\doenetInputSlot{4}",
                [4],
                describe,
            ).get(4),
        ).toBe("1/2 y₁ = blank");
        expect(describeSlotsAsBlanks("x", [], describe).size).toBe(0);
        // An input in a display's row is a gap in that row alone, its
        // blanks counted there, as `DoenetViewer`'s input reads its
        // `<mrow>`; no row break is left in the text.
        const rows = describeSlotsAsBlanks(
            "\\notag x = \\doenetInputSlot{5}\\\\\\tag{2}y = \\doenetInputSlot{6} + \\doenetInputSlot{7}",
            [5, 6, 7],
            describe,
        );
        expect(rows.get(5)).toBe("x = blank");
        expect(rows.get(6)).toBe("y = blank 1 of 2 + blank");
    });

    it("draws the inputs of an me, and of an md's rows, in slots over the display", async () => {
        const doc = await render(
            `<me name="e">x = <mathInput name="a" /></me><md name="d"><mrow>x = <mathInput name="b" /></mrow><mrow>y = 2</mrow></md>`,
        );
        for (const [display, input] of [
            ["e", "a"],
            ["d", "b"],
        ]) {
            const root = doc.querySelector(`#${display}`)!;
            expect(root.className).toBe("doenet-math-root");
            const slots = root.querySelectorAll(
                ":scope > .doenet-math-slot-layer .doenet-math-slot",
            );
            expect(slots).toHaveLength(1);
            expect(slots[0].querySelector(`#${input}`)).not.toBeNull();
        }
    });

    it("typesets each slot as a box of its input's size, with a spoken label", () => {
        const sizes = new Map([
            [7, { box: { width: 50, height: 20, depth: 4 }, revision: 2 }],
        ]);
        const latex = substituteSlots({
            template: "x = \\doenetInputSlot{7} + \\doenetInputSlot{9}",
            ids: [7],
            sizes,
            slotElementId: (id) => `s${id}`,
            slotBaselineElementId: (id) => `b${id}`,
            slotLabel: () => "blank",
        });
        expect(latex).toBe(
            "x = \\cssId{s7}{\\mathord{\\class{doenet-math-slot-label}{\\rlap{\\text{blank}}}" +
                "\\cssId{b7}{\\Space{0px}{0px}{0px}}" +
                "\\class{doenet-math-slot-r2}{\\Space{50px}{20px}{4px}}}} + \\doenetInputSlot{9}",
        );
        // Not typeset until every slot is measured.
        expect(
            substituteSlots({
                template: "\\doenetInputSlot{7}",
                ids: [7],
                sizes: new Map(),
                slotElementId: String,
                slotBaselineElementId: String,
                slotLabel: () => "blank",
            }),
        ).toBeNull();
    });
});
