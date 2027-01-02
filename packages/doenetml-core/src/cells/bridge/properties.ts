/**
 * The public properties of a component and how to read them: the schema's
 * `properties`, the public state variables of DoenetML, each read as the
 * schema types it. Read by the core API's document (`@doenet/doenetml-core`,
 * ADR 0120) and its reference sites (`./showReference.ts`).
 */
import type { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import { isTypedListTag } from "@doenet/parser/typed-list-tags";
import {
    type ComponentProperty,
    propertiesOfTag,
} from "@doenet/static-assets/component-properties";
import type { CellsTable } from "./table";
import { vertexCells } from "./items";

/** A property as the schema describes it: its type (`""` where the schema
 * gives none, as for a `<slider>`'s `value`) and whether it is an array. */
export type PropertyType = ComponentProperty;

/** The properties of a component type: the schema's `properties`, the
 * public state variables of DoenetML, with each one's type, from the
 * schema's table of them alone (`@doenet/static-assets/component-properties`,
 * which keeps the whole schema out of the cells worker). A typed list
 * (`numberList`, …), which is not a tag (the parser rewrites a typed list tag
 * to a `<list>`), has the properties of a `<list>`. */
export function propertiesOf(componentType: string): Map<string, PropertyType> {
    // What a reference to a prop holding math makes (`$m.number`), which
    // is no tag of the language, reads as a `<math>` (#3646).
    // A matrix input's or a fraction input's box, an internal type, reads
    // as the math input it is drawn as.
    const tag =
        componentType === "mathValue"
            ? "math"
            : componentType === "_fractionInputComponent" ||
                componentType === "_matrixComponentInput"
              ? "mathInput"
              : componentType;
    if (tag === "substitute") return substituteProperties();
    return (
        propertiesOfTag(tag) ??
        (isTypedListTag(tag) ? propertiesOfTag("list") : undefined) ??
        new Map()
    );
}

/** A `<substitute>`'s: the schema's, and its `value`. The schema gives it
 * none, as the JavaScript core puts a `<math>` or a `<text>` in its place;
 * here it is the element, and holds the value itself (#4754). One of
 * `type="text"` holds a text, and is read as its cell says. */
function substituteProperties(): Map<string, PropertyType> {
    const properties = new Map(propertiesOfTag("substitute"));
    properties.set("value", { type: "math", isArray: false });
    return properties;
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
    // So is that of coordinates (`<coords>`).
    if (name === "value" && (type === "math" || type === "coords")) {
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
    // A shape's vertices over a repeat's points (ADR 0075) are the points'.
    if (cells.length === 0 && name === "vertices") {
        cells.push(...vertexCells(table, c).flat());
    }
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
        // A math that is no number, a point's coordinate `a` (#3441).
        if (Number.isNaN(v)) return core.symbolic_text(cell) ?? v;
        return v;
    };
    // A choice input's selection holds a slot for each choice, the ones not
    // selected missing: the selection is the slots that hold one.
    if (name === "selectedIndices" || name === "selectedValues") {
        return cells.map(one).filter((v) => v !== null);
    }
    return cells.length === 1 &&
        !isArray &&
        !type.endsWith("List") &&
        type !== "point"
        ? one(cells[0])
        : cells.map(one);
}
