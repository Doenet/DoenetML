/**
 * Where the `<binaryTree>` renderer draws each slot. `values` is the tree in
 * level order ("" for an empty slot); its length fixes the deepest level.
 *
 * A slot is drawn if it holds a node or has one below it, or, when editable,
 * if it is an empty slot a student could fill (the root, or a child of a
 * node). Drawn slots get one column each in inorder, so the tree is only as
 * wide as what is drawn, and a left child is always left of its parent.
 */
export type SlotPosition = { index: number; column: number; level: number };

export type TreeLayout = {
    slots: SlotPosition[];
    numColumns: number;
    numLevels: number;
};

export function layoutTree(values: string[], editable: boolean): TreeLayout {
    function hasNode(i: number): boolean {
        return (
            i < values.length &&
            (values[i] !== "" || hasNode(2 * i + 1) || hasNode(2 * i + 2))
        );
    }
    function isDrawn(i: number) {
        if (i >= values.length) {
            return false;
        }
        return (
            hasNode(i) || (editable && (i === 0 || values[(i - 1) >> 1] !== ""))
        );
    }

    const slots: SlotPosition[] = [];
    function visit(i: number, level: number) {
        if (!isDrawn(i)) {
            return;
        }
        visit(2 * i + 1, level + 1);
        slots.push({ index: i, column: slots.length, level });
        visit(2 * i + 2, level + 1);
    }
    visit(0, 0);

    return {
        slots,
        numColumns: slots.length,
        numLevels: Math.max(0, ...slots.map((slot) => slot.level + 1)),
    };
}

/** A node can be deleted only if it has no children. */
export function isLeaf(values: string[], i: number) {
    return (
        values[i] !== "" &&
        (values[2 * i + 1] ?? "") === "" &&
        (values[2 * i + 2] ?? "") === ""
    );
}
