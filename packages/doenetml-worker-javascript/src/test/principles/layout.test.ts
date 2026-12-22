/**
 * How a side-by-side, an image and a video are laid out (`./layout.ts`),
 * on props written by hand in the form each core sends them.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDastElement } from "@doenet/utils";
import { describeLayout } from "./layout";

function element(name: string, props: Record<string, unknown>) {
    return {
        type: "element",
        name,
        attributes: {},
        children: [],
        data: { id: 0, props },
    } as unknown as HeadlessFlatDastElement;
}

describe("layout", () => {
    it("reads a side-by-side's alignment as either core sends it", () => {
        const common = { widths: [30, 50], margins: [5, 5], gapWidth: 0 };
        expect(
            describeLayout(
                element("sideBySide", {
                    ...common,
                    vAligns: ["top", "middle"],
                }),
            ),
        ).toEqual({ ...common, valigns: ["top", "middle"] });
        expect(
            describeLayout(
                element("sideBySide", {
                    ...common,
                    valigns: ["bottom", "top"],
                }),
            ),
        ).toMatchObject({ valigns: ["bottom", "top"] });
    });

    it("reads an image's width as a CSS length, and a video's youtube", () => {
        expect(
            describeLayout(
                element("image", {
                    width: { isAbsolute: true, size: 425 },
                    source: "a.png",
                    shortDescription: "sd",
                }),
            ),
        ).toEqual({ width: "425px", source: "a.png", shortDescription: "sd" });
        expect(
            describeLayout(
                element("video", {
                    width: { isAbsolute: false, size: 50 },
                    youtube: "abc",
                }),
            ),
        ).toEqual({
            width: "50%",
            source: null,
            youtube: "abc",
            shortDescription: "",
        });
        expect(describeLayout(element("p", {}))).toBeNull();
    });
});
