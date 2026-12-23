import React from "react";
import { describe, expect, it } from "vitest";
import { toXml as xastToXml } from "xast-util-to-xml";
import { renderReactToXast } from "../src/utils/pretext/xast-reconciler";
import { Math } from "../src/renderers/pretext-xml/math";
import {
    DisplayMath,
    DisplayMathNumbered,
} from "../src/renderers/pretext-xml/display-math";

/** A math element as the core sends it, with `props`. */
function mathNode(name: string, props: Record<string, unknown>) {
    return { type: "element", name, children: [], data: { id: 1, props } };
}

function xml(element: React.ReactElement) {
    return xastToXml(renderReactToXast(element));
}

describe("a math the core sends no LaTeX for", () => {
    // A tag the cells core has no contract for yet (a `<derivative>`) is
    // sent with no props: it shows as missing, and the export goes on.
    it("is exported as the missing value", () => {
        const node = mathNode("derivative", {}) as any;
        expect(xml(<Math node={node} />)).toBe("<m>＿</m>");
    });

    it("is exported as the missing value in a display", () => {
        expect(xml(<DisplayMath node={mathNode("me", {}) as any} />)).toBe(
            '<md number="no">＿</md>',
        );
        expect(
            xml(<DisplayMathNumbered node={mathNode("md", {}) as any} />),
        ).toContain("＿");
    });

    it("keeps the LaTeX it is sent", () => {
        const node = mathNode("math", { latex: "x^{2}" }) as any;
        expect(xml(<Math node={node} />)).toBe("<m>x^{2}</m>");
    });
});
