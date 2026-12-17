/**
 * The public properties of a component and how to read them: the schema's
 * `properties`, the public state variables of DoenetML, each read as the
 * schema types it. Shared by the headless core (`./headless.ts`) and the
 * core API's document (`@doenet/doenetml-core`, ADR 0120).
 */
import type { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import { isTypedListTag } from "@doenet/parser/typed-list-tags";
import { doenetSchema } from "@doenet/static-assets/schema";
import type { CellsTable } from "./table";

/** A property as the schema describes it: its type (`""` where the schema
 * gives none, as for a `<slider>`'s `value`) and whether it is an array. */
export type PropertyType = { type: string; isArray: boolean };

/** Properties by component type: the schema's `properties`, the public
 * state variables of DoenetML, with each one's type. A typed list
 * (`numberList`, …), which is not a tag (the parser rewrites a typed list
 * tag to a `<list>`), has the properties of a `<list>`. */
let propertiesByType: Map<string, Map<string, PropertyType>> | null = null;

export function propertiesOf(componentType: string): Map<string, PropertyType> {
    if (!propertiesByType) {
        propertiesByType = new Map(
            doenetSchema.elements.map((element: any) => [
                element.name,
                new Map(
                    (element.properties ?? []).map((p: any) => [
                        p.name,
                        { type: p.type ?? "", isArray: p.isArray === true },
                    ]),
                ),
            ]),
        );
    }
    return (
        propertiesByType.get(componentType) ??
        (isTypedListTag(componentType)
            ? propertiesByType.get("list")
            : undefined) ??
        new Map()
    );
}

/** A prop's value, read as the schema types it: a boolean as true or
 * false, a text as its string, a math as its text, a number as itself; an
 * array property (`isArray`, a list type, a point), or a prop of several
 * cells, as an array of them, even of one. */
export function readProperty(
    core: Core,
    table: CellsTable,
    c: number,
    name: string,
    { type, isArray }: PropertyType,
): unknown {
    // A math's value is a number when the core made it one, and else the
    // expression in its `expr` cell (ADR 0043), as its renderer shows it
    // (`mathLatex` in `./contracts.ts`).
    if (name === "value" && type === "math") {
        const [expr] = Array.from(core.prop_cells(c, "expr") as Uint32Array);
        if (
            expr !== undefined &&
            core.cell_holds(expr) === "math" &&
            !Number.isNaN(table.value(expr))
        ) {
            return core.expr_text(expr);
        }
    }
    // A value's anchor in a graph, a point the core holds as its two
    // coordinates (`anchorX`, `anchorY`).
    const cells =
        name === "anchor"
            ? ["anchorX", "anchorY"].flatMap((k) =>
                  Array.from(core.prop_cells(c, k) as Uint32Array),
              )
            : Array.from(core.prop_cells(c, name) as Uint32Array);
    if (cells.length === 0) return undefined;
    const one = (cell: number): unknown => {
        const v = table.value(cell);
        if (table.isMissing(cell)) return null;
        switch (core.cell_holds(cell)) {
            case "text":
                return Number.isNaN(v) ? "" : table.string(v);
            case "math":
                return Number.isNaN(v) ? null : core.expr_text(cell);
        }
        if (type === "boolean") return Number.isNaN(v) ? null : v !== 0;
        return v;
    };
    return cells.length === 1 &&
        !isArray &&
        !type.endsWith("List") &&
        type !== "point"
        ? one(cells[0])
        : cells.map(one);
}
