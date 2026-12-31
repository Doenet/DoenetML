import type { ComponentInfoObjects } from "./componentInfoObjects";

/**
 * The types with a typed list, each a tag name matched exactly (TYPES-2.5), with
 * the typed list class a `<list>` of that type is made
 * (`utils/dast/listTypesAtLoad.ts`): the value types and the objects
 * `point`, `vector` and `interval`. A `<list>` of any other object, or of
 * content, stays a `<list>` (`listTypeNamed`, LISTS-2.8).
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
 * The value types a `<list>`'s `type` names (LISTS-2.8): how its entries are
 * read and held. Integer, number and math are one type (LISTS-2.5), so
 * there is no `integer`.
 */
export const LIST_VALUE_TYPES: readonly string[] = Object.freeze([
    "math",
    "number",
    "text",
    "boolean",
]);

/** What a `<list>`'s `type` names (LISTS-2.8), by `listTypeNamed`. */
export type ListTypeNamed =
    /** a value type, `LIST_VALUE_TYPES` */
    | { kind: "value"; type: string }
    /** an object tag, admitting that tag and the tags built on it */
    | { kind: "object"; tag: string }
    /** `content`, which is one type (LISTS-2.5) */
    | { kind: "content" }
    /**
     * no type of list (`doenet-e0099`), with the type to write instead, if
     * one is meant: `number` for `integer`, `content` for a content tag
     */
    | { kind: "none"; suggestion?: "number" | "content" };

/**
 * What `type`, written on a `<list>` (matched exactly, TYPES-2.5), names (LISTS-2.8):
 * 1. a value type: `math`, `number`, `text` or `boolean`; `integer` is no
 *    type of list, suggesting `number`;
 * 2. an object tag (LISTS-2.5: neither a value nor content, nor a
 *    composite, a list or an input), as `point`, `atom` or `polygon`;
 * 3. `content`; a content tag (`p`, `section`) is no type of list,
 *    suggesting `content`;
 * 4. anything else (`group`, an input, a composite) is no type of list.
 */
export function listTypeNamed(
    type: string,
    componentInfoObjects: ComponentInfoObjects,
): ListTypeNamed {
    if (LIST_VALUE_TYPES.includes(type)) {
        return { kind: "value", type };
    }
    if (type === "content") {
        return { kind: "content" };
    }
    if (type === "integer") {
        return { kind: "none", suggestion: "number" };
    }
    const componentClass: any = Object.prototype.hasOwnProperty.call(
        componentInfoObjects.allComponentClasses,
        type,
    )
        ? componentInfoObjects.allComponentClasses[type]
        : undefined;
    if (
        componentClass === undefined ||
        type.startsWith("_") ||
        componentClass.excludeFromSchema
    ) {
        return { kind: "none" };
    }
    if (componentClass.isContent) {
        return { kind: "none", suggestion: "content" };
    }
    if (
        // a value other than the value types, or an input
        componentClass.isValue ||
        componentInfoObjects.isCompositeComponent({
            componentType: type,
            includeNonStandard: true,
        }) ||
        componentClass.listEntryComponentType !== undefined ||
        componentClass.listEntryTypeAttribute !== undefined
    ) {
        return { kind: "none" };
    }
    return { kind: "object", tag: type };
}

/**
 * The count properties of the typed lists that `<list>` doesn't have: it has
 * only `numItems` (LISTS-1.8). A typed list class still defines them, for
 * the lists the core makes itself (an attribute's, such as a `<polyline>`'s
 * `vertices`), but after a `<list>` made one (`writtenComponentType`), and
 * so after every list an author writes, they name nothing.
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
