import { FlatElement, FlatFragment } from "@doenet/doenetml-worker";
import { SerializedComponent } from "./dast/types";
import { unwrapSource } from "./dast/convertNormalizedDast";
import { UnflattenedComponent } from "./dast/intermediateTypes";
import type { ComponentInstance } from "../types/componentInstance";

/**
 * Convert the `serializedComponents` into `FlatElements` and add them to `flatFragment` as children to `parentIdx`
 */
export function addNodesToFlatFragment({
    flatFragment,
    serializedComponents,
    parentIdx,
}: {
    flatFragment: FlatFragment;
    serializedComponents: (
        SerializedComponent | UnflattenedComponent | string
    )[];
    parentIdx: number;
}) {
    for (const comp of serializedComponents) {
        if (typeof comp === "string") {
            continue;
        }

        let componentIdx = getEffectiveComponentIdx(comp);

        const flatElement: FlatElement = {
            type: "element",
            name: comp.componentType,
            parent: parentIdx,
            children: [],
            attributes: [],
            idx: componentIdx,
            sourceDoc: comp.sourceDoc,
        };

        if (comp.children) {
            flatElement.children = comp.children.map((child) => {
                if (typeof child === "string") {
                    return child;
                } else {
                    return getEffectiveComponentIdx(child);
                }
            });
            addNodesToFlatFragment({
                flatFragment,
                serializedComponents: comp.children,
                parentIdx: componentIdx,
            });
        }

        // The `<setup>` a repeat adds to an iteration for its `valueName`
        // and `indexName` is not among what an index into the iteration
        // selects (Rust, `ITERATION_ALIASES_ATTRIBUTE`, NAMES-1.4).
        if ((comp as any).doenetAttributes?.iterationAliases) {
            flatElement.attributes.push({
                type: "attribute",
                name: "_iterationAliases",
                parent: componentIdx,
                children: [],
                sourceDoc: comp.sourceDoc,
            });
        }

        const name = getEffectiveComponentName(comp);

        if (name) {
            flatElement.attributes.push({
                type: "attribute",
                name: "name",
                parent: componentIdx,
                children: [name],
                sourceDoc: comp.sourceDoc,
            });
        }

        if (comp.type === "unflattened") {
            for (const attrName in comp.attributes) {
                const attribute = comp.attributes[attrName];
                if (attribute.children) {
                    addNodesToFlatFragment({
                        flatFragment,
                        serializedComponents: attribute.children,
                        parentIdx: componentIdx,
                    });
                }
            }
        } else {
            for (const attrName in comp.attributes) {
                const attribute = comp.attributes[attrName];

                switch (attribute.type) {
                    case "primitive":
                        // we already dealt with name, above
                        if (
                            attrName === "name" ||
                            attrName === "_createComponentName"
                        ) {
                            break;
                        }
                        const attributeChildren = Array.isArray(
                            attribute.primitive.value,
                        )
                            ? attribute.primitive.value.map((v) => v.toString())
                            : [attribute.primitive.value.toString()];
                        flatElement.attributes.push({
                            type: "attribute",
                            name: attrName,
                            parent: componentIdx,
                            children: attributeChildren,
                            sourceDoc: attribute.sourceDoc,
                        });
                        break;
                    case "component":
                        flatElement.attributes.push({
                            type: "attribute",
                            name: attrName,
                            parent: componentIdx,
                            children: [
                                getEffectiveComponentIdx(attribute.component),
                            ],
                            sourceDoc: attribute.sourceDoc,
                        });
                        addNodesToFlatFragment({
                            flatFragment,
                            serializedComponents: [attribute.component],
                            parentIdx: componentIdx,
                        });
                        break;
                    case "references":
                        flatElement.attributes.push({
                            type: "attribute",
                            name: attrName,
                            parent: componentIdx,
                            children: attribute.references.map(
                                getEffectiveComponentIdx,
                            ),
                            sourceDoc: attribute.sourceDoc,
                        });
                        addNodesToFlatFragment({
                            flatFragment,
                            serializedComponents: attribute.references,
                            parentIdx: componentIdx,
                        });

                        break;

                    case "literal": {
                        // An attribute held as a literal (`literalAttribute.ts`)
                        // is given to the resolver as the text written, which
                        // it reads to decide whether a `<select>` picks one
                        // (`numToSelect="2"`, `branch_container_kind`, CHOICES-1.8).
                        const text =
                            attribute.text ??
                            (attribute.value !== undefined &&
                            typeof attribute.value !== "object"
                                ? String(attribute.value)
                                : undefined);
                        flatElement.attributes.push({
                            type: "attribute",
                            name: attrName,
                            parent: componentIdx,
                            children: text === undefined ? [] : [text],
                            sourceDoc: attribute.sourceDoc,
                        });
                        break;
                    }
                    case "unresolved":
                        flatElement.attributes.push({
                            type: "attribute",
                            name: attrName,
                            parent: componentIdx,
                            children: attribute.children.map((child) =>
                                typeof child === "string"
                                    ? child
                                    : getEffectiveComponentIdx(child),
                            ),
                            sourceDoc: attribute.sourceDoc,
                        });
                        addNodesToFlatFragment({
                            flatFragment,
                            serializedComponents: attribute.children,
                            parentIdx: componentIdx,
                        });
                        break;
                }
            }
        }

        if (comp.extending) {
            if (comp.type === "unflattened") {
                const refResolution = unwrapSource(comp.extending);

                for (const part of refResolution.originalPath) {
                    for (const index of part.index) {
                        addNodesToFlatFragment({
                            flatFragment,
                            serializedComponents: index.value,
                            parentIdx: componentIdx,
                        });
                    }
                }
            } else {
                const refResolution = unwrapSource(comp.extending);

                for (const part of refResolution.originalPath) {
                    for (const index of part.index) {
                        addNodesToFlatFragment({
                            flatFragment,
                            serializedComponents: index.value,
                            parentIdx: componentIdx,
                        });
                    }
                }
            }
        }

        if (comp.position) {
            flatElement.position = JSON.parse(JSON.stringify(comp.position));
        }

        const idxInNodes = flatFragment.nodes.length;

        flatFragment.nodes[idxInNodes] = flatElement;
        flatFragment.idxMap[componentIdx] = idxInNodes;
    }
}

/**
 * Return the effective component index of `component`,
 * which means the component index is overridden by the `_createComponentIdx` attribute, if it exists.
 */
export function getEffectiveComponentIdx(
    component: SerializedComponent | UnflattenedComponent,
) {
    let componentIdx = component.componentIdx;

    if (component.type === "unflattened") {
        if (component.attributes._createComponentIdx?.children.length === 1) {
            const child = component.attributes._createComponentIdx.children[0];
            if (typeof child === "string") {
                const idx = Number(child);
                if (Number.isInteger(idx)) {
                    componentIdx = idx;
                }
            }
        }
    } else {
        if (component.attributes._createComponentIdx?.type === "primitive") {
            if (
                component.attributes._createComponentIdx.primitive.type ===
                "number"
            ) {
                componentIdx =
                    component.attributes._createComponentIdx.primitive.value;
            }
        }
    }

    return componentIdx;
}

/**
 * Return the effective component name of `component`,
 * which means the component name is overridden by the `_createComponentName` attribute, if it exists.
 * Return `null` if neither `name` nor `_createComponentName` attribute exists.
 */
function getEffectiveComponentName(
    component: SerializedComponent | UnflattenedComponent,
) {
    if (component.type === "unflattened") {
        if (component.attributes._createComponentName?.children.length === 1) {
            const child = component.attributes._createComponentName.children[0];
            if (typeof child === "string") {
                return child;
            }
        }

        if (component.attributes.name?.children.length === 1) {
            const child = component.attributes.name.children[0];
            if (typeof child === "string") {
                return child;
            }
        }

        return null;
    } else {
        if (
            component.attributes._createComponentName?.type === "primitive" &&
            component.attributes._createComponentName.primitive.type ===
                "string"
        ) {
            return component.attributes._createComponentName.primitive.value;
        } else if (
            component.attributes.name?.type === "primitive" &&
            component.attributes.name.primitive.type === "string"
        ) {
            return component.attributes.name.primitive.value;
        } else {
            return null;
        }
    }
}

/**
 * Walk a tree of `replacements`, locating where the copy with index
 * `copyComponentIdx` appears in the flattened (composite-expanded) list, and
 * return the slice indices.
 *
 * Used by `ResolverAdapter.determineParentAndIndexResolutionForResolver` to
 * translate a copy component's location back to a range in its
 * `replacementOf`'s flattened replacements, for the resolver's `ReplaceRange`
 * index resolution.
 *
 * Async because `isInactiveCompositeReplacement` is a state-value getter that
 * may resolve asynchronously.
 *
 * Behavior:
 * - Withheld replacements (`stateValues.isInactiveCompositeReplacement`)
 *   and blank-string replacements are skipped, as is everything inside them.
 * - Expanded `_copy` replacements are substituted in place by their own
 *   replacements (recursively); unexpanded copies remain. An expanded copy
 *   missing `replacements` (shouldn't happen at runtime, but the type allows
 *   it) is treated as having no replacements.
 * - `startIdx`/`endIdx` are the matched copy's position in this level's
 *   flattened result, including when the match is a copy nested inside an
 *   expanded copy. A match at the current level overrides any match found in
 *   a recursive call.
 * - When `updateStart`/`updateEnd` are provided and the matched copy is
 *   expanded, the indices are offset from the copy's start by
 *   `updateStart`/`updateEnd` instead of spanning the whole expansion.
 * - When the copy is not found, because it is inside a replacement that is
 *   not a copy or inside a withheld one, `startIdx`/`endIdx` are undefined.
 */
export async function calcStartEndIdx({
    replacements,
    copyComponentIdx,
    updateStart,
    updateEnd,
}: {
    replacements: (ComponentInstance | string)[];
    copyComponentIdx: number;
    updateStart?: number;
    updateEnd?: number;
}): Promise<{
    flattenedReplacements: (ComponentInstance | string)[];
    startIdx?: number;
    endIdx?: number;
}> {
    const activeReplacements: (ComponentInstance | string)[] = [];
    for (const repl of replacements) {
        if (typeof repl === "string") {
            if (repl.trim() !== "") {
                activeReplacements.push(repl);
            }
        } else if (!(await repl.stateValues.isInactiveCompositeReplacement)) {
            activeReplacements.push(repl);
        }
    }

    const flattenedReplacements: (ComponentInstance | string)[] = [];
    let startIdx: number | undefined;
    let endIdx: number | undefined;
    let i = 0;

    for (const repl of activeReplacements) {
        if (typeof repl === "string" || repl.componentType !== "_copy") {
            flattenedReplacements.push(repl);
            i++;
            continue;
        }

        if (!repl.isExpanded) {
            if (repl.componentIdx === copyComponentIdx) {
                startIdx = i;
                endIdx = i + 1;
            }
            flattenedReplacements.push(repl);
            i++;
            continue;
        }

        let replReplacements = repl.replacements ?? [];
        if (repl.replacementsToWithhold) {
            replReplacements = replReplacements.slice(
                0,
                replReplacements.length - repl.replacementsToWithhold,
            );
        }

        const recursionResult = await calcStartEndIdx({
            replacements: replReplacements,
            copyComponentIdx,
            updateStart,
            updateEnd,
        });
        const recurFlattened = recursionResult.flattenedReplacements;
        const n = recurFlattened.length;

        // The recursion may have produced a match, at a position within
        // `recurFlattened`, which starts at `i` here. The current level's own
        // match (below) overrides it — preserving the closure-mutation
        // semantics of the original code.
        if (recursionResult.startIdx !== undefined) {
            startIdx = i + recursionResult.startIdx;
            endIdx = i + recursionResult.endIdx!;
        }

        if (repl.componentIdx === copyComponentIdx) {
            if (updateStart !== undefined && updateEnd !== undefined) {
                startIdx = i + updateStart;
                endIdx = i + updateEnd;
            } else {
                startIdx = i;
                endIdx = i + n;
            }
        }

        flattenedReplacements.push(...recurFlattened);
        i += n;
    }

    return { flattenedReplacements, startIdx, endIdx };
}
