/**
 * The public properties of a component and how to read them: the props
 * the cells core declares a reference reads (`components::schema`, the
 * schema it writes in the shape of DoenetML's), each read as the core
 * types it. Read by the core API's document (`@doenet/doenetml-core`,
 * ADR 0120) and its reference sites (`./showReference.ts`).
 */
import type { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import componentProperties from "@doenet/cells-core/pkg/component-properties.json";
import { isTypedListTag } from "@doenet/parser/typed-list-tags";
import type { CellsTable } from "./table";

/** A property as the core declares it: its type (`""` where it gives
 * none) and whether it is an array. */
export type PropertyType = { type: string; isArray: boolean };

/** The table, as the cells core's build writes it beside the binding
 * (`scripts/build-wasm.mjs`): each property once, and each tag's
 * properties as indices into them. */
const table = componentProperties as unknown as {
    properties: [name: string, type: string, isArray: number][];
    tags: Record<string, number[]>;
};

const byTag = new Map<string, Map<string, PropertyType>>();

/** The public properties of component type `tag`, by name, in the core's
 * order; `undefined` when the core declares no such type. */
function propertiesOfTag(tag: string): Map<string, PropertyType> | undefined {
    if (!Object.prototype.hasOwnProperty.call(table.tags, tag)) {
        return undefined;
    }
    let properties = byTag.get(tag);
    if (properties === undefined) {
        properties = new Map(
            table.tags[tag].map((index) => {
                const [name, type, isArray] = table.properties[index];
                return [name, { type, isArray: isArray === 1 }];
            }),
        );
        byTag.set(tag, properties);
    }
    return properties;
}

/** The properties of a component type, with each one's type. A typed
 * list (`numberList`, …), which is not a tag (the parser rewrites a typed
 * list tag to a `<list>`), has the properties of a `<list>`. */
export function propertiesOf(componentType: string): Map<string, PropertyType> {
    return (
        propertiesOfTag(componentType) ??
        (isTypedListTag(componentType) ? propertiesOfTag("list") : undefined) ??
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
