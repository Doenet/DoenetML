/**
 * `list` on a `<mathInput>` is a literal attribute, decided when the
 * document loads (TYPES-2.1, LISTS-1.7, #2709 item 2): a `<mathInput list>`
 * is made a `_mathListInput` (`MathListInput.js`), whose value is a list of
 * maths, marked as written as `<mathInput>` (`doenetAttributes.writtenAs`),
 * so messages name the tag the author wrote. `list="false"` is a plain
 * `<mathInput>`. A reference in `list` is `doenet-e0090` when the attribute
 * is read, as for any literal attribute, and the input is a plain one.
 *
 * A `<mathInput>` written with `extend` or `copy` of a list input is a list
 * input too (REFERENCES-1.9, COPIES-1.1), as is one written with `list` itself.
 *
 * Before anything reads what type an input's value is.
 */
import type { SerializedComponent } from "./types";
import { attributeOf, literalText } from "./choiceErrorsAtLoad";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { unwrapSource } from "./convertNormalizedDast";
import { isOneShownThingAtLoad, isWrapperOfOneAtLoad } from "./oneShownAtLoad";
import { ONE_SHOWN_WRAPPERS } from "../wrappers";

export const LIST_INPUT = "_mathListInput";

export function convertListInputsAtLoad({
    serializedComponents,
}: {
    serializedComponents: (SerializedComponent | string)[];
}) {
    const byIdx = new Map<number, SerializedComponent>();
    const copies: SerializedComponent[] = [];
    /** The list inputs bound elsewhere (`bindValueTo`, or a reference). */
    const bound: SerializedComponent[] = [];

    /**
     * Whether `child` is a child of an input that isn't its content: its
     * `<label>`, `<description>` or `<shortDescription>`.
     */
    function isNotContent(child: SerializedComponent) {
        return ["label", "description", "shortDescription"].includes(
            child.componentType,
        );
    }

    /** Whether `list` is written on `component` as true. */
    function listWritten(component: SerializedComponent) {
        const attribute: any = attributeOf(component, "list");
        if (attribute === undefined) {
            return false;
        }
        if (attribute.type === "primitive") {
            return attribute.primitive?.value === true;
        }
        const children = attribute.children ?? attribute.component?.children;
        return (
            Array.isArray(children) &&
            children.every((child: unknown) => typeof child === "string") &&
            (children.length === 0 ||
                children.join("").trim().toLowerCase() === "true")
        );
    }

    function makeListInput(component: SerializedComponent) {
        component.doenetAttributes = {
            ...component.doenetAttributes,
            writtenAs: "mathInput",
        };
        if (component.componentType !== "_copy") {
            component.componentType = LIST_INPUT;
            // its content is its own list when written as text alone, or
            // nothing (beside its label and descriptions), and it isn't
            // bound elsewhere: it takes any count;
            // bound to a math (`bindValueTo="$m"`, `<mathInput list>$m
            // </mathInput>`), the math is one value (LISTS-1.7), and holds no
            // list written to it (`MathListInput`); bound to a list input,
            // it takes any count too (below)
            if (
                attributeOf(component, "bindValueTo") === undefined &&
                (component.children ?? []).every(
                    (child) => typeof child === "string" || isNotContent(child),
                )
            ) {
                component.doenetAttributes.ownContent = true;
            } else {
                bound.push(component);
            }
            return;
        }
        const created: any = component.attributes!._createComponentOfType;
        if (created.type === "primitive") {
            created.primitive = { ...created.primitive, value: LIST_INPUT };
        } else if (created.type === "component") {
            created.component.children = [LIST_INPUT];
        } else {
            created.children = [LIST_INPUT];
        }
    }

    function visit(component: SerializedComponent) {
        byIdx.set(component.componentIdx, component);
        // a reference to a tag written with `extend` or `copy` names the
        // component it makes
        const createdIdx = component.attributes?._createComponentIdx;
        if (createdIdx !== undefined) {
            const idx = Number(literalText(createdIdx));
            if (Number.isInteger(idx)) {
                byIdx.set(idx, component);
            }
        }
        if (component.componentType === "mathInput" && listWritten(component)) {
            makeListInput(component);
        } else if (
            component.componentType === "_copy" &&
            component.attributes?._createComponentOfType !== undefined &&
            literalText(component.attributes._createComponentOfType) ===
                "mathInput"
        ) {
            copies.push(component);
        }
        for (const child of component.children ?? []) {
            if (typeof child === "object") {
                visit(child);
            }
        }
        for (const attribute of Object.values(component.attributes ?? {})) {
            if (attribute.type === "component") {
                visit(attribute.component);
            }
        }
    }
    for (const component of serializedComponents) {
        if (typeof component === "object") {
            visit(component);
        }
    }

    /** Whether `component` is a list input (or is made one). */
    function isListInput(component: SerializedComponent | undefined) {
        if (component === undefined) {
            return false;
        }
        if (component.componentType === LIST_INPUT) {
            return true;
        }
        return (
            component.componentType === "_copy" &&
            component.attributes?._createComponentOfType !== undefined &&
            literalText(component.attributes._createComponentOfType) ===
                LIST_INPUT
        );
    }

    // a copy of a copy is decided once the one it copies is
    for (let changed = true; changed;) {
        changed = false;
        for (const copy of copies) {
            if (isListInput(copy)) {
                continue;
            }
            const ref: any = copy.extending
                ? unwrapSource(copy.extending as any)
                : undefined;
            const source =
                ref && ref.nodeIdx >= 0 && !(ref.unresolvedPath?.length > 0)
                    ? byIdx.get(ref.nodeIdx)
                    : undefined;
            if (listWritten(copy) || isListInput(source)) {
                makeListInput(copy);
                changed = true;
            }
        }
    }

    // bound to one reference to a list input (`bindValueTo="$ml"`,
    // `<mathInput list>$ml</mathInput>`), it writes to that list, which
    // takes any count (ACTIONS-1.4): not a math of one value
    for (const component of bound) {
        const attribute: any = attributeOf(component, "bindValueTo");
        const content: unknown[] =
            attribute === undefined
                ? (component.children ?? [])
                : (attribute.children ?? attribute.component?.children ?? []);
        const written = content.filter((child) =>
            typeof child === "string"
                ? child.trim() !== ""
                : !isNotContent(child as SerializedComponent),
        );
        const only: any = written.length === 1 ? written[0] : undefined;
        const ref: any =
            only?.componentType === "_copy" && only.extending
                ? unwrapSource(only.extending)
                : undefined;
        if (
            ref &&
            ref.nodeIdx >= 0 &&
            !(ref.unresolvedPath?.length > 0) &&
            isListInput(byIdx.get(ref.nodeIdx))
        ) {
            component.doenetAttributes!.ownContent = true;
        }
    }
}

/**
 * Mark each authored list whose whole content is one reference
 * (`<mathList>$mi</mathList>`, `<list>$ml</list>`, and the reference an
 * `extend` or `copy` of a list is made with), nothing else written beside
 * it, with that reference (`doenetAttributes.wholeContentReference`), and
 * each whose whole content is one authored list written in it
 * (`<list><mathList>1 2</mathList></list>`) with that list
 * (`doenetAttributes.wholeContentComponent`). Such a list passes a write as
 * a whole to the list the reference gives, or to the list written, whose
 * rule decides the count (ACTIONS-1.4; `wholeContentList` in
 * `AuthoredValueList.js`). After the value references, while the reference
 * is still a `_copy` (a composite) only where it gives a list or a component.
 * A one-shown-thing or a wrapper of one written as the whole content (a
 * `<conditionalContent>`, a `<select>` that picks one, a `<group>` of one;
 * the one definition, `oneShownAtLoad.ts`, CHOICES-1.8) is marked as a
 * reference is: it stands for the one list it shows now, if it does (ACTIONS-1.4).
 * A chooser that picks another count, or a count given by a
 * reference, is a collection (LISTS-1.3), and a group of several holds several
 * (LISTS-2.4): a list holding one is written entry by entry, its count fixed
 * (ACTIONS-1.4). Each authored list with a component written in it is
 * marked too (`doenetAttributes.componentWritten`): its entries aren't its
 * own, though the component shows nothing now (ACTIONS-1.4).
 */
export function markWholeContentReferencesAtLoad({
    serializedComponents,
    componentInfoObjects,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}) {
    const byIdx = new Map<number, SerializedComponent>();
    function collect(component: SerializedComponent) {
        byIdx.set(component.componentIdx, component);
        const createdIdx = component.attributes?._createComponentIdx;
        if (createdIdx !== undefined) {
            const idx = Number(literalText(createdIdx));
            if (Number.isInteger(idx) && !byIdx.has(idx)) {
                byIdx.set(idx, component);
            }
        }
        for (const child of component.children ?? []) {
            if (typeof child === "object") {
                collect(child);
            }
        }
        for (const attribute of Object.values(component.attributes ?? {})) {
            if (attribute.type === "component") {
                collect(attribute.component);
            }
        }
    }
    for (const component of serializedComponents) {
        if (typeof component === "object") {
            collect(component);
        }
    }
    const componentAt = (idx: number) => byIdx.get(idx);

    function visit(component: SerializedComponent) {
        const children = component.children ?? [];
        // an authored list (`AuthoredValueList`), the class that says
        // whether it takes a write as a whole
        if (
            (componentInfoObjects.allComponentClasses as Record<string, any>)[
                component.componentType
            ]?.listTakesWholeWrite !== undefined
        ) {
            const written = children.filter(
                (child) => typeof child !== "string" || child.trim() !== "",
            );
            // a component written in it (beside a `<setup>`), even one that
            // shows nothing now (an empty `<group>`, a `<conditionalContent>`
            // showing no case): its entries aren't its own, and a write can't
            // add or remove one, so its count is fixed (ACTIONS-1.4;
            // `entriesOwn`). One its sugar made of its text alone (`2` in
            // `<pointList>(1,2) 2</pointList>`) is a literal piece of it.
            if (
                written.some(
                    (child) =>
                        typeof child === "object" &&
                        child.componentType !== "setup" &&
                        !child.doenetAttributes?.entryOfListText,
                )
            ) {
                component.doenetAttributes = {
                    ...component.doenetAttributes,
                    componentWritten: true,
                };
            }
            const only = written.length === 1 ? written[0] : undefined;
            if (
                typeof only === "object" &&
                ((only.componentType === "_copy" &&
                    only.extending !== undefined) ||
                    // one the worker passes through as it runs
                    // (`ONE_SHOWN_WRAPPERS`): a chooser of values, such as
                    // a `<selectFromSequence>`, is a list of its own
                    (ONE_SHOWN_WRAPPERS.includes(only.componentType) &&
                        isOneShownThingAtLoad(
                            only,
                            componentAt,
                            componentInfoObjects,
                        )) ||
                    isWrapperOfOneAtLoad(only))
            ) {
                // a reference, or a one-shown-thing or a wrapper of one
                // written there (`<list><conditionalContent>…
                // </conditionalContent></list>`), which stands for the one
                // list it shows now, if it does (ACTIONS-1.4;
                // `wholeContentShown`)
                component.doenetAttributes = {
                    ...component.doenetAttributes,
                    wholeContentReference: only.componentIdx,
                };
            } else if (
                typeof only === "object" &&
                (
                    componentInfoObjects.allComponentClasses as Record<
                        string,
                        any
                    >
                )[only.componentType]?.listTakesWholeWrite !== undefined
            ) {
                // an authored list written as the whole content
                // (`<list><mathList>1 2</mathList></list>`, `<list><mathList
                // extend="$ml"/></list>`) is that list itself
                component.doenetAttributes = {
                    ...component.doenetAttributes,
                    wholeContentComponent: only.componentIdx,
                };
            }
        }
        for (const child of children) {
            if (typeof child === "object") {
                visit(child);
            }
        }
        for (const attribute of Object.values(component.attributes ?? {})) {
            if (attribute.type === "component") {
                visit(attribute.component);
            }
        }
    }
    for (const component of serializedComponents) {
        if (typeof component === "object") {
            visit(component);
        }
    }
}
