import AuthoredValueList, { entryChildIndices } from "./AuthoredValueList";
import me from "math-expressions";
import {
    convertValueToMathExpression,
    returnTextStyleDescriptionDefinitions,
    vectorOperators,
} from "@doenet/utils";
import {
    evaluateToNumber,
    isUnspecifiedComponentValue,
    coordinatesValueOf,
    editKeepsDimension,
    numCoordinatesOf,
} from "../../utils/math";
import { parseMathText } from "../MathList";
import { arrayKeysInFirstWriteOrder } from "../../utils/firstWriteOrder";
import {
    contentDiagnosticsFromValue,
    isNotCoordinates,
} from "../../utils/coordinateContent";
import { levelFromSource } from "../../utils/decidedByDoenetML";

/**
 * Base class for the lists of graphical objects an author writes out:
 * `<pointList>` and `<vectorList>` (Doenet/DoenetML#2162). Each is a list
 * component (`AuthoredValueList`) holding the math of each entry's
 * coordinates (a point's `coords`, a vector's displacement), which a parent
 * reads, and the viewer draws, as one point or vector per entry, dragged
 * entry by entry.
 *
 * The list's number of dimensions is the largest among the entries
 * (`numDimensions`). A point keeps its own beside points of another
 * dimension (D53 item 1); a vector list's entries share the list's, an
 * entry with fewer coordinates having 0 in the others
 * (`entriesHaveListDimensions`).
 *
 * An entry from an authored child (`<point styleNumber="2">` with a
 * `<label>`, or the point a reference `$P` copies) is drawn with the child's
 * label and style, and whether it is hidden, fixed or draggable
 * (`entryChildren`, `listEntryChildRendererVariables`); the other entries are
 * drawn as a point or vector with no attributes is. A click or focus on an
 * entry from a child is the child's (`performOnEntryChild`).
 *
 * The array `points` or `vectors` holds the coordinates of each entry, by
 * entry and coordinate (`pointX2_1`), for the components that take a list
 * as an attribute (`vertices`, `through`); a write to it goes to the entry.
 */
export default class GraphicalValueList extends AuthoredValueList {
    static componentType = "_graphicalValueList";

    // The values a parent reads are the coordinates, held as one math per
    // entry, which a parent that takes maths reads as it reads a point.
    static additionalSchemaChildren = ["string", "math"];

    // The array, by entry and coordinate, that a component taking the list
    // as an attribute reads (`points`), the prefix of one coordinate of it
    // (`pointX`), and the state variable a shadowed array of that form
    // populates.
    static coordinatesArrayName = undefined;
    static coordinatesArrayPrefix = undefined;

    // Whether each entry has the list's number of dimensions, a coordinate
    // it does not have being 0, as a vector list's entries do, their tails
    // and heads computed with it. Otherwise an entry keeps its own, as a
    // point does beside points of another dimension (D53 item 1), and a
    // coordinate it does not have is 0 only in the array of coordinates by
    // entry and coordinate (`points`).
    static entriesHaveListDimensions = false;

    /**
     * The variables the renderer of an entry reads that, for an entry from
     * an authored child, are the child's. Each is an array of the list with
     * one value per entry (`entryVariableName`): the child's, or the list's
     * variable of that name.
     */
    static get listEntryChildRendererVariables() {
        return [
            "applyStyleToLabel",
            "maskLabel",
            "layer",
            "draggable",
            "labelPosition",
            "showCoordsWhenDragging",
            "controlOrder",
            "disabled",
            "fixLocation",
            "selectedStyle",
            "label",
            "labelHasLatex",
            "labelFromParent",
            "labelForGraph",
            "hideOffGraphIndicator",
        ];
    }

    /**
     * The attributes a component made from one entry (`$c[1]` in a graph,
     * `<point extend="$c[1]"/>`) takes from the entry's source, as the copy
     * of the source it stood for did, with the array of the list holding
     * each, an entry per entry, and the value the attribute has when the
     * source does not stop the entry being dragged by it. A linked component
     * reads `fixed` and `fixLocation` from the list instead
     * (`listEntrySourceVariables`); an unlinked copy
     * (`<point copy="$c[1]"/>`) takes them as written on the list or the
     * entry's source (`writtenEntryAttributeComponent`).
     */
    static entrySourceAttributeArrays = Object.freeze({
        draggable: { arrayName: "entrySourceDraggables", defaultValue: true },
    });

    /**
     * The variables of the entry's source that a component made from one
     * entry reads from the list (`listEntrySourceVariables` in the values
     * array's shadowing instructions, read through `listEntrySource` by
     * `utils/label.ts` and `utils/listEntrySource.ts`), with the array of the
     * list holding each: the label, which is not an attribute it could take,
     * and `fixed` and `fixLocation`, which it reads alongside its parent's
     * (`BaseComponent`), as an attribute holding them would override its
     * parent's even where the source sets neither (`Copy.js` gives a linked
     * component no attribute for a variable it reads here).
     */
    static get listEntrySourceVariables() {
        return {
            label: entryVariableName("label"),
            labelHasLatex: entryVariableName("labelHasLatex"),
            fixed: "entryFixed",
            fixLocation: entryVariableName("fixLocation"),
        };
    }

    /**
     * The arrays of the list holding `fixed` and `fixLocation` of each
     * entry's source, which a reference to one entry or to a property of one
     * (`$c[1]`, `$pl[1].x`) reads (#2239).
     */
    static get listEntryContextArrays() {
        const { fixed, fixLocation } = this.listEntrySourceVariables;
        return { fixed, fixLocation };
    }

    // How an entry of a list of graphical objects is drawn when it is not
    // an authored child, as a point or vector with no attributes is.
    static get listEntryRendererDefaults() {
        return {
            applyStyleToLabel: () => false,
            maskLabel: () => false,
            layer: () => 0,
            draggable: () => true,
            labelPosition: () => "upperright",
            showCoordsWhenDragging: () => true,
            controlOrder: () => 0,
            label: () => "",
            labelHasLatex: () => false,
            labelFromParent: () => false,
            labelForGraph: () => "",
        };
    }

    /**
     * The definitions of the descriptions of a style that a point or vector
     * has (`styleDescription`, `textColor`), which an entry has of the style
     * it is drawn with (`entrySelectedStyle`), in an array of the list with
     * one per entry (`entryVariableName`).
     */
    static returnEntryStyleDescriptionDefinitions() {
        return returnTextStyleDescriptionDefinitions();
    }

    static buildListEntryStateVariables() {
        const variables = super.buildListEntryStateVariables();
        for (const name of [
            ...this.listEntryChildRendererVariables,
            ...Object.keys(this.returnEntryStyleDescriptionDefinitions()),
        ]) {
            variables[name] = entryVariableName(name);
        }
        variables.fixed = "entryFixed";
        return variables;
    }

    /**
     * The variables whose change queues an update of the list's renderer,
     * keyed by name (`Core.rendererVariablesOf`): its own renderer
     * variables, and the variables of the list its entries' renderers read
     * (`listEntryStateVariables`, as
     * `RendererInstructionBuilder.listEntryRendererState` reads them). So an
     * entry is drawn again when its tail, or the label or style of the child
     * it is from, changes without its value changing.
     */
    get rendererVariables() {
        const listClass = this.constructor;
        let variables = rendererVariablesOfListClass.get(listClass);
        if (variables === undefined) {
            const classes = this.componentInfoObjects.allComponentClasses;
            const rendererVariablesOf = (componentClass) =>
                componentClass.returnStateVariableInfo({
                    onlyForRenderer: true,
                }).stateVariableDescriptions;
            variables = { ...rendererVariablesOf(listClass) };
            for (const name of [
                ...Object.keys(
                    rendererVariablesOf(
                        classes[listClass.listEntryComponentType],
                    ),
                ),
                ...listClass.listEntryAdditionalRendererVariables,
            ]) {
                const listVariable = listClass.listEntryStateVariables[name];
                if (listVariable !== undefined) {
                    variables[listVariable] = true;
                }
            }
            rendererVariablesOfListClass.set(listClass, variables);
        }
        return variables;
    }

    static get listPerEntryVariables() {
        return [
            ...super.listPerEntryVariables,
            ...this.listEntryChildRendererVariables.map(entryVariableName),
            ...Object.keys(this.returnEntryStyleDescriptionDefinitions()).map(
                entryVariableName,
            ),
            "entryFixed",
        ];
    }

    // Text the list reads itself is a piece in one pair of parentheses
    // (`(1, 2)`), whose coordinates it splits at the commas; other text
    // (`(1, 2) + (3, 4)`) is made a point or vector by sugar, which reads
    // such an expression.
    static keepsTextPiece(text) {
        return isOneParenthesizedGroup(text.trim());
    }

    // A piece of text is the math it is read as, with its coordinates as a
    // point's or vector's (`(1, 2)` is the vector of 1 and 2).
    static parseTextPiece(text, settings) {
        return coordinatesValue(parseMathText(text, settings));
    }

    static returnChildGroups() {
        return [...super.returnChildGroups(), ...this.listOtherChildGroups];
    }

    // Child groups that hold no entries.
    static listOtherChildGroups = [];

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.unordered = {
            createComponentOfType: "boolean",
            createStateVariable: "unorderedPrelim",
            defaultValue: false,
            description:
                "Whether the order of items in this list should be treated as unordered (e.g. for matching).",
        };

        return attributes;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        const listClass = this;
        const arrayName = this.listValuesArrayName;
        const componentGroups = this.listChildGroups.map((x) => x.group);
        const coordinatesArrayName = this.coordinatesArrayName;
        const coordinatesArrayPrefix = this.coordinatesArrayPrefix;
        const rowPrefix = this.listEntryComponentType;
        const shadowName = this.primaryStateVariableForDefinition;
        const childRendererVariables = this.listEntryChildRendererVariables;

        // The values of a shadowed array of entries, each the array of its
        // coordinates (a polygon's `vertices`).
        stateVariableDefinitions[shadowName] = {
            defaultValue: null,
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: { [shadowName]: true },
            }),
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: shadowName,
                        value: desiredStateVariableValues[shadowName],
                    },
                ],
            }),
        };

        // What `AuthoredValueList` reads of the shadowed array: each entry
        // as a math, written back in the form the shadowed array has.
        stateVariableDefinitions.listValuesShadow = {
            returnDependencies: () => ({
                shadow: {
                    dependencyType: "stateVariable",
                    variableName: shadowName,
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    listValuesShadow:
                        dependencyValues.shadow?.map(coordinatesValue) ?? null,
                },
            }),
            inverseDefinition: ({
                desiredStateVariableValues,
                dependencyValues,
            }) => ({
                success: true,
                instructions: [
                    {
                        setDependency: "shadow",
                        desiredValue:
                            desiredStateVariableValues.listValuesShadow.map(
                                (value, ind) =>
                                    Array.isArray(
                                        dependencyValues.shadow?.[ind],
                                    )
                                        ? coordinatesOf(value)
                                        : value,
                            ),
                    },
                ],
            }),
        };

        // Where each entry comes from, which its number of dimensions is
        // read from
        const entryNumDimensionsDependencies = () => ({
            entryStructure: {
                dependencyType: "stateVariable",
                variableName: "entryStructure",
            },
            children: {
                dependencyType: "child",
                childGroups: componentGroups,
                variableNames: ["numDimensions"],
                variablesOptional: true,
                skipComponentIndices: true,
            },
            textPieceEntryValues: {
                dependencyType: "stateVariable",
                variableName: "textPieceEntryValues",
            },
            shadow: {
                dependencyType: "stateVariable",
                variableName: "listValuesShadow",
            },
            // the entries written as a whole (D85)
            written: {
                dependencyType: "stateVariable",
                variableName: "entriesWritten",
            },
        });

        // The largest number of dimensions among the entries, 2 when there
        // are none, read from where each entry comes from, as the entries
        // are, so that it does not depend on their values (an entry written
        // as a whole, D85, from the value written).
        stateVariableDefinitions.numDimensions = {
            description:
                "The number of dimensions of the items, the largest among them.",
            public: true,
            shadowVariable: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: entryNumDimensionsDependencies,
            definition({ dependencyValues }) {
                let numDimensions = Math.max(
                    0,
                    ...entrySourceNumDimensions(dependencyValues),
                );
                if (numDimensions === 0) {
                    numDimensions = 2;
                }
                return {
                    setValue: { numDimensions },
                    checkForActualChange: { numDimensions: true },
                };
            },
        };

        // The number of dimensions of each entry, its own, read from where
        // it comes from (D53 item 1), which an edit through the entry keeps
        // even where the entry shows the list's (`entriesHaveListDimensions`)
        stateVariableDefinitions.entryNumDimensions = {
            returnDependencies: entryNumDimensionsDependencies,
            definition: ({ dependencyValues }) => ({
                setValue: {
                    entryNumDimensions:
                        entrySourceNumDimensions(dependencyValues),
                },
            }),
        };

        // Each entry has its own dimension, or every dimension of the list,
        // a coordinate it does not have being 0, for a list whose entries
        // share it (`entriesHaveListDimensions`). A subclass adjusts the
        // values further, as computed and as written (`adjustEntryValues`).
        // The values are the entries' locations (`isLocation`), as are
        // `points` below and a vector list's tails and heads, so
        // `fixLocation` keeps them from being written, as it keeps a
        // point's coordinates.
        stateVariableDefinitions[arrayName] = graphicalEntryValuesDefinition({
            listClass,
            baseValues: stateVariableDefinitions[arrayName],
        });

        // Whether the values are adjusted beyond their number of dimensions
        // (`adjustEntryValues`), so that a coordinate is read from the whole
        // value.
        stateVariableDefinitions.entryValuesAdjusted = {
            returnDependencies: () =>
                listClass.entryValueAdjustmentDependencies(),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    entryValuesAdjusted:
                        listClass.entryValuesAreAdjusted(dependencyValues),
                },
            }),
        };

        // The coordinates of each entry, by entry and coordinate, which the
        // components taking the list as an attribute read and write: one
        // coordinate (`pointX2_1`), or all of an entry (`point2`). A
        // coordinate of an entry from an authored child is the child's, so
        // that it depends on that coordinate alone, as a point whose
        // coordinates read the line through it needs.
        stateVariableDefinitions[coordinatesArrayName] = {
            isArray: true,
            isLocation: true,
            numDimensions: 2,
            entryPrefixes: [coordinatesArrayPrefix, rowPrefix],
            stateVariablesDeterminingDependencies: [
                "entryStructure",
                "entryValuesAdjusted",
            ],
            returnEntryDimensions: (prefix) => (prefix === rowPrefix ? 1 : 0),
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === coordinatesArrayPrefix) {
                    // `pointX1_2` is the second coordinate of the first point
                    const indices = varEnding
                        .split("_")
                        .map((x) => Number(x) - 1);
                    if (
                        indices.length !== 2 ||
                        !indices.every((x) => Number.isInteger(x) && x >= 0)
                    ) {
                        return [];
                    }
                    if (
                        arraySize &&
                        !indices.every((x, i) => x < arraySize[i])
                    ) {
                        return [];
                    }
                    // Without the array's size, the keys of a potential
                    // entry.
                    return [String(indices)];
                }
                // `point3` is every coordinate of the third point
                const entryInd = Number(varEnding) - 1;
                if (!(Number.isInteger(entryInd) && entryInd >= 0)) {
                    return [];
                }
                if (!arraySize) {
                    // a potential entry: its first coordinate
                    return [`${entryInd},0`];
                }
                if (entryInd >= arraySize[0]) {
                    return [];
                }
                return Array.from(
                    { length: arraySize[1] },
                    (_, i) => `${entryInd},${i}`,
                );
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === coordinatesArrayName) {
                    // further indices are ignored
                    return propIndex.length === 1
                        ? `${rowPrefix}${propIndex[0]}`
                        : `${coordinatesArrayPrefix}${propIndex[0]}_${propIndex[1]}`;
                }
                if (varName.startsWith(rowPrefix)) {
                    const entryNum = Number(varName.slice(rowPrefix.length));
                    if (Number.isInteger(entryNum) && entryNum > 0) {
                        return `${coordinatesArrayPrefix}${entryNum}_${propIndex[0]}`;
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                numEntries: {
                    dependencyType: "stateVariable",
                    variableName: "numEntries",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [
                    dependencyValues.numEntries,
                    dependencyValues.numDimensions,
                ];
            },
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                const dependenciesByKey = {};
                for (const arrayKey of arrayKeys) {
                    const [entryInd, dim] = arrayKey.split(",").map(Number);
                    const source = stateValues.entryStructure[entryInd];
                    if (
                        source?.componentInd !== undefined &&
                        !stateValues.entryValuesAdjusted
                    ) {
                        dependenciesByKey[arrayKey] = {
                            child: {
                                dependencyType: "child",
                                childGroups: componentGroups,
                                // and, for the first coordinate, the value
                                // a math adapted to the point or vector
                                // gives it (`childNotCoordinates`)
                                variableNames: [
                                    `x${dim + 1}`,
                                    ...(dim === 0 ? ADAPTED_VALUE_NAMES : []),
                                ],
                                variablesOptional: true,
                                ...entryChildIndices(source),
                            },
                        };
                    } else {
                        dependenciesByKey[arrayKey] = {
                            entry: {
                                dependencyType: "stateVariable",
                                variableName: `${listClass.listValuesEntryPrefix}${entryInd + 1}`,
                            },
                        };
                    }
                }
                return { dependenciesByKey };
            },
            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                const coordinates = {};
                for (const arrayKey of arrayKeys) {
                    const dim = Number(arrayKey.split(",")[1]);
                    const dependencyValues = dependencyValuesByKey[arrayKey];
                    if (dependencyValues.child) {
                        const child = dependencyValues.child[0];
                        const x = child?.stateValues[`x${dim + 1}`];
                        // a coordinate the child does not have is 0; a math
                        // child that isn't coordinates (`$m` of `[3,4]`) is
                        // a blank, as its entry is (#2778)
                        coordinates[arrayKey] = child
                            ? x === undefined
                                ? me.fromAst(0)
                                : childNotCoordinates(dependencyValues, dim)
                                  ? me.fromAst("\uff3f")
                                  : convertValueToMathExpression(x)
                            : me.fromAst("\uff3f");
                    } else {
                        coordinates[arrayKey] =
                            // a coordinate the entry does not have is 0
                            dependencyValues.entry === undefined
                                ? me.fromAst("\uff3f")
                                : (coordinatesOf(dependencyValues.entry)[dim] ??
                                  me.fromAst(0));
                    }
                }
                return { setValue: { [coordinatesArrayName]: coordinates } };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                workspace,
            }) {
                // The coordinates of one write can arrive one by one, so
                // those written to an entry that is not a child's are kept
                // in the workspace, and the entry is written all of them
                // each time.
                if (!workspace.coordinatesOfEntries) {
                    workspace.coordinatesOfEntries = {};
                    // the coordinates of each entry not written yet
                    workspace.coordinatesCarried = {};
                }
                const instructions = [];
                const written = {};
                // the first coordinate of the first entry lands last, and
                // wins when two reach one value (D65 decision 2)
                for (const arrayKey of arrayKeysInFirstWriteOrder(
                    desiredStateVariableValues[coordinatesArrayName],
                )) {
                    const value =
                        desiredStateVariableValues[coordinatesArrayName][
                            arrayKey
                        ];
                    const dependencyValues = dependencyValuesByKey[arrayKey];
                    if (!dependencyValues) {
                        continue;
                    }
                    if (dependencyValues.child) {
                        // a blank coordinate of a math child that isn't
                        // coordinates takes no write (INT-1, #2778)
                        if (
                            dependencyValues.child.length === 1 &&
                            !childNotCoordinates(
                                dependencyValues,
                                Number(arrayKey.split(",")[1]),
                            )
                        ) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey].child,
                                desiredValue:
                                    convertValueToMathExpression(value),
                                childIndex: 0,
                                variableIndex: 0,
                            });
                        }
                        continue;
                    }
                    const [entryInd, dim] = arrayKey.split(",").map(Number);
                    if (!workspace.coordinatesOfEntries[entryInd]) {
                        workspace.coordinatesOfEntries[entryInd] =
                            coordinatesOf(dependencyValues.entry);
                        workspace.coordinatesCarried[entryInd] = new Set(
                            workspace.coordinatesOfEntries[entryInd].keys(),
                        );
                    }
                    workspace.coordinatesOfEntries[entryInd][dim] =
                        convertValueToMathExpression(value);
                    workspace.coordinatesCarried[entryInd].delete(dim);
                    written[entryInd] = arrayKey;
                }
                for (const entryInd of arrayKeysInFirstWriteOrder(written)) {
                    const arrayKey = written[entryInd];
                    instructions.push({
                        setDependency: dependencyNamesByKey[arrayKey].entry,
                        desiredValue: vectorOf(
                            workspace.coordinatesOfEntries[entryInd],
                        ),
                    });
                }
                // The coordinates of one entry written with the others as
                // they were: a point's `x` and `y`, written one at a time,
                // write the whole entry each time. Told to the update, which
                // compares writes without them (`EssentialValueWriter`,
                // #2781 decision 5), as for a math's vector.
                const writtenEntries = Object.keys(written);
                let entriesCarried;
                if (writtenEntries.length === 1) {
                    const entryInd = writtenEntries[0];
                    const carried = workspace.coordinatesCarried[entryInd];
                    if (carried.size > 0) {
                        entriesCarried = {
                            entries: [...carried].map((dim) => dim + 1),
                            numEntries:
                                workspace.coordinatesOfEntries[entryInd].length,
                            ownVariables: ["textPieceWrites"],
                            // a child is written only the coordinates set
                            childrenWrittenOnlyWithEntriesSet: true,
                        };
                    }
                }
                return { success: true, instructions, entriesCarried };
            },
        };

        // For each entry from an authored child (or from a list among the
        // children), the child, as `{ componentIdx, listEntryIndex }`, with
        // the values of the variables its renderer reads that the entry
        // takes from it (`listEntryChildRendererVariables`), and its own
        // `fixed`; `null` for another entry. An entry's `hide` is read from
        // its source by `entryPresentation` instead.
        stateVariableDefinitions.entryChildren = {
            shadowVariable: true,
            returnDependencies: () => ({
                entryStructure: {
                    dependencyType: "stateVariable",
                    variableName: "entryStructure",
                },
                children: {
                    dependencyType: "child",
                    childGroups: componentGroups,
                    variableNames: [...childRendererVariables, "fixed"],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues }) {
                const entryChildren = dependencyValues.entryStructure.map(
                    (source) => {
                        const child =
                            source.componentInd === undefined
                                ? undefined
                                : dependencyValues.children[
                                      source.componentInd
                                  ];
                        if (!child) {
                            return null;
                        }
                        return {
                            componentIdx: child.componentIdx,
                            listEntryIndex: child.listEntryIndex,
                            stateValues: { ...child.stateValues },
                        };
                    },
                );
                return { setValue: { entryChildren } };
            },
        };

        // Each variable the renderer of an entry from a child takes from the
        // child, for every entry.
        for (const name of childRendererVariables) {
            const entryName = entryVariableName(name);
            stateVariableDefinitions[entryName] = {
                returnDependencies: () => ({
                    entryChildren: {
                        dependencyType: "stateVariable",
                        variableName: "entryChildren",
                    },
                    listValue: {
                        dependencyType: "stateVariable",
                        variableName: name,
                    },
                }),
                definition: ({ dependencyValues }) => ({
                    setValue: {
                        [entryName]: dependencyValues.entryChildren.map(
                            (child) =>
                                child?.stateValues[name] === undefined
                                    ? dependencyValues.listValue
                                    : child.stateValues[name],
                        ),
                    },
                }),
            };
            if (name === "label") {
                Object.assign(
                    stateVariableDefinitions[entryName],
                    entryLabelWrites(entryName),
                );
            }
        }

        // Each description of an entry's style, as a point or vector
        // describes its own, of the style the entry is drawn with.
        for (const [name, definition] of Object.entries(
            this.returnEntryStyleDescriptionDefinitions(),
        )) {
            const entryName = entryVariableName(name);
            stateVariableDefinitions[entryName] = {
                returnDependencies() {
                    // the entry's style in place of the list's
                    const dependencies = definition.returnDependencies();
                    delete dependencies.selectedStyle;
                    return {
                        ...dependencies,
                        entrySelectedStyle: {
                            dependencyType: "stateVariable",
                            variableName: "entrySelectedStyle",
                        },
                    };
                },
                definition: ({ dependencyValues }) => ({
                    setValue: {
                        [entryName]: dependencyValues.entrySelectedStyle.map(
                            (selectedStyle) =>
                                definition.definition({
                                    dependencyValues: {
                                        ...dependencyValues,
                                        selectedStyle,
                                    },
                                }).setValue[name],
                        ),
                    },
                }),
            };
        }

        // An entry is fixed with the list, and an entry from a child that is
        // fixed is fixed too.
        stateVariableDefinitions.entryFixed = {
            returnDependencies: () => ({
                entryChildren: {
                    dependencyType: "stateVariable",
                    variableName: "entryChildren",
                },
                entriesFixed: {
                    dependencyType: "stateVariable",
                    variableName: "entriesFixed",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    entryFixed: dependencyValues.entryChildren.map(
                        (child) =>
                            dependencyValues.entriesFixed ||
                            Boolean(child?.stateValues.fixed),
                    ),
                },
            }),
        };

        // A component made from one entry (`$c[1]` in a graph, `<point
        // extend="$c[1]"/>`) takes the `draggable` attribute of the entry's
        // source (`entrySourceAttributeArrays`). A linked one reads its
        // label, `fixed` and `fixLocation` from the list
        // (`listEntrySourceVariables`, which `Copy.js` records on the
        // component).
        const attributeArrays = this.entrySourceAttributeArrays;
        for (const [
            attribute,
            { arrayName: sourceArrayName, defaultValue },
        ] of Object.entries(attributeArrays)) {
            stateVariableDefinitions[sourceArrayName] =
                entrySourceAttributeDefinition({
                    attribute,
                    arrayName: sourceArrayName,
                    defaultValue,
                });
        }
        const valuesShadowing =
            stateVariableDefinitions[arrayName].shadowingInstructions;
        stateVariableDefinitions[arrayName].shadowingInstructions = {
            ...valuesShadowing,
            addAttributeComponentsShadowingStateVariables: {
                ...valuesShadowing.addAttributeComponentsShadowingStateVariables,
                ...Object.fromEntries(
                    Object.entries(attributeArrays).map(
                        ([attribute, { arrayName: sourceArrayName }]) => [
                            attribute,
                            { stateVariableToShadow: sourceArrayName },
                        ],
                    ),
                ),
            },
            listEntrySourceVariables: this.listEntrySourceVariables,
        };

        // Whether an entry that leaves the graph is shown by an indicator at
        // its edge, as for a point in the graph.
        stateVariableDefinitions.hideOffGraphIndicator = {
            returnDependencies: () => ({
                graphAncestor: {
                    dependencyType: "ancestor",
                    componentType: "graph",
                    variableNames: ["hideOffGraphIndicators"],
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    hideOffGraphIndicator: Boolean(
                        dependencyValues.graphAncestor?.stateValues
                            .hideOffGraphIndicators,
                    ),
                },
            }),
        };

        return stateVariableDefinitions;
    }

    /**
     * The dependencies `adjustEntryValues` reads, as global dependencies of
     * the array of values.
     */
    static entryValueAdjustmentDependencies() {
        return {};
    }

    /**
     * Whether `adjustEntryValues`, given its dependencies, changes values.
     */
    static entryValuesAreAdjusted(dependencyValues) {
        return false;
    }

    /**
     * Adjust the values of entries (`{ [index]: value }`, each with the
     * list's number of dimensions) in place, as computed and as written.
     */
    static adjustEntryValues(entries, dependencyValues) {}

    /**
     * Whether the entry `listEntryIndex` takes an action of the renderer
     * that drags it: it is neither fixed nor undraggable.
     */
    async entryCanBeDragged(listEntryIndex, draggableVariable = "draggable") {
        if (!Number.isInteger(listEntryIndex)) {
            return false;
        }
        const fixed = (await this.stateValues.entryFixed)[listEntryIndex];
        const draggable = (
            await this.stateValues[entryVariableName(draggableVariable)]
        )?.[listEntryIndex];
        return fixed === false && draggable !== false;
    }

    /**
     * A click or focus on entry `listEntryIndex`. For an entry from a child,
     * the child's own action (`actionName`), with the entry's index when the
     * child is a list, which fires what is chained to the child. Then, if the
     * list has the entry and it is not fixed, the actions chained to the
     * entry (`$pl[2]`) and to the list (`$pl`; `triggerChainedActions`).
     */
    async performOnEntryChild({ actionName, triggeringAction, args }) {
        const {
            listEntryIndex,
            actionId,
            gestureId,
            sourceInformation = {},
        } = args;
        const skipRendererUpdate = args.skipRendererUpdate ?? false;
        // An entry the list does not have (a `<callAction>` naming `$pl[5]`
        // of two) has no `entryFixed` and fires nothing.
        const firesEntryChain =
            triggeringAction !== undefined &&
            (await this.stateValues.entryFixed)[listEntryIndex] === false;
        const child = (await this.stateValues.entryChildren)[listEntryIndex];
        if (child) {
            const { listEntryIndex: _, ...childArgs } = args;
            await this.coreFunctions.performAction({
                componentIdx: child.componentIdx,
                actionName,
                args: {
                    ...childArgs,
                    componentIdx: child.componentIdx,
                    ...(child.listEntryIndex === undefined
                        ? {}
                        : { listEntryIndex: child.listEntryIndex }),
                    // the renderers are updated once, after the entry's chain
                    ...(firesEntryChain ? { skipRendererUpdate: true } : {}),
                },
            });
        }
        if (firesEntryChain) {
            await this.coreFunctions.triggerChainedActions({
                triggeringAction,
                componentIdx: this.componentIdx,
                listEntryIndex,
                actionId,
                gestureId,
                sourceInformation,
                skipRendererUpdate,
            });
        }
    }
}

/**
 * The array of values `baseValues` of a list of graphical objects, each
 * entry the math of its coordinates, given every dimension of the list (a
 * coordinate it does not have is 0) for a list whose entries share it
 * (`entriesHaveListDimensions`), and adjusted further by the list class
 * (`adjustEntryValues`), as computed and as written. The values are the entries' locations
 * (`isLocation`), so `fixLocation` keeps them from being written, as it
 * keeps a point's coordinates.
 */
export function graphicalEntryValuesDefinition({ listClass, baseValues }) {
    const arrayName = listClass.listValuesArrayName;
    return {
        ...baseValues,
        isLocation: true,
        returnArrayDependenciesByKey(args) {
            const dependencies = baseValues.returnArrayDependenciesByKey(args);
            dependencies.globalDependencies = {
                ...dependencies.globalDependencies,
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
                // whether the children are written in the DoenetML, for the
                // level of `doenet-i0053` (DIAG-2)
                childrenDecidedByDoenetML: {
                    dependencyType: "decidedByDoenetML",
                    childGroups: listClass.listChildGroups.map((x) => x.group),
                },
                ...listClass.entryValueAdjustmentDependencies(),
            };
            return dependencies;
        },
        arrayDefinitionByKey(args) {
            const result = baseValues.arrayDefinitionByKey(args);
            const entries = result.setValue[arrayName];
            const { numDimensions } = args.globalDependencyValues;
            // An entry that is a math (`$m` of `[3,4]` in `<pointList>$m
            // (1,2)</pointList>`) whose value is an array, a set or an
            // interval isn't coordinates: a blank, with the `doenet-i0053`
            // a point written there gives (#2778). A point or vector entry
            // already judges its own.
            const conditionDiagnosticsByKey = {};
            for (const arrayKey in entries) {
                const notCoordinates = mathEntryNotCoordinates(
                    args,
                    arrayKey,
                    entries[arrayKey],
                );
                if (notCoordinates === undefined) {
                    continue;
                }
                conditionDiagnosticsByKey[arrayKey] = notCoordinates
                    ? contentDiagnosticsFromValue({
                          componentType: listClass.componentType,
                          value: convertValueToMathExpression(
                              entries[arrayKey],
                          ),
                          written: [],
                          sizeFromValue: false,
                          namesNothing: false,
                          entryOfList: true,
                          level: levelFromSource(
                              args.globalDependencyValues
                                  .childrenDecidedByDoenetML,
                          ),
                      })
                    : [];
                if (notCoordinates) {
                    entries[arrayKey] = me.fromAst("\uff3f");
                }
            }
            if (Object.keys(conditionDiagnosticsByKey).length > 0) {
                result.conditionDiagnosticsByKey = conditionDiagnosticsByKey;
            }
            for (const arrayKey in entries) {
                entries[arrayKey] = listClass.entriesHaveListDimensions
                    ? withNumDimensions(entries[arrayKey], numDimensions)
                    : coordinatesValue(entries[arrayKey]);
            }
            listClass.adjustEntryValues(entries, args.globalDependencyValues);
            return result;
        },
        async inverseArrayDefinitionByKey(args) {
            const { numDimensions } = args.globalDependencyValues;
            // A coordinate the write leaves unspecified (a copy of an
            // entry writing one coordinate at a time) keeps the value
            // it has, or was given earlier in the same write.
            if (!args.workspace.writtenEntries) {
                args.workspace.writtenEntries = {};
            }
            const written = args.workspace.writtenEntries;
            // The entries an earlier piece of the same write was refused for
            if (!args.workspace.refusedEntries) {
                args.workspace.refusedEntries = {};
            }
            const refused = args.workspace.refusedEntries;
            const desired = {};
            for (const [arrayKey, value] of Object.entries(
                args.desiredStateVariableValues[arrayName],
            )) {
                if (refused[arrayKey]) {
                    return { success: false };
                }
                // an entry that is blank as it isn't coordinates (a math
                // holding an array) takes no write (INT-1, #2778)
                if (
                    mathEntryNotCoordinates(
                        args,
                        arrayKey,
                        args.dependencyValuesByKey[arrayKey]?.child?.[0]
                            ?.stateValues.value,
                    )
                ) {
                    return { success: false };
                }
                const before = (await args.stateValues[arrayName])[arrayKey];
                const current = written[arrayKey] ?? before;
                // An edit can't change an entry's dimension (INT-1, D85
                // item 6): more or fewer coordinates snap back, rather than
                // keeping the first ones or filling in zeros. An entry's
                // dimension is its own (D53 item 1), or the list's for a
                // list whose entries share it.
                // An entry showing the list's dimension is written its own
                // coordinates.
                let entry = coordinatesValue(
                    coordinatesValueOf(convertValueToMathExpression(value)),
                );
                let ownNumDimensions = coordinatesOf(current).length;
                let keepsDimension;
                if (listClass.entriesHaveListDimensions) {
                    ownNumDimensions = (
                        await args.stateValues.entryNumDimensions
                    )[arrayKey];
                    keepsDimension = entryEditKeepsOwnDimension(
                        entry,
                        ownNumDimensions,
                        numDimensions,
                    );
                } else {
                    keepsDimension = editKeepsDimension(
                        entry,
                        ownNumDimensions,
                    );
                }
                if (!keepsDimension) {
                    // A write split by coordinate (`$S.displacement` of a
                    // vector `S` copying the entry) is refused whole: the
                    // pieces after this one too, and the coordinates an
                    // earlier piece wrote snap back, the entry written the
                    // value it had before the write.
                    refused[arrayKey] = true;
                    if (written[arrayKey] === undefined) {
                        return { success: false };
                    }
                    entry = before;
                } else if (hasUnspecifiedCoordinate(entry)) {
                    entry = withSpecifiedCoordinates(entry, current);
                }
                if (listClass.entriesHaveListDimensions) {
                    entry = withNumDimensions(entry, ownNumDimensions);
                }
                written[arrayKey] = entry;
                desired[arrayKey] = entry;
            }
            listClass.adjustEntryValues(desired, args.globalDependencyValues);
            return baseValues.inverseArrayDefinitionByKey({
                ...args,
                desiredStateVariableValues: {
                    ...args.desiredStateVariableValues,
                    [arrayName]: desired,
                },
            });
        },
    };
}

/**
 * Whether `value`, written to an entry of `ownNumDimensions` dimensions of a
 * list whose entries show the list's `numDimensions`
 * (`entriesHaveListDimensions`), keeps the entry's own dimension (INT-1,
 * D85 item 6): it gives the entry's own coordinates, or the entry's as the
 * list shows them, those past its own being 0 or left unspecified. Each
 * entry, from a `<vector>` or from text, keeps its own dimension beside
 * entries of another (D53 item 1).
 */
export function entryEditKeepsOwnDimension(
    value,
    ownNumDimensions,
    numDimensions,
) {
    const numEntries = numCoordinatesOf(value);
    if (numEntries === ownNumDimensions) {
        return true;
    }
    if (numEntries !== numDimensions || numEntries < ownNumDimensions) {
        return false;
    }
    return coordinatesOf(value)
        .slice(ownNumDimensions)
        .every(
            (x) => isUnspecifiedComponentValue(x) || x.equals(me.fromAst(0)),
        );
}

/** `rendererVariables` of each list class, made once per class. */
const rendererVariablesOfListClass = new WeakMap();

/**
 * What makes the list's `entryLabel` (`entryName`) take a write: a write to
 * an entry's label (`<textInput bindValueTo="$c[1].label"/>`, of a
 * `<collect>` or a `<pointList>`) goes to the label of the component the
 * entry comes from (`entryChildren`), as one to `$P.label` does, or, for an
 * entry of a list among the sources, to that list's entry (#2521). An entry
 * from no component takes none.
 */
function entryLabelWrites(entryName) {
    return {
        stateVariablesDeterminingDependencies: ["entryChildren"],
        returnDependencies({ stateValues }) {
            const dependencies = {
                entryChildren: {
                    dependencyType: "stateVariable",
                    variableName: "entryChildren",
                },
                listValue: {
                    dependencyType: "stateVariable",
                    variableName: "label",
                },
            };
            for (const [ind, child] of (
                stateValues.entryChildren ?? []
            ).entries()) {
                if (typeof child?.componentIdx === "number") {
                    dependencies[`source${ind}`] = {
                        dependencyType: "stateVariable",
                        componentIdx: child.componentIdx,
                        variableName: Number.isInteger(child.listEntryIndex)
                            ? entryName
                            : "label",
                        variablesOptional: true,
                    };
                }
            }
            return dependencies;
        },
        inverseDefinition({ desiredStateVariableValues, dependencyValues }) {
            const desired = desiredStateVariableValues[entryName];
            const instructions = [];
            for (const key in desired) {
                const ind = Number(key);
                const child = dependencyValues.entryChildren[ind];
                if (!(`source${ind}` in dependencyValues) || !child) {
                    continue;
                }
                instructions.push({
                    setDependency: `source${ind}`,
                    desiredValue: Number.isInteger(child.listEntryIndex)
                        ? { [child.listEntryIndex]: desired[key] }
                        : desired[key],
                });
            }
            return instructions.length > 0
                ? { success: true, instructions }
                : { success: false };
        },
    };
}

/** The array of a list holding variable `name` of each entry's renderer. */
export function entryVariableName(name) {
    return `entry${name[0].toUpperCase()}${name.slice(1)}`;
}

/**
 * The array `arrayName` of attribute `attribute` of the source of each entry
 * (`entrySourceAttributeArrays`), which a component made from one entry takes
 * as its own attribute (`companionOfEachEntry`): the source's value
 * (`entryChildren`) where it is not `defaultValue`, and otherwise a default,
 * so that the component's attribute is marked as not set.
 */
function entrySourceAttributeDefinition({
    attribute,
    arrayName,
    defaultValue,
}) {
    return {
        isArray: true,
        entryPrefixes: [arrayName.slice(0, -1)],
        companionOfEachEntry: true,
        hasEssential: true,
        shadowingInstructions: {
            createComponentOfType: "boolean",
        },
        returnArraySizeDependencies: () => ({
            numEntries: {
                dependencyType: "stateVariable",
                variableName: "numEntries",
            },
        }),
        returnArraySize({ dependencyValues }) {
            return [dependencyValues.numEntries];
        },
        returnArrayDependenciesByKey: () => ({
            globalDependencies: {
                entryChildren: {
                    dependencyType: "stateVariable",
                    variableName: "entryChildren",
                },
            },
        }),
        arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
            const values = {};
            const defaults = {};
            for (const arrayKey of arrayKeys) {
                const fromSource =
                    globalDependencyValues.entryChildren[arrayKey]?.stateValues[
                        attribute
                    ];
                if (
                    typeof fromSource === "boolean" &&
                    fromSource !== defaultValue
                ) {
                    values[arrayKey] = fromSource;
                } else {
                    defaults[arrayKey] = { defaultValue };
                }
            }
            return {
                setValue: { [arrayName]: values },
                useEssentialOrDefaultValue: { [arrayName]: defaults },
            };
        },
    };
}

/**
 * The variables of a point and of a vector that hold the value of a math
 * adapted to it (`$m` among the children of a list of points or vectors).
 */
const ADAPTED_VALUE_NAMES = ["coordsShadow", "displacementShadow"];

/**
 * Whether coordinate `dim` of an entry of a graphical list that a child is
 * (`dependencyValues` of the array of coordinates by entry and coordinate,
 * `points`) is the blank of a math child whose value isn't coordinates (an
 * array, a set or an interval: `$m` of `[3,4]` in `<line through="$m
 * (1,2)">`): its first coordinate, which would be the whole value. The
 * entry is blank, with `doenet-i0053` (`mathEntryNotCoordinates`), and so
 * is its coordinate here, which takes no write (INT-1, #2778).
 */
export function childNotCoordinates(dependencyValues, dim) {
    const child = dependencyValues.child?.[0];
    if (dim !== 0 || !child) {
        return false;
    }
    return ADAPTED_VALUE_NAMES.some((name) => {
        const value = child.stateValues[name];
        return (
            value !== undefined &&
            value !== null &&
            isNotCoordinates(convertValueToMathExpression(value))
        );
    });
}

/**
 * Whether the entry `arrayKey` of a graphical list, of value `value`, is a
 * math child of the list written as one entry (`$m` in `<pointList>$m
 * (1,2)</pointList>`) whose value isn't coordinates (an array, a set or an
 * interval, `isNotCoordinates`): `undefined` for an entry that isn't a
 * child (a piece of text, which the list makes a point of, an item of a
 * list among the coordinates, or the shadowed values of a copy, whose
 * source reports it). A point or vector child holds no such value.
 */
function mathEntryNotCoordinates(args, arrayKey, value) {
    const source = args.globalDependencyValues.entryStructure?.[arrayKey];
    if (
        source?.componentInd === undefined ||
        source.missing ||
        source.component !== undefined
    ) {
        return undefined;
    }
    // a point or vector child is never one: it blanks such a value itself
    if (!args.dependencyValuesByKey[arrayKey]?.child?.[0]) {
        return undefined;
    }
    return isNotCoordinates(
        value === undefined || value === null
            ? undefined
            : convertValueToMathExpression(value),
    );
}

/**
 * `value`, a math or an array of coordinates, as the math of coordinates a
 * point's `coords` is: a vector of them, or the one coordinate.
 */
export function coordinatesValue(value) {
    // an array of coordinates, not a math's tree that a saved state holds
    if (Array.isArray(value) && typeof value[0] !== "string") {
        return vectorOf(value.map((x) => convertValueToMathExpression(x)));
    }
    const math = convertValueToMathExpression(value);
    const tree = math.tree;
    if (Array.isArray(tree) && vectorOperators.includes(tree[0])) {
        return tree[0] === "vector"
            ? math
            : me.fromAst(["vector", ...tree.slice(1)]);
    }
    return math;
}

/** The coordinates of `value`, the math of a point's coordinates. */
export function coordinatesOf(value) {
    if (value === undefined || value === null) {
        return [];
    }
    const tree = value.tree;
    if (Array.isArray(tree) && vectorOperators.includes(tree[0])) {
        return tree.slice(1).map((x) => me.fromAst(x));
    }
    return [value];
}

/** The math of the coordinates `coordinates`, as `coordinatesValue` makes. */
export function vectorOf(coordinates) {
    if (coordinates.length === 1) {
        return coordinates[0];
    }
    return me.fromAst(["vector", ...coordinates.map((x) => x.tree)]);
}

/**
 * The number of dimensions of each entry of a graphical list, from where it
 * comes from (`entryStructure`): a piece of text, a child, the shadowed
 * values or an entry written as a whole.
 */
function entrySourceNumDimensions({
    entryStructure,
    textPieceEntryValues,
    children,
    shadow,
    written,
}) {
    return entryStructure.map((source) => {
        let n = 1;
        if (source.pieceInd !== undefined) {
            n = numCoordinates(textPieceEntryValues[source.pieceInd]);
        } else if (source.componentInd !== undefined) {
            n = children[source.componentInd]?.stateValues.numDimensions;
        } else if (source.shadowInd !== undefined) {
            n = numCoordinates(shadow?.[source.shadowInd]);
        } else if (source.writtenInd !== undefined) {
            n = numCoordinates(written?.[source.writtenInd]);
        }
        return Number.isFinite(n) ? n : 1;
    });
}

/** The number of coordinates of `value`, a math or an array of them. */
function numCoordinates(value) {
    if (value === undefined || value === null) {
        return 1;
    }
    return coordinatesOf(coordinatesValue(value)).length;
}

/**
 * `value` with `numDimensions` coordinates: the ones it has, then 0.
 */
export function withNumDimensions(value, numDimensions) {
    const coordinates = coordinatesOf(coordinatesValue(value));
    if (coordinates.length === numDimensions) {
        return vectorOf(coordinates);
    }
    const padded = [];
    for (let i = 0; i < numDimensions; i++) {
        padded.push(coordinates[i] ?? me.fromAst(0));
    }
    return vectorOf(padded);
}

/** The coordinates of `value` as numbers, `NaN` where one has no number. */
export function numericalCoordinates(value) {
    return coordinatesOf(value).map((x) => evaluateToNumber(x));
}

/**
 * Whether `text` is one pair of parentheses around the rest (`(1, (2))`,
 * not `(1, 2) + (3, 4)`).
 */
function isOneParenthesizedGroup(text) {
    if (text[0] !== "(" || text[text.length - 1] !== ")") {
        return false;
    }
    let depth = 0;
    for (let i = 0; i < text.length; i++) {
        if (text[i] === "(") {
            depth++;
        } else if (text[i] === ")") {
            depth--;
            if (depth === 0 && i < text.length - 1) {
                return false;
            }
        }
    }
    return depth === 0;
}

/** Whether a coordinate of `value` is unspecified by the write it is in. */
export function hasUnspecifiedCoordinate(value) {
    return coordinatesOf(value).some(isUnspecifiedComponentValue);
}

/**
 * `value` with each coordinate the write leaves unspecified taken from
 * `current`.
 */
export function withSpecifiedCoordinates(value, current) {
    const currentCoordinates = coordinatesOf(current);
    return vectorOf(
        coordinatesOf(value).map((x, i) =>
            isUnspecifiedComponentValue(x)
                ? (currentCoordinates[i] ?? me.fromAst("\uff3f"))
                : x,
        ),
    );
}
