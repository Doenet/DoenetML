/**
 * The descriptions of a division, a solution and a hint
 * (`./divisions.ts`), on flat DAST written by hand in the form each core
 * sends it, as the probe of both cores recorded it. The cases run them on
 * both cores' own flat DAST.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDast } from "@doenet/utils";
import { describeCorrectness } from "./correctness";

/** A flat DAST of `elements`, each `[name, props, children ids]`, the
 * first at the root; ids are places in the list. */
function dast(
    elements: [string, Record<string, unknown>, (number | string)[]?][],
): HeadlessFlatDast {
    return {
        type: "root",
        children: [{ id: 0, annotation: "original" }],
        elements: elements.map(([name, props, children], id) => ({
            type: "element",
            name,
            attributes: {},
            children: (children ?? []).map((c) =>
                typeof c === "string" ? c : { id: c, annotation: "original" },
            ),
            data: { id, props },
        })),
    } as unknown as HeadlessFlatDast;
}

function described(d: HeadlessFlatDast, id: number) {
    return describeCorrectness(d, (d.elements as any)[id]);
}

describe("a division", () => {
    it("is headed by its label, its number and its title, in the prototype's form", () => {
        // The cells core: the word and the number apart, and a titled
        // division's prefix before its title.
        const cells = dast([
            [
                "division",
                {
                    divisionType: "subsection",
                    divisionDepth: 2,
                    xrefLabel: { label: "Section" },
                    codeNumber: "1.1",
                    titlePrefix: "Section 1.1. ",
                    title: 1,
                    boxed: true,
                    collapsible: false,
                    open: true,
                },
                [2],
            ],
            ["title", {}, ["Sub"]],
            ["p", {}, ["x"]],
        ]);
        expect(described(cells, 0)).toMatchObject({
            kind: "division",
            division: "subsection",
            heading: "Section 1.1. Sub",
            depth: 2,
            boxed: true,
            collapsible: false,
            open: true,
        });
        // The JavaScript core: the whole prefix in the label, no number.
        const js = dast([
            [
                "division",
                {
                    divisionType: "section",
                    level: 1,
                    divisionDepth: 1,
                    xrefLabel: { label: "Section 2" },
                    codeNumber: "",
                    title: null,
                    collapsible: true,
                    open: false,
                },
            ],
        ]);
        expect(described(js, 0)).toMatchObject({
            heading: "Section 2",
            depth: 1,
            // Collapsible, so drawn in a box.
            boxed: true,
            collapsible: true,
            open: false,
        });
    });

    it("reads a division the JavaScript core sends in its own form: a list item by its marker, another by its prefix and title", () => {
        const part = dast([
            [
                "part",
                {
                    isListItem: true,
                    sectionNumber: "2",
                    title: "Part 2",
                    titleChildName: 1,
                    level: 2,
                },
            ],
            ["title", {}, ["Pa"]],
        ]);
        expect(described(part, 0)).toMatchObject({
            division: "part",
            heading: "2. Pa",
            depth: 2,
        });
        const untitledPart = dast([
            [
                "part",
                {
                    isListItem: true,
                    sectionNumber: "1",
                    title: "Part 1",
                    titlePrefix: "Part 1",
                },
            ],
        ]);
        expect(described(untitledPart, 0)).toMatchObject({ heading: "1." });
        const definition = dast([
            [
                "definition",
                {
                    titlePrefix: "Definition 3: ",
                    titleChildName: 1,
                    title: "D",
                },
            ],
            ["title", {}, ["D"]],
        ]);
        expect(described(definition, 0)).toMatchObject({
            heading: "Definition 3: D",
        });
        const untitled = dast([["problems", { title: "Problems" }]]);
        expect(described(untitled, 0)).toMatchObject({ heading: "Problems" });
    });
});

describe("a division drawn as a list item or in a box", () => {
    it("reads a JavaScript-core list item by its marker, though sent in the prototype's form", () => {
        const d = dast([
            [
                "division",
                {
                    isListItem: true,
                    sectionNumber: "1",
                    xrefLabel: { label: "" },
                    codeNumber: "",
                    title: 1,
                    titleChildName: 1,
                    titlePrefix: "",
                },
            ],
            ["title", {}, ["A"]],
        ]);
        expect(described(d, 0)).toMatchObject({ heading: "1. A" });
    });

    it("draws a collapsible division in a box, and one that isn't collapsible open", () => {
        const d = dast([
            ["division", { collapsible: true, boxed: false, open: false }],
            ["division", { collapsible: false, open: false }],
        ]);
        expect(described(d, 0)).toMatchObject({ boxed: true, open: false });
        expect(described(d, 1)).toMatchObject({ boxed: false, open: true });
    });
});

describe("a solution and a hint", () => {
    it("are headed by the solution's name, and the hint's title or else Hint", () => {
        const solution = dast([
            ["solution", { sectionName: "Solution", open: false }],
        ]);
        expect(described(solution, 0)).toEqual({
            kind: "solution",
            heading: "Solution",
            open: false,
        });
        // A given answer is one, which the JavaScript core sends by its name.
        const givenAnswer = dast([
            ["givenAnswer", { sectionName: "Answer", open: true }],
        ]);
        expect(described(givenAnswer, 0)).toEqual({
            kind: "solution",
            heading: "Answer",
            open: true,
        });
        // The cells core names the title by its id; the JavaScript core
        // sends its text.
        const cellsHint = dast([
            ["hint", { open: true, title: 1 }, [1]],
            ["title", {}, ["Try"]],
        ]);
        expect(described(cellsHint, 0)).toEqual({
            kind: "hint",
            heading: "Try",
            open: true,
        });
        const jsHint = dast([["hint", { open: false, title: "Try" }]]);
        expect(described(jsHint, 0)).toMatchObject({ heading: "Try" });
        const untitled = dast([["hint", { open: false }]]);
        expect(described(untitled, 0)).toMatchObject({ heading: "Hint" });
    });
});
