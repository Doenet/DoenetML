import type Core from "../Core";
import { assignDoenetMLRange } from "@doenet/utils";
import { FlatFragment } from "@doenet/doenetml-worker";
import {
    addNodesToFlatFragment,
    calcStartEndIdx,
    getEffectiveComponentIdx,
} from "../utils/resolver";
import { holderReference, referenceContentOf } from "../utils/indexInstances";
import { isPropertyChainReplacements } from "../utils/propertyChain";

/**
 * Adapter to the external (Rust) name resolver. Translates Core's
 * component-tree concepts (components, replacements, composites) into the
 * flat-fragment shape the resolver expects, and refreshes `core.rootNames`
 * after each mutation.
 *
 * Stateless — the resolver lives outside this process. Each function takes
 * a back-reference to Core to read `_components` / `componentInfoObjects`,
 * invoke the resolver callbacks (`addNodesToResolver`,
 * `deleteNodesFromResolver`, `updateRootNames`), append diagnostics, and
 * notify `dependencies.addBlockersFromChangedReplacements`.
 */

/**
 * Bring `core.rootNames` up to date with the resolver by applying the root
 * names that changed since the last call. With `reportAll`, the resolver
 * reports every root name, for a `core.rootNames` that starts out empty.
 */
export function refreshRootNames(core: Core, reportAll = false): void {
    const result = core.updateRootNames?.(reportAll);
    if (!result) {
        return;
    }
    for (const [componentIdx, name] of result.changes) {
        if (name == null) {
            delete core.rootNames[componentIdx];
        } else {
            core.rootNames[componentIdx] = name;
        }
    }
}

export async function addReplacementsToResolver({
    core,
    serializedReplacements,
    component,
    updateOldReplacementsStart,
    updateOldReplacementsEnd,
    blankStringReplacements,
}: {
    core: Core;
    serializedReplacements: any[];
    component: any;
    updateOldReplacementsStart?: number;
    updateOldReplacementsEnd?: number;
    blankStringReplacements?: boolean[];
}): Promise<void> {
    if (component.constructor.replacementsAlreadyInResolver) {
        return;
    }

    const { parentIdx, indexResolution: placedIndexResolution } =
        await determineParentAndIndexResolutionForResolver({
            core,
            component,
            updateOldReplacementsStart,
            updateOldReplacementsEnd,
            blankStringReplacements,
        });

    // If `_createComponentIdx` was specified, the composite is expected to produce
    // a single replacement, which took that component index and so is already in
    // the resolver: it is the parent of the fragment, and we add its children and
    // attribute components/references.
    //
    // A composite can produce a different number of replacements than that, in
    // which case none of them took the index -- `adjustForCreateComponentIdxName`
    // and `addAttributesToSingleReplacement` both only act on a lone replacement.
    // The node at `_createComponentIdx` is then a parent with no component of its
    // own, and the replacements are its children, as in the case below.
    const fragmentParent = replacementActingAsFragmentParent(
        serializedReplacements,
        component,
    );
    // The fragment's children are then all the children of that
    // replacement, so they replace all of its index resolutions, not the
    // range of the composite's old replacements that an update replaces
    // (that range counts replacements, one level up). A `<group
    // extend="$r[1]"/>` of an iteration missing at load had an empty group
    // as its replacement, and the range (0..1) was past the end of that
    // group's index resolutions, so none were added when the iteration
    // appeared: an index passing through it named nothing until a reload
    // (REFERENCES-1.9, SAVING-2.1, #2478).
    const indexResolution =
        fragmentParent &&
        placedIndexResolution.ReplaceRange?.parent === parentIdx
            ? { ReplaceAll: { parent: parentIdx } }
            : placedIndexResolution;
    const fragmentChildren: any[] = [];
    let parentSourceSequence: any = null;
    // How many of the fragment's children are the whole content of its parent,
    // when that is a `<group>` a copy or an extend made
    // (`FlatFragment.parentContent`): the resolver decides from them whether an
    // index after the group passes to its one component (NAMES-1.3), as for any
    // group. Its attribute components follow them.
    let parentContent: number | undefined;
    if (fragmentParent) {
        if (fragmentParent.children) {
            fragmentChildren.push(...fragmentParent.children);
        }
        if (fragmentParent.componentType === "group") {
            parentContent = fragmentChildren.length;
        }
        // the `<setup>` of a deep property chain's first step, beside the
        // reference to its rest (`replacementActingAsFragmentParent`)
        const besideParent = serializedReplacements.filter(
            (replacement) => replacement !== fragmentParent,
        );
        for (const attrName in fragmentParent.attributes) {
            const attribute = fragmentParent.attributes[attrName];
            if (attribute.type === "component") {
                fragmentChildren.push(attribute.component);
            } else if (attribute.type === "references") {
                fragmentChildren.push(...attribute.references);
            }
        }
        fragmentChildren.push(...besideParent);

        // if the replacement that is the fragment parent has a source sequence,
        // then add that as the `parentSourceSequence` of the flat fragment
        let sourceSequence = fragmentParent.attributes["source:sequence"];
        const createComponentIdxPrimitive =
            component.attributes._createComponentIdx?.primitive;
        if (sourceSequence && createComponentIdxPrimitive?.type === "number") {
            parentSourceSequence = {
                type: "attribute",
                name: "source:sequence",
                parent: createComponentIdxPrimitive.value,
                children: sourceSequence.children.filter(
                    (child: any) => typeof child === "string",
                ),
                sourceDoc: sourceSequence.sourceDoc,
            };
        }
    } else {
        fragmentChildren.push(...serializedReplacements);
        // The replacements of a `<group extend="…"/>` that made other than
        // one group are the group's content, when they are all of it
        if (
            component.attributes._createComponentOfType?.primitive?.value ===
                "group" &&
            parentIdx ===
                component.attributes._createComponentIdx?.primitive?.value &&
            indexResolution.ReplaceAll
        ) {
            parentContent = fragmentChildren.length;
        }
    }

    const indexParentReference = await indexParentReferenceOf({
        core,
        component,
        indexResolution,
        serializedReplacements,
        updateOldReplacementsStart,
    });

    // We add all the parent's descendants to the resolver.
    // What a copy or an extend made is reached only through the name of the
    // component that made it (`$S2.h`), never by a bare name (`$h`), not even
    // from a child written inside the copy: a reference resolves where it is
    // written, among what is written.
    const flatFragment: FlatFragment = {
        type: "flatFragment",
        children: fragmentChildren.map((child) =>
            typeof child === "string" ? child : getEffectiveComponentIdx(child),
        ),
        nodes: [],
        parentIdx,
        parentSourceSequence,
        parentContent,
        indexParentReference,
        copiedContent: component.componentType === "_copy",
        // A `<select>` a copy or an extend made that picks one, as decided
        // at load (`markOnePickChoosers`, also without a `numToSelect` of
        // its own), which the resolver can't tell from the tag (CHOICES-1.8).
        parentPicksOne:
            fragmentParent?.componentType === "select" &&
            fragmentParent.doenetAttributes?.onePick === true,
        idxMap: {},
    };

    addNodesToFlatFragment({
        flatFragment,
        serializedComponents: fragmentChildren,
        parentIdx,
    });

    if (
        (flatFragment.nodes.length > 0 || indexResolution !== "None") &&
        core.addNodesToResolver
    ) {
        core.addNodesToResolver(flatFragment, indexResolution);

        refreshRootNames(core);

        let indexParent =
            indexResolution.ReplaceAll?.parent ??
            indexResolution.ReplaceRange?.parent ??
            null;

        if (indexParent !== null && indexParent !== component.componentIdx) {
            const indexParentComposite = core._components[indexParent];

            if (indexParentComposite) {
                await core.dependencies.addBlockersFromChangedReplacements(
                    indexParentComposite,
                );
            }
        }
    }
}

/**
 * For the replacements of `component` that take their place among the index
 * resolutions of a `<group>` whose whole content is one reference
 * (`holderReference`) -- that reference's, or those of a reference among what
 * it made -- when `component` first expands: what an index after the group
 * does with what the reference made (`FlatFragment.indexParentReference`,
 * `referenceContentOf`). `undefined` when the replacements go anywhere else,
 * or they replace some of `component`'s (an update), which
 * `giveReferenceContentToIndexParent` follows once they are made.
 *
 * It is sent with the replacements, before they are made into components, so
 * that no index is resolved against them in between.
 */
async function indexParentReferenceOf({
    core,
    component,
    indexResolution,
    serializedReplacements,
    updateOldReplacementsStart,
}: {
    core: Core;
    component: any;
    indexResolution: any;
    serializedReplacements: any[];
    updateOldReplacementsStart?: number;
}): Promise<any> {
    const indexParent =
        indexResolution?.ReplaceAll?.parent ??
        indexResolution?.ReplaceRange?.parent;
    if (
        indexParent === undefined ||
        indexParent === component.componentIdx ||
        updateOldReplacementsStart !== undefined
    ) {
        return undefined;
    }
    const reference = holderReference(core._components[indexParent]);
    if (!reference) {
        return undefined;
    }
    return await referenceContentOf({
        reference,
        component,
        made: serializedReplacements,
        components: core._components,
        componentInfoObjects: core.componentInfoObjects,
    });
}

/**
 * Return the replacement that the resolver already holds as the composite's
 * `_createComponentIdx` node, or `null` if there is none.
 *
 * A composite with `_createComponentIdx` set is expected to produce exactly one
 * replacement, which is given that index (by `adjustForCreateComponentIdxName`,
 * `addAttributesToSingleReplacement`, or `verifyReplacementsMatchSpecifiedType`,
 * each of which acts only on a lone replacement). When the composite produces a
 * different number of replacements -- none, or several, as a reference to a
 * repeat iteration whose body has more than one child does -- no replacement
 * carries the index and there is no fragment parent among them.
 *
 * The one exception is a deep property chain (`propertyChain.js`): beside the
 * `<setup>` of its first step, the reference to its rest is given the index.
 * That reference is then the fragment parent, and the `<setup>` is among its
 * children, so the node at the index is not made its own child: a parent
 * cycle that hung the resolver's search from it when an index in the chain
 * changed (PROPERTIES-1.3).
 */
function replacementActingAsFragmentParent(
    serializedReplacements: any[],
    component: any,
): any | null {
    const createComponentIdx =
        component.attributes._createComponentIdx?.primitive?.value;

    if (createComponentIdx == null) {
        return null;
    }

    const takingIndex = serializedReplacements.filter(
        (replacement) =>
            typeof replacement === "object" &&
            replacement !== null &&
            getEffectiveComponentIdx(replacement) === createComponentIdx,
    );

    if (
        takingIndex.length !== 1 ||
        (serializedReplacements.length !== 1 &&
            !(
                isPropertyChainReplacements(serializedReplacements) &&
                takingIndex[0] === serializedReplacements[1]
            ))
    ) {
        return null;
    }

    return takingIndex[0];
}

export async function determineParentAndIndexResolutionForResolver({
    core,
    component,
    updateOldReplacementsStart,
    updateOldReplacementsEnd,
    blankStringReplacements,
}: {
    core: Core;
    component: any;
    updateOldReplacementsStart?: number;
    updateOldReplacementsEnd?: number;
    blankStringReplacements?: boolean[];
}): Promise<{ parentIdx: number; indexResolution: any }> {
    // If the composite was created as a child for a list,
    // then the parent for resolving names is that list (the parent of the resolver).
    // If `_createComponentIdx` was specified, then that should be the parent for resolving names.
    // Else, the composite should be the parent for resolving names.

    let update_start = updateOldReplacementsStart;
    let update_end = updateOldReplacementsEnd;

    if (
        updateOldReplacementsStart !== undefined &&
        updateOldReplacementsEnd !== undefined
    ) {
        // We are replacing a range of replacement, but these include blank strings.
        // Adjust the range to ignore blank strings
        for (const [i, isBlankString] of (
            blankStringReplacements ?? []
        ).entries()) {
            if (i >= updateOldReplacementsEnd) {
                break;
            }
            if (isBlankString) {
                update_end!--;
                if (i < updateOldReplacementsStart) {
                    update_start!--;
                }
            }
        }
    }

    let parentIdx: number;

    let indexResolution: any = "None";

    if (component.doenetAttributes.forList) {
        // Don't add index resolutions in this case,
        // we're just adding to the children of the list, not the replacements of the list
        parentIdx = component.parentIdx;
        // The list this `_copy` fills may itself be the unnamed list another
        // list's `_copy` made, as in a copy of a copy of a list
        // (`<mathList name="c2" copy="$c1"/>` of `<mathList name="c1"
        // copy="$l"/>`). Its names then belong to the list that `_copy`
        // fills, which has the copy's name, so `$c2.h` reaches the copy of
        // `l.h` as `$c1.h` does (NAMES-1.3, NAMES-1.4).
        let filledList = core._components[parentIdx];
        while (
            filledList?.replacementOf?.doenetAttributes?.forList !==
                undefined &&
            filledList.attributes?.name === undefined
        ) {
            parentIdx = filledList.replacementOf.parentIdx;
            filledList = core._components[parentIdx];
        }
    } else if (component.attributes._createComponentIdx?.primitive) {
        // If `_createComponentIdx` is set, then we have a copy component created from an `extend` attribute.
        // That component is already in the resolver so will be the parent of the fragment added to the browser.
        parentIdx = component.attributes._createComponentIdx?.primitive.value;

        // If the component type of that parent, specified by `_createComponentOfType`, is a composite,
        // then it could have an index specified, so we add an index resolution
        if (
            component.attributes._createComponentOfType?.primitive &&
            core.componentInfoObjects.isCompositeComponent({
                componentType:
                    component.attributes._createComponentOfType.primitive.value,
                includeNonStandard: true,
            })
        ) {
            indexResolution = { ReplaceAll: { parent: parentIdx } };

            if (update_start !== undefined && update_end !== undefined) {
                indexResolution = {
                    ReplaceRange: {
                        parent: parentIdx,
                        range: { start: update_start, end: update_end },
                    },
                };
            }
        }
    } else if (component.componentType === "_copy") {
        // If we have a copy that wasn't from an extend, then it was from a reference.
        // Although references don't have names that can be
        // Copy components are typically not part of the resolver structure and generally skipped.
        // Since we don't allow direct authoring of copy components,
        // they should occur only from references

        // determine if is a replacement of another type of composite
        let copyComponent = component;
        parentIdx = component.componentIdx;

        while (copyComponent.replacementOf) {
            if (copyComponent.replacementOf.componentType === "_copy") {
                copyComponent = copyComponent.replacementOf;
                continue;
            } else {
                break;
            }
        }

        // now we have a copyComponent that is not a replacement of a copy
        if (copyComponent.replacementOf) {
            const indexParent = copyComponent.replacementOf;

            // Determine where the replacement will end up being spliced in.
            // This is the span of `component` itself, which is only part of
            // `copyComponent`'s when `component` is a replacement of another
            // copy, as the copy of `$m7` is in a copy of `<group>$m7 $l</group>`.
            const { startIdx, endIdx } = await calcStartEndIdx({
                replacements: indexParent.replacements,
                copyComponentIdx: component.componentIdx,
                updateStart: update_start,
                updateEnd: update_end,
            });

            if (startIdx !== undefined && endIdx !== undefined) {
                indexResolution = {
                    ReplaceRange: {
                        parent: indexParent.componentIdx,
                        range: { start: startIdx, end: endIdx },
                    },
                };
            } else {
                // If the copy is not one of the composite's active items (it is
                // inside one of them, or withheld), it doesn't affect the
                // composite's index resolution.
                indexResolution = "None";
            }
        } else {
            parentIdx = copyComponent.componentIdx;
            indexResolution = { ReplaceAll: { parent: parentIdx } };
        }
    } else {
        parentIdx = component.componentIdx;

        if (
            core.componentInfoObjects.isCompositeComponent({
                componentType: component.componentType,
                includeNonStandard: true,
            })
        ) {
            if (update_start !== undefined && update_end !== undefined) {
                indexResolution = {
                    ReplaceRange: {
                        parent: parentIdx,
                        range: { start: update_start, end: update_end },
                    },
                };
            } else {
                indexResolution = { ReplaceAll: { parent: parentIdx } };
            }
        }
    }

    return { parentIdx, indexResolution };
}

export function addComponentsToResolver({
    core,
    components,
    parentIdx,
}: {
    core: Core;
    components: any[];
    parentIdx: number;
}): void {
    const flatFragment: FlatFragment = {
        type: "flatFragment",
        children: components.map((child) =>
            typeof child === "string" ? child : getEffectiveComponentIdx(child),
        ),
        nodes: [],
        parentIdx,
        parentSourceSequence: null,
        idxMap: {},
    };

    addNodesToFlatFragment({
        flatFragment,
        serializedComponents: components,
        parentIdx,
    });

    if (core.addNodesToResolver) {
        core.addNodesToResolver(flatFragment, "None");

        refreshRootNames(core);
    }
}

/**
 * Whether `diagnostic` is marked within `position` of `sourceDoc`, and not
 * at all of it.
 */
function isWithin(
    diagnostic: { position?: any; sourceDoc?: number },
    position: any,
    sourceDoc: number,
): boolean {
    const start = diagnostic.position?.start?.offset;
    const end = diagnostic.position?.end?.offset;
    const outerStart = position?.start?.offset;
    const outerEnd = position?.end?.offset;
    if (
        typeof start !== "number" ||
        typeof end !== "number" ||
        typeof outerStart !== "number" ||
        typeof outerEnd !== "number"
    ) {
        return false;
    }
    return (
        (diagnostic.sourceDoc ?? 0) === (sourceDoc ?? 0) &&
        start >= outerStart &&
        end <= outerEnd &&
        end - start < outerEnd - outerStart
    );
}

export function gatherDiagnosticsAndAssignDoenetMLRange({
    core,
    components,
    diagnostics,
    position,
    sourceDoc,
    overwriteDoenetMLRange = false,
}: {
    core: Core;
    components: any;
    diagnostics: any[];
    position: any;
    sourceDoc: number;
    overwriteDoenetMLRange?: boolean;
}): void {
    assignDoenetMLRange(
        components,
        position,
        sourceDoc,
        overwriteDoenetMLRange,
    );
    // A diagnostic is marked where the composite is written, except one
    // already marked inside it (an attribute of it, or a tag in it, DIAGNOSTICS-2.4),
    // which keeps its place: `e0004` at a `<module>`'s undeclared attribute
    // (DIAGNOSTICS-2.8), `w0075` at the `<moduleAttributes>`' child.
    const inside = diagnostics.filter((diagnostic) =>
        isWithin(diagnostic, position, sourceDoc),
    );
    assignDoenetMLRange(
        diagnostics.filter((diagnostic) => !inside.includes(diagnostic)),
        position,
        sourceDoc,
    );

    // Add all diagnostics, preserving their existing type field
    for (const diagnostic of diagnostics) {
        core.addDiagnostic(diagnostic);
    }
}

/**
 * Report the diagnostics `component` holds on its conditions now, as its
 * `createSerializedReplacements` or `calculateReplacementChanges` left them in
 * `workspace.conditionDiagnostics`: by the name of each condition it decides,
 * what that condition gives (`[]` once it ends). Each replaces what the
 * condition gave before (`DiagnosticsManager.setConditionDiagnostics`), so a
 * diagnostic caused by values that can change appears and goes away with its
 * condition (B33), rather than being added again each time it is decided. A
 * condition not named is left as it was.
 *
 * Marked where the composite is, as the diagnostics it returns are
 * (`gatherDiagnosticsAndAssignDoenetMLRange`).
 */
export function reportConditionDiagnostics({
    core,
    component,
}: {
    core: Core;
    component: any;
}): void {
    const conditionDiagnostics =
        component.replacementsWorkspace?.conditionDiagnostics;
    if (!conditionDiagnostics) {
        return;
    }
    const composite = core._components[component.componentIdx];
    for (const condition in conditionDiagnostics) {
        core.diagnosticsManager.setConditionDiagnostics(
            component.componentIdx,
            condition,
            conditionDiagnostics[condition].map((diagnostic: any) => ({
                ...diagnostic,
                position: composite.position,
                sourceDoc: composite.sourceDoc,
            })),
        );
    }
}

export function removeComponentsFromResolver({
    core,
    componentsToRemove,
}: {
    core: Core;
    componentsToRemove: any[];
}): void {
    if (componentsToRemove.length === 0) {
        return;
    }

    const flatElements = componentsToRemove.map((comp) => {
        let flatElement: any = {
            type: "element",
            name: comp.componentType,
            parent: comp.parentIdx,
            children: [],
            attributes: [],
            idx: comp.componentIdx,
        };

        if (comp.attributes._createComponentName && !comp.isExpanded) {
            flatElement.attributes.push({
                type: "attribute",
                name: "name",
                parent: comp.parentIdx,
                children: [
                    comp.attributes._createComponentName.primitive.value,
                ],
            });
        } else if (comp.attributes.name) {
            flatElement.attributes.push({
                type: "attribute",
                name: "name",
                parent: comp.parentIdx,
                children: [comp.attributes.name.primitive.value],
            });
        }
        return flatElement;
    });

    if (core.deleteNodesFromResolver) {
        core.deleteNodesFromResolver({
            nodes: flatElements,
        });

        refreshRootNames(core);
    }
}
