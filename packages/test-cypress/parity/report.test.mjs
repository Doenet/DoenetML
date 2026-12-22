import { test } from "node:test";
import assert from "node:assert/strict";
import { randomDrawOnly } from "./report.mjs";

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
