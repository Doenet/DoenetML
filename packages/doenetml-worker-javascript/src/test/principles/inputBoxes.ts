/**
 * The boxes of a `<matrixInput>` and a `<fractionInput>`, which have no
 * names: the one a `typeMath` or an `editMath` step names by its place
 * (`box`), and the controls of a matrix input's size (`addRow`, `removeRow`,
 * `addColumn`, `removeColumn`), as `docs/principles/README.md` describes
 * them ("Steps").
 */
import type {
    HeadlessAction,
    HeadlessFlatDast,
    HeadlessFlatDastElement,
} from "@doenet/utils";
import { boxElements } from "./descriptions";

/** The inputs made of boxes that have no names. */
export const BOXED_INPUTS = new Set(["matrixInput", "fractionInput"]);

/** A box, as a step names it: its row and column in a matrix input, both
 * from 1, or its part of a fraction input. */
export type InputBox = [number, number] | "numerator" | "denominator";

/** What is wrong with the form of a step's `box`, `null` for nothing. */
export function boxProblem(box: unknown): string | null {
    const isPlace =
        Array.isArray(box) &&
        box.length === 2 &&
        box.every((n) => Number.isInteger(n) && n >= 1);
    return isPlace || box === "numerator" || box === "denominator"
        ? null
        : "box is not [row, column], both from 1, or numerator or denominator";
}

function propsOf(element: HeadlessFlatDastElement): Record<string, any> {
    return (element.data?.props as Record<string, any> | undefined) ?? {};
}

/** The component of the box `box` of the input `name`, drawn as `input`
 * (`null` when it isn't). Throws where a reader finds no such box. */
export function inputBox(
    flatDast: HeadlessFlatDast,
    input: HeadlessFlatDastElement | null,
    name: string,
    box: InputBox,
): number {
    if (input === null) {
        throw Error(`can't type into "${name}": it isn't drawn`);
    }
    const kind = Array.isArray(box) ? "matrixInput" : "fractionInput";
    if (input.name !== kind) {
        throw Error(
            `"${name}" is a <${input.name}>, which has no box ${JSON.stringify(box)}: a <${kind}> has`,
        );
    }
    const boxes = boxElements(flatDast, input);
    let place: number;
    if (Array.isArray(box)) {
        const { numRows, numColumns } = propsOf(input);
        if (box[0] > numRows || box[1] > numColumns) {
            throw Error(
                `"${name}" has no box ${JSON.stringify(box)}: it is ${numRows} by ${numColumns}`,
            );
        }
        place = (box[0] - 1) * numColumns + box[1] - 1;
    } else {
        place = box === "numerator" ? 0 : 1;
    }
    const id = boxes[place]?.data?.id;
    if (id === undefined) {
        throw Error(`"${name}" draws no box ${JSON.stringify(box)}`);
    }
    return id;
}

/** The presses of a matrix input's size controls, by step: what each
 * changes, and by how much. */
const RESIZES = {
    addRow: ["numRows", 1],
    removeRow: ["numRows", -1],
    addColumn: ["numColumns", 1],
    removeColumn: ["numColumns", -1],
} as const;
export type Resize = keyof typeof RESIZES;
export const RESIZE_STEPS = new Set<string>(Object.keys(RESIZES));

/** The action a press of the size control `resize` of the matrix input
 * `name`, drawn as `input`, sends (`matrixInput.tsx`): the size it is asked
 * for, one more or one fewer than it has. Throws where a reader can't press
 * it: an input drawn with no size controls, disabled, or with one row, or
 * column, to remove. */
export function resizeAction(
    input: HeadlessFlatDastElement | null,
    componentIdx: number,
    name: string,
    resize: Resize,
): HeadlessAction {
    if (input?.name !== "matrixInput") {
        throw Error(
            input === null
                ? `can't resize "${name}": it isn't drawn`
                : `can't resize "${name}": a <${input.name}> has no size controls`,
        );
    }
    const props = propsOf(input);
    const [size, by] = RESIZES[resize];
    if (!props.showSizeControls) {
        throw Error(`"${name}" is drawn with no size controls`);
    }
    if (props.disabled === true) {
        throw Error(`the size controls of "${name}" are disabled`);
    }
    if (by < 0 && props[size] < 2) {
        throw Error(
            `"${name}" has ${props[size]} ${size === "numRows" ? "row" : "column"}${props[size] === 1 ? "" : "s"}: a reader can't remove one`,
        );
    }
    return {
        componentIdx,
        actionName: size === "numRows" ? "updateNumRows" : "updateNumColumns",
        args: { [size]: props[size] + by },
    };
}
