import { test } from "node:test";
import assert from "node:assert/strict";
import { randomDrawOnly, anonWrapperOnly } from "./report.mjs";

const doc = (dom, extra = {}) => ({
    random: true,
    visible: true,
    dom,
    styles: [],
    pixel: { comps: {} },
    ...extra,
});
const line = (side, l, comp = "number") => ({ side, comp, line: l });

test("a different value in the same element is an accepted random draw", () => {
    assert.equal(
        randomDrawOnly(doc([line("old", 'span "8"'), line("new", 'span "3"')])),
        true,
    );
});

test("not a draw: no random content, an element on one side only, or a style", () => {
    const pair = [line("old", 'span "8"'), line("new", 'span "3"')];
    assert.equal(randomDrawOnly(doc(pair, { random: false })), false);
    assert.equal(randomDrawOnly(doc([line("new", 'span "3"')])), false);
    assert.equal(
        randomDrawOnly(doc([line("old", 'span "8"'), line("new", 'math "3"')])),
        false,
    );
    assert.equal(
        randomDrawOnly(
            doc(pair, {
                styles: [{ comp: "number", sig: "span", prop: "color" }],
            }),
        ),
        false,
    );
});

test("an error box alone doesn't make a draw, and a document already the same isn't one", () => {
    assert.equal(randomDrawOnly(doc([line("new", 'b "Error"', "p")])), false);
    assert.equal(randomDrawOnly(doc([], { visible: false })), false);
});

test("JS-only bare spans with the same text are an accepted anonymous wrapper", () => {
    const w = (dom, extra = {}) =>
        doc(dom, { random: false, textSame: true, ...extra });
    assert.equal(
        anonWrapperOnly(
            w([line("old", "span", "text"), line("old", 'span "a"', "text")]),
        ),
        true,
    );
    assert.equal(
        anonWrapperOnly(w([line("old", "span")], { textSame: false })),
        false,
    );
    assert.equal(anonWrapperOnly(w([line("new", "span")])), false);
    assert.equal(anonWrapperOnly(w([line("old", "span[tabindex=0]")])), false);
    assert.equal(
        anonWrapperOnly(w([line("old", "span"), line("old", "td")])),
        false,
    );
});
