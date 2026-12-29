// @vitest-environment jsdom
/**
 * A `<stack>` that leads a list item, itself or through a side-by-side's
 * panel (the view's `renderInlineForListItem`), has no top margin, as
 * `DoenetViewer`'s `containerBlock.tsx` draws it (CORE-REQUESTS row 251).
 */
import React from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { Stack } from "../src/renderers/doenet/stack";

function render(props: object) {
    const node = {
        type: "element",
        name: "stack",
        children: [],
        data: { id: 1, props },
    } as any;
    return renderToString(
        <Stack node={node} htmlId="s" ancestors="" annotation="original">
            <p>x</p>
        </Stack>,
    );
}

describe("a stack", () => {
    it("that leads a list item has no top margin", () => {
        expect(render({ renderInlineForListItem: true })).toBe(
            '<div id="s" style="margin-top:0"><p>x</p></div>',
        );
    });

    it("that doesn't is a plain block", () => {
        expect(render({})).toBe('<div id="s"><p>x</p></div>');
    });
});
