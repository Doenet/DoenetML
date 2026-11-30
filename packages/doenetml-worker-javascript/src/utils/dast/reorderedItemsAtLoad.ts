/**
 * The errors of a `<sort>`, `<sortIndices>` or `<shuffle>` whose items are
 * not of one type, decided when the document loads (COLL-4, D41 decision 4,
 * DIAG-7):
 *
 * - `doenet-e0076`: items of more than one type, as a `<number>` and a
 *   `<text>`, or a `<math>` and a `<group>` of several components. Of a
 *   `<tally>` or `<markers>` too, whose categories or markers are of one
 *   type (D45 decision 6): there each component a wrapper of several holds
 *   (a `<group>`) counts on its own, as the tally counts it, and the tag
 *   becomes the error, as a `<sortIndices>` does;
 * - `doenet-e0077`: a `<sort>` or `<sortIndices>` of an item holding
 *   several components (a
 *   `<group>` of several, or the items of a `<repeat>`, `<select>` or
 *   `<conditionalContent>` that each hold several), which has nothing to be
 *   compared by.
 *
 * What an item is follows COLL-4: a child that is a list or a collection is
 * flattened into its items (a list the DoenetML proves empty, `<list/>`,
 * into none, so it adds no type); a wrapper (a `<group>`, an iteration, a pick, a
 * case) is not, and with one component it stands for that component.
 *
 * What a type is follows D46 (`utils/componentKinds.ts`): a value (a
 * `<math>`, a `<text>`, an input) is of its value's type, with integer,
 * number and math one type; an object (a `<point>`, a `<line>`, an `<atom>`)
 * is of its tag, with the tags built on it; and all content (a `<p>`, a
 * `<feedback>`, an `<m>`, a `<label>`) is one type, with an item holding
 * several components. A `<shuffle>` compares nothing, but takes one type all
 * the same, so that the two agree (COLL-4).
 *
 * A `<sort>` or `<sortIndices>` compares values by value, and points and
 * vectors by a coordinate. Other objects, and content, have no value to be
 * compared by, so a sort of them needs `sortByProp`, and without it is
 * `doenet-e0080`.
 *
 * Only what the DoenetML says is read (DIAG-7). An item whose type it does
 * not say (a reference to a property of a composite, the `valueName` of a
 * `<repeat>` whose `for` does not decide it) is left out of the decision,
 * so the error is reported only for the types that are known; and a
 * reference that names nothing is a blank, of no type. A `<slider>` or a
 * `<choiceInput>` is of the type of its value, decided from what is written
 * (`propertyTypesAtLoad.ts`, TYPE, D45), and left out when what is written
 * doesn't decide it. A `<sort>` or
 * `<shuffle>` that is an error is marked
 * (`doenetAttributes.reorderErrorAtLoad`), is not made a list
 * (`listForms.ts`), and shows the same error in place of its items, kept
 * once. A `<sortIndices>`, which sorts as a `<sort>` does but is not a
 * composite, becomes that error itself.
 *
 * A `<repeat>`'s `for` holds one type too (COLL-5, D44), read as a
 * `<shuffle>`'s children are: `doenet-e0081`, reported at the `for`, for
 * items of more than one type, or, with `type` written, an item of another
 * type than it says. The repeat is marked as a `<sort>` is, and shows the
 * error in place of its iterations. The same reading gives the type of the
 * repeat's `valueName` (`repeatValueType`, read by `documentReferents`).
 */
import type { SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { codedDiagnostic } from "../diagnostics";
import { errorComponentState } from "./errors";
import {
    type ReorderErrorAtLoad,
    reorderErrorDiagnostic,
} from "../reorderErrors";
import { documentReferents } from "./valueReferences";
import { staticValueReferenceTarget } from "../valueReference";
import { unwrapSource } from "./convertNormalizedDast";
import { attributeOf, literalText } from "./choiceErrorsAtLoad";
import { sequenceEntryComponentType } from "../sequence";
import { kindOfComponentType } from "../componentKinds";
import { typeHasProperty } from "./typeChangeAtLoad";
import { propertyDifferingOnlyInCase, suggestionArgs } from "./nameCase";

/**
 * An item of a `<sort>` or `<shuffle>`: one component, of the tag `tag`, or
 * an item holding `count` components, which is a `<group>` (`how` is
 * `"group"`) or an item of the collection `tag` (`"item"`), whose
 * components a `<collect>` of `first` collects, if known.
 */
type Item =
    | {
          kind: "one";
          tag: string;
          piece?: string;
          /**
           * The types of its properties decided from what is written
           * (`doenetAttributes.propertyTypes`), which give an input's
           * value its type (a `<slider>`, a `<choiceInput>`)
           */
          propertyTypes?: Record<string, string>;
      }
    | {
          kind: "several";
          tag: string;
          count: number;
          how: "group" | "item";
          first?: string;
          /** what it holds, as written */
          children: (SerializedComponent | string)[];
          /**
           * The option or case of the `<select>` or `<conditionalContent>`
           * `container` it is, the `ordinal`th of its kind, if it is one
           */
          part?: {
              container: SerializedComponent;
              branch: "option" | "case" | "else";
              ordinal: number;
          };
      };

/**
 * The items found, and whether there may be others not known. For the items
 * of a repeat's `for` (`forItemsOf`), `placesKnown`: how many of the first
 * items are known to be in their place as the document runs. `emptyOf`: the
 * entry tags of the typed lists among them the DoenetML proves empty
 * (`<textList/>`), which add no items, so no type beside others (COLL-4),
 * but give the type where nothing else does (`<repeat for="$tl">`).
 * `blank`: a reference among them names nothing (`$nothing`), which adds no
 * item of a type but is a blank a repeat iterates over.
 */
type Items = {
    items: Item[];
    unknown: boolean;
    placesKnown?: number;
    emptyOf?: string[];
    blank?: boolean;
};

const NONE: Items = { items: [], unknown: false };
const UNKNOWN: Items = { items: [], unknown: true };

/**
 * The lists an author fills with what is written in them, so that one with
 * nothing written is empty (others, a `<sequence>`, a `<sampleRandomNumbers>`,
 * make their entries from their attributes).
 */
const AUTHORED_LISTS = new Set([
    "mathList",
    "numberList",
    "textList",
    "booleanList",
    "intervalList",
    "pointList",
    "vectorList",
]);

/** The composites that reorder their items, which are flattened. */
const REORDERED = new Set(["sort", "shuffle"]);

/**
 * The components that take items of one type: those that reorder them, and
 * a `<tally>` and `<markers>`, whose categories or markers are of one type
 * (D45 decision 6).
 */
const CHECKED = new Set(["sort", "sortIndices", "shuffle", "tally", "markers"]);

/** The types a `<repeat>`'s `type` gives the text in its `for` (the sugar's). */
const REPEAT_TYPES = ["math", "text", "number", "boolean"];

/** The components that order their items (the message speaks of sorting). */
const ORDERS = new Set(["sort", "sortIndices", "shuffle"]);

/** The components that compare their items, and so take no item of several. */
const SORTS = new Set(["sort", "sortIndices"]);

/**
 * What the items of a collection are, read from the DoenetML (COLL-4,
 * COLL-5), with `referents` the document's (`documentReferents`): the
 * reading a `<sort>`, `<shuffle>` and a repeat's `for` share.
 */
export function itemReader({
    componentInfoObjects,
    referents,
}: {
    componentInfoObjects: ComponentInfoObjects;
    referents: ReturnType<typeof documentReferents>;
}) {
    const { componentsByIdx, copiesByCreatedIdx, referentType, referentClass } =
        referents;
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;

    function isComposite(componentType: string) {
        return componentInfoObjects.isCompositeComponent({
            componentType,
            includeNonStandard: true,
        });
    }

    function inherits(componentType: string, base: string) {
        return componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: base,
        });
    }

    /**
     * The one type an item is of (D46): a value's type (`math`, `text`,
     * `boolean`), an object's tag, or `content`, which an item holding
     * several components is too. `undefined` when the DoenetML doesn't say.
     */
    function typeOf(item: Item) {
        return item.kind === "several"
            ? "content"
            : kindOfComponentType(
                  item.tag,
                  componentInfoObjects,
                  undefined,
                  item.propertyTypes,
              )?.type;
    }

    /** Whether `item` is one component of a tag built on `base`. */
    function isOf(item: Item, base: string) {
        return item.kind === "one" && inherits(item.tag, base);
    }

    // Matched exactly, as a tag is (NAME-0, D51), and a tag written as a
    // value (`<collect componentType>`, D62), which was given the tag's
    // spelling before the document loads if written in another case.
    function canonical(type: string | undefined) {
        return type === undefined
            ? undefined
            : componentInfoObjects.componentTypeAsWritten(type);
    }

    /** The tag of the entries of the list `component`, if known. */
    function entryTag(component: SerializedComponent): string | undefined {
        const componentClass = allClasses[component.componentType];
        if (componentClass?.listEntryTypeAttribute !== undefined) {
            return sequenceEntryComponentType(
                attributeOf(component, componentClass.listEntryTypeAttribute),
            );
        }
        return componentClass?.listEntryComponentType;
    }

    function merge(into: Items, more: Items) {
        into.items.push(...more.items);
        into.unknown ||= more.unknown;
        if (more.emptyOf?.length) {
            into.emptyOf = [...(into.emptyOf ?? []), ...more.emptyOf];
        }
        if (more.blank) {
            into.blank = true;
        }
    }

    /**
     * The tag `found` gives a type by where it has no items: the entry tag
     * its typed empty lists share (`emptyOf`), if they share one type, and
     * nothing else may be there. Tags of one type that differ (a
     * `<numberList/>` and a `<mathList/>`) give that type's own tag
     * (`math`), whichever comes first.
     */
    function emptyTag(found: Items): string | undefined {
        if (found.unknown || found.items.length > 0 || !found.emptyOf?.length) {
            return undefined;
        }
        const keys = new Set(
            found.emptyOf.map((tag) => typeOf({ kind: "one", tag })),
        );
        if (keys.size !== 1 || keys.has(undefined)) {
            return undefined;
        }
        if (new Set(found.emptyOf).size === 1) {
            return found.emptyOf[0];
        }
        const [key] = [...keys] as string[];
        return allClasses[key] !== undefined ? key : undefined;
    }

    /** The items `children`, written in a collection, are together. */
    function itemsOfChildren(
        children: (SerializedComponent | string)[],
        seen: Set<number>,
    ): Items {
        const result: Items = { items: [], unknown: false };
        for (const child of children) {
            // Text is either split into components by the sugar, or blank,
            // or left out, with `doenet-w0015`.
            if (typeof child === "object") {
                merge(result, itemsOf(child, seen));
            }
        }
        return result;
    }

    /**
     * The children of a case or an option, through the `<group>` with no
     * attributes that its sugar wraps them in.
     */
    function withoutSugarGroup(children: (SerializedComponent | string)[]) {
        const shown = children.filter(
            (child) => typeof child !== "string" || child.trim() !== "",
        );
        const [only] = shown;
        if (
            shown.length === 1 &&
            typeof only === "object" &&
            only.componentType === "group" &&
            Object.keys(only.attributes ?? {}).length === 0
        ) {
            return only.children;
        }
        return children;
    }

    /**
     * The items a wrapper holding `children` is: none, what its one
     * component is (it stands for it), or one item holding several.
     */
    function wrapperItems(
        children: (SerializedComponent | string)[],
        how: "group" | "item",
        tag: string,
        seen: Set<number>,
    ): Items {
        const held = children.filter((child) =>
            typeof child === "string"
                ? child.trim() !== ""
                : child.componentType !== "setup" &&
                  child.componentType !== "_repeatSetup",
        );
        if (
            held.some(
                (child) =>
                    typeof child === "object" &&
                    child.componentType === "_error",
            )
        ) {
            return UNKNOWN;
        }
        if (held.length === 0) {
            return NONE;
        }
        if (held.length > 1) {
            // The tag a `<collect>` of the components the message suggests
            // collects: one every component is of, where there is one (a
            // `<number>` beside an `<integer>`, which a `<collect>` of
            // integers would leave out), else the first component's (no
            // `<collect>` collects a piece of text). A `<collect>` collects
            // the components of a `<group>` inside too.
            const tags = held.flatMap((child) => {
                if (typeof child !== "object") {
                    return [];
                }
                const item = itemsOf(child as SerializedComponent, seen)
                    .items[0];
                return item?.kind === "one"
                    ? [item.tag]
                    : item?.first !== undefined
                      ? [item.first]
                      : [];
            });
            const collected =
                tags.find((base) => tags.every((t) => inherits(t, base))) ??
                tags[0];
            return {
                items: [
                    {
                        kind: "several",
                        tag,
                        count: held.length,
                        how,
                        ...(collected !== undefined
                            ? { first: collected }
                            : {}),
                        children: held,
                    },
                ],
                unknown: false,
            };
        }
        const [only] = held;
        return typeof only === "string"
            ? { items: [{ kind: "one", tag: "text" }], unknown: false }
            : itemsOf(only, seen);
    }

    /**
     * Whether `component` is a `<list>` with no `type` that the DoenetML
     * proves empty (`<list/>`, or one holding only such lists), as
     * `listTypesAtLoad.ts` marks it (`doenetAttributes.emptyWithNoType`): it
     * holds no items and says no type, so it adds no type (COLL-4).
     */
    function isEmptyWithNoType(component: SerializedComponent): boolean {
        return component.doenetAttributes?.emptyWithNoType === true;
    }

    /**
     * Whether `component` is a list the DoenetML proves empty: one with no
     * `type` so marked (`isEmptyWithNoType`), or a list an author fills
     * (`AUTHORED_LISTS`, `<list type="text">` once typed) holding only
     * blank text and such lists, or references naming one. A list holding
     * a `<sequence>`, a `<repeat>` or a reference to anything else (one
     * that names nothing is a blank entry), of any length, is not.
     */
    function isProvenEmptyList(
        component: SerializedComponent,
        seen: Set<number>,
    ): boolean {
        if (isEmptyWithNoType(component)) {
            return true;
        }
        if (
            !AUTHORED_LISTS.has(component.componentType) ||
            component.extending !== undefined ||
            seen.has(component.componentIdx)
        ) {
            return false;
        }
        seen = new Set(seen).add(component.componentIdx);
        return (component.children ?? []).every((child) => {
            if (typeof child === "string") {
                return child.trim() === "";
            }
            let target: SerializedComponent | undefined = child;
            if (child.componentType === "_copy") {
                const ref: any =
                    child.extending &&
                    child.attributes?._createComponentOfType === undefined &&
                    !hasOwnChildren(child)
                        ? unwrapSource(child.extending as any)
                        : undefined;
                target =
                    ref && ref.nodeIdx >= 0 && !ref.unresolvedPath?.length
                        ? (componentsByIdx.get(ref.nodeIdx) ??
                          copiesByCreatedIdx.get(ref.nodeIdx))
                        : undefined;
            }
            return target !== undefined && isProvenEmptyList(target, seen);
        });
    }

    /** The items `component`, written in a collection, is. */
    function itemsOf(component: SerializedComponent, seen: Set<number>): Items {
        const idx = component.componentIdx;
        if (seen.has(idx)) {
            return UNKNOWN;
        }
        seen = new Set(seen).add(idx);
        const type = component.componentType;
        if (type === "_error") {
            return UNKNOWN;
        }
        if (type === "_copy") {
            return itemsOfCopy(component, seen);
        }
        if (type === "_placeholder") {
            // the value of a repeat, of the type its `type` gives
            const valueType = referentType(idx);
            return valueType === undefined
                ? UNKNOWN
                : { items: [{ kind: "one", tag: valueType }], unknown: false };
        }
        if (component.extending !== undefined) {
            return UNKNOWN;
        }
        if (REORDERED.has(type)) {
            // flattened into its items, unless it is an error itself
            return component.doenetAttributes?.reorderErrorAtLoad
                ? UNKNOWN
                : itemsOfChildren(component.children ?? [], seen);
        }
        if (type === "list") {
            // a `<list>` of objects or content (one of values is made a
            // typed list when the document loads, before this is read),
            // flattened into its items
            return itemsOfChildren(component.children ?? [], seen);
        }
        if (type === "group") {
            return wrapperItems(
                component.children ?? [],
                "group",
                "group",
                seen,
            );
        }
        if (
            type === "repeat" &&
            component.doenetAttributes?.reorderErrorAtLoad
        ) {
            // its `for` in error: it shows the error
            return UNKNOWN;
        }
        if (type === "repeat" || type === "repeatForSequence") {
            // each iteration is a wrapper of the template
            return wrapperItems(component.children ?? [], "item", type, seen);
        }
        if (type === "select" || type === "conditionalContent") {
            // each pick or case shown is a wrapper of what it holds
            const result: Items = { items: [], unknown: false };
            let ordinal = 0;
            for (const part of component.children ?? []) {
                if (typeof part !== "object") {
                    continue;
                }
                if (
                    part.componentType !== "option" &&
                    part.componentType !== "case"
                ) {
                    return UNKNOWN;
                }
                const isElse =
                    part.componentType === "case" &&
                    attributeOf(part, "condition") === undefined;
                if (!isElse) {
                    ordinal++;
                }
                const found = wrapperItems(
                    withoutSugarGroup(part.children ?? []),
                    "item",
                    type,
                    seen,
                );
                merge(result, {
                    ...found,
                    // which part each is, for the messages of a repeat
                    // over them
                    items: found.items.map((item) =>
                        item.kind === "several" && item.part === undefined
                            ? {
                                  ...item,
                                  part: {
                                      container: component,
                                      branch: isElse
                                          ? "else"
                                          : type === "select"
                                            ? "option"
                                            : "case",
                                      ordinal: isElse ? 1 : ordinal,
                                  },
                              }
                            : item,
                    ),
                });
            }
            return result;
        }
        if (type === "collect") {
            const attribute = attributeOf(component, "componentType");
            const written = canonical(
                attribute === undefined ? undefined : literalText(attribute),
            );
            if (
                written === undefined ||
                isComposite(written) ||
                allClasses[written]?.listEntryComponentType !== undefined
            ) {
                return UNKNOWN;
            }
            return { items: [{ kind: "one", tag: written }], unknown: false };
        }
        if (allClasses[type]?.listEntryComponentType !== undefined) {
            // a list, flattened into its entries; one the DoenetML proves
            // empty adds none, so adds no type beside others (COLL-4), and
            // gives the type it says only where nothing else does
            // (`emptyOf`)
            if (isEmptyWithNoType(component)) {
                return NONE;
            }
            const tag = entryTag(component);
            if (tag !== undefined && isProvenEmptyList(component, new Set())) {
                return { items: [], unknown: false, emptyOf: [tag] };
            }
            return tag === undefined
                ? UNKNOWN
                : { items: [{ kind: "one", tag }], unknown: false };
        }
        if (isComposite(type)) {
            return UNKNOWN;
        }
        // A component made from a piece of text the author wrote (`z` of
        // `<sort>$m z</sort>`) is named by that text.
        const piece = component.doenetAttributes?.textPiece;
        const propertyTypes = component.doenetAttributes?.propertyTypes;
        return {
            items: [
                {
                    kind: "one",
                    tag: type,
                    ...(typeof piece === "string" && piece !== ""
                        ? { piece }
                        : {}),
                    ...(propertyTypes ? { propertyTypes } : {}),
                },
            ],
            unknown: false,
        };
    }

    /** The items a reference, or an `extend` or `copy` written as a tag, is. */
    function itemsOfCopy(copy: SerializedComponent, seen: Set<number>): Items {
        if (!copy.extending) {
            return UNKNOWN;
        }
        const createdType = copy.attributes?._createComponentOfType;
        const written = canonical(
            createdType === undefined ? undefined : literalText(createdType),
        );
        if (written !== undefined && !isComposite(written)) {
            const entry = allClasses[written]?.listEntryComponentType;
            const propertyTypes = copy.doenetAttributes?.propertyTypes;
            return {
                items: [
                    {
                        kind: "one",
                        tag: entry ?? written,
                        ...(propertyTypes && entry === undefined
                            ? { propertyTypes }
                            : {}),
                    },
                ],
                unknown: false,
            };
        }
        if (hasOwnChildren(copy)) {
            // `<group extend="$g">…</group>` holds what `g` holds and the
            // children it adds
            const children = groupChildren(copy, seen);
            return children === undefined
                ? UNKNOWN
                : wrapperItems(children, "group", "group", seen);
        }
        const ref: any = unwrapSource(copy.extending as any);
        if (!ref) {
            return UNKNOWN;
        }
        if (ref.nodeIdx < 0) {
            // names nothing: a blank, of no type, which a repeat iterates
            // over
            return { items: [], unknown: false, blank: true };
        }
        const path = ref.unresolvedPath ?? [];
        if (
            path.length === 1 &&
            path[0].name === "" &&
            path[0].index?.length === 1
        ) {
            // An index into a `<list>` of objects or content (`$l[2]`) is
            // one of its items, which are all of one type, so is read as its
            // first item.
            const listNode =
                componentsByIdx.get(ref.nodeIdx) ??
                copiesByCreatedIdx.get(ref.nodeIdx);
            if (listNode?.componentType === "list") {
                const listItems = itemsOf(listNode, seen);
                return listItems.unknown || listItems.items.length === 0
                    ? UNKNOWN
                    : { items: [listItems.items[0]], unknown: false };
            }
        }
        if (path.length > 0) {
            const targetType = referentType(ref.nodeIdx);
            if (targetType === undefined) {
                return UNKNOWN;
            }
            const targetClass = referentClass(ref.nodeIdx, targetType);
            if (targetClass === undefined) {
                return UNKNOWN;
            }
            const target = staticValueReferenceTarget({
                targetComponentType: targetType,
                targetClass,
                unresolvedPath: path,
                componentInfoObjects,
                // a property whose type the DoenetML decides
                // (`$s.value` of a `<slider>`)
                propertyTypes: (
                    componentsByIdx.get(ref.nodeIdx) ??
                    copiesByCreatedIdx.get(ref.nodeIdx)
                )?.doenetAttributes?.propertyTypes,
            });
            return target
                ? {
                      items: [{ kind: "one", tag: target.valueComponentType }],
                      unknown: false,
                  }
                : UNKNOWN;
        }
        const node =
            componentsByIdx.get(ref.nodeIdx) ??
            copiesByCreatedIdx.get(ref.nodeIdx);
        if (node === undefined) {
            return UNKNOWN;
        }
        // A reference to a tag that gives a value of its own, as an input
        // does (`$m` of a `<mathInput>` is its math), is that value, also
        // when the tag is made with `extend` or `copy` (`<slider name="s2"
        // extend="$s"/>`), which says its tag.
        const targetType = referentType(ref.nodeIdx);
        if (
            targetType !== undefined &&
            (node.componentType !== "_copy" ||
                node.attributes?._createComponentOfType !== undefined) &&
            !isComposite(targetType) &&
            allClasses[targetType]?.listEntryComponentType === undefined
        ) {
            const target = staticValueReferenceTarget({
                targetComponentType: targetType,
                unresolvedPath: null,
                componentInfoObjects,
                // its value's type, where the DoenetML decides it (a
                // `<slider>` of texts)
                propertyTypes: node.doenetAttributes?.propertyTypes,
            });
            if (target?.fromImplicitProp) {
                return {
                    items: [{ kind: "one", tag: target.valueComponentType }],
                    unknown: false,
                };
            }
        }
        return itemsOf(node, seen);
    }

    /** Whether the copy `copy` is written with children it adds. */
    function hasOwnChildren(copy: SerializedComponent) {
        return (copy.children ?? []).some((child) =>
            typeof child === "string" ? child.trim() !== "" : true,
        );
    }

    /**
     * What the `<group>` `node` holds, written as a group or as an `extend`
     * or `copy` of one (with the children it adds after those of the one it
     * copies); `undefined` if it is not one, or that isn't written.
     */
    function groupChildren(
        node: SerializedComponent,
        seen: Set<number>,
    ): (SerializedComponent | string)[] | undefined {
        if (node.componentType === "group" && node.extending === undefined) {
            return node.children ?? [];
        }
        if (node.componentType !== "_copy" || !node.extending) {
            return undefined;
        }
        const createdType = node.attributes?._createComponentOfType;
        if (
            createdType === undefined ||
            canonical(literalText(createdType)) !== "group"
        ) {
            return undefined;
        }
        const ref: any = unwrapSource(node.extending as any);
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            (ref.unresolvedPath ?? []).length > 0 ||
            seen.has(ref.nodeIdx)
        ) {
            return undefined;
        }
        const target =
            componentsByIdx.get(ref.nodeIdx) ??
            copiesByCreatedIdx.get(ref.nodeIdx);
        const held =
            target === undefined
                ? undefined
                : groupChildren(target, new Set(seen).add(ref.nodeIdx));
        return held === undefined
            ? undefined
            : [...held, ...(node.children ?? [])];
    }

    /** How an item is named in a message, as fluent arguments. */
    function describe(item: Item, prefix: string) {
        return item.kind === "one"
            ? {
                  [`${prefix}Kind`]: item.piece === undefined ? "one" : "piece",
                  [prefix]: item.tag,
                  [`${prefix}Count`]: 1,
                  [`${prefix}Piece`]: item.piece ?? "",
              }
            : {
                  [`${prefix}Kind`]: item.how,
                  [prefix]: item.tag,
                  [`${prefix}Count`]: item.count,
                  [`${prefix}Piece`]: "",
              };
    }

    /**
     * The `type` written on the `<repeat>` `repeat`, which types the text
     * written in its `for` (`math`, `number`, `text` or `boolean`, as the
     * sugar reads it), `undefined` if not written, or `null` if written as
     * other than one of those, which the sugar reads as `math`.
     */
    function typeWrittenOn(repeat: SerializedComponent) {
        const attribute = attributeOf(repeat, "type");
        if (attribute === undefined) {
            return undefined;
        }
        // as the sugar reads it (`repeatSugar` in the parser)
        const type = literalText(attribute);
        return type !== undefined && REPEAT_TYPES.includes(type) ? type : null;
    }

    /**
     * The items of the `for` of the `<repeat>` `repeat` (COLL-5), as for a
     * `<shuffle>`: a list or collection flattened, a wrapper of one
     * standing for it, a wrapper of several one item. A component the sugar
     * made from text written in `for` is named by that text. `undefined` if
     * it has no `for` written as a component.
     */
    function forItemsOf(repeat: SerializedComponent): Items | undefined {
        const forAttribute: any = attributeOf(repeat, "for");
        const children: (SerializedComponent | string)[] | undefined =
            forAttribute?.type === "component"
                ? forAttribute.component?.children
                : forAttribute?.type === "unresolved"
                  ? forAttribute.children
                  : undefined;
        if (!Array.isArray(children)) {
            return undefined;
        }
        const result: Items = { items: [], unknown: false };
        // An item's place is known only while each entry of `for` before it,
        // and its own, names a group written with several components, each
        // always there (`$g`, `namesGroupOfSeveral`): anything else may make a number of
        // items, or an order, decided as the document runs (a repeat, a
        // select, a shuffle, a blank).
        let placesKnown: number | undefined = 0;
        for (const child of children) {
            if (typeof child !== "object") {
                continue;
            }
            const more = itemsOf(child, new Set());
            if (
                placesKnown !== undefined &&
                !more.unknown &&
                more.items.length === 1 &&
                namesGroupOfSeveral(child)
            ) {
                placesKnown++;
            } else {
                result.placesKnown ??= placesKnown;
                placesKnown = undefined;
            }
            if (
                child.componentType !== "_copy" &&
                more.items.length === 1 &&
                more.items[0].kind === "one" &&
                (child.children ?? []).every(
                    (piece) => typeof piece === "string",
                )
            ) {
                // text written in `for`, which the sugar made a component
                // of the repeat's `type`
                more.items[0] = {
                    ...more.items[0],
                    piece: (child.children as string[]).join("").trim(),
                };
            }
            merge(result, more);
        }
        result.placesKnown ??= placesKnown;
        return result;
    }

    /**
     * Whether `child`, an entry of a repeat's `for`, is a reference with
     * nothing after the name to a `<group>` written with several
     * components, none a reference or a composite, which is one item, in
     * its place, however the document runs.
     */
    function namesGroupOfSeveral(child: SerializedComponent) {
        if (child.componentType !== "_copy" || !child.extending) {
            return false;
        }
        const ref: any = unwrapSource(child.extending as any);
        if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length > 0) {
            return false;
        }
        const node = componentsByIdx.get(ref.nodeIdx);
        if (node?.componentType !== "group" || node.extending !== undefined) {
            return false;
        }
        const held = (node.children ?? []).filter((child) =>
            typeof child === "string"
                ? child.trim() !== ""
                : child.componentType !== "setup",
        );
        // each always there: not a reference or a composite, which may
        // hold none as the document runs (a `<conditionalContent>` with no
        // case true), so that the group stays one item
        return (
            held.length > 1 &&
            held.every(
                (child) =>
                    typeof child === "string" ||
                    (child.componentType !== "_copy" &&
                        !isComposite(child.componentType)),
            )
        );
    }

    /**
     * The error of the `<repeat>` `repeat` whose `for` does not hold items
     * of one type (COLL-5, D44): `doenet-e0081`, for items of more than
     * one type, or, with `type` written, an item of another type. Text
     * written in `for` is of the repeat's `type` (`math` if not written).
     * Only the types the DoenetML gives are compared (DIAG-7).
     */
    function repeatForError(
        repeat: SerializedComponent,
    ): ReorderErrorAtLoad | undefined {
        const found = forItemsOf(repeat);
        if (!found) {
            return undefined;
        }
        const written = typeWrittenOn(repeat);
        const writtenKey =
            typeof written === "string"
                ? kindOfComponentType(written, componentInfoObjects)?.type
                : undefined;
        if (writtenKey !== undefined) {
            const other = found.items.find((item) => {
                const key = typeOf(item);
                return key !== undefined && key !== writtenKey;
            });
            if (other) {
                return {
                    code: "doenet-e0081",
                    args: {
                        reason: "type",
                        type: written as string,
                        ...describe(other, "first"),
                        ...describe(other, "second"),
                        suggestText: "no",
                    },
                };
            }
            return undefined;
        }
        const firstOfType = new Map<string, Item>();
        for (const item of found.items) {
            const key = typeOf(item);
            if (key !== undefined && !firstOfType.has(key)) {
                firstOfType.set(key, item);
            }
        }
        if (firstOfType.size < 2) {
            return undefined;
        }
        const [[, first], [, second]] = [...firstOfType.entries()];
        // Text beside a text is read as a math unless `type="text"` says
        // otherwise (D44 decision 4).
        const isPiece = (item: Item) =>
            item.kind === "one" && item.piece !== undefined;
        const suggestText =
            (isPiece(first) && typeOf(second) === "text") ||
            (isPiece(second) && typeOf(first) === "text");
        return {
            code: "doenet-e0081",
            args: {
                reason: "mix",
                type: "",
                ...describe(first, "first"),
                ...describe(second, "second"),
                suggestText: suggestText ? "yes" : "no",
            },
        };
    }

    /**
     * The tag `$v` is, for `v` the `valueName` of the `<repeat>` `repeat`,
     * decided from its `for` (COLL-5, D44 decisions 2 and 3): the tag its
     * items share, or, for values of one type, the widest (integer, then
     * number, then math), and for objects of tags built on one, that one.
     * `undefined` when the DoenetML doesn't decide it: an item whose type
     * it doesn't give, a `for` in error, items of several components or
     * content of several tags.
     */
    function repeatValueType(repeat: SerializedComponent): string | undefined {
        const found = forItemsOf(repeat);
        if (!found) {
            return undefined;
        }
        // only lists proven empty (`<textList/>`, `<list/>`): the `type`
        // written on the repeat, which types every item (D44 decision 4),
        // so that `type="math"` over an empty `<textList>` is of maths and
        // `type="text"` over an empty `<list>` of texts; if none is
        // written, the type of the typed ones (`emptyTag`), as a list of
        // them alone is. Not with a reference that names nothing
        // (`$nothing`): the repeat iterates over it as a blank, of no type,
        // whatever `type` says.
        if (!found.unknown && found.items.length === 0) {
            if (found.blank) {
                return undefined;
            }
            const written = typeWrittenOn(repeat);
            return written === undefined
                ? emptyTag(found)
                : (written ?? undefined);
        }
        if (
            found.unknown ||
            found.items.length === 0 ||
            repeatForError(repeat) !== undefined
        ) {
            return undefined;
        }
        const tags = new Set<string>();
        for (const item of found.items) {
            if (item.kind !== "one" || typeOf(item) === undefined) {
                return undefined;
            }
            tags.add(item.tag);
        }
        if (tags.size === 1) {
            return [...tags][0];
        }
        const key = typeOf(found.items[0])!;
        if (key === "math") {
            for (const widest of ["integer", "number"]) {
                if ([...tags].every((tag) => inherits(tag, widest))) {
                    return widest;
                }
            }
            return "math";
        }
        return key === "content" ? undefined : key;
    }

    /**
     * The items `items`, with each that holds several components (a
     * `<group>`, an iteration) replaced by the items of what it holds, as a
     * `<tally>` or `<markers>` reads each component a wrapper holds.
     */
    function eachComponent(items: Items, seen: Set<number>): Items {
        const result: Items = {
            items: [],
            unknown: items.unknown,
            ...(items.emptyOf ? { emptyOf: items.emptyOf } : {}),
        };
        for (const item of items.items) {
            if (item.kind === "one") {
                result.items.push(item);
                continue;
            }
            merge(
                result,
                eachComponent(itemsOfChildren(item.children, seen), seen),
            );
        }
        return result;
    }

    return {
        itemsOf,
        itemsOfChildren,
        eachComponent,
        emptyTag,
        typeOf,
        isOf,
        inherits,
        canonical,
        describe,
        forItemsOf,
        repeatForError,
        repeatValueType,
    };
}

/**
 * Mark each `<sort>` and `<shuffle>` among `serializedComponents` whose
 * items are not of one type, and each `<repeat>` whose `for` does not hold
 * one type, make each `<sortIndices>`, `<tally>` or `<markers>` whose items
 * are not of one type its error, and return the error, to report now.
 */
export function checkReorderedItemsAtLoad({
    serializedComponents,
    componentInfoObjects,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}) {
    const diagnostics: ReturnType<typeof codedDiagnostic>[] = [];
    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const {
        itemsOfChildren,
        eachComponent,
        typeOf,
        isOf,
        describe,
        repeatForError,
    } = itemReader({
        componentInfoObjects,
        referents,
    });

    /**
     * The error of the `<sort>`, `<sortIndices>` or `<shuffle>` `component`,
     * if any.
     */
    function reorderError(
        component: SerializedComponent,
    ): ReorderErrorAtLoad | undefined {
        const written = itemsOfChildren(component.children ?? [], new Set());
        // A `<tally>` or `<markers>` reads each component a wrapper holds
        // (a `<group>` of a number and a text), so each counts on its own
        // (D45 decision 6, #2606 item 6).
        const { items } = ORDERS.has(component.componentType)
            ? written
            : eachComponent(written, new Set());
        if (SORTS.has(component.componentType)) {
            const several = items.find((item) => item.kind === "several");
            if (several?.kind === "several") {
                return {
                    code: "doenet-e0077",
                    args: {
                        component: component.componentType,
                        ...describe(several, "item"),
                        // what the `<collect>` suggested collects
                        firstType: several.first ?? "number",
                    },
                };
            }
        }
        const firstOfType = new Map<string, Item>();
        for (const item of items) {
            const key = typeOf(item);
            if (key !== undefined && !firstOfType.has(key)) {
                firstOfType.set(key, item);
            }
        }
        if (firstOfType.size < 2) {
            return firstOfType.size === 1 && SORTS.has(component.componentType)
                ? sortByPropError(component, [...firstOfType.entries()][0])
                : undefined;
        }
        let [[firstKey, first], [secondKey, second]] = [
            ...firstOfType.entries(),
        ];
        // Content an author may take for a value (D46): an `<m>` beside a
        // math, or a `<label>` beside a text, which a `<math>` or `<text>`
        // around it makes one type. Name that one, and say so.
        let wrap: "m" | "label" | "no" = "no";
        const pair = new Set([firstKey, secondKey]);
        for (const [tag, valueType] of [
            ["m", "math"],
            ["label", "text"],
        ] as const) {
            if (
                ORDERS.has(component.componentType) &&
                pair.has("content") &&
                pair.has(valueType)
            ) {
                const wrapped = items.find((item) => isOf(item, tag));
                if (wrapped) {
                    wrap = tag;
                    if (firstKey === "content") {
                        first = wrapped;
                    } else {
                        second = wrapped;
                    }
                }
            }
        }
        // `type` says how to read text the author wrote, as a number, math,
        // text or boolean. It helps only when the text is beside an item
        // of a number, math or text, which any text reads as: not one with
        // no value to compare (`<p>`), a point or vector, a boolean, which
        // reads only `true` or `false` (`3` beside it is a number, and
        // `type="boolean"` would read it as one), or a group of several.
        const isPiece = (item: Item) =>
            item.kind === "one" && item.piece !== undefined;
        const typeCanRead = (item: Item) =>
            item.kind === "one" && ["math", "text"].includes(typeOf(item)!);
        const suggestType =
            (isPiece(first) && typeCanRead(second)) ||
            (isPiece(second) && typeCanRead(first));
        return {
            code: "doenet-e0076",
            args: {
                component: component.componentType,
                ...describe(first, "first"),
                ...describe(second, "second"),
                suggestType: suggestType ? "yes" : "no",
                wrap,
                mTag:
                    wrap === "m"
                        ? [first, second].find((item) => isOf(item, "m"))!.tag
                        : "m",
            },
        };
    }

    /**
     * The error of a `<sort>` or `<sortIndices>` `component` of items of the
     * one type `type`, first `item`, if it has nothing to compare them by:
     * content, or objects other than points and vectors, with no
     * `sortByProp`, or one written blank (D46).
     */
    function sortByPropError(
        component: SerializedComponent,
        [type, item]: [string, Item],
    ): ReorderErrorAtLoad | undefined {
        // A `sortByProp` written blank (`sortByProp=""`) names no property,
        // and the sort compares nothing by it, so it is as if not written.
        const sortByProp = attributeOf(component, "sortByProp");
        if (
            item.kind !== "one" ||
            (sortByProp !== undefined && literalText(sortByProp)?.trim() !== "")
        ) {
            return undefined;
        }
        const kind = kindOfComponentType(
            item.tag,
            componentInfoObjects,
            undefined,
            item.propertyTypes,
        )?.kind;
        if (
            kind === "value" ||
            kind === undefined ||
            type === "point" ||
            type === "vector"
        ) {
            return undefined;
        }
        const info: any =
            componentInfoObjects.publicStateVariableInfo[item.tag];
        return {
            code: "doenet-e0080",
            args: {
                component: component.componentType,
                item: item.tag,
                kind,
                suggestText:
                    kind === "content" &&
                    info?.stateVariableDescriptions?.text !== undefined
                        ? "yes"
                        : "no",
            },
        };
    }

    /**
     * `doenet-w0198` for a `<sort>` or `<sortIndices>` `component` whose
     * `sortByProp` names no property of an item it sorts (DIAG-3, #2627
     * item 5): the sort can't compare its items by it, which the author
     * would otherwise not be told. An item made from text the author wrote
     * (`<sort sortByProp="x">3 1 2</sort>`, whose pieces are numbers) is
     * read too (#2627 item 13). Only items the DoenetML says the tag of are
     * read, as for the errors above, and a `sortByProp` that isn't written
     * as text isn't checked (one written as a reference is an error,
     * `doenet-e0090`).
     *
     * A `sortByProp` is a name, matched exactly (NAME-0, D62). One that
     * names, in another case, a property every item read has in one
     * spelling (`sortByProp="X"` of points) is applied in that spelling for
     * this release, with `doenet-w0197`, as an attribute in another case is
     * (D51): the value is rewritten here, before the sort reads it. Where
     * the items don't agree on one, it is `doenet-w0198`, suggesting the
     * spelling of the first item lacking it, if it has one.
     */
    function sortByPropWarning(component: SerializedComponent) {
        const attribute: any = component.attributes?.sortByProp;
        const propName =
            attribute === undefined ? undefined : literalText(attribute);
        if (!propName) {
            return undefined;
        }
        const { items } = itemsOfChildren(component.children ?? [], new Set());
        const read = items.filter(
            (item): item is Item & { kind: "one" } =>
                item.kind === "one" &&
                item.tag in componentInfoObjects.allComponentClasses,
        );
        const lacking = read.find(
            (item) =>
                !typeHasProperty({
                    componentType: item.tag,
                    propName,
                    componentInfoObjects,
                }),
        );
        if (lacking === undefined) {
            return undefined;
        }
        const suggestionFor = (tag: string) =>
            propertyDifferingOnlyInCase({
                propName,
                componentTypes: [tag],
                componentInfoObjects,
                // named alone, so an entry by its name (`x1`)
                entriesByIndex: false,
            });
        const suggestion = suggestionFor(lacking.tag);
        const position = attribute.position ?? component.position;
        const sourceDoc = attribute.sourceDoc ?? component.sourceDoc;
        if (
            suggestion !== undefined &&
            attribute.type === "primitive" &&
            read.every(
                (item) =>
                    typeHasProperty({
                        componentType: item.tag,
                        propName: suggestion,
                        componentInfoObjects,
                    }) &&
                    !typeHasProperty({
                        componentType: item.tag,
                        propName,
                        componentInfoObjects,
                    }),
            )
        ) {
            attribute.primitive = { ...attribute.primitive, value: suggestion };
            return codedDiagnostic({
                type: "warning",
                code: "doenet-w0197",
                args: {
                    kind: "value",
                    attribute: "sortByProp",
                    value: propName,
                    suggestion,
                    componentType: component.componentType,
                },
                position,
                sourceDoc,
            });
        }
        return codedDiagnostic({
            type: "warning",
            code: "doenet-w0198",
            args: {
                component: component.componentType,
                property: propName,
                item: lacking.tag,
                ...suggestionArgs(suggestion),
            },
            position,
            sourceDoc,
        });
    }

    const seen = new Set<SerializedComponent>();
    function visit(components: (SerializedComponent | string)[]) {
        for (const component of components) {
            if (typeof component !== "object" || seen.has(component)) {
                continue;
            }
            seen.add(component);
            // Inner ones first, so that one in error is not read again as
            // the items of the one holding it.
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    visit([attr.component]);
                } else if (Array.isArray(attr.children)) {
                    visit(attr.children);
                }
            }
            visit(component.children ?? []);
            if (
                component.componentType === "repeat" &&
                component.extending === undefined
            ) {
                // A repeat's `for` holds one type (COLL-5): one that does
                // not is an error at the `for`, shown in place of the
                // iterations.
                const mark = repeatForError(component);
                if (mark) {
                    const forAttribute: any = attributeOf(component, "for");
                    mark.position =
                        forAttribute?.position ??
                        forAttribute?.component?.position ??
                        component.position;
                    diagnostics.push({
                        ...reorderErrorDiagnostic(mark),
                        position: mark.position,
                        sourceDoc: component.sourceDoc,
                    });
                    component.doenetAttributes = {
                        ...component.doenetAttributes,
                        reorderErrorAtLoad: mark,
                    };
                }
            }
            if (
                CHECKED.has(component.componentType) &&
                component.extending === undefined
            ) {
                const mark = reorderError(component);
                const warning =
                    mark || !SORTS.has(component.componentType)
                        ? undefined
                        : sortByPropWarning(component);
                if (warning) {
                    diagnostics.push(warning);
                }
                if (mark) {
                    const diagnostic = {
                        ...reorderErrorDiagnostic(mark),
                        position: component.position,
                        sourceDoc: component.sourceDoc,
                    };
                    diagnostics.push(diagnostic);
                    if (REORDERED.has(component.componentType)) {
                        component.doenetAttributes = {
                            ...component.doenetAttributes,
                            reorderErrorAtLoad: mark,
                        };
                    } else {
                        // A `<sortIndices>`, `<tally>` or `<markers>` is not
                        // a composite, to show the error in place of its
                        // items: it becomes the error, kept once when the
                        // `_error` is made.
                        component.componentType = "_error";
                        component.state = errorComponentState(
                            diagnostic.message,
                            diagnostic,
                        );
                        component.attributes = {};
                        component.children = [];
                        // its `numItems` is a blank, with nothing more
                        // reported (`replacementFromProp`)
                        component.doenetAttributes = {
                            reorderErrorAtLoad: mark,
                        };
                        delete (component as any).variants;
                    }
                }
            }
        }
    }
    visit(serializedComponents);
    return diagnostics;
}
