/**
 * Names that go on from a graph to what is drawn in it (`./drawnPaths.ts`),
 * on both cores: what is counted, a drag and a click of what has no name,
 * and what a name that reaches nothing says.
 */
import { describe, expect, it, vi } from "vitest";
import { CORES, type CoreName } from "../utils/headless-cores";
import { drawnPathParts } from "./drawnPaths";
import { runCase, type RunnableCase } from "./runCase";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

async function failures(c: RunnableCase, core: CoreName): Promise<string> {
    return (await runCase(c, core)).join("\n");
}

describe("the form of a path to what a graph draws", () => {
    it("is a graph, a kind and a place from 1", () => {
        expect(drawnPathParts("P")).toBeNull();
        expect(drawnPathParts("r[2].P")).toBeNull();
        expect(drawnPathParts("s.g[1]/lineSegment[12]")).toEqual({
            graph: "s.g[1]",
            kind: "lineSegment",
            place: 12,
        });
    });
    it.each(["g/point", "g/point[0]", "g/[1]", "/point[1]", "g/a[1]/b[1]"])(
        "%s is refused",
        (name) => {
            expect(() => drawnPathParts(name)).toThrow(/is not a path to/);
        },
    );
});

const SCENE = `
<graph name="g">
  <point name="A">(1,2)</point>
  <point hide>(9,9)</point>
  <polygon vertices="(0,0) (1,0) (0,1)"/>
  $B
  <text>t</text>
</graph>
<setup><point name="B">(3,4)</point></setup>
<p name="p">$B</p>`;

describe.each(CORES)("what a graph draws, by its place (%s)", (core) => {
    it("counts each of that kind drawn, named or not, and nothing hidden", async () => {
        const c: RunnableCase = {
            doenetML: SCENE,
            expect: {
                renders: {
                    "g/point[1]": { coords: [1, 2] },
                    "g/point[2]": { coords: [3, 4] },
                    "g/polygon[1]": { kind: "polygon" },
                },
            },
        };
        expect(await failures(c, core)).toBe("");
        expect(
            await failures(
                {
                    ...c,
                    expect: { renders: { "g/point[2]": { coords: [9, 9] } } },
                },
                core,
            ),
        ).toContain("renders g/point[2]: coords is [3,4], expected [9,9]");
    });

    it("says how many there are for a place past the last", async () => {
        const got = await failures(
            {
                doenetML: SCENE,
                expect: {
                    renders: { "g/point[3]": {}, "p/point[1]": {} },
                    showsOf: [{ name: "x/point[1]", shows: "" }],
                },
            },
            core,
        );
        expect(got).toContain(
            'renders g/point[3]: "g" draws 2 of kind point (it draws point, polygon, point, text)',
        );
        expect(got).toContain('renders p/point[1]: "p" is drawn as a p');
        expect(got).toMatch(/showsOf x\/point\[1\]: "x" does not resolve/);
    });

    it("drags what a bare reference draws, and what a button adds", async () => {
        const drag = (claimed: number[]): RunnableCase => ({
            doenetML: `${SCENE}<graph name="h"/><callAction name="add" target="$h" actionName="addChildren"><point>(1,1)</point></callAction>`,
            expect: {},
            steps: [
                {
                    do: "drag",
                    name: "g/point[2]",
                    to: [5, 6],
                    expect: { showsOf: [{ name: "p", shows: "(5,6)" }] },
                },
                { do: "click", name: "add", expect: {} },
                {
                    do: "drag",
                    name: "h/point[1]",
                    to: [2, 3],
                    expect: { renders: { "h/point[1]": { coords: claimed } } },
                },
            ],
        });
        expect(await failures(drag([2, 3]), core)).toBe("");
        expect(await failures(drag([1, 1]), core)).toContain(
            "after step 3 (drag): renders h/point[1]: coords is [2,3], expected [1,1]",
        );
    });

    it("clicks one, and fails a step on one that isn't there", async () => {
        const click = (name: string): RunnableCase => ({
            doenetML: `<graph name="g">$P</graph><setup><point name="P">(1,2)</point><number name="n">1</number></setup><updateValue triggerWhenObjectsClicked="$P" target="$n" newValue="2" name="u"/><p name="p">$n</p>`,
            expect: { showsOf: [{ name: "p", shows: "1" }] },
            steps: [
                {
                    do: "click",
                    name,
                    expect: { showsOf: [{ name: "p", shows: "2" }] },
                },
            ],
        });
        expect(await failures(click("g/point[1]"), core)).toBe("");
        expect(await failures(click("g/point[2]"), core)).toContain(
            '"g/point[2]": "g" draws 1 of kind point',
        );
    });
});

describe("an entry of a list in a graph", () => {
    const c: RunnableCase = {
        doenetML: `<graph name="g"><list type="point" name="l">(1,2) (3,4)</list></graph><p name="p">$l</p>`,
        expect: { renders: { "g/point[2]": { coords: [3, 4] } } },
        steps: [
            {
                do: "drag",
                name: "g/point[2]",
                to: [5, 6],
                expect: { showsOf: [{ name: "p", shows: "(1,2), (5,6)" }] },
            },
        ],
    };
    it("is read, and dragged on the cells core", async () => {
        expect(await failures(c, "cells")).toBe("");
    });
    // The JavaScript core's headless adapter takes no action on one (#3316).
    it("is read, and refused a drag on the JavaScript core", async () => {
        expect(await failures(c, "js")).toMatch(
            /^after step 1 \(drag\): .*No component with index/,
        );
    });
});
