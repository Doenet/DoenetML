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
