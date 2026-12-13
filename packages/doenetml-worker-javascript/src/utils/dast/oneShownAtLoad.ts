/**
 * One definition, at load, of what stands for one thing it shows or holds
 * (CHOICES-1.8, LISTS-1.3, LISTS-2.4), read by every pass that asks:
 *
 * - **a one-shown-thing** ({@link isOneShownThingAtLoad}): a
 *   `<conditionalContent>` (also written with `copy` or `extend`), and a
 *   chooser or sampler written to pick one (`<select>`,
 *   `<selectFromSequence>`, `<selectPrimeNumbers>`, `<selectRandomNumbers>`
 *   with no `numToSelect` or a literal `1`; `<samplePrimeNumbers>`,
 *   `<sampleRandomNumbers>` likewise with `numSamples`), or one written with
 *   `copy` or `extend` and no count of its own whose source picks one,
 *   through a chain of copies. A count written as another literal, or as a
 *   reference, makes a collection (LISTS-1.3): it is not decided by how many
 *   it picks as the document runs;
 * - **a wrapper of one** ({@link isWrapperOfOneAtLoad}): a `<group>` whose
 *   written content is one component (LISTS-2.4). A group of several is not
 *   one.
 *
 * Read by the description of a collection (`collectionsAtLoad.ts`,
 * `showsOne`), the index read into what is shown
 * (`oneShownIndexAtLoad.ts`), the whole content of a list a list input
 * writes (`listInputsAtLoad.ts`) and the marks the worker reads
 * (`markOnePickChoosers`). It imports no pass, so each can import it.
 */
import type { ComponentInfoObjects } from "../componentInfoObjects";
import type { SerializedAttribute, SerializedComponent } from "./types";
import { unwrapSource } from "./convertNormalizedDast";

/** The attributes that say how many a chooser or sampler picks. */
export const PICK_ATTRIBUTES = ["numToSelect", "numSamples"];

/**
 * The attribute that says how many a component of `componentType` picks
 * (`numToSelect`, `numSamples`), `null` for one that picks none, or
 * `undefined` for a tag with no class. Remembered per tag: the attributes
 * object of a class is made anew each time it is asked for.
 */
const pickAttributes = new WeakMap<object, Map<string, string | null>>();
export function pickAttributeOf(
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
 * Whether `node` is a chooser or sampler written to pick one (`<select>`,
 * `<selectFromSequence>`, … with no `numToSelect` or `numSamples`, or one
 * written as a literal `1`), which is not a collection (CHOICES-1.8, LISTS-1.3): it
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
    const pickAttribute = pickAttributeOf(
        node.componentType,
        componentInfoObjects,
    );
    if (!pickAttribute) {
        return false;
    }
    if (
        Object.keys(node.attributes ?? {}).some((name) =>
            ["copy", "extend", "copywithstate"].includes(name.toLowerCase()),
        )
    ) {
        return false;
    }
    const picks = attributeOf(node, pickAttribute);
    return picks === undefined || literalText(picks)?.trim() === "1";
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
 * An attribute of `component`, matched exactly (NAMES-1.1, D51): one written
 * in another case was given the component's spelling before the document
 * loads (`doenet-w0197`), or is an attribute the component doesn't have.
 */
export function attributeOf(component: SerializedComponent, name: string) {
    const attributes = component.attributes ?? {};
    return Object.hasOwn(attributes, name) ? attributes[name] : undefined;
}

/**
 * Whether `node`, a tag written with `copy` or `extend` of a chooser or
 * sampler (a `_copy` making one), picks one: its own `numToSelect` or
 * `numSamples` written as a literal `1`, or, with none written, what it
 * copies picks one (an extend is the same chooser, REFERENCES-1.9; a copy without one
 * takes its source's, COPIES-1.1). `componentAt` finds the component a reference
 * resolved to. The resolver can't see the source's attribute
 * (`branch_container_kind` in Rust), but the DoenetML decides it.
 */
export function copyPicksOne(
    node: SerializedComponent,
    componentAt: (idx: number) => SerializedComponent | undefined,
    componentInfoObjects: ComponentInfoObjects,
    seen: Set<number> = new Set(),
): boolean {
    if (node.componentType !== "_copy" || seen.has(node.componentIdx)) {
        return false;
    }
    seen.add(node.componentIdx);
    const chooser = literalText(node.attributes?._createComponentOfType);
    const pickAttribute =
        chooser === undefined
            ? undefined
            : pickAttributeOf(chooser, componentInfoObjects);
    if (!pickAttribute) {
        return false;
    }
    const written = attributeOf(node, pickAttribute);
    if (written !== undefined) {
        return literalText(written)?.trim() === "1";
    }
    const ref = refOf(node);
    const target =
        ref && ref.nodeIdx >= 0 && !((ref.unresolvedPath?.length ?? 0) > 0)
            ? componentAt(ref.nodeIdx)
            : undefined;
    if (!target) {
        return false;
    }
    if (target.componentType === "_copy") {
        return (
            literalText(target.attributes?._createComponentOfType) ===
                chooser &&
            copyPicksOne(target, componentAt, componentInfoObjects, seen)
        );
    }
    return (
        target.componentType === chooser &&
        isOnePickChooserWritten(target, componentInfoObjects)
    );
}

/**
 * Whether `node` is a one-shown-thing (CHOICES-1.8): a
 * `<conditionalContent>`, also written with `copy` or `extend`; a chooser
 * or sampler written to pick one ({@link isOnePickChooserWritten}); or one
 * written with `copy` or `extend` that picks one ({@link copyPicksOne}).
 * `componentAt` finds the component a reference resolved to, written or
 * made by a copy. A bare reference (`$cc`) is a reference, not the thing it
 * names: the caller asks of what it names.
 */
export function isOneShownThingAtLoad(
    node: SerializedComponent | undefined,
    componentAt: (idx: number) => SerializedComponent | undefined,
    componentInfoObjects: ComponentInfoObjects,
): boolean {
    if (node === undefined) {
        return false;
    }
    if (node.componentType !== "_copy") {
        return (
            node.componentType === "conditionalContent" ||
            isOnePickChooserWritten(node, componentInfoObjects)
        );
    }
    if (
        literalText(node.attributes?._createComponentOfType) ===
        "conditionalContent"
    ) {
        return true;
    }
    return copyPicksOne(node, componentAt, componentInfoObjects);
}

/**
 * Whether `node` is a wrapper of one (LISTS-2.4): a `<group>` whose written
 * content is one component or one piece of text, not counting blank text or
 * a `<setup>` (as `componentsOfWrapper` counts what it holds). A group of
 * several is not one. A group written with `copy` or `extend` is a
 * reference to its source, read as one.
 */
export function isWrapperOfOneAtLoad(node: SerializedComponent | undefined) {
    if (node?.componentType !== "group") {
        return false;
    }
    const content = (node.children ?? []).filter((child) =>
        typeof child === "string"
            ? child.trim() !== ""
            : child.componentType !== "setup",
    );
    return content.length === 1;
}
