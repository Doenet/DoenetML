import { afterEach, describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { setRepeatListsEnabled } from "../../utils/dast/repeatLists";
import { updateMathInputValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * When one drag writes one value twice, the first write wins, during the
 * drag and on release alike (INTERACTION-2.4, #2257, #1510). For a point,
 * that is its first coordinate's.
 */
describe("A drag that writes one value twice @group3", async () => {
    afterEach(() => setRepeatListsEnabled(true));

    /** The index of the first point drawn in the graph `g`. */
    async function firstPointDrawn(core: any, resolvePathToNodeIdx: any) {
        const rendererState =
            core.core.rendererInstructionBuilder.rendererState;
        function visit(instructions: any[]): number | undefined {
            for (const child of instructions) {
                if (typeof child !== "object" || !child) {
                    continue;
                }
                if (child.componentType === "point") {
                    return child.componentIdx;
                }
                const state = rendererState[child.componentIdx];
                if (state?.childrenInstructions) {
                    const found = visit(state.childrenInstructions);
                    if (found !== undefined) {
                        return found;
                    }
                }
            }
        }
        return visit(
            rendererState[await resolvePathToNodeIdx("g")].childrenInstructions,
        )!;
    }

    const documents = [
        // a point that is not in a list
        `<number name="a">1</number><graph name="g"><point>($a, $a)</point></graph>`,
        `<math name="a">1</math><graph name="g"><point>($a, $a)</point></graph>`,
        // a list entry
        `<numberList name="a">1 2</numberList><graph name="g"><point>($a[1], $a[1])</point></graph>`,
        // repeats, made a list with repeat lists and left a composite without
        `<numberList name="a">1 2</numberList><graph name="g"><repeatForSequence length="2" indexName="i"><point>($a[$i], $a[$i])</point></repeatForSequence></graph>`,
        `<numberList name="a">1 2</numberList><graph name="g"><repeat for="$a" valueName="x"><point>($x, $x)</point></repeat></graph>`,
        `<numberList name="a">1 2</numberList><graph name="g"><repeat for="$a" valueName="x"><point>($x, 2$x)</point></repeat></graph>`,
    ];

    for (const doenetML of documents) {
        it(
            `the first coordinate's write wins: ${doenetML}`,
            { tags: [...principle("INTERACTION-2.4"), "internal"] },
            async () => {
                for (const asList of [true, false]) {
                    for (const transient of [true, false]) {
                        setRepeatListsEnabled(asList);
                        const { core, resolvePathToNodeIdx } =
                            await createTestCore({ doenetML });
                        setRepeatListsEnabled(true);
                        await core.requestAction({
                            componentIdx: await firstPointDrawn(
                                core,
                                resolvePathToNodeIdx,
                            ),
                            actionName: "movePoint",
                            args: { x: 3, y: 4, transient },
                        });
                        const stateValues = (
                            await core.returnAllStateVariables(false, true)
                        )[await resolvePathToNodeIdx("a")].stateValues;
                        const value =
                            stateValues.numbers?.[0] ??
                            stateValues.value?.tree ??
                            stateValues.value;
                        expect(
                            value,
                            `repeat lists ${asList}, transient ${transient}`,
                        ).eq(3);
                    }
                }
            },
        );
    }

    it(
        "a square's size follows its first coordinate while a corner is dragged and on release (#1510)",
        { tags: principle("INTERACTION-2.4") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <number name="l">3</number>
    <graph><rectangle name="r" width="$l" height="$l" /></graph>
    `,
            });
            const rIdx = await resolvePathToNodeIdx("r");
            const lIdx = await resolvePathToNodeIdx("l");
            const sizes: number[] = [];
            // the upper-right corner, dragged roughly across, then released
            for (const [x, y, transient] of [
                [6, 4, true],
                [8, 4, true],
                [5, 4, true],
                [5, 4, false],
            ] as const) {
                await core.requestAction({
                    componentIdx: rIdx,
                    actionName: "movePolygon",
                    args: { pointCoords: { 2: [x, y] }, transient },
                });
                sizes.push(
                    (await core.returnAllStateVariables(false, true))[lIdx]
                        .stateValues.value,
                );
            }
            // not 4, 8, 4 during the drag and 5 on release
            expect(sizes).eqls([6, 8, 5, 5]);

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[rIdx].stateValues.width).eq(5);
            expect(stateVariables[rIdx].stateValues.height).eq(5);
        },
    );

    it(
        "a square's size follows its first coordinate when only the height changed",
        { tags: principle("INTERACTION-2.4") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <number name="l">5</number>
    <graph><rectangle name="r" width="$l" height="$l" /></graph>
    `,
            });
            // the corner starts at (5,5); a drag straight up changes only the
            // height, but the width's write, of 5, still wins
            await core.requestAction({
                componentIdx: await resolvePathToNodeIdx("r"),
                actionName: "movePolygon",
                args: { pointCoords: { 2: [5, 7] } },
            });
            expect(
                (await core.returnAllStateVariables(false, true))[
                    await resolvePathToNodeIdx("l")
                ].stateValues.value,
            ).eq(5);
        },
    );
    // Every component whose inverse writes coordinates to one value orders
    // its writes the same way, so the first coordinate's write (of the first
    // point) wins (#2750 item 1). `x` starts at 1 and the first point
    // written is at `($x, $x+1)`, or `($x+$i, $x+$i+1)` in a repeat, so the
    // second coordinate's write would leave `x` at 9 (or 8).
    const components: {
        name: string;
        component: string;
        actionName: string;
        args: Record<string, unknown>;
        x: number;
    }[] = [
        {
            name: "a polygon's vertex",
            component: `<polygon name="c" vertices="($x, $x+1) (3,4) (5,1)"/>`,
            actionName: "movePolygon",
            args: { pointCoords: { 0: [3, 10] } },
            x: 3,
        },
        {
            name: "a polygon, translated",
            component: `<polygon name="c" vertices="($x, $x+1) (3,4) (5,1)"/>`,
            actionName: "movePolygon",
            args: { pointCoords: { 0: [3, 10], 1: [5, 12], 2: [7, 9] } },
            x: 3,
        },
        {
            name: "a polygon whose vertices are a repeat",
            component: `<repeatForSequence name="r" length="3" indexName="i"><point>($x+$i, $x+$i+1)</point></repeatForSequence><polygon name="c" vertices="$r"/>`,
            actionName: "movePolygon",
            args: { pointCoords: { 0: [3, 10] } },
            x: 2,
        },
        {
            name: "a polygon whose vertices are a point list",
            component: `<pointList name="pl">($x, $x+1) (3,4) (5,1)</pointList><polygon name="c" vertices="$pl"/>`,
            actionName: "movePolygon",
            args: { pointCoords: { 0: [3, 10] } },
            x: 3,
        },
        {
            name: "a polygon through a point",
            component: `<point name="P">($x, $x+1)</point><polygon name="c" vertices="$P (3,4) (5,1)"/>`,
            actionName: "movePolygon",
            args: { pointCoords: { 0: [3, 10] } },
            x: 3,
        },
        {
            name: "a polyline's vertex",
            component: `<polyline name="c" vertices="($x, $x+1) (3,4) (5,1)"/>`,
            actionName: "movePolyline",
            args: { pointCoords: { 0: [3, 10] } },
            x: 3,
        },
        {
            name: "a polyline whose vertices are a repeat",
            component: `<repeatForSequence name="r" length="3" indexName="i"><point>($x+$i, $x+$i+1)</point></repeatForSequence><polyline name="c" vertices="$r"/>`,
            actionName: "movePolyline",
            args: { pointCoords: { 0: [3, 10] } },
            x: 2,
        },
        {
            name: "a triangle's vertex",
            component: `<triangle name="c" vertices="($x, $x+1) (3,4) (5,1)"/>`,
            actionName: "movePolygon",
            args: { pointCoords: { 0: [3, 10] } },
            x: 3,
        },
        {
            name: "a rectangle's vertex, of two",
            component: `<rectangle name="c" vertices="($x, $x+1) (8,9)"/>`,
            actionName: "movePolygon",
            args: { pointCoords: { 0: [3, 10] } },
            x: 3,
        },
        {
            name: "a rectangle's vertex, with a width and height",
            component: `<rectangle name="c" vertices="($x, $x+1)" width="3" height="2"/>`,
            actionName: "movePolygon",
            args: { pointCoords: { 0: [3, 10] } },
            x: 3,
        },
        {
            name: "a rectangle's vertex, with a center",
            component: `<rectangle name="c" vertices="($x, $x+1)" center="(8,9)"/>`,
            actionName: "movePolygon",
            args: { pointCoords: { 0: [3, 10] } },
            x: 3,
        },
        {
            name: "a rectangle's center",
            component: `<rectangle name="c" center="($x, $x+1)"/>`,
            actionName: "movePolygon",
            args: {
                pointCoords: {
                    0: [2.5, 9.5],
                    1: [3.5, 9.5],
                    2: [3.5, 10.5],
                    3: [2.5, 10.5],
                },
            },
            x: 3,
        },
        {
            name: "a regular polygon's vertex",
            component: `<regularPolygon name="c" vertices="($x, $x+1)" center="(0,0)"/>`,
            actionName: "movePolygon",
            args: { pointCoords: { 0: [3, 10] } },
            x: 3,
        },
        {
            name: "a regular polygon's center",
            component: `<regularPolygon name="c" center="($x, $x+1)"/>`,
            actionName: "movePolygonCenter",
            args: { center: [3, 10] },
            x: 3,
        },
        {
            name: "a line segment's endpoint",
            component: `<lineSegment name="c" endpoints="($x, $x+1) (3,4)"/>`,
            actionName: "moveLineSegment",
            args: { point1coords: [3, 10] },
            x: 3,
        },
        {
            name: "a line segment, translated",
            component: `<lineSegment name="c" endpoints="($x, $x+1) (3,4)"/>`,
            actionName: "moveLineSegment",
            args: { point1coords: [3, 10], point2coords: [5, 12] },
            x: 3,
        },
        {
            name: "a ray's endpoint",
            component: `<ray name="c" endpoint="($x, $x+1)" through="(3,4)"/>`,
            actionName: "moveRay",
            args: { endpointcoords: [3, 10] },
            x: 3,
        },
        {
            name: "a ray's through point",
            component: `<ray name="c" endpoint="(0,0)" through="($x, $x+1)"/>`,
            actionName: "moveRay",
            args: { throughcoords: [3, 10] },
            x: 3,
        },
        {
            name: "a ray's direction",
            component: `<ray name="c" endpoint="(0,0)" direction="($x, $x+1)"/>`,
            actionName: "moveRay",
            args: { throughcoords: [3, 10] },
            x: 3,
        },
        {
            name: "a ray, translated",
            component: `<ray name="c" endpoint="($x, $x+1)" through="(5,5)"/>`,
            actionName: "moveRay",
            args: { endpointcoords: [3, 10], throughcoords: [7, 14] },
            x: 3,
        },
        {
            name: "a vector's head",
            component: `<vector name="c" head="($x, $x+1)" tail="(0,0)"/>`,
            actionName: "moveVector",
            args: { headcoords: [3, 10] },
            x: 3,
        },
        {
            // the tail is the first point: its write wins over the head's,
            // which would leave `x` at 2 (#2750 item 1)
            name: "a vector given by its tail and head, translated",
            component: `<vector name="c" tail="($x, $x+1)" head="(2$x, 7)"/>`,
            actionName: "moveVector",
            args: { tailcoords: [3, 10], headcoords: [4, 15] },
            x: 3,
        },
        {
            name: "a line segment whose endpoints both read the value, translated",
            component: `<lineSegment name="c" endpoints="($x, $x+1) (2$x, 7)"/>`,
            actionName: "moveLineSegment",
            args: { point1coords: [3, 10], point2coords: [4, 15] },
            x: 3,
        },
        {
            name: "a vector's content",
            component: `<vector name="c">($x, $x+1)</vector>`,
            actionName: "moveVector",
            args: { headcoords: [3, 10] },
            x: 3,
        },
        {
            name: "a bezier curve's through point",
            component: `<curve name="c" through="($x, $x+1) (3,4)"/>`,
            actionName: "moveThroughPoint",
            args: { throughPoint: [3, 10], throughPointInd: 0 },
            x: 3,
        },
        {
            name: "a bezier curve's control vector",
            component: `<curve name="c" through="(0,0) (5,5)"><bezierControls>($x, $x+1) (1,1)</bezierControls></curve>`,
            actionName: "moveControlVector",
            args: { controlVector: [3, 10], controlVectorInds: [0, 0] },
            x: 3,
        },
        {
            name: "a circle's through point",
            component: `<circle name="c" through="($x, $x+1)"/>`,
            actionName: "moveCircle",
            args: { center: [3, 10] },
            x: 3,
        },
        {
            // the circle through (1,2) and (8,9), centered at (4.5,5.5),
            // moved by (-1.5,4.5), takes its first through point to
            // (-0.5,6.5)
            name: "a circle through two points, translated",
            component: `<circle name="c" through="($x, $x+1) (8,9)"/>`,
            actionName: "moveCircle",
            args: { center: [3, 10] },
            x: -0.5,
        },
        // coordinates given as one math, whose children each write the
        // value (`Math.js`)
        {
            name: "a point whose coordinates are one math",
            component: `<point name="c" coords="($x, $x+1)"/>`,
            actionName: "movePoint",
            args: { x: 3, y: 10 },
            x: 3,
        },
        {
            name: "a point whose child is a math",
            component: `<point name="c"><math>($x, $x+1)</math></point>`,
            actionName: "movePoint",
            args: { x: 3, y: 10 },
            x: 3,
        },
        {
            name: "a vector whose displacement is one math",
            component: `<vector name="c" displacement="($x, $x+1)"/>`,
            actionName: "moveVector",
            args: { headcoords: [3, 10] },
            x: 3,
        },
        // already the first coordinate's, as for a point
        {
            name: "a line's point",
            component: `<line name="c" through="($x, $x+1) (3,4)"/>`,
            actionName: "moveLine",
            args: { point1coords: [3, 10], point2coords: [5, 13] },
            x: 3,
        },
        {
            name: "a circle's center",
            component: `<circle name="c" center="($x, $x+1)"/>`,
            actionName: "moveCircle",
            args: { center: [3, 10] },
            x: 3,
        },
    ];

    it(
        "the first write wins through a math whose children read one value",
        { tags: principle("INTERACTION-2.4") },
        async () => {
            // not a drag: a math input bound to the math, given (3, 10)
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<math name="x">1</math><math name="m">($x, $x+1)</math><mathInput name="mi" bindValueTo="$m"/>`,
            });
            await updateMathInputValue({
                latex: "(3,10)",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .value.tree,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("m")].stateValues
                    .value.tree,
            ).eqls(["tuple", 3, ["+", 3, 1]]);
        },
    );

    it(
        "the first write wins through a list whose entries read one value (#2781)",
        { tags: [...principle("INTERACTION-2.4"), "internal"] },
        async () => {
            // not a drag: the list given (3, 7) in one update
            for (const [tag, value, entries] of [
                ["math", "3", [3, ["+", 3, 1]]],
                ["number", "3", [3, 4]],
                ["text", "c", ["c", "c"]],
            ] as const) {
                const second = tag === "text" ? "$x" : "$x+1";
                const newValue = tag === "text" ? "c, d" : "3, 7";
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `<${tag} name="x">${tag === "text" ? "a" : "1"}</${tag}><${tag}List name="l">$x ${tag === "text" ? "$x" : `<${tag}>${second}</${tag}>`}</${tag}List><updateValue name="uv" target="$l" newValue="${newValue}" type="${tag}"/>`,
                });
                await core.requestAction({
                    componentIdx: await resolvePathToNodeIdx("uv"),
                    actionName: "updateValue",
                    args: {},
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const read = (v: any) => v?.tree ?? v;
                expect(
                    String(
                        read(
                            stateVariables[await resolvePathToNodeIdx("x")]
                                .stateValues.value,
                        ),
                    ),
                    tag,
                ).eq(value);
                const list =
                    stateVariables[await resolvePathToNodeIdx("l")].stateValues;
                expect(
                    (list.maths ?? list.numbers ?? list.texts).map(read),
                    tag,
                ).eqls(entries);
            }
        },
    );

    for (const { name, component, actionName, args, x } of components) {
        it(
            `the first coordinate's write wins: ${name}`,
            { tags: principle("INTERACTION-2.4") },
            async () => {
                for (const xType of ["number", "math"]) {
                    for (const transient of [true, false]) {
                        const { core, resolvePathToNodeIdx } =
                            await createTestCore({
                                doenetML: `<${xType} name="x">1</${xType}><graph>${component}</graph>`,
                            });
                        await core.requestAction({
                            componentIdx: await resolvePathToNodeIdx("c"),
                            actionName,
                            args: { ...args, transient },
                        });
                        const stateValues = (
                            await core.returnAllStateVariables(false, true)
                        )[await resolvePathToNodeIdx("x")].stateValues;
                        const value =
                            stateValues.value?.tree ?? stateValues.value;
                        expect(
                            value,
                            `${xType}, transient ${transient}`,
                        ).closeTo(x, 1e-12);
                    }
                }
            },
        );
    }
});
