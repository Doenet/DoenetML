import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import {
    submitAnswer,
    updateMatrixInputNumColumns,
    updateMatrixInputNumRows,
    updateMatrixInputValue,
} from "../utils/actions";
import {
    circleLayout,
    degrees,
    edgesFromMatrix,
    edgesWithoutVertex,
    isBipartite,
    nextLabel,
    isTree,
    numComponents,
} from "../../utils/discreteGraph";

describe("graph theory helpers", () => {
    const square = [
        [1, 2],
        [2, 3],
        [3, 4],
        [4, 1],
    ] as [number, number][];
    it("degrees and components", () => {
        expect(degrees(5, square)).eqls([2, 2, 2, 2, 0]);
        expect(numComponents(5, square)).eq(2);
        expect(numComponents(4, square)).eq(1);
        expect(numComponents(0, [])).eq(0);
    });
    it("trees and bipartite graphs", () => {
        expect(isTree(4, square)).eq(false);
        expect(isTree(4, square.slice(0, 3))).eq(true);
        expect(
            isTree(4, [
                [1, 2],
                [1, 2],
                [3, 4],
            ]),
        ).eq(false);
        expect(isBipartite(4, square)).eq(true);
        expect(
            isBipartite(3, [
                [1, 2],
                [2, 3],
                [3, 1],
            ]),
        ).eq(false);
    });
});

describe("layout, matrix and editing helpers", () => {
    it("circle starts at the top and goes clockwise", () => {
        const [top, right] = circleLayout(4, [1, 1], 2);
        expect(top[0]).closeTo(1, 1e-12);
        expect(top[1]).closeTo(3, 1e-12);
        expect(right[0]).closeTo(3, 1e-12);
        expect(right[1]).closeTo(1, 1e-12);
    });
    it("adjacency matrices", () => {
        expect(
            edgesFromMatrix([
                [0, 1, 4],
                [1, 0, 0],
                [4, 0, 0],
            ]),
        ).eqls({
            edges: [
                [1, 2, null],
                [1, 3, 4],
            ],
            symmetric: true,
        });
        expect(
            edgesFromMatrix([
                [5, 1],
                [0, 0],
            ]),
        ).eqls({ edges: [[1, 2, null]], symmetric: false });
    });
    it("deleting a vertex renumbers the edges", () => {
        expect(
            edgesWithoutVertex(
                [
                    [1, 2, 7],
                    [2, 3, null],
                    [1, 3, 1],
                ],
                2,
            ),
        ).eqls([[1, 2, 1]]);
    });
    it("next label", () => {
        expect(nextLabel(["", ""])).eq("");
        expect(nextLabel(["A", "C"])).eq("B");
        expect(
            nextLabel(
                Array.from({ length: 26 }, (_, i) =>
                    String.fromCharCode(65 + i),
                ),
            ),
        ).eq("1");
    });
});

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("DiscreteGraph tag tests @group4", async () => {
    it("vertices, edges and their properties", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <discreteGraph name="g" vertices="(0,0) (2,0) (1,3)" edges="(1,2) (2,3)" />
    </graph>
    <p name="p">$g.numEdges, $g.edge2, $g.edgeVertex1_2</p>
    `,
        });
        const stateOf = async (name: string) =>
            (await core.returnAllStateVariables(false, true))[
                await resolvePathToNodeIdx(name)
            ].stateValues;

        const sv = await stateOf("g");
        expect(sv.numVertices).eq(3);
        expect(sv.numericalVertices).eqls([
            [0, 0],
            [2, 0],
            [1, 3],
        ]);
        expect(sv.edges).eqls([
            [1, 2],
            [2, 3],
        ]);
        expect(sv.length).eq(undefined);
        expect((await stateOf("p")).text).eq("2, (2, 3), 2");
        expect(getDiagnosticsByType(core).warnings).eqls([]);
    });

    it("drops bad edges with a warning", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <discreteGraph name="g" vertices="(0,0) (2,0) (1,3)"
        edges="(1,2) (1,5) (2,2) (1.5,3) (0,1) (3,1)" />
    </graph>
    `,
        });
        const sv = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("g")
        ].stateValues;
        expect(sv.edges).eqls([
            [1, 2],
            [3, 1],
        ]);
        const warnings = getDiagnosticsByType(core).warnings.filter(
            (w: any) => w.code === "doenet-w0267",
        );
        expect(warnings.map((w: any) => w.message)).eqls(
            [2, 3, 4, 5].map(
                (n) =>
                    `Edge ${n} of this \`<discreteGraph>\` is left out. An edge must join two different vertices, each given by its number (1 to 3) or its label.`,
            ),
        );
    });

    it("dragging a vertex or an edge moves vertices, and is saved", async () => {
        const doenetML = `
    <graph>
      <discreteGraph name="g" vertices="(0,0) (2,0) (1,3)" edges="(1,2) (2,3)" />
    </graph>
    `;
        const first = await createTestCore({ doenetML });
        const gIdx = await first.resolvePathToNodeIdx("g");
        const move = (pointCoords: Record<number, number[]>) =>
            first.core.requestAction({
                componentIdx: gIdx,
                actionName: "moveDiscreteGraph",
                args: { pointCoords },
            });

        await move({ 2: [5, 5] });
        // an edge drag sends both of its vertices
        await move({ 0: [1, 1], 1: [3, 1] });

        const vertices = [
            [1, 1],
            [3, 1],
            [5, 5],
        ];
        let sv = (await first.core.returnAllStateVariables(false, true))[gIdx]
            .stateValues;
        expect(sv.numericalVertices).eqls(vertices);

        await first.core.saveImmediately();
        const second = await createTestCore({
            doenetML,
            initialState: first.scoreState.state,
        });
        sv = (await second.core.returnAllStateVariables(false, true))[
            await second.resolvePathToNodeIdx("g")
        ].stateValues;
        expect(sv.numericalVertices).eqls(vertices);
    });

    it("verticesDraggable=false blocks moving one vertex", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <discreteGraph name="g" vertices="(0,0) (2,0)" edges="(1,2)" verticesDraggable="false" />
    </graph>
    `,
        });
        const gIdx = await resolvePathToNodeIdx("g");
        await core.requestAction({
            componentIdx: gIdx,
            actionName: "moveDiscreteGraph",
            args: { pointCoords: { 0: [9, 9] } },
        });
        const sv = (await core.returnAllStateVariables(false, true))[gIdx]
            .stateValues;
        expect(sv.numericalVertices[0]).eqls([0, 0]);
    });

    it("a point constrained to the graph snaps to the nearest vertex", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <discreteGraph name="g" vertices="(0,0) (4,0) (2,3)" edges="(1,2)" />
      <point name="P" x="3.5" y="0.4"><constrainTo>$g</constrainTo></point>
    </graph>
    `,
        });
        const sv = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("P")
        ].stateValues;
        expect(sv.xs.map((x: any) => x.tree)).eqls([4, 0]);
    });

    it("labels, weights and graph properties", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <discreteGraph name="g" vertices="(0,0) (2,0) (1,2) (5,5)"
        vertexLabels="A B C D" edges="(A,B) (B,C) (C,A)" weights="4 2.5 1" />
    </graph>
    `,
        });
        const sv = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("g")
        ].stateValues;
        expect(sv.edges).eqls([
            [1, 2],
            [2, 3],
            [3, 1],
        ]);
        expect(sv.vertexLabels).eqls(["A", "B", "C", "D"]);
        expect(sv.edgeWeights).eqls([4, 2.5, 1]);
        expect(sv.totalWeight).eq(7.5);
        expect(sv.degrees).eqls([2, 2, 2, 0]);
        expect(sv.numComponents).eq(2);
        expect(sv.isConnected).eq(false);
        expect(sv.isTree).eq(false);
        expect(sv.isBipartite).eq(false);
        expect(sv.directed).eq(false);
    });

    it("in and out degrees of a directed graph", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <discreteGraph name="g" directed vertices="(0,0) (2,0) (1,2)" edges="(1,2) (1,3) (3,2)" />
    </graph>
    `,
        });
        const sv = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("g")
        ].stateValues;
        expect(sv.outDegrees).eqls([2, 0, 1]);
        expect(sv.inDegrees).eqls([0, 2, 1]);
        expect(sv.degrees).eqls([2, 2, 2]);
    });

    it("students add and remove edges, are graded, and can reset", async () => {
        const doenetML = `
    <graph>
      <discreteGraph name="g" editable vertices="(0,0) (2,0) (1,2) (3,3)" edges="(1,2) (2,3)" weights="5 6" />
    </graph>
    <answer name="ans"><award><when>$g.isTree and $g.numEdges = 3</when></award></answer>
    `;
        const first = await createTestCore({ doenetML });
        const { core, resolvePathToNodeIdx } = first;
        const gIdx = await resolvePathToNodeIdx("g");
        const ansIdx = await resolvePathToNodeIdx("ans");
        const stateOf = async (idx: number) =>
            (await core.returnAllStateVariables(false, true))[idx].stateValues;
        const toggle = (from: unknown, to: unknown) =>
            core.requestAction({
                componentIdx: gIdx,
                actionName: "toggleEdge",
                args: { from, to },
            });

        await toggle(3, 4);
        expect((await stateOf(gIdx)).edges).eqls([
            [1, 2],
            [2, 3],
            [3, 4],
        ]);
        expect((await stateOf(gIdx)).edgeWeights).eqls([5, 6, null]);
        await submitAnswer({ componentIdx: ansIdx, core });
        expect((await stateOf(ansIdx)).creditAchieved).eq(1);

        // removing works either way round; adding it back keeps its weight
        await toggle(2, 1);
        expect((await stateOf(gIdx)).isConnected).eq(false);
        await toggle(1, 2);
        expect((await stateOf(gIdx)).edgeWeights).eqls([6, null, 5]);

        // invalid requests are ignored
        await toggle(1, 1);
        await toggle(0, 2);
        await toggle(1, 9);
        await toggle("1", 3);
        expect((await stateOf(gIdx)).numEdges).eq(3);

        // the student's edges are saved
        await core.saveImmediately();
        const second = await createTestCore({
            doenetML,
            initialState: first.scoreState.state,
        });
        expect(
            (await second.core.returnAllStateVariables(false, true))[
                await second.resolvePathToNodeIdx("g")
            ].stateValues.edges,
        ).eqls([
            [2, 3],
            [3, 4],
            [1, 2],
        ]);

        await core.requestAction({
            componentIdx: gIdx,
            actionName: "resetEdges",
            args: {},
        });
        expect((await stateOf(gIdx)).edges).eqls([
            [1, 2],
            [2, 3],
        ]);
    });

    it("a graph that is not editable ignores edge changes", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<graph><discreteGraph name="g" vertices="(0,0) (2,0)" /></graph>`,
        });
        const gIdx = await resolvePathToNodeIdx("g");
        await core.requestAction({
            componentIdx: gIdx,
            actionName: "toggleEdge",
            args: { from: 1, to: 2 },
        });
        expect(
            (await core.returnAllStateVariables(false, true))[gIdx].stateValues
                .numEdges,
        ).eq(0);
    });

    it("degrees can be indexed like an array", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <discreteGraph name="g" vertices="(0,0) (2,0) (1,3)" edges="(1,2) (1,3)" />
    </graph>
    <p name="p">$g.degrees[1] $g.degrees[2]</p>
    `,
        });
        expect(
            (await core.returnAllStateVariables(false, true))[
                await resolvePathToNodeIdx("p")
            ].stateValues.text,
        ).eq("2 1");
    });

    it("without vertices, they go around a circle in the middle", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph xMin="0" xMax="20" yMin="0" yMax="10">
      <discreteGraph name="g" numVertices="4" />
    </graph>
    <graph><discreteGraph name="h" vertexLabels="A B C" edges="(A,B)" /></graph>
    `,
        });
        const all = await core.returnAllStateVariables(false, true);
        const g = all[await resolvePathToNodeIdx("g")].stateValues;
        expect(g.numVertices).eq(4);
        expect(g.numericalVertices[0][0]).closeTo(10, 1e-12);
        expect(g.numericalVertices[0][1]).closeTo(8.5, 1e-12);
        expect(g.numEdges).eq(0);
        const h = all[await resolvePathToNodeIdx("h")].stateValues;
        expect(h.numVertices).eq(3);
        expect(h.numericalVertices[0][1]).closeTo(7, 1e-12);
        expect(h.edges).eqls([[1, 2]]);
    });

    it("an adjacency matrix gives the vertices and edges", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <discreteGraph name="g" vertexLabels="A B C">
        <matrix><row>0 1 3</row><row>1 0 0</row><row>3 0 0</row></matrix>
      </discreteGraph>
      <discreteGraph name="d">
        <matrix><row>0 1</row><row>0 0</row></matrix>
      </discreteGraph>
    </graph>
    `,
        });
        const all = await core.returnAllStateVariables(false, true);
        const g = all[await resolvePathToNodeIdx("g")].stateValues;
        expect(g.numVertices).eq(3);
        expect(g.edges).eqls([
            [1, 2],
            [1, 3],
        ]);
        expect(g.edgeWeights).eqls([null, 3]);
        expect(g.directed).eq(false);
        const d = all[await resolvePathToNodeIdx("d")].stateValues;
        expect(d.edges).eqls([[1, 2]]);
        expect(d.directed).eq(true);
        expect(d.outDegrees).eqls([1, 0]);
    });

    it("a matrixInput the student fills in gives the edges", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <matrixInput name="m" numRows="3" numColumns="3" />
    <graph>
      <discreteGraph name="g" vertexLabels="A B C">$m</discreteGraph>
    </graph>
    `,
        });
        const mIdx = await resolvePathToNodeIdx("m");
        const gIdx = await resolvePathToNodeIdx("g");
        const g = async () =>
            (await core.returnAllStateVariables(false, true))[gIdx].stateValues;

        // blank entries are no edge, and don't make the graph directed
        expect((await g()).numVertices).eq(3);
        expect((await g()).edges).eqls([]);
        expect((await g()).directed).eq(false);

        for (const [r, c, x] of [
            [0, 1, "1"],
            [1, 0, "1"],
            [1, 2, "5"],
            [2, 1, "5"],
        ] as const) {
            await updateMatrixInputValue({
                latex: x,
                componentIdx: mIdx,
                rowInd: r,
                colInd: c,
                core,
            });
        }
        expect((await g()).edges).eqls([
            [1, 2],
            [2, 3],
        ]);
        expect((await g()).edgeWeights).eqls([null, 5]);
        expect((await g()).directed).eq(false);

        await updateMatrixInputNumRows({
            numRows: 4,
            componentIdx: mIdx,
            core,
        });
        await updateMatrixInputNumColumns({
            numColumns: 4,
            componentIdx: mIdx,
            core,
        });
        expect((await g()).numVertices).eq(4);
        expect((await g()).vertexLabels).eqls(["A", "B", "C", ""]);
    });

    it("students add and delete vertices, which is saved and can be reset", async () => {
        const doenetML = `
    <graph>
      <discreteGraph name="g" editable vertices="(0,0) (2,0) (1,2)" vertexLabels="A B C"
        edges="(A,B) (B,C) (A,C)" weights="1 2 3" />
    </graph>
    `;
        const first = await createTestCore({ doenetML });
        const { core } = first;
        const gIdx = await first.resolvePathToNodeIdx("g");
        const act = (actionName: string, args: object) =>
            core.requestAction({ componentIdx: gIdx, actionName, args });
        const sv = async () =>
            (await core.returnAllStateVariables(false, true))[gIdx].stateValues;

        await act("addVertex", { x: 5, y: 5 });
        expect((await sv()).vertexLabels).eqls(["A", "B", "C", "D"]);
        expect((await sv()).numericalVertices[3]).eqls([5, 5]);
        await act("toggleEdge", { from: 3, to: 4 });

        await act("deleteVertex", { vertex: 2 });
        let s = await sv();
        expect(s.vertexLabels).eqls(["A", "C", "D"]);
        expect(s.numericalVertices).eqls([
            [0, 0],
            [1, 2],
            [5, 5],
        ]);
        expect(s.edges).eqls([
            [1, 2],
            [2, 3],
        ]);
        expect(s.edgeWeights).eqls([3, null]);

        // the author's weight comes back with the author's edge
        await act("toggleEdge", { from: 1, to: 2 });
        await act("toggleEdge", { from: 2, to: 1 });
        expect((await sv()).edgeWeights).eqls([null, 3]);

        // a deleted label is reused, and the new vertex can be dragged
        await act("addVertex", { x: 9, y: 9 });
        expect((await sv()).vertexLabels).eqls(["A", "C", "D", "B"]);
        await act("moveDiscreteGraph", { pointCoords: { 3: [8, 7] } });
        expect((await sv()).numericalVertices[3]).eqls([8, 7]);

        await act("deleteVertex", { vertex: 9 });
        await act("addVertex", { x: "a", y: 1 });
        expect((await sv()).numVertices).eq(4);

        await core.saveImmediately();
        const second = await createTestCore({
            doenetML,
            initialState: first.scoreState.state,
        });
        const s2 = (await second.core.returnAllStateVariables(false, true))[
            await second.resolvePathToNodeIdx("g")
        ].stateValues;
        expect(s2.vertexLabels).eqls(["A", "C", "D", "B"]);
        expect(s2.numericalVertices[3]).eqls([8, 7]);
        expect(s2.edges).eqls([
            [2, 3],
            [2, 1],
        ]);

        await act("reset", {});
        s = await sv();
        expect(s.vertexLabels).eqls(["A", "B", "C"]);
        expect(s.numericalVertices).eqls([
            [0, 0],
            [2, 0],
            [1, 2],
        ]);
        expect(s.edgeWeights).eqls([1, 2, 3]);
    });

    it("vertices can't be added or deleted unless editable", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<graph><discreteGraph name="g" vertices="(0,0) (2,0)" /></graph>`,
        });
        const gIdx = await resolvePathToNodeIdx("g");
        await core.requestAction({
            componentIdx: gIdx,
            actionName: "addVertex",
            args: { x: 1, y: 1 },
        });
        await core.requestAction({
            componentIdx: gIdx,
            actionName: "deleteVertex",
            args: { vertex: 1 },
        });
        expect(
            (await core.returnAllStateVariables(false, true))[gIdx].stateValues
                .numVertices,
        ).eq(2);
    });
});
