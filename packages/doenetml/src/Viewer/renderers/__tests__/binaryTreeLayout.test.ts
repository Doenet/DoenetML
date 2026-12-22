import { describe, expect, it } from "vitest";
import { isLeaf, layoutTree } from "../utils/binaryTreeLayout";

// 20 with children 10 and 28; 28 has a right child 30. Room for three levels.
const tree = ["20", "10", "28", "", "", "", "30"];

describe("binary tree layout", () => {
    it("gives each node a column in inorder", () => {
        const layout = layoutTree(tree, false);
        expect(
            layout.slots.map(({ index, column, level }) => [
                tree[index],
                column,
                level,
            ]),
        ).eqls([
            ["10", 0, 1],
            ["20", 1, 0],
            ["28", 2, 1],
            ["30", 3, 2],
        ]);
        expect(layout.numColumns).eq(4);
        expect(layout.numLevels).eq(3);
    });

    it("draws the empty slots a student could fill when editable", () => {
        const layout = layoutTree(tree, true);
        // 10 gets two empty children, 28 an empty left child; 30 is on the
        // last level, so it has no slots below it
        expect(layout.slots.map((slot) => slot.index)).eqls([
            3, 1, 4, 0, 5, 2, 6,
        ]);
        expect(layout.numLevels).eq(3);
    });

    it("grows with the tree, not with its depth", () => {
        // a long chain down the left: as wide as its 3 nodes, not 2^2 slots
        const chain = ["3", "2", "", "1", "", "", ""];
        expect(layoutTree(chain, false).numColumns).eq(3);
    });

    it("an empty editable tree shows just the root slot", () => {
        expect(layoutTree(["", "", ""], true).slots).eqls([
            { index: 0, column: 0, level: 0 },
        ]);
        expect(layoutTree(["", "", ""], false).numLevels).eq(0);
    });

    it("an empty slot with nodes below it is still drawn", () => {
        // the author left the root empty: the tree must not disappear
        const layout = layoutTree(["", "10", "28"], false);
        expect(layout.slots.map((slot) => slot.index)).eqls([1, 0, 2]);
    });

    it("only leaves can be deleted", () => {
        expect(isLeaf(tree, 1)).eq(true);
        expect(isLeaf(tree, 2)).eq(false);
        expect(isLeaf(tree, 6)).eq(true);
        expect(isLeaf(tree, 3)).eq(false); // empty
    });
});
