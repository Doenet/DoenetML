import { serializedAttributeComponent } from "../literalAttribute";
/**
 * The pass that makes a `<collect>`, `<sort>` or `<shuffle>` whose entries
 * are values of one type a list component (`CollectList.js`, `SortList.js`,
 * `ShuffleList.js`) in place of the composite it otherwise is. Part of
 * Doenet/DoenetML#2161.
 *
 * A list component holds its values in one array, which a parent reads, and
 * the viewer draws, as one child per value, where the composite made a copy
 * of each value. Whether one qualifies is decided from the document, so
 * anything about it that is only known at run time keeps the composite:
 *
 * - a `<collect>` qualifies when its `componentType` names one of the types
 *   of `COLLECT_LIST_BASES` as written;
 * - a `<sort>` or `<shuffle>` qualifies when every child is a value of one
 *   of the types of `REORDERED_LIST_BASES`, or a list of them: an authored
 *   component, the text its sugar split into such components, a reference
 *   whose type the document gives, a list component, or a `<group>` of
 *   one such child (a group of several is moved as one item, LISTS-2.5);
 * - and none is an `extend` or `copy`, or takes an attribute the list does
 *   not (`sortByProp`, or, for a `<collect>`, one it would pass on to the
 *   copies it makes, other than the display settings and `hide`).
 *
 * In a `<graph>`, each entry is drawn as its source is: a number, math, text
 * or interval at its source's anchor, and dragged there, as the entries of a
 * `<numberList>` are; a point or vector entry by entry, as a `<pointList>` or
 * `<vectorList>` draws one.
 *
 * It runs after sugar and before the value-reference pass, so that a
 * reference among the children of a list made here becomes a value
 * reference, as among the children of a `<numberList>`, and a reference to
 * an entry of one (`$s[2]`) reads that entry.
 */
import type { ComponentInfoObjects } from "../componentInfoObjects";
import type { SerializedComponent, SerializedAttribute } from "./types";
import {
    convertUnresolvedAttributesForComponentType,
    unwrapSource,
} from "./convertNormalizedDast";
import { documentReferents } from "./valueReferences";
import { staticValueReferenceTarget } from "../valueReference";
import { listSplittingAttributeValue } from "../../components/commonsugar/lists";
import { REORDERED_LIST_BASES } from "../../components/abstract/ReorderedValueList";
import { COLLECT_LIST_BASES } from "../../components/CollectList";

/**
 * The types of entries drawn at their own coordinates, which a reference to
 * a whole component of that type (`$P`) gives as it is.
 */
const GRAPHICAL_ENTRY_TYPES = new Set(["point", "vector"]);

/** The list form of each composite this pass can make a list. */
const LIST_FORMS: Record<string, string> = {
    collect: "_collectList",
    sort: "_sortList",
    shuffle: "_shuffleList",
};

/**
 * The attributes that each composite can have as a list: those of the list
 * form that mean what they meant on the composite. Matched exactly (NAMES-1.1,
 * NAMES-1.1), as an attribute in another case was given the component's spelling
 * before the document loads.
 */
const LIST_FORM_ATTRIBUTES: Record<string, Set<string>> = {
    collect: new Set([
        "name",
        "from",
        "componentType",
        "maxNumber",
        "asList",
        "hide",
        "displayDigits",
        "displayDecimals",
        "displaySmallAsZero",
        "padZeros",
        "avoidScientificNotation",
    ]),
    sort: new Set([
        "name",
        "type",
        "asList",
        "sortVectorsBy",
        "sortByComponent",
    ]),
    shuffle: new Set(["name", "type", "asList"]),
};

/**
 * The attributes that a `<group>` among the children of a
 * `<sort>` or `<shuffle>` can have for the list form to read through it.
 */
const GROUP_ATTRIBUTES = new Set(["name", "hide"]);

/**
 * The attributes that an `extend` or `copy` of each list form
 * can set: those that are the copy's own setting. One that changes what the
 * list holds (`type`, `componentType`, `from`, `maxNumber`, `sortByProp`)
 * keeps the list it copies a composite, as do any others.
 */
const COPY_MECHANICS = [
    "_createComponentOfType",
    "_createComponentIdx",
    "_createComponentName",
    "_copyInChildren",
    "_link",
    "_copyWithState",
    "name",
];
const LIST_FORM_COPY_ATTRIBUTES: Record<string, Set<string>> = {
    collect: new Set([
        ...COPY_MECHANICS,
        "asList",
        "hide",
        "displayDigits",
        "displayDecimals",
        "displaySmallAsZero",
        "padZeros",
        "avoidScientificNotation",
    ]),
    sort: new Set([
        ...COPY_MECHANICS,
        "asList",
        "sortVectorsBy",
        "sortByComponent",
    ]),
    shuffle: new Set([...COPY_MECHANICS, "asList"]),
};

/**
 * Disable the pass, to compare a document with its `<collect>`, `<sort>` and
 * `<shuffle>` built as lists and as composites in tests (LISTS-2.2).
 */
let listFormsEnabled = true;
export function setListFormsEnabled(enabled: boolean) {
    listFormsEnabled = enabled;
}

/**
 * Whether the `<collect>` `collect` is made a `_collectList` as written: it
 * is no `extend` or `copy`, takes only the attributes the list does, and
 * names, as `componentType`, one of the types of `COLLECT_LIST_BASES`. An
 * `extend` or `copy` of it that sets more keeps it a composite, which this
 * does not look at (`convertToListForms` does). A list collects the values of
 * what it collects from as one array, so a reference to it, or to one of
 * its entries, in what it collects from, reads itself
 * (`referenceCycles.ts`).
 */
export function collectIsListFormAsWritten(
    collect: SerializedComponent,
    componentInfoObjects: ComponentInfoObjects,
) {
    if (
        !listFormsEnabled ||
        collect.componentType !== "collect" ||
        collect.extending
    ) {
        return false;
    }
    const allowed = LIST_FORM_ATTRIBUTES.collect;
    if (
        !Object.keys(collect.attributes ?? {}).every((name) =>
            allowed.has(name),
        )
    ) {
        return false;
    }
    const component = serializedAttributeComponent(
        collect.attributes?.componentType,
    );
    if (
        !component ||
        !component.children.every((child) => typeof child === "string")
    ) {
        return false;
    }
    // A tag name, matched exactly (NAMES-1.1): one in another case was given the
    // tag's spelling before the document loads (`correctValueNameCase`).
    const written = (component.children as string[]).join("").trim();
    return Object.hasOwn(COLLECT_LIST_BASES, written);
}

export function convertToListForms({
    serializedComponents,
    componentInfoObjects,
    nComponents,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    nComponents: number;
}): { nComponents: number } {
    if (!listFormsEnabled) {
        return { nComponents };
    }
    const { candidates, decided, copiesOfCandidate, componentsByIdx } =
        decideListForms({ serializedComponents, componentInfoObjects });

    for (const candidate of candidates) {
        const type = decided.get(candidate.componentIdx);
        if (!type) {
            continue;
        }
        const composite = candidate.componentType;
        candidate.componentType = LIST_FORMS[composite];
        const typeAttribute: SerializedAttribute = {
            type: "primitive",
            name: composite === "collect" ? "componentType" : "type",
            primitive: { type: "string", value: type },
        };
        if (composite === "collect") {
            // The display settings and `hide` it would have passed on to
            // the copies it made are its own.
            const res = convertUnresolvedAttributesForComponentType({
                attributes: {
                    ...candidate.attributes,
                    componentType: typeAttribute,
                },
                componentType: candidate.componentType,
                componentInfoObjects,
                nComponents,
            });
            candidate.attributes = res.attributes;
            nComponents = res.nComponents;
        } else {
            candidate.attributes = {
                ...withoutAttribute(candidate.attributes, "type"),
                type: typeAttribute,
            };
            const asText = childrenAsText(candidate.children, type);
            candidate.children = asText.children;
            if (asText.keptText) {
                // The pieces kept as text are joined by commas, and hold
                // none, so the list splits them at those commas alone.
                candidate.attributes._listSplitting = {
                    type: "primitive",
                    name: "_listSplitting",
                    primitive: {
                        type: "string",
                        value: listSplittingAttributeValue(KEPT_TEXT_SPLITTING),
                    },
                };
            }
        }
    }

    // An `extend` or `copy` of one made a list, directly or through a chain
    // of them, is a list of the same form.
    for (const [candidateIdx, copies] of copiesOfCandidate) {
        const candidate = componentsByIdx.get(candidateIdx)!;
        if (!decided.get(candidateIdx)) {
            continue;
        }
        for (const copy of copies) {
            copy.attributes._createComponentOfType = {
                ...copy.attributes._createComponentOfType,
                type: "primitive",
                primitive: { type: "string", value: candidate.componentType },
            } as SerializedAttribute;
        }
    }

    return { nComponents };
}

function withoutAttribute(
    attributes: Record<string, SerializedAttribute>,
    attributeName: string,
) {
    return Object.fromEntries(
        Object.entries(attributes).filter(([name]) => name !== attributeName),
    );
}

/**
 * How a list form of `<sort>` or `<shuffle>` splits the pieces of text
 * `childrenAsText` gave back: at the commas that join them, which they don't
 * hold, with brackets not grouping.
 */
const KEPT_TEXT_SPLITTING = {
    separator: "comma",
    bracketsGroup: false,
} as const;

/**
 * The children of a list form of `<sort>` or `<shuffle>` whose entries are of
 * `type`, with each component its sugar made from a piece of text
 * (`textPiece`) given back as that text, for the list to read
 * (`AuthoredValueList.parseTextPiece`), when the list reads such text
 * itself (`keepsTextPiece`). Consecutive pieces are joined by commas, which
 * the list splits them at (`KEPT_TEXT_SPLITTING`), so a piece holding a
 * comma stays a component. `keptText` is whether any piece was given back.
 */
function childrenAsText(
    children: (SerializedComponent | string)[],
    type: string,
): { children: (SerializedComponent | string)[]; keptText: boolean } {
    const listClass = (REORDERED_LIST_BASES as Record<string, any>)[type];
    const result: (SerializedComponent | string)[] = [];
    let keptText = false;
    let lastWasPiece = false;
    for (const child of children) {
        if (typeof child === "string" && child.trim() === "") {
            // blank text between the components, which separates nothing
            continue;
        }
        const text =
            typeof child === "object"
                ? child.doenetAttributes?.textPiece
                : undefined;
        const piece =
            typeof text === "string" &&
            text !== "" &&
            !text.includes(",") &&
            listClass.keepsTextPiece(text)
                ? text
                : undefined;
        const item = piece ?? child;
        const last = result[result.length - 1];
        if (piece !== undefined && lastWasPiece) {
            result[result.length - 1] = `${last}, ${piece}`;
        } else {
            result.push(item);
        }
        lastWasPiece = piece !== undefined;
        keptText ||= lastWasPiece;
    }
    return { children: result, keptText };
}

/**
 * The type of the entries each `<collect>`, `<sort>` and `<shuffle>` of
 * `serializedComponents` has as a list (`decided`, by `componentIdx`), or
 * `null` for one that stays a composite, decided from the document as
 * `convertToListForms` makes them, without changing anything. A
 * `<sort>` or `<shuffle>` in error (`doenetAttributes.reorderErrorAtLoad`)
 * stays a composite. Read by the cycle check too (`referenceCycles.ts`),
 * which runs before the list forms are made.
 */
export function decideListForms({
    serializedComponents,
    componentInfoObjects,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}) {
    const { componentsByIdx, copiesByCreatedIdx, referentType, referentClass } =
        documentReferents({ serializedComponents, componentInfoObjects });

    const candidates: SerializedComponent[] = [];
    // The type of the entries of each candidate made a list, or `null` for
    // one that stays a composite.
    const decided = new Map<number, string | null>();
    // The `extend`s and `copy`s of each candidate, through chains of them.
    const copiesOfCandidate = new Map<number, SerializedComponent[]>();
    if (!listFormsEnabled) {
        return { candidates, decided, copiesOfCandidate, componentsByIdx };
    }

    const references: SerializedComponent[] = [];
    for (const component of componentsByIdx.values()) {
        if (component.componentType in LIST_FORMS) {
            candidates.push(component);
        } else if (component.componentType === "_copy" && component.extending) {
            // a reference, or an `extend` or `copy`
            references.push(component);
        }
    }

    /**
     * The candidate an `extend` or `copy` of one of the three composites
     * copies, following a chain of such copies (`copy="$e"` of an
     * `<sort extend="$s" name="e"/>`), or `undefined`.
     */
    function copiedCandidate(
        copy: SerializedComponent,
        seen = new Set<number>(),
    ): SerializedComponent | undefined {
        const createdType = createdCompositeType(copy);
        if (createdType === undefined || seen.has(copy.componentIdx)) {
            return undefined;
        }
        seen.add(copy.componentIdx);
        const refResolution = unwrapSource(copy.extending!);
        if (refResolution.unresolvedPath?.length) {
            return undefined;
        }
        const target = componentsByIdx.get(refResolution.nodeIdx);
        if (target !== undefined) {
            return target.componentType === createdType ? target : undefined;
        }
        const targetCopy = copiesByCreatedIdx.get(refResolution.nodeIdx);
        return targetCopy && createdCompositeType(targetCopy) === createdType
            ? copiedCandidate(targetCopy, seen)
            : undefined;
    }

    /** The composite of `LIST_FORMS` a copy makes, if one. */
    function createdCompositeType(copy: SerializedComponent) {
        const createdType = copy.attributes._createComponentOfType;
        if (createdType?.type !== "primitive") {
            return undefined;
        }
        const type = String(createdType.primitive.value);
        return type in LIST_FORMS ? type : undefined;
    }

    for (const reference of references) {
        const candidate = copiedCandidate(reference);
        if (candidate) {
            const copies = copiesOfCandidate.get(candidate.componentIdx) ?? [];
            copies.push(reference);
            copiesOfCandidate.set(candidate.componentIdx, copies);
        }
    }

    /** Whether every copy of `component` sets only what a copy can. */
    function copiesKeepTheList(component: SerializedComponent) {
        const allowed = LIST_FORM_COPY_ATTRIBUTES[component.componentType];
        return (copiesOfCandidate.get(component.componentIdx) ?? []).every(
            (copy) =>
                Object.keys(copy.attributes).every((name) => allowed.has(name)),
        );
    }

    // The candidates being decided, as one may be decided from another.
    const deciding = new Set<number>();

    /**
     * The type of the values of a component of type `componentType`, when
     * it is one of the types of `REORDERED_LIST_BASES` itself. A type that
     * inherits from one (`<interval>`, `<integer>`, `<latex>`, `<sum>`) keeps
     * the composite, whose copies keep that type (`<collect
     * componentType="interval">` of the sort, `<intervalList>$s</intervalList>`).
     */
    function valueTypeOf(componentType: string) {
        return componentType in REORDERED_LIST_BASES
            ? componentType
            : undefined;
    }

    /**
     * The type of the values a child of a `<sort>` or `<shuffle>` gives,
     * or `undefined` when the document does not say, or it is not one value
     * or a list of them.
     */
    function childValueType(
        child: SerializedComponent | string,
    ): string | null | undefined {
        if (typeof child === "string") {
            // Text the sugar did not split, beside other children, which the
            // composite reports and leaves out.
            return child.trim() === "" ? null : undefined;
        }
        if (child.componentType in LIST_FORMS) {
            return decide(child) ?? undefined;
        }
        if (child.componentType === "_copy") {
            return referenceValueType(child);
        }
        if (child.componentType === "group") {
            return groupValueType(child);
        }
        const componentClass = componentInfoObjects.allComponentClasses[
            child.componentType
        ] as any;
        if (componentClass?.listEntryComponentType !== undefined) {
            return valueTypeOf(
                componentClass.classForSerializedComponent(child)
                    .listEntryComponentType,
            );
        }
        if (
            componentInfoObjects.isCompositeComponent({
                componentType: child.componentType,
                includeNonStandard: true,
            })
        ) {
            return undefined;
        }
        return valueTypeOf(child.componentType);
    }

    /** The type of the values a reference among the children reads. */
    function referenceValueType(reference: SerializedComponent) {
        if (!reference.extending || !("Ref" in reference.extending)) {
            return undefined;
        }
        const createdType = reference.attributes._createComponentOfType;
        if (createdType !== undefined) {
            // an `extend` or `copy` that makes a component of its own
            return undefined;
        }
        const refResolution = reference.extending.Ref;
        if (refResolution.nodeIdx < 0) {
            return undefined;
        }
        const node = componentsByIdx.get(refResolution.nodeIdx);
        const wholeComponent = !refResolution.unresolvedPath?.length;
        if (node && node.componentType in LIST_FORMS) {
            const type = decide(node);
            return wholeComponent ? (type ?? undefined) : undefined;
        }
        const targetComponentType = referentType(refResolution.nodeIdx);
        if (targetComponentType === undefined) {
            return undefined;
        }
        const targetClass = referentClass(
            refResolution.nodeIdx,
            targetComponentType,
        );
        if (targetClass === undefined) {
            return undefined;
        }
        if (wholeComponent && targetClass.listEntryComponentType) {
            return valueTypeOf(targetClass.listEntryComponentType);
        }
        // a whole point or vector (`$P`), which the list takes as it is
        if (wholeComponent && GRAPHICAL_ENTRY_TYPES.has(targetComponentType)) {
            return targetComponentType;
        }
        const target = staticValueReferenceTarget({
            targetComponentType,
            targetClass,
            unresolvedPath: refResolution.unresolvedPath,
            componentInfoObjects,
        });
        return target ? valueTypeOf(target.valueComponentType) : undefined;
    }

    /**
     * The type of the values of a `<group>` among the children: that of its
     * children, which the list reads through the group, as an authored list
     * reads through a `<group>` among its children. Only a group that is not
     * an `extend` or `copy` and sets nothing but its name and `hide`
     * qualifies, so that a hidden group hides its entries in the list as it
     * hides them anywhere else (#2390). A group of several components is not
     * flattened (LISTS-2.5): a `<shuffle>` moves it as one item, which the
     * composite does, and a `<sort>` of it is an error.
     */
    function groupValueType(
        group: SerializedComponent,
    ): string | null | undefined {
        if (
            group.extending !== undefined ||
            !Object.keys(group.attributes).every((name) =>
                GROUP_ATTRIBUTES.has(name),
            ) ||
            group.children.filter(
                (child) => typeof child !== "string" || child.trim() !== "",
            ).length > 1
        ) {
            return undefined;
        }
        return childrenValueType(group.children);
    }

    /**
     * The one type of the values of `children`, `null` when they give no
     * value, or `undefined` when the document does not say or they give
     * values of more than one type.
     */
    function childrenValueType(
        children: (SerializedComponent | string)[],
    ): string | null | undefined {
        let type: string | null = null;
        for (const child of children) {
            const childType = childValueType(child);
            if (childType === null) {
                continue;
            }
            if (childType === undefined || (type && type !== childType)) {
                return undefined;
            }
            type = childType;
        }
        return type;
    }

    function hasOnlyListFormAttributes(component: SerializedComponent) {
        const allowed = LIST_FORM_ATTRIBUTES[component.componentType];
        return Object.keys(component.attributes).every(
            (name) =>
                allowed.has(name) &&
                !(
                    component.componentType !== "collect" &&
                    component.attributes[name].type === "unresolved"
                ),
        );
    }

    /**
     * The type of the entries `component`, a candidate, has as a list, or
     * `null` when it stays a composite.
     */
    function decide(component: SerializedComponent): string | null {
        const idx = component.componentIdx;
        if (decided.has(idx)) {
            return decided.get(idx)!;
        }
        if (deciding.has(idx)) {
            return null;
        }
        deciding.add(idx);
        let type: string | null = null;
        if (
            component.extending === undefined &&
            // one whose items are not of one type is an error, shown by the
            // composite (`reorderedItemsAtLoad.ts`)
            component.doenetAttributes?.reorderErrorAtLoad === undefined &&
            hasOnlyListFormAttributes(component) &&
            copiesKeepTheList(component)
        ) {
            type =
                component.componentType === "collect"
                    ? collectedType(component)
                    : reorderedType(component);
        }
        deciding.delete(idx);
        decided.set(idx, type);
        return type;
    }

    /** The type a `<collect>` collects, if it can be a list of it. */
    function collectedType(collect: SerializedComponent): string | null {
        const component = serializedAttributeComponent(
            collect.attributes.componentType,
        );
        if (
            !component ||
            !component.children.every((child) => typeof child === "string")
        ) {
            return null;
        }
        // matched exactly (NAMES-1.1), as above
        const written = (component.children as string[]).join("").trim();
        return Object.hasOwn(COLLECT_LIST_BASES, written) ? written : null;
    }

    /**
     * The type of the values a `<sort>` or `<shuffle>` reorders, if one.
     * One with none (`<sort/>`) is a list of maths, as an empty `<list>`
     * with no `type` is (LISTS-2.8), so it gives a `<math>` no items between
     * brackets: `{<sort/>, 7}` is `{7}`, as `{$s, 7}` is.
     */
    function reorderedType(component: SerializedComponent): string | null {
        const type = childrenValueType(component.children);
        if (type === null) {
            return "math";
        }
        return type && type in REORDERED_LIST_BASES ? type : null;
    }

    for (const candidate of candidates) {
        decide(candidate);
    }

    return { candidates, decided, copiesOfCandidate, componentsByIdx };
}
