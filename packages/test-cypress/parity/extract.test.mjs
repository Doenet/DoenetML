// The extractor runs in the page; here it runs in jsdom, with React fibers
// faked as the properties React leaves on its elements.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { JSDOM } from "jsdom";

const source = fs.readFileSync(
    new URL("./extract.js", import.meta.url),
    "utf8",
);

function extractIn(html, setup = () => {}, opts = {}) {
    const dom = new JSDOM(
        `<!DOCTYPE html><body><div id="root"><div><header></header>${html}</div></div></body>`,
        { runScripts: "outside-only" },
    );
    const w = dom.window;
    setup(w.document);
    const fn = w.eval(
        `(${source.replace(/^[\s\S]*?(function extractDocument)/, "$1")})`,
    );
    return fn(opts).nodes;
}
const fiber = (el, props) => {
    el["__reactFiber$test"] = { memoizedProps: props, return: null, key: null };
};

test("a JSXGraph label the board hides is not drawn", () => {
    const nodes = extractIn(
        `<div class="jxgbox"><div class="JXGtext">A</div><div class="JXGtext" style="display: none">B</div><div class="JXGtext" style="visibility: hidden">C</div><div style="display: none"><div class="JXGtext">D</div></div></div>`,
    );
    assert.deepEqual(
        [...nodes].filter((n) => n.sig === "jxg-label").map((n) => n.text),
        ["A"],
    );
});

test("the cells core's tabular with a grid of cells is a spreadsheet", () => {
    const nodes = extractIn(
        `<div id="s"><table><tbody><tr><td>1</td></tr></tbody></table></div><div id="t"><table><tbody><tr><td>2</td></tr></tbody></table></div>`,
        (doc) => {
            fiber(doc.getElementById("s"), {
                node: {
                    type: "element",
                    name: "tabular",
                    data: { props: { cells: [["1"]] } },
                },
            });
            fiber(doc.getElementById("t"), {
                node: { type: "element", name: "tabular", data: { props: {} } },
            });
        },
    );
    const comp = (text) => nodes.find((n) => n.text === text)?.comp;
    assert.equal(comp("1"), "spreadsheet");
    assert.equal(comp("2"), "tabular");
});

test("the prototype's span around a list in text is unwrapped, as the JavaScript viewer's", () => {
    const nodes = extractIn(
        `<p id="p"><span id="nl"><span id="nl:1">1</span>, <span id="nl:2">2</span></span></p>`,
        (doc) => {
            fiber(doc.getElementById("p"), {
                node: { type: "element", name: "p", data: { props: {} } },
            });
            // a host fiber whose component (its return) drew the view's span
            doc.getElementById("nl")["__reactFiber$test"] = {
                type: "span",
                key: null,
                memoizedProps: { id: "nl" },
                return: {
                    type: () => null,
                    memoizedProps: {
                        node: {
                            type: "element",
                            name: "span",
                            children: [{ id: 3 }, ", ", { id: 4 }],
                            data: { props: {} },
                        },
                    },
                    return: null,
                },
            };
            for (const id of ["nl:1", "nl:2"]) {
                fiber(doc.getElementById(id), {
                    node: {
                        type: "element",
                        name: "number",
                        data: { props: {} },
                    },
                });
            }
        },
        { unwrapComposites: true },
    );
    assert.deepEqual(
        [...nodes].map((n) => `${n.sig} ${n.comp} ${n.text}`),
        ["p p ,", "span number 1", "span number 2"],
    );
});

test("an author's own span in the prototype is kept", () => {
    const nodes = extractIn(
        `<section id="s"><span id="_id_6">One more</span></section>`,
        (doc) => {
            fiber(doc.getElementById("s"), {
                node: { type: "element", name: "section", data: { props: {} } },
            });
            doc.getElementById("_id_6")["__reactFiber$test"] = {
                type: "span",
                key: null,
                memoizedProps: { id: "_id_6" },
                return: {
                    type: () => null,
                    memoizedProps: {
                        node: {
                            type: "element",
                            name: "span",
                            children: ["One more"],
                            data: { props: {} },
                        },
                    },
                    return: null,
                },
            };
        },
        { unwrapComposites: true },
    );
    assert.deepEqual(
        [...nodes].map((n) => `${n.sig} ${n.text}`),
        ["section ", "span One more"],
    );
});

test("the view's marked wrapper is unwrapped whatever its id", () => {
    const nodes = extractIn(
        `<p id="p"><span id="_id_2">a</span></p>`,
        (doc) => {
            fiber(doc.getElementById("p"), {
                node: { type: "element", name: "p", data: { props: {} } },
            });
            doc.getElementById("_id_2")["__reactFiber$test"] = {
                type: "span",
                key: null,
                memoizedProps: { id: "_id_2" },
                return: {
                    type: () => null,
                    memoizedProps: {
                        node: {
                            type: "element",
                            name: "span",
                            children: ["a"],
                            data: { props: { wraps: "group" } },
                        },
                    },
                    return: null,
                },
            };
        },
        { unwrapComposites: true },
    );
    assert.deepEqual(
        [...nodes].map((n) => `${n.sig} ${n.text}`),
        ["p a"],
    );
});
