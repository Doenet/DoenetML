import type { ComponentIdx } from "@doenet/utils";
import { codedDiagnostic } from "../utils/diagnostics";
import { levelFromSource } from "../utils/decidedByDoenetML";
import type Core from "../Core";
import {
    preprocessAttributesObject,
    validateListItemsAgainstValidValues,
} from "../utils/attributes";
import type { AttributeDefinition } from "../utils/dast/types";
import { normalizeArrayStateVariableDefaults } from "./StateVariableInitializer";
import { attributesAsProperties } from "../utils/numItems";

/**
 * Map from `attributeSpecification.createPrimitiveOfType` codes to the
 * component type used to shadow them. Codes that aren't listed (e.g.
 * `boolean`, `number`) shadow as themselves.
 */
const PRIMITIVE_TO_COMPONENT_TYPE: Record<string, string> = {
    string: "text",
    stringArray: "textList",
    numberArray: "numberList",
};

/**
 * Marks a state-variable-definitions map whose values are class-shared
 * definition objects (the cached non-shadow case). `BaseComponent` builds
 * prototype-based per-instance wrappers over marked definitions; unmarked
 * maps (adapter / reference-shadow) hold per-instance clones that the
 * component may use directly. A symbol key so `for..in` over the map skips it.
 */
export const SHARED_STATE_VARIABLE_DEFINITIONS = Symbol(
    "sharedStateVariableDefinitions",
);

/**
 * Per-core cache of class-level state-variable definitions, so the
 * definition objects (and, more importantly, the closures they hold:
 * `definition`, `returnDependencies`, `inverseDefinition`, `markStale`, ...)
 * are created once per component class rather than once per component
 * instance. For a moderately sized document this is tens of MB of heap.
 *
 * The cache is keyed per core because attribute-derived definitions close
 * over `core`, and class definitions close over `core.numerics`.
 *
 * Sharing contract: consumers must not mutate the cached definition objects
 * or anything nested inside them.
 *   - `BaseComponent`'s constructor shallow-copies each definition into
 *     `component.state` and additionally clones the nested fields that are
 *     mutated at runtime (`shadowingInstructions`,
 *     `additionalStateVariablesDefined`, `stateVariablesDeterminingDependencies`)
 *     and re-materializes definition `workspace`s per instance.
 *   - The adapter / reference-shadow paths below mutate definitions while
 *     building a component, so they operate on per-instance clones made by
 *     `cloneStateVariableDefinition`.
 */
const classStateVariableDefinitionsCache: WeakMap<
    Core,
    Map<
        any,
        {
            /** attribute-derived + class definitions (non-shadow path) */
            combined: Record<string, any>;
            /** class definitions only (adapter / reference-shadow path) */
            normalized: Record<string, any>;
        }
    >
> = new WeakMap();

/**
 * The state-variable definitions of `componentClass`, attribute-derived and
 * class-declared, built once per core and shared by every instance. A value
 * reference (`_ref`) borrows from here the definitions of the type it stands
 * in for (`createOnDemandStateVariableDefinitions`).
 */
export function getClassStateVariableDefinitions(
    core: Core,
    componentClass: any,
) {
    let perCore = classStateVariableDefinitionsCache.get(core);
    if (!perCore) {
        perCore = new Map();
        classStateVariableDefinitionsCache.set(core, perCore);
    }
    let entry = perCore.get(componentClass);
    if (!entry) {
        const combined: Record<string, any> = {};
        createAttributeStateVariableDefinitions({
            core,
            stateVariableDefinitions: combined,
            componentClass,
        });
        const normalized =
            componentClass.returnNormalizedStateVariableDefinitions(
                core.numerics,
            );
        // class definitions win on a name collision, as before
        Object.assign(combined, normalized);
        // Install the class-invariant array defaults (keyToIndex,
        // getAllArrayKeys, entryPrefixes fallback, ...) once per class, so
        // instances don't re-assign them as own properties. Covers the
        // `normalized` map too: its values are the same objects.
        for (const varName in combined) {
            normalizeArrayStateVariableDefaults(combined[varName], varName);
        }
        (combined as any)[SHARED_STATE_VARIABLE_DEFINITIONS] = true;
        entry = { combined, normalized };
        perCore.set(componentClass, entry);
    }
    return entry;
}

/**
 * Wrap a cached state-variable definition in a per-instance prototype
 * wrapper so the adapter / reference-shadow code can freely override
 * fields on it: writes create own properties that shadow the shared
 * definition, exactly like the wrappers `BaseComponent`'s constructor
 * makes over class-shared definitions. (Removals must be written as
 * `field = undefined` rather than `delete` — a delete of an inherited
 * field is a no-op.)
 *
 * Per-instance copies of the nested fields that get mutated in place are
 * made at materialization time (`materializeNestedDefinitionFields` in
 * `StateVariableInitializer`), not here.
 */
function wrapStateVariableDefinition(def: Record<string, any>) {
    return Object.create(def);
}

/**
 * Builds the synchronous state-variable *shape* (the schema-like definition
 * objects that say what each state variable depends on, how to compute it,
 * how to invert it, etc.) for a component class.
 *
 * Three sources of definitions are merged into one map:
 *   1. Attribute-derived state variables (one per `createStateVariable` attribute)
 *   2. The component class's own `returnNormalizedStateVariableDefinitions`
 *   3. Adapter or reference-shadow overrides, when a component is created as
 *      an adapter for another component or as a shadow of one
 *
 * The runtime side — wiring `getStateVariableValue` getters, resolving
 * dependencies, materializing array entries — is in `StateVariableInitializer`.
 *
 * Stateless — each function takes a back-reference to Core to read
 * `_components`, `componentInfoObjects`, and `numerics`, and to invoke
 * `checkIfArrayEntry` and `createFromArrayEntry`.
 * (`arrayVarNameFromArrayKey` is invoked on the per-variable `stateDef`,
 * not on Core.)
 */
export async function createStateVariableDefinitions({
    core,
    componentClass,
    prescribedDependencies,
    componentIdx,
}: {
    core: Core;
    componentClass: any;
    prescribedDependencies: Record<string, any[]> | undefined;
    componentIdx: ComponentIdx;
}): Promise<Record<string, any>> {
    let redefineDependencies;

    if (prescribedDependencies) {
        for (const idxStr in prescribedDependencies) {
            const idx = Number(idxStr);
            let depArray = prescribedDependencies[idx];
            for (let dep of depArray) {
                if (dep.dependencyType === "referenceShadow") {
                    if (idx === componentIdx) {
                        throw Error(
                            `Circular dependency involving ${componentIdx}.`,
                        );
                    }
                    redefineDependencies = {
                        linkSource: "referenceShadow",
                        targetIdx: idx,
                        compositeIdx: dep.compositeIdx,
                        propVariable: dep.propVariable,
                        fromImplicitProp: dep.fromImplicitProp,
                        arrayStateVariable: dep.arrayStateVariable,
                        arrayKey: dep.arrayKey,
                        ignorePrimaryStateVariable:
                            dep.ignorePrimaryStateVariable,
                        substituteForPrimaryStateVariable:
                            dep.substituteForPrimaryStateVariable,
                        firstLevelReplacement: dep.firstLevelReplacement,
                        additionalStateVariableShadowing:
                            dep.additionalStateVariableShadowing,
                    };
                } else if (dep.dependencyType === "adapter") {
                    redefineDependencies = {
                        linkSource: "adapter",
                        adapterTargetIdentity: dep.adapterTargetIdentity,
                        adapterVariable: dep.adapterVariable,
                        substituteForPrimaryStateVariable:
                            dep.substituteForPrimaryStateVariable,
                        stateVariablesToShadow: dep.stateVariablesToShadow,
                    };
                }
            }
        }
    }

    const classDefinitions = getClassStateVariableDefinitions(
        core,
        componentClass,
    );

    if (!redefineDependencies) {
        // Shared class-level definitions. `BaseComponent`'s constructor
        // makes the per-instance copies (see cache comment above).
        return classDefinitions.combined;
    }

    // The adapter / reference-shadow paths mutate the definition objects,
    // so give them per-instance prototype wrappers over the class
    // definitions (own-property writes shadow the shared definition).
    let stateVariableDefinitions: Record<string, any> = {};
    for (const varName in classDefinitions.normalized) {
        stateVariableDefinitions[varName] = wrapStateVariableDefinition(
            classDefinitions.normalized[varName],
        );
    }

    if (redefineDependencies.linkSource === "adapter") {
        createAdapterStateVariableDefinitions({
            core,
            redefineDependencies,
            stateVariableDefinitions,
            componentClass,
        });
    } else {
        await createReferenceShadowStateVariableDefinitions({
            core,
            redefineDependencies,
            stateVariableDefinitions,
            componentClass,
        });
    }

    return stateVariableDefinitions;
}

/**
 * Build a state-variable definition for each attribute on `componentClass`
 * that has `createStateVariable` set. Used when the component is created
 * directly (i.e. not as an adapter or reference shadow); the resulting
 * variables read their value from the attribute component / primitive /
 * ref-resolutions, with optional fall-backs to a parent or
 * source-composite state variable.
 */
function createAttributeStateVariableDefinitions({
    core,
    componentClass,
    stateVariableDefinitions,
}: {
    core: Core;
    componentClass: any;
    stateVariableDefinitions: Record<string, any>;
}) {
    let attributes = preprocessAttributesObject(
        attributesAsProperties(
            componentClass,
            componentClass.createAttributesObject(),
        ),
    );

    for (let attrName in attributes) {
        let attributeSpecification = attributes[attrName];
        if (!attributeSpecification.createStateVariable) {
            continue;
        }

        let varName = attributeSpecification.createStateVariable;

        let stateVarDef = (stateVariableDefinitions[varName] = {
            isAttribute: true,
            hasEssential: true,
            provideEssentialValuesInDefinition: true,
        });

        // An attribute that decides something made once, such as how many
        // a select chooses, keeps the value it had then (`immutable`)
        if (attributeSpecification.immutable) {
            (stateVarDef as Record<string, unknown>).immutable = true;
        }

        if (attributeSpecification.public) {
            _setShadowingInstructionsFromAttribute(
                stateVarDef,
                attributeSpecification,
            );
        }

        let stateVariableForAttributeValue = _resolveAttributeValueVariable(
            core,
            attributeSpecification,
            attrName,
            componentClass,
        );

        stateVarDef.returnDependencies = function () {
            return {
                ..._buildAttributeFallbackDependencies(attributeSpecification),
                ..._buildAttributeValueDependency(
                    attributeSpecification,
                    attrName,
                    stateVariableForAttributeValue,
                ),
            };
        };

        const { definition, inverseDefinition } =
            _buildAttributeDerivedDefinitions({
                varName,
                stateVariableForAttributeValue,
                attributeSpecification,
                attrName,
            });
        stateVarDef.definition = definition;
        if (!attributeSpecification.noInverse) {
            stateVarDef.inverseDefinition = inverseDefinition;
        }

        _copyPassthroughAttributes(stateVarDef, attributeSpecification, {
            includeTriggerActionOnChange: true,
        });
    }
}

/**
 * Override `stateVariableDefinitions` for a component being created as an
 * adapter for another component. Attribute-derived variables shadow the
 * adapter target's matching state variable (if it exists), and the
 * primary state variable is rewired to read from
 * `redefineDependencies.adapterVariable`. Variables in
 * `stateVariablesToShadow` are subsequently rewritten via
 * `modifyStateDefsToBeShadows`.
 */
function createAdapterStateVariableDefinitions({
    core,
    redefineDependencies,
    stateVariableDefinitions,
    componentClass,
}: {
    core: Core;
    redefineDependencies: any;
    stateVariableDefinitions: Record<string, any>;
    componentClass: any;
}) {
    // attributes depend on adapterTarget (if attribute exists in adapterTarget)
    let adapterTargetComponent =
        core._components[
            redefineDependencies.adapterTargetIdentity.componentIdx
        ];

    let attributes = preprocessAttributesObject(
        attributesAsProperties(
            componentClass,
            componentClass.createAttributesObject(),
        ),
    );

    for (let attrName in attributes) {
        let attributeSpecification = attributes[attrName];
        if (!attributeSpecification.createStateVariable) {
            continue;
        }

        let varName = attributeSpecification.createStateVariable;

        let stateVarDef = (stateVariableDefinitions[varName] = {
            isAttribute: true,
            hasEssential: true,
        });

        if (attributeSpecification.public) {
            _setShadowingInstructionsFromAttribute(
                stateVarDef,
                attributeSpecification,
            );
        }

        // An object drawn as text outside a graph (a point's coordinates in a
        // `<p>`) is drawn as the component that stands for it there, this
        // adapter, which is in the style of its container, not the object's
        // own (`styleNumberWhereDrawn`, INHERITANCE-1.5; the object makes it
        // when this dependency asks for it). An adapter that is itself drawn
        // in a style's colors (a vector's point, in a list of points in a
        // graph) keeps the object's style.
        const readsStyleNumberWhereDrawn =
            varName === "styleNumber" &&
            adapterTargetComponent.constructor.drawnAsTextOutsideGraph &&
            !componentClass.drawsInStyleColors;
        const adapterTargetVariableName = readsStyleNumberWhereDrawn
            ? "styleNumberWhereDrawn"
            : varName;

        if (
            readsStyleNumberWhereDrawn ||
            adapterTargetVariableName in adapterTargetComponent.state
        ) {
            stateVarDef.returnDependencies = () => ({
                adapterTargetVariable: {
                    dependencyType: "stateVariable",
                    componentIdx:
                        redefineDependencies.adapterTargetIdentity.componentIdx,
                    variableName: adapterTargetVariableName,
                },
            });
        } else {
            stateVarDef.returnDependencies = () => ({});
        }

        stateVarDef.definition = function ({ dependencyValues, usedDefault }) {
            if (
                dependencyValues.adapterTargetVariable === undefined ||
                usedDefault.adapterTargetVariable
            ) {
                return {
                    useEssentialOrDefaultValue: {
                        [varName]: true,
                    },
                    checkForActualChange: { [varName]: true },
                };
            } else {
                return {
                    setValue: {
                        [varName]: dependencyValues.adapterTargetVariable,
                    },
                    checkForActualChange: { [varName]: true },
                };
            }
        };

        if (
            !attributeSpecification.noInverse &&
            adapterTargetVariableName === varName
        ) {
            stateVarDef.inverseDefinition = async function ({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.adapterTargetVariable === undefined) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setEssentialValue: varName,
                                value: desiredStateVariableValues[varName],
                            },
                        ],
                    };
                } else {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "adapterTargetVariable",
                                desiredValue:
                                    desiredStateVariableValues[varName],
                            },
                        ],
                    };
                }
            };
        }

        _copyPassthroughAttributes(stateVarDef, attributeSpecification);
    }

    const { name: primaryStateVariableForDefinition, stateDef } =
        _resolvePrimaryStateVariableForDefinition({
            redefineDependencies,
            componentClass,
            stateVariableDefinitions,
            throwIfMissing: false,
        });
    stateDef.isShadow = true;
    stateDef.returnDependencies = () => ({
        adapterTargetVariable: {
            dependencyType: "stateVariable",
            componentIdx:
                redefineDependencies.adapterTargetIdentity.componentIdx,
            variableName: redefineDependencies.adapterVariable,
        },
    });
    if (stateDef.set) {
        stateDef.definition = function ({ dependencyValues }) {
            return {
                setValue: {
                    [primaryStateVariableForDefinition]: stateDef.set(
                        dependencyValues.adapterTargetVariable,
                    ),
                },
            };
        };
    } else {
        stateDef.definition = function ({ dependencyValues }) {
            return {
                setValue: {
                    [primaryStateVariableForDefinition]:
                        dependencyValues.adapterTargetVariable,
                },
            };
        };
    }
    stateDef.inverseDefinition = function ({ desiredStateVariableValues }) {
        return {
            success: true,
            instructions: [
                {
                    setDependency: "adapterTargetVariable",
                    desiredValue:
                        desiredStateVariableValues[
                            primaryStateVariableForDefinition
                        ],
                },
            ],
        };
    };

    if (redefineDependencies.stateVariablesToShadow) {
        modifyStateDefsToBeShadows({
            stateVariablesToShadow: redefineDependencies.stateVariablesToShadow,
            stateVariableDefinitions,
            targetComponent: adapterTargetComponent,
        });
    }
}

/**
 * Override `stateVariableDefinitions` for a component being created as a
 * reference shadow of another component (via `<copy>` / prop reference /
 * implicit prop / etc.).
 *
 * Two sub-flows:
 *   - `propVariable` is set: the shadow points at a single prop on the
 *     target. The primary state variable becomes a thin shadow of that
 *     prop (unless `ignorePrimaryStateVariable`), other variables are
 *     left alone, and only `shadowVariable`/`isShadow` flagged variables
 *     and any explicit `additionalStateVariableShadowing` are made into
 *     shadows.
 *   - no `propVariable`: the shadow points at the whole target component.
 *     `readyToExpandWhenResolved` is augmented to also wait on the
 *     target's, and every `shadowVariable`/`isShadow` flagged variable
 *     in the target is shadowed.
 *
 * May be `await`ed because it can call into `core.createFromArrayEntry`
 * to materialize an array-entry prop on the target before shadowing it.
 */
async function createReferenceShadowStateVariableDefinitions({
    core,
    redefineDependencies,
    stateVariableDefinitions,
    componentClass,
}: {
    core: Core;
    redefineDependencies: any;
    stateVariableDefinitions: Record<string, any>;
    componentClass: any;
}) {
    let targetComponent = core._components[redefineDependencies.targetIdx];

    if (redefineDependencies.propVariable) {
        // if we have an array entry state variable that hasn't been created yet
        // create it now
        if (
            !targetComponent.state[redefineDependencies.propVariable] &&
            core.checkIfArrayEntry({
                stateVariable: redefineDependencies.propVariable,
                component: targetComponent,
            }).isArrayEntry
        ) {
            await core.createFromArrayEntry({
                stateVariable: redefineDependencies.propVariable,
                component: targetComponent,
            });
        }
    }

    // attributes depend
    // - first on attributes from component attribute components, if they exist
    // - then on targetComponent (if not copying a prop and attribute exists in targetComponent)

    let attributes = preprocessAttributesObject(
        attributesAsProperties(
            componentClass,
            componentClass.createAttributesObject(),
        ),
    );

    for (let attrName in attributes) {
        let attributeSpecification = attributes[attrName];
        let varName = attributeSpecification.createStateVariable;
        if (!varName) {
            continue;
        }

        let stateVarDef = (stateVariableDefinitions[varName] = {
            isAttribute: true,
            hasEssential: true,
            provideEssentialValuesInDefinition: true,
        });

        let attributeFromPrimitive =
            !attributeSpecification.createComponentOfType;

        if (attributeSpecification.public) {
            _setShadowingInstructionsFromAttribute(
                stateVarDef,
                attributeSpecification,
            );
        }

        let stateVariableForAttributeValue = _resolveAttributeValueVariable(
            core,
            attributeSpecification,
            attrName,
            componentClass,
        );

        const thisDependencies = {
            ..._buildAttributeValueDependency(
                attributeSpecification,
                attrName,
                stateVariableForAttributeValue,
            ),
            ..._buildAttributeFallbackDependencies(attributeSpecification),
        };

        stateVarDef.returnDependencies = () => thisDependencies;

        const { definition, inverseDefinition } =
            _buildAttributeDerivedDefinitions({
                varName,
                stateVariableForAttributeValue,
                attributeSpecification,
                attrName,
            });
        stateVarDef.definition = definition;
        if (!attributeSpecification.noInverse) {
            stateVarDef.inverseDefinition = inverseDefinition;
        }

        _copyPassthroughAttributes(stateVarDef, attributeSpecification);
    }

    if (redefineDependencies.propVariable) {
        if (!redefineDependencies.ignorePrimaryStateVariable) {
            const { name: primaryStateVariableForDefinition, stateDef } =
                _resolvePrimaryStateVariableForDefinition({
                    redefineDependencies,
                    componentClass,
                    stateVariableDefinitions,
                    throwIfMissing: true,
                });
            stateDef.isShadow = true;
            stateDef.returnDependencies = () => ({
                targetVariable: {
                    dependencyType: "stateVariable",
                    componentIdx: targetComponent.componentIdx,
                    variableName: redefineDependencies.propVariable,
                },
            });

            let setDefault = false;
            if (
                targetComponent.state[redefineDependencies.propVariable]
                    .defaultValue !== undefined
            ) {
                stateDef.defaultValue =
                    targetComponent.state[
                        redefineDependencies.propVariable
                    ].defaultValue;
                if (stateDef.set) {
                    stateDef.defaultValue = stateDef.set(stateDef.defaultValue);
                }
                stateDef.hasEssential = true;
                setDefault = true;
            }

            let targetVariableIsArray =
                targetComponent.state[redefineDependencies.propVariable]
                    .isArray;

            if (stateDef.set) {
                stateDef.definition = function ({
                    dependencyValues,
                    usedDefault,
                }) {
                    let targetVariable = dependencyValues.targetVariable;
                    if (
                        targetVariable === undefined ||
                        (targetVariableIsArray && targetVariable.length === 0)
                    ) {
                        // allow for case where we depend on array entry that does not yet exist
                        return missingTargetResult({
                            core,
                            stateDef,
                            primaryStateVariableForDefinition,
                        });
                    }
                    let valueFromTarget = stateDef.set(targetVariable);
                    if (setDefault && usedDefault.targetVariable) {
                        return {
                            useEssentialOrDefaultValue: {
                                [primaryStateVariableForDefinition]: {
                                    defaultValue: valueFromTarget,
                                },
                            },
                        };
                    }
                    return {
                        setValue: {
                            [primaryStateVariableForDefinition]:
                                valueFromTarget,
                        },
                    };
                };
            } else {
                stateDef.definition = function ({
                    dependencyValues,
                    usedDefault,
                }) {
                    let targetVariable = dependencyValues.targetVariable;
                    if (
                        targetVariable === undefined ||
                        (targetVariableIsArray && targetVariable.length === 0)
                    ) {
                        // allow for case where we depend on array entry that does not yet exist
                        return missingTargetResult({
                            core,
                            stateDef,
                            primaryStateVariableForDefinition,
                        });
                    }
                    if (setDefault && usedDefault.targetVariable) {
                        return {
                            useEssentialOrDefaultValue: {
                                [primaryStateVariableForDefinition]: {
                                    defaultValue: targetVariable,
                                },
                            },
                        };
                    }
                    return {
                        setValue: {
                            [primaryStateVariableForDefinition]: targetVariable,
                        },
                    };
                };
            }
            stateDef.inverseDefinition = function ({
                desiredStateVariableValues,
            }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "targetVariable",
                            desiredValue:
                                desiredStateVariableValues[
                                    primaryStateVariableForDefinition
                                ],
                        },
                    ],
                };
            };
        }

        let shadowStandardVariables = false;
        let stateVariablesToShadow = [];
        if (targetComponent.constructor.implicitPropReturnsSameType) {
            if (redefineDependencies.fromImplicitProp) {
                shadowStandardVariables = true;
            }

            // shadow any variables marked as shadowVariable
            for (let varName in targetComponent.state) {
                let stateObj = targetComponent.state[varName];
                if (stateObj.shadowVariable || stateObj.isShadow) {
                    stateVariablesToShadow.push(varName);
                }
            }
        }

        if (redefineDependencies.additionalStateVariableShadowing) {
            // since using parallel arrays, start with empty array to match next indices
            let differentStateVariablesInTarget = Array(
                stateVariablesToShadow.length,
            );
            for (let varName in redefineDependencies.additionalStateVariableShadowing) {
                if (!stateVariablesToShadow.includes(varName)) {
                    stateVariablesToShadow.push(varName);
                    differentStateVariablesInTarget.push(
                        redefineDependencies.additionalStateVariableShadowing[
                            varName
                        ].stateVariableToShadow,
                    );
                }
            }

            modifyStateDefsToBeShadows({
                stateVariablesToShadow,
                stateVariableDefinitions,
                targetComponent,
                differentStateVariablesInTarget,
            });
        } else if (shadowStandardVariables) {
            modifyStateDefsToBeShadows({
                stateVariablesToShadow,
                stateVariableDefinitions,
                targetComponent,
            });
        }

        // for referencing a prop variable, don't shadow standard state variables
        // (unless except for above cases)
        // so just return now
        return;
    }

    let foundReadyToExpandWhenResolved = false;
    if ("readyToExpandWhenResolved" in stateVariableDefinitions) {
        // if shadowing a composite
        // make readyToExpandWhenResolved depend on the same variable
        // of the targetComponent also being resolved

        foundReadyToExpandWhenResolved = true;

        let stateDef = stateVariableDefinitions.readyToExpandWhenResolved;
        let originalReturnDependencies =
            stateDef.returnDependencies.bind(stateDef);
        let originalDefinition = stateDef.definition;

        stateDef.returnDependencies = function (args) {
            let dependencies = originalReturnDependencies(args);
            dependencies.targetReadyToExpandWhenResolved = {
                dependencyType: "stateVariable",
                componentIdx: targetComponent.componentIdx,
                variableName: "readyToExpandWhenResolved",
            };
            return dependencies;
        };

        // change definition so that it is false if targetComponent isn't ready to expand
        stateDef.definition = function (args) {
            let result = originalDefinition(args);

            if (result.setValue && result.setValue.readyToExpandWhenResolved) {
                if (!args.dependencyValues.targetReadyToExpandWhenResolved) {
                    result.setValue.readyToExpandWhenResolved = false;
                }
            }
            return result;
        };
    }

    let stateVariablesToShadow = [];

    // shadow any variables marked as shadowVariable
    for (let varName in targetComponent.state) {
        let stateObj = targetComponent.state[varName];
        if (stateObj.shadowVariable || stateObj.isShadow) {
            stateVariablesToShadow.push(varName);
        }
    }

    modifyStateDefsToBeShadows({
        stateVariablesToShadow,
        stateVariableDefinitions,
        foundReadyToExpandWhenResolved,
        targetComponent,
    });
}

/*
 * Shared shadow definition functions.
 *
 * `modifyStateDefsToBeShadows` used to create 3 fresh closures (plus their
 * shared context) per shadowed state variable per component instance — for
 * copy/repeat-heavy documents this was the dominant remaining per-instance
 * definition cost after the per-class definition cache (see
 * https://github.com/Doenet/DoenetML/issues/1428). These module-level
 * functions replace those closures; the per-variable parameters they need
 * are stored as `shadow*` fields on the (per-instance) definition object.
 *
 * They read the parameters via `this`, which is safe because:
 *  - shadow-path definitions ARE the state-variable objects (BaseComponent
 *    uses the factory's per-instance clones directly), and
 *  - every core call site invokes these as methods of the state-variable
 *    object (`stateVarObj.definition(args)`, `stateVarObj.returnDependencies(...)`,
 *    `stateVarObj.arrayDefinitionByKey(args)`, ...) or binds first
 *    (`arrayStateVarObj.returnDependencies.bind(arrayStateVarObj)` in
 *    `StateVariableInitializer`).
 */
function shadowReturnDependencies(this: any, args: any) {
    // start from the original dependencies when they were kept for
    // readyToExpandWhenResolved (see shadowOriginalReturnDependencies)
    let dependencies: Record<string, any> = Object.assign(
        {},
        this.shadowOriginalReturnDependencies?.(args),
    );

    dependencies.targetVariable = {
        dependencyType: "stateVariable",
        componentIdx: this.shadowOfComponentIdx,
        variableName: this.shadowVarNameInTarget,
    };
    return dependencies;
}

function shadowDefinition(
    this: any,
    { dependencyValues, usedDefault }: any,
): Record<string, any> {
    const varName = this.shadowVarName;
    let result: Record<string, any> = {};

    if (
        usedDefault.targetVariable &&
        "defaultValue" in this &&
        this.hasEssential
    ) {
        result.useEssentialOrDefaultValue = {
            [varName]: {
                defaultValue: dependencyValues.targetVariable,
            },
        };
    } else {
        result.setValue = {
            [varName]: dependencyValues.targetVariable,
        };
    }

    return result;
}

function shadowInverseDefinition(
    this: any,
    { desiredStateVariableValues }: any,
) {
    return {
        success: true,
        instructions: [
            {
                setDependency: "targetVariable",
                desiredValue: desiredStateVariableValues[this.shadowVarName],
                shadowedVariable: true,
            },
        ],
    };
}

function shadowReturnArrayDependenciesByKey(this: any, { arrayKeys }: any) {
    // An array marked `shadowReadsWholeArray` is read whole from the target,
    // in one dependency, rather than entry by entry: a list's per-entry
    // settings (`entryDisplaySettings`), which a shadow of the list reads
    // whole, would otherwise make an entry of the target for each of its
    // entries.
    if (this.shadowReadsWholeArray && !this.shadowOverrideVarName) {
        return {
            globalDependencies: {
                targetArray: {
                    dependencyType: "stateVariable",
                    componentIdx: this.shadowOfComponentIdx,
                    variableName: this.shadowVarName,
                },
            },
            dependenciesByKey: {},
        };
    }

    let dependenciesByKey: Record<string, any> = {};

    for (let key of arrayKeys) {
        dependenciesByKey[key] = {
            targetVariable: {
                dependencyType: "stateVariable",
                componentIdx: this.shadowOfComponentIdx,
                variableName:
                    this.shadowOverrideVarName ||
                    this.arrayVarNameFromArrayKey(key),
            },
        };
    }

    let globalDependencies: Record<string, any> = {};

    if (this.inverseShadowToSetEntireArray) {
        globalDependencies.targetArray = {
            dependencyType: "stateVariable",
            componentIdx: this.shadowOfComponentIdx,
            variableName: this.shadowVarName,
        };
    }

    return { globalDependencies, dependenciesByKey };
}

function shadowArrayDefinitionByKey(
    this: any,
    { globalDependencyValues, dependencyValuesByKey, arrayKeys }: any,
) {
    const varName = this.shadowVarName;
    let newEntries: Record<string, any> = {};

    if (this.shadowReadsWholeArray && !this.shadowOverrideVarName) {
        const targetArray = globalDependencyValues.targetArray;
        for (let arrayKey of arrayKeys) {
            newEntries[arrayKey] = Array.isArray(targetArray)
                ? targetArray[Number(arrayKey)]
                : this.defaultValueByArrayKey?.(arrayKey);
        }
        return { setValue: { [varName]: newEntries } };
    }

    for (let arrayKey of arrayKeys) {
        if ("targetVariable" in dependencyValuesByKey[arrayKey]) {
            newEntries[arrayKey] =
                dependencyValuesByKey[arrayKey].targetVariable;
        } else {
            // put in a placeholder value until this can be rerun
            // with the updated dependencies
            newEntries[arrayKey] = this.defaultValueByArrayKey?.(arrayKey);
        }
    }

    let result: Record<string, any> = {
        setValue: { [varName]: newEntries },
    };

    return result;
}

function shadowInverseArrayDefinitionByKey(
    this: any,
    {
        desiredStateVariableValues,
        dependencyValuesByKey,
        dependencyNamesByKey,
        arraySize,
        initialChange,
    }: any,
) {
    const varName = this.shadowVarName;
    if (this.inverseShadowToSetEntireArray) {
        return {
            success: true,
            instructions: [
                {
                    setDependency: "targetArray",
                    desiredValue: desiredStateVariableValues[varName],
                    treatAsInitialChange: initialChange,
                },
            ],
        };
    }

    let instructions = [];
    for (let key in desiredStateVariableValues[varName]) {
        if (!dependencyValuesByKey[key]) {
            continue;
        }

        instructions.push({
            setDependency: dependencyNamesByKey[key].targetVariable,
            desiredValue: desiredStateVariableValues[varName][key],
            shadowedVariable: true,
        });
    }
    return {
        success: true,
        instructions,
    };
}

/**
 * Rewrite each named state-variable definition in
 * `stateVariableDefinitions` so it reads from the corresponding variable
 * on `targetComponent` instead of computing its own value. Handles both
 * scalar and array variables; `differentStateVariablesInTarget[i]` (if
 * provided) overrides the target variable name for shadow `i`. When a
 * shadowed variable was used by an `additionalStateVariablesDefined`
 * group, the un-shadowed siblings get the variable scrubbed from their
 * definition output via `modifyStateDefToDeleteVariableReferences`.
 */
function modifyStateDefsToBeShadows({
    stateVariablesToShadow,
    stateVariableDefinitions,
    foundReadyToExpandWhenResolved,
    targetComponent,
    differentStateVariablesInTarget = [],
}: {
    stateVariablesToShadow: string[];
    stateVariableDefinitions: Record<string, any>;
    foundReadyToExpandWhenResolved?: boolean;
    targetComponent: any;
    differentStateVariablesInTarget?: (string | undefined)[];
}) {
    // Note: if add a markStale function to these shadow,
    // will need to modify array size state variable definition
    // (createArraySizeStateVariable)
    // to not overwrite markStale when it finds a shadow

    let deleteStateVariablesFromDefinition = {};
    for (let [varInd, varName] of stateVariablesToShadow.entries()) {
        let stateDef = stateVariableDefinitions[varName];

        if (stateDef === undefined) {
            if (varName.slice(0, 8) === "__array_") {
                // have an array variable name that is created on the fly
                // rather than being specified in original definition.
                stateDef = stateVariableDefinitions[varName] = {};
            } else {
                continue;
            }
        }

        // `isShadow` is written eagerly: the shadow scans over a target
        // component's state (including scans by later chained copies) read
        // it before this variable is ever materialized.
        stateDef.isShadow = true;

        if (stateDef.additionalStateVariablesDefined) {
            for (let varName2 of stateDef.additionalStateVariablesDefined) {
                if (!stateVariablesToShadow.includes(varName2)) {
                    // varName2 is not shadowed, however, it includes varName
                    // in its definition
                    if (!deleteStateVariablesFromDefinition[varName2]) {
                        deleteStateVariablesFromDefinition[varName2] = [];
                    }
                    deleteStateVariablesFromDefinition[varName2].push(varName);
                }
            }
        }

        // The rest of the modification (shared shadow function refs,
        // severing the definition group, the shadow parameters) is recorded
        // as a compact plan and applied by
        // `applyPendingShadowModification` when the variable materializes.
        stateDef.svShadowParams = {
            targetComponentIdx: targetComponent.componentIdx,
            overrideVarName: differentStateVariablesInTarget[varInd],
            keepOriginalDependencies: Boolean(foundReadyToExpandWhenResolved),
        };
    }
    for (let varName in deleteStateVariablesFromDefinition) {
        stateVariableDefinitions[varName].svShadowDeleteVars =
            deleteStateVariablesFromDefinition[varName];
    }
}

/**
 * Apply the shadow modification planned by `modifyStateDefsToBeShadows`
 * to one state-variable object, at materialization time. Executes the
 * same per-variable mutations the plan deferred; no-op for variables
 * without pending markers.
 */
export function applyPendingShadowModification(stateVarObj: any) {
    const params = stateVarObj.svShadowParams;
    if (params) {
        delete stateVarObj.svShadowParams;

        const varName = stateVarObj.svVarName;

        // assign `undefined` rather than `delete`: these state-variable
        // objects are prototype wrappers, so the field must be shadowed
        // with an own property (a delete of an inherited field is a
        // no-op); all consumers of both fields test truthiness, never
        // presence
        const originalReturnDependencies = stateVarObj.returnDependencies;
        stateVarObj.additionalStateVariablesDefined = undefined;
        if (!params.keepOriginalDependencies) {
            // won't use original dependencies so can remove any
            // stateVariablesDeterminingDependencies
            stateVarObj.stateVariablesDeterminingDependencies = undefined;
        }

        // Parameters for the shared shadow definition functions (see the
        // module-level `shadow*` functions above), stored on the
        // per-instance state-variable object instead of captured in
        // per-variable closures.
        stateVarObj.shadowOfComponentIdx = params.targetComponentIdx;
        stateVarObj.shadowVarName = varName;

        if (stateVarObj.isArray) {
            stateVarObj.shadowOverrideVarName = params.overrideVarName;

            stateVarObj.returnArrayDependenciesByKey =
                shadowReturnArrayDependenciesByKey;
            stateVarObj.arrayDefinitionByKey = shadowArrayDefinitionByKey;
            stateVarObj.inverseArrayDefinitionByKey =
                shadowInverseArrayDefinitionByKey;
        } else {
            if (params.keepOriginalDependencies) {
                // even though won't use original dependencies
                // if found a readyToExpandWhenResolved
                // keep original dependencies so that readyToExpandWhenResolved
                // won't be resolved until all its dependent variables are resolved
                stateVarObj.shadowOriginalReturnDependencies =
                    originalReturnDependencies.bind(stateVarObj);
            }

            stateVarObj.shadowVarNameInTarget =
                params.overrideVarName || varName;

            stateVarObj.returnDependencies = shadowReturnDependencies;
            stateVarObj.definition = shadowDefinition;
            stateVarObj.excludeDependencyValuesInInverseDefinition = true;
            stateVarObj.inverseDefinition = shadowInverseDefinition;
        }
    }

    const deleteVars = stateVarObj.svShadowDeleteVars;
    if (deleteVars) {
        delete stateVarObj.svShadowDeleteVars;
        modifyStateDefToDeleteVariableReferences({
            varNamesToDelete: deleteVars,
            stateDef: stateVarObj,
        });
    }
}

/**
 * Strip references to `varNamesToDelete` from a `stateDef` that defined
 * those variables alongside others via `additionalStateVariablesDefined`.
 * Removes them from the sibling list and wraps the original `definition`
 * so its returned `setValue` / `useEssentialOrDefaultValue` / etc. no
 * longer mention the now-shadowed variables.
 */
function modifyStateDefToDeleteVariableReferences({
    varNamesToDelete,
    stateDef,
}: {
    varNamesToDelete: string[];
    stateDef: any;
}) {
    // delete variables from additionalStateVariablesDefined
    for (let varName2 of varNamesToDelete) {
        let ind = stateDef.additionalStateVariablesDefined.indexOf(varName2);
        stateDef.additionalStateVariablesDefined.splice(ind, 1);
    }

    // remove variables from definition
    let originalDefinition = stateDef.definition;
    stateDef.definition = function (args) {
        let results = originalDefinition(args);
        for (let key in results) {
            if (Array.isArray(results[key])) {
                for (let varName2 of varNamesToDelete) {
                    let ind = results[key].indexOf(varName2);
                    if (ind !== -1) {
                        results[key].splice(ind, 1);
                    }
                }
            } else {
                for (let varName2 of varNamesToDelete) {
                    delete results[key][varName2];
                }
            }
        }
        return results;
    };
}

/**
 * Build the `{ attributePrimitive | attributeRefResolutions | attributeComponent }`
 * single-key dependency entry for an attribute-derived state variable.
 * The shape is determined by the attribute spec: `createPrimitiveOfType`
 * → primitive, `createReferences` → ref-resolutions, otherwise →
 * the attribute component (reading `stateVariableForAttributeValue`),
 * which a shadow takes from its source, except that a reference does not
 * take an attribute that is `notFromReferenceSource`.
 */
function _buildAttributeValueDependency(
    attributeSpecification: any,
    attrName: string,
    stateVariableForAttributeValue: string | undefined,
): Record<string, any> {
    if (attributeSpecification.createPrimitiveOfType) {
        return {
            attributePrimitive: {
                dependencyType: "attributePrimitive",
                attributeName: attrName,
            },
        };
    } else if (attributeSpecification.createReferences) {
        return {
            attributeRefResolutions: {
                dependencyType: "attributeRefResolutions",
                attributeName: attrName,
            },
        };
    } else {
        return {
            attributeComponent: {
                dependencyType: "attributeComponent",
                attributeName: attrName,
                variableNames: [stateVariableForAttributeValue],
                ...(attributeSpecification.notFromReferenceSource
                    ? { notFromReferenceSource: true }
                    : {}),
                // the level of the diagnostic about a value the attribute
                // can't take (`invalidValues`): an info while it comes from a
                // value that can change, a warning when the DoenetML decides
                // it (DIAGNOSTICS-2.2). Read with the attribute component,
                // so a component with no such attribute has no more
                // dependencies.
                ...(attributeSpecification.invalidValues
                    ? { withDecidedByDoenetML: true }
                    : {}),
            },
        };
    }
}

/**
 * Build the optional fall-back dependency entries (`parentValue`,
 * `sourceCompositeValue`) for an attribute-derived state variable.
 * Returns an empty object when the spec declares no fall-backs. Both
 * call sites spread the result into their own dependency map. The
 * order of these entries does not affect fall-back precedence: the
 * definitions read each dependency by name and apply a fixed
 * source-composite-before-parent precedence (see
 * `_buildAttributeDerivedDefinitions`).
 */
function _buildAttributeFallbackDependencies(
    attributeSpecification: any,
): Record<string, any> {
    const deps: Record<string, any> = {};
    if (attributeSpecification.fallBackToParentStateVariable) {
        deps.parentValue = {
            dependencyType: "parentStateVariable",
            variableName: attributeSpecification.fallBackToParentStateVariable,
        };
    }
    if (attributeSpecification.fallBackToSourceCompositeStateVariable) {
        deps.sourceCompositeValue = {
            dependencyType: "sourceCompositeStateVariable",
            variableName:
                attributeSpecification.fallBackToSourceCompositeStateVariable,
        };
    }
    return deps;
}

/**
 * Resolve the primary state variable that an adapter or reference-shadow
 * should rewire to. Precedence is `redefineDependencies.substituteForPrimaryStateVariable`
 * → `componentClass.primaryStateVariableForDefinition` → `"value"`.
 * Returns the looked-up `stateDef` so the caller can mutate it.
 *
 * When `throwIfMissing` is true (the reference-shadow path requires the
 * primary state variable to exist), the helper throws a descriptive error
 * for both the explicit-substitute and default cases. The adapter path
 * passes `throwIfMissing: false` and accepts that downstream code may
 * crash on an undefined `stateDef` if a class is malformed.
 */
function _resolvePrimaryStateVariableForDefinition({
    redefineDependencies,
    componentClass,
    stateVariableDefinitions,
    throwIfMissing,
}: {
    redefineDependencies: any;
    componentClass: any;
    stateVariableDefinitions: Record<string, any>;
    throwIfMissing: boolean;
}): { name: string; stateDef: any } {
    let name = "value";
    if (redefineDependencies.substituteForPrimaryStateVariable) {
        name = redefineDependencies.substituteForPrimaryStateVariable;
    } else if (componentClass.primaryStateVariableForDefinition) {
        name = componentClass.primaryStateVariableForDefinition;
    }
    const stateDef = stateVariableDefinitions[name];
    if (throwIfMissing && !stateDef) {
        if (redefineDependencies.substituteForPrimaryStateVariable) {
            throw Error(
                `Invalid public state variable of componentType ${componentClass.componentType}: substituteForPrimaryStateVariable ${redefineDependencies.substituteForPrimaryStateVariable} does not exist`,
            );
        } else {
            throw Error(
                `Cannot have a public state variable with componentType ${componentClass.componentType} as the class doesn't have a primary state variable for definition`,
            );
        }
    }
    return { name, stateDef };
}

/**
 * What a reference's primary state variable becomes when the target prop it
 * shadows is not there — an array entry that does not exist, or does not
 * exist *yet*.
 *
 * This is ordinary authoring, not a broken invariant. `$myList[$ci.selectedIndex]`
 * on a `<choiceInput>` with nothing selected yet is the common case, and a list
 * still being filled is another; both must render as nothing and resolve later
 * if the entry appears.
 *
 * Most primaries carry `hasEssential`, and for those the essential-or-default
 * request is right: it yields exactly what the component written empty would
 * hold, which is the behavior to match (`<number extend="$P.x3" />` is `NaN`,
 * the same as a bare `<number />`).
 *
 * Some primaries have neither an essential value nor a default, and for those
 * the request cannot be honored: `StateVariableEvaluator` throws on
 * `hasEssential` being unset, and supplying `hasEssential` alone only moves the
 * throw to "Neither value nor default value specified" — the fallback has
 * nothing to fall back to either way. The throw happens during initial
 * dependency resolution, so it escapes document construction and blanks the
 * page (#1938). `<integer>` is one such component, and index brackets always
 * create an `<integer>`, so indexing is the usual way to reach it.
 *
 * For those, set the value directly instead, to the empty value
 * `_emptyPrimaryValue` works out — which is asked of the class rather than
 * guessed here.
 */
function missingTargetResult({
    core,
    stateDef,
    primaryStateVariableForDefinition,
}: {
    core: Core;
    stateDef: any;
    primaryStateVariableForDefinition: string;
}) {
    if (stateDef.hasEssential) {
        return {
            useEssentialOrDefaultValue: {
                [primaryStateVariableForDefinition]: true,
            },
        };
    }

    return {
        setValue: {
            [primaryStateVariableForDefinition]: _emptyPrimaryValue({
                core,
                stateDef,
            }),
        },
    };
}

/**
 * An empty value for a primary state variable that declares neither an
 * essential value nor a default, and so cannot be asked for one.
 *
 * What it aims at is the value a bare component of the same type holds, since
 * that is what the primaries that *do* declare an essential value fall back to.
 * Both routes below ask a class for it rather than hard-coding a value per
 * type, because the set of types that can reach here is wide — over sixty
 * classes have a primary state variable without `hasEssential`.
 *
 * Returning a value of the wrong shape is not a safe failure: it is inherited
 * by every state variable computed from the primary, and those are written
 * expecting the class's own empty. `intComma`'s `numWords` calls `.trim()` on
 * it, so handing that one `null` trades the crash in #1938 for a different
 * crash a step later.
 */
function _emptyPrimaryValue({ core, stateDef }: { core: Core; stateDef: any }) {
    // A class that defines `set` uses it to coerce incoming values, the absent
    // one included -- `integer`'s maps `null` to `NaN`, which is exactly what a
    // bare `<integer />` holds. Guarded because a `set` may be written only for
    // values that are really there.
    //
    // No class needs the guard today -- of the seventeen whose primary defines
    // `set`, only `integer` reaches here at all (the rest carry `hasEssential`
    // and never get this far), and none of the seventeen throws on `null`,
    // `undefined` or `[]`. It is not dead weight all the same: measured with
    // `integer`'s `set` made to throw, the guard turns a blank page back into a
    // rendered `NaN` from the walk below. A throw here escapes document
    // construction, which is the #1938 failure this function exists to end.
    if (stateDef.set) {
        try {
            return stateDef.set(null);
        } catch (e) {
            // Fall through and ask the type instead.
        }
    }

    // Otherwise ask the component type that would be built to *hold* a value of
    // this state variable's kind.
    //
    // `shadowingInstructions.createComponentOfType` is what a reference to this
    // variable instantiates: `$myComponent.myStateVariable` creates a component
    // of that type whose own primary state variable shadows this one to get its
    // value. So that type's primary is, by construction, a holder for values of
    // the kind this variable holds -- which makes its declared default a
    // principled answer to "what is an empty one of these", rather than a value
    // chosen here.
    const createComponentOfType =
        stateDef.shadowingInstructions?.createComponentOfType;
    let shadowingClass = createComponentOfType
        ? core.componentInfoObjects.allComponentClasses[createComponentOfType]
        : undefined;

    // Walking that class's prototype chain when it declares no default of its
    // own, because a class in this state is almost always one that renamed its
    // parent's primary out of the way and put a computed variable in its place:
    // `integer` renames `number`'s `value` to `valuePreRound`, `intComma`
    // renames `text`'s to `originalValue`. The essential value and the default
    // went with the renamed variable, so the default lives one level up -- and
    // it is still the right kind, which is what a bare component of the
    // subclass ends up holding. `intComma` also names *itself* as its
    // `createComponentOfType`, so without the walk the lookup arrives straight
    // back at the class that has no default.
    while (shadowingClass?.returnNormalizedStateVariableDefinitions) {
        const { normalized } = getClassStateVariableDefinitions(
            core,
            shadowingClass,
        );
        const primary =
            shadowingClass.primaryStateVariableForDefinition ?? "value";
        const defaultValue = normalized[primary]?.defaultValue;
        if (defaultValue !== undefined) {
            return defaultValue;
        }
        shadowingClass = Object.getPrototypeOf(shadowingClass);
    }

    return null;
}

/**
 * Mark `stateVarDef` as public and populate
 * `shadowingInstructions.createComponentOfType` from
 * `attributeSpecification`. Maps `createPrimitiveOfType` codes
 * (`string`/`stringArray`/`numberArray`) to their component-shaped
 * equivalents (`text`/`textList`/`numberList`); falls back to
 * `attributeSpecification.createComponentOfType` if no primitive type.
 * Throws when `createReferences` is set, since references can't shadow
 * publicly.
 */
function _setShadowingInstructionsFromAttribute(
    stateVarDef: any,
    attributeSpecification: any,
) {
    stateVarDef.public = true;
    stateVarDef.shadowingInstructions = {};
    if (attributeSpecification.createPrimitiveOfType) {
        const primitive = attributeSpecification.createPrimitiveOfType;
        stateVarDef.shadowingInstructions.createComponentOfType =
            PRIMITIVE_TO_COMPONENT_TYPE[primitive] ?? primitive;
    } else if (attributeSpecification.createReferences) {
        throw Error(
            "Cannot make a public state variable from an attribute with createReferences",
        );
    } else {
        stateVarDef.shadowingInstructions.createComponentOfType =
            attributeSpecification.createComponentOfType;
    }
}

/**
 * Decide which state-variable name to read from the attribute's
 * component to populate the dependency value: prefer the explicit
 * `componentStateVariableForAttributeValue`, fall back to the attribute
 * class's `stateVariableToBeShadowed`, then default to `"value"`.
 * Returns `undefined` when no `createComponentOfType` is specified
 * (the dependency will use a different shape, e.g. `attributePrimitive`).
 * Throws if the attribute class doesn't exist.
 */
function _resolveAttributeValueVariable(
    core: Core,
    attributeSpecification: any,
    attrName: string,
    componentClass: any,
): string | undefined {
    if (!attributeSpecification.createComponentOfType) {
        return undefined;
    }
    const attributeClass =
        core.componentInfoObjects.allComponentClasses[
            attributeSpecification.createComponentOfType
        ];
    if (!attributeClass) {
        throw Error(
            `Component type ${attributeSpecification.createComponentOfType} does not exist so cannot create state variable for attribute ${attrName} of componentType ${componentClass.componentType}.`,
        );
    }
    let stateVariableForAttributeValue =
        attributeSpecification.componentStateVariableForAttributeValue;
    if (stateVariableForAttributeValue === undefined) {
        stateVariableForAttributeValue =
            attributeClass.stateVariableToBeShadowed;
        if (stateVariableForAttributeValue === undefined) {
            stateVariableForAttributeValue = "value";
        }
    }
    return stateVariableForAttributeValue;
}

/**
 * Copy the canonical pass-through fields from `attributeSpecification`
 * onto `stateVarDef`. Only fields that are explicitly present on the
 * spec are copied (so that defaults stay defaults). The
 * `triggerActionOnChange` field is opt-in via
 * `includeTriggerActionOnChange` because only the
 * `createAttributeStateVariableDefinitions` site forwards it; the
 * adapter-shadow and reference-shadow paths intentionally don't.
 */
function _copyPassthroughAttributes(
    stateVarDef: any,
    attributeSpecification: any,
    { includeTriggerActionOnChange = false } = {},
) {
    const attributesToCopy = [
        "forRenderer",
        "defaultValue",
        ...(includeTriggerActionOnChange ? ["triggerActionOnChange"] : []),
        "ignoreFixed",
        "isLocation",
        "essentialVarName",
        "nullIsMissing",
    ];
    for (const attrName2 of attributesToCopy) {
        if (attrName2 in attributeSpecification) {
            stateVarDef[attrName2] = attributeSpecification[attrName2];
        }
    }
    // An essential value of an attribute a reference does not take from its
    // source is not mirrored into the reference either, nor copied into a
    // reference when it is made (`BaseComponent.serialize`); it is mirrored
    // into components inside copies (`EssentialValueWriter`).
    if (attributeSpecification.notFromReferenceSource) {
        stateVarDef.doNotShadowEssential = true;
        stateVarDef.notFromReferenceSource = true;
    }
}

/**
 * Build the `definition` / `inverseDefinition` callback pair for an
 * attribute-derived state variable. Both callbacks close over `varName`,
 * `stateVariableForAttributeValue`, `attributeSpecification`, and
 * `attrName`; the callers attach the returned closures to a
 * `stateVarDef` they own.
 *
 * The `definition` resolves the attribute value from one of the four
 * dependency shapes (`attributeComponent` / `attributePrimitive` /
 * `attributeRefResolutions` / fall-back), then validates it via
 * `validateAttributeValue`. An attribute component holding a default
 * gives way to a fall-back that is set (`readsAttributeComponent`). The
 * fall-back consults the source composite before the parent, so a
 * more-local setting (e.g. a `<group>` the component sits in) wins over a
 * more-distant one (e.g. the surrounding `<graph>`).
 *
 * The `inverseDefinition` (used unless `noInverse` is set) routes a
 * desired value back to the same source — propagating to the
 * source-composite state variable, parent state variable, or essential
 * value when no underlying component is present, or back to the
 * attribute component when one is. Its precedence mirrors `definition`.
 */
function _buildAttributeDerivedDefinitions({
    varName,
    stateVariableForAttributeValue,
    attributeSpecification,
    attrName,
}: {
    varName: string;
    stateVariableForAttributeValue: string | undefined;
    attributeSpecification: any;
    attrName: string;
}): {
    definition: (args: any) => any;
    inverseDefinition: (args: any) => Promise<any>;
} {
    // An attribute component whose value is a default, such as one
    // shadowing an entry of a list that neither the list nor the entry's
    // source sets a style for (`<point extend="$l[2]"/>`), sets nothing: a
    // fall-back (where the component is) is read in its place, when there is
    // one to read. Both `definition` and `inverseDefinition` use this, so a
    // desired value goes back to the source that was read.
    //
    // A size it can't read (`width="$w px"` with `w` negative, or not a
    // number) is `null`, and is read as if the attribute weren't written, so
    // the component has its default, as when that size is written out and
    // dropped at load (VALUES-1.1, #1788, `componentSizeUnits.ts`).
    // A fall-back value is read when it was set rather than defaulted, unless
    // the spec takes a parent's default too (`fallBackToParentDefault`), and
    // when it isn't one the spec doesn't inherit (`fallBackIgnoresValues`).
    const inheritsValue = (value: unknown) =>
        !attributeSpecification.fallBackIgnoresValues?.includes(value);
    const sourceCompositeValueIsSet = (
        dependencyValues: any,
        usedDefault: any,
    ) =>
        dependencyValues.sourceCompositeValue != null &&
        !usedDefault.sourceCompositeValue &&
        inheritsValue(dependencyValues.sourceCompositeValue);
    // A value the spec doesn't inherit stops there: set on the source
    // composite (a `<group styleNumber="0">`), the parent's value beyond it
    // isn't read either, and the component takes its own default.
    const sourceCompositeValueIsIgnored = (
        dependencyValues: any,
        usedDefault: any,
    ) =>
        dependencyValues.sourceCompositeValue != null &&
        !usedDefault.sourceCompositeValue &&
        !inheritsValue(dependencyValues.sourceCompositeValue);
    const parentValueIsSet = (dependencyValues: any, usedDefault: any) =>
        !sourceCompositeValueIsIgnored(dependencyValues, usedDefault) &&
        dependencyValues.parentValue != null &&
        (!usedDefault.parentValue ||
            attributeSpecification.fallBackToParentDefault === true) &&
        inheritsValue(dependencyValues.parentValue);

    const readsAttributeComponent = (dependencyValues: any, usedDefault: any) =>
        Boolean(dependencyValues.attributeComponent) &&
        !(
            attributeSpecification.createComponentOfType === "componentSize" &&
            dependencyValues.attributeComponent.stateValues[
                stateVariableForAttributeValue!
            ] === null
        ) &&
        !(
            usedDefault.attributeComponent?.[stateVariableForAttributeValue!] &&
            (sourceCompositeValueIsSet(dependencyValues, usedDefault) ||
                parentValueIsSet(dependencyValues, usedDefault))
        );

    // A value the attribute can't take (`invalidValues`), which reaches it
    // only through a reference (one written in place is an error at load,
    // as `styleNumber="0"` on a graphical object), is read as if the
    // attribute weren't written, with a diagnostic at the attribute while it
    // has that value (DIAGNOSTICS-2.8, DIAGNOSTICS-2.9).
    const invalidValueWritten = (dependencyValues: any, usedDefault: any) =>
        attributeSpecification.invalidValues !== undefined &&
        Boolean(dependencyValues.attributeComponent) &&
        !usedDefault.attributeComponent?.[stateVariableForAttributeValue!] &&
        attributeSpecification.invalidValues.includes(
            dependencyValues.attributeComponent.stateValues[
                stateVariableForAttributeValue!
            ],
        );

    const definition = function (args: any) {
        const result = definitionOfValue(args);
        if (attributeSpecification.invalidValues === undefined) {
            return result;
        }
        const { dependencyValues, usedDefault, essentialValues } = args;
        if (!invalidValueWritten(dependencyValues, usedDefault)) {
            // none now: one given before goes
            return { ...result, conditionDiagnostics: [] };
        }
        const attributeComponent = dependencyValues.attributeComponent;
        const valueUsed =
            result.setValue?.[varName] ??
            essentialValues[varName] ??
            attributeSpecification.defaultValue;
        return {
            ...result,
            conditionDiagnostics: [
                codedDiagnostic({
                    type: levelFromSource(attributeComponent.decidedByDoenetML),
                    code: "doenet-i0048",
                    args: {
                        value: String(
                            attributeComponent.stateValues[
                                stateVariableForAttributeValue!
                            ],
                        ),
                        attribute: attrName,
                        default: String(valueUsed),
                    },
                    ...(attributeComponent.position
                        ? {
                              position: attributeComponent.position,
                              sourceDoc: attributeComponent.sourceDoc,
                          }
                        : {}),
                }),
            ],
        };
    };

    const definitionOfValue = function ({
        dependencyValues,
        usedDefault,
        essentialValues,
    }: any) {
        let attributeValue;
        let readsPrimitive = false;
        if (
            readsAttributeComponent(dependencyValues, usedDefault) &&
            !invalidValueWritten(dependencyValues, usedDefault)
        ) {
            // The `attributeComponent` dependency is wired only when
            // `createComponentOfType` is set (see the call sites'
            // `returnDependencies`), which is exactly when
            // `_resolveAttributeValueVariable` returns a defined name —
            // so the non-null assertion is safe here.
            attributeValue =
                dependencyValues.attributeComponent.stateValues[
                    stateVariableForAttributeValue!
                ];
        } else if (dependencyValues.attributePrimitive != null) {
            attributeValue = dependencyValues.attributePrimitive;
            readsPrimitive = true;
        } else if (
            dependencyValues.attributeRefResolutions != null &&
            !usedDefault.attributeRefResolutions
        ) {
            attributeValue = dependencyValues.attributeRefResolutions;
        } else {
            // sourceCompositeValue would be undefined if fallBackToSourceCompositeStateVariable wasn't specified
            // sourceCompositeValue would be null if the sourceCompositeValue state variables
            // did not exist or its value was null.
            // The source composite (the innermost authored wrapper, e.g. a
            // <group> the component sits in) is consulted before the parent so
            // that a more-local setting wins over a more-distant one.
            if (
                sourceCompositeValueIsSet(dependencyValues, usedDefault) &&
                essentialValues[varName] === undefined
            ) {
                return {
                    setValue: {
                        [varName]: dependencyValues.sourceCompositeValue,
                    },
                    checkForActualChange: { [varName]: true },
                };
            } else {
                // parentValue would be undefined if fallBackToParentStateVariable wasn't specified
                // parentValue would be null if the parentValue state variables
                // did not exist or its value was null
                if (
                    parentValueIsSet(dependencyValues, usedDefault) &&
                    essentialValues[varName] === undefined
                ) {
                    return {
                        setValue: {
                            [varName]: dependencyValues.parentValue,
                        },
                        checkForActualChange: { [varName]: true },
                    };
                } else {
                    return {
                        useEssentialOrDefaultValue: {
                            [varName]: true,
                        },
                        checkForActualChange: { [varName]: true },
                    };
                }
            }
        }

        const res = validateAttributeValue({
            value: attributeValue,
            attributeSpecification,
            attribute: attrName,
        });

        // A primitive attribute is written as text in the DoenetML and can't
        // be a reference or be written to, so a value it can't take, which is
        // replaced by the default (`doenet-i0048`), is the author's: a
        // warning (DIAGNOSTICS-2.2, #2506), as `type="banana"` on a `<slider>`. One
        // read from an attribute component can come from a value that changes
        // (`format="$t"`, or `$m.format` bound to an input), so it stays an
        // info. (A value dropped for a default of `null`, `doenet-i0051`, is
        // left an info: where it is reached, as `<answer type="bad">`, the
        // component warns of it itself.)
        const diagnostics = readsPrimitive
            ? res.diagnostics.map((diagnostic: any) =>
                  diagnostic.code === "doenet-i0048"
                      ? { ...diagnostic, type: "warning" }
                      : diagnostic,
              )
            : res.diagnostics;

        return {
            setValue: { [varName]: res.value },
            checkForActualChange: { [varName]: true },
            sendDiagnostics: diagnostics,
        };
    };

    const inverseDefinition = async function ({
        desiredStateVariableValues,
        dependencyValues,
        usedDefault,
        essentialValues,
    }: any) {
        if (!readsAttributeComponent(dependencyValues, usedDefault)) {
            if (dependencyValues.attributePrimitive != null) {
                // can't invert if have primitive
                return { success: false };
            }
            if (dependencyValues.attributeRefResolutions != null) {
                // can't invert if have attribute ref resolutions
                return { success: false };
            }

            // Mirror the forward `definition`'s precedence: the source
            // composite is consulted before the parent, so a desired value
            // must be routed back to whichever source was actually read.
            if (
                sourceCompositeValueIsSet(dependencyValues, usedDefault) &&
                essentialValues[varName] === undefined
            ) {
                // value from source composite was used, so propagate back to source composite
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "sourceCompositeValue",
                            desiredValue: desiredStateVariableValues[varName],
                        },
                    ],
                };
            } else {
                if (
                    parentValueIsSet(dependencyValues, usedDefault) &&
                    essentialValues[varName] === undefined
                ) {
                    // value from parent was used, so propagate back to parent
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "parentValue",
                                desiredValue:
                                    desiredStateVariableValues[varName],
                            },
                        ],
                    };
                } else {
                    // no component or primitive, so value is essential and give it the desired value, but validated
                    const res = validateAttributeValue({
                        value: desiredStateVariableValues[varName],
                        attributeSpecification,
                        attribute: attrName,
                    });

                    return {
                        success: true,
                        instructions: [
                            {
                                setEssentialValue: varName,
                                value: res.value,
                            },
                        ],
                        sendDiagnostics: res.diagnostics,
                    };
                }
            }
        }

        // attribute based on component
        return {
            success: true,
            instructions: [
                {
                    setDependency: "attributeComponent",
                    desiredValue: desiredStateVariableValues[varName],
                    variableIndex: 0,
                },
            ],
        };
    };

    return { definition, inverseDefinition };
}

/**
 * Coerce / validate an attribute value against its spec. Applies
 * `transformNonFiniteTo`, `toLowerCase`, `trim`, and either
 * `validValues` (falling back to the default with a diagnostic when the
 * value isn't allowed) or `clamp`. Returns the (possibly modified)
 * value alongside any user-facing diagnostics produced along the way.
 *
 * When the value is an array (a list-valued attribute) and `validValues`
 * is set, each item is validated individually: items are normalized
 * (lower-cased/trimmed) and any that aren't in the allowed set are dropped
 * with a single diagnostic listing them.
 */
function validateAttributeValue({
    value,
    attributeSpecification,
    attribute,
}: {
    value: any;
    attributeSpecification: AttributeDefinition<unknown>;
    attribute: string;
}): { value: any; diagnostics: any[] } {
    let diagnostics: any[] = [];

    // The words a boolean attribute takes besides `true` and `false`
    // (`displayXAxis="positiveOnly"`) are for the component to read; its value
    // is a boolean all the same.
    if (typeof value === "boolean") {
        return { value, diagnostics };
    }

    const valueOrig = value;

    if (
        attributeSpecification.transformNonFiniteTo !== undefined &&
        !Number.isFinite(value)
    ) {
        value = attributeSpecification.transformNonFiniteTo;
    }

    // On a list-valued attribute, `validValues` constrains each item rather
    // than the whole value. Validate each item, dropping invalid ones with a
    // diagnostic. Returns early since the single-value coercions below assume
    // a scalar string.
    if (attributeSpecification.validValues && Array.isArray(value)) {
        const res = validateListItemsAgainstValidValues({
            items: value,
            validValues: attributeSpecification.validValues,
            toLowerCase: attributeSpecification.toLowerCase,
            attribute,
        });
        diagnostics.push(...res.diagnostics);
        return { value: res.value, diagnostics };
    }

    if (attributeSpecification.toLowerCase) {
        value = value.toLowerCase();
    }

    // `validValues` implies `trim` so that extra spaces don't break the matches
    if (attributeSpecification.trim || attributeSpecification.validValues) {
        value = value.trim();
    }

    // Map a boolean-valued attribute source onto its text equivalent via
    // `valueForTrue`/`valueForFalse`. Literal `"true"`/`"false"` authored
    // strings are already mapped during DAST conversion (see
    // `createInitialComponentFromAttribute`), but a value bound to a boolean
    // component (e.g. `simplify="$someBooleanInput"`) arrives here as the
    // adapted text `"true"`/`"false"` and would otherwise be rejected by the
    // `validValues` check below and fall back to the default.
    if (
        typeof value === "string" &&
        (attributeSpecification.valueForTrue !== undefined ||
            attributeSpecification.valueForFalse !== undefined)
    ) {
        if (
            value === "true" &&
            attributeSpecification.valueForTrue !== undefined
        ) {
            value = attributeSpecification.valueForTrue;
        } else if (
            value === "false" &&
            attributeSpecification.valueForFalse !== undefined
        ) {
            value = attributeSpecification.valueForFalse;
        }
    }

    if (attributeSpecification.validValues) {
        const allowed = attributeSpecification.validValues.map((v) => v.value);
        if (!allowed.includes(value)) {
            let defaultValue = attributeSpecification.defaultValue;
            if (defaultValue === undefined) {
                if (attributeSpecification.createPrimitiveOfType) {
                    defaultValue = attributeSpecification.defaultPrimitiveValue;
                }
                if (defaultValue === undefined) {
                    throw Error(
                        "Invalid attribute specification: no default value specified",
                    );
                }
            }
            // Two messages, because there are two outcomes and the author
            // can act on only one of them. An attribute with a real default
            // is *replaced*, and naming the replacement is the whole point of
            // saying anything — `displayMode="sideways"` draws as `block`,
            // and an author who is not told that goes looking for a bug in
            // the wrong place. An attribute whose default is `null` is
            // *dropped* instead: nothing stood in for the value, and the
            // component behaves as though the attribute had not been written.
            // Reporting that as "using value `null`" describes a fallback
            // that did not happen, and names a value no author could have
            // typed. (`null` is the only nothing that reaches here — an
            // undefined default threw above.)
            diagnostics.push(
                defaultValue === null
                    ? codedDiagnostic({
                          type: "info",
                          code: "doenet-i0051",
                          args: {
                              value: String(valueOrig),
                              attribute,
                          },
                      })
                    : codedDiagnostic({
                          type: "info",
                          code: "doenet-i0048",
                          args: {
                              value: String(valueOrig),
                              attribute,
                              default: String(defaultValue),
                          },
                      }),
            );
            value = defaultValue;
        }
    } else if (attributeSpecification.clamp) {
        if (value < attributeSpecification.clamp[0]) {
            value = attributeSpecification.clamp[0];
        } else if (value > attributeSpecification.clamp[1]) {
            value = attributeSpecification.clamp[1];
        } else if (!Number.isFinite(value)) {
            value = attributeSpecification.defaultValue;
        }
    }

    return { value, diagnostics };
}
