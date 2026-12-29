// Unit cases for the comparator: `node --test parity/` (npm run parity:test).
import test from "node:test";
import assert from "node:assert/strict";
import { styleDiff } from "./compare.mjs";

test("a list style off a list item is no difference", () => {
    // the span inside a hint's summary inherits the summary's list style
    const span = { display: "inline", "list-style-type": "disc" };
    assert.equal(styleDiff(span, { ...span, "list-style-type": "none" }), null);
});

test("a list style on a list item is a difference", () => {
    const li = { display: "list-item", "list-style-type": "disc" };
    assert.deepEqual(styleDiff(li, { ...li, "list-style-type": "decimal" }), {
        "list-style-type": ["disc", "decimal"],
    });
    // and when either side is one
    assert.deepEqual(
        styleDiff(li, { display: "block", "list-style-type": "none" }),
        {
            display: ["list-item", "block"],
            "list-style-type": ["disc", "none"],
        },
    );
});

import { compareRenders } from "./compare.mjs";
import { PNG } from "pngjs";

const PIXEL = PNG.sync.write(new PNG({ width: 1, height: 1 }));

/** A render of nodes `[comp, sig, text, parent, depth, style]`. */
function render(rows) {
    return {
        png: PIXEL,
        nodes: rows.map(([comp, sig, text, p, d, style]) => ({
            comp,
            sig,
            text,
            p,
            d,
            rect: [0, 0, 1, 1],
            style: { display: "inline", ...style },
        })),
    };
}

test("a pair in different contexts doesn't carry the context's styles", () => {
    // the JS viewer draws "yes" in a title; the prototype draws its one
    // "yes" in an em, so the two spans pair across contexts
    const js = render([
        ["document", "div.doenet-document", "", -1, 0, {}],
        ["title", "span", "", 0, 1, { "font-size": "24px" }],
        ["text", "span", "yes", 1, 2, { "font-size": "24px" }],
    ]);
    const proto = render([
        ["document", "div.doenet-document", "", -1, 0, {}],
        ["em", "em", "", 0, 1, { "font-style": "italic" }],
        ["text", "span", "yes", 1, 2, { "font-style": "italic" }],
    ]);
    const { styles } = compareRenders(js, proto);
    assert.deepEqual(
        styles.filter((s) => s.comp === "text"),
        [],
    );
});

test("a pair in the same context keeps its own style difference", () => {
    const js = render([
        ["document", "div.doenet-document", "", -1, 0, {}],
        ["em", "em", "", 0, 1, {}],
        ["text", "span", "yes", 1, 2, { "font-size": "24px" }],
    ]);
    const proto = render([
        ["document", "div.doenet-document", "", -1, 0, {}],
        ["em", "em", "", 0, 1, {}],
        ["text", "span", "yes", 1, 2, { "font-size": "16px" }],
    ]);
    const { styles } = compareRenders(js, proto);
    assert.deepEqual(
        styles
            .filter((s) => s.comp === "text")
            .map((s) => [s.prop, s.old, s.new]),
        [["font-size", "24px", "16px"]],
    );
});

test("what an input's label holds is the label's on both sides", () => {
    // the JS viewer credits an <m> in the label to `m`; the prototype's
    // core sends the label as text, so it credits all of it to the input
    const rows = (inner) => [
        ["document", "div.doenet-document", "", -1, 0, {}],
        ["mathInput", "span", "", 0, 1, {}],
        ["mathInput", "label[for=→textarea]", "", 1, 2, {}],
        [inner[0], "span", "Enter :", 2, 3, {}],
        [inner[1], "span", "", 3, 4, {}],
        [inner[1], "math", "x", 4, 5, {}],
    ];
    const { dom, styles } = compareRenders(
        render(rows(["label", "m"])),
        render(rows(["mathInput", "mathInput"])),
    );
    assert.deepEqual(dom, []);
    assert.deepEqual(styles, []);
});

test("a term the cells view draws as an alert is no difference", () => {
    const rows = (comp) => [
        ["document", "div.doenet-document", "", -1, 0, {}],
        ["p", "div.para[role=paragraph]", "", 0, 1, {}],
        [comp, "strong", "word", 1, 2, {}],
    ];
    const { dom } = compareRenders(render(rows("term")), render(rows("alert")));
    assert.deepEqual(dom, []);
});

test("a choice's own label is not an input's label", () => {
    // the prototype draws a choice as `label.radio-container > span "a"`;
    // the span is the choice's, as in the JS viewer
    // (with an input's label elsewhere, both renders use `label`)
    const inputLabel = (k) => [
        ["mathInput", "label[for=→textarea]", "", 0, 1, {}],
        ["label", "span", "x", k, 2, {}],
    ];
    const js = render([
        ["document", "div.doenet-document", "", -1, 0, {}],
        ...inputLabel(1),
        ["choiceInput", "div", "", 0, 1, {}],
        ["choice", "span", "a", 3, 2, {}],
    ]);
    const proto = render([
        ["document", "div.doenet-document", "", -1, 0, {}],
        ...inputLabel(1),
        ["choiceInput", "div", "", 0, 1, {}],
        ["choiceInput", "label.radio-container", "", 3, 2, {}],
        ["choice", "span", "a", 4, 3, {}],
    ]);
    const { dom } = compareRenders(js, proto);
    assert.deepEqual(
        dom.filter((d) => d.comp !== "choiceInput"),
        [],
    );
});

test("a label its host draws in the prototype is the label's", () => {
    // a choiceInput's label: the JS viewer's `label` renderer draws the
    // span, the prototype's choiceInput draws the same span
    const rows = (comp) => [
        ["document", "div.doenet-document", "", -1, 0, {}],
        ["choiceInput", "div", "", 0, 1, {}],
        [comp, "span", "Pick one", 1, 2, {}],
        ["choiceInput", "ul", "", 1, 2, {}],
    ];
    const { dom } = compareRenders(
        render(rows("label")),
        render(rows("choiceInput")),
    );
    assert.deepEqual(dom, []);
});

test("an answer's list input is a mathInput on both sides", () => {
    // a plain mathInput on both sides too, so the second pass, which pairs
    // only a name the other render never uses, can't hide the difference
    const rows = (comp) => [
        ["document", "div.doenet-document", "", -1, 0, {}],
        ["mathInput", "span", "", 0, 1, {}],
        ["mathInput", "div.mathInputWrapper", "", 1, 2, {}],
        ["answer", "span", "", 0, 1, {}],
        [comp, "span", "", 3, 2, {}],
        [comp, "div.mathInputWrapper", "", 4, 3, {}],
    ];
    const { dom } = compareRenders(
        render(rows("_mathListInput")),
        render(rows("mathInput")),
    );
    assert.deepEqual(dom, []);
});

test("an error box alone is the same with errors masked", async () => {
    const { maskedSame } = await import("./report.mjs");
    const doc = (dom, styles = []) => ({ visible: true, dom, styles });
    const box = [
        {
            side: "new",
            comp: "p",
            line: 'div ": attribute x is not supported"',
        },
        { side: "new", comp: "p", line: 'b "Error"' },
        { side: "new", comp: "p", line: "br" },
        { side: "new", comp: "_error", line: "div" },
    ];
    assert.equal(maskedSame(doc(box)), true);
    assert.equal(
        maskedSame(doc([...box, { side: "old", comp: "p", line: 'span "a"' }])),
        false,
    );
    assert.equal(
        maskedSame(
            doc(box, [
                { comp: "p", sig: "span", prop: "color", old: "a", new: "b" },
            ]),
        ),
        false,
    );
    // no visible difference is the same, masked or not
    assert.equal(
        maskedSame({
            visible: false,
            dom: [{ side: "old", comp: "p", line: "span" }],
            styles: [],
        }),
        true,
    );
});

test("a cascade's message is a paragraph on both sides", () => {
    const rows = (comp) => [
        ["document", "div.doenet-document", "", -1, 0, {}],
        ["p", "div.para[role=paragraph]", "a", 0, 1, {}],
        [comp, "div.para[role=paragraph]", "b", 0, 1, {}],
    ];
    const { dom } = compareRenders(
        render(rows("cascadeMessage")),
        render(rows("p")),
    );
    assert.deepEqual(dom, []);
});

test("a nested document's root class is no difference", () => {
    // a code editor's preview: the JS viewer's nested root is a bare div,
    // the prototype's carries `doenet-document`, as at the page root
    const rows = (inner) => [
        ["document", "div.doenet-document", "", -1, 0, {}],
        ["codeEditor", "div.code-editor", "", 0, 1, {}],
        ["codeEditor", inner, "", 1, 2, {}],
        ["p", "div.para[role=paragraph]", "a", 2, 3, {}],
    ];
    const { dom } = compareRenders(
        render(rows("div")),
        render(rows("div.doenet-document")),
    );
    assert.deepEqual(dom, []);
});

test("a cascade is one renderer: JS's cascade and the cells view's div", async () => {
    const { canonicalComp } = await import("./compare.mjs");
    assert.equal(canonicalComp("cascade"), "div");
    assert.equal(canonicalComp("cascadeMessage"), "p");
});
