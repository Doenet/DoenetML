import { describe, expect, it } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { submitAnswer } from "../utils/actions";
import {
    height,
    inorder,
    isBST,
    isConnected,
    isHeap,
    parseLevelOrder,
} from "../../utils/binaryTree";

describe("binary tree helpers", () => {
    it("parses level order with _ or x for empty slots", () => {
        expect(parseLevelOrder(" 20 10 _ x 5 ")).eqls([
            "20",
            "10",
            "",
            "",
            "5",
        ]);
    });

    it("computes height, inorder and connectedness", () => {
        const t = parseLevelOrder("20 10 28 5 14 _ 30");
        expect(height(t)).eq(3);
        expect(height([])).eq(0);
        expect(inorder(t)).eqls(["5", "10", "14", "20", "28", "30"]);
        expect(isConnected(t)).eq(true);
        // 7 hangs below the empty right child of 10
        expect(isConnected(parseLevelOrder("20 10 _ _ _ 7"))).eq(false);
    });

    it("recognizes binary search trees", () => {
        expect(isBST(parseLevelOrder("20 10 28 5 14 _ 30"))).eq(true);
        expect(isBST(parseLevelOrder("20 10 28 5 24"))).eq(false);
        expect(isBST(parseLevelOrder("20 10 10"))).eq(false);
        expect(isBST(parseLevelOrder("b a c"))).eq(false);
    });

    it("recognizes heaps", () => {
        const heap = parseLevelOrder("20 10 18 5 9 2 15");
        expect(isHeap(heap, "max")).eq(true);
        expect(isHeap(heap, "min")).eq(false);
        expect(isHeap(parseLevelOrder("1 2 3"), "min")).eq(true);
        // not complete: a gap before the last node
        expect(isHeap(parseLevelOrder("20 _ 18"), "max")).eq(false);
    });
});

describe("BinaryTree tag tests @group4", async () => {
    it("shows the authored tree and its properties", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<binaryTree name="t">20 10 28 5 14 _ 30</binaryTree>`,
        });
        const sv = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("t")
        ].stateValues;
        expect(sv.maxDepth).eq(3);
        expect(sv.values).eqls(["20", "10", "28", "5", "14", "", "30"]);
        expect(sv.items).eqls(["20", "10", "28", "5", "14", "_", "30"]);
        expect(sv.inOrder).eqls(["5", "10", "14", "20", "28", "30"]);
        expect(sv.numNodes).eq(6);
        expect(sv.height).eq(3);
        expect(sv.isBST).eq(true);
        expect(sv.isMaxHeap).eq(false);
    });

    it("students edit nodes, are graded, and can reset", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <binaryTree name="t" editable>20 10 28</binaryTree>
    <answer name="ans">
      <award><when>$t.items = <list type="text">20 10 28 _ 13</list></when></award>
    </answer>
    <p name="bst">$t.isBST</p>
    `,
        });
        const tIdx = await resolvePathToNodeIdx("t");
        const ansIdx = await resolvePathToNodeIdx("ans");
        async function stateOf(idx: number) {
            return (await core.returnAllStateVariables(false, true))[idx]
                .stateValues;
        }
        async function updateNode(index: number, value: unknown) {
            await core.requestAction({
                componentIdx: tIdx,
                actionName: "updateNode",
                args: { index, value },
            });
        }

        // editable: one extra level of empty slots
        expect((await stateOf(tIdx)).maxDepth).eq(3);
        expect((await stateOf(tIdx)).values).eqls([
            "20",
            "10",
            "28",
            "",
            "",
            "",
            "",
        ]);

        await updateNode(4, " 13 ");
        expect((await stateOf(tIdx)).items).eqls(["20", "10", "28", "_", "13"]);
        await submitAnswer({ componentIdx: ansIdx, core });
        expect((await stateOf(ansIdx)).creditAchieved).eq(1);
        expect((await stateOf(await resolvePathToNodeIdx("bst"))).text).eq(
            "true",
        );

        // invalid edits are ignored
        await updateNode(99, "5");
        await updateNode(1.5, "5");
        await updateNode(3, 5);
        await updateNode(3, "1 2");
        expect((await stateOf(tIdx)).items).eqls(["20", "10", "28", "_", "13"]);

        // 10 has a child, so it can't be deleted
        await updateNode(1, "");
        await updateNode(1, "x");
        expect((await stateOf(tIdx)).items).eqls(["20", "10", "28", "_", "13"]);

        // x empties a leaf
        await updateNode(4, "x");
        expect((await stateOf(tIdx)).items).eqls(["20", "10", "28"]);
        await submitAnswer({ componentIdx: ansIdx, core });
        expect((await stateOf(ansIdx)).creditAchieved).eq(0);

        await updateNode(0, "99");
        await core.requestAction({
            componentIdx: tIdx,
            actionName: "reset",
            args: {},
        });
        expect((await stateOf(tIdx)).items).eqls(["20", "10", "28"]);
    });

    it("a tree that is not editable ignores edits", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<binaryTree name="t" maxDepth="2">1 2 3 4 5</binaryTree>`,
        });
        const tIdx = await resolvePathToNodeIdx("t");
        await core.requestAction({
            componentIdx: tIdx,
            actionName: "updateNode",
            args: { index: 0, value: "9" },
        });
        const sv = (await core.returnAllStateVariables(false, true))[tIdx]
            .stateValues;
        // maxDepth never cuts off what the author wrote
        expect(sv.maxDepth).eq(3);
        expect(sv.items).eqls(["1", "2", "3", "4", "5"]);
    });

    it("maxDepth limits growth, and a node must hang from another node", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<binaryTree name="t" editable maxDepth="4">20 10</binaryTree>`,
        });
        const tIdx = await resolvePathToNodeIdx("t");
        async function updateNode(index: number, value: string) {
            await core.requestAction({
                componentIdx: tIdx,
                actionName: "updateNode",
                args: { index, value },
            });
        }
        // 5 is below the empty right child of 20; 7 below an empty slot too
        await updateNode(5, "25");
        await updateNode(7, "1");
        // 3 is under 10, then 7 under 3: four levels deep
        await updateNode(3, "5");
        await updateNode(7, "1");
        const sv = (await core.returnAllStateVariables(false, true))[tIdx]
            .stateValues;
        expect(sv.maxDepth).eq(4);
        expect(sv.values.length).eq(15);
        expect(sv.items).eqls(["20", "10", "_", "5", "_", "_", "_", "1"]);
        expect(sv.height).eq(4);
    });

    it("warns about a value below an empty slot", async () => {
        const { core } = await createTestCore({
            doenetML: `<binaryTree>_ 10 28</binaryTree><binaryTree>20 10 28</binaryTree>`,
        });
        const warnings = getDiagnosticsByType(core).warnings;
        expect(
            warnings.filter((w: any) => w.code === "doenet-w0268").length,
        ).eq(1);
    });

    it("restores a student's tree from saved state", async () => {
        const doenetML = `<binaryTree name="t" editable>5</binaryTree>`;
        const first = await createTestCore({ doenetML });
        await first.core.requestAction({
            componentIdx: await first.resolvePathToNodeIdx("t"),
            actionName: "updateNode",
            args: { index: 1, value: "3" },
        });
        await first.core.saveImmediately();

        const second = await createTestCore({
            doenetML,
            initialState: first.scoreState.state,
        });
        const sv = (await second.core.returnAllStateVariables(false, true))[
            await second.resolvePathToNodeIdx("t")
        ].stateValues;
        expect(sv.items).eqls(["5", "3"]);
    });
});
