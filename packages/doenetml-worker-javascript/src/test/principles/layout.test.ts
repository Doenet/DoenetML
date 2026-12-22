/**
 * How a side-by-side, an image and a video are laid out (`./layout.ts`),
 * on props written by hand in the form each core sends them.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";
import { describeCorrectness } from "./correctness";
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

    it("reads an image with no props as drawn with none", () => {
        expect(describeLayout(element("image", {}))).toEqual({
            width: undefined,
            source: null,
            shortDescription: "",
        });
    });

    it("is what renders reads of a side-by-side and an image", () => {
        const sbs = element("sideBySide", {
            widths: [50, 50],
            margins: [0, 0],
            vAligns: ["top", "top"],
            gapWidth: 0,
        });
        const image = element("image", {
            width: { isAbsolute: true, size: 255 },
            source: "a.png",
            shortDescription: "sd",
        });
        const flat = {
            type: "root",
            children: [],
            elements: [sbs, image],
        } as unknown as HeadlessFlatDast;
        expect(describeCorrectness(flat, sbs)).toEqual({
            kind: "sideBySide",
            widths: [50, 50],
            margins: [0, 0],
            valigns: ["top", "top"],
            gapWidth: 0,
        });
        expect(describeCorrectness(flat, image)).toEqual({
            kind: "image",
            description: "",
            width: "255px",
            source: "a.png",
            shortDescription: "sd",
        });
    });
});
