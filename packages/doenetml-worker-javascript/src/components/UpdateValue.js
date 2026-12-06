import {
    moveGraphicalObjectWithAnchorAction,
    returnAnchorAttributes,
    returnAnchorStateVariableDefinition,
} from "../utils/graphical";
import {
    returnLabelAttributes,
    returnLabelStateVariableDefinitions,
    returnRenderOnlyLabelChildDefinitions,
} from "../utils/label";
import { normalizeMathExpression } from "@doenet/utils";
import {
    addStandardTriggeringStateVariableDefinitions,
    returnStandardTriggeringAttributes,
    targetsNotWithheld,
} from "../utils/triggering";
import InlineComponent from "./abstract/InlineComponent";
import { returnSelectedStyleStateVariableDefinition } from "@doenet/utils";
import { codedDiagnostic } from "../utils/diagnostics";
import { coordinatesValueOf, numCoordinatesOf } from "../utils/math";
import {
    coordinatesOf,
    coordinatesValue,
    entryEditKeepsOwnDimension,
    withNumDimensions,
} from "./abstract/GraphicalValueList";
import me from "math-expressions";
import { LIST_ENTRY_ARRAY_PREFIX } from "../utils/listEntryReference";
import { suggestionArgs } from "../utils/dast/nameCase";
import {
    canChange,
    dimensionChangeContext,
    levelFromSource,
    partsDecidedByDoenetML,
    pathHasIndexThatCanChange,
} from "../utils/decidedByDoenetML";
import {
    compositeTargetsDependency,
    pathOfTarget,
    propertyWithIndices,
    propertyCaseSuggestionArgs,
    targetsAmongReplacements,
} from "../utils/actionTargets";

/**
 * Whether a target of an action (`<updateValue>`, `<animateFromSequence>`)
 * that is gone (`doenet-w0043`) is decided by the DoenetML, so the
 * diagnostic is a warning (`levelFromSource`, DIAG-2). It is not when the
 * targets are the replacements of a composite, which are what has the
 * property, or not, as their values change, so the diagnostic is an info.
 * Otherwise (the target itself, a list included), it is decided
 * when the target cannot change where it is written and an index in the
 * path cannot change (`targetsDecided`, a `contentDecidedByDoenetML`
 * dependency): `$ml.xs[5]` of a `<mathList>` written as literals is a
 * warning.
 */
export function missingTargetDecided({
    targetComponent,
    targetIdentities,
    targetsDecided,
}) {
    return (
        !targetsFromReplacements({ targetComponent, targetIdentities }) &&
        targetsDecided !== false
    );
}

/**
 * The level of the diagnostic for a target of an action without the
 * property to change (`doenet-w0044`), by what decides it (DIAG-2). A
 * target that is the component written has the property, or not, by its
 * type, which the DoenetML decides: a warning. Targets that are what a
 * composite or a wrapper stands for (COLL-2, COLL-3) are decided by the
 * DoenetML only when what it holds cannot change (`targetsDecided`): `$g` of
 * a `<group>` holding one `<p>` is a warning, and `$cc` of a
 * `<conditionalContent>` whose case shown follows an input, showing a `<p>`,
 * an info.
 */
export function noValueTargetLevel({
    targetComponent,
    targetIdentities,
    targetsDecided,
}) {
    return targetsFromReplacements({ targetComponent, targetIdentities })
        ? levelFromSource(targetsDecided !== false)
        : "warning";
}

/** Whether the targets are what the target component holds, not itself. */
function targetsFromReplacements({ targetComponent, targetIdentities }) {
    return (targetIdentities ?? []).some(
        (target) => target.componentIdx !== targetComponent?.componentIdx,
    );
}

export default class UpdateValue extends InlineComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            updateValue: this.updateValue.bind(this),
            updateValueIfTriggerNewlyTrue:
                this.updateValueIfTriggerNewlyTrue.bind(this),
            moveButton: this.moveButton.bind(this),
        });
    }
    static componentType = "updateValue";

    static componentDocs = {
        summary: "Updates one or more state variables on a target component",
    };
    static rendererType = "button";
    static renderChildren = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        // attributes.width = {default: 300};
        // attributes.height = {default: 50};

        attributes.target = {
            createReferences: true,
            description:
                "Reference to the state variable that will be updated.",
        };

        // Not needed: `newValue` is read as the target's type, decided
        // when the document loads and written here
        // (`updateValueTypesAtLoad.ts`, ACT-2a, D54). One written that
        // disagrees with the target is an error there, and ignored. Not a
        // `defaultPrimitiveValue`, which would be written before the load
        // can tell it from one the author wrote.
        attributes.type = {
            createPrimitiveOfType: "string",
            createStateVariable: "type",
            defaultValue: "math",
            toLowerCase: true,
            validValues: [
                {
                    value: "math",
                    description: "Treat the new value as a math expression.",
                },
                {
                    value: "number",
                    description: "Treat the new value as a number.",
                },
                {
                    value: "boolean",
                    description: "Treat the new value as a boolean.",
                },
                {
                    value: "text",
                    description: "Treat the new value as text.",
                },
            ],
            description:
                "The type the new value is read as. Optional: the new value is read as the target's type, and a type that disagrees with it is an error.",
        };

        attributes.newValue = {
            createComponentOfType: "_componentWithSelectableType",
            description: "New value to assign to the target.",
        };

        attributes.draggable = {
            description: "Whether the update button can be dragged on a graph.",
            createComponentOfType: "boolean",
            createStateVariable: "draggable",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        Object.assign(attributes, returnAnchorAttributes());

        Object.assign(attributes, returnLabelAttributes());

        let triggerAttributes = returnStandardTriggeringAttributes(
            "updateValueIfTriggerNewlyTrue",
        );

        Object.assign(attributes, triggerAttributes);

        // for newValue with type==="math"
        // let simplify="" or simplify="true" be full simplify
        attributes.simplify = {
            description: "Level of simplification applied to the new value.",
            createComponentOfType: "text",
            createStateVariable: "simplify",
            defaultValue: "none",
            public: true,
            toLowerCase: true,
            valueForTrue: "full",
            valueForFalse: "none",
            validValues: [
                {
                    value: "none",
                    description: "No simplification is applied.",
                },
                {
                    value: "full",
                    description: "Fully simplify the new value.",
                },
                {
                    value: "numbers",
                    description:
                        "Simplify numeric subexpressions only, leaving symbolic structure intact.",
                },
                {
                    value: "numbersPreserveOrder",
                    description:
                        "Like `numbers`, but does not reorder commutative operands.",
                },
                {
                    value: "normalizeOrder",
                    description:
                        "Reorder commutative operands into a canonical form without simplifying values.",
                },
            ],
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "labels",
                componentTypes: ["label"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        let selectedStyleDefinition =
            returnSelectedStyleStateVariableDefinition();

        Object.assign(stateVariableDefinitions, selectedStyleDefinition);

        addStandardTriggeringStateVariableDefinitions(
            stateVariableDefinitions,
            "updateValue",
        );

        let labelDefinitions = returnLabelStateVariableDefinitions();
        Object.assign(stateVariableDefinitions, labelDefinitions);
        Object.assign(
            stateVariableDefinitions,
            returnRenderOnlyLabelChildDefinitions(),
        );

        let anchorDefinition = returnAnchorStateVariableDefinition();
        Object.assign(stateVariableDefinitions, anchorDefinition);

        stateVariableDefinitions.clickAction = {
            forRenderer: true,
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { clickAction: "updateValue" } }),
        };

        stateVariableDefinitions.targetComponentIdx = {
            // `targetOriginalPath` is the `target` reference's path as the
            // author wrote it — positions and all — kept so that a failure
            // can quote the `$…` back to them. The component index alone is
            // no use for that: it never appeared in the document.
            additionalStateVariablesDefined: [
                "unresolvedPath",
                "targetOriginalPath",
            ],
            returnDependencies: () => ({
                target: {
                    dependencyType: "attributeRefResolutions",
                    attributeName: "target",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.target?.length === 1) {
                    const target = dependencyValues.target[0];

                    return {
                        setValue: {
                            targetComponentIdx: target.componentIdx,
                            unresolvedPath: target.unresolvedPath,
                            targetOriginalPath: target.originalPath,
                        },
                    };
                } else {
                    return {
                        setValue: {
                            targetComponentIdx: null,
                            unresolvedPath: null,
                            targetOriginalPath: null,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.targetComponent = {
            stateVariablesDeterminingDependencies: ["targetComponentIdx"],
            returnDependencies({ stateValues }) {
                if (stateValues.targetComponentIdx != null) {
                    return {
                        targetComponent: {
                            dependencyType: "componentIdentity",
                            componentIdx: stateValues.targetComponentIdx,
                        },
                    };
                } else {
                    return {};
                }
            },
            definition: function ({ dependencyValues }) {
                let targetComponent = null;
                if (dependencyValues.targetComponent) {
                    targetComponent = dependencyValues.targetComponent;
                }

                return {
                    setValue: { targetComponent },
                };
            },
        };

        stateVariableDefinitions.targetIdentities = {
            stateVariablesDeterminingDependencies: [
                "targetComponent",
                "unresolvedPath",
            ],
            returnDependencies: function ({
                stateValues,
                componentInfoObjects,
            }) {
                let dependencies = {
                    // a target after a collection, which names nothing,
                    // reported at load (`doenet-w0200`, D59)
                    targetNamesNothingAtLoad: {
                        dependencyType: "doenetAttribute",
                        attributeName: "targetNamesNothingAtLoad",
                    },
                };

                if (stateValues.targetComponent !== null) {
                    // whether the target can come to give targets
                    dependencies.targetsDecided = {
                        dependencyType: "contentDecidedByDoenetML",
                        componentIdx: stateValues.targetComponent.componentIdx,
                    };
                    // a composite or a wrapper, through which the target
                    // reaches its component(s) (COLL-2, COLL-3). A list is
                    // one target, the list itself, set as a whole (D85),
                    // and `$l[2]` one entry of it.
                    const fromReplacements = compositeTargetsDependency({
                        targetComponent: stateValues.targetComponent,
                        unresolvedPath: stateValues.unresolvedPath,
                        componentInfoObjects,
                    });
                    dependencies.targets = fromReplacements ?? {
                        dependencyType: "stateVariable",
                        variableName: "targetComponent",
                    };
                }
                return dependencies;
            },
            definition({ dependencyValues }) {
                let targetIdentities = null;
                if (dependencyValues.targets) {
                    targetIdentities = dependencyValues.targets;
                    if (!Array.isArray(targetIdentities)) {
                        targetIdentities = [targetIdentities];
                    } else {
                        targetIdentities =
                            targetsAmongReplacements(targetIdentities);
                    }
                }
                let diagnostics = [];
                if (
                    (targetIdentities === null ||
                        targetIdentities.length === 0) &&
                    !dependencyValues.targetNamesNothingAtLoad
                ) {
                    // No target is what the DoenetML says, a warning. A
                    // target that is a composite with no replacements now
                    // has none from values when its replacements can change
                    // (a case whose condition comes from an input), an info,
                    // and from the DoenetML when they cannot
                    // (`condition="false"`), a warning (DIAG-2).
                    diagnostics.push(
                        codedDiagnostic({
                            type: levelFromSource(
                                targetIdentities === null ||
                                    dependencyValues.targetsDecided,
                            ),
                            code: "doenet-w0043",
                            args: { source: "updateValue" },
                        }),
                    );
                }

                return {
                    setValue: { targetIdentities },
                    // what the target gives now, gone when it no longer
                    // gives it (B33)
                    conditionDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.targets = {
            stateVariablesDeterminingDependencies: [
                "targetIdentities",
                "unresolvedPath",
                "targetOriginalPath",
                "targetComponent",
            ],
            returnDependencies: function ({
                stateValues,
                componentInfoObjects,
            }) {
                let dependencies = {
                    targetIdentities: {
                        dependencyType: "stateVariable",
                        variableName: "targetIdentities",
                    },
                    targetNotOneValueAtLoad: {
                        dependencyType: "doenetAttribute",
                        attributeName: "targetNotOneValueAtLoad",
                    },
                    unresolvedPath: {
                        dependencyType: "stateVariable",
                        variableName: "unresolvedPath",
                    },
                    targetComponent: {
                        dependencyType: "stateVariable",
                        variableName: "targetComponent",
                    },
                };

                if (stateValues.targetComponent !== null) {
                    // whether the targets, and what the path picks of
                    // them, can change
                    dependencies.targetsDecided = {
                        dependencyType: "contentDecidedByDoenetML",
                        componentIdx: stateValues.targetComponent.componentIdx,
                        pathOfAttribute: "target",
                    };
                }

                if (stateValues.targetIdentities !== null) {
                    for (let [
                        ind,
                        target,
                    ] of stateValues.targetIdentities.entries()) {
                        let thisTarget;

                        if (
                            isWholeList(
                                target,
                                stateValues.unresolvedPath,
                                componentInfoObjects,
                            )
                        ) {
                            // a list, set as a whole (D85): the list decides
                            // whether it takes the entries written
                            // (`wholeListWrite`); a list without it (a
                            // `<sequence>`) takes none
                            thisTarget = {
                                dependencyType: "stateVariable",
                                componentIdx: target.componentIdx,
                                variableName: "wholeListWrite",
                                returnAsComponentObject: true,
                                variablesOptional: true,
                            };
                        } else if (
                            pathOfTarget(target, stateValues.unresolvedPath)
                        ) {
                            thisTarget = {
                                dependencyType:
                                    "stateVariableFromUnresolvedPath",
                                componentIdx: target.componentIdx,
                                // what is left of the path after the target,
                                // a property of it (`$P.x`)
                                unresolvedPath: pathOfTarget(
                                    target,
                                    stateValues.unresolvedPath,
                                ),
                                // So that an index in the path that cannot be
                                // applied is reported as the reference the
                                // author wrote in `target`.
                                referenceOriginalPath:
                                    stateValues.targetOriginalPath,
                                returnAsComponentObject: true,
                                variablesOptional: true,
                                publicStateVariablesOnly: true,
                                useMappedVariableNames: true,
                            };
                        } else {
                            thisTarget = {
                                dependencyType: "stateVariable",
                                componentIdx: target.componentIdx,
                                variableName: "value",
                                returnAsComponentObject: true,
                                variablesOptional: true,
                            };
                        }

                        // Only which property is changed is needed here,
                        // so a target withheld from what is shown is not
                        // evaluated (#2152), and is read once it is shown
                        // again (`withheld`).
                        thisTarget.withheldValuesNotRead = true;
                        dependencies["target" + ind] = thisTarget;
                        dependencies["withheld" + ind] = {
                            dependencyType: "stateVariable",
                            componentIdx: target.componentIdx,
                            variableName: "isInactiveCompositeReplacement",
                            variablesOptional: true,
                        };
                    }
                }

                return dependencies;
            },
            definition({ dependencyValues, componentInfoObjects }) {
                let targets = null;
                let diagnostics = [];
                const targetDecided = missingTargetDecided({
                    targetComponent: dependencyValues.targetComponent,
                    targetIdentities: dependencyValues.targetIdentities,
                    targetsDecided: dependencyValues.targetsDecided,
                });
                const noValueLevel = noValueTargetLevel({
                    targetComponent: dependencyValues.targetComponent,
                    targetIdentities: dependencyValues.targetIdentities,
                    targetsDecided: dependencyValues.targetsDecided,
                });

                if (dependencyValues.targetIdentities !== null) {
                    targets = [];

                    for (let ind in dependencyValues.targetIdentities) {
                        let target = dependencyValues["target" + ind];
                        if (target == null) {
                            diagnostics.push(
                                codedDiagnostic({
                                    type: levelFromSource(targetDecided),
                                    code: "doenet-w0043",
                                    args: { source: "updateValue" },
                                }),
                            );
                            continue;
                        }
                        targets.push(target);
                        if (
                            Object.keys(target.stateValues)[0] === undefined &&
                            // a list that takes no write as a whole is
                            // reported when the update is refused
                            // (`doenet-w0223`)
                            !isWholeList(
                                target,
                                dependencyValues.unresolvedPath,
                                componentInfoObjects,
                            ) &&
                            // reported at load, as a container of several
                            // things (`doenet-w0195`)
                            !dependencyValues.targetNotOneValueAtLoad
                        ) {
                            const path = pathOfTarget(
                                dependencyValues.targetIdentities[ind],
                                dependencyValues.unresolvedPath,
                            );
                            if (path) {
                                const prop = propertyWithIndices(path[0]);
                                diagnostics.push(
                                    codedDiagnostic({
                                        type: noValueLevel,
                                        code: "doenet-w0044",
                                        args: {
                                            source: "updateValue",
                                            property: prop,
                                            component: target.componentType,
                                            // a property in another case
                                            // names nothing (D51)
                                            ...propertyCaseSuggestionArgs({
                                                pathPart: path[0],
                                                componentType:
                                                    target.componentType,
                                                componentInfoObjects,
                                            }),
                                        },
                                    }),
                                );
                            } else {
                                diagnostics.push(
                                    codedDiagnostic({
                                        type: noValueLevel,
                                        code: "doenet-w0044",
                                        args: {
                                            source: "updateValue",
                                            property: "value",
                                            component: target.componentType,
                                            ...suggestionArgs(undefined),
                                        },
                                    }),
                                );
                            }
                        }
                    }
                }

                return {
                    setValue: { targets },
                    // what the targets give now, gone when they no longer
                    // give it (B33)
                    conditionDiagnostics: diagnostics,
                };
            },
        };

        // What each list target takes written as a whole, by its component
        // index (`wholeListWriteRule`, D85), read when the update runs to
        // tell why a list refuses (`doenet-w0223`): `null` for a list that
        // has none (a `<sequence>`), which takes no write.
        stateVariableDefinitions.wholeListTargetRules = {
            stateVariablesDeterminingDependencies: [
                "targetIdentities",
                "unresolvedPath",
            ],
            returnDependencies({ stateValues, componentInfoObjects }) {
                const lists = (stateValues.targetIdentities ?? []).filter(
                    (target) =>
                        isWholeList(
                            target,
                            stateValues.unresolvedPath,
                            componentInfoObjects,
                        ),
                );
                const dependencies = {
                    lists: {
                        dependencyType: "value",
                        value: lists.map((target) => target.componentIdx),
                    },
                };
                for (const [ind, target] of lists.entries()) {
                    dependencies["rule" + ind] = {
                        dependencyType: "stateVariable",
                        componentIdx: target.componentIdx,
                        variableName: "wholeListWriteRule",
                        variablesOptional: true,
                    };
                }
                return dependencies;
            },
            definition({ dependencyValues }) {
                const wholeListTargetRules = {};
                for (const [
                    ind,
                    componentIdx,
                ] of dependencyValues.lists.entries()) {
                    wholeListTargetRules[componentIdx] =
                        dependencyValues["rule" + ind] ?? null;
                }
                return { setValue: { wholeListTargetRules } };
            },
        };

        // Decided at load for a list target (`updateValueTypesAtLoad.ts`):
        // whether `newValue` is written as literal text, so its count is
        // the author's (DIAG-2), and what the list's entries come from, as
        // written, for `doenet-w0223`.
        stateVariableDefinitions.newValueCountDecided = {
            additionalStateVariablesDefined: ["wholeListEntrySources"],
            returnDependencies: () => ({
                newValueCountDecided: {
                    dependencyType: "doenetAttribute",
                    attributeName: "newValueCountDecided",
                },
                wholeListEntrySources: {
                    dependencyType: "doenetAttribute",
                    attributeName: "wholeListEntrySources",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    newValueCountDecided:
                        dependencyValues.newValueCountDecided !== false,
                    wholeListEntrySources:
                        dependencyValues.wholeListEntrySources ?? [],
                },
            }),
        };

        stateVariableDefinitions.newValue = {
            returnDependencies: () => ({
                // targets of more than one type, reported at load
                // (`doenet-e0097`, D54 decision 3): nothing is changed
                targetTypesDifferAtLoad: {
                    dependencyType: "doenetAttribute",
                    attributeName: "targetTypesDifferAtLoad",
                },
                newValueAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "newValue",
                    // `values` of a list, built so for a list target (D85),
                    // and the number of dimensions of each of its entries,
                    // for a list of vectors, whose `values` show the list's
                    variableNames: ["value", "values", "entryNumDimensions"],
                    variablesOptional: true,
                },
                newValueIsList: {
                    dependencyType: "doenetAttribute",
                    attributeName: "newValueIsList",
                },
                type: {
                    dependencyType: "stateVariable",
                    variableName: "type",
                },
                simplify: {
                    dependencyType: "stateVariable",
                    variableName: "simplify",
                },
            }),
            definition: function ({ dependencyValues }) {
                if (
                    dependencyValues.newValueAttr === null ||
                    dependencyValues.targetTypesDifferAtLoad
                ) {
                    return {
                        setValue: {
                            newValue: null,
                        },
                    };
                }

                const normalize = (value) =>
                    dependencyValues.type === "math"
                        ? normalizeMathExpression({
                              value,
                              simplify: dependencyValues.simplify,
                          })
                        : value;

                // A list target is set as a whole (D85): `newValue` was
                // built at load as a list of its entry type
                // (`updateValueTypesAtLoad.ts`), and is its entries.
                // An entry of a list of vectors is its own coordinates, not
                // those the list shows it with (`withNumDimensions`): it is
                // written as text is, its dimension its own (D53 item 1).
                const { values, entryNumDimensions } =
                    dependencyValues.newValueAttr.stateValues;
                const newValue = dependencyValues.newValueIsList
                    ? [...(values ?? [])].map((value, ind) =>
                          normalize(
                              Number.isFinite(entryNumDimensions?.[ind]) &&
                                  value instanceof me.class
                                  ? withNumDimensions(
                                        value,
                                        entryNumDimensions[ind],
                                    )
                                  : value,
                          ),
                      )
                    : normalize(
                          dependencyValues.newValueAttr.stateValues.value,
                      );

                return {
                    setValue: { newValue },
                };
            },
        };

        return stateVariableDefinitions;
    }

    async updateValue({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
        disabledCheckedByTriggerSet = false,
    }) {
        // A disabled action does nothing, whether its button was clicked or
        // it was triggered, and so triggers none of the actions chained to it.
        // A parent `<triggerSet>` checks before running any of its children
        // (see `triggerActions` there). In read-only mode, where everything is
        // disabled, the action still runs as before: updates are blocked
        // there anyway, and the actions read-only mode allows, such as
        // revealing a hint or changing a page, still go through.
        if (
            !disabledCheckedByTriggerSet &&
            !this.flags.readOnly &&
            (await this.stateValues.disabled)
        ) {
            return;
        }
        let targets = await this.stateValues.targets;
        let newValue = await this.stateValues.newValue;
        if (targets === null || newValue === null) {
            return;
        }

        // A target withheld from what is shown is not acted on (#2152).
        const shownTargets = await targetsNotWithheld({
            component: this,
            targetIndices: targets.map((target) => target.componentIdx),
        });
        if (shownTargets.length === 0) {
            return;
        }

        let updateInstructions = [];
        const listRules = await this.stateValues.wholeListTargetRules;
        const unresolvedPath = await this.stateValues.unresolvedPath;

        for (let target of targets) {
            if (!shownTargets.includes(target.componentIdx)) {
                continue;
            }
            let stateVariable = Object.keys(target.stateValues)[0];
            let value = newValue;
            if (Object.hasOwn(listRules, target.componentIdx)) {
                // a list, set as a whole (D85): its entries, which it takes
                // or refuses, saying why (ACT-2a: never silent)
                value = Array.isArray(newValue) ? newValue : [newValue];
                const refused = await this.wholeListRefusal({
                    listIdx: target.componentIdx,
                    rule: listRules[target.componentIdx],
                    numEntries: value.length,
                });
                if (refused) {
                    continue;
                }
                // a point or vector from elsewhere keeps its dimension
                // (D85 items 3 and 6), as an edit of it alone does; a list
                // of its own pieces takes entries of any dimension, as it
                // takes any count (D85 item 2)
                if (
                    listRules[target.componentIdx]?.takes === "same" &&
                    (await this.entryDimensionRefusal({
                        listIdx: target.componentIdx,
                        entries: value,
                    }))
                ) {
                    continue;
                }
            }
            if (stateVariable === undefined) {
                continue;
            }
            if (
                target.stateValues[stateVariable] === undefined &&
                unresolvedPath?.length > 0
            ) {
                // an index past what the target has now (any entry of an
                // empty list, `$l[3]` of a list of two, `$P.xs[3]` of a
                // point in the plane): no entry to set (ACT-2a: never
                // silent)
                await this.reportIndexPastEnd(target);
                continue;
            }

            // vector arithmetic (`$P+(1,1)`, written with no `simplify`)
            // written to a point's or vector's coordinates is the
            // coordinates it evaluates to, as the object's own are counted
            // (#2775)
            value = coordinatesValueOfWrite({
                component:
                    this.coreFunctions.changeContext().components[
                        target.componentIdx
                    ],
                stateVariable,
                value,
            });

            // a point, vector or other graphical object keeps its dimension
            // (INT-1, D85 item 6): another one is refused, saying why
            if (await this.dimensionRefusal({ target, stateVariable, value })) {
                continue;
            }

            updateInstructions.push({
                updateType: "updateValue",
                componentIdx: target.componentIdx,
                stateVariable,
                value,
            });
        }

        await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate: true,
            event: {
                verb: "selected",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    response: newValue,
                    responseText: Array.isArray(newValue)
                        ? newValue.map((value) => value.toString()).join(", ")
                        : newValue.toString(),
                },
            },
        });

        return await this.coreFunctions.triggerChainedActions({
            componentIdx: this.componentIdx,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    /**
     * Whether a list target refuses `numEntries` entries written as a whole
     * (D85), by what it takes (`rule`, its `wholeListWriteRule`; `null` for
     * a list without one, a `<sequence>`), adding a diagnostic that says why
     * when it does (`doenet-w0223`; ACT-2a: an update that can't be applied
     * is reported, never silent). It is a warning when the DoenetML decides
     * it: a fixed or computed list, or a count `newValue` gets from literal
     * text. A count from references can change, and so can `fixed` written
     * from a value (`fixed="$bi"`), so then it is an info (DIAG-2).
     */
    async wholeListRefusal({ listIdx, rule, numEntries }) {
        let args;
        let decided = true;
        if (rule === null || rule.takes === "none") {
            args = { reason: rule?.reason ?? "computed" };
            if (FIXED_REASONS.has(args.reason)) {
                // `fixed="$bi"`: fixed now, by a value (DIAG-2)
                const ctx = this.coreFunctions.changeContext();
                decided = !(await fixedCanChange({
                    list: ctx.components[listIdx],
                    reason: args.reason,
                    ctx,
                }));
            }
        } else if (rule.takes === "same" && numEntries !== rule.count) {
            args = {
                reason: "count",
                count: rule.count,
                // each quoted as written (DIAG-3)
                sources: (await this.stateValues.wholeListEntrySources).map(
                    (source) => `\`${source}\``,
                ),
            };
            decided = await this.stateValues.newValueCountDecided;
        } else if (numEntries > rule.maxNumber) {
            args = { reason: "maxNumber", maxNumber: rule.maxNumber };
            decided = await this.stateValues.newValueCountDecided;
        } else {
            return false;
        }
        const referenceText = this.coreFunctions.doenetMLStringForReference(
            await this.stateValues.targetOriginalPath,
        );
        this.coreFunctions.addDiagnostic(
            codedDiagnostic({
                type: levelFromSource(decided),
                code: "doenet-w0223",
                args: {
                    count: 0,
                    entry: 0,
                    maxNumber: 0,
                    numDimensions: 0,
                    sources: [],
                    ...args,
                    numEntries,
                    reference: referenceText ? `$${referenceText}` : "",
                },
                position: this.position,
                sourceDoc: this.sourceDoc,
            }),
        );
        return true;
    }

    /**
     * Whether writing `entries` as a whole to the list of points or vectors
     * with index `listIdx`, whose entries come from elsewhere (D85 item 3),
     * would give one of them another dimension, adding a diagnostic that
     * says which when it would (`doenet-w0223`; ACT-2a: never silent). Each
     * entry is written through its own source, which keeps its dimension
     * (D85 item 6), so the write applies or snaps back whole, never half. A
     * list of its own pieces isn't judged here: its entries are replaced as
     * text is, so their dimension can change (D85 item 2). An entry of a
     * vector list keeps its own dimension (D53 item 1), and takes it shown
     * with the list's, the coordinates past its own 0
     * (`entryEditKeepsOwnDimension`).
     *
     * Its level follows where the dimensions come from (DIAG-2): a warning
     * when the DoenetML decides both an offending entry's and the new
     * value's (`dimensionDecided`), naming that entry, and an info, naming
     * the first offending entry, only when every one of them depends on a
     * value.
     */
    async entryDimensionRefusal({ listIdx, entries }) {
        const ctx = dimensionChangeContext(this.coreFunctions.changeContext());
        const list = ctx.components[listIdx];
        const listClass = list?.constructor;
        if (
            listClass?.entriesHaveListDimensions === undefined ||
            !list.state.entryNumDimensions
        ) {
            return false;
        }
        const entryNumDimensions = await list.stateValues.entryNumDimensions;
        const listNumDimensions = await list.stateValues.numDimensions;
        let firstOffender;
        let decided = false;
        for (const [ind, entry] of entries.entries()) {
            const numDimensions = entryNumDimensions[ind];
            if (
                !(entry instanceof me.class) ||
                !Number.isFinite(numDimensions)
            ) {
                continue;
            }
            const coordinates = coordinatesValue(coordinatesValueOf(entry));
            const keeps = listClass.entriesHaveListDimensions
                ? entryEditKeepsOwnDimension(
                      coordinates,
                      numDimensions,
                      listNumDimensions,
                  )
                : numCoordinatesOf(coordinates) === numDimensions;
            if (keeps) {
                continue;
            }
            const offender = {
                entry: ind + 1,
                numDimensions,
                numEntries: numCoordinatesOf(coordinates),
            };
            if (
                await this.dimensionDecided({
                    ctx,
                    targetDimensionCanChange: () =>
                        entryDimensionCanChange({ list, ind, ctx }),
                })
            ) {
                // the DoenetML decides this one's refusal: a warning,
                // naming it, whatever the others depend on
                firstOffender = offender;
                decided = true;
                break;
            }
            firstOffender ??= offender;
        }
        if (firstOffender === undefined) {
            return false;
        }
        const referenceText = this.coreFunctions.doenetMLStringForReference(
            await this.stateValues.targetOriginalPath,
        );
        this.coreFunctions.addDiagnostic(
            codedDiagnostic({
                type: levelFromSource(decided),
                code: "doenet-w0223",
                args: {
                    count: 0,
                    maxNumber: 0,
                    sources: [],
                    reason: "entryDimension",
                    ...firstOffender,
                    reference: referenceText ? `$${referenceText}` : "",
                },
                position: this.position,
                sourceDoc: this.sourceDoc,
            }),
        );
        return true;
    }

    /**
     * Whether the DoenetML decides a refusal of a write of another dimension
     * (DIAG-2, #2775): both the dimension of what is written to (asked by
     * `targetDimensionCanChange`, with `ctx` a `dimensionChangeContext`)
     * and that of `newValue` are decided by it, not by a value that can
     * change. A point or vector a reader drags or writes to keeps its
     * dimension, so `newValue="$P"`, `<point coords="$P"/>`,
     * `<point extend="$P"/>` and `<vector displacement="$V"/>` are decided;
     * `coords="$mi"` with `mi` an input, or a `newValue` from one, is not.
     */
    async dimensionDecided({ ctx, targetDimensionCanChange }) {
        return (
            partsDecidedByDoenetML({
                component: this,
                attributeNames: ["newValue"],
                ctx,
            }) && !(await targetDimensionCanChange())
        );
    }

    /**
     * Whether writing `value` to `stateVariable` of `target` would give a
     * point, vector or other graphical object another dimension, adding a
     * diagnostic that says why when it would (`doenet-w0223`; ACT-2a: an
     * update that can't be applied is reported, never silent). An edit
     * doesn't change an object's dimension (INT-1, D85 item 6); the write
     * would snap back, as a bound input does. The variable is the object's
     * coordinates when it is a location (`isLocation`) that holds as many
     * coordinates as the object has dimensions: the object's own (`$P`,
     * `$V.tail`), or one of its points (`$poly.vertices[2]`,
     * `$l.points[1]`, `$pl[2]`, whose dimension is its own, unless the
     * list's entries share the list's, as a `<vectorList>`'s do); one
     * coordinate (`$P.x`) is not. It is a
     * warning when the DoenetML decides both dimensions, the target's and
     * `newValue`'s, and an info when either depends on a value that can
     * change (`dimensionDecided`, DIAG-2).
     */
    async dimensionRefusal({ target, stateVariable, value }) {
        if (!(value instanceof me.class)) {
            return false;
        }
        const ctx = this.coreFunctions.changeContext();
        const component = ctx.components[target.componentIdx];
        const name =
            component?.stateVarAliases?.[stateVariable] ?? stateVariable;
        const location = locationVariableOf(component, name);
        if (location === null || !component.state.numDimensions) {
            return false;
        }
        const current = target.stateValues[stateVariable];
        let currentCount = null;
        if (Array.isArray(current)) {
            currentCount = current.length;
        } else if (current instanceof me.class) {
            currentCount = numCoordinatesOf(current);
        }
        // an entry of a list of points has its own dimension (D53 item 1)
        let list = component;
        let entryVariable = name;
        let listClass = component.constructor;
        // so do the tail and head of an entry of a vector list
        // (`$vl[1].tail`, `$vl[1].head`)
        let listEntry =
            listClass.entriesHaveListDimensions !== undefined &&
            (component.state[name].arrayStateVariable ===
                listClass.listValuesArrayName ||
                (listClass.entriesHaveListDimensions &&
                    (component.state[name].arrayStateVariable ===
                        "entryTails" ||
                        location !== name)));
        if (!listEntry) {
            // a vector shadowing an entry of a vector list
            // (`<vector extend="$vl[1]"/>`) is written as the entry is
            const shadowed = await shadowedVectorListEntry(
                component,
                name,
                ctx.components,
            );
            if (shadowed) {
                ({ list, entryVariable } = shadowed);
                listClass = list.constructor;
                listEntry = true;
            }
        }
        const numEntries = numCoordinatesOf(value);
        let numDimensions;
        if (listEntry && listClass.entriesHaveListDimensions) {
            // an entry of a vector list shows the list's dimension; the
            // `<vector>` or text it comes from keeps its own, and is
            // written either (`entryEditKeepsOwnDimension`)
            numDimensions = await list.stateValues.numDimensions;
            const arrayKey = (await list.state[entryVariable].arrayKeys)?.[0];
            const endpoints = (await list.stateValues.entryChildEndpoints)?.[
                arrayKey
            ];
            // its source's: for an entry of a list a `<collect>` collects,
            // that entry's, not the list's its tail is shown with
            const entryOwnNumDimensions = (
                await list.stateValues.entryNumDimensions
            )?.[arrayKey];
            const ownNumDimensions = Number.isFinite(entryOwnNumDimensions)
                ? entryOwnNumDimensions
                : endpoints
                  ? coordinatesOf(endpoints.tail).length
                  : undefined;
            if (
                Number.isFinite(ownNumDimensions) &&
                currentCount === numDimensions
            ) {
                if (
                    entryEditKeepsOwnDimension(
                        coordinatesValue(value),
                        ownNumDimensions,
                        numDimensions,
                    )
                ) {
                    return false;
                }
                numDimensions = currentCount = ownNumDimensions;
            }
        } else {
            numDimensions = listEntry
                ? currentCount
                : await component.stateValues.numDimensions;
        }
        if (currentCount !== numDimensions || numEntries === numDimensions) {
            return false;
        }
        const dimensionCtx = dimensionChangeContext(ctx);
        const decided = await this.dimensionDecided({
            ctx: dimensionCtx,
            targetDimensionCanChange: async () =>
                canChange(component, dimensionCtx),
        });
        const referenceText = this.coreFunctions.doenetMLStringForReference(
            await this.stateValues.targetOriginalPath,
        );
        this.coreFunctions.addDiagnostic(
            codedDiagnostic({
                type: levelFromSource(decided),
                code: "doenet-w0223",
                args: {
                    count: 0,
                    entry: 0,
                    maxNumber: 0,
                    sources: [],
                    reason: "dimension",
                    numDimensions,
                    numEntries,
                    reference: referenceText ? `$${referenceText}` : "",
                },
                position: this.position,
                sourceDoc: this.sourceDoc,
            }),
        );
        return true;
    }

    /**
     * Report that `target`, with an index in the path after it, has no entry
     * there now (`doenet-w0043`; ACT-2a: an update that can't be applied is
     * reported, never silent): any entry of an empty list, `$l[3]` of a list
     * of two, `$P.xs[3]` of a point in the plane. Raised when the update
     * runs, as `doenet-w0223` is. An info when the target or the index can
     * change (DIAG-2): a reader's write counts (`canChange` through a
     * reference), so any target a reader can write to (a list an
     * `<updateValue>` sets as a whole, or this one's own target), or
     * `$l[$i]` with `i` an input. A warning when neither can, as a fixed
     * target.
     */
    async reportIndexPastEnd(target) {
        const ctx = this.coreFunctions.changeContext();
        const decided =
            !canChange(ctx.components[target.componentIdx], ctx, true) &&
            !pathHasIndexThatCanChange(
                await this.stateValues.targetOriginalPath,
                ctx,
            );
        this.coreFunctions.addDiagnostic(
            codedDiagnostic({
                type: levelFromSource(decided),
                code: "doenet-w0043",
                args: { source: "updateValue" },
                position: this.position,
                sourceDoc: this.sourceDoc,
            }),
        );
    }

    async updateValueIfTriggerNewlyTrue({
        stateValues,
        previousValues,
        actionId,
    }) {
        // Note: explicitly test if previous value is false
        // so don't trigger on initialization when it is undefined
        if (
            (await stateValues.triggerWhen) &&
            previousValues.triggerWhen === false &&
            !(await this.stateValues.insideTriggerSet)
        ) {
            return await this.updateValue({
                actionId,
                skipRendererUpdate: true,
            });
        }
    }

    async moveButton({
        x,
        y,
        z,
        transient,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        return await moveGraphicalObjectWithAnchorAction({
            x,
            y,
            z,
            transient,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            componentIdx: this.componentIdx,
            component: this,
            componentType: this.componentType,
            coreFunctions: this.coreFunctions,
        });
    }
}

/**
 * Whether `target`, with `unresolvedPath` after it, is a list itself, which
 * an `<updateValue>` sets as a whole (D85 item 1): a list component with
 * nothing after it. `$l[2]` is one entry, and `$l.x` the list's own property
 * (COLL-2).
 */
function isWholeList(target, unresolvedPath, componentInfoObjects) {
    return (
        !pathOfTarget(target, unresolvedPath) &&
        componentInfoObjects.allComponentClasses[target.componentType]
            ?.listEntryComponentType !== undefined
    );
}

/** The reasons a list refuses a write because something is fixed. */
const FIXED_REASONS = new Set(["fixed", "contentFixed", "entryFixed"]);

/**
 * Whether the `fixed` or `fixLocation` that makes `list` refuse a write as a
 * whole (D85) for `reason` can change (`fixed="$bi"`), so the refusal is
 * decided by a value, not the DoenetML (DIAG-2). It reads where a component
 * takes the attribute from (`contextAttribute.js`): its own, where it writes
 * one, decides; otherwise what it sits in or stands for (its parent, the
 * composite that made it, what it adapts, copies or references, the list it
 * extends), in turn. Only what fixes it now counts. For `fixed`, that is the
 * list's own `fixed`; for `contentFixed` and `entryFixed`, that of the
 * components in it, whose entries come from them (and their `fixLocation`,
 * for a list of points or vectors). It errs toward can change: any of those
 * that is fixed now by a value counts, whether or not it is the one that
 * refuses.
 */
async function fixedCanChange({ list, reason, ctx }) {
    const attributeNames =
        reason === "entryFixed" && !list.constructor.listEntriesHaveSources
            ? ["fixed", "fixLocation"]
            : ["fixed"];
    for (const name of attributeNames) {
        const seen = new Set();
        // what fixes `component` now, it included
        async function fixedByCanChange(component) {
            if (
                typeof component !== "object" ||
                component === null ||
                seen.has(component.componentIdx)
            ) {
                return false;
            }
            seen.add(component.componentIdx);
            if ((await component.stateValues[name]) === false) {
                return false;
            }
            if (component.attributes?.[name] !== undefined) {
                return !partsDecidedByDoenetML({
                    component,
                    attributeNames: [name],
                    ctx,
                });
            }
            for (const idx of [
                component.ancestors?.[0]?.componentIdx,
                component.replacementOf?.componentIdx,
                component.adaptedFrom?.componentIdx,
                component.shadows?.componentIdx,
                component.refResolution?.nodeIdx,
                component.doenetAttributes?.extendsList,
            ]) {
                if (
                    typeof idx === "number" &&
                    (await fixedByCanChange(ctx.components[idx]))
                ) {
                    return true;
                }
            }
            return false;
        }
        // the components in `component`, it included
        async function inCanChange(component) {
            if (typeof component !== "object" || component === null) {
                return false;
            }
            if (await fixedByCanChange(component)) {
                return true;
            }
            for (const child of [
                ...(component.activeChildren ?? []),
                ...(Array.isArray(component.replacements)
                    ? component.replacements
                    : []),
            ]) {
                if (await inCanChange(child)) {
                    return true;
                }
            }
            return false;
        }
        if (
            reason === "fixed"
                ? await fixedByCanChange(list)
                : await inCanChange(list)
        ) {
            return true;
        }
    }
    return false;
}

/**
 * The vector that the `displacement` attribute of `vector` is, taken whole
 * (`valueIsOneVector`: `$vl[1]`, `$V`), the one it was adapted from; `null`
 * when it is not one vector.
 */
async function vectorOfDisplacementAttribute(vector, components) {
    let math =
        components[vector.attributes?.displacement?.component?.componentIdx];
    if (!math || (await math.stateValues.valueIsOneVector) !== true) {
        return null;
    }
    while (math && !math.adaptedFrom) {
        const children = (math.activeChildren ?? []).filter(
            (child) => typeof child === "object",
        );
        math =
            children.length === 1 ? components[children[0].componentIdx] : null;
    }
    return math ? components[math.adaptedFrom.componentIdx] : null;
}

/**
 * `value`, written to `stateVariable` of `component`, with vector
 * arithmetic (`$P+(1,1)`, `2(3,4)`, written with no `simplify`) replaced by
 * the coordinates it evaluates to where the variable is a location
 * (`locationVariableOf`: a point's or vector's coordinates, one of a
 * polygon's vertices, the head of an entry of a vector list), as the
 * object's own coordinates are counted (#2775). Otherwise vector arithmetic
 * would be counted, and written, as one coordinate. A list written as a
 * whole needs nothing: `newValue` is built as a list of points or vectors,
 * whose entries are the coordinates they evaluate to.
 */
function coordinatesValueOfWrite({ component, stateVariable, value }) {
    const name = component?.stateVarAliases?.[stateVariable] ?? stateVariable;
    return value instanceof me.class &&
        locationVariableOf(component, name) !== null
        ? coordinatesValueOf(value)
        : value;
}

/**
 * The location (`isLocation`) that `name` of `component` writes: `name`
 * itself, or, for an entry of an array made for a property of a list's
 * entries (`__listEntry_head_1` of `$vl[1].head`,
 * `listEntryPropertyArrays.ts`), the list's variable for that property
 * (`entryHeads`) when it is one. `null` when it writes none.
 */
function locationVariableOf(component, name) {
    const stateVarObj = component?.state?.[name];
    if (stateVarObj?.isLocation) {
        return name;
    }
    const arrayName = stateVarObj?.arrayStateVariable;
    if (arrayName?.startsWith(LIST_ENTRY_ARRAY_PREFIX)) {
        const listVariable =
            component.constructor.listEntryStateVariables?.[
                arrayName.slice(LIST_ENTRY_ARRAY_PREFIX.length)
            ];
        if (component.state[listVariable]?.isLocation) {
            return listVariable;
        }
    }
    return null;
}

/**
 * Whether the dimension of entry `ind` of `list`, a list whose entries come
 * from elsewhere, can change, for the level of a write refused for giving
 * it another one (DIAG-2), with `ctx` a `dimensionChangeContext`: a point a
 * reader drags keeps its dimension, so `$P` written with a literal is
 * decided, and `$Pmi` (`coords="$mi"`, an input) is not. Each entry is
 * written through its source (D85
 * item 3), so the refusal is the one a write to that source alone gives
 * (`dimensionRefusal`), and is asked of it as it is written: `$P` in
 * `<pointList>$P $Q</pointList>` is asked what `target="$P"` asks of `P`,
 * and `$vl[1]` what `target="$vl[1]"` asks of `vl`.
 * An entry written in the list (`(3,4)` of `$P (3,4)`) is the author's, and
 * an entry of a list among the children (`$pl0`) asks that list, as
 * `target="$pl0[1]"` does.
 */
async function entryDimensionCanChange({ list, ind, ctx }) {
    const child = (await list.stateValues.entryChildren)?.[ind];
    if (!child) {
        return false;
    }
    let source = ctx.components[child.componentIdx];
    if (!source) {
        return canChange(list, ctx);
    }
    // a point a list made of a math (`$P.coords`) is that math
    while (ctx.components[source.adaptedFrom?.componentIdx]) {
        source = ctx.components[source.adaptedFrom.componentIdx];
    }
    // the component a reference (`$P`, `$vl[1]`, `$P.coords`) names, as
    // it is written, as `target` is resolved to it
    const named =
        ctx.components[source.replacementOf?.componentIdx]?.componentType ===
            "_copy" && ctx.components[source.shadows?.componentIdx];
    return canChange(named || source, ctx);
}

/**
 * The entry of a vector list (`entriesHaveListDimensions`) whose value the
 * displacement (`name`) of the vector `component` is, through copies
 * (`<vector extend="$vl[1]"/>`, a copy of that) and a displacement that is
 * the entry written whole (`<vector displacement="$vl[1]"/>`,
 * `<vector>$vl[1]</vector>`, #2775): `{ list, entryVariable }`, or `null`
 * when the displacement is not the entry's.
 */
async function shadowedVectorListEntry(component, name, components) {
    if (name !== "displacement" && name !== "displacementCoords") {
        return null;
    }
    let vector = component;
    while (vector?.state?.displacementShadow) {
        if (!(await vector.stateValues.basedOnDisplacement)) {
            return null;
        }
        const source = await vector.stateValues.sourceOfDisplacement;
        if (source === "displacementAttr") {
            // the vector its displacement is, written whole
            vector = await vectorOfDisplacementAttribute(vector, components);
            continue;
        }
        if (source !== null || !vector.shadows) {
            return null;
        }
        const next = components[vector.shadows.componentIdx];
        const entryVariable = vector.shadows.propVariable;
        if (entryVariable === undefined) {
            vector = next;
            continue;
        }
        const listClass = next?.constructor;
        if (
            listClass?.entriesHaveListDimensions &&
            next.state[entryVariable]?.arrayStateVariable ===
                listClass.listValuesArrayName
        ) {
            return { list: next, entryVariable };
        }
        return null;
    }
    return null;
}
