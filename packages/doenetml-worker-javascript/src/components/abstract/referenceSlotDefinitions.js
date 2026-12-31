import me from "math-expressions";
import { reportInternalError } from "../../utils/internalErrors";
import { refResolutionAt } from "../../utils/referenceSlot";

/**
 * The state variables that resolve one reference and read its value: those
 * of a value reference (`_ref`, `ValueRef.js`) for the reference it carries,
 * and, under names of their own, those of a component that holds an
 * attribute as text and references, for each reference in it (a *slot*,
 * `utils/referenceSlot.ts`). Doenet/DoenetML#2252; see
 * `docs/b4-coordinate-attributes.md`.
 *
 * In order, each read by the next:
 * - `refResolutionIndexDependencies` and `refResolutionIndexDependencyValues`:
 *   the components written between the brackets of the reference's path
 *   (`$i` of `$l[$i]`), and their values;
 * - `extendIdx`, with `unresolvedPath` and `originalPath`: the component the
 *   reference resolved to, with the path left to resolve on it, re-resolved
 *   when an index changes (`refResolution` dependency);
 * - `referentInfo`: the referent and the variable read on it (`referent`
 *   dependency);
 * - `value`: that variable, whose inverse writes it there;
 * - `canBeModified`: whether a write through the reference can succeed.
 *
 * `names` gives each its name (`DEFAULT_NAMES`, a value reference's own).
 * `slot` says where the reference is, read with `refResolutionAt`; none for
 * the component's own `refResolution`. `fixedReferentOf(component)` is the
 * referent a copy fixed as it made the component, if any, which none of
 * these then works out. `readPlanOf(component)` is how the reference was
 * planned to be read (`utils/dast/valueReferences.ts`): the
 * `adapterVariable`, `readsReferentAdapter`, `listEntryAdapterProperty` and
 * `referencedComponentType` of a value reference's `doenetAttributes`.
 * `emptyValueOf(component, componentInfoObjects)` is `value` while there is
 * nothing to read.
 */
export function referenceSlotDefinitions({
    names = DEFAULT_NAMES,
    slot,
    fixedReferentOf,
    readPlanOf,
    emptyValueOf,
}) {
    const definitions = {};

    // The three variables that resolve the reference are the ones a `_copy`
    // has. They are inert for a reference whose referent a copy fixed: no
    // `refResolution`, no dependency, and nothing asks them.

    // The components written between the brackets of the reference's path,
    // whose values the index is read from.
    definitions[names.refResolutionIndexDependencies] = {
        returnDependencies() {
            if (
                !pathHasIndexComponents(refResolutionAt(this.svComponent, slot))
            ) {
                return {};
            }
            return {
                refResolutionIndexDependencies: {
                    dependencyType: "refResolutionIndexDependencies",
                    slot,
                },
            };
        },
        definition: ({ dependencyValues }) => ({
            setValue: {
                [names.refResolutionIndexDependencies]:
                    dependencyValues.refResolutionIndexDependencies ?? [],
            },
        }),
    };

    definitions[names.refResolutionIndexDependencyValues] = {
        stateVariablesDeterminingDependencies: [
            names.refResolutionIndexDependencies,
        ],
        returnDependencies: ({ stateValues }) => {
            const dependencies = {};
            for (const cIdx of stateValues[
                names.refResolutionIndexDependencies
            ]) {
                dependencies[cIdx] = {
                    dependencyType: "stateVariable",
                    componentIdx: cIdx,
                    variableName: "value",
                };
            }
            return dependencies;
        },
        definition: ({ dependencyValues }) => ({
            setValue: {
                [names.refResolutionIndexDependencyValues]: dependencyValues,
            },
        }),
    };

    // The component the reference resolved to, with the path left to resolve
    // on it (`null` for the implicit prop); `-1` when there is none.
    definitions[names.extendIdx] = {
        additionalStateVariablesDefined: [
            names.unresolvedPath,
            names.originalPath,
        ],
        stateVariablesDeterminingDependencies: [
            names.refResolutionIndexDependencyValues,
        ],
        // `stateValues` is absent when the path has no index components (a
        // value reference then drops the determining variable)
        returnDependencies({ stateValues = {} }) {
            if (!refResolutionAt(this.svComponent, slot)) {
                return {};
            }
            return {
                refResolution: {
                    dependencyType: "refResolution",
                    slot,
                    indexDependencyValues:
                        stateValues[names.refResolutionIndexDependencyValues] ??
                        {},
                },
            };
        },
        definition({ dependencyValues }) {
            const resolution = dependencyValues.refResolution;
            if (resolution) {
                return {
                    setValue: {
                        [names.extendIdx]: resolution.extendIdx,
                        [names.unresolvedPath]: resolution.unresolvedPath,
                        [names.originalPath]: resolution.originalPath,
                    },
                };
            }
            const fixedReferent = fixedReferentOf(this.svComponent);
            return {
                setValue: {
                    [names.extendIdx]: fixedReferent?.componentIdx ?? -1,
                    [names.unresolvedPath]: fixedReferent
                        ? [
                              {
                                  name: fixedReferent.referencedVariable,
                                  index: [],
                              },
                          ]
                        : null,
                    [names.originalPath]: [],
                },
            };
        },
    };

    // The referent and the variable read on it: `{componentIdx,
    // componentType, variableName, referencedVariable, referencedPrimaryValue,
    // referencedWholeComponent, isLocation, companions}`, or `null` while there
    // is nothing to read. The variable read is the adapter's when the
    // reference presents as an adapter's type; `referencedVariable` is the one
    // the author's reference resolved to, whose companions travel with it.
    // Worked out by a `referent` dependency on the component the reference
    // resolved to, or fixed by the copy that made the reference
    // (`fixedReferentOf`).
    //
    // Shadowed when a copy of the component holding this reference shadows
    // it, so that the copy's reference reads the same referent.
    definitions[names.referentInfo] = {
        shadowVariable: true,
        stateVariablesDeterminingDependencies: [
            names.extendIdx,
            names.unresolvedPath,
        ],
        // `stateValues` is absent for a fixed referent (a value reference
        // then drops the determining variables)
        returnDependencies({ stateValues = {} }) {
            const extendIdx = stateValues[names.extendIdx];
            if (
                fixedReferentOf(this.svComponent) ||
                extendIdx == null ||
                extendIdx === -1
            ) {
                return {};
            }
            // A reference to an entry of a list component, planned to read
            // the entry's property that an adapter of the entries' type reads
            // (`$l[$i]` in a `<math>` reads `$l[$i].math`,
            // `planListEntryAdapterReference`). A reference to the whole of a
            // component with no implicit prop, planned to read the variable of
            // the referent's adapter that its parent takes (`$P` in a
            // `<boolean>` reads `P.coords`, `planReferentAdapterReference`).
            const readPlan = readPlanOf(this.svComponent);
            const adapterProperty = readPlan.readsReferentAdapter
                ? readPlan.adapterVariable
                : readPlan.listEntryAdapterProperty;
            const unresolvedPath = stateValues[names.unresolvedPath];
            return {
                referent: {
                    dependencyType: "referent",
                    componentIdx: extendIdx,
                    unresolvedPath:
                        adapterProperty === undefined
                            ? unresolvedPath
                            : [
                                  ...(unresolvedPath ?? []),
                                  { name: adapterProperty, index: [] },
                              ],
                },
            };
        },
        definition({ dependencyValues, componentInfoObjects }) {
            const fixedReferent = fixedReferentOf(this.svComponent);
            if (fixedReferent) {
                return {
                    setValue: { [names.referentInfo]: fixedReferent },
                    checkForActualChange: { [names.referentInfo]: true },
                };
            }
            const referent = dependencyValues.referent;
            let referentInfo = null;
            if (referent) {
                const readPlan = readPlanOf(this.svComponent);
                const { adapterVariable, referencedComponentType } = readPlan;
                if (
                    referent.createComponentOfType !== undefined &&
                    referencedComponentType !== undefined &&
                    !componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: referent.createComponentOfType,
                        baseComponentType: referencedComponentType,
                    })
                ) {
                    // The reference was planned, and matched to its parent's
                    // child groups, for a variable of another type; reading
                    // this one would hand the parent a value of the wrong
                    // kind.
                    reportInternalError(
                        `Value reference ${this.svComponent.componentIdx} planned for a ${referencedComponentType} resolved to ${referent.variableName} of ${referent.componentIdx}, a ${referent.createComponentOfType}.`,
                    );
                } else {
                    referentInfo = {
                        componentIdx: referent.componentIdx,
                        componentType: referent.componentType,
                        variableName: adapterVariable ?? referent.variableName,
                        referencedVariable: referent.variableName,
                        referencedPrimaryValue: referent.isPrimaryValue,
                        // a reference to the whole referent, read through its
                        // adapter (`$P` in a `<mathList>`), which a list
                        // places its entry as (`graphSourceOf`), as it placed
                        // the copy
                        ...(readPlan.readsReferentAdapter
                            ? { referencedWholeComponent: true }
                            : {}),
                        isLocation: referent.isLocation,
                        companions: referent.companions,
                        listEntryPosition: referent.listEntryPosition,
                        ...(referent.listEntryContextVariables
                            ? {
                                  listEntryContextVariables:
                                      referent.listEntryContextVariables,
                              }
                            : {}),
                        ...(referent.nullIsMissing
                            ? { nullIsMissing: true }
                            : {}),
                    };
                }
            }
            return {
                setValue: { [names.referentInfo]: referentInfo },
                checkForActualChange: { [names.referentInfo]: true },
            };
        },
    };

    // The referent's variable, read through a dependency that
    // `referentInfo` determines; the inverse writes it there, as a write
    // from outside the referent (not a shadow's write: a `<mathInput>`
    // whose `immediateValue` is written through a reference updates its
    // `value` as it would for any other write). The empty value of the
    // presented type when there is nothing to read, or the referent is a
    // withheld replacement of a composite (a reference with a fixed
    // referent leaves that to the copy that made it, which removes the
    // reference when its target is withheld).
    definitions[names.value] = {
        shadowVariable: true,
        stateVariablesDeterminingDependencies: [names.referentInfo],
        // the inverse needs no dependency values; computing them would
        // re-evaluate the referent's variable in the middle of a write
        excludeDependencyValuesInInverseDefinition: true,
        returnDependencies({ stateValues = {} }) {
            const fixedReferent = fixedReferentOf(this.svComponent);
            return withTargetMissing(
                targetDependencies(
                    fixedReferent,
                    stateValues[names.referentInfo],
                ),
                fixedReferent ?? stateValues[names.referentInfo],
            );
        },
        definition({ dependencyValues, componentInfoObjects }) {
            const target = dependencyValues.target;
            if (
                target === undefined ||
                target === null ||
                dependencyValues.targetInactive ||
                // a property of a missing component is missing (VALUES-1.2), and
                // holds the empty value of the presented type: `＿` in
                // `<math>$n + 1</math>` of a missing `n`, not `NaN`
                dependencyValues.targetMissing
            ) {
                return {
                    setValue: {
                        [names.value]: emptyValueOf(
                            this.svComponent,
                            componentInfoObjects,
                        ),
                    },
                };
            }
            return { setValue: { [names.value]: target } };
        },
        async inverseDefinition({ desiredStateVariableValues, stateValues }) {
            if (!(await stateValues[names.referentInfo])) {
                return { success: false };
            }
            return {
                success: true,
                instructions: [
                    {
                        setDependency: "target",
                        desiredValue: desiredStateVariableValues[names.value],
                    },
                ],
            };
        },
    };

    // Whether a write through this reference can succeed. Inputs have no
    // `canBeModified`; a `math` standing in for one answers from the
    // referent's `fixed`.
    // An entry of a list component answers from the list's
    // `entriesCanBeModified` in place of its `fixed`: the entries of a
    // `<sequence>` are fixed while the list's own `fixed` is not, and a
    // `<math>` that holds one (`$q$s[1]^2`) must solve for its other
    // operands, as it did for the fixed component a copy made for the
    // entry.
    definitions[names.canBeModified] = referentOrFallback({
        stateVariable: "canBeModified",
        name: names.canBeModified,
        referentInfoName: names.referentInfo,
        fixedReferentOf,
        fallbackDependencies: (referentIdx, referentInfo) =>
            referentIdx === undefined
                ? {}
                : {
                      ...(referentInfo.listEntryPosition !== undefined
                          ? {
                                entriesCanBeModified: {
                                    dependencyType: "stateVariable",
                                    componentIdx: referentIdx,
                                    variableName: "entriesCanBeModified",
                                    variablesOptional: true,
                                },
                            }
                          : {
                                targetFixed: {
                                    dependencyType: "stateVariable",
                                    componentIdx: referentIdx,
                                    variableName: "fixed",
                                    variablesOptional: true,
                                },
                            }),
                      // A location (`isLocation`: a point's `coords`
                      // or `x`) stays put under its referent's
                      // `fixLocation`, so a math holding it solves for
                      // its other operands: `$P` in
                      // `<point>($P+$Q)/2</point>` with `P` at a fixed
                      // location leaves the drag to `Q`. Any other value
                      // (a text's, a number's) takes the write.
                      ...(referentInfo.isLocation
                          ? {
                                targetFixLocation: {
                                    dependencyType: "stateVariable",
                                    componentIdx: referentIdx,
                                    variableName: "fixLocation",
                                    variablesOptional: true,
                                },
                            }
                          : {}),
                  },
        fallback: (dependencyValues) =>
            ("entriesCanBeModified" in dependencyValues
                ? dependencyValues.entriesCanBeModified !== false
                : !dependencyValues.targetFixed) &&
            !dependencyValues.targetFixLocation,
    });

    return definitions;
}

/** The names of the state variables of a value reference's own reference. */
export const DEFAULT_NAMES = Object.freeze({
    refResolutionIndexDependencies: "refResolutionIndexDependencies",
    refResolutionIndexDependencyValues: "refResolutionIndexDependencyValues",
    extendIdx: "extendIdx",
    unresolvedPath: "unresolvedPath",
    originalPath: "originalPath",
    referentInfo: "referentInfo",
    value: "value",
    canBeModified: "canBeModified",
    valueMissing: "valueMissing",
    unordered: "unordered",
});

/**
 * Whether the path of `refResolution` has components written between its
 * brackets (`$i` of `$l[$i]`), whose values give an index.
 */
export function pathHasIndexComponents(refResolution) {
    return Boolean(
        refResolution?.originalPath.some((pathPart) =>
            pathPart.index.some(
                (indexPart) => typeof indexPart.value[0] !== "string",
            ),
        ),
    );
}

/**
 * The dependencies through which a reference reads its referent's variable:
 * `target`, the variable, and, for a reference that resolves itself,
 * `targetInactive`, whether the referent is a withheld replacement of a
 * composite. None while there is no referent. `referentInfo` is the
 * reference's own; `fixedReferent` replaces it for a reference a copy made.
 */
export function targetDependencies(fixedReferent, referentInfo) {
    referentInfo = fixedReferent ?? referentInfo;
    if (!referentInfo) {
        return {};
    }
    const dependencies = {
        target: {
            dependencyType: "stateVariable",
            componentIdx: referentInfo.componentIdx,
            variableName: referentInfo.variableName,
            variablesOptional: true,
        },
    };
    if (!fixedReferent) {
        dependencies.targetInactive = {
            dependencyType: "stateVariable",
            componentIdx: referentInfo.componentIdx,
            variableName: "isInactiveCompositeReplacement",
            variablesOptional: true,
        };
    }
    return dependencies;
}

/**
 * `dependencies` with `targetMissing`, whether the referent `referentInfo`
 * names is a missing component (`BaseComponent.isMissing`, REFERENCES-1.1), when there
 * is a referent.
 */
export function withTargetMissing(dependencies, referentInfo) {
    if (referentInfo) {
        dependencies.targetMissing = {
            dependencyType: "stateVariable",
            componentIdx: referentInfo.componentIdx,
            variableName: "valueMissing",
            variablesOptional: true,
        };
    }
    return dependencies;
}

/**
 * A state variable definition that answers with the referent's variable of
 * the same name when the reference is to the referent's own value
 * (`referentInfo.referencedPrimaryValue`) and the referent has the variable,
 * and with `fallback` otherwise. `fallbackDependencies(referentIdx)` are the
 * dependencies the fallback reads; `fallback(dependencyValues)` computes it.
 * It is named `name` (`stateVariable` by default) and reads the referent
 * from `referentInfoName`, or the referent `fixedReferentOf` gives.
 */
export function referentOrFallback({
    stateVariable,
    fallbackDependencies = () => ({}),
    fallback,
    name = stateVariable,
    referentInfoName = "referentInfo",
    fixedReferentOf = (component) => component.fixedReferent,
}) {
    return {
        stateVariablesDeterminingDependencies: [referentInfoName],
        returnDependencies({ stateValues = {} }) {
            const referentInfo =
                fixedReferentOf(this.svComponent) ??
                stateValues[referentInfoName];
            const dependencies = fallbackDependencies(
                referentInfo?.componentIdx,
                referentInfo,
            );
            if (referentInfo?.referencedPrimaryValue) {
                dependencies.fromReferent = {
                    dependencyType: "stateVariable",
                    componentIdx: referentInfo.componentIdx,
                    variableName: stateVariable,
                    variablesOptional: true,
                };
            }
            return dependencies;
        },
        definition({ dependencyValues }) {
            const fromReferent = dependencyValues.fromReferent;
            const value =
                fromReferent === null || fromReferent === undefined
                    ? fallback(dependencyValues)
                    : fromReferent;
            return { setValue: { [name]: Boolean(value) } };
        },
    };
}

const EMPTY_VALUE_BY_BASE_TYPE = {
    number: NaN,
    math: me.fromAst("\uff3f"),
    text: "",
    boolean: false,
};

/**
 * The value a component of `componentType` holds when it holds nothing: the
 * declared default of its `value`, or the nearest ancestor type's for a type
 * whose `value` declares none (`integer` takes `number`'s `NaN`), or else
 * the empty value of the kind it is (`＿` for a `math`).
 */
export function emptyValueOfType(componentType, componentInfoObjects) {
    let componentClass =
        componentInfoObjects.allComponentClasses[componentType];
    while (componentClass?.componentType) {
        const defaultValue =
            componentInfoObjects.publicStateVariableInfo[
                componentClass.componentType
            ]?.stateVariableDescriptions.value?.defaultValue;
        if (defaultValue !== undefined) {
            return defaultValue;
        }
        componentClass = Object.getPrototypeOf(componentClass);
    }
    for (const baseType in EMPTY_VALUE_BY_BASE_TYPE) {
        if (
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: componentType,
                baseComponentType: baseType,
            })
        ) {
            return EMPTY_VALUE_BY_BASE_TYPE[baseType];
        }
    }
    return null;
}

/**
 * The value an `<answer>` records for a response of `componentType` that is
 * missing (TYPES-2.2, VALUES-1.2: a missing T is still a T): a blank,
 * which never equals anything. A text is the blank `＿`, as a missing value
 * reads as text (`MISSING_TEXT`); any other type is the empty value of its
 * type (`emptyValueOfType`: `＿` for a math, `NaN` for a number). A boolean
 * has no blank, so it is `false`, as `<boolean/>` is. With no type known (a
 * reference that names nothing), it is a blank math.
 */
export function missingResponseValue(componentType, componentInfoObjects) {
    if (componentType === undefined || componentType === null) {
        return me.fromAst("＿");
    }
    if (
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: "text",
        })
    ) {
        return "＿";
    }
    return (
        emptyValueOfType(componentType, componentInfoObjects) ??
        me.fromAst("＿")
    );
}

/**
 * The definition of `valueMissing` (named `names.valueMissing`) of a
 * reference that resolves itself, which makes it on demand, and of each slot
 * of an attribute a component holds (`utils/expressionAttribute.js`):
 * whether it has nothing to read where the copy it replaced made no
 * component at all. That is so with no referent (an index past the end of a
 * list), a referent without the variable (`$P.z` of a point in the
 * plane, a `<choiceInput>`'s `selectedIndex` before a choice), or a withheld
 * referent (a sample a `<sampleRandomNumbers>` withholds once its
 * `numSamples` drops). Its `value` is then the empty value of the type it
 * presents as (`NaN`, `""`, `false`, `＿`), and an empty value alone cannot
 * say so, since a referent can hold `NaN` or `""` too. A variable that holds
 * `null` has no value (`nullMeansMissing` in `referentDescription.ts`, VALUES-2.3),
 * such as an attribute with no default (an `<award>`'s `feedbackText`) or
 * `maxNumber` of a `<collect>` with no limit, so it is missing while it holds
 * `null`, as the copy makes nothing for it then, or, linked, a component
 * missing while it does (`replacementFromProp` in `Copy.js`, #2416, #2460),
 * unless its definition sets `nullIsMissing` to `false`. One case differs from the copy: an
 * array entry whose key is there but that holds no value is missing, where
 * the copy made a component holding the empty value. The known such entries
 * are those of a function's global minimum, maximum, infimum or supremum
 * when none is found (`$f.globalMinimumLocation` of `x`, any of them for a
 * function of two variables), whose arrays keep their keys when empty
 * (`Function.js`).
 *
 * The parents for which a copy that made nothing gave a different result
 * ask for it. That copy gave a blank math in a comparison
 * (`returnChildrenByCodeStateVariableDefinitions` in `utils/booleanLogic.js`)
 * and nothing at all among the operands of a math or boolean operator
 * (`MathBaseOperator.js`, `BooleanBaseOperator.js`). So do an `<answer>`, of
 * every reference in its awards, and a `<considerAsResponses>`, of its
 * children, through `valueAsResponse` and `componentTypeAsResponse`: the
 * answer records such a reference as a blank math. Nothing else asks, and
 * there the reference holds the empty value of the presented type.
 *
 * A reference to a missing component (`BaseComponent.isMissing`, REFERENCES-1.1) is
 * missing too, whatever variable it reads: `$m.value` of a missing `m`.
 *
 * A reference a copy made at run time (`fixedReferent`) has its own
 * `valueMissing`, which is only whether its referent is a missing component
 * or, of a list entry, a blank entry (`ValueRef.js`). The copy makes no reference for an entry that is not
 * there (`Copy.js`), and a reference it made stands for the component it
 * made before value references, which held the empty value of its type once
 * its variable held no value (`$c.selectedValue` after the selected choice
 * is withheld).
 */
export function valueMissingDefinition(names = DEFAULT_NAMES) {
    return {
        stateVariablesDeterminingDependencies: [names.referentInfo],
        returnDependencies({ stateValues }) {
            const referentInfo = stateValues[names.referentInfo];
            // A property of a missing component is missing (VALUES-1.2).
            const dependencies = withTargetMissing(
                targetDependencies(undefined, referentInfo),
                referentInfo,
            );
            if (referentInfo?.nullIsMissing) {
                dependencies.nullIsMissing = {
                    dependencyType: "value",
                    value: true,
                };
            }
            // An entry of a list that is missing, a blank entry (VALUES-2.3),
            // read entry by entry (`entryMissing2`).
            if (referentInfo?.listEntryPosition !== undefined) {
                dependencies.entryMissing = {
                    dependencyType: "stateVariable",
                    componentIdx: referentInfo.componentIdx,
                    variableName: `entryMissing${referentInfo.listEntryPosition}`,
                    variablesOptional: true,
                };
            }
            return dependencies;
        },
        definition({ dependencyValues }) {
            return {
                setValue: {
                    [names.valueMissing]:
                        dependencyValues.target === undefined ||
                        Boolean(dependencyValues.entryMissing) ||
                        (dependencyValues.nullIsMissing === true &&
                            dependencyValues.target === null) ||
                        Boolean(dependencyValues.targetInactive) ||
                        Boolean(dependencyValues.targetMissing),
                },
            };
        },
    };
}

/**
 * The definition of `unordered` (`names.unordered`) of the reference whose
 * referent is `names.referentInfo`: the referent's, when the reference reads
 * its own value, and otherwise `false`, as a `math` with no `unordered`
 * attribute and no math children is ordered.
 */
export function unorderedDefinition({
    names = DEFAULT_NAMES,
    fixedReferentOf = (component) => component.fixedReferent,
} = {}) {
    return referentOrFallback({
        stateVariable: "unordered",
        name: names.unordered,
        referentInfoName: names.referentInfo,
        fixedReferentOf,
        fallback: () => false,
    });
}
