/**
 * One description of a collection at load, read by every pass that asks
 * about one (#2712 item 2). For any component written in the DoenetML, it
 * says:
 *
 * - **whether it is a collection** (COLL-1), and which tag: a list (`<list>`,
 *   `<mathList>` … `<vectorList>`), a `<sequence>`, a `<collect>`, a
 *   `<sort>`, a `<shuffle>`, a `<repeat>` or `<repeatForSequence>`, or a
 *   `<select>` or other chooser or sampler whose `numToSelect` (or
 *   `numSamples`) is written as anything but a literal `1`
 *   (`collectionTagAsWritten`). Which it is comes from the tag as written,
 *   never from how many items it holds. A `<group>` is a wrapper, not a
 *   collection (COLL-3), and a `<conditionalContent>`, or a chooser that
 *   picks one, stands for what it shows (D72);
 * - **its items' kind and type** (D46 part 2): what each item is, as a
 *   `<sort>` or `<shuffle>` reads it (COLL-4: a list or collection in it is
 *   flattened, a wrapper of one stands for it, a wrapper of several is one
 *   item of content), from the item reader of `reorderedItemsAtLoad.ts`
 *   (`itemsOf`), and the one type they are all of, when the DoenetML says
 *   (`itemTypeOf`);
 * - **its count**, where the DoenetML decides it: how many entries a list
 *   the author writes holds (`listEntryCountAtLoad.ts`, `countOf`).
 *
 * It also says whether a reference names a list (`namesList`: a
 * collection, a property holding several values, the value of an input
 * that is a list) and whether a component is a one-shown-thing
 * (`showsOne`, D72).
 *
 * Each answer is read from the DoenetML as it is when asked: before the
 * sugar, text written in a `<sort>` or `<shuffle>` is read as the items the
 * sugar makes of it, so a pass that runs before the sugar and one that runs
 * after read the same items. The tag and the count are remembered per
 * component for the pass that made the description (`collectionDescriber`),
 * so asking again costs nothing.
 */
import type { ComponentInfoObjects } from "../componentInfoObjects";
import type { SerializedAttribute, SerializedComponent } from "./types";
import type { documentReferents } from "./valueReferences";
import { unwrapSource } from "./convertNormalizedDast";
import { writtenComponentType, LIST_TYPES } from "../listTypes";
import { itemReader } from "./reorderedItemsAtLoad";
import { propertyTypeReader } from "./propertyTypesAtLoad";
import {
    listEntryCountAtLoad,
    type ListEntryCount,
} from "./listEntryCountAtLoad";

/** The collections built as composites, besides a `<select>`. */
const COMPOSITE_COLLECTIONS = new Set([
    "repeat",
    "repeatForSequence",
    "collect",
    "sort",
    "shuffle",
    // a `<list>` of objects or content (one of values is made a typed list
    // when the document loads, before this is read)
    "list",
]);

/** The attributes that say how many a chooser or sampler picks. */
export const PICK_ATTRIBUTES = ["numToSelect", "numSamples"];

/**
 * The attribute that says how many a component of `componentType` picks
 * (`numToSelect`, `numSamples`), `null` for one that picks none, or
 * `undefined` for a tag with no class. Remembered per tag: the attributes
 * object of a class is made anew each time it is asked for.
 */
const pickAttributes = new WeakMap<object, Map<string, string | null>>();
function pickAttributeOf(
    componentType: string,
    componentInfoObjects: ComponentInfoObjects,
): string | null | undefined {
    const componentClass = (
        componentInfoObjects.allComponentClasses as Record<string, any>
    )[componentType];
    if (!componentClass) {
        return undefined;
    }
    let byType = pickAttributes.get(componentInfoObjects);
    if (!byType) {
        byType = new Map();
        pickAttributes.set(componentInfoObjects, byType);
    }
    if (!byType.has(componentType)) {
        const attributes = componentClass.createAttributesObject();
        byType.set(
            componentType,
            PICK_ATTRIBUTES.find((name) => name in attributes) ?? null,
        );
    }
    return byType.get(componentType);
}

/**
 * The tag `componentType`, written as `node`, if it is a collection
 * (COLL-1): a chooser or sampler picks as `node` says, or, when a copy
 * doesn't say, as the one it copies (`copied`, the collection that is, if
 * any), else one; any other tag is a collection whatever it holds (a list,
 * a `<sequence>`, a `<repeat>`, a `<collect>`, …).
 */
export function collectionWritten(
    componentType: string,
    node: SerializedComponent,
    copied: () => string | undefined,
    componentInfoObjects: ComponentInfoObjects,
): string | undefined {
    const pickAttribute = pickAttributeOf(componentType, componentInfoObjects);
    if (pickAttribute === undefined) {
        return undefined;
    }
    if (pickAttribute !== null) {
        const picks = attributeOf(node, pickAttribute);
        if (picks === undefined) {
            return node.componentType === "_copy" && copied() === componentType
                ? componentType
                : undefined;
        }
        return literalText(picks)?.trim() === "1" ? undefined : componentType;
    }
    return COMPOSITE_COLLECTIONS.has(componentType) ||
        (componentInfoObjects.allComponentClasses as Record<string, any>)[
            componentType
        ].listEntryComponentType !== undefined
        ? componentType
        : undefined;
}

/**
 * The tag of the collection `node` is written as (COLL-1), or `undefined`
 * when it is not one. Unlike a name after it (`collectionAt` in
 * `namesAfterCollectionsAtLoad.ts`), a `<group>` is not looked through: a
 * `<group>` is a group, whatever it holds, so a tag made from it is made
 * from a group (D64). A tag written with `copy` or `extend` is the tag
 * written, and a bare reference stands for what it names.
 */
export function collectionTagAsWritten(
    node: SerializedComponent,
    componentAt: (idx: number) => SerializedComponent | undefined,
    componentInfoObjects: ComponentInfoObjects,
    seen: Set<number> = new Set(),
): string | undefined {
    if (seen.has(node.componentIdx)) {
        return undefined;
    }
    seen.add(node.componentIdx);
    if (node.componentType === "group") {
        return undefined;
    }
    if (node.componentType !== "_copy") {
        const tag = collectionWritten(
            node.componentType,
            node,
            () => undefined,
            componentInfoObjects,
        );
        // a typed list made from a `<list>` is written `<list>`
        return tag === undefined ? undefined : writtenComponentType(node);
    }
    const ref = refOf(node);
    const copied = () => {
        const target =
            ref && ref.nodeIdx >= 0 && !((ref.unresolvedPath?.length ?? 0) > 0)
                ? componentAt(ref.nodeIdx)
                : undefined;
        return target
            ? collectionTagAsWritten(
                  target,
                  componentAt,
                  componentInfoObjects,
                  seen,
              )
            : undefined;
    };
    const literal = literalText(node.attributes?._createComponentOfType);
    const written =
        literal === undefined
            ? undefined
            : componentInfoObjects.componentTypeAsWritten(literal);
    if (written === undefined) {
        // a bare reference stands for what it names
        return copied();
    }
    if (written === "group") {
        return undefined;
    }
    return collectionWritten(written, node, copied, componentInfoObjects);
}

/**
 * Whether `node` is a chooser or sampler written to pick one (`<select>`,
 * `<selectFromSequence>`, … with no `numToSelect` or `numSamples`, or one
 * written as a literal `1`), which is not a collection (D72, COLL-1): it
 * stands for what it picks, so an index after it reaches into the pick, and
 * it has no `numItems`. A tag written with `extend` or `copy` is left out,
 * as the resolver leaves it out (`branch_container_kind` in Rust): it picks
 * as many as the one it copies.
 */
export function isOnePickChooserWritten(
    node: SerializedComponent,
    componentInfoObjects: ComponentInfoObjects,
): boolean {
    if (node.componentType === "_copy" || node.extending) {
        return false;
    }
    if (!pickAttributeOf(node.componentType, componentInfoObjects)) {
        return false;
    }
    if (
        Object.keys(node.attributes ?? {}).some((name) =>
            ["copy", "extend", "copywithstate"].includes(name.toLowerCase()),
        )
    ) {
        return false;
    }
    return (
        collectionWritten(
            node.componentType,
            node,
            () => undefined,
            componentInfoObjects,
        ) === undefined
    );
}

/** The reference a `_copy`, or a reference in an attribute, is of. */
export function refOf(component: SerializedComponent) {
    const extending: any = component.extending;
    if (!extending) {
        return undefined;
    }
    return unwrapSource(extending) as
        | {
              nodeIdx: number;
              unresolvedPath: any[] | null;
              originalPath: any[];
          }
        | undefined;
}

/** The text an attribute is written as, if it is only text. */
export function literalText(attribute: SerializedAttribute | undefined) {
    if (attribute === undefined) {
        return undefined;
    }
    const attr: any = attribute;
    if (attr.type === "primitive") {
        return String(attr.primitive.value);
    }
    const children =
        attr.type === "component"
            ? attr.component?.children
            : attr.type === "unresolved"
              ? attr.children
              : undefined;
    if (
        Array.isArray(children) &&
        children.every((child: unknown) => typeof child === "string")
    ) {
        return children.join("").trim();
    }
    return undefined;
}

/**
 * An attribute of `component`, matched exactly (NAME-0, D51): one written
 * in another case was given the component's spelling before the document
 * loads (`doenet-w0197`), or is an attribute the component doesn't have.
 */
export function attributeOf(component: SerializedComponent, name: string) {
    const attributes = component.attributes ?? {};
    return Object.hasOwn(attributes, name) ? attributes[name] : undefined;
}

/** What the description says of one component (see the file's comment). */
export type CollectionDescription = {
    /** The tag of the collection it is written as, `undefined` if none. */
    tag: string | undefined;
    /**
     * The one type its items are all of (D46 part 2: a value's type, an
     * object's tag, or `content`), when it is a collection whose items the
     * DoenetML gives as all of one type.
     */
    itemType?: string;
    /** How many entries it holds, for a list the author writes. */
    count?: ListEntryCount;
};

/**
 * The description of the collections of a document, read from the
 * DoenetML as it is when asked, with `referents` the document's
 * (`documentReferents`, with `typeRepeatValues` for a pass that reads a
 * repeat's value as of the type its `for` gives). One per pass: what it
 * remembers is of the components as they are while the pass runs.
 */
export function collectionDescriber({
    componentInfoObjects,
    referents,
}: {
    componentInfoObjects: ComponentInfoObjects;
    referents: ReturnType<typeof documentReferents>;
}) {
    const { componentsByIdx, copiesByCreatedIdx } = referents;
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;
    /** The component a reference resolved to, written or made by a copy. */
    const componentAt = (idx: number) =>
        componentsByIdx.get(idx) ?? copiesByCreatedIdx.get(idx);

    let reader: ReturnType<typeof itemReader> | undefined;
    /** The item reader (`reorderedItemsAtLoad.ts`), made when first asked. */
    function items() {
        return (reader ??= itemReader({ componentInfoObjects, referents }));
    }
    let properties: ReturnType<typeof propertyTypeReader> | undefined;
    function propertyTypes() {
        return (properties ??= propertyTypeReader({
            componentInfoObjects,
            referents,
        }));
    }

    /**
     * The tag of each component asked about, with the tag it was asked as:
     * a component made an error, or a `<list>` made its typed list, since
     * is asked again.
     */
    const tags = new Map<
        SerializedComponent,
        { componentType: string; tag: string | undefined }
    >();

    /** The tag of the collection `node` is written as (COLL-1), if any. */
    function tagOf(node: SerializedComponent): string | undefined {
        const known = tags.get(node);
        if (known && known.componentType === node.componentType) {
            return known.tag;
        }
        const tag = collectionTagAsWritten(
            node,
            componentAt,
            componentInfoObjects,
        );
        tags.set(node, { componentType: node.componentType, tag });
        return tag;
    }

    /** Whether `node` is a collection (COLL-1). */
    function isCollection(node: SerializedComponent) {
        return tagOf(node) !== undefined;
    }

    /** The items `node` gives, written in a collection (COLL-4). */
    function itemsOf(node: SerializedComponent) {
        return items().itemsOf(node, new Set());
    }

    /**
     * The one type the items of `node` are all of (D46 part 2), when it is
     * a collection whose items the DoenetML gives, else `undefined`.
     */
    function itemTypeOf(node: SerializedComponent): string | undefined {
        if (!isCollection(node)) {
            return undefined;
        }
        const found = itemsOf(node);
        if (found.unknown) {
            return undefined;
        }
        const types = new Set(found.items.map((item) => items().typeOf(item)));
        return types.size === 1 ? [...types][0] : undefined;
    }

    const counts = new Map<
        SerializedComponent,
        { componentType: string; count: ListEntryCount }
    >();

    /**
     * How many entries `list`, a list the author writes, holds, as far as
     * the DoenetML decides it (`listEntryCountAtLoad.ts`).
     */
    function countOf(list: SerializedComponent): ListEntryCount {
        const known = counts.get(list);
        if (known && known.componentType === list.componentType) {
            return known.count;
        }
        const count = listEntryCountAtLoad(
            list,
            componentInfoObjects,
            componentAt,
        );
        counts.set(list, { componentType: list.componentType, count });
        return count;
    }

    /** What the description says of `node` (see the file's comment). */
    function describe(node: SerializedComponent): CollectionDescription {
        const tag = tagOf(node);
        if (tag === undefined) {
            return { tag };
        }
        const itemType = itemTypeOf(node);
        const count = countOf(node);
        return {
            tag,
            ...(itemType !== undefined && { itemType }),
            ...(count !== undefined && { count }),
        };
    }

    /**
     * Whether `copy`, a reference, names a list: a collection (COLL-1), or
     * a property holding several values, or a list as one value, or the
     * value of an input that is a list (`<mathInput list>`, REF-1a); or,
     * unless `orShowsOne` is false, a one-shown-thing (D72).
     */
    function namesList(copy: SerializedComponent, orShowsOne = true) {
        const ref: any = copy.extending
            ? unwrapSource(copy.extending as any)
            : undefined;
        if (!ref || ref.nodeIdx < 0) {
            return false;
        }
        const path: any[] = ref.unresolvedPath ?? [];
        if (path.length === 0) {
            // an input whose value is a list (`<mathInput list>`, REF-1a)
            const referentType = referents.referentType(ref.nodeIdx);
            if (
                referentType !== undefined &&
                allClasses[referentType]?.valueListEntryType !== undefined
            ) {
                return true;
            }
            return (
                isCollection(copy) ||
                (orShowsOne && showsOne(componentAt(ref.nodeIdx)))
            );
        }
        if (
            path.length !== 1 ||
            typeof path[0].name !== "string" ||
            path[0].name === ""
        ) {
            return false;
        }
        const componentType = referents.referentType(ref.nodeIdx);
        if (
            componentType === undefined ||
            componentInfoObjects.isCompositeComponent({
                componentType,
                includeNonStandard: true,
            })
        ) {
            return false;
        }
        const owner = componentAt(ref.nodeIdx);
        const property = propertyTypes().propertyTypeOf({
            componentType,
            node: owner?.componentType === "_placeholder" ? undefined : owner,
            name: path[0].name,
            numIndices: path[0].index?.length ?? 0,
        });
        if (!property || "undecided" in property) {
            return false;
        }
        return (
            property.several ||
            Object.values(LIST_TYPES).some((listType) =>
                componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: property.type,
                    baseComponentType: listType,
                }),
            )
        );
    }

    /**
     * Whether `node` is a one-shown-thing (D72): a `<conditionalContent>`,
     * or a chooser written to pick one, or a reference with nothing after
     * the name to one.
     */
    function showsOne(
        node: SerializedComponent | undefined,
        seen: Set<number> = new Set(),
    ): boolean {
        if (node === undefined || seen.has(node.componentIdx)) {
            return false;
        }
        seen.add(node.componentIdx);
        if (node.componentType !== "_copy") {
            return (
                node.componentType === "conditionalContent" ||
                isOnePickChooserWritten(node, componentInfoObjects)
            );
        }
        const ref: any = node.extending
            ? unwrapSource(node.extending as any)
            : undefined;
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            (ref.unresolvedPath ?? []).length > 0 ||
            // a copy of a chooser may pick more than one (`numToSelect`)
            node.attributes?._createComponentOfType === undefined ||
            literalText(node.attributes._createComponentOfType) !==
                "conditionalContent"
        ) {
            return false;
        }
        return showsOne(componentAt(ref.nodeIdx), seen);
    }

    return {
        componentAt,
        tagOf,
        isCollection,
        itemsOf,
        itemTypeOf,
        countOf,
        describe,
        namesList,
        showsOne,
        /** The item reader the description reads items with. */
        get reader() {
            return items();
        },
        /** The property types read for `namesList`. */
        get properties() {
            return propertyTypes();
        },
    };
}
