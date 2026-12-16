/**
 * The descriptions of what a graph draws (`./graphics.ts`), on props
 * written by hand in the form each core sends them, and how a `renders`
 * check compares one. The cases run them on both cores' own flat DAST.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDastElement } from "@doenet/utils";
import {
    describe as describeDrawn,
    describePoint,
    kindOf,
    rendersDifferences,
} from "./graphics";

const style1 = {
    markerColor: "#1f5dff",
    markerColorDarkMode: "#648FFF",
    markerStyle: "circle",
    markerSize: 5,
    markerFilled: true,
    markerOpacity: 0.7,
};

describe("describePoint", () => {
    it("describes a point from the JavaScript core's props", () => {
        expect(
            describePoint({
                x: { math_object: "1" },
                y: { math_object: "2" },
                labelForGraph: "\\(\\alpha\\)",
                labelHasLatex: true,
                labelPosition: "lowerleft",
                movable: false,
                draggable: true,
                selectedStyle: style1,
                labelTextStyle: {
                    textColor: "#2963FF",
                    textColorDarkMode: "#92B4FF",
                },
            }),
        ).toEqual({
            kind: "point",
            coords: [1, 2],
            label: "\\(\\alpha\\)",
            labelHasLatex: true,
            labelPosition: "lowerleft",
            movable: false,
            style: {
                markerColor: "#1f5dff",
                markerColorDarkMode: "#648FFF",
                markerStyle: "circle",
                markerSize: 5,
                filled: true,
                markerOpacity: 0.7,
                labelColor: "#2963FF",
                labelColorDarkMode: "#92B4FF",
            },
        });
    });

    it("draws the label in the marker's color with applyStyleToLabel, and no label color without a label", () => {
        const labeled = describePoint({
            x: { math_object: "1" },
            labelForGraph: "A",
            applyStyleToLabel: true,
            selectedStyle: style1,
        });
        expect(labeled.style.labelColor).toBe("#1f5dff");
        expect(labeled.style.labelColorDarkMode).toBe("#648FFF");
        const unlabeled = describePoint({
            x: { math_object: "1" },
            selectedStyle: style1,
        });
        expect("labelColor" in unlabeled.style).toBe(false);
    });

    it("draws a point open when markerFilled is false, when it is open, and for a cross", () => {
        for (const props of [
            { selectedStyle: { ...style1, markerFilled: false } },
            { open: true, selectedStyle: style1 },
            { selectedStyle: { ...style1, markerStyle: "cross" } },
        ]) {
            expect(describePoint(props).style.filled).toBe(false);
        }
        // An endpoint's `open` decides over markerFilled.
        expect(
            describePoint({
                open: false,
                selectedStyle: { ...style1, markerFilled: false },
            }).style.filled,
        ).toBe(true);
    });

    it("describes a point from the cells core's props: defaults where it sends one only when it differs, nothing it doesn't send", () => {
        expect(
            describePoint({
                x: { math_object: "1" },
                y: { math_object: "NaN" },
            }),
        ).toEqual({
            kind: "point",
            coords: [1, null],
            label: "",
            labelHasLatex: false,
            labelPosition: "upperright",
            movable: true,
            style: {},
        });
        // `draggable: false` is what its renderer reads as not movable.
        expect(
            describePoint({ x: { math_object: "1" }, draggable: false })
                .movable,
        ).toBe(false);
    });
});

describe("kindOf", () => {
    function element(name: string): HeadlessFlatDastElement {
        return {
            type: "element",
            name,
            attributes: {},
            children: [],
            data: {
                id: 1,
                props: { x: { math_object: "3" }, y: { math_object: "4" } },
            },
        };
    }

    it("is a point for what the point's renderer draws, whatever a core names it", () => {
        for (const name of ["point", "endpoint", "equilibriumPoint"]) {
            expect(kindOf(element(name))).toBe("point");
            expect(describeDrawn(element(name))).toMatchObject({
                kind: "point",
                coords: [3, 4],
            });
        }
    });

    it("is the element's name for anything else", () => {
        expect(kindOf(element("circle"))).toBe("circle");
        expect(describeDrawn(element("curve"))).toEqual({ kind: "curve" });
    });
});

describe("rendersDifferences", () => {
    const point = describePoint({
        x: { math_object: "1" },
        y: { math_object: "2" },
        labelForGraph: "A",
        movable: true,
        selectedStyle: style1,
    });

    it("compares only the fields named", () => {
        expect(rendersDifferences({ coords: [1, 2] }, point)).toEqual([]);
        expect(
            rendersDifferences(
                { kind: "point", label: "A", movable: true },
                point,
            ),
        ).toEqual([]);
    });

    it("says which field differs", () => {
        expect(
            rendersDifferences(
                { coords: [3, 2], style: { markerStyle: "square" } },
                point,
            ),
        ).toEqual([
            "coords is [1,2], expected [3,2]",
            'style.markerStyle is "circle", expected "square"',
        ]);
    });

    it("compares a color without case, and says when a field isn't sent", () => {
        expect(
            rendersDifferences({ style: { markerColor: "#1F5DFF" } }, point),
        ).toEqual([]);
        expect(
            rendersDifferences(
                { style: { markerColor: "#1f5dff" } },
                describePoint({ x: { math_object: "1" } }),
            ),
        ).toEqual(['style.markerColor is not sent, expected "#1f5dff"']);
    });

    it("says what a component with no description yet is drawn as", () => {
        expect(
            rendersDifferences(
                { kind: "point", coords: [0, 0] },
                { kind: "circle" },
            ),
        ).toEqual([
            "it is drawn as a circle, expected a point",
            "it is drawn as a circle, which has no description yet: no coords to check",
        ]);
    });
});
