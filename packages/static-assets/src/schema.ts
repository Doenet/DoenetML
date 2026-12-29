import doenetSchema from "./generated/doenet-schema.json";

/**
 * A single author-facing entry in an attribute's `validValues` list, paired
 * with a human-readable description that flows into editor autocomplete and
 * the context-sensitive help panel.
 */
export type ValidValueEntry = { value: string; description: string };

/**
 * Sentinel shape produced by `get-schema.ts`'s `encodeDefaultValueForJson`
 * for a `math-expressions` default value (e.g. `<math>`'s `assumptions`
 * attribute, which defaults to `me.fromAst("＿")`). Without this rewrite,
 * the default would round-trip through `JSON.stringify` as the opaque
 * `{ objectType: "math-expression", tree: ... }` shape — readable only to
 * someone who knows the `math-expressions` library. Renderers (docs-nextra
 * `props-display.tsx`, doenetml `ContextHelpPanel.tsx`) detect this
 * sentinel with `isMathDefaultValue` and typeset the `latex` through
 * MathJax. This type and its guard are the contract shared between the
 * producer in this package and the two renderers.
 */
export type MathDefaultValue = { type: "math"; latex: string };

export function isMathDefaultValue(val: unknown): val is MathDefaultValue {
    return (
        typeof val === "object" &&
        val !== null &&
        (val as { type?: unknown }).type === "math" &&
        typeof (val as { latex?: unknown }).latex === "string"
    );
}

/**
 * Internal shape a `componentSize` default value carries in the schema — the
 * runtime's own `{ size, isAbsolute }` pair, where `isAbsolute` picks between
 * pixels and a percentage. It is not a value an author can write: nobody types
 * `height="{"size":120,"isAbsolute":true}"`. Renderers detect it with
 * `isComponentSizeValue` and print it with `formatComponentSize`, which gives
 * back exactly the text an author would put in the attribute.
 *
 * `size` is a number or a string of digits: the worker's component classes
 * declare these defaults by hand, and a few write the number as a string
 * (`<codeEditor>`'s `width` is `{ size: "100", isAbsolute: false }`). Both
 * spellings mean the same size, so both are recognized — a guard that took
 * only numbers would leave those attributes printing their raw JSON.
 */
export type ComponentSizeValue = {
    size: number | string;
    isAbsolute: boolean;
};

export function isComponentSizeValue(val: unknown): val is ComponentSizeValue {
    if (
        typeof val !== "object" ||
        val === null ||
        typeof (val as { isAbsolute?: unknown }).isAbsolute !== "boolean"
    ) {
        return false;
    }
    const size = (val as { size?: unknown }).size;
    return (
        typeof size === "number" ||
        (typeof size === "string" && size.trim() !== "" && !isNaN(Number(size)))
    );
}

/**
 * Render a `componentSize` as an author would write it: `120px` or `50%`.
 */
export function formatComponentSize(value: ComponentSizeValue): string {
    return `${value.size}${value.isAbsolute ? "px" : "%"}`;
}

/**
 * What a reader is shown for an attribute's or a property's type that names
 * a typed list class: a plain description, `list of points`, as authors write
 * every list `<list>` (the typed list tags, `<pointList>` and the rest, are
 * deprecated, read as `<list type="point">`). The schema keeps the class's
 * name as the `type`, which the editor reads as a component type; this is
 * only what the docs' attribute and property lists and the editor's help
 * panel show for it.
 */
const TYPE_LABELS: Readonly<Record<string, string>> = {
    mathList: "list of maths",
    numberList: "list of numbers",
    textList: "list of texts",
    textListFromString: "list of texts",
    booleanList: "list of booleans",
    pointList: "list of points",
    vectorList: "list of vectors",
    intervalList: "list of intervals",
    tupleList: "list of maths",
};

/**
 * The label to show for `type`, an attribute's or a property's type in the
 * schema: a description for a typed list (`list of points` for `pointList`),
 * else `type` itself.
 */
export function typeLabel(type: string): string {
    return Object.prototype.hasOwnProperty.call(TYPE_LABELS, type)
        ? TYPE_LABELS[type]
        : type;
}

/** Whether `typeLabel(type)` is a description rather than a tag name. */
export function typeLabelIsDescription(type: string): boolean {
    return Object.prototype.hasOwnProperty.call(TYPE_LABELS, type);
}

/**
 * Per-dimension entry shape emitted by `get-schema.ts:singlePropFromDescription`
 * for each slot of an array property — the public mirror of the generator's
 * local `ArrayElementDescription`. `type` is optional for the same reason as
 * `SchemaProperty.type`: an unwrapped array slot whose parent state variable
 * lacks `createComponentOfType` has no type.
 */
export type ArrayElementDescription = {
    type?: string;
    isArray: boolean;
    numDimensions?: number;
};

export type SchemaProperty = {
    name: string;
    /**
     * Component type the property resolves to. Optional because some public
     * state variables (e.g. unwrapped array slots) have no
     * `createComponentOfType` and the generator omits `type` for them.
     */
    type?: string;
    isArray: boolean;
    numDimensions?: number;
    indexedArrayDescription?: ArrayElementDescription[];
    /**
     * Per-dimension alias table for array properties — emitted by
     * `get-schema.ts:singlePropFromDescription` from the runtime's
     * `theStateDef.indexAliases`. Each entry `indexAliases[dim]` lists
     * the alias names that select positions 0..N within that dimension
     * (e.g. `[["x","y","z"]]` for a 1-dim point coordinate;
     * `[[], ["x","y","z"]]` for a 2-dim `points` array whose outer
     * dim is numeric-only). Read by the editor's autocomplete and
     * context-help to chase coordinate chains (`$vector.head.x`,
     * `$line.points[1].x`) without traversing the entry's `type`.
     */
    indexAliases?: readonly (readonly string[])[];
    description: string;
    fromAttribute?: boolean;
    /**
     * Docs-only: functional group this property belongs to in the reference
     * docs (e.g. `"number-display"`). See `AttributeDefinition.groupName`.
     */
    groupName?: string;
    /**
     * Docs-only: when `true`, surface this property in the docs "Highlighted"
     * section. See `AttributeDefinition.highlighted`.
     */
    highlighted?: boolean;
};

export { doenetSchema };
