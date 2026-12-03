import { LIST_ENTRY_ARRAY_PREFIX } from "../utils/listEntryReference";
import {
    missingWhileListEntryMissingDefinition,
    missingWhileSourceMissingDefinition,
    namesNothingWhileSourceDoesDefinition,
} from "../utils/missing";
import {
    describeReferentVariable,
    nullMeansMissing,
} from "../utils/referentDescription";
import { expressionAttributeDefinitions } from "../utils/expressionAttribute";
import type Core from "../Core";
import { reportInternalError } from "../utils/internalErrors";
import type { ComponentIdx } from "@doenet/utils";
import {
    deriveChildResultsFromDefiningChildren,
    noteReferencedWhole,
    noteReferencedWholeWithin,
} from "./ChildMatcher";
import {
    addChildrenAndRecurseToShadows,
    registerComponent,
} from "./ComponentLifecycle";
import {
    componentAndRenderedDescendants,
    expandAllComposites,
} from "./CompositeExpander";
import { addComponentsToResolver } from "./ResolverAdapter";
import { createStateVariableDefinitions } from "./StateVariableDefinitionFactory";
import { initializeComponentStateVariables } from "./StateVariableInitializer";
import { CircularDependencyError } from "./dependencies/CircularDependencyError";
import {
    convertToErrorComponent,
    errorComponentState,
} from "../utils/dast/errors";
import { diagnosticCodeFrom } from "../utils/diagnostics";
import { gatherVariantComponents } from "../utils/variants";
import { unwrapSource } from "../utils/dast/convertNormalizedDast";
import { extractCreateComponentIdxMapping } from "../utils/componentIndices";
import { noteReaderWritable } from "../utils/readerWritable";

// Most components keep no children serialized (only classes with a static
// `keepChildrenSerialized` do), so they all share one frozen empty array
// instead of allocating one apiece. Frozen so an accidental in-place
// mutation throws instead of corrupting every other component.
const EMPTY_SERIALIZED_CHILDREN: any[] = Object.freeze([]) as any;

/**
 * Builds component instances from serialized DAST. Handles the recursive
 * walk that creates a parent before its children, registers each new
 * component in the live tree (`core._components`), wires up state-variable
 * definitions and initial dependencies, and on the initial document load
 * performs the post-creation flush of error components requested by
 * state-variable definitions.
 *
 * The expansion of composite components into their replacements is the
 * responsibility of `CompositeExpander` (mutual recursion is expected).
 *
 * Stateless — each function takes a back-reference to Core to read the
 * hot fields (`_components`, `componentInfoObjects`, `parameterStack`,
 * `dependencies`, `updateInfo`, `numerics`, `flags`, `coreFunctions`,
 * `document`, `componentIdxByStateId`, `nTimesAddedComponents`,
 * `rootNames`, `createComponentIdxMapping`, `errorComponentsToAdd`,
 * `initialAddPhase`) and to dispatch through the other extracted managers.
 */

/**
 * Whether `serializedComponent`, an `_error`, is a copy of an `_error` that
 * has been made already, and so reported already: serialized from it
 * (`originalIdx`), by a reference to it or to something holding it.
 */
function isCopyOfReportedError(serializedComponent: any, core: Core): boolean {
    const originalIdx = serializedComponent.originalIdx;
    return (
        originalIdx != undefined &&
        core._components[originalIdx]?.componentType === "_error"
    );
}

/**
 * The error diagnostic an `_error` component reports, read back off its
 * `state`: an `_error` built from a coded error (`convertToErrorComponent`)
 * stays coded, and one built from a bare string stays a bare string.
 */
function errorDiagnosticOf(serializedComponent: any) {
    return {
        type: "error" as const,
        message: serializedComponent.state.message,
        ...diagnosticCodeFrom(serializedComponent.state),
        position: serializedComponent.position,
        sourceDoc: serializedComponent.sourceDoc,
    };
}

/**
 * In production, an `_error` made after load, whose error was not reported
 * at load, is missing instead (DIAG-7, `ErrorsAfterLoad`): its error is
 * reported as a warning, and a blank (`＿`) is shown in its place rather than
 * an error box, so a reader never sees an error appear. Anything else is
 * returned as it is.
 */
function missingInPlaceOfErrorAfterLoad(
    serializedComponent: any,
    core: Core,
): any {
    const manager = core.diagnosticsManager;
    if (
        serializedComponent.componentType !== "_error" ||
        manager.errorsAfterLoad !== "warn" ||
        !manager.loaded ||
        isCopyOfReportedError(serializedComponent, core)
    ) {
        return serializedComponent;
    }
    const diagnostic = errorDiagnosticOf(serializedComponent);
    if (!manager.isErrorAfterLoad(diagnostic)) {
        return serializedComponent;
    }
    // reported as a warning (`DiagnosticsManager._afterLoad`)
    core.addDiagnostic(diagnostic);
    return {
        type: "serialized",
        componentType: "_missing",
        componentIdx: serializedComponent.componentIdx,
        stateId: serializedComponent.stateId,
        position: serializedComponent.position,
        sourceDoc: serializedComponent.sourceDoc,
        attributes: {},
        doenetAttributes: {},
        state: {},
        children: [],
    };
}

/**
 * Build a list of ancestor descriptors with `parent` prepended to its own
 * `ancestors` chain — the canonical shape consumed by component
 * constructors and by `createIsolatedComponents` recursion.
 */
function ancestorsForChild(parent: any): any[] {
    return [
        {
            componentIdx: parent.componentIdx,
            componentClass: parent.constructor,
        },
        ...parent.ancestors,
    ];
}

/**
 * Top-level entry point for materializing serialized DAST into live
 * component instances. On `initialAdd` the resulting tree becomes
 * `core.document` and is followed by the full initial-render pipeline
 * (composite expansion, state-variable evaluation, queued error flush,
 * renderer instructions). Otherwise the new components are spliced into
 * `parent`'s defining children at `indexOfDefiningChildren`.
 */
export async function addComponents({
    core,
    serializedComponents,
    parentIdx,
    indexOfDefiningChildren,
    initialAdd = false,
}: {
    core: Core;
    serializedComponents: any;
    parentIdx?: ComponentIdx;
    indexOfDefiningChildren?: number;
    initialAdd?: boolean;
}) {
    core.initialAddPhase = initialAdd;

    if (!Array.isArray(serializedComponents)) {
        serializedComponents = [serializedComponents];
    }

    let parent;
    let ancestors: any[] = [];

    if (!initialAdd) {
        parent = core._components[parentIdx!];
        if (!parent) {
            reportInternalError(
                `Cannot add children to parent ${parentIdx} as ${parentIdx} does not exist`,
            );
            return [];
        }

        ancestors = ancestorsForChild(parent);

        core.parameterStack.push(parent.sharedParameters, false);

        core.nTimesAddedComponents = (core.nTimesAddedComponents ?? 0) + 1;

        addComponentsToResolver({
            core,
            components: serializedComponents,
            parentIdx: parentIdx!,
        });
    }
    // Wall-clock phase timings of the initial document build, published as
    // `core.loadPhaseTimings` for the performance harness
    // (Doenet/DoenetML#2026, #2126). Diagnostic only.
    // Only the initial build reads the clock; a later structural add skips it.
    const phaseTimings: Record<string, number> = {};
    const loadStart = initialAdd ? performance.now() : 0;
    let phaseStart = loadStart;
    /** Add the time since the previous mark to `phaseTimings[name]`. */
    function markPhase(name: string) {
        if (!initialAdd) {
            return;
        }
        const now = performance.now();
        phaseTimings[name] = (phaseTimings[name] ?? 0) + now - phaseStart;
        phaseStart = now;
    }
    let createResult = await createIsolatedComponents({
        core,
        serializedComponents,
        ancestors,
    });
    markPhase("createIsolatedComponents");
    if (!initialAdd) {
        core.parameterStack.pop();
    }

    const newComponents = createResult.components;

    let deletedComponents: Record<string, any> = {};
    let addedComponents: Record<string, any> = {};
    newComponents.forEach((x: any) => (addedComponents[x.componentIdx] = x));

    if (initialAdd) {
        if (newComponents.length !== 1) {
            throw Error(
                "Initial components need to be an array of just one component.",
            );
        }
        core.document = newComponents[0];

        phaseStart = performance.now();
        await _expandAllCompositesBothPasses(core, phaseTimings);
        phaseStart = performance.now();
        await _drainStateVariablesToEvaluate(core);
        markPhase("drainStateVariablesToEvaluate");

        await addQueuedErrorComponentsFromStateVariables({ core });

        await core.replacementChangesFromCompositesToUpdate();
        markPhase("errorsAndReplacementChanges");

        let results = await core.initializeRenderedComponentInstruction(
            core.document,
        );
        markPhase("initializeRenderedComponentInstruction");

        if (core.errorComponentsToAdd.length > 0) {
            await addQueuedErrorComponentsFromStateVariables({ core });

            // Adding queued _error components can touch composites and alter
            // what needs to be rendered from the document root.
            await core.replacementChangesFromCompositesToUpdate();
            markPhase("errorsAndReplacementChanges");

            results = await core.initializeRenderedComponentInstruction(
                core.document,
            );
            markPhase("initializeRenderedComponentInstruction");
        }

        core.documentRendererInstructions = results.componentToRender;

        let updateInstructions = [
            {
                instructionType: "updateRendererStates",
                rendererStatesToUpdate: results.rendererStatesToUpdate,
            },
        ];

        core.callUpdateRenderers({ updateInstructions }, true);

        // if have some states to force update
        // then post these updates without setting init to true
        if (results.rendererStatesToForceUpdate.length > 0) {
            let updateInstructions = [
                {
                    instructionType: "updateRendererStates",
                    rendererStatesToUpdate: results.rendererStatesToForceUpdate,
                },
            ];
            core.callUpdateRenderers({ updateInstructions });
        }

        // initializing renderer instructions could trigger more composite updates
        // (presumably from deriving child results)
        // if so, make replacement changes and update renderer instructions again
        // TODO: should we check for child results earlier so we don't have to check them
        // when updating renderer instructions?
        markPhase("callUpdateRenderers");
        await _drainCompositesToUpdateReplacements(core);
        markPhase("drainCompositesToUpdateReplacements");

        await core.processStateVariableTriggers(true);
        markPhase("processStateVariableTriggers");

        phaseTimings.total = performance.now() - loadStart;
        core.loadPhaseTimings = phaseTimings;
    } else {
        if (parent === undefined) {
            throw Error("Must specify parent when adding components.");
        }
        if (indexOfDefiningChildren === undefined) {
            indexOfDefiningChildren = parent.definingChildren.length;
        }

        let addResults = await addChildrenAndRecurseToShadows({
            core,
            parent,
            indexOfDefiningChildren: indexOfDefiningChildren!,
            newChildren: newComponents,
        });
        if (!addResults.success) {
            throw Error(
                "Couldn't satisfy child logic result.  Need informative error message",
            );
        }
        Object.assign(addedComponents, addResults.addedComponents);
        Object.assign(deletedComponents, addResults.deletedComponents);

        await _expandAllCompositesBothPasses(core);
        await _drainStateVariablesToEvaluate(core);
        await core.replacementChangesFromCompositesToUpdate();

        await core.updateRendererInstructions({
            componentNamesToUpdate: await componentAndRenderedDescendants({
                core,
                component: parent,
            }),
        });

        // updating renderer instructions could trigger more composite updates
        // (presumably from deriving child results)
        // if so, make replacement changes and update renderer instructions again
        // TODO: should we check for child results earlier so we don't have to check them
        // when updating renderer instructions?
        await _drainCompositesToUpdateReplacements(core);

        await core.processStateVariableTriggers(true);
    }

    core.initialAddPhase = false;
    return newComponents;
}

/**
 * The components a component being made is made in, for a cycle found
 * before it exists: the composite it is made by, and its parent
 * (`CircularDependencyError.componentIndices`).
 */
function madeIn(ancestors: any, componentsReplacementOf: any): number[] {
    const found: number[] = [];
    if (componentsReplacementOf?.componentIdx !== undefined) {
        found.push(componentsReplacementOf.componentIdx);
    }
    const parentIdx = ancestors?.[0]?.componentIdx;
    if (parentIdx !== undefined) {
        found.push(parentIdx);
    }
    return found;
}

/**
 * Walks `serializedComponents` and produces matching live component
 * instances without splicing them into any parent's defining-children
 * list — used for replacements, attribute components, error components,
 * and reference-resolution sub-trees that get attached by their caller.
 * Mutually recursive with `createChildrenThenComponent` (children are
 * built before their parent is constructed).
 */
export async function createIsolatedComponents({
    core,
    serializedComponents,
    ancestors,
    shadow = false,
    componentsReplacementOf,
}: {
    core: Core;
    serializedComponents: any[];
    ancestors: any;
    shadow?: boolean;
    componentsReplacementOf?: any;
}) {
    const newComponents: any[] = [];

    let lastErrorMessage = "";

    const res = extractCreateComponentIdxMapping(serializedComponents);
    Object.assign(
        core.createComponentIdxMapping,
        res.createComponentIdxMapping,
    );

    for (let serializedComponent of serializedComponents) {
        if (typeof serializedComponent !== "object") {
            newComponents.push(serializedComponent);
            continue;
        }

        serializedComponent = missingInPlaceOfErrorAfterLoad(
            serializedComponent,
            core,
        );

        let componentClass =
            core.componentInfoObjects.allComponentClasses[
                serializedComponent.componentType
            ];
        if (componentClass === undefined) {
            // Note: This error shouldn't get reached from author-typed code,
            // as it should get caught by the correctComponentTypeCapitalization function.
            // However, it could get called from Javascript if developers
            // create a serialized component that doesn't exist.
            const message = `Invalid component type: \`<${serializedComponent.componentType}>\`.`;

            core.diagnosticsManager.markPending();

            const convertResult = convertToErrorComponent(
                serializedComponent,
                message,
            );
            serializedComponent = convertResult.component;

            lastErrorMessage = message;

            componentClass =
                core.componentInfoObjects.allComponentClasses[
                    serializedComponent.componentType
                ];
        }

        componentClass =
            componentClass.classForSerializedComponent(serializedComponent);

        if (!serializedComponent.doenetAttributes) {
            serializedComponent.doenetAttributes = {};
        }

        let componentIdx = serializedComponent.componentIdx;
        if (componentIdx === undefined) {
            console.log(serializedComponent);
            throw Error("Found a serialized component without a componentIdx");
        }

        noteReaderWritable(
            serializedComponent,
            componentIdx,
            core.readerWritable,
            core.readerPlaced,
        );
        noteReferencedWhole(
            serializedComponent,
            core.componentsReferencedWhole,
        );

        const createResult = await createChildrenThenComponent({
            core,
            serializedComponent,
            componentIdx,
            ancestors,
            componentClass,
            shadow,
            componentsReplacementOf,
        });

        const newComponent = createResult.newComponent;
        newComponents.push(newComponent);

        if (createResult.lastErrorMessage) {
            lastErrorMessage = createResult.lastErrorMessage;
        }
    }

    let results = {
        components: newComponents,
        lastErrorMessage,
    };

    return results;
}

/**
 * Materializes a single component: recursively creates its children
 * (and attribute / reference-path sub-components) first, then constructs
 * the component itself, registers it on Core, wires up shadow / adapter
 * relationships, derives child results, initializes state-variable
 * definitions and dependencies, and applies any state-variable updates
 * that were queued for this `componentIdx` while it was missing.
 */
export async function createChildrenThenComponent({
    core,
    serializedComponent,
    componentIdx,
    ancestors,
    componentClass,
    shadow = false,
    componentsReplacementOf,
}: {
    core: Core;
    serializedComponent: any;
    componentIdx: ComponentIdx;
    ancestors: any;
    componentClass: any;
    shadow?: boolean;
    componentsReplacementOf?: any;
}) {
    let lastErrorMessage = "";
    let lastErrorMessageFromAttribute = "";

    if (!(Number.isInteger(componentIdx) && componentIdx >= 0)) {
        throw Error(`Found an invalid componentIdx: ${componentIdx}`);
    }

    if (core._components[componentIdx] !== undefined) {
        // Name the two components rather than logging them: a component
        // prints its class, ancestors, shared parameters and random number
        // generators, which once made two passing tests write about 195,000
        // lines into a CI log (#2475).
        const existing = core._components[componentIdx];
        throw Error(
            `Found a duplicate componentIdx: ${componentIdx}, held by a <${existing?.componentType}> while making a <${serializedComponent.componentType}>`,
        );
    }

    const serializedChildren = serializedComponent.children;
    let definingChildren: any[] = [];
    const childrenToRemainSerialized: any[] = [];

    const ancestorsForChildren = [
        { componentIdx, componentClass },
        ...ancestors,
    ];

    const parentSharedParameters = core.parameterStack.parameters;
    core.parameterStack.push();
    const sharedParameters = core.parameterStack.parameters;

    if (componentClass.descendantCompositesMustHaveAReplacement && !shadow) {
        sharedParameters.compositesMustHaveAReplacement = true;
        sharedParameters.compositesDefaultReplacementType =
            componentClass.descendantCompositesDefaultReplacementType;
    } else if (
        componentClass.descendantCompositesMustHaveAReplacement === false ||
        shadow
    ) {
        sharedParameters.compositesMustHaveAReplacement = false;
    }

    if (serializedChildren !== undefined) {
        if (componentClass.preprocessSerializedChildren) {
            componentClass.preprocessSerializedChildren({
                serializedChildren,
                attributes: serializedComponent.attributes,
                componentIdx,
            });
        }

        if (componentClass.setUpVariant) {
            const descendantVariantComponents = gatherVariantComponents({
                serializedComponents: serializedChildren,
                componentInfoObjects: core.componentInfoObjects,
            });

            componentClass.setUpVariant({
                serializedComponent,
                sharedParameters,
                descendantVariantComponents,
                core,
            });
        }

        if (componentClass.keepChildrenSerialized) {
            const childrenAddressed = new Set<number>([]);

            const keepSerializedInds = componentClass.keepChildrenSerialized({
                serializedComponent,
                componentInfoObjects: core.componentInfoObjects,
            });

            for (const ind of keepSerializedInds) {
                if (childrenAddressed.has(Number(ind))) {
                    throw Error(
                        "Invalid instructions to keep children serialized from " +
                            componentClass.componentType +
                            ": child repeated",
                    );
                }
                childrenAddressed.add(Number(ind));
                childrenToRemainSerialized.push(serializedChildren[ind]);
            }
            // Not made now (a case not shown), but references in them count
            // (`ChildMatcher.ts`, `definedToBeReferenced`)
            noteReferencedWholeWithin(
                childrenToRemainSerialized,
                core.componentsReferencedWhole,
            );

            const childrenToCreate: any[] = [];
            for (const [ind, child] of serializedChildren.entries() as Iterable<
                [number, any]
            >) {
                if (!childrenAddressed.has(ind)) {
                    childrenToCreate.push(child);
                }
            }

            if (childrenToCreate.length > 0) {
                const childrenResult = await createIsolatedComponents({
                    core,
                    serializedComponents: childrenToCreate,
                    ancestors: ancestorsForChildren,
                    shadow,
                    componentsReplacementOf,
                });

                definingChildren = childrenResult.components;
                if (childrenResult.lastErrorMessage) {
                    lastErrorMessage = childrenResult.lastErrorMessage;
                }
            }
        } else {
            const childrenResult = await createIsolatedComponents({
                core,
                serializedComponents: serializedChildren,
                ancestors: ancestorsForChildren,
                shadow,
                componentsReplacementOf,
            });

            definingChildren = childrenResult.components;
            if (childrenResult.lastErrorMessage) {
                lastErrorMessage = childrenResult.lastErrorMessage;
            }
        }
    }

    let attributes: Record<string, any> = {};

    if (serializedComponent.attributes) {
        for (const attrName in serializedComponent.attributes) {
            const attribute = serializedComponent.attributes[attrName];

            if (attribute.component) {
                if (attrName === componentClass.addAttributeToResolver) {
                    addComponentsToResolver({
                        core,
                        components: [attribute.component],
                        parentIdx: serializedComponent.componentIdx,
                    });
                }

                try {
                    const attrResult = await createIsolatedComponents({
                        core,
                        serializedComponents: [attribute.component],
                        ancestors: ancestorsForChildren,
                        shadow,
                        componentsReplacementOf,
                    });

                    if (attrResult.lastErrorMessage) {
                        lastErrorMessage = attrResult.lastErrorMessage;
                        lastErrorMessageFromAttribute =
                            attrResult.lastErrorMessage;
                    }

                    attributes[attrName] = {
                        component: attrResult.components[0],
                    };
                    if (attribute.authoredComponent) {
                        // what was written in place of a value a
                        // `copyWithState` kept (`authoredComponent` in
                        // `Copy.js`), which a `copy` of it is given
                        attributes[attrName].authoredComponent =
                            structuredClone(attribute.authoredComponent);
                    }
                } catch (e: any) {
                    console.error(e);
                    if (e.message.includes("Circular dependency")) {
                        throw new CircularDependencyError(
                            core.dependencies.getCircularDependencyMessage([
                                serializedComponent,
                            ]),
                            [
                                ...(e instanceof CircularDependencyError
                                    ? e.componentIndices
                                    : []),
                                serializedComponent.componentIdx,
                                ...madeIn(ancestors, componentsReplacementOf),
                            ],
                            e instanceof CircularDependencyError
                                ? e.stateVariables
                                : [],
                        );
                    } else {
                        throw e;
                    }
                }
            } else if (attribute.references) {
                const attrResult = await createIsolatedComponents({
                    core,
                    serializedComponents: attribute.references,
                    ancestors: ancestorsForChildren,
                    shadow,
                    componentsReplacementOf,
                });

                if (attrResult.lastErrorMessage) {
                    lastErrorMessage = attrResult.lastErrorMessage;
                    lastErrorMessageFromAttribute = attrResult.lastErrorMessage;
                }

                attributes[attrName] = {
                    references: attrResult.components,
                    stringChildren: attribute.stringChildren,
                };
            } else {
                attributes[attrName] = serializedComponent.attributes[attrName];
            }
        }
    }

    let refResolution: any = null;
    if (serializedComponent.extending) {
        refResolution = unwrapSource(serializedComponent.extending);

        const nodeIdx = refResolution.nodeIdx;

        const originalPath: any[] = [];
        for (const pathPart of refResolution.originalPath) {
            const index: any[] = [];
            for (const indexPiece of pathPart.index) {
                const valueResult = await createIsolatedComponents({
                    core,
                    serializedComponents: indexPiece.value,
                    ancestors: ancestorsForChildren,
                    shadow,
                    componentsReplacementOf,
                });
                if (valueResult.lastErrorMessage) {
                    lastErrorMessage = valueResult.lastErrorMessage;
                }
                const value = valueResult.components;
                index.push({
                    value,
                    position: indexPiece.position,
                    sourceDoc: indexPiece.sourceDoc,
                });
            }
            originalPath.push({
                name: pathPart.name,
                index,
                position: pathPart.position,
                sourceDoc: pathPart.sourceDoc,
            });
        }
        refResolution = {
            nodeIdx,
            unresolvedPath: refResolution.unresolvedPath,
            originalPath,
            nodesInResolvedPath: refResolution.nodesInResolvedPath,
            ...(refResolution.standIn
                ? { standIn: refResolution.standIn }
                : {}),
            ...(refResolution.responseSlot
                ? { responseSlot: refResolution.responseSlot }
                : {}),
        };
    }

    if (serializedComponent.componentType === "_error") {
        lastErrorMessage = serializedComponent.state.message;

        // This is where an `_error` component becomes an error *diagnostic* —
        // the one place the two representations meet. Anything the component
        // isn't carrying is lost to the main thread, which is why the code and
        // its arguments are read back off `state` here: an `_error` built from
        // a coded error (`convertToErrorComponent`) stays coded, and one built
        // from a bare string stays a bare string.
        //
        // A copy of an `_error` that exists already (`$m`, `<math
        // extend="$m"/>` or `copy="$m"` of an `m` in error, or of something
        // holding one) reports nothing: the error was reported once, where
        // the author wrote its cause, and the copy only shows it again
        // (DIAG-4, #2449).
        if (!isCopyOfReportedError(serializedComponent, core)) {
            core.addDiagnostic(errorDiagnosticOf(serializedComponent));
        }
    } else if (
        lastErrorMessageFromAttribute ||
        (lastErrorMessage && !componentClass.canDisplayChildErrors)
    ) {
        // We have to deal with two special cases where errors wouldn't be displayed:
        // 1. there is an error message from an attribute, or
        // 2. this component cannot display errors from children
        // In these cases, we turn this component into an error component
        // to ensure the error message is displayed.

        const convertResult = convertToErrorComponent(
            serializedComponent,
            lastErrorMessageFromAttribute || lastErrorMessage,
        );
        serializedComponent = convertResult.component;

        // What its attributes hold is never expanded, as the component is
        // not made: `$$f($cc.x)` with `$cc.x` in error leaves the `$f` in
        // the `function` attribute a `_copy`. Its error says why, so an
        // attribute holding that is not reported as invalid too, with no
        // position (`doenet-w0106`, `ChildMatcher.ts`; one cause, one
        // diagnostic, DIAG-4).
        for (const attribute of Object.values(attributes)) {
            const attributeIdx = attribute?.component?.componentIdx;
            if (attributeIdx !== undefined) {
                delete core.unmatchedChildren[attributeIdx];
            }
        }
        attributes = {};
        componentClass =
            core.componentInfoObjects.allComponentClasses[
                serializedComponent.componentType
            ];
    }

    const prescribedDependencies: Record<string, any> = {};

    if (serializedComponent.downstreamDependencies) {
        for (const idxStr in serializedComponent.downstreamDependencies) {
            const idx = Number(idxStr);
            if (idx === componentIdx) {
                throw new CircularDependencyError(
                    core.dependencies.getCircularDependencyMessage([
                        serializedComponent,
                    ]),
                    // not made yet: what it is made in stands for it
                    // (`blameLoadCycle`)
                    [
                        serializedComponent.componentIdx,
                        ...madeIn(ancestors, componentsReplacementOf),
                    ],
                );
            }
            if (core._components[idx]) {
                prescribedDependencies[idx] =
                    serializedComponent.downstreamDependencies[idx];
            } else {
                throw new CircularDependencyError(
                    core.dependencies.getCircularDependencyMessage([
                        serializedComponent,
                    ]),
                    // not made yet: what it is made in stands for it
                    // (`blameLoadCycle`)
                    [
                        serializedComponent.componentIdx,
                        ...madeIn(ancestors, componentsReplacementOf),
                    ],
                );
            }
        }
    }

    const stateVariableDefinitions = await createStateVariableDefinitions({
        core,
        componentClass,
        prescribedDependencies,
        componentIdx,
    });

    // In case a component with the same idx was deleted before, clear it
    // from the deleted-tracking maps so the new component isn't shadowed
    // by the prior tombstone.
    delete core.updateInfo.deletedComponents[componentIdx];
    delete core.updateInfo.deletedStateVariables[componentIdx];

    const stateId = serializedComponent.stateId ?? componentIdx.toString();
    core.componentIdxByStateId[stateId] = componentIdx;

    const newComponent = new componentClass({
        componentIdx,
        stateId,
        // A component with no root name is named on events by its
        // `stateId`, which is the same on every load of the document with the
        // same saved state, where its index is not (D30, D65 decision 3; SAVE-5)
        rootName: core.rootNames?.[componentIdx] ?? stateId,
        ancestors,
        definingChildren,
        stateVariableDefinitions,
        serializedChildren:
            childrenToRemainSerialized.length > 0
                ? childrenToRemainSerialized
                : EMPTY_SERIALIZED_CHILDREN,
        serializedComponent,
        attributes,
        componentInfoObjects: core.componentInfoObjects,
        coreFunctions: core.coreFunctions,
        flags: core.flags,
        shadow,
        numerics: core.numerics,
        sharedParameters,
        parentSharedParameters,
        refResolution,
    });

    registerComponent({ core, component: newComponent });

    if (componentsReplacementOf) {
        newComponent.replacementOf = componentsReplacementOf;
        // the component it was copied from (`originalIdx`), such as what is
        // written in a repeat's template, so a cycle through it found at load
        // is blamed where the author wrote it (`blameLoadCycle`)
        newComponent.madeFromIdx = serializedComponent.originalIdx;
    }

    if (serializedComponent.adaptedFrom) {
        // record adapter relationship
        newComponent.adaptedFrom =
            core._components[serializedComponent.adaptedFrom];
        newComponent.adaptedFrom.adapterUsed = newComponent;
    }

    for (const idxStr in prescribedDependencies) {
        const idx = Number(idxStr);
        const depArray = prescribedDependencies[idx];
        for (const dep of depArray) {
            if (dep.dependencyType === "referenceShadow") {
                const shadowInfo: Record<string, any> = {
                    componentIdx: idx,
                };
                Object.assign(shadowInfo, dep);
                delete shadowInfo.dependencyType;
                newComponent.shadows = shadowInfo;

                if (dep.firstLevelReplacement) {
                    newComponent.firstLevelReplacement = true;
                }

                const shadowedComponent = core._components[idx];
                const propertyCanBeNull =
                    typeof shadowInfo.propVariable === "string" &&
                    !shadowedComponent.state.entriesMissing &&
                    nullMeansMissing(
                        shadowedComponent.state[shadowInfo.propVariable],
                    ) &&
                    !shadowedComponent.state[shadowInfo.propVariable].isArray &&
                    !shadowedComponent.state[shadowInfo.propVariable]
                        .isArrayEntry;
                if (
                    shadowInfo.propVariable !== undefined &&
                    (shadowedComponent.canBecomeMissing || propertyCanBeNull) &&
                    !newComponent.isMissing &&
                    !newComponent.doenetAttributes.missingWhileEntryEmpty
                ) {
                    // A property of a component that can be missing for a
                    // while is missing while it is (D37):
                    // `<number extend="$n.value"/>` of
                    // `<number name="n">$l[$i]</number>`. So is one that
                    // holds `null` for no value, while it does, though it had
                    // a value when the tag was made (D40, #2544):
                    // `<math extend="$im.aspectRatio"/>` once the image's
                    // aspect ratio is cleared.
                    newComponent.doenetAttributes.missingWhileSourceMissing = true;
                    newComponent.state.valueMissing =
                        missingWhileSourceMissingDefinition(
                            idx,
                            propertyCanBeNull
                                ? shadowInfo.propVariable
                                : undefined,
                        );
                    if (shadowedComponent.canBecomeMissing) {
                        // It names nothing while its source holds only
                        // missing content, so a shape whose point it is is
                        // missing (`<circle center="$(c.center)"/>` of
                        // `<circle name="c">$nothing</circle>`, #2596),
                        // without reading whether its source is missing,
                        // which for a vector whose `head` is its own
                        // `tail` would read the vector again.
                        newComponent.state.namesNothing =
                            namesNothingWhileSourceDoesDefinition(
                                idx,
                                Boolean(
                                    shadowedComponent.constructor
                                        .missingWhenContentMissing,
                                ),
                            );
                    }
                } else if (
                    shadowInfo.propVariable !== undefined &&
                    shadowedComponent.state.entriesMissing &&
                    !newComponent.isMissing &&
                    !newComponent.doenetAttributes.missingWhileEntryEmpty
                ) {
                    // An entry of a list that is a blank entry is missing
                    // while it is (D40, #2461): `<number extend="$a[1]"/>`
                    // of `<numberList name="a">$l[5] 2</numberList>`.
                    const position = describeReferentVariable(
                        shadowedComponent,
                        shadowInfo.propVariable,
                    )?.listEntryPosition;
                    if (position !== undefined) {
                        newComponent.doenetAttributes.missingWhileListEntryMissing = true;
                        newComponent.state.valueMissing =
                            missingWhileListEntryMissingDefinition(
                                idx,
                                position,
                            );
                        // It names a blank entry, as a reference that names
                        // nothing does (`contentNamesNothing`), so a point
                        // holding it alone is missing (`<point>$pl[2]</point>`,
                        // #2544) without reading through it to its source.
                        newComponent.state.namesNothing =
                            missingWhileListEntryMissingDefinition(
                                idx,
                                position,
                                "namesNothing",
                            );
                    }
                }
                if (
                    typeof shadowInfo.propVariable === "string" &&
                    shadowInfo.propVariable.startsWith(
                        LIST_ENTRY_ARRAY_PREFIX,
                    ) &&
                    shadowedComponent.state.entriesMissing &&
                    newComponent.state.entriesMissing
                ) {
                    // A list of a property of every entry of a list whose
                    // entries can be blank (`$pl.y`) has a blank entry where
                    // that list does (D40, #2525; `entriesMissing` in
                    // `AuthoredValueList`).
                    newComponent.doenetAttributes.entriesMissingFromSource = true;
                }
                if (!shadowedComponent.shadowedBy) {
                    shadowedComponent.shadowedBy = [];
                }
                shadowedComponent.shadowedBy.push(newComponent);

                const mediatingShadowComposite =
                    core._components[shadowInfo.compositeIdx];
                if (!mediatingShadowComposite.mediatesShadows) {
                    mediatingShadowComposite.mediatesShadows = [];
                }
                mediatingShadowComposite.mediatesShadows.push({
                    shadowing: newComponent.componentIdx,
                    shadowed: idx,
                    propVariable: dep.propVariable,
                });

                if (dep.isPrimaryShadow) {
                    shadowedComponent.primaryShadow = newComponent.componentIdx;

                    if (
                        core.dependencies.updateTriggers
                            .primaryShadowDependencies[idx]
                    ) {
                        for (const dep of core.dependencies.updateTriggers
                            .primaryShadowDependencies[idx]) {
                            await dep.recalculateDownstreamComponents();
                        }
                    }
                }

                break;
            }
        }
    }

    if (serializedComponent.unlinkedCopySource) {
        newComponent.unlinkedCopySource =
            serializedComponent.unlinkedCopySource;
        if (serializedComponent.unlinkedCopyWithoutReaderState) {
            newComponent.unlinkedCopyWithoutReaderState = true;
        }
    }

    await deriveChildResultsFromDefiningChildren({
        core,
        parent: newComponent,
        expandComposites: false,
    });

    // the state variables of each attribute held as text and references
    // (`expressionAttribute.js`), which are the component's own
    for (const attribute of Object.values<any>(newComponent.attributes ?? {})) {
        if (attribute?.type === "expression") {
            Object.assign(
                newComponent.state,
                expressionAttributeDefinitions(attribute),
            );
        }
    }

    await initializeComponentStateVariables({ core, component: newComponent });

    // Per-state-variable dependencies are built on demand at first
    // resolution attempt; only the per-component map slots are created here.
    core.dependencies.createComponentDependencySlots(newComponent);

    const variablesChanged =
        await core.dependencies.checkForDependenciesOnNewComponent(
            componentIdx,
        );

    for (const varDescription of variablesChanged) {
        await core.markStateVariableAndUpstreamDependentsStale({
            component: core._components[varDescription.componentIdx],
            varName: varDescription.varName,
        });
    }

    await checkForStateVariablesUpdatesForNewComponent({
        core,
        componentIdx,
    });

    // an edit not entered it was made with, from saved state or carried by a
    // `copyWithState`, is committed once the update is over (D50)
    if (componentClass.holdsUnenteredEdit) {
        core.inputsToCommit.add(componentIdx);
    }

    // Other components' dependencies may be blocked on this component's
    // identity, so that resolution stays eager. The former per-state-variable
    // resolve pass is gone: state variables now resolve on first demand.
    await core.dependencies.resolveIfReady({
        componentIdx,
        type: "componentIdentity",
        expandComposites: false,
    });

    core.recordStateVariablesMustEvaluate(componentIdx);

    await core.checkForActionChaining({ component: newComponent });

    core.parameterStack.pop();

    const results = { newComponent: newComponent, lastErrorMessage };

    return results;
}

/**
 * The mark left on a state variable restored from saved state
 * (`justUpdatedForNewComponent`), which tells its definition whether it was
 * restored as the document loaded (`"atLoad"`) or into a component made
 * later (`"afterLoad"`), such as one in a case shown again or shown for the
 * first time since a reload. A value saved while its component was withheld
 * was not kept up to date with what it is computed from (#2325), so a
 * definition that keeps a restored value instead of recomputing it can keep
 * it only at load.
 */
function restoredFlag(core: Core) {
    return core.initialAddPhase ? "atLoad" : "afterLoad";
}

/**
 * Apply any state-variable updates that were queued against
 * `componentIdx` while it was missing from `core._components` (e.g.
 * persisted state restored before the component was constructed). Marks
 * affected variables for re-evaluation when the component requires
 * special handling on the first post-restoration pass.
 */
export async function checkForStateVariablesUpdatesForNewComponent({
    core,
    componentIdx,
}: {
    core: Core;
    componentIdx: ComponentIdx;
}) {
    let comp = core._components[componentIdx];
    const stateId = comp.stateId;
    const savedType =
        core.cumulativeStateVariableChanges?.__componentTypes?.[stateId];
    if (
        savedType !== undefined &&
        savedType !== comp.componentType &&
        stateId in core.updateInfo.stateVariableUpdatesForMissingComponents
    ) {
        // Saved from a component of another type that had the `stateId`
        // (one a copy of a `<collect>` made before the reader changed what
        // it collects), whose values this one could not take (SAVE-1,
        // DIAG-5): it starts from its own default, and the entry is dropped.
        delete core.updateInfo.stateVariableUpdatesForMissingComponents[
            stateId
        ];
        delete core.cumulativeStateVariableChanges[stateId];
        delete core.cumulativeStateVariableChanges.__componentTypes[stateId];
        core.readerTouchedStateIds.delete(stateId);
    }
    if (stateId in core.updateInfo.stateVariableUpdatesForMissingComponents) {
        // A list component (`ValueListComponent`) saves the values written
        // to its entries in an array sized by its values, so restoring them
        // evaluates the values. A sampler that is told its values were just
        // restored keeps them rather than drawing again, so it is told
        // before they are evaluated.
        if (
            comp.constructor.processWhenJustUpdatedForNewComponent &&
            comp.constructor.listEntryComponentType !== undefined
        ) {
            for (const vName in core.updateInfo
                .stateVariableUpdatesForMissingComponents[stateId]) {
                if (comp.state[vName]) {
                    comp.state[vName].justUpdatedForNewComponent =
                        restoredFlag(core);
                }
            }
        }
        let result = await core.processNewStateVariableValues(
            {
                [componentIdx]:
                    core.updateInfo.stateVariableUpdatesForMissingComponents[
                        stateId
                    ],
            },
            // This `true` indicates we have a new component
            true,
        );

        // In order to make sure that a component takes on the same value
        // that was saved to the database,
        // it may be necessary for a component to treat the value received differently
        // in the first pass of the definition.
        // Hence, we run the definition of all variables with the extra flag
        // justUpdatedForNewComponent = true
        if (
            comp.constructor.processWhenJustUpdatedForNewComponent ||
            result.foundIgnore
        ) {
            for (let vName in core.updateInfo
                .stateVariableUpdatesForMissingComponents[stateId]) {
                if (comp.state[vName]) {
                    core.updateInfo.stateVariablesToEvaluate.push({
                        componentIdx,
                        stateVariable: vName,
                    });
                    comp.state[vName].justUpdatedForNewComponent =
                        restoredFlag(core);
                    if (result.foundIgnore) {
                        // This is a kludge
                        // The only case so far with ignored children is that Math ignores strings
                        // (set in inverse definition of expressionWithCodes).
                        // We need change its value a second time after evaluating
                        // so that the next time the definition of expressionWithCodes is run,
                        // the strings don't show any changes and we'll use the essential value
                        // of expressionWithCodes
                        comp.reprocessAfterEvaluate =
                            core.updateInfo.stateVariableUpdatesForMissingComponents[
                                stateId
                            ];
                    }
                }
            }
        }

        delete core.updateInfo.stateVariableUpdatesForMissingComponents[
            stateId
        ];
    }
}

/**
 * Drain `core.errorComponentsToAdd` (populated when state-variable
 * definitions hit recoverable errors), creating an `_error` child under
 * the nearest ancestor that can display child errors. Inserts the error
 * component immediately after its triggering source within the parent's
 * defining children when both share the same parent, so multiple errors
 * from the same source preserve their relative order.
 */
export async function addQueuedErrorComponentsFromStateVariables({
    core,
}: {
    core: Core;
}) {
    if (!core.errorComponentsToAdd?.length) {
        return;
    }

    const errorComponentsToAdd = core.errorComponentsToAdd;
    core.errorComponentsToAdd = [];

    const numberInsertedAfterSource: Record<string, number> = {};

    for (let errorInfo of errorComponentsToAdd) {
        let sourceComponent = core._components[errorInfo.componentIdx];
        let parent;

        while (sourceComponent?.parentIdx > 0) {
            const candidateParent = core._components[sourceComponent.parentIdx];

            if (!candidateParent) {
                break;
            }

            if (candidateParent.constructor.canDisplayChildErrors) {
                parent = candidateParent;
                break;
            }

            sourceComponent = candidateParent;
        }

        if (!parent) {
            if (core.document?.constructor.canDisplayChildErrors) {
                parent = core.document;
            }
        }

        if (!parent) {
            continue;
        }

        let indexOfDefiningChildren = parent.definingChildren.length;

        if (sourceComponent?.parentIdx === parent.componentIdx) {
            const sourceInd = parent.definingChildren.findIndex(
                (child: any) =>
                    typeof child === "object" &&
                    child.componentIdx === sourceComponent.componentIdx,
            );

            if (sourceInd !== -1) {
                const numberAlreadyInserted =
                    numberInsertedAfterSource[sourceComponent.componentIdx] ??
                    0;
                indexOfDefiningChildren = sourceInd + 1 + numberAlreadyInserted;
                numberInsertedAfterSource[sourceComponent.componentIdx] =
                    numberAlreadyInserted + 1;
            }
        }

        let serializedErrorComponents = [
            {
                type: "serialized",
                componentType: "_error",
                componentIdx: core._components.length,
                // `errorInfo` is the diagnostic record itself, spread by
                // `StateVariableEvaluator`, so a coded one arrives here with
                // its code. This record has already reached `addDiagnostic`,
                // so nothing downstream depends on the copy — it is kept so
                // that an `_error` built here holds the same thing one built
                // by `convertToErrorComponent` does, and so that making these
                // keys `forRenderer` later needs no second pass.
                state: errorComponentState(errorInfo.message, errorInfo),
                position: errorInfo.position,
                sourceDoc: errorInfo.sourceDoc,
                children: [],
                attributes: {},
                doenetAttributes: {},
            },
        ];

        core._components[core._components.length] = undefined;

        let ancestors = ancestorsForChild(parent);

        core.parameterStack.push(parent.sharedParameters, false);
        let createResult;
        try {
            createResult = await createIsolatedComponents({
                core,
                serializedComponents: serializedErrorComponents,
                ancestors,
            });
        } finally {
            core.parameterStack.pop();
        }

        let addResults = await addChildrenAndRecurseToShadows({
            core,
            parent,
            indexOfDefiningChildren,
            newChildren: createResult.components,
        });

        if (!addResults.success) {
            throw Error(
                "Couldn't add error component from state variable evaluation.",
            );
        }
    }
}

/**
 * Two-pass `expandAllComposites` against the document: first the
 * non-forced pass, then a forced pass to flush anything that was still
 * pending. Both branches of `addComponents` need this sequence after
 * mutating the tree.
 */
async function _expandAllCompositesBothPasses(
    core: Core,
    phaseTimings?: Record<string, number>,
) {
    const t0 = phaseTimings ? performance.now() : 0;
    await expandAllComposites({ core, component: core.document });
    const t1 = phaseTimings ? performance.now() : 0;
    await expandAllComposites({ core, component: core.document, force: true });
    if (phaseTimings) {
        phaseTimings["expandAllComposites.pass1"] =
            (phaseTimings["expandAllComposites.pass1"] ?? 0) + t1 - t0;
        phaseTimings["expandAllComposites.pass2"] =
            (phaseTimings["expandAllComposites.pass2"] ?? 0) +
            performance.now() -
            t1;
    }
}

/**
 * Drain `updateInfo.stateVariablesToEvaluate`, evaluating each queued
 * `(componentIdx, stateVariable)` pair via `getStateVariableValue`. The
 * queue is reset before evaluation so re-entrant pushes accumulate for
 * the next drain.
 */
async function _drainStateVariablesToEvaluate(core: Core) {
    if (!core.updateInfo.stateVariablesToEvaluate) {
        return;
    }
    const stateVariablesToEvaluate = core.updateInfo.stateVariablesToEvaluate;
    core.updateInfo.stateVariablesToEvaluate = [];
    for (const { componentIdx, stateVariable } of stateVariablesToEvaluate) {
        const comp = core._components[componentIdx];
        if (comp && comp.state[stateVariable]) {
            await core.getStateVariableValue({
                component: comp,
                stateVariable,
            });
        }
    }
}

/**
 * If composites have queued replacement updates, flush them and
 * forward the resulting `componentsToUpdateRenderers` to the renderer.
 * No-op when the queue is empty.
 */
async function _drainCompositesToUpdateReplacements(core: Core) {
    if (core.updateInfo.compositesToUpdateReplacements.size === 0) {
        return;
    }
    await core.replacementChangesFromCompositesToUpdate();

    const componentNamesToUpdate = [
        ...core.updateInfo.componentsToUpdateRenderers,
    ];
    core.updateInfo.componentsToUpdateRenderers.clear();

    await core.updateRendererInstructions({
        componentNamesToUpdate,
    });
}
