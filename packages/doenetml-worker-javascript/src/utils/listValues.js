import me from "math-expressions";
import { textToAst, treeContainsBlank } from "./math";
import { codedDiagnostic } from "./diagnostics";
import { returnGroupIntoListEntriesOfComponentType } from "../components/commonsugar/lists";
import { kindOfComponentType } from "./componentKinds";

/**
 * Shared machinery for components that treat their children as a list of
 * comparable values: `<sort>`, `<sortIndices>`, the index-returning operators
 * (`<argMin>`, `<argMax>`, `<indexOf>`, `<searchSorted>`) and the counting
 * operators (`<tally>`, `<binCounts>`).
 *
 * Every one of these has to answer the same question — "given this child,
 * what value do I compare it by?" — and they must all answer it the same way,
 * or `<sortIndices>` would disagree with `<sort>` about the very ordering it
 * is supposed to be reporting. Keeping the extraction in one place makes that
 * agreement structural rather than coincidental.
 *
 * Each value is described by both a `numericalValue` and a `textValue`. The
 * caller compares numerically when every value in the list is numeric, and
 * lexicographically otherwise.
 *
 * The `type`-attribute sugar at the bottom of this file is shared a little more
 * widely: `<shuffle>` rearranges its children without ever comparing them, but
 * it reads them as a list of typed values in exactly the same way.
 */

/**
 * The comparable value of a single component, in the form
 * `{ componentIdx, numericalValue, textValue }`, or `null` when the component
 * is not of a type we know how to compare.
 *
 * `stillNumeric` reports whether this value keeps the list eligible for
 * numeric comparison. It is recorded per value as `numericByType` when the
 * list is assembled, since a value that is numeric *by type* but `NaN` *by
 * value* — a `<number>` whose content does not parse — is otherwise
 * indistinguishable from a `<text>NaN</text>`.
 */
export function extractComparableValue({
    component,
    componentInfoObjects,
    propName,
    sortVectorsBy = "displacement",
    sortByComponent = 1,
}) {
    if (propName) {
        let value = Object.values(component.stateValues)[0];
        return {
            value: {
                componentIdx: component.componentIdx,
                // Only a number has a numerical value: the text `10` of a
                // text property is ordered as text (`compareForOrdering`).
                numericalValue: typeof value === "number" ? value : NaN,
                textValue: String(value),
            },
            stillNumeric: Number.isFinite(value),
        };
    }

    if (
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: component.componentType,
            baseComponentType: "number",
        })
    ) {
        return {
            value: {
                componentIdx: component.componentIdx,
                numericalValue: component.stateValues.value,
                textValue: String(component.stateValues.value),
                // A number with no value (`NaN`: `<number>x</number>`, or one
                // made from a missing value) is a blank in comparisons (VALUES-1.2):
                // it equals nothing and is placed last, as a blank math is.
                ...numberBlankMark(component.stateValues.value),
            },
            stillNumeric: true,
        };
    }

    if (
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: component.componentType,
            baseComponentType: "text",
        })
    ) {
        return {
            value: {
                componentIdx: component.componentIdx,
                numericalValue: NaN,
                textValue: component.stateValues.value,
            },
            stillNumeric: false,
        };
    }

    // `type="boolean"` is one of the types the sugar below will wrap strings
    // in, so a boolean child has to be comparable or `<sort type="boolean">`
    // and `<indexOf type="boolean">` would silently drop every child. Compared
    // as text, which orders `false` before `true` and matches how
    // `comparableValueFromRaw` reads a boolean `target`.
    if (
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: component.componentType,
            baseComponentType: "boolean",
        })
    ) {
        return {
            value: {
                componentIdx: component.componentIdx,
                numericalValue: NaN,
                textValue: String(component.stateValues.value),
            },
            stillNumeric: false,
        };
    }

    if (
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: component.componentType,
            baseComponentType: "math",
        })
    ) {
        let numericalValue = component.stateValues.value.evaluate_to_constant();
        return {
            value: {
                componentIdx: component.componentIdx,
                numericalValue,
                textValue: component.stateValues.value.toString(),
                // what a `<tally>` reports as the category of a math
                mathValue: component.stateValues.value,
                ...blankMark(component.stateValues.value),
            },
            stillNumeric: isRealNumber(numericalValue),
        };
    }

    // An input stands for what it holds (D46): its value, compared as a
    // component of that type is.
    const inputValue = valueOfInput(component, componentInfoObjects);
    if (inputValue !== undefined) {
        return extractComparableValue({
            component: {
                componentIdx: component.componentIdx,
                componentType: inputValue.componentType,
                stateValues: { value: inputValue.value },
            },
            componentInfoObjects,
        });
    }

    // Points and vectors are compared by one of their coordinates. A vector
    // with `sortVectorsBy="tail"` uses its tail coordinate; everything else
    // uses the displacement coordinate, which for a point is its position.
    const isPoint = componentInfoObjects.isInheritedComponentType({
        inheritedComponentType: component.componentType,
        baseComponentType: "point",
    });
    const isVector = componentInfoObjects.isInheritedComponentType({
        inheritedComponentType: component.componentType,
        baseComponentType: "vector",
    });

    if (isPoint || isVector) {
        const coordinateName =
            isVector && sortVectorsBy !== "displacement"
                ? `tailX${sortByComponent}`
                : `x${sortByComponent}`;
        const compValue = component.stateValues[coordinateName];

        // A missing coordinate (an index past the dimension of the point)
        // leaves the value unusable but does not make the rest of the list
        // non-numeric.
        if (!compValue) {
            return {
                value: {
                    componentIdx: component.componentIdx,
                    numericalValue: NaN,
                    textValue: "",
                },
                stillNumeric: true,
            };
        }

        const numericalValue = compValue.evaluate_to_constant();
        return {
            value: {
                componentIdx: component.componentIdx,
                numericalValue,
                textValue: compValue.toString(),
            },
            stillNumeric: isRealNumber(numericalValue),
        };
    }

    return null;
}

/**
 * Whether `math`, a math-expression, holds a blank `＿` anywhere
 * (`treeContainsBlank`): a math left blank, a math whose text does not parse
 * (`x²`), or one with a blank among other terms (`x + ＿`). It is what
 * `<math>`'s own equality tests when `matchBlanks` is false, and such a math
 * equals nothing, itself and other blanks included (D37 rule 1, VALUES-1.2).
 */
export function isBlankMath(math) {
    return treeContainsBlank(math.tree);
}

/**
 * `{ blank: true }` for a math that is a blank (`isBlankMath`), to spread into
 * its extracted value, and `{}` otherwise.
 */
function blankMark(math) {
    return isBlankMath(math) ? { blank: true } : {};
}

/**
 * `{ blank: true }` for a number that has no value (`NaN`), which is a blank
 * in comparisons (VALUES-1.2), and `{}` otherwise.
 */
export function numberBlankMark(number) {
    return Number.isNaN(number) ? { blank: true } : {};
}

/**
 * Compare two extracted values. `numeric` selects numerical or lexicographic
 * ordering; the caller decides that once for the whole list.
 */
export function compareExtractedValues(a, b, numeric) {
    if (numeric) {
        // Test equality before subtracting. Subtracting equal infinities gives
        // NaN rather than 0, and callers that ask "are these equal?" read that
        // NaN as "not equal": without this, `<indexOf target="Infinity">` never
        // matches an infinite entry, and `<searchSorted side="right">` fails to
        // advance past one. `<sort>` never noticed because a NaN from a sort
        // comparator is treated as 0.
        if (a.numericalValue === b.numericalValue) {
            return 0;
        }
        return a.numericalValue - b.numericalValue;
    }
    return a.textValue > b.textValue ? 1 : a.textValue < b.textValue ? -1 : 0;
}

/**
 * Whether `numericalValue` is a real number: not `NaN` (`x`), and not the
 * complex object `i` evaluates to, which `Number.isNaN` lets through and on
 * which every comparison is `NaN`. An infinity is one.
 */
export function isRealNumber(numericalValue) {
    return typeof numericalValue === "number" && !Number.isNaN(numericalValue);
}

/**
 * Whether `value` has a real number to be compared by: a number, or a math
 * that evaluates to one (`isRealNumber`).
 */
function hasRealNumericalValue(value) {
    return isRealNumber(value.numericalValue);
}

/**
 * The order of two extracted values, for the operators that order a list
 * (`<sort>`, `<sortIndices>`, `<argMin>`, `<argMax>`, `<searchSorted>`, and
 * the categories `<tally>` finds). Numerically when every value is a number
 * (`numeric`), as `compareExtractedValues` compares. Otherwise the values
 * with a numerical value come first, ordered by it, and those with none
 * after them, ordered by their text: so the maths `10 9 x` are `9, 10, x`
 * (D46 part 1 item 8, amended December 2026), not `10, 9, x` as text. Texts
 * and booleans have no numerical value, so they are ordered by their text
 * alone, as before.
 *
 * A blank math (`isBlankMath`), and a number with no value (`NaN`, VALUES-1.2), is
 * placed after every other value.
 *
 * Two values are equal (`<indexOf>`, `<tally>`) exactly when this places
 * them together and neither is a blank (`valuesAreEqual`).
 */
export function compareForOrdering(a, b, numeric) {
    // A blank math (`blank`) is placed after every other value, and blanks
    // together, which a stable sort keeps in written order. Being placed
    // together does not make them equal (`valuesAreEqual`).
    if (a.blank || b.blank) {
        return a.blank === b.blank ? 0 : a.blank ? 1 : -1;
    }
    if (numeric) {
        return compareExtractedValues(a, b, true);
    }
    const aHas = hasRealNumericalValue(a);
    const bHas = hasRealNumericalValue(b);
    if (aHas && bHas) {
        return compareExtractedValues(a, b, true);
    }
    if (aHas !== bHas) {
        return aHas ? -1 : 1;
    }
    return compareExtractedValues(a, b, false);
}

/**
 * Whether two extracted values are equal, for the operators that match a
 * value (`<indexOf>`, `<tally>`'s counts and categories): exactly when
 * `compareForOrdering` places them together. So equality is decided pair by
 * pair, as the order is, and one item cannot change how the others compare
 * (D46 part 1 item 8): two values that both have a numerical value are equal
 * by it (`<indexOf target="0.5">1/2 x</indexOf>` is `1`, as it is without
 * the `x`); a value with one and a value without one differ (the math `2`
 * and the text `2`); two values without one are compared by their text.
 *
 * A blank math (`isBlankMath`), or a number with no value (`NaN`, VALUES-1.2),
 * equals nothing, another blank and itself included (D37 rule 1), as `<math>` compares without `matchBlanks`: so
 * `<indexOf target="x²">x² y</indexOf>` is 0 and `<tally>` counts no blank.
 */
export function valuesAreEqual(a, b, numeric) {
    if (a.blank || b.blank) {
        return false;
    }
    return compareForOrdering(a, b, numeric) === 0;
}

/**
 * Whether `value` has no value to be placed by: a blank (`missing`, a
 * reference that names nothing, VALUES-1.2, or a math holding a blank, `blank`)
 * or, compared by number, a value that
 * is not one (`NaN`, as a `<number>` whose content does not parse is).
 */
function isBlankForSorting(value, numeric) {
    return (
        value.missing === true ||
        value.blank === true ||
        (numeric && Number.isNaN(value.numericalValue))
    );
}

/**
 * The order `<sort>` and `<sortIndices>` put two extracted values in: as
 * `compareForOrdering` orders them, except that a value with nothing to
 * be placed by (`isBlankForSorting`) goes after every other, and blanks keep
 * the order of the children among themselves (the sort is stable). So a
 * blank is placed last whatever the type, and however it got there: a
 * reference that names nothing (`<sort>$nothing 3 1</sort>` is `1, 3, ＿`),
 * a blank entry of a list, a tag of something missing, or a number that is
 * `NaN`. Comparing `NaN` by subtraction instead gave `NaN`, which a sort
 * reads as "equal" to everything, so a list holding one was left in no
 * particular order (#2525 item 3).
 */
export function compareForSorting(a, b, numeric) {
    const aBlank = isBlankForSorting(a, numeric);
    const bBlank = isBlankForSorting(b, numeric);
    if (aBlank || bBlank) {
        return aBlank === bBlank ? 0 : aBlank ? 1 : -1;
    }
    return compareForOrdering(a, b, numeric);
}

/**
 * State variable definitions shared by every component that reads its children
 * as a list of comparable values.
 *
 * Defines:
 * - `componentIndicesForValues` — the component index of each value, in
 *   document order. One per child, so the indices are distinct, except that
 *   an entry of a list component is `{ componentIdx, listInd, componentType,
 *   valuesVariable }`, read from the list's array of values, and its value
 *   in `listValues` carries its `listInd`.
 * - `listValues` — the extracted values in that same order, skipping any child
 *   whose type has no comparable value.
 * - `allAreNumeric` — whether the list should be compared numerically.
 *
 * `supportProps` controls whether the `sortByProp`, `sortByComponent` and
 * `sortVectorsBy` attributes are consulted, and so whether a `propName` state
 * variable is defined at all. `<sort>` and `<sortIndices>` pass `true`; the
 * index-returning and counting operators, which declare none of those
 * attributes, pass `false` and read points and vectors by their first
 * displacement coordinate.
 *
 * `keepMissing` keeps a child that is missing (a reference that names
 * nothing, `_missing`, or a tag of something missing) and a blank entry of
 * a list among them, as a value marked `missing`, rather than leaving it
 * out: `<sort>` and `<sortIndices>` place it last (`compareForSorting`,
 * VALUES-1.2).
 */
export function returnListValueStateVariableDefinitions({
    componentName,
    supportProps = false,
    keepMissing = false,
}) {
    let stateVariableDefinitions = {};

    if (supportProps) {
        stateVariableDefinitions.propName = {
            returnDependencies: () => ({
                propName: {
                    dependencyType: "attributePrimitive",
                    attributeName: "sortByProp",
                },
            }),
            definition: function ({ dependencyValues }) {
                return { setValue: { propName: dependencyValues.propName } };
            },
        };
    }

    stateVariableDefinitions.componentIndicesForValues = {
        returnDependencies: () => ({
            children: {
                dependencyType: "child",
                childGroups: ["anything"],
                variableNames: ["componentIndicesInList"],
                variablesOptional: true,
            },
        }),
        definition({ dependencyValues }) {
            let componentIndicesForValues = [];
            const diagnostics = [];
            for (let child of dependencyValues.children) {
                if (typeof child === "string") {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0015",
                            args: { value: child, component: componentName },
                        }),
                    );
                    continue;
                }
                // An entry of a list component is read from the list's array
                // of values, at its index.
                if (child.listEntryIndex !== undefined) {
                    componentIndicesForValues.push({
                        componentIdx: child.componentIdx,
                        listInd: child.listEntryIndex,
                        componentType: child.componentType,
                        valuesVariable: child.listValuesVariable,
                    });
                    continue;
                }
                // A child that publishes `componentIndicesInList` contributes
                // one index per item it holds. No component defines that
                // variable today, so in practice this is one index per child.
                if (child.stateValues.componentIndicesInList) {
                    componentIndicesForValues.push(
                        ...child.stateValues.componentIndicesInList,
                    );
                } else {
                    componentIndicesForValues.push(child.componentIdx);
                }
            }

            return {
                setValue: { componentIndicesForValues },
                sendDiagnostics: diagnostics,
            };
        },
    };

    stateVariableDefinitions.listValues = {
        additionalStateVariablesDefined: ["allAreNumeric"],
        stateVariablesDeterminingDependencies: supportProps
            ? [
                  "componentIndicesForValues",
                  "sortByComponent",
                  "sortVectorsBy",
                  "propName",
              ]
            : ["componentIndicesForValues"],
        returnDependencies({ stateValues, componentInfoObjects }) {
            let dependencies = {
                componentIndicesForValues: {
                    dependencyType: "stateVariable",
                    variableName: "componentIndicesForValues",
                },
            };

            if (supportProps) {
                dependencies.propName = {
                    dependencyType: "stateVariable",
                    variableName: "propName",
                };
                dependencies.sortVectorsBy = {
                    dependencyType: "stateVariable",
                    variableName: "sortVectorsBy",
                };
                dependencies.sortByComponent = {
                    dependencyType: "stateVariable",
                    variableName: "sortByComponent",
                };
            }

            // One dependency on the values of each list component, which
            // all of its entries read.
            for (let item of stateValues.componentIndicesForValues) {
                if (typeof item === "object") {
                    dependencies[`listValues${item.componentIdx}`] = {
                        dependencyType: "stateVariable",
                        componentIdx: item.componentIdx,
                        variableName: item.valuesVariable,
                    };
                    if (keepMissing) {
                        // which of its entries are blank (VALUES-2.3)
                        dependencies[`listMissing${item.componentIdx}`] = {
                            dependencyType: "stateVariable",
                            componentIdx: item.componentIdx,
                            variableName: "entriesMissing",
                            variablesOptional: true,
                        };
                    }
                }
            }

            if (supportProps && stateValues.propName) {
                for (let [
                    ind,
                    cIdx,
                ] of stateValues.componentIndicesForValues.entries()) {
                    if (typeof cIdx === "object") {
                        // The property of an entry of a list component, read
                        // as `$l[2].prop` reads it.
                        dependencies[`component${ind}`] =
                            entryPropertyDependency(cIdx, stateValues.propName);
                        continue;
                    }
                    dependencies[`component${ind}`] = {
                        dependencyType: "stateVariable",
                        componentIdx: cIdx,
                        variableName: stateValues.propName,
                        variablesOptional: true,
                        publicStateVariablesOnly: true,
                        returnAsComponentObject: true,
                    };
                }
            } else {
                const sortByComponent = supportProps
                    ? stateValues.sortByComponent
                    : 1;
                for (let [
                    ind,
                    cIdx,
                ] of stateValues.componentIndicesForValues.entries()) {
                    if (typeof cIdx === "object") {
                        // A point or vector entry is compared by the
                        // coordinate a point or vector is (`$l[2].x1`).
                        const coordinateName = entryCoordinateName({
                            componentType: cIdx.componentType,
                            componentInfoObjects,
                            sortVectorsBy: supportProps
                                ? stateValues.sortVectorsBy
                                : undefined,
                            sortByComponent,
                        });
                        if (coordinateName !== undefined) {
                            dependencies[`component${ind}`] =
                                entryPropertyDependency(cIdx, coordinateName);
                        }
                        continue;
                    }
                    dependencies[`component${ind}`] = {
                        dependencyType: "multipleStateVariables",
                        componentIdx: cIdx,
                        variableNames: [
                            "value",
                            // a `<choiceInput>`'s value (D46)
                            "selectedValues",
                            `x${sortByComponent}`,
                            `tailX${sortByComponent}`,
                            ...(keepMissing
                                ? ["valueMissing", "contentMissing"]
                                : []),
                        ],
                        variablesOptional: true,
                    };
                }
            }
            return dependencies;
        },
        definition({ dependencyValues, componentInfoObjects }) {
            let listValues = [];
            let allAreNumeric = true;

            let numValues = dependencyValues.componentIndicesForValues.length;

            for (let ind = 0; ind < numValues; ind++) {
                const item = dependencyValues.componentIndicesForValues[ind];
                let component = dependencyValues[`component${ind}`];
                if (
                    typeof item === "object" &&
                    !dependencyValues.propName &&
                    component
                ) {
                    // A point or vector entry, which compares by the
                    // coordinate read for it, as a point or vector does.
                    const coordinateName = entryCoordinateName({
                        componentType: item.componentType,
                        componentInfoObjects,
                        sortVectorsBy: dependencyValues.sortVectorsBy,
                        sortByComponent: dependencyValues.sortByComponent,
                    });
                    component = {
                        componentIdx: item.componentIdx,
                        componentType: item.componentType,
                        stateValues: {
                            [coordinateName]: Object.values(
                                component.stateValues,
                            )[0],
                        },
                    };
                } else if (
                    typeof item === "object" &&
                    !dependencyValues.propName
                ) {
                    // An entry of a list component, which compares as a
                    // component of its type holding its value does.
                    const values =
                        dependencyValues[`listValues${item.componentIdx}`];
                    component = {
                        componentIdx: item.componentIdx,
                        componentType: item.componentType,
                        stateValues: { value: values?.[item.listInd] },
                    };
                } else if (typeof item === "object" && !component) {
                    // An entry without the property is kept, as a child
                    // without it is, and compares as having no value.
                    component = {
                        componentIdx: item.componentIdx,
                        componentType: item.componentType,
                        stateValues: {},
                    };
                }
                if (!component) {
                    continue;
                }
                if (
                    keepMissing &&
                    !dependencyValues.propName &&
                    valueIsMissing(item, component, dependencyValues)
                ) {
                    // A blank, which is kept, has no type to make the list
                    // compare as text, and is placed last
                    // (`compareForSorting`).
                    listValues.push({
                        componentIdx: component.componentIdx,
                        numericalValue: NaN,
                        textValue: "",
                        missing: true,
                        ...(typeof item === "object"
                            ? { listInd: item.listInd }
                            : {}),
                        numericByType: true,
                    });
                    continue;
                }
                let result = extractComparableValue({
                    component,
                    componentInfoObjects,
                    propName: dependencyValues.propName,
                    sortVectorsBy: dependencyValues.sortVectorsBy,
                    sortByComponent: dependencyValues.sortByComponent,
                });
                if (result === null) {
                    continue;
                }
                // `numericByType` records what the *component* is, not what
                // the list turned out to be: a `<number>` says yes even when
                // its content does not parse and its value is `NaN`. That is
                // what lets a consumer tell a malformed number from a
                // `<text>NaN</text>`, which are otherwise identical here —
                // both compare as the text `NaN`.
                listValues.push({
                    ...result.value,
                    ...(typeof item === "object"
                        ? { listInd: item.listInd }
                        : {}),
                    numericByType: result.stillNumeric,
                });
                if (!result.stillNumeric) {
                    allAreNumeric = false;
                }
            }

            return { setValue: { listValues, allAreNumeric } };
        },
    };

    return stateVariableDefinitions;
}

/**
 * Whether the child `component` for `item`, one of
 * `componentIndicesForValues`, is missing (VALUES-1.2): a `_missing` (a reference
 * that names nothing), a tag of something missing (`valueMissing`), a math
 * holding only missing children (`contentMissing`), or, for an entry of a
 * list, a blank entry (`entriesMissing`).
 */
function valueIsMissing(item, component, dependencyValues) {
    if (typeof item === "object") {
        return Boolean(
            dependencyValues[`listMissing${item.componentIdx}`]?.[item.listInd],
        );
    }
    return (
        component.componentType === "_missing" ||
        Boolean(component.stateValues?.valueMissing) ||
        Boolean(component.stateValues?.contentMissing)
    );
}

/**
 * A dependency on property `name` of the entry `item` of a list component
 * (`{ componentIdx, listInd }`), read as `$l[2].name` reads it.
 */
function entryPropertyDependency(item, name) {
    return {
        dependencyType: "stateVariableFromUnresolvedPath",
        componentIdx: item.componentIdx,
        unresolvedPath: [
            {
                name: "",
                index: [{ value: [`${item.listInd + 1}`] }],
            },
            { name, index: [] },
        ],
        variablesOptional: true,
        publicStateVariablesOnly: true,
        returnAsComponentObject: true,
    };
}

/**
 * The coordinate a point or vector of `componentType` is compared by
 * (`x1`, or `tailX1` for a vector with `sortVectorsBy="tail"`), as
 * `extractComparableValue` reads it; `undefined` for another type.
 */
function entryCoordinateName({
    componentType,
    componentInfoObjects,
    sortVectorsBy = "displacement",
    sortByComponent = 1,
}) {
    const isVector = componentInfoObjects.isInheritedComponentType({
        inheritedComponentType: componentType,
        baseComponentType: "vector",
    });
    const isPoint = componentInfoObjects.isInheritedComponentType({
        inheritedComponentType: componentType,
        baseComponentType: "point",
    });
    if (!isPoint && !isVector) {
        return undefined;
    }
    return isVector && sortVectorsBy !== "displacement"
        ? `tailX${sortByComponent}`
        : `x${sortByComponent}`;
}

/**
 * The comparable form of a value that did not come from a child component —
 * in practice, one value of the `target` attribute of `<indexOf>` /
 * `<searchSorted>` or of `<tally>`'s `categories`. Each is a
 * `_componentListWithSelectableType` and so yields a list whose entries can
 * each be a number, a string, a math-expression or a boolean.
 */
export function comparableValueFromRaw(value) {
    if (value === null || value === undefined) {
        return null;
    }
    if (typeof value === "number") {
        return {
            numericalValue: value,
            textValue: String(value),
            isNumeric: true,
            ...numberBlankMark(value),
        };
    }
    if (typeof value === "string") {
        return { numericalValue: NaN, textValue: value, isNumeric: false };
    }
    if (typeof value === "boolean") {
        return {
            numericalValue: NaN,
            textValue: String(value),
            isNumeric: false,
        };
    }
    if (typeof value.evaluate_to_constant === "function") {
        let numericalValue = value.evaluate_to_constant();
        return {
            numericalValue,
            textValue: value.toString(),
            isNumeric: isRealNumber(numericalValue),
            ...blankMark(value),
        };
    }
    return { numericalValue: NaN, textValue: String(value), isNumeric: false };
}

/**
 * Whether every bracket in a token is closed by its own kind, in order.
 *
 * Only a rejection is meaningful: balanced delimiters say nothing about
 * whether the token names a point or vector, which the parser still decides.
 */
function delimitersBalanced(token) {
    const closerFor = { ")": "(", "]": "[", "}": "{" };
    const open = [];

    for (const character of token) {
        if (character === "(" || character === "[" || character === "{") {
            open.push(character);
        } else if (character in closerFor) {
            if (open.pop() !== closerFor[character]) {
                return false;
            }
        }
    }

    return open.length === 0;
}

/**
 * The type that text beside the components among `children` is read as: the
 * one type of value they are (`number`, `math`, `text`, `boolean`, `point`
 * or `vector`; a `<number>` beside a `<math>` is a math), or `undefined`
 * when they are not of one of those. A reference among them, whose type is
 * not known here, is not read.
 */
function typeOfComponents(children, componentInfoObjects) {
    const kinds = new Set();
    for (const child of children) {
        if (typeof child === "string") {
            continue;
        }
        if (child.extending) {
            // a reference, whose type is not known here
            continue;
        }
        const kind =
            ["number", "math", "text", "boolean", "point", "vector"].find(
                (base) =>
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: child.componentType,
                        baseComponentType: base,
                    }),
            ) ??
            // an input, which stands for what it holds (D46)
            inputValueType(child.componentType, componentInfoObjects);
        if (kind === undefined) {
            return undefined;
        }
        kinds.add(kind);
    }
    if (kinds.size === 1) {
        return [...kinds][0];
    }
    if (kinds.size === 2 && kinds.has("number") && kinds.has("math")) {
        return "math";
    }
    return undefined;
}

/**
 * The type of the value an input of `componentType` stands for (`math`,
 * `text` or `boolean`; D46, `utils/componentKinds.ts`), or `undefined` for a
 * component that isn't an input, an input holding an object (a
 * `<subsetOfRealsInput>`), or one whose value's type isn't known at load.
 */
function inputValueType(componentType, componentInfoObjects) {
    const kind = kindOfComponentType(componentType, componentInfoObjects);
    return kind?.kind === "value" ? kind.type : undefined;
}

/**
 * The value the input `component` stands for (D46), and the type it is
 * compared as: the type of its value known at load (`inputValueType`), or,
 * for an input whose value's type is decided as it runs (a `<slider>`, or a
 * `<choiceInput>`, whose values are texts), the type of the value it has.
 * `undefined` for a component that isn't an input.
 */
function valueOfInput(component, componentInfoObjects) {
    const componentClass =
        componentInfoObjects.allComponentClasses[component.componentType];
    if (!componentClass?.isValue) {
        return undefined;
    }
    let value = component.stateValues.value;
    if (value === undefined && component.stateValues.selectedValues) {
        value = component.stateValues.selectedValues.join(", ");
    }
    const componentType =
        inputValueType(component.componentType, componentInfoObjects) ??
        (typeof value === "number"
            ? "number"
            : typeof value === "string"
              ? "text"
              : typeof value === "boolean"
                ? "boolean"
                : value instanceof me.class
                  ? "math"
                  : undefined);
    return componentType === undefined ? undefined : { componentType, value };
}

/**
 * Whether the piece of text `text`, beside components of the type `type`
 * (`typeOfComponents`), reads as that type: a `<point>` or `<vector>` only
 * from text with coordinates (`(3, 4)`, not `3`), and a `<boolean>` only from
 * `true` or `false`, as a `<booleanList>` reads its text. Any text reads as a
 * number, math or text. Text that doesn't is an item of a type of its own,
 * a math, as text with no `type` is, so that the `<sort>` or `<shuffle>`
 * holding it is an error (`doenet-e0076`, LISTS-2.5).
 */
function textReadsAsType(text, type) {
    if (type === "boolean") {
        return /^(true|false)$/i.test(text.trim());
    }
    if (type === "point" || type === "vector") {
        if (!delimitersBalanced(text)) {
            return false;
        }
        let tree;
        try {
            tree = textToAst.convert(text);
        } catch (e) {
            return false;
        }
        const hasCoordinates = (tree) =>
            Array.isArray(tree) &&
            (["tuple", "vector"].includes(tree[0]) ||
                tree.slice(1).some(hasCoordinates));
        return hasCoordinates(tree);
    }
    return true;
}

/**
 * Sugar shared by the components that read their children as a list of typed
 * values — `<sort>`, `<sortIndices>`, `<shuffle>` and the index-returning and
 * counting operators: bare strings are split into entries by the rule for
 * lists (commas if there is one, spaces otherwise) and wrapped in the
 * component type named by the `type` attribute.
 *
 * Without a `type` the pieces of text are maths (D46 part 1 item 8, amended
 * December 2026), as they are in a `<list>`, a `<repeat>`'s `for`,
 * `<select>` and `<answer>`: one rule for text pieces everywhere.
 * `<sort>10 9 x</sort>` is the maths `9, 10, x`, `<sort>(3,4) (1,2)</sort>`
 * two tuples, and `<sort>banana apple</sort>` the maths `a p p l e` and
 * `b a n a n a`: words are texts only with `type="text"`. A number is not
 * detected: `1/3` stays the math `1/3`, and what a piece is does not flip
 * as another piece changes. Beside components of one type, the text is read
 * as theirs (`typeOfComponents`). A `type` naming something that is not one of the four readings is reported —
 * naming `componentName`, so the author sees the tag they actually wrote — and
 * then dropped, leaving the children to be read as though it had not been
 * written.
 */
export function returnBreakStringsIntoTypeSugarInstruction(
    componentName,
    { allowComponents = false } = {},
) {
    function breakStringsMacrosIntoTypeBySpaces({
        matchedChildren,
        componentAttributes,
        componentInfoObjects,
        nComponents,
        stateIdInfo,
    }) {
        const diagnostics = [];
        // Only if all children are strings or macros, or, with
        // `allowComponents`, if there is text beside the components: the
        // text of `<sort><number>$x</number> 3 1</sort>` is read as the
        // values it holds, rather than left out as text the `<sort>` can't
        // take (#2525 item 3).
        const onlyStringsAndMacros = matchedChildren.every(
            (child) =>
                typeof child === "string" ||
                (child.extending && "Ref" in child.extending),
        );
        const textBesideComponents =
            allowComponents &&
            matchedChildren.some(
                (child) => typeof child === "string" && /\S/.test(child),
            );
        if (!onlyStringsAndMacros && !textBesideComponents) {
            return { success: false };
        }

        let type = componentAttributes.type?.value;

        // A type that is not one of the four is reported and then dropped, so
        // the children are read exactly as they would be with no `type` at
        // all. Replacing it with `math` instead read them as maths, which is
        // how `<tally type="txt">apple fig apple</tally>` came to report its
        // categories as `a p p l e` and `f i g`.
        //
        // Only the children. An invalid `type` still reaches `categories` and
        // `target`, which resolve it separately and do replace it — the
        // deferred `_componentWithSelectableType` half of #1825 — so
        // `<tally type="txt" categories="apple fig">` is unaffected by the
        // drop and still counts nothing.
        if (type && !["math", "text", "number", "boolean"].includes(type)) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0145",
                    args: { type, component: componentName },
                }),
            );
            type = undefined;
        }

        // The type of the components the text is beside, when it is read as
        // theirs.
        let typeOfComponentsBeside;
        if (!type && textBesideComponents) {
            // Text beside components of one type is read as that type, as
            // an authored list reads it (`<sort><math>d</math> a</sort>`
            // reads `a` as a math, `<sort><number>$x</number> 3 1</sort>`
            // reads numbers), rather than as a math, which would mix two
            // types (LISTS-2.5). A piece that doesn't read as that type (`3`
            // beside `<point>`s) is a math, as text with no `type` is.
            type = typeOfComponentsBeside = typeOfComponents(
                matchedChildren,
                componentInfoObjects,
            );
        }

        if (!type) {
            // Nothing but references (and the blanks and commas between
            // them), so there is nothing for a type to say.
            if (
                !matchedChildren.some(
                    (child) =>
                        typeof child === "string" && /[^\s,]/.test(child),
                )
            ) {
                return { success: false, diagnostics };
            }
            // Pieces of text are maths (D46 part 1 item 8).
            type = "math";
        }

        // Break the children into entries by the rule for lists and wrap the
        // pieces of text with `type`.
        //
        // Reference children are passed through untouched rather than wrapped.
        // Wrapping one collapses a referenced list into the single string it
        // renders as: `<sort type="text">$names Z</sort>` would sort the two
        // values "Ann, Bob" and "Z" instead of the three names, and
        // `<indexOf type="text" target="Bob">$names Z</indexOf>` could not find
        // Bob at all. `type` exists to say what bare strings should become; a
        // referenced component already carries a type of its own.
        const groupIntoListEntries = returnGroupIntoListEntriesOfComponentType({
            componentType: type,
            forceComponentType: false,
            componentNameForDiagnostics: componentName,
            ...(typeOfComponentsBeside
                ? {
                      componentTypeOfText: (text) =>
                          textReadsAsType(text, typeOfComponentsBeside)
                              ? typeOfComponentsBeside
                              : "math",
                  }
                : {}),
        });
        const result = groupIntoListEntries({
            matchedChildren,
            componentInfoObjects,
            nComponents,
            stateIdInfo,
        });
        diagnostics.push(...result.diagnostics);

        if (result.success) {
            // A component made from a piece of text alone records the text,
            // which a `<sort>` or `<shuffle>` made a list reads itself
            // (`utils/dast/listForms.ts`).
            for (const child of result.newChildren) {
                if (
                    typeof child === "object" &&
                    !matchedChildren.includes(child) &&
                    child.children.length > 0 &&
                    child.children.every((piece) => typeof piece === "string")
                ) {
                    child.doenetAttributes.textPiece = child.children
                        .join("")
                        .trim();
                }
            }
            return {
                success: true,
                newChildren: result.newChildren,
                nComponents: result.nComponents,
                diagnostics,
            };
        } else {
            return { success: false };
        }
    }

    return { replacementFunction: breakStringsMacrosIntoTypeBySpaces };
}
