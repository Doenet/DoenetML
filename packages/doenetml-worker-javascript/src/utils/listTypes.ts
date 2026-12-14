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

/**
 * The types of item a `<list>` with a written `type` converts (LISTS-2.13),
 * by the type each is read as at load (`kindOfComponentType`: a number or an
 * integer is a math, an input its value's type): each is read as the type's
 * own tag reads it, as if wrapped in it (`<list type="point">$mi</list>` as
 * `<point>$mi</point>`), which the typed list the `<list>` is made does, as
 * the typed tag does. A value that isn't what is wanted is a blank, or not a
 * number, with the diagnostic the tag gives (VALUES-1.4: a boolean among
 * maths, or a math or a text among booleans, is a blank with a warning; an
 * interval among points is a blank). An item of a type not listed has no
 * conversion, an error at load (`doenet-e0076`), where the typed tag leaves
 * it out with a warning (`doenet-w0107`). A list of intervals reads a math
 * (`($mi, 5)` with `$mi` a math) as an interval, as `<intervalList>` does.
 */
export const LIST_TYPE_CONVERTS: Readonly<Record<string, readonly string[]>> =
    Object.freeze({
        math: ["text", "boolean", "point", "vector", "interval"],
        number: ["text", "boolean", "point", "vector", "interval"],
        text: ["math", "boolean", "point", "interval"],
        boolean: ["math", "text"],
        point: ["math", "vector", "interval"],
        vector: ["math", "point", "boolean", "interval"],
        interval: ["math"],
    });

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
 * only `numItems` (LISTS-1.8). The typed tags keep them.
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
