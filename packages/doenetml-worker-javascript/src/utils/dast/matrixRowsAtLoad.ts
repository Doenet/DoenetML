/**
 * A `<row>` or `<column>` written in a `<matrix>` is a row or column of the
 * matrix (`<matrixRow>`, `<matrixColumn>`, lists of maths), not a row or
 * column of a table. It is made one here, as the document loads, before
 * anything reads its attributes, so that they are read as the matrix row's
 * (`functionSymbols`, `splitSymbols`, …) and an attribute neither has is
 * `doenet-e0004`, the same inside a matrix as outside one (#1186, DIAGNOSTICS-2.8).
 * Until then the rename was left to `<matrix>`'s sugar, which comes after the
 * attributes are read, so `<row>` and `<column>` declared the matrix row's
 * attributes too, and a table's `<row functionSymbols>` was silently ignored.
 *
 * As the sugar does (`Matrix.js`), a row or column is found at any depth
 * through the composites written in the matrix (a `<repeat>`, a `<group>`, a
 * `<setup>`) and the cases and options of a `<conditionalContent>` or a
 * `<select>`; one written with `copy` or `extend` is renamed too. A composite
 * made with `copy` or `extend` is not looked inside: what it holds is its
 * source's, and the sugar renames it when the matrix is made. The tag the
 * author wrote is kept for messages (`authoredComponentType`).
 */
import type { ComponentInfoObjects } from "../componentInfoObjects";
import type { UnflattenedComponent } from "./intermediateTypes";

const RENAMED: Record<string, string> = {
    row: "matrixRow",
    column: "matrixColumn",
};

export function renameMatrixRowsAndColumnsAtLoad(
    components: (UnflattenedComponent | string)[],
    componentInfoObjects: ComponentInfoObjects,
) {
    function isComposite(componentType: string) {
        return componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: "_composite",
        });
    }

    /** Rename the rows and columns among `children` of a matrix. */
    function renameIn(children: (UnflattenedComponent | string)[]) {
        for (const child of children) {
            if (typeof child !== "object") {
                continue;
            }
            const renamed = RENAMED[child.componentType];
            if (renamed !== undefined) {
                child.authoredComponentType ??= child.componentType;
                child.componentType = renamed;
            } else if (
                !child.extending &&
                (isComposite(child.componentType) ||
                    ["option", "case", "else"].includes(child.componentType))
            ) {
                renameIn(child.children);
            }
        }
    }

    function visit(children: (UnflattenedComponent | string)[]) {
        for (const child of children) {
            if (typeof child !== "object") {
                continue;
            }
            if (child.componentType === "matrix") {
                renameIn(child.children);
            }
            visit(child.children);
            for (const attribute of Object.values(child.attributes)) {
                visit(attribute.children);
            }
        }
    }

    visit(components);
}
