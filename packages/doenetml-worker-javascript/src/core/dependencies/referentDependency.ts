/**
 * The dependency through which a value reference (`_ref`, see
 * `components/abstract/ValueRef.js`) learns which state variable of which
 * component it reads. Part of Doenet/DoenetML#2128.
 */

import { Dependency, inErrorAtLoad } from "./Dependency";
import { arrayEntryNamesFromPropIndex } from "../StateVariableInitializer";
import { doenetMLStringForReference } from "../../utils/sourceLocation";
import {
    changeContext,
    pathHasIndexThatCanChange,
} from "../../utils/decidedByDoenetML";
import { codedDiagnostic } from "../../utils/diagnostics";
import {
    describeReferentVariable,
    type ReferentDescription,
} from "../../utils/referentDescription";
import { listEntryPropertyPath } from "../../utils/listEntryReference";
import { ensureListEntryPropertyArray } from "../listEntryPropertyArrays";
import {
    isIndexIntoValue,
    isValueEntriesVariable,
} from "../../utils/mathVectorMatrixStateVariables";

/**
 * A dependency that resolves one part of an unresolved path on a component
 * to the name of a state variable, the way `stateVariableFromUnresolvedPath`
 * does (case, aliases, public variables only, an array entry from an index,
 * `variableForIndexAsProp` for a bare index, and `variableForImplicitProp`
 * when there is no path), and reports the variable's name and description
 * instead of its value.
 *
 * It declares no downstream variable, so it is an identity dependency on the
 * component: a change of the variable's value does not re-run it, a deletion
 * of the component does, and a component created later under the index is
 * waited for. The definition reading it can therefore determine the
 * dependencies of other state variables from its value without those being
 * re-determined on every change of the value they read.
 *
 * The value is a `ReferentDescription` (`utils/referentDescription.ts`), or
 * `null` when the component is missing, has no such variable, or the
 * variable is a whole array.
 */
export class ReferentDependency extends Dependency {
    static dependencyType = "referent";

    componentIdx!: number;
    specifiedComponentName!: number;
    referentVariable?: string;

    setUpParameters() {
        if (this.definition.componentIdx != undefined) {
            this.componentIdx = this.definition.componentIdx;
            this.specifiedComponentName = this.componentIdx;
        } else {
            this.componentIdx = this.upstreamComponentIdx;
        }

        this.originalDownstreamVariableNames = [];
    }

    async determineDownstreamComponents() {
        const component = this.dependencyHandler._components[this.componentIdx];

        if (!component) {
            await this.addBlockerUpdateTriggerForMissingComponent(
                this.componentIdx,
            );

            return {
                success: false,
                downstreamComponentIndices: [],
                downstreamComponentTypes: [],
            };
        }

        this.referentVariable = await this.findReferentVariable(component);

        return {
            success: true,
            downstreamComponentIndices: [this.componentIdx],
            downstreamComponentTypes: [component.componentType],
        };
    }

    /**
     * The name of the state variable of `component` that the dependency's
     * `unresolvedPath` (or, with none, the implicit prop) designates, or
     * `undefined` when it designates nothing readable as one value.
     */
    async findReferentVariable(component: any): Promise<string | undefined> {
        const core = this.dependencyHandler.core;
        let unresolvedPath = this.definition.unresolvedPath;

        // A property of an entry of a list component (`$l[2].text`) is read
        // from an array of the list, whose name is resolved here.
        const listEntryPath = listEntryPropertyPath({
            listClass: component.constructor,
            unresolvedPath,
            componentInfoObjects: this.dependencyHandler.componentInfoObjects,
        });
        if (listEntryPath) {
            ensureListEntryPropertyArray({
                core,
                component,
                arrayName: listEntryPath.path[0].name,
            });
            unresolvedPath = listEntryPath.path;
        }

        let name: string | undefined;
        let index: any[] = [];
        let indexAsProp = false;

        if (unresolvedPath == null) {
            name = component.constructor.variableForImplicitProp;
        } else {
            if (unresolvedPath.length !== 1) {
                // a path through a second prop is not one value
                return undefined;
            }
            ({ name, index } = unresolvedPath[0]);
            if (
                isIndexIntoValue(
                    name,
                    index,
                    component.constructor,
                    listEntryPath !== undefined,
                )
            ) {
                name = "";
            }
            if (name === "") {
                name = component.constructor.variableForIndexAsProp;
                indexAsProp = true;
            }
        }

        if (!name) {
            return undefined;
        }

        let variableName = name;
        // The entries of a math value are read by an index although they
        // are not public (`isValueEntriesVariable`), but not by name
        // (`$m.__valueEntries`).
        if (!listEntryPath && !(indexAsProp && isValueEntriesVariable(name))) {
            [variableName] = core.publicAliasSubstitutions({
                stateVariables: [name],
                componentClass: component.constructor,
            });
        }

        if (variableName.startsWith("__not_public_")) {
            return undefined;
        }

        if (index.length > 0) {
            // The reference as the author wrote it, so a failure to apply
            // the index is reported in those terms (the upstream component
            // is the reference).
            const referringComponent =
                core._components[this.upstreamComponentIdx];

            const propIndex = index.map((indexPart: any) =>
                Math.round(Number(indexPart.value[0])),
            );
            if (!propIndex.every(Number.isFinite)) {
                // An index that is not a number (`$P.xs[x]`, or `$P.xs[$i]`
                // while `i` is not one) names no property; the author is
                // told so at the reference, with the path they wrote, as
                // for a reference a copy resolves (`replacementFromProp`
                // in `Copy.js`).
                core.addDiagnostic(
                    codedDiagnostic({
                        type: "info",
                        code: "doenet-i0018",
                        args: {
                            property: doenetMLStringForReference(
                                unresolvedPath,
                                core.allDoenetMLs,
                            ),
                            component: component.componentType,
                        },
                        position: referringComponent?.position,
                        sourceDoc: referringComponent?.sourceDoc,
                    }),
                );
                return undefined;
            }

            // A tag in error at load reports that error alone (DIAGNOSTICS-2.5)
            const referenceText = inErrorAtLoad(referringComponent)
                ? undefined
                : doenetMLStringForReference(
                      referringComponent?.refResolution?.originalPath,
                      core.allDoenetMLs,
                  );

            [variableName] = await arrayEntryNamesFromPropIndex({
                core,
                stateVariables: [variableName],
                component,
                propIndex,
                reference: referenceText
                    ? {
                          text: `$${referenceText}`,
                          indexFromValue: pathHasIndexThatCanChange(
                              referringComponent?.refResolution?.originalPath,
                              changeContext(core),
                          ),
                          position: referringComponent?.position,
                          sourceDoc: referringComponent?.sourceDoc,
                      }
                    : undefined,
                watch: {
                    owner: this.upstreamComponentIdx,
                    isCurrent: () =>
                        this.readsComponent(component.componentIdx),
                },
            });
        }

        if (!component.state[variableName]) {
            if (
                !core.checkIfArrayEntry({
                    stateVariable: variableName,
                    component,
                }).isArrayEntry
            ) {
                return undefined;
            }
            await core.createFromArrayEntry({
                stateVariable: variableName,
                component,
            });
        }

        if (component.state[variableName].isArray) {
            // a whole array is not one value
            return undefined;
        }

        return variableName;
    }

    async getValue({ consumeChanges = true } = {}) {
        const changes: Record<string, any> = {};

        if (this.componentIdentitiesChanged) {
            changes.componentIdentitiesChanged = true;
            if (consumeChanges) {
                this.componentIdentitiesChanged = false;
            }
        }

        let value: ReferentDescription | null = null;

        if (
            this.referentVariable !== undefined &&
            this.downstreamComponentIndices.length === 1
        ) {
            value = describeReferentVariable(
                this.dependencyHandler._components[
                    this.downstreamComponentIndices[0]
                ],
                this.referentVariable,
            );
        }

        return { value, changes };
    }

    deleteFromUpdateTriggers() {
        if (this.specifiedComponentName !== undefined) {
            this.deleteUpdateTriggerForMissingComponent(
                this.specifiedComponentName,
            );
        }
    }
}
