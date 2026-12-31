/**
 * Dependency subclasses that follow the shadow / source-composite chain:
 * the original composite a component was extended from, the shadow
 * source it copies, primary-shadow links, and unlinked-copy sources.
 */

import { Dependency } from "./Dependency";
import { isReferenceShadow } from "../../utils/referenceShadow";

export class SourceCompositeStateVariableDependency extends Dependency {
    static dependencyType = "sourceCompositeStateVariable";

    setUpParameters() {
        if (this.definition.replacementIdx != undefined) {
            this.replacementIdx = this.definition.replacementIdx;
            this.specifiedComponentName = this.replacementIdx;
        } else {
            this.replacementIdx = this.upstreamComponentIdx;
        }

        if (!this.definition.variableName) {
            throw Error(
                `Invalid state variable ${this.representativeStateVariable} of ${this.upstreamComponentIdx}, dependency ${this.dependencyName}: must have a variableName`,
            );
        } else {
            this.originalDownstreamVariableNames = [
                this.definition.variableName,
            ];
        }

        if (this.definition.compositeComponentType) {
            this.compositeComponentType =
                this.definition.compositeComponentType;
        }

        // If `skipCopies` is set, then if the sourceComposite is a `_copy`,
        // instead use the component that the source composite extends.
        // If that component is not a composite, then don't return anything.
        if (this.definition.skipCopies) {
            this.skipCopies = this.definition.skipCopies;
        }

        // If `throughCopies` is set, then if the sourceComposite is a
        // `_copy`, instead use the composite that copy is a replacement of,
        // if any: a reference stands where it is written, in the container
        // around it (a `<group>`).
        if (this.definition.throughCopies) {
            this.throughCopies = this.definition.throughCopies;
        }

        this.returnSingleVariableValue = true;

        // for source composite state variable
        // always make variables optional so that don't get error
        // depending on source composite (which a component can't control)
        this.variablesOptional = true;
    }

    async determineDownstreamComponents() {
        let replacement =
            this.dependencyHandler._components[this.replacementIdx];

        if (!replacement) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.replacementIdx
                ];
            if (!dependenciesMissingComponent) {
                dependenciesMissingComponent =
                    this.dependencyHandler.updateTriggers.dependenciesMissingComponentBySpecifiedName[
                        this.replacementIdx
                    ] = [];
            }
            if (!dependenciesMissingComponent.includes(this)) {
                dependenciesMissingComponent.push(this);
            }

            for (let varName of this.upstreamVariableNames) {
                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.replacementIdx,
                    blockerType: "componentIdentity",
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "recalculateDownstreamComponents",
                    stateVariableBlocked: varName,
                    dependencyBlocked: this.dependencyName,
                });

                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.upstreamComponentIdx,
                    blockerType: "recalculateDownstreamComponents",
                    blockerStateVariable: varName,
                    blockerDependency: this.dependencyName,
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "stateVariable",
                    stateVariableBlocked: varName,
                });
            }

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (!replacement.replacementOf) {
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        let sourceComposite = replacement.replacementOf;

        if (this.compositeComponentType) {
            while (
                !this.dependencyHandler.componentInfoObjects.isInheritedComponentType(
                    {
                        inheritedComponentType: sourceComposite.componentType,
                        baseComponentType: this.compositeComponentType,
                    },
                )
            ) {
                if (sourceComposite.replacementOf) {
                    sourceComposite = sourceComposite.replacementOf;
                } else {
                    return {
                        success: true,
                        downstreamComponentIndices: [],
                        downstreamComponentTypes: [],
                    };
                }
            }
        } else if (this.throughCopies) {
            while (sourceComposite.componentType === "_copy") {
                if (!sourceComposite.replacementOf) {
                    return {
                        success: true,
                        downstreamComponentIndices: [],
                        downstreamComponentTypes: [],
                    };
                }
                sourceComposite = sourceComposite.replacementOf;
            }
        } else if (this.skipCopies) {
            while (sourceComposite.componentType === "_copy") {
                const extendedComponent =
                    await sourceComposite.stateValues.extendedComponent;
                if (
                    extendedComponent &&
                    this.dependencyHandler.componentInfoObjects.isCompositeComponent(
                        { componentType: extendedComponent.componentType },
                    )
                ) {
                    sourceComposite =
                        this.dependencyHandler.components[
                            extendedComponent.componentIdx
                        ];
                } else {
                    return {
                        success: true,
                        downstreamComponentIndices: [],
                        downstreamComponentTypes: [],
                    };
                }
            }
        }

        return {
            success: true,
            downstreamComponentIndices: [sourceComposite.componentIdx],
            downstreamComponentTypes: [sourceComposite.componentType],
        };
    }

    deleteFromUpdateTriggers() {
        if (this.specifiedComponentName) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.specifiedComponentName
                ];
            if (dependenciesMissingComponent) {
                let ind = dependenciesMissingComponent.indexOf(this);
                if (ind !== -1) {
                    dependenciesMissingComponent.splice(ind, 1);
                }
            }
        }
    }
}

export class SourceCompositeIdentityDependency extends Dependency {
    static dependencyType = "sourceCompositeIdentity";

    setUpParameters() {
        if (this.definition.replacementIdx != undefined) {
            this.replacementIdx = this.definition.replacementIdx;
            this.specifiedComponentName = this.replacementIdx;
        } else {
            this.replacementIdx = this.upstreamComponentIdx;
        }

        this.returnSingleComponent = true;
    }

    async determineDownstreamComponents() {
        let replacement =
            this.dependencyHandler._components[this.replacementIdx];

        if (!replacement) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.replacementIdx
                ];
            if (!dependenciesMissingComponent) {
                dependenciesMissingComponent =
                    this.dependencyHandler.updateTriggers.dependenciesMissingComponentBySpecifiedName[
                        this.replacementIdx
                    ] = [];
            }
            if (!dependenciesMissingComponent.includes(this)) {
                dependenciesMissingComponent.push(this);
            }

            for (let varName of this.upstreamVariableNames) {
                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.replacementIdx,
                    blockerType: "componentIdentity",
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "recalculateDownstreamComponents",
                    stateVariableBlocked: varName,
                    dependencyBlocked: this.dependencyName,
                });

                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.upstreamComponentIdx,
                    blockerType: "recalculateDownstreamComponents",
                    blockerStateVariable: varName,
                    blockerDependency: this.dependencyName,
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "stateVariable",
                    stateVariableBlocked: varName,
                });
            }

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (!replacement.replacementOf) {
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        let sourceComposite = replacement.replacementOf;

        return {
            success: true,
            downstreamComponentIndices: [sourceComposite.componentIdx],
            downstreamComponentTypes: [sourceComposite.componentType],
        };
    }

    deleteFromUpdateTriggers() {
        if (this.specifiedComponentName) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.specifiedComponentName
                ];
            if (dependenciesMissingComponent) {
                let ind = dependenciesMissingComponent.indexOf(this);
                if (ind !== -1) {
                    dependenciesMissingComponent.splice(ind, 1);
                }
            }
        }
    }
}

export class ShadowSourceStateVariableDependency extends Dependency {
    static dependencyType = "shadowSourceStateVariable";

    setUpParameters() {
        if (this.definition.componentIdx != undefined) {
            this.componentIdx = this.definition.componentIdx;
            this.specifiedComponentName = this.componentIdx;
        } else {
            this.componentIdx = this.upstreamComponentIdx;
        }

        if (!this.definition.variableName) {
            throw Error(
                `Invalid state variable ${this.representativeStateVariable} of ${this.upstreamComponentIdx}, dependency ${this.dependencyName}: must have a variableName`,
            );
        } else {
            this.originalDownstreamVariableNames = [
                this.definition.variableName,
            ];
        }

        // If `onlyBareReferences` is set, only follow a shadow created by a
        // bare reference such as `$t`, not one created via `extend`/`copy`.
        // This matches which shadows `triggerChainedActions` follows.
        this.onlyBareReferences = this.definition.onlyBareReferences || false;

        // If `contextVariableOfProp` is set, a shadow of a prop reads the
        // variable the prop names for `variableName` in its
        // `shadowingInstructions.contextVariables` in place of
        // `variableName`: an entry of a list reads the list's
        // `entriesFixed` for `fixed` (`utils/contextAttribute.js`).
        this.contextVariableOfProp =
            this.definition.contextVariableOfProp || false;
        this.variableName = this.definition.variableName;

        // If `throughCopiedComponents` is set, the shadow source of a
        // component inside a copied one (`isReferenceShadow` false) is
        // passed through, as are any such components it shadows in turn, to
        // what the first one that is a reference (or a prop) is a
        // reference to; nothing when none is.
        this.throughCopiedComponents =
            this.definition.throughCopiedComponents || false;

        this.returnSingleVariableValue = true;

        // for shadow source
        // always make variables optional so that don't get error
        // depending on shadow source (which a component can't control)
        this.variablesOptional = true;
    }

    async determineDownstreamComponents() {
        let component = this.dependencyHandler._components[this.componentIdx];

        if (!component) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.componentIdx
                ];
            if (!dependenciesMissingComponent) {
                dependenciesMissingComponent =
                    this.dependencyHandler.updateTriggers.dependenciesMissingComponentBySpecifiedName[
                        this.componentIdx
                    ] = [];
            }
            if (!dependenciesMissingComponent.includes(this)) {
                dependenciesMissingComponent.push(this);
            }

            for (let varName of this.upstreamVariableNames) {
                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.componentIdx,
                    blockerType: "componentIdentity",
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "recalculateDownstreamComponents",
                    stateVariableBlocked: varName,
                    dependencyBlocked: this.dependencyName,
                });

                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.upstreamComponentIdx,
                    blockerType: "recalculateDownstreamComponents",
                    blockerStateVariable: varName,
                    blockerDependency: this.dependencyName,
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "stateVariable",
                    stateVariableBlocked: varName,
                });
            }

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (!component.shadows) {
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (this.onlyBareReferences) {
            const compositeIdx = component.shadows.compositeIdx;
            const composite =
                compositeIdx === undefined
                    ? undefined
                    : this.dependencyHandler._components[compositeIdx];
            if (composite?.attributes._createComponentOfType != null) {
                return {
                    success: true,
                    downstreamComponentIndices: [],
                    downstreamComponentTypes: [],
                };
            }
        }

        let shadowSourceComponentIdx = component.shadows.componentIdx;
        let shadowSource =
            this.dependencyHandler._components[shadowSourceComponentIdx];
        let shadowing = component;

        if (this.throughCopiedComponents) {
            while (
                shadowSource?.shadows &&
                shadowSource.shadows.propVariable === undefined &&
                !isReferenceShadow(shadowSource)
            ) {
                shadowSource =
                    this.dependencyHandler._components[
                        shadowSource.shadows.componentIdx
                    ];
            }
            if (
                !shadowSource?.shadows ||
                shadowSource.shadows.propVariable === this.variableName
            ) {
                return {
                    success: true,
                    downstreamComponentIndices: [],
                    downstreamComponentTypes: [],
                };
            }
            shadowing = shadowSource;
            shadowSource =
                this.dependencyHandler._components[
                    shadowSource.shadows.componentIdx
                ];
        }

        if (!shadowSource) {
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (this.contextVariableOfProp) {
            const propVariable = shadowing.shadows?.propVariable;
            const contextVariable =
                propVariable === undefined
                    ? undefined
                    : shadowSource.state[propVariable]?.shadowingInstructions
                          ?.contextVariables?.[this.variableName];
            this.originalDownstreamVariableNames = [
                contextVariable ?? this.variableName,
            ];
        }

        return {
            success: true,
            downstreamComponentIndices: [shadowSource.componentIdx],
            downstreamComponentTypes: [shadowSource.componentType],
        };
    }

    deleteFromUpdateTriggers() {
        if (this.specifiedComponentName) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.specifiedComponentName
                ];
            if (dependenciesMissingComponent) {
                let ind = dependenciesMissingComponent.indexOf(this);
                if (ind !== -1) {
                    dependenciesMissingComponent.splice(ind, 1);
                }
            }
        }
    }
}

export class ShadowSourceDependency extends Dependency {
    static dependencyType = "shadowSource";

    setUpParameters() {
        if (this.definition.componentIdx != undefined) {
            this.componentIdx = this.definition.componentIdx;
            this.specifiedComponentName = this.componentIdx;
        } else {
            this.componentIdx = this.upstreamComponentIdx;
        }

        if (this.definition.variableNames) {
            if (!Array.isArray(this.definition.variableNames)) {
                throw Error(
                    `Invalid state variable ${this.representativeStateVariable} of ${this.upstreamComponentIdx}, dependency ${this.dependencyName}: variableNames must be an array`,
                );
            }
            this.originalDownstreamVariableNames =
                this.definition.variableNames;
        } else {
            this.originalDownstreamVariableNames = [];
        }

        this.returnSingleComponent = true;

        // for shadow source
        // always make variables optional so that don't get error
        // depending on shadow source (which a component can't control)
        this.variablesOptional = true;

        this.givePropVariableValue = this.definition.givePropVariableValue;
    }

    async determineDownstreamComponents() {
        let component = this.dependencyHandler._components[this.componentIdx];

        if (!component) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.componentIdx
                ];
            if (!dependenciesMissingComponent) {
                dependenciesMissingComponent =
                    this.dependencyHandler.updateTriggers.dependenciesMissingComponentBySpecifiedName[
                        this.componentIdx
                    ] = [];
            }
            if (!dependenciesMissingComponent.includes(this)) {
                dependenciesMissingComponent.push(this);
            }

            for (let varName of this.upstreamVariableNames) {
                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.componentIdx,
                    blockerType: "componentIdentity",
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "recalculateDownstreamComponents",
                    stateVariableBlocked: varName,
                    dependencyBlocked: this.dependencyName,
                });

                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.upstreamComponentIdx,
                    blockerType: "recalculateDownstreamComponents",
                    blockerStateVariable: varName,
                    blockerDependency: this.dependencyName,
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "stateVariable",
                    stateVariableBlocked: varName,
                });
            }

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (!component.shadows) {
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (
            component.shadows.propVariable &&
            !component.shadows.fromImplicitProp
        ) {
            if (!this.givePropVariableValue) {
                // If `givePropVariableValue` not specified,
                // only get sources that are shadowed without propVariable
                // unless from implicit prop
                return {
                    success: true,
                    downstreamComponentIndices: [],
                    downstreamComponentTypes: [],
                };
            } else {
                // if `givePropVariableValue` is specified,
                // then add prop variable to variable names
                if (
                    !this.originalDownstreamVariableNames.includes(
                        component.shadows.propVariable,
                    )
                ) {
                    // on re-determination the list is interned (frozen,
                    // shared) — copy before appending
                    if (Object.isFrozen(this.originalDownstreamVariableNames)) {
                        this.originalDownstreamVariableNames = [
                            ...this.originalDownstreamVariableNames,
                        ];
                    }
                    this.originalDownstreamVariableNames.push(
                        component.shadows.propVariable,
                    );
                }
            }
        }

        let shadowSourceComponentIdx = component.shadows.componentIdx;
        let shadowSource =
            this.dependencyHandler._components[shadowSourceComponentIdx];

        if (!shadowSource) {
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        return {
            success: true,
            downstreamComponentIndices: [shadowSource.componentIdx],
            downstreamComponentTypes: [shadowSource.componentType],
        };
    }

    deleteFromUpdateTriggers() {
        if (this.specifiedComponentName) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.specifiedComponentName
                ];
            if (dependenciesMissingComponent) {
                let ind = dependenciesMissingComponent.indexOf(this);
                if (ind !== -1) {
                    dependenciesMissingComponent.splice(ind, 1);
                }
            }
        }
    }
}

export class UnlinkedCopySourceDependency extends Dependency {
    static dependencyType = "unlinkedCopySource";

    setUpParameters() {
        if (this.definition.componentIdx != undefined) {
            this.componentIdx = this.definition.componentIdx;
            this.specifiedComponentName = this.componentIdx;
        } else {
            this.componentIdx = this.upstreamComponentIdx;
        }

        if (this.definition.variableNames) {
            if (!Array.isArray(this.definition.variableNames)) {
                throw Error(
                    `Invalid state variable ${this.representativeStateVariable} of ${this.upstreamComponentIdx}, dependency ${this.dependencyName}: variableNames must be an array`,
                );
            }
            this.originalDownstreamVariableNames =
                this.definition.variableNames;
        } else {
            this.originalDownstreamVariableNames = [];
        }

        this.returnSingleComponent = true;

        // for shadow source
        // always make variables optional so that don't get error
        // depending on shadow source (which a component can't control)
        this.variablesOptional = true;
    }

    async determineDownstreamComponents() {
        let component = this.dependencyHandler._components[this.componentIdx];

        if (!component) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.componentIdx
                ];
            if (!dependenciesMissingComponent) {
                dependenciesMissingComponent =
                    this.dependencyHandler.updateTriggers.dependenciesMissingComponentBySpecifiedName[
                        this.componentIdx
                    ] = [];
            }
            if (!dependenciesMissingComponent.includes(this)) {
                dependenciesMissingComponent.push(this);
            }

            for (let varName of this.upstreamVariableNames) {
                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.componentIdx,
                    blockerType: "componentIdentity",
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "recalculateDownstreamComponents",
                    stateVariableBlocked: varName,
                    dependencyBlocked: this.dependencyName,
                });

                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.upstreamComponentIdx,
                    blockerType: "recalculateDownstreamComponents",
                    blockerStateVariable: varName,
                    blockerDependency: this.dependencyName,
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "stateVariable",
                    stateVariableBlocked: varName,
                });
            }

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        if (!component.unlinkedCopySource) {
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        let unlinkedCopySourceComponentIdx = component.unlinkedCopySource;
        let unlinkedCopySource =
            this.dependencyHandler._components[unlinkedCopySourceComponentIdx];

        if (!unlinkedCopySource) {
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        return {
            success: true,
            downstreamComponentIndices: [unlinkedCopySource.componentIdx],
            downstreamComponentTypes: [unlinkedCopySource.componentType],
        };
    }

    deleteFromUpdateTriggers() {
        if (this.specifiedComponentName) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.specifiedComponentName
                ];
            if (dependenciesMissingComponent) {
                let ind = dependenciesMissingComponent.indexOf(this);
                if (ind !== -1) {
                    dependenciesMissingComponent.splice(ind, 1);
                }
            }
        }
    }
}

/**
 * Returns the shadow-source info for the specified component:
 * `{ componentIdx, propVariable }` from `component.shadows`, or `null` if
 * the component is not a shadow. `shadows` is set once at construction time
 * and never changes, so this dependency does not track any downstream
 * component changes — it simply reads the static metadata.
 *
 * A value reference (`_ref`) shadows nothing but reads one variable of its
 * referent, which is what this dependency is asked about; for one, the
 * value is that referent and variable, read from the reference's
 * `referentInfo` state variable and tracked like any other.
 */
export class ShadowInfoDependency extends Dependency {
    static dependencyType = "shadowInfo";

    setUpParameters() {
        if (this.definition.componentIdx != undefined) {
            this.componentIdx = this.definition.componentIdx;
        } else {
            this.componentIdx = this.upstreamComponentIdx;
        }
        this.originalDownstreamVariableNames = [];
        this.returnSingleComponent = true;
    }

    isValueReference(component: any) {
        return Boolean(component && "referentInfo" in component.state);
    }

    async determineDownstreamComponents() {
        const component = this.dependencyHandler._components[this.componentIdx];
        if (this.isValueReference(component)) {
            this.originalDownstreamVariableNames = ["referentInfo"];
            return {
                success: true,
                downstreamComponentIndices: [this.componentIdx],
                downstreamComponentTypes: [component.componentType],
            };
        }
        this.originalDownstreamVariableNames = [];
        return {
            success: true,
            downstreamComponentIndices: [],
            downstreamComponentTypes: [],
        };
    }

    async getValue(args?: any) {
        const component = this.dependencyHandler._components[this.componentIdx];
        if (this.isValueReference(component)) {
            const result = await super.getValue(args);
            const referentInfo = result.value?.stateValues?.referentInfo;
            result.value = referentInfo
                ? {
                      componentIdx: referentInfo.componentIdx,
                      propVariable: referentInfo.variableName,
                  }
                : null;
            return result;
        }
        if (!component?.shadows) {
            return { value: null, changes: {} };
        }
        return {
            value: {
                componentIdx: component.shadows.componentIdx,
                propVariable: component.shadows.propVariable ?? null,
            },
            changes: {},
        };
    }
}

export class PrimaryShadowDependency extends Dependency {
    static dependencyType = "primaryShadow";

    setUpParameters() {
        if (this.definition.componentIdx != undefined) {
            this.componentIdx = this.definition.componentIdx;
            this.specifiedComponentName = this.componentIdx;
        } else {
            this.componentIdx = this.upstreamComponentIdx;
        }

        if (this.definition.variableNames) {
            if (!Array.isArray(this.definition.variableNames)) {
                throw Error(
                    `Invalid state variable ${this.representativeStateVariable} of ${this.upstreamComponentIdx}, dependency ${this.dependencyName}: variableNames must be an array`,
                );
            }
            this.originalDownstreamVariableNames =
                this.definition.variableNames;
        } else {
            this.originalDownstreamVariableNames = [];
        }

        this.returnSingleComponent = true;

        // for primary shadow
        // always make variables optional so that don't get error
        // depending on primary shadow (which a component can't control)
        this.variablesOptional = true;
    }

    async determineDownstreamComponents() {
        let component = this.dependencyHandler._components[this.componentIdx];

        if (!component) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.componentIdx
                ];
            if (!dependenciesMissingComponent) {
                dependenciesMissingComponent =
                    this.dependencyHandler.updateTriggers.dependenciesMissingComponentBySpecifiedName[
                        this.componentIdx
                    ] = [];
            }
            if (!dependenciesMissingComponent.includes(this)) {
                dependenciesMissingComponent.push(this);
            }

            for (let varName of this.upstreamVariableNames) {
                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.componentIdx,
                    blockerType: "componentIdentity",
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "recalculateDownstreamComponents",
                    stateVariableBlocked: varName,
                    dependencyBlocked: this.dependencyName,
                });

                await this.dependencyHandler.addBlocker({
                    blockerComponentIdx: this.upstreamComponentIdx,
                    blockerType: "recalculateDownstreamComponents",
                    blockerStateVariable: varName,
                    blockerDependency: this.dependencyName,
                    componentIdxBlocked: this.upstreamComponentIdx,
                    typeBlocked: "stateVariable",
                    stateVariableBlocked: varName,
                });
            }

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        let primaryShadowDependencies =
            this.dependencyHandler.updateTriggers.primaryShadowDependencies[
                this.componentIdx
            ];
        if (!primaryShadowDependencies) {
            primaryShadowDependencies =
                this.dependencyHandler.updateTriggers.primaryShadowDependencies[
                    this.componentIdx
                ] = [];
        }
        if (!primaryShadowDependencies.includes(this)) {
            primaryShadowDependencies.push(this);
        }

        if (!component.primaryShadow) {
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        let primaryShadowComponentIdx = component.primaryShadow;
        let primaryShadow =
            this.dependencyHandler._components[primaryShadowComponentIdx];

        if (!primaryShadow) {
            return {
                success: true,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        return {
            success: true,
            downstreamComponentIndices: [primaryShadow.componentIdx],
            downstreamComponentTypes: [primaryShadow.componentType],
        };
    }

    deleteFromUpdateTriggers() {
        if (this.specifiedComponentName) {
            let dependenciesMissingComponent =
                this.dependencyHandler.updateTriggers
                    .dependenciesMissingComponentBySpecifiedName[
                    this.specifiedComponentName
                ];
            if (dependenciesMissingComponent) {
                let ind = dependenciesMissingComponent.indexOf(this);
                if (ind !== -1) {
                    dependenciesMissingComponent.splice(ind, 1);
                }
            }
        }
    }
}
