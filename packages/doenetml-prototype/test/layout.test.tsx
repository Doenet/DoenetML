// @vitest-environment jsdom
/**
 * A document's title is its top-level heading (#3955), a feedback is a
 * box with a "Feedback" heading while its condition holds (#3959), and a
 * list item has one marker, its list's (#3958), as `DoenetViewer` draws
 * them, through the cells core.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, beforeEach, expect, test } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const store = createDoenetStore();
// jsdom has none; a section watches whether it is seen.
(globalThis as any).IntersectionObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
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

/** Draw `source` through the cells core; `send` dispatches an action. */
async function open(source: string) {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const flat = bridge.flatDast();
    // The worker's flat DAST carries the load's diagnostics as a viewer's
    // records; the test bridge keeps the core's.
    (flat as any).diagnostics = (bridge as any).diagnostics?.map(
        (d: { kind: string; message: string }) => ({
            type: d.kind,
            message: d.message,
        }),
    );
    store.dispatch(_dastReducerActions._setFlatDastRoot(flat as any));
    const send = (action: any) => {
        const response = bridge.dispatch(action);
        act(() => {
            store.dispatch(
                _dastReducerActions.processElementUpdates(
                    response.payload as any,
                ),
            );
        });
    };
    act(() =>
        root.render(
            <Provider store={store}>
                <Element
                    id={flat.children[0].id}
                    ancestors=""
                    annotation="original"
                />
            </Provider>,
        ),
    );
    return { flat, send };
}

test("a document's title is its h1, and a section's title its h2", async () => {
    await open(
        `<title>Games of chance</title><section><title>Roulette</title><p>Text</p></section>`,
    );
    const article = container.querySelector(".doenet-document")!;
    const h1 = article.querySelectorAll("h1");
    expect(h1).toHaveLength(1);
    expect(h1[0].textContent).toBe("Games of chance");
    // As `DoenetViewer`'s: the document's id and `_title`, no class.
    expect(h1[0].id).toBe(`${article.id}_title`);
    expect(h1[0].className).toBe("");
    // The heading comes first, and the title is drawn nowhere else.
    expect(article.firstElementChild).toBe(h1[0]);
    expect(article.textContent!.match(/Games of chance/g)).toHaveLength(1);
    expect(container.querySelector("section h2")?.textContent).toContain(
        "Roulette",
    );
});

test("a document with no title has no heading", async () => {
    await open(`<p>Text</p>`);
    expect(container.querySelector("h1")).toBeNull();
});

test("a feedback is a box with a heading while its condition holds", async () => {
    const { flat, send } = await open(
        `<booleanInput name="b"/><feedback condition="$b"><p>Nice work.</p></feedback>`,
    );
    expect(container.querySelector(".feedback")).toBeNull();
    expect(container.textContent).not.toContain("Nice work.");

    const b = flat.elements.find((e: any) => e?.name === "booleanInput");
    send({
        component: "booleanInput",
        componentIdx: b.data.id,
        actionName: "updateBoolean",
        args: { boolean: true },
    });
    const feedback = container.querySelector(".feedback")!;
    expect(feedback).not.toBeNull();
    expect(feedback.querySelector(":scope > span")?.textContent).toContain(
        "Feedback",
    );
    expect(feedback.querySelector(":scope > aside")?.textContent).toBe(
        "Nice work.",
    );
});

test("a list item draws no marker of its own: its list draws one (#3958)", async () => {
    await open(
        `<ul><li>one<ul><li>nested</li></ul></li></ul><ol><li>first</li></ol>`,
    );
    const items = [...container.querySelectorAll("li")];
    expect(items).toHaveLength(3);
    for (const li of items) {
        expect(li.querySelector(".list-label")).toBeNull();
        expect(li.textContent).not.toMatch(/•|1\./);
    }
});

test("a document with an error is drawn under DoenetViewer's banner", async () => {
    await open(`<p>Fine</p><bogus/>`);
    const viewer = container.querySelector(".doenet-viewer")!;
    const banner = viewer.children[1];
    expect(banner.textContent).toBe("This document contains errors!");
    expect(banner.querySelector("b")).not.toBeNull();
    expect(viewer.children[2].classList).toContain("doenet-document");

    await open(`<p>Fine</p>`);
    expect(container.textContent).not.toContain("contains errors");
});

test("a division is drawn as DoenetViewer draws it: its container, its heading, its content", async () => {
    await open(
        `<section name="s"><p>a</p></section>` +
            `<section name="t"><title>Hi</title><subsection name="u"><p>b</p></subsection></section>` +
            `<problem name="pr"><p>c</p></problem>`,
    );
    const s = container.querySelector("#s")!;
    expect(s.tagName).toBe("SECTION");
    expect(s.getAttribute("role")).toBeNull();
    const h = s.firstElementChild!;
    expect(h.tagName).toBe("H2");
    expect(h.id).toBe("s_title");
    expect(h.textContent).toBe("Section 1");
    expect(h.nextElementSibling?.classList).toContain("para");
    // A titled division is headed by its title alone.
    expect(container.querySelector("#t_title")?.textContent).toBe("Hi");
    // The title itself: a bare span with its id, as `DoenetViewer`'s.
    const titleSpan = container.querySelector("#t_title > span")!;
    expect(titleSpan.className).toBe("");
    expect(titleSpan.id).not.toBe("");
    expect(container.querySelector("#u_title")?.tagName).toBe("H3");
    expect(container.querySelector("#u_title")?.textContent).toBe(
        "Section 2.1",
    );
    expect(container.querySelector("#pr")?.tagName).toBe("ARTICLE");
    expect(container.querySelector("#pr_title")?.textContent).toBe("Problem 1");
});

test("a boxed or collapsible division is drawn as DoenetViewer draws it", async () => {
    await open(
        `<section name="b" boxed><title>Boxed</title><p>a</p></section>` +
            `<aside name="c"><p>b</p></aside>`,
    );
    const b = container.querySelector("#b")!;
    expect(b.tagName).toBe("SECTION");
    const box = b.firstElementChild!;
    expect(box.tagName).toBe("DIV");
    const headingBox = box.firstElementChild!;
    expect(headingBox.classList).toContain("section-heading-b");
    expect(headingBox.firstElementChild?.id).toBe("b_title");
    expect(headingBox.firstElementChild?.textContent).toBe("Boxed");
    expect(
        headingBox.nextElementSibling?.firstElementChild?.classList,
    ).toContain("para");
    // An aside is collapsible and starts closed.
    expect(container.querySelector("#c")?.tagName).toBe("ASIDE");
    const button = container.querySelector("#c_title > button")!;
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(button.textContent).toContain("Aside 1");
    expect(button.textContent).toContain("(click to open)");
    expect(container.querySelector("#c_content")).toBeNull();
});

test("a division shown as a list item hangs its number", async () => {
    await open(
        `<problems><problem name="a"><p>x</p></problem>` +
            `<problem name="b"><title>T</title><p>y</p></problem></problems>`,
    );
    const a = container.querySelector("#a")!;
    expect(a.querySelector("h1, h2, h3, h4, h5, h6")).toBeNull();
    expect(a.firstElementChild?.id).toBe("a-content-wrapper");
    const b = container.querySelector("#b")!;
    expect(b.firstElementChild?.id).toBe("b-heading-wrapper");
    expect(container.querySelector("#b_title")?.textContent).toBe("T");
    const styles = [...document.head.querySelectorAll("style")]
        .map((s) => s.textContent)
        .join("\n");
    expect(styles).toContain("#a::before");
    expect(styles).toContain("#b-heading-wrapper::before");
});

test("a block that leads a list item through a wrapper drops its top margin, and a pre has DoenetViewer's margins", async () => {
    await open(
        `<ol><li><div name="d"><p name="q">x</p></div></li><li><pre name="pin">a</pre></li></ol>` +
            `<p name="out">y</p><pre name="pout">b</pre>`,
    );
    const style = (id: string) =>
        (container.querySelector(`#${id}`) as HTMLElement).style;
    expect(style("d").marginTop).toBe("0px");
    expect(style("q").marginTop).toBe("0px");
    expect(style("out").marginTop).toBe("");
    expect(style("pin").margin).toBe("0px 0px 12px");
    expect(style("pout").margin).toBe("12px 0px");
});

test("includeAutoNumber and includeAutoName put the number and the name before a title", async () => {
    await open(
        `<section name="a" includeAutoNumber><title>A</title></section>` +
            `<section name="b" includeAutoName includeAutoNumber><title>B</title></section>`,
    );
    expect(container.querySelector("#a_title")?.textContent).toBe("1. A");
    expect(container.querySelector("#b_title")?.textContent).toBe(
        "Section 2: B",
    );
});

test("a lorem's paragraphs are paragraphs, each with its id, in a span with the lorem's, as DoenetViewer draws them", async () => {
    await open(
        `<section name="s"><lorem name="l" generateParagraphs="2"/></section>`,
    );
    const paragraphs = container.querySelectorAll(
        "#s > span#l > div.para[role=paragraph]",
    );
    expect(paragraphs).toHaveLength(2);
    expect([...paragraphs].map((p) => p.id)).toEqual(["l:1", "l:2"]);
    // The text is the paragraph's own, with no span inside.
    expect(paragraphs[0].children).toHaveLength(0);
    expect(paragraphs[0].textContent!.length).toBeGreaterThan(0);
    expect(container.querySelector("#s p")).toBeNull();
});
