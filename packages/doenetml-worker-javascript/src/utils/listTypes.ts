/**
 * The entry types a `<list>`'s `type` names (D46 part 1 item 11), each a tag
 * name matched exactly (D63.4), with the typed list class a `<list>` of that
 * type is made (`utils/dast/listTypesAtLoad.ts`).
 */
export const LIST_TYPES: Readonly<Record<string, string>> = Object.freeze({
    math: "mathList",
    number: "numberList",
    text: "textList",
    boolean: "booleanList",
    point: "pointList",
    vector: "vectorList",
    interval: "intervalList",
});

/**
 * The count properties of the typed lists that `<list>` doesn't have: it has
 * only `numItems` (D46 part 1 item 10). The typed tags keep them.
 */
export const COUNT_PROPERTIES_NOT_ON_LIST: readonly string[] = Object.freeze([
    "numComponents",
    "numValues",
    "numPoints",
    "numVectors",
    "numIntervals",
]);

/**
 * The tag a component was written as: `list` for a typed list made from a
 * `<list>` (`doenetAttributes.writtenAs`), else its own type.
 */
export function writtenComponentType(component: {
    componentType: string;
    doenetAttributes?: Record<string, any>;
}): string {
    return component.doenetAttributes?.writtenAs ?? component.componentType;
}
