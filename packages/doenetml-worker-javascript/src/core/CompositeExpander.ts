import { isWrapperOfSeveral } from "../utils/wrappers";
import { propertyNotOwnOf } from "../utils/numItems";
import type Core from "../Core";
import { codedDiagnostic } from "../utils/diagnostics";
import { errorComponentState } from "../utils/dast/errors";
import { deepClone } from "@doenet/utils";
import { stateIdSegmentForCopiesOfReplacements } from "../utils/componentIndices";
import {
    deriveChildResultsFromDefiningChildren,
    findChildGroup,
} from "./ChildMatcher";
import { createIsolatedComponents } from "./ComponentBuilder";
import { processNewDefiningChildren } from "./ComponentLifecycle";
import {
    addReplacementsToResolver,
    gatherDiagnosticsAndAssignDoenetMLRange,
    reportConditionDiagnostics,
} from "./ResolverAdapter";
import {
    addAttributesToSingleReplacement,
    addShadowingCompositeResponseMark,
    namesReachedThroughCopy,
    postProcessCopy,
    verifyReplacementsMatchSpecifiedType,
} from "../utils/copy";
import { preprocessAttributesObject } from "../utils/attributes";
import {
    createComponentIndicesFromSerializedChildren,
    createComponentIndicesForShadowedReplacements,
} from "../utils/componentIndices";
import {
    CircularDependencyError,
    rethrowIfCircular,
} from "./dependencies/CircularDependencyError";
import {
    giveListEntriesToIndexParent,
    giveReferenceContentToIndexParent,
} from "./listEntryResolverNodes";

/**
 * Expands composite components into their replacements: walks descendants
 * looking for unexpanded composites, resolves their `readyToExpand`
 * dependency, runs the composite's `createSerializedReplacements`,
 * registers the new replacements with the resolver, propagates expansion
 * into shadows, swaps replacement composites into the active-children
 * list during child-result derivation, and marks composite ranges as
 * active or inactive when their visibility changes.
 *
 * Mutually recursive with `ComponentBuilder` (creating components
 * triggers expansion; expansion creates components).
 *
 * Stateless — each function takes a back-reference to Core to read
 * `_components`, `componentInfoObjects`, `parameterStack`, `dependencies`,
 * `flags`, `updateInfo`, `rootNames`, to invoke `matchPublicStateVariables`,
 * and to invoke the other extracted managers.
 */

export async function expandAllComposites({
    core,
    component,
    force = false,
}: {
    core: Core;
    component: any;
    force?: boolean;
}) {
    let parentsWithCompositesNotReady = await expandCompositesOfDescendants({
        core,
        component,
        forceExpandComposites: force,
    });

    let expandedAnother = true;

    while (expandedAnother) {
        expandedAnother = false;

        for (let parentIdx of parentsWithCompositesNotReady) {
            let parent = core._components[parentIdx];
            let foundReady = false;
            for (let compositeIdx of parent.unexpandedCompositesNotReady) {
                let composite = core._components[compositeIdx];
                if (composite.state.readyToExpandWhenResolved.isResolved) {
                    foundReady = true;
                    break;
                } else {
                    let resolveResult = await core.dependencies.resolveItem({
                        componentIdx: composite.componentIdx,
                        type: "stateVariable",
                        stateVariable: "readyToExpandWhenResolved",
                        force,
                        recurseUpstream: true,
                    });

                    if (resolveResult.success) {
                        foundReady = true;
                        break;
                    }
                }
            }

            if (foundReady) {
                await deriveChildResultsFromDefiningChildren({
                    core,
                    parent,
                    expandComposites: true,
                    forceExpandComposites: force,
                });
                expandedAnother = true;
            }
        }
    }
}

export async function expandCompositesOfDescendants({
    core,
    component,
    forceExpandComposites = false,
}: {
    core: Core;
    component: any;
    forceExpandComposites?: boolean;
}): Promise<any[]> {
    // Attempt to expand the composites of all descendants, including
    // attribute components.
    let parentsWithCompositesNotReady: any[] = [];

    if (!component.matchedCompositeChildren) {
        await deriveChildResultsFromDefiningChildren({
            core,
            parent: component,
            expandComposites: true,
            forceExpandComposites,
        });
        if (component.unexpandedCompositesNotReady.length > 0) {
            parentsWithCompositesNotReady.push(component.componentIdx);
        } else {
            await core.dependencies.resolveBlockersFromChangedActiveChildren(
                component,
                forceExpandComposites,
            );
        }
    }

    for (let attrName in component.attributes) {
        let attrComp = component.attributes[attrName].component;
        if (attrComp) {
            let additionalParentsWithNotReady =
                await expandCompositesOfDescendants({
                    core,
                    component: attrComp,
                    forceExpandComposites,
                });
            parentsWithCompositesNotReady.push(
                ...additionalParentsWithNotReady,
            );
        }
    }

    for (let childIdxStr in component.allChildren) {
        let child = component.allChildren[childIdxStr].component;
        if (typeof child !== "object") {
            continue;
        }

        let additionalParentsWithNotReady = await expandCompositesOfDescendants(
            {
                core,
                component: child,
                forceExpandComposites,
            },
        );
        parentsWithCompositesNotReady.push(...additionalParentsWithNotReady);
    }

    return parentsWithCompositesNotReady;
}

export async function componentAndRenderedDescendants({
    core,
    component,
}: {
    core: Core;
    component: any;
}): Promise<any[]> {
    if (component?.componentIdx == undefined) {
        return [];
    }

    let componentIndices = [component.componentIdx];
    if (component.constructor.renderChildren) {
        if (!component.matchedCompositeChildren) {
            await deriveChildResultsFromDefiningChildren({
                core,
                parent: component,
                expandComposites: true,
            });
        }
        for (let child of component.activeChildren) {
            componentIndices.push(
                ...(await componentAndRenderedDescendants({
                    core,
                    component: child,
                })),
            );
        }
    }
    return componentIndices;
}

export async function expandCompositeOfDefiningChildren({
    core,
    parent,
    children,
    expandComposites,
    forceExpandComposites,
}: {
    core: Core;
    parent: any;
    children: any[];
    expandComposites: boolean;
    forceExpandComposites: boolean;
}) {
    // If a composite is not directly matched by any childGroup, replace
    // the composite with its replacements, expanding it if not already
    // expanded.
    let unexpandedCompositesReady: number[] = [];
    let unexpandedCompositesNotReady: number[] = [];

    for (let childInd = 0; childInd < children.length; childInd++) {
        let child = children[childInd];

        if (
            child instanceof
            core.componentInfoObjects.allComponentClasses._composite
        ) {
            // if composite itself is in the child logic
            // then don't replace it with its replacements
            // but leave the composite as an activeChild
            if (
                findChildGroup({
                    core,
                    childType: child.componentType,
                    parentClass: parent.constructor,
                }).success
            ) {
                continue;
            }

            // expand composite if it isn't already
            if (!child.isExpanded) {
                if (!child.state.readyToExpandWhenResolved.isResolved) {
                    if (expandComposites) {
                        let resolveResult = await core.dependencies.resolveItem(
                            {
                                componentIdx: child.componentIdx,
                                type: "stateVariable",
                                stateVariable: "readyToExpandWhenResolved",
                                expandComposites,
                                force: forceExpandComposites,
                            },
                        );

                        if (!resolveResult.success) {
                            unexpandedCompositesNotReady.push(
                                child.componentIdx,
                            );
                            core.updateInfo.compositesToExpand.add(
                                child.componentIdx,
                            );
                            continue;
                        }
                    } else {
                        unexpandedCompositesNotReady.push(child.componentIdx);
                        core.updateInfo.compositesToExpand.add(
                            child.componentIdx,
                        );
                        continue;
                    }
                } else if (!expandComposites) {
                    unexpandedCompositesReady.push(child.componentIdx);
                    core.updateInfo.compositesToExpand.add(child.componentIdx);
                    continue;
                }

                // Resolving what it waits for can have expanded it already:
                // a reference in what it makes reading the composite itself,
                // as `$b` in the label of `<point name="a">` does in the
                // `<point name="b" copy="$a"/>` that pastes it
                // (Doenet/DoenetML#2654 item 3). Making its replacements
                // again would give a second component the same index.
                if (!child.isExpanded) {
                    // will either succeed or throw error since is ready to expand
                    await expandCompositeComponent({ core, component: child });
                }
            }

            // recurse on replacements
            let result = await expandCompositeOfDefiningChildren({
                core,
                parent,
                children: child.replacements,
                expandComposites,
                forceExpandComposites,
            });

            unexpandedCompositesReady.push(...result.unexpandedCompositesReady);
            unexpandedCompositesNotReady.push(
                ...result.unexpandedCompositesNotReady,
            );
        }
    }

    return { unexpandedCompositesReady, unexpandedCompositesNotReady };
}

export async function expandCompositeComponent({
    core,
    component,
}: {
    core: Core;
    component: any;
}): Promise<{ success: boolean; compositesExpanded?: number[] }> {
    if (!("readyToExpandWhenResolved" in component.state)) {
        throw Error(
            `Could not find state variable readyToExpandWhenResolved of composite ${component.componentIdx}`,
        );
    }

    if (!component.state.readyToExpandWhenResolved.isResolved) {
        core.updateInfo.compositesToExpand.add(component.componentIdx);
        return { success: false };
    }

    core.updateInfo.compositesToExpand.delete(component.componentIdx);

    if (
        core.updateInfo.compositesBeingExpanded.includes(component.componentIdx)
    ) {
        // Making this composite's replacements reached the composite itself,
        // as when a sampler in what a `copyWithState` copies is drawn from
        // that copy, and makes its draws before it is copied. Expanding it
        // again here would do so without end.
        throw new CircularDependencyError(
            core.dependencies.getCircularDependencyMessage([component]),
            [component.componentIdx],
        );
    }

    core.updateInfo.compositesBeingExpanded.push(component.componentIdx);

    try {
        return await expandMarkedComposite({ core, component });
    } catch (e) {
        // Whatever the expansion threw, the composite is no longer being
        // expanded: left marked, it would be taken for a cycle the next time
        // anything expanded it (#2554 item 4).
        const ind = core.updateInfo.compositesBeingExpanded.indexOf(
            component.componentIdx,
        );
        if (ind !== -1) {
            core.updateInfo.compositesBeingExpanded.splice(ind, 1);
        }
        throw e;
    }
}

/**
 * The expansion of `component` once it is marked as being expanded
 * (`compositesBeingExpanded`), which `_finishExpanding` unmarks when it
 * succeeds and `expandCompositeComponent` when it throws.
 */
async function expandMarkedComposite({
    core,
    component,
}: {
    core: Core;
    component: any;
}): Promise<{ success: boolean; compositesExpanded?: number[] }> {
    if (component.parent) {
        for (const list of [
            component.parent.unexpandedCompositesReady,
            component.parent.unexpandedCompositesNotReady,
        ]) {
            if (!list) {
                continue;
            }
            const ind = list.indexOf(component.componentIdx);
            if (ind !== -1) {
                list.splice(ind, 1);
            }
        }
    }

    if (
        component.shadows &&
        !component.shadows.propVariable &&
        !component.constructor.doNotExpandAsShadowed
    ) {
        return await expandShadowingComposite({ core, component });
    }

    // Call the static function createSerializedReplacements from the composite component
    // which returns an object containing a key "replacements" with value an array
    // of serialized components that will be turned into real components.
    // The replacement components will be used to replace
    // the composite itself as children for the composite's parent
    let initialNComponents;
    let result;
    const originalWorkspace = { ...component.replacementsWorkspace };

    do {
        initialNComponents = core._components.length;
        component.replacementsWorkspace = { ...originalWorkspace };
        result = await component.constructor.createSerializedReplacements({
            component: core._components[component.componentIdx], // to create proxy
            components: core._components,
            nComponents: core._components.length,
            workspace: component.replacementsWorkspace,
            componentInfoObjects: core.componentInfoObjects,
            allDoenetMLs: core.allDoenetMLs,
            flags: core.flags,
            resolveItem: core.dependencies.resolveItem.bind(core.dependencies),
            publicAliasSubstitutions: core.publicAliasSubstitutions.bind(core),
        });

        // If `core._components` changed in length while `createSerializedReplacements` was executing,
        // it means that some other action (like calling another `createSerializedReplacements`)
        // occurred while resolving state variables.
        // Since this would lead to collisions in assigned component indices, we rerun `createSerializedReplacements`.
        // TODO: are there any scenarios where this will lead to an infinite loop?
    } while (core._components.length !== initialNComponents);

    const newNComponents = result.nComponents;

    if (!(
        Number.isInteger(newNComponents) &&
        newNComponents >= core._components.length
    )) {
        throw Error(
            `Invalid nComponents returned by createSerializedReplacements for ${component.componentType}: `,
            newNComponents,
        );
    }

    let position = core._components[component.componentIdx].position;
    let sourceDoc = core._components[component.componentIdx].sourceDoc;
    let overwriteDoenetMLRange = component.componentType === "_copy";

    gatherDiagnosticsAndAssignDoenetMLRange({
        core,
        components: result.replacements,
        diagnostics: result.diagnostics,
        position,
        sourceDoc,
        overwriteDoenetMLRange,
    });
    reportConditionDiagnostics({ core, component });

    if (component.constructor.stateVariableToEvaluateAfterReplacements) {
        await component.stateValues[
            component.constructor.stateVariableToEvaluateAfterReplacements
        ];
    }

    if (result.replacements) {
        let serializedReplacements = result.replacements;

        await createAndSetReplacements({
            core,
            component,
            serializedReplacements,
            newNComponents,
        });
    } else {
        throw Error(
            `Invalid createSerializedReplacements of ${component.componentIdx}`,
        );
    }

    _finishExpanding({ core, componentIdx: component.componentIdx });

    return { success: true, compositesExpanded: [component.componentIdx] };
}

async function expandShadowingComposite({
    core,
    component,
}: {
    core: Core;
    component: any;
}) {
    if (
        core.updateInfo.compositesBeingExpanded.includes(
            component.shadows.componentIdx,
        )
    ) {
        // found a circular dependency,
        // as we are in the middle of expanding a composite
        // that we are now trying to shadow
        let compositeInvolved =
            core._components[component.shadows.componentIdx];
        // find non-shadow for error message, as that would be a component from document
        while (compositeInvolved.shadows) {
            compositeInvolved =
                core._components[compositeInvolved.shadows.componentIdx];
        }
        throw Error(
            `Circular dependency involving ${compositeInvolved.componentIdx}.`,
        );
    }

    let shadowedComposite = core._components[component.shadows.componentIdx];
    let compositesExpanded = [];

    if (!shadowedComposite.isExpanded) {
        let result = await expandCompositeComponent({
            core,
            component: shadowedComposite,
        });

        if (!result.success) {
            throw Error(
                `expand result of ${component.componentIdx} was not a success even though ready to expand.`,
            );
        }
        compositesExpanded.push(...result.compositesExpanded);
    }

    // we'll copy the replacements of the shadowed composite
    // and make those be the replacements of the shadowing composite
    let serializedReplacements: any[] = [];

    if (component.replacementsWorkspace.replacementsCreated === undefined) {
        component.replacementsWorkspace.replacementsCreated = 0;
    }

    const stateIdInfo = {
        prefix: await shadowReplacementsStateIdPrefix(
            component,
            shadowedComposite,
        ),
        num: component.replacementsWorkspace.replacementsCreated,
    };

    let newNComponents = core._components.length;

    // We address one complication from shadowing a component with copied in children.
    // In this case, the name resolver will already have the component indices of the serialized children of `component`.
    // The corresponding replacements of `component` should have those component indices.
    // However, those replacements already exist in the replacements of `shadowedComposite` which we are copying.
    // As a workaround, we create a map from the indices of the children of `shadowedComposite`
    // to the indices of the children of `component` and override the component indices created on the new replacements.
    // A composite whose replacements are made from parts of its serialized
    // children, such as `<pretzel>`'s arranger, is in the same situation; it
    // sets `mapShadowedReplacementIndicesThroughSerializedChildren` to use
    // this map. (`useSerializedChildrenComponentIndices`, below, is for a
    // composite such as `<group>` whose replacement `i` is serialized child
    // `i`; it cannot be used when replacements and children do not line up.)
    const idxMapOverride: Record<string, number> = {};
    const copyInChildren =
        shadowedComposite.attributes._copyInChildren?.primitive.value;
    if (
        copyInChildren ||
        component.constructor
            .mapShadowedReplacementIndicesThroughSerializedChildren
    ) {
        const componentChildren = JSON.parse(
            JSON.stringify(component.serializedChildren),
        );
        const shadowedChildren = JSON.parse(
            JSON.stringify(shadowedComposite.serializedChildren),
        );

        // We are reusing this code that maps indices from serialized components to get the map
        // from indices of `shadowedChildren` to indices of `componentChildren`.
        const res = createComponentIndicesFromSerializedChildren(
            shadowedChildren,
            componentChildren,
            newNComponents,
        );

        for (const idx in res.idxMap) {
            // the above code might also have created new indices, which we ignore
            if (res.idxMap[idx] < newNComponents) {
                idxMapOverride[idx] = res.idxMap[idx];
            }
        }
    }

    // A copy given a type (`<text extend="$cc"/>`) makes components of
    // that type, so a value reference among the replacements it copies is
    // copied as a component (`ValueRef.serialize`); a copy that is not
    // given one stands where the composite it copies does, and copies a
    // value reference as one.
    const valueReferenceAsComponent =
        component.attributes._createComponentOfType?.primitive != null;
    // as the mediating copy was made (`namesReachedThroughCopy`)
    const namesReached = namesReachedThroughCopy(
        core._components[component.shadows.compositeIdx],
    );
    const serializedShadowedReplacements = [];
    for (const repl of shadowedComposite.replacements) {
        if (typeof repl === "object") {
            serializedShadowedReplacements.push(
                await repl.serialize({
                    valueReferenceAsComponent,
                    namesReachedThroughCopy: namesReached,
                }),
            );
        } else {
            serializedShadowedReplacements.push(repl);
        }
    }
    const replacementsResult = createComponentIndicesForShadowedReplacements({
        serializedReplacements: serializedShadowedReplacements,
        shadowingComponent: component,
        nComponents: newNComponents,
        stateIdInfo,
        idxMapOverride,
    });
    newNComponents = replacementsResult.nComponents;
    serializedReplacements.push(...replacementsResult.components);

    if (component.constructor.addExtraSerializedChildrenWhenShadowing) {
        let rendered = true;
        if ("rendered" in component.state) {
            rendered = await component.state.rendered.value;
        }

        if (rendered) {
            // add any serialized children that are beyond the replacements we already have
            serializedReplacements.push(
                ...deepClone(
                    component.serializedChildren.slice(
                        serializedReplacements.length,
                    ),
                ),
            );
        }
    }

    adjustForCreateComponentIdxName({
        serializedReplacements,
        composite: component,
    });

    // Have three composites involved:
    // 1. the shadowing composite (component, the one we're trying to expand)
    // 2. the shadowed composite
    // 3. the composite mediating the shadowing
    //    (of which shadowing composite is the replacement)

    let nameOfCompositeMediatingTheShadow = component.shadows.compositeIdx;
    let compositeMediatingTheShadow =
        core._components[nameOfCompositeMediatingTheShadow];
    serializedReplacements = postProcessCopy({
        serializedComponents: serializedReplacements,
        componentIdx: nameOfCompositeMediatingTheShadow,
    });

    // the mark an award's `referencesAreResponses` gave this shadow
    newNComponents = addShadowingCompositeResponseMark({
        shadowingComponent: component,
        serializedReplacements,
        componentInfoObjects: core.componentInfoObjects,
        nComponents: newNComponents,
    });
    reserveComponentIndices(core, newNComponents);

    // If shadowed composite mediates the shadow of compositeMediatingTheShadow,
    // then we have a circular reference.
    let foundCircular = false;
    let shadowedByShadowed = shadowedComposite.mediatesShadows
        ?.filter((v: any) => v.propVariable === undefined)
        .map((v: any) => v.shadowed);

    while (shadowedByShadowed?.length > 0) {
        if (shadowedByShadowed.includes(nameOfCompositeMediatingTheShadow)) {
            foundCircular = true;
            // The same situation `<copy>` reports, so the same code. The
            // component type is an argument rather than a clause spliced into
            // the sentence, which is what lets the catalog say it either way.
            const circular = codedDiagnostic({
                type: "error",
                code: "doenet-e0005",
                args: {
                    componentType:
                        component.attributes._createComponentOfType?.primitive
                            ?.value ?? "none",
                },
                position: compositeMediatingTheShadow.position,
                sourceDoc: compositeMediatingTheShadow.sourceDoc,
            });
            serializedReplacements = [
                {
                    type: "serialized",
                    componentType: "_error",
                    componentIdx: newNComponents++,
                    attributes: {},
                    doenetAttributes: {},
                    children: [],
                    state: errorComponentState(circular.message, circular),
                    position: compositeMediatingTheShadow.position,
                    sourceDoc: compositeMediatingTheShadow.sourceDoc,
                },
            ];
            core.addDiagnostic(circular);

            break;
        }

        // recurse to check if one the shadowed components mediates
        // the shadow of compositeMediatingTheShadow
        shadowedByShadowed = shadowedByShadowed.reduce(
            (acc: any[], cIdx: number) => {
                let comp = core._components[cIdx];
                if (comp?.mediatesShadows) {
                    return [
                        ...acc,
                        ...comp.mediatesShadows
                            .filter((v: any) => v.propVariable === undefined)
                            .map((v: any) => v.shadowed),
                    ];
                } else {
                    return acc;
                }
            },
            [],
        );
    }

    if (!foundCircular) {
        // `replacementsCreated` is already initialized to 0 ~200 lines
        // earlier in this same function and is never re-set to undefined
        // between the two sites. The duplicate guard that used to live
        // here was dead. Removed per CORE_REFACTOR_DEFERRED.md
        // §"Drop dead `replacementsCreated` guard".

        let verificationResult = await verifyReplacementsMatchSpecifiedType({
            component,
            replacements: serializedReplacements,
            componentInfoObjects: core.componentInfoObjects,
            compositeAttributesObj: preprocessAttributesObject(
                component.constructor.createAttributesObject(),
            ),
            components: core._components,
            nComponents: newNComponents,
            stateIdInfo,
            publicAliasSubstitutions: core.publicAliasSubstitutions.bind(core),
        });

        for (const diagnostic of verificationResult.diagnostics) {
            core.addDiagnostic(diagnostic);
        }

        newNComponents = verificationResult.nComponents;

        serializedReplacements = verificationResult.replacements;

        addAttributesToSingleReplacement(
            serializedReplacements,
            component,
            core.componentInfoObjects,
        );
    }

    component.replacementsWorkspace.replacementsCreated = stateIdInfo.num;

    await createAndSetReplacements({
        core,
        component,
        serializedReplacements,
        newNComponents,
    });

    if (shadowedComposite.replacementsToWithhold > 0) {
        component.replacementsToWithhold =
            shadowedComposite.replacementsToWithhold;
    }

    _finishExpanding({ core, componentIdx: component.componentIdx });

    compositesExpanded.push(component.componentIdx);

    return { success: true, compositesExpanded };
}

/**
 * Pop `componentIdx` off `core.updateInfo.compositesBeingExpanded` to
 * record that the composite has finished expanding. Throws if the
 * composite was not on the in-progress list — that would indicate the
 * push/pop pairing in `expandCompositeComponent` /
 * `expandShadowingComposite` has drifted.
 */
function _finishExpanding({
    core,
    componentIdx,
}: {
    core: Core;
    componentIdx: number;
}) {
    const targetInd =
        core.updateInfo.compositesBeingExpanded.indexOf(componentIdx);
    if (targetInd === -1) {
        throw Error(
            `Something is wrong as we lost track that we were expanding ${componentIdx}`,
        );
    }
    core.updateInfo.compositesBeingExpanded.splice(targetInd, 1);
}

/**
 * Pad `core._components` out to `newNComponents` slots so the indices
 * already handed out by `createSerializedReplacements` (and reflected in
 * the resolver) cannot be reused by a subsequent expansion.
 */
function reserveComponentIndices(core: Core, newNComponents: number) {
    if (newNComponents > core._components.length) {
        core._components[newNComponents - 1] = undefined;
    }
}

/**
 * The prefix of the `stateId`s given to the replacements of `shadowing`, a
 * composite made from the replacements of `shadowed`. See
 * `stateIdSegmentForCopiesOfReplacements`. The segment is held in
 * `shadowing`'s workspace, as the segment of copies of its replacements: they
 * come from the same part of the DoenetML as `shadowed`'s do now.
 */
export async function shadowReplacementsStateIdPrefix(
    shadowing: any,
    shadowed: any,
) {
    const segment = await stateIdSegmentForCopiesOfReplacements(shadowed);
    shadowing.replacementsWorkspace.stateIdSegmentOfShadowed = segment;
    return `${shadowing.stateId}|${segment}`;
}

/**
 * If `composite` has `_createComponentIdx` specified,
 * then its one replacement should have the componentIdx.
 * Similarly, if it has `_createComponentName` specified,
 * then its one replacement should receive that name.
 */
export function adjustForCreateComponentIdxName({
    serializedReplacements,
    composite,
}: {
    serializedReplacements: any[];
    composite: any;
}) {
    if (serializedReplacements.length === 1) {
        const createdType =
            composite.attributes._createComponentOfType?.primitive?.value;
        if (
            typeof serializedReplacements[0] === "string" &&
            createdType != undefined &&
            composite.attributes._createComponentIdx?.primitive.value !=
                undefined
        ) {
            // A string, such as the text of a case of a `<conditionalContent>`
            // (`<case>no</case>`), is made the type the composite is given
            // (`<text extend="$cc"/>`) to take the index and name (#2433).
            serializedReplacements[0] = {
                type: "serialized",
                componentType: createdType,
                componentIdx: undefined,
                stateId: `${composite.stateId}|_string`,
                attributes: {},
                doenetAttributes: {},
                state: {},
                children: [serializedReplacements[0]],
            };
        }
        if (
            composite.attributes._createComponentIdx?.primitive.value !=
            undefined
        ) {
            serializedReplacements[0].componentIdx =
                composite.attributes._createComponentIdx.primitive.value;
        }

        if (
            composite.attributes._createComponentName?.primitive.value !=
            undefined
        ) {
            serializedReplacements[0].attributes.name = {
                type: "primitive",
                name: "name",
                primitive: {
                    type: "string",
                    value: composite.attributes._createComponentName.primitive
                        .value,
                },
            };
        }
    }
}

/**
 * Register `serializedReplacements` with the resolver and create them as
 * `component`'s replacements.
 *
 * Both halves report the same way. A composite that cannot produce its
 * replacements shows an error in its own place and the rest of the document
 * builds around it; before, only the second half did that and a failure
 * registering the names escaped expansion and blanked the page (#1950).
 */
export async function createAndSetReplacements({
    core,
    component,
    serializedReplacements,
    newNComponents,
}: {
    core: Core;
    component: any;
    serializedReplacements: any[];
    newNComponents: number;
}) {
    // Reserve the indices ahead of the guard below, rather than after
    // registering with the resolver as the callers used to:
    // `createSerializedReplacements` has already handed them out, and now that
    // a failure registering them is caught rather than fatal, a later expansion
    // would otherwise hand out the same ones again.
    reserveComponentIndices(core, newNComponents);

    // Registering with the resolver stays outside the parameter stack, where it
    // was when it was the caller's step, so that `setErrorReplacements` builds
    // its `_error` component with the composite's shared parameters pushed
    // however the failure arose.
    let registrationFailure: any = null;
    try {
        await addReplacementsToResolver({
            core,
            serializedReplacements,
            component,
        });
    } catch (e: any) {
        rethrowIfCircular(e);
        registrationFailure = e;
    }

    core.parameterStack.push(component.sharedParameters, false);

    if (registrationFailure) {
        await setReplacementsToError(core, component, registrationFailure);
    } else {
        try {
            let replacementResult = await createIsolatedComponents({
                core,
                serializedComponents: serializedReplacements,
                ancestors: component.ancestors,
                shadow: true,
                componentsReplacementOf: component,
            });
            component.replacements = replacementResult.components;
        } catch (e: any) {
            rethrowIfCircular(e);
            await setReplacementsToError(core, component, e);
        }
    }
    core.parameterStack.pop();

    await core.dependencies.addBlockersFromChangedReplacements(component);

    component.isExpanded = true;

    // A list component among the items is indexed by its entries.
    await giveListEntriesToIndexParent({ core, composite: component });
    // What an index after a group holding only a reference does with what
    // the reference made, now that it is made
    await giveReferenceContentToIndexParent({ core, composite: component });
}

/**
 * Put `component` into its error state: its replacements become the one
 * `_error` component that carries `e`'s message, and the message is added to
 * the document's diagnostics beside the composite.
 */
async function setReplacementsToError(core: Core, component: any, e: any) {
    console.error(e);
    component.replacements = await core.setErrorReplacements({
        composite: component,
        message: e.message,
        source: e,
    });
}

export async function replaceCompositeChildren({
    core,
    parent,
}: {
    core: Core;
    parent: any;
}) {
    // If a composite is not directly matched by any childGroup, replace
    // the composite with its replacements, expanding it if not already
    // expanded.
    delete parent.placeholderActiveChildrenIndices;
    delete parent.placeholderActiveChildrenIndicesByComposite;
    delete parent.compositeReplacementActiveRange;

    let undisplayableErrorChildren;

    let nPlaceholdersAdded = 0;

    for (
        let childInd = 0;
        childInd < parent.activeChildren.length;
        childInd++
    ) {
        let child = parent.activeChildren[childInd];

        if (
            child instanceof
            core.componentInfoObjects.allComponentClasses._composite
        ) {
            // if composite itself is in the child logic
            // then don't replace it with its replacements
            // but leave the composite as an activeChild
            if (
                findChildGroup({
                    core,
                    childType: child.componentType,
                    parentClass: parent.constructor,
                }).success
            ) {
                continue;
            }

            let replaceWithPlaceholders = false;

            // if an unexpanded composite has a createComponentOfType specified
            // replace with a placeholder
            // otherwise, leave composite as an activeChild
            if (!child.isExpanded) {
                if (child.attributes._createComponentOfType?.primitive) {
                    replaceWithPlaceholders = true;
                } else {
                    continue;
                }
            }

            let replacements;

            if (replaceWithPlaceholders) {
                // A composite given a type makes exactly one component,
                // so it is replaced by a single placeholder.
                let componentType =
                    core.componentInfoObjects.componentTypeAsWritten(
                        child.attributes._createComponentOfType.primitive.value,
                    );
                replacements = [
                    {
                        componentType,
                        fromComposite: child.componentIdx,
                        placeholderInd: nPlaceholdersAdded,
                    },
                ];
                nPlaceholdersAdded++;

                parent.hasPlaceholderActiveChildren = true;
                let placeholdInds = [childInd];

                if (!parent.placeholderActiveChildrenIndices) {
                    parent.placeholderActiveChildrenIndices = [];
                }
                parent.placeholderActiveChildrenIndices.push(...placeholdInds);

                if (!parent.placeholderActiveChildrenIndicesByComposite) {
                    parent.placeholderActiveChildrenIndicesByComposite = {};
                }
                parent.placeholderActiveChildrenIndicesByComposite[
                    child.componentIdx
                ] = placeholdInds;
            } else {
                // don't use any replacements that are marked as being withheld
                await markWithheldReplacementsInactive({
                    core,
                    composite: child,
                });

                replacements = child.replacements;
                if (child.replacementsToWithhold > 0) {
                    replacements = replacements.slice(
                        0,
                        -child.replacementsToWithhold,
                    );
                }

                // don't include blank string replacements if parent excludes blank children
                if (
                    !parent.constructor.includeBlankStringChildren ||
                    parent.constructor.removeBlankStringChildrenPostSugar
                ) {
                    replacements = replacements.filter(
                        (x: any) => typeof x !== "string" || /\S/.test(x),
                    );
                }
            }

            if (!parent.compositeReplacementActiveRange) {
                parent.compositeReplacementActiveRange = [];
            }

            // Record whether or not each component can be considered an element of a list.
            // If this composite or a containing composite has asList set,
            // then it may be turned into a list if all the components can be list elements.

            // All inline components and any components with canBeInList set
            // are considered potential components for a list. A value
            // reference (`_ref`) counts as the type it stands in for.
            let replacementsCanBeInList = replacements.map((repl: any) =>
                Boolean(
                    typeof repl !== "object" ||
                    (core.componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType:
                            repl.presentedComponentType ?? repl.componentType,
                        baseComponentType: "_inline",
                    }) &&
                        repl.constructor.canBeInList !== false) ||
                    repl.constructor.canBeInList,
                ),
            );

            // An enclosing composite recorded this child as one entry of its
            // own range; now that the child has become `replacements.length`
            // children, widen that range and put the replacements' eligibility
            // in the entry's place. `potentialListComponents` is indexed from
            // the range's own `firstInd`, not from the parent's children.
            for (let otherCompositeObject of parent.compositeReplacementActiveRange) {
                if (otherCompositeObject.lastInd >= childInd) {
                    otherCompositeObject.lastInd += replacements.length - 1;
                    otherCompositeObject.potentialListComponents.splice(
                        childInd - otherCompositeObject.firstInd,
                        1,
                        ...replacementsCanBeInList,
                    );
                }
            }

            if (
                replacements.some(
                    (repl: any) => repl.componentType === "_error",
                ) &&
                !showsChildErrors(core, parent)
            ) {
                // The composite returned an error but this parent cannot display child errors,
                // so remove it from the replacements
                // (to avoid a confusing warning about an invalid _error child)
                // and store it in undisplayableErrorChildren.
                // We will add these error children to an ancestor that can display them, below.

                if (!undisplayableErrorChildren) {
                    undisplayableErrorChildren = [];
                }
                let errorReplacements = replacements.filter(
                    (repl: any) => repl.componentType === "_error",
                );
                replacements = replacements.filter(
                    (repl: any) => repl.componentType !== "_error",
                );
                undisplayableErrorChildren.push(...errorReplacements);
            }

            // compositeReplacementActiveRange will be used
            // - in renderers to determined if they should add commas
            // - in child dependencies, where they will be translated for matched children
            //   and used in some components to determine if those children can be formed into a list
            if (child.isExpanded) {
                parent.compositeReplacementActiveRange.push({
                    compositeIdx: child.componentIdx,
                    compositeName:
                        core.rootNames?.[child.componentIdx] ??
                        "_id_" + child.componentIdx.toString(),
                    extendIdx: await child.stateValues.extendIdx,
                    unresolvedPath: await child.stateValues.unresolvedPath,
                    firstInd: childInd,
                    lastInd: childInd + replacements.length - 1,
                    asList: await child.stateValues.asList,
                    // a composite whose replacements are a list, whatever
                    // its `asList` (D82, LISTS-1.1)
                    ...(child.constructor.replacementsAreAList
                        ? { isList: true }
                        : {}),
                    potentialListComponents: replacementsCanBeInList,
                });
            }

            parent.activeChildren.splice(childInd, 1, ...replacements);

            // Update allChildren object with info on composite and its replacemnts
            let allChildrenObj = parent.allChildren[child.componentIdx];
            delete allChildrenObj.activeChildrenIndex;
            for (let ind2 = 0; ind2 < replacements.length; ind2++) {
                let replacement = replacements[ind2];
                if (replacement.componentIdx != undefined) {
                    // ignore placeholder, string, and primitive number active children
                    parent.allChildren[replacement.componentIdx] = {
                        activeChildrenIndex: childInd + ind2,
                        component: replacement,
                    };
                }
            }

            // find index of child in allChildrenOrdered
            // and place replacements immediately afterward
            let ind2 = parent.allChildrenOrdered.indexOf(child.componentIdx);
            parent.allChildrenOrdered.splice(
                ind2 + 1,
                0,
                ...replacements
                    .filter((x: any) => typeof x === "object")
                    .map((x: any) =>
                        x.componentIdx ? x.componentIdx : x.placeholderInd,
                    ),
            );

            if (replacements.length !== 1) {
                // if replaced composite with anything other than one replacement
                // shift activeChildrenIndices of later children
                let nShift = replacements.length - 1;
                for (
                    let ind2 = childInd + replacements.length;
                    ind2 < parent.activeChildren.length;
                    ind2++
                ) {
                    let child2 = parent.activeChildren[ind2];
                    if (child2.componentIdx != undefined) {
                        parent.allChildren[
                            child2.componentIdx
                        ].activeChildrenIndex += nShift;
                    }
                }
            }

            // rewind one index, in case any of the new activeChildren are composites
            childInd--;
        }
    }

    if (undisplayableErrorChildren) {
        await addUndisplayableErrorChildrenToAncestor({
            core,
            parent,
            undisplayableErrorChildren,
        });
    }
}

/**
 * Whether `component` shows an `_error` child: a container that displays
 * its children's errors (`canDisplayChildErrors`), or a `<graph>`, which
 * leaves a child in error out of what it draws and shows it below its
 * board (`leavesOutChildErrors`, DIAGNOSTICS-2.5), so that an error a composite in
 * a graph produces is shown below the graph, as one written there is.
 */
function showsChildErrors(core: Core, component: any) {
    return Boolean(
        component.constructor.canDisplayChildErrors ||
        (component.constructor.leavesOutChildErrors &&
            core.componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: component.componentType,
                baseComponentType: "graph",
            })),
    );
}

async function addUndisplayableErrorChildrenToAncestor({
    core,
    parent,
    undisplayableErrorChildren,
}: {
    core: Core;
    parent: any;
    undisplayableErrorChildren: any[];
}) {
    // If parent had an error added by a composite, but it can't display errors,
    // then look for an ancestor that can display errors
    // (which will exist since document can display errors).
    // Add the errors to the defining children of that ancestor.
    let ancestorToDisplayErrors = parent;
    let definingChildIndToAddError;
    while (!showsChildErrors(core, ancestorToDisplayErrors)) {
        let nextAncestor = core._components[ancestorToDisplayErrors.parentIdx];

        definingChildIndToAddError = nextAncestor.definingChildren.indexOf(
            ancestorToDisplayErrors,
        );

        ancestorToDisplayErrors = nextAncestor;
    }

    // if child wasn't a defining child, put the error as the first child
    if (definingChildIndToAddError === -1) {
        definingChildIndToAddError = 0;
    }

    ancestorToDisplayErrors.definingChildren.splice(
        definingChildIndToAddError,
        0,
        ...undisplayableErrorChildren,
    );

    await processNewDefiningChildren({
        core,
        parent: ancestorToDisplayErrors,
        expandComposites: false,
    });
}

async function markWithheldReplacementsInactive({
    core,
    composite,
}: {
    core: Core;
    composite: any;
}) {
    let numActive = composite.replacements.length;

    if (await composite.stateValues.isInactiveCompositeReplacement) {
        numActive = 0;
    } else if (composite.replacementsToWithhold > 0) {
        numActive -= composite.replacementsToWithhold;
    }

    for (let repl of composite.replacements.slice(0, numActive)) {
        await changeInactiveComponentAndDescendants({
            core,
            component: repl,
            inactive: false,
        });
    }

    for (let repl of composite.replacements.slice(numActive)) {
        await changeInactiveComponentAndDescendants({
            core,
            component: repl,
            inactive: true,
        });
    }

    // composite is newly active
    // if updates to replacements were postponed
    // add them back to the queue
    if (!(await composite.stateValues.isInactiveCompositeReplacement)) {
        let cIdx = composite.componentIdx;
        if (core.updateInfo.inactiveCompositesToUpdateReplacements.has(cIdx)) {
            core.updateInfo.inactiveCompositesToUpdateReplacements.delete(cIdx);
            core.updateInfo.compositesToUpdateReplacements.add(cIdx);
        }
    }
}

export async function changeInactiveComponentAndDescendants({
    core,
    component,
    inactive,
}: {
    core: Core;
    component: any;
    inactive: boolean;
}) {
    if (typeof component !== "object") {
        return;
    }

    if (
        (await component.stateValues.isInactiveCompositeReplacement) !==
        inactive
    ) {
        component.state.isInactiveCompositeReplacement.value = inactive;
        if (component.constructor.holdsUnenteredEdit) {
            if (inactive) {
                // a withheld input isn't focused
                core.inputNoLongerFocused(component.componentIdx);
            } else {
                // shown again: an edit it holds is committed (D50)
                core.inputsToCommit.add(component.componentIdx);
            }
        }
        await core.markUpstreamDependentsStale({
            component,
            varName: "isInactiveCompositeReplacement",
        });
        core.dependencies.recordActualChangeInUpstreamDependencies({
            component,
            varName: "isInactiveCompositeReplacement",
        });
        for (const childIdxStr in component.allChildren) {
            await changeInactiveComponentAndDescendants({
                core,
                component: core._components[childIdxStr],
                inactive,
            });
        }

        for (let attrName in component.attributes) {
            let attrComp = component.attributes[attrName].component;
            if (attrComp) {
                await changeInactiveComponentAndDescendants({
                    core,
                    component: core._components[attrComp.componentIdx],
                    inactive,
                });
            }
        }

        if (component.replacements) {
            await markWithheldReplacementsInactive({
                core,
                composite: component,
            });
        }
    }
}

/**
 * Walk `replacements`, substituting each expanded composite for its
 * own replacements (recursively). Composites that are not yet expanded
 * are kept in place and recorded in `unexpandedCompositesReady` or
 * `unexpandedCompositesNotReady` based on whether
 * `readyToExpandWhenResolved` has resolved, so the caller can decide
 * to wait for or force their expansion.
 *
 * `recurseNonStandardComposites` widens the "what counts as a composite"
 * test to include non-standard composites. `includeWithheldReplacements`
 * keeps replacements past `replacementsToWithhold`. `stopIfHaveProp`,
 * if set, names a state variable: a composite that publicly exposes
 * that variable is treated as the replacement itself rather than
 * recursed into. `stopAtListComposites` does the same for a composite
 * that can be shown as a list (its state has `asList`), so that a copy
 * of the replacements keeps the list, commas and all.
 * `stopAtWrappersOfSeveral` does the same for a wrapper holding several
 * components ({@link isWrapperOfSeveral}), which a property is not passed
 * into (D41 decision 3, LISTS-2.4); it is still recorded among
 * `compositesFound`, so a change of what it holds is followed.
 */
export function recursivelyReplaceCompositesWithReplacements({
    core,
    replacements,
    recurseNonStandardComposites = false,
    includeWithheldReplacements = false,
    stopIfHaveProp,
    stopAtListComposites = false,
    stopAtWrappersOfSeveral = false,
}: {
    core: Core;
    replacements: any[];
    recurseNonStandardComposites?: boolean;
    includeWithheldReplacements?: boolean;
    stopIfHaveProp?: string;
    stopAtListComposites?: boolean;
    stopAtWrappersOfSeveral?: boolean;
}): {
    compositesFound: number[];
    newReplacements: any[];
    unexpandedCompositesReady: number[];
    unexpandedCompositesNotReady: number[];
} {
    let compositesFound: number[] = [];
    let newReplacements: any[] = [];
    let unexpandedCompositesReady: number[] = [];
    let unexpandedCompositesNotReady: number[] = [];

    for (let replacement of replacements) {
        const isComposite = core.componentInfoObjects.isCompositeComponent({
            componentType: replacement.componentType,
            includeNonStandard: recurseNonStandardComposites,
        });

        if (!isComposite) {
            newReplacements.push(replacement);
            continue;
        }

        if (stopIfHaveProp) {
            const checkForPublic = core.matchPublicStateVariables({
                stateVariables: [stopIfHaveProp],
                componentClass: replacement.constructor,
            })[0];

            if (
                !checkForPublic.startsWith("__not_public_") &&
                !propertyNotOwnOf(replacement, stopIfHaveProp)
            ) {
                // The composite has a public state variable that matches `stopIfHaveProp`.
                // Therefore, we don't recurse to its replacements but treat the composite itself as the replacement.
                newReplacements.push(replacement);
                continue;
            }
        }

        if (stopAtListComposites && "asList" in replacement.state) {
            newReplacements.push(replacement);
            continue;
        }

        compositesFound.push(replacement.componentIdx);

        if (stopAtWrappersOfSeveral && isWrapperOfSeveral(replacement)) {
            newReplacements.push(replacement);
            continue;
        }

        if (!replacement.isExpanded) {
            if (replacement.state.readyToExpandWhenResolved.isResolved) {
                unexpandedCompositesReady.push(replacement.componentIdx);
            } else {
                unexpandedCompositesNotReady.push(replacement.componentIdx);
            }
            newReplacements.push(replacement);
            continue;
        }

        let replacementReplacements = replacement.replacements;
        if (
            !includeWithheldReplacements &&
            replacement.replacementsToWithhold > 0
        ) {
            replacementReplacements = replacementReplacements.slice(
                0,
                -replacement.replacementsToWithhold,
            );
        }
        const recursionResult = recursivelyReplaceCompositesWithReplacements({
            core,
            replacements: replacementReplacements,
            recurseNonStandardComposites,
            includeWithheldReplacements,
            stopIfHaveProp,
            stopAtListComposites,
            stopAtWrappersOfSeveral,
        });
        compositesFound.push(...recursionResult.compositesFound);
        newReplacements.push(...recursionResult.newReplacements);
        unexpandedCompositesReady.push(
            ...recursionResult.unexpandedCompositesReady,
        );
        unexpandedCompositesNotReady.push(
            ...recursionResult.unexpandedCompositesNotReady,
        );
    }

    return {
        compositesFound,
        newReplacements,
        unexpandedCompositesReady,
        unexpandedCompositesNotReady,
    };
}
