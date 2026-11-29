/**
 * An `<updateValue>` reads `newValue` as its target's type (ACT-2a, D54;
 * Doenet/DoenetML#2607), decided from the DoenetML when the document loads,
 * before the sugar, which builds `newValue` as the `<updateValue>`'s `type`.
 *
 * The target's type is read as a reference reads it (TYPE-1, REF-5): a bare
 * `$b` is b's tag, an input what it holds (`$ti` of a `<textInput>` is a
 * text), a property the type its component declares or the DoenetML decides
 * (`$P.x` is a math, `$g.hide` a boolean), an entry of a list its entry type,
 * and a list each of its entries. A wrapper that stands for one component
 * (COLL-3) is that component: a `<group>` holding one, each case of a
 * `<conditionalContent>`, each option of a `<select>`, and an iteration an
 * index picks (`$r[1]`, `$r[$i]`; every iteration is of the same template),
 * with a name after it the component of that name it holds (`$r[1].b`).
 *
 * What it is read as, `newValue`'s type, is one of the four an
 * `<updateValue>` takes:
 *
 * - a `<boolean>` (or a tag built on one) is a `boolean`;
 * - a `<text>` is a `text`;
 * - a `<number>` (an `<integer>` too) is a `number`;
 * - anything else (a `<math>`, a `<point>`, a `<matrix>`) is a `math`, as
 *   `newValue` always was.
 *
 * What is decided is written as the `<updateValue>`'s `type`, as if the
 * author had written it. Reported here:
 *
 * - a written `type` that disagrees with the target's, or names no type
 *   (`doenet-e0096`): the target's is used. A number and a math agree, as
 *   integer, number and math are one type (D44 decision 3), and the
 *   target's is used.
 * - `newValue="true"` (or `false`) on a target read as a number or a math
 *   (`doenet-w0203`, D54 decision 2): a type mix (D47), a blank.
 * - targets of more than one type (`doenet-e0097`, D54 decision 3): a
 *   wrapper whose cases or options hold a `<boolean>` in one and a
 *   `<number>` in another. `newValue` is one value, read one way, so the
 *   `<updateValue>` is marked (`doenetAttributes.targetTypesDifferAtLoad`)
 *   and changes nothing.
 *
 * A target this does not read (a composite whose content is made rather than
 * written, such as a `<collect>`, or a wrapper made by `extend` or `copy`)
 * is left as before: `newValue` is read as the written `type`, or as a math,
 * and a `type` that names no type is an invalid value (`doenet-i0048`).
 */
import type { SerializedComponent, SerializedAttribute } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { documentReferents } from "./valueReferences";
import { propertyTypeReader } from "./propertyTypesAtLoad";
import { codedDiagnostic } from "../diagnostics";
import { unwrapSource } from "./convertNormalizedDast";
import { doenetMLReferenceAsWritten } from "../sourceLocation";
import { allComponents } from "./copiedAwards";
import { attributeOf, literalText } from "./choiceErrorsAtLoad";
import { typeHasProperty } from "./typeChangeAtLoad";

/** The types an `<updateValue>` reads `newValue` as. */
export type UpdateValueType = "math" | "number" | "text" | "boolean";

const UPDATE_VALUE_TYPES = new Set(["math", "number", "text", "boolean"]);

/**
 * What a target is found to be: the tags of the components it may change
 * (`tags`, with the type each is read as), or `undefined` when the DoenetML
 * isn't read here.
 */
type Found = { tag: string; type: UpdateValueType }[] | undefined;

/**
 * Decide the type of each `<updateValue>` in `serializedComponents` (see
 * above), writing it as its `type`, and report what is found. Runs before
 * the sugar.
 */
export function decideUpdateValueTypesAtLoad({
    serializedComponents,
    componentInfoObjects,
    sources,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    /** The DoenetML, to quote a reference as written (DIAG-3). */
    sources?: readonly string[];
}) {
    const diagnostics: ReturnType<typeof codedDiagnostic>[] = [];

    const updates = allComponents(serializedComponents).filter(
        (component) => component.componentType === "updateValue",
    );
    if (updates.length === 0) {
        return diagnostics;
    }

    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const { componentsByIdx, copiesByCreatedIdx, referentType } = referents;
    const { responseRead, propertyTypeOf } = propertyTypeReader({
        componentInfoObjects,
        referents,
    });
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;

    function inherits(componentType: string, base: string) {
        return componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: base,
        });
    }

    function isComposite(componentType: string) {
        return componentInfoObjects.isCompositeComponent({
            componentType,
            includeNonStandard: true,
        });
    }

    /**
     * The type `newValue` is read as for a target of the tag `tag`: the
     * entry type of a list, then as listed above.
     */
    function readAs(
        tag: string,
        seen: Set<string> = new Set(),
    ): UpdateValueType {
        const entry = allClasses[tag]?.listEntryComponentType;
        if (typeof entry === "string") {
            tag = entry;
        }
        if (inherits(tag, "boolean")) {
            return "boolean";
        }
        if (inherits(tag, "text")) {
            return "text";
        }
        if (inherits(tag, "number")) {
            return "number";
        }
        if (inherits(tag, "math")) {
            return "math";
        }
        // A component built on none of them is read as its `value` is, and
        // one whose `value` is of its own tag (a `<label>`, whose value is
        // its text) as its `text` is; else as a math.
        const descriptions = (
            componentInfoObjects.publicStateVariableInfo as any
        )[tag]?.stateVariableDescriptions;
        let valueType = descriptions?.value?.createComponentOfType;
        if (valueType === tag) {
            valueType = descriptions?.text?.createComponentOfType;
        }
        if (typeof valueType === "string" && !seen.has(tag)) {
            return readAs(valueType, new Set(seen).add(tag));
        }
        return "math";
    }

    function one(tag: string | undefined): Found {
        return tag === undefined ? undefined : [{ tag, type: readAs(tag) }];
    }

    /** A reference `extending`, read as if written alone as `$…`. */
    function asCopy(extending: unknown): SerializedComponent {
        return {
            type: "serialized",
            componentType: "_copy",
            componentIdx: -1,
            extending,
            attributes: {},
            children: [],
            doenetAttributes: {},
            state: {},
        } as unknown as SerializedComponent;
    }

    /** The components a wrapper holding `children` holds, as written. */
    function held(children: (SerializedComponent | string)[]) {
        return children.filter((child) =>
            typeof child === "string"
                ? child.trim() !== ""
                : child.componentType !== "setup" &&
                  child.componentType !== "_repeatSetup",
        );
    }

    /**
     * The children of a case or an option, through the `<group>` with no
     * attributes that its sugar wraps them in (after the sugar of a copy).
     */
    function withoutSugarGroup(children: (SerializedComponent | string)[]) {
        const shown = held(children);
        const [only] = shown;
        if (
            shown.length === 1 &&
            typeof only === "object" &&
            only.componentType === "group" &&
            Object.keys(only.attributes ?? {}).length === 0
        ) {
            return only.children ?? [];
        }
        return children;
    }

    /**
     * What the component `component`, written in a wrapper, is as a target,
     * with `path` after it (a property, `.x`), each of none or one part.
     */
    function heldAsTarget(
        component: SerializedComponent | string,
        path: any[],
        seen: Set<number>,
    ): Found {
        if (typeof component === "string") {
            return path.length === 0 ? one("text") : undefined;
        }
        if (component.componentType === "_copy") {
            if (path.length > 0) {
                return undefined;
            }
            const ref: any = component.extending
                ? unwrapSource(component.extending as any)
                : undefined;
            if (
                component.attributes?._createComponentOfType === undefined &&
                ref
            ) {
                return targetOf(ref, seen);
            }
            // a tag made with `extend` or `copy`: of that tag
            const tag = referentType(component.componentIdx);
            return tag === undefined || isComposite(tag) ? undefined : one(tag);
        }
        if (component.componentType === "_error") {
            return undefined;
        }
        if (isComposite(component.componentType)) {
            return compositeAsTarget(component, path, seen);
        }
        if (path.length === 0) {
            return leafAsTarget(component.componentType, component);
        }
        return propertyAsTarget(component.componentType, component, path);
    }

    /**
     * What a component of `tag` (`node`, if written), not a composite, is as
     * the whole target: the type of what a reference to it reads, an input
     * what it holds.
     */
    function leafAsTarget(
        tag: string,
        node: SerializedComponent | undefined,
    ): Found {
        if (allClasses[tag]?.listEntryComponentType !== undefined) {
            // each entry of a list
            return one(tag);
        }
        // The `<updateValue>` changes its `value` (an input's, what it
        // holds), of the type its component declares or the DoenetML
        // decides (a `<slider>`'s).
        const value = propertyTypeOf({
            componentType: tag,
            node: node?.componentType === "_placeholder" ? undefined : node,
            name: "value",
            numIndices: 0,
        });
        if (value) {
            return "undecided" in value ? undefined : one(value.type);
        }
        if (node && node.componentIdx >= 0) {
            const read = responseRead(
                asCopy({
                    Ref: {
                        nodeIdx: node.componentIdx,
                        unresolvedPath: null,
                        originalPath: [],
                    },
                }),
                false,
            );
            if (read.type !== undefined) {
                return one(read.type);
            }
        }
        return one(tag);
    }

    /** The property `path` (one part) of a component of `tag`, as a target. */
    function propertyAsTarget(
        tag: string,
        node: SerializedComponent | undefined,
        path: any[],
    ): Found {
        const [part] = path;
        if (
            path.length !== 1 ||
            typeof part?.name !== "string" ||
            part.name === ""
        ) {
            return undefined;
        }
        const property = propertyTypeOf({
            componentType: tag,
            node: node?.componentType === "_placeholder" ? undefined : node,
            name: part.name,
            numIndices: (part.index ?? []).length,
        });
        if (!property || "undecided" in property) {
            return undefined;
        }
        return one(property.type);
    }

    /**
     * What the wrapper `composite`, written, is as a target with `path`
     * after it: what it stands for (COLL-3), or its own property.
     */
    function compositeAsTarget(
        composite: SerializedComponent,
        path: any[],
        seen: Set<number>,
    ): Found {
        if (composite.extending !== undefined) {
            return undefined;
        }
        const tag = composite.componentType;
        const [first, ...rest] = path;
        if (
            typeof first?.name === "string" &&
            first.name !== "" &&
            typeHasProperty({
                componentType: tag,
                propName: first.name,
                componentInfoObjects,
            })
        ) {
            // a property of the wrapper's own (`$g.hide`, D59)
            return propertyAsTarget(tag, composite, path);
        }
        // Each wrapper of one component an index into it, or the wrapper
        // itself, stands for, and what is after it.
        let wrappers: (SerializedComponent | string)[][];
        let after: any[];
        if (first?.name === "" && (first.index ?? []).length === 1) {
            if (
                tag !== "repeat" &&
                tag !== "repeatForSequence" &&
                tag !== "select" &&
                tag !== "conditionalContent"
            ) {
                return undefined;
            }
            after = rest;
        } else {
            after = path;
        }
        if (tag === "group") {
            if (path !== after) {
                return undefined;
            }
            wrappers = [composite.children ?? []];
        } else if (tag === "repeat" || tag === "repeatForSequence") {
            if (path === after) {
                // a container of several (`doenet-w0195`), changed by no
                // `<updateValue>`
                return [];
            }
            wrappers = [composite.children ?? []];
        } else if (tag === "conditionalContent" || tag === "select") {
            wrappers = [];
            for (const part of composite.children ?? []) {
                if (typeof part !== "object") {
                    continue;
                }
                if (
                    !["case", "else", "option"].includes(part.componentType) ||
                    part.extending !== undefined
                ) {
                    return undefined;
                }
                wrappers.push(withoutSugarGroup(part.children ?? []));
            }
        } else {
            return undefined;
        }
        const found: { tag: string; type: UpdateValueType }[] = [];
        for (const children of wrappers) {
            // A name after it (`$r[2].b`) is of a component it holds.
            const [name, ...afterName] = after;
            if (typeof name?.name === "string" && name.name !== "") {
                const named = namedIn(children, name.name);
                if (named !== undefined) {
                    const result = heldAsTarget(named, afterName, seen);
                    if (result === undefined) {
                        return undefined;
                    }
                    found.push(...result);
                    continue;
                }
            }
            const components = held(children);
            if (components.length !== 1) {
                // none, which gives no target, or several, a container
                // with no one value (COLL-3)
                continue;
            }
            const result = heldAsTarget(components[0], after, seen);
            if (result === undefined) {
                return undefined;
            }
            found.push(...result);
        }
        return found;
    }

    /** The component named `name` among `children` and what they hold. */
    function namedIn(
        children: (SerializedComponent | string)[],
        name: string,
    ): SerializedComponent | undefined {
        for (const child of children) {
            if (typeof child !== "object") {
                continue;
            }
            const own = (child.attributes?.name as any)?.primitive?.value;
            if (own === name) {
                return child;
            }
            const inside = namedIn(child.children ?? [], name);
            if (inside !== undefined) {
                return inside;
            }
        }
        return undefined;
    }

    /** What the reference `ref`, as a `target`, is. */
    function targetOf(ref: any, seen: Set<number>): Found {
        if (!ref || ref.nodeIdx < 0 || seen.has(ref.nodeIdx)) {
            return undefined;
        }
        seen = new Set(seen).add(ref.nodeIdx);
        const path = ref.unresolvedPath ?? [];
        const tag = referentType(ref.nodeIdx);
        if (tag === undefined) {
            return undefined;
        }
        const node =
            componentsByIdx.get(ref.nodeIdx) ??
            copiesByCreatedIdx.get(ref.nodeIdx);
        if (isComposite(tag)) {
            return node === undefined || node.componentType === "_copy"
                ? undefined
                : compositeAsTarget(node, path, seen);
        }
        if (path.length === 0) {
            return leafAsTarget(tag, node);
        }
        const [part] = path;
        if (
            path.length === 1 &&
            part?.name === "" &&
            (part.index ?? []).length === 1 &&
            allClasses[tag]?.listEntryComponentType !== undefined
        ) {
            // an entry of a list (`$l[2]`)
            return one(allClasses[tag].listEntryComponentType);
        }
        return propertyAsTarget(tag, node, path);
    }

    for (const update of updates) {
        const references: any[] =
            (update.attributes?.target as any)?.references ?? [];
        const writtenAttribute: SerializedAttribute | undefined = attributeOf(
            update,
            "type",
        );
        const writtenRaw =
            writtenAttribute?.type === "primitive"
                ? String(writtenAttribute.primitive.value)
                : undefined;
        const writtenValue = writtenRaw?.trim().toLowerCase();
        const written =
            writtenValue !== undefined && UPDATE_VALUE_TYPES.has(writtenValue)
                ? (writtenValue as UpdateValueType)
                : undefined;

        /**
         * Write `type` as the sugar of `newValue` reads it: exactly, and as
         * a math when nothing is written or decided (the attribute has no
         * `defaultPrimitiveValue`, so that one written is told apart here).
         */
        function writeType(type: string) {
            if (type === writtenRaw) {
                return;
            }
            update.attributes = {
                ...update.attributes,
                type: {
                    type: "primitive",
                    name: "type",
                    primitive: { type: "string", value: type },
                } as SerializedAttribute,
            };
        }

        const ref: any =
            references.length === 1 && references[0]?.extending
                ? unwrapSource(references[0].extending)
                : undefined;
        const found = ref ? targetOf(ref, new Set()) : undefined;
        if (found === undefined || found.length === 0) {
            writeType(written ?? writtenRaw ?? "math");
            continue;
        }

        const reference = doenetMLReferenceAsWritten(
            ref?.originalPath,
            sources,
        );

        // A number and a math are one type (D44 decision 3): `newValue` is
        // a number only when every target is one.
        const types = new Set(found.map(({ type }) => type));
        if (types.has("math") && types.has("number")) {
            types.delete("number");
        }
        /** The tag of a target read as `type`, a number among maths. */
        function tagReadAs(type: UpdateValueType) {
            return (
                found!.find((f) => f.type === type) ??
                found!.find((f) => type === "math" && f.type === "number")!
            ).tag;
        }
        if (types.size > 1) {
            const [firstType, secondType] = [...types];
            const firstTag = tagReadAs(firstType);
            const secondTag = tagReadAs(secondType);
            update.doenetAttributes = {
                ...(update.doenetAttributes ?? {}),
                targetTypesDifferAtLoad: true,
            };
            diagnostics.push({
                ...codedDiagnostic({
                    type: "error",
                    code: "doenet-e0097",
                    args: {
                        reference,
                        firstTag,
                        firstType,
                        secondTag,
                        secondType,
                    },
                }),
                position: update.position,
                sourceDoc: update.sourceDoc,
            });
            writeType(written ?? writtenRaw ?? "math");
            continue;
        }
        const [decided] = [...types];
        const targetTag = tagReadAs(decided);

        if (
            writtenValue !== undefined &&
            writtenValue !== decided &&
            !(
                (writtenValue === "math" || writtenValue === "number") &&
                (decided === "math" || decided === "number")
            )
        ) {
            diagnostics.push({
                ...codedDiagnostic({
                    type: "error",
                    code: "doenet-e0096",
                    args: {
                        // quoted as written, trimmed
                        typeWritten: writtenRaw!.trim(),
                        reference,
                        targetTag,
                        type: decided,
                    },
                }),
                position:
                    (writtenAttribute as any)?.position ?? update.position,
                sourceDoc: update.sourceDoc,
            });
        }

        writeType(decided);

        // `true` or `false` read as a number or a math is a type mix (D47
        // decisions 3 and 4, D54 decision 2), a blank, as a reference to a
        // `<boolean>` there is (`doenet-w0203`, `booleanNumberMixAtLoad.ts`).
        const newValueText = attributeOf(update, "newValue");
        const literalWritten =
            newValueText === undefined
                ? undefined
                : literalText(newValueText)?.trim();
        const literal = literalWritten?.toLowerCase();
        if (
            (decided === "number" || decided === "math") &&
            (literal === "true" || literal === "false")
        ) {
            diagnostics.push({
                ...codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0203",
                    args: {
                        reason: "booleanAsNumber",
                        // quoted as written
                        source: literalWritten,
                        form: "literal",
                        place: "attribute",
                        literal: "",
                    },
                }),
                position: (newValueText as any)?.position ?? update.position,
                sourceDoc: update.sourceDoc,
            });
            // The blank the warning names: a `<math>` would read the word
            // as the product of its letters (`t r u e`).
            const attr: any = newValueText;
            if (attr?.type === "component" && attr.component) {
                update.attributes = {
                    ...update.attributes,
                    newValue: {
                        ...attr,
                        component: { ...attr.component, children: [] },
                    },
                };
            }
        }
    }

    return diagnostics;
}
