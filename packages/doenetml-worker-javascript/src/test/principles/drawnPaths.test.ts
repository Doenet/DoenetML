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

    it("counts what is in a group, a repeat, a chosen case, a list and a stickyGroup one by one, by the kinds shows lists", async () => {
        const at = (x: number) => ({ coords: [x, 0] });
        const c: RunnableCase = {
            doenetML: `
<graph name="g">
  <shortDescription>s</shortDescription><description>d</description>
  <group><point>(1,0)</point><line name="k"/></group>
  <repeatForSequence length="2" valueName="i"><point>($i+1,0)</point><line/></repeatForSequence>
  <conditionalContent><case condition="false"><point>(9,9)</point></case><else><point>(4,0)</point></else></conditionalContent>
  <list type="point">(5,0) <list type="point">(6,0) <point hide>(9,9)</point> (7,0)</list></list>
  <stickyGroup><point>(8,0)</point></stickyGroup>
  <endpoint>(9,0)</endpoint><function>x</function><curve>(t,t^2)</curve><polyline vertices="(0,0) (1,1)"/>
  <circle radius="1" bogus="1"/>
</graph>
<graph name="e" extend="$g"><point>(10,0)</point></graph>
<repeatForSequence name="r" length="2" valueName="i"><graph name="h"><point>($i,0)</point></graph></repeatForSequence>
<graph name="o"><point>(1,0)</point><graph name="in"><point>(2,0)</point></graph></graph>
<graph name="hid" hide><point/></graph>`,
            expect: {
                diagnostics: [{ level: "error", marks: 'bogus="1"' }],
                renders: {
                    ...Object.fromEntries(
                        [1, 2, 3, 4, 5, 6, 7, 8, 9].map((x) => [
                            `g/point[${x}]`,
                            at(x),
                        ]),
                    ),
                    "g/line[3]": { kind: "line" },
                    "g/curve[2]": { kind: "curve" },
                    "g/polyline[1]": { kind: "polyline" },
                    "e/point[10]": at(10),
                    "r[2].h/point[1]": at(2),
                    "o/point[1]": at(1),
                    "in/point[1]": at(2),
                },
            },
        };
        expect(await failures(c, core)).toBe("");
        const past = await failures(
            {
                ...c,
                expect: {
                    renders: {
                        "g/point[10]": {},
                        "o/point[2]": {},
                        "hid/point[1]": {},
                    },
                },
            },
            core,
        );
        expect(past).toContain(
            '"g" draws 9 of kind point (it draws point, line, point, line, point, line, point, point, point, point, point, point, curve, curve, polyline, circle)',
        );
        expect(past).toContain(
            '"o" draws 1 of kind point (it draws point, graph)',
        );
        expect(past).toContain(`renders hid/point[1]: "hid" isn't drawn`);
    });

    it("drags what is in a repeat, a stickyGroup and a graph's extend", async () => {
        const c: RunnableCase = {
            doenetML: `<graph name="g"><repeatForSequence length="2"><point>(1,0)</point><line/></repeatForSequence><stickyGroup><point>(5,5)</point></stickyGroup></graph><graph name="e" extend="$g"/>`,
            expect: {},
            steps: [
                {
                    do: "drag",
                    name: "e/point[2]",
                    to: [3, 4],
                    expect: { renders: { "g/point[2]": { coords: [3, 4] } } },
                },
                {
                    do: "drag",
                    name: "g/point[3]",
                    to: [6, 7],
                    expect: { renders: { "e/point[3]": { coords: [6, 7] } } },
                },
            ],
        };
        expect(await failures(c, core)).toBe("");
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

    it("takes a step as the component's own type does, with a $ before the name or not", async () => {
        const c: RunnableCase = {
            doenetML: `<graph name="g"><curve through="(0,0) (1,1) (2,0)"/><equilibriumPoint switchable>(5,5)</equilibriumPoint><endpoint>(4,4)</endpoint></graph>`,
            expect: {
                renders: { "$g/point[1]": { style: { filled: true } } },
            },
            steps: [
                {
                    do: "drag",
                    name: "g/curve[1]",
                    part: 2,
                    to: [1, 3],
                    expect: {
                        renders: { "g/curve[1]": { passesThrough: [[1, 3]] } },
                    },
                },
                {
                    do: "click",
                    name: "g/point[1]",
                    expect: {
                        renders: { "g/point[1]": { style: { filled: false } } },
                    },
                },
            ],
        };
        expect(await failures(c, core)).toBe("");
        // No step drags an `<endpoint>`, by its place no more than by name.
        const drag = {
            do: "drag" as const,
            name: "g/point[2]",
            to: [1, 1] as [number, number],
            expect: {},
        };
        expect(
            await failures({ ...c, expect: {}, steps: [drag] }, core),
        ).toContain("no drag for a <endpoint>");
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
