import BaseComponent from "./abstract/BaseComponent";
import { returnPassThroughListItemChildStateVariableDefinitions } from "../utils/listItemChild";
import {
    returnBorderValidValues,
    returnHalignValidValues,
} from "../utils/tabularAttributes";

/**
 * One column of a `<tabular>` or a `<spreadsheet>`.
 *
 * A `<column>` lands at its `colNum` if it has one, and otherwise one past the
 * previous `<column>` (the first at column 1). The rule is the same in both
 * parents, so empty `<column/>` placeholders reach column 3 just as
 * `<column colNum="3"/>` does.
 *
 * The settings are `width`, `hAlign`, `topBorder` and `endBorder`, modeled on
 * PreTeXt's `<col>`, which allows exactly those four as `width`, `hAlign`,
 * `top` and `right`. The two borders are spelled `topBorder` and `endBorder`
 * to match the writing-direction-relative names the rest of the DoenetML
 * tabular vocabulary already uses (see `utils/tabularAttributes.ts`);
 * `endBorder` is PreTeXt's `right` in a left-to-right document.
 *
 * Every setting defaults to `null` rather than to a concrete value, because a
 * column setting is an *override*: the `<tabular>` collects the non-null ones
 * into `columnSpecs` (two `<column>`s on the same column merge, the later
 * non-null value winning), and a cell falls back to its column only after its
 * own attribute has come up empty. For `hAlign` the row is consulted in
 * between (PreTeXt's cell → row → column → tabular order); for `endBorder`
 * there is no row step, because a `<row>` has no trailing-edge border.
 * `topBorder` is not a fallback chain at all — neither a `<cell>` nor a
 * `<row>` has one, and a column's is drawn across the top of that column.
 *
 * In a `<spreadsheet>` a `<column>` may also hold `<cell>`s, which fill that
 * column, and only its `width` is read (into `columnWidths`): Handsontable
 * draws a spreadsheet's alignment and borders itself. A `<tabular>` is built
 * row by row, so it warns about the cells of a `<column>` and ignores them.
 *
 * Neither parent renders a `<column>`: a `<spreadsheet>` draws its cells from
 * `cells`, and a `<tabular>` leaves its `<column>` children out of
 * `childIndicesToRender` and draws its `<colgroup>` from `columnSpecs`. A
 * `<column>` rendered anywhere else (`$sheet.column1` in a paragraph) shows
 * its cells as a block, as it always has.
 */
export default class Column extends BaseComponent {
    static componentType = "column";
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;

    // `<column>` is also accepted inside `<matrix>`, where it sugars into
    // `<matrixColumn>`. Both entries appear in the docs index disambiguated
    // by `displayContext`: this one is `<column> (in a table)`; the
    // matrix-flavored alias (in `Aliases.js`) is `<column> (in a matrix)`.
    static componentDocs = {
        summary:
            "A column of a `<tabular>` or `<spreadsheet>`: its width, alignment and borders, and in a spreadsheet, its cells",
        docsSlug: "column_table",
        displayContext: "in a table",
    };
    static rendererType = "containerBlock";
    static renderChildren = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.colNum = {
            description: "Column number where this column is placed (1-based).",
            createComponentOfType: "text",
            createStateVariable: "colNum",
            defaultValue: null,
            public: true,
        };
        attributes.width = {
            description:
                "Display width of this column. Expressed as a percentage of the width of the tabular layout or spreadsheet so that it survives conversion to PreTeXt.",
            createComponentOfType: "componentSize",
            createStateVariable: "width",
            defaultValue: null,
            public: true,
            highlighted: true,
        };
        attributes.hAlign = {
            description:
                "Horizontal alignment for cells in this column of a tabular layout. Ignored in a spreadsheet.",
            createComponentOfType: "text",
            createStateVariable: "hAlign",
            defaultValue: null,
            public: true,
            highlighted: true,
            toLowerCase: true,
            validValues: returnHalignValidValues(),
        };
        attributes.topBorder = {
            description:
                "Border style for the top edge of this column of a tabular layout. Ignored in a spreadsheet.",
            createComponentOfType: "text",
            createStateVariable: "topBorder",
            defaultValue: null,
            public: true,
            highlighted: true,
            toLowerCase: true,
            validValues: returnBorderValidValues(),
        };
        attributes.endBorder = {
            description:
                "Border style for the trailing edge of this column of a tabular layout: its right edge in a left-to-right document, its left edge in a right-to-left one. Ignored in a spreadsheet.",
            createComponentOfType: "text",
            createStateVariable: "endBorder",
            defaultValue: null,
            public: true,
            highlighted: true,
            toLowerCase: true,
            validValues: returnBorderValidValues(),
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "cells",
                componentTypes: ["cell"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnPassThroughListItemChildStateVariableDefinitions(),
        );

        stateVariableDefinitions.prescribedCellsWithRowNum = {
            returnDependencies: () => ({
                cellChildren: {
                    dependencyType: "child",
                    childGroups: ["cells"],
                    variableNames: ["rowNum"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        prescribedCellsWithRowNum:
                            dependencyValues.cellChildren,
                    },
                };
            },
        };

        // stateVariableDefinitions.cellMaths = {
        //   isArray: true,
        //   entryPrefixes: ["cellMath"],
        //   public: true,
        //   componentType: "math",
        //   returnDependencies: function ({ arrayKeys }) {

        //     if (arrayKeys === undefined) {
        //       return {
        //         cellChildren: {
        //           dependencyType: "child",
        //           childLogicName: "atLeastZeroCells",
        //           variableNames: ["math"],
        //         }
        //       }
        //     } else {
        //       let arrayKey = Number(arrayKeys[0]);

        //       return {
        //         cellChild: {
        //           dependencyType: "child",
        //           childLogicName: "atLeastZeroCells",
        //           variableNames: ["math"],
        //           childIndices: [arrayKey]
        //         }
        //       }
        //     }
        //   },
        //   markStale: function ({ freshnessInfo, changes, arrayKeys }) {
        //     // console.log('mark stale for cellMaths of row')
        //     // console.log(changes);
        //     // console.log(arrayKeys);

        //     let freshByKey = freshnessInfo.cellMaths.freshByKey;

        //     let arrayKey;
        //     if (arrayKeys) {
        //       arrayKey = Number(arrayKeys[0]);
        //     }

        //     if (arrayKey === undefined) {
        //       if (changes.cellChildren) {
        //         if (changes.cellChildren.componentIdentitiesChanged) {
        //           for (let key in freshByKey) {
        //             delete freshByKey[key];
        //           }
        //         } else {
        //           for (let key in changes.cellChildren.valuesChanged) {
        //             delete freshByKey[key];
        //           }
        //         }
        //       }

        //       if (Object.keys(freshByKey).length === 0) {
        //         // asked for entire array and it is all stale
        //         return { fresh: { cellMaths: false } }
        //       } else {
        //         // asked for entire array, but it has some fresh elements
        //         // (we don't know here how many elements cellMaths has,
        //         // so can't determine if completely fresh)
        //         return { partiallyFresh: { cellMaths: true } }
        //       }
        //     } else {

        //       // have arrayKey
        //       // so asked for just one component

        //       if (changes.cellChild) {
        //         if (changes.cellChild.componentIdentitiesChanged) {
        //           delete freshByKey[arrayKey];
        //         } else {
        //           if (changes.cellChild.valuesChanged[0]) {
        //             delete freshByKey[arrayKey];
        //           }
        //         }
        //       }

        //       return { fresh: { cellMaths: freshByKey[arrayKey] === true } };
        //     }

        //   },
        //   definition({ dependencyValues, arrayKeys, freshnessInfo, changes }) {

        //     let freshByKey = freshnessInfo.cellMaths.freshByKey;

        //     // console.log('definition of cellMaths of row')
        //     // console.log(JSON.parse(JSON.stringify(freshByKey)));
        //     // console.log(JSON.parse(JSON.stringify(dependencyValues)))
        //     // console.log(JSON.parse(JSON.stringify(changes)))
        //     // console.log(arrayKeys);

        //     let arrayKey;
        //     if (arrayKeys) {
        //       arrayKey = Number(arrayKeys[0]);
        //     }

        //     if (arrayKey === undefined) {
        //       if (changes.cellChildren && changes.cellChildren.componentIdentitiesChanged) {
        //         // send array so that now should overwrite entire array
        //         for (let key in dependencyValues.cellChildren) {
        //           freshByKey[key] = true;
        //         }

        //         return {
        //           setValue: { cellMaths: dependencyValues.cellChildren.map(x => x.stateValues.math) }
        //         }
        //       }

        //       let newCellMaths = {};
        //       for (let arrayKey in dependencyValues.cellChildren) {
        //         if (!freshByKey[arrayKey]) {
        //           freshByKey[arrayKey] = true;
        //           newCellMaths[arrayKey] = dependencyValues.cellChildren[arrayKey].stateValues.math;
        //         }
        //       }
        //       return { setValue: { cellMaths: newCellMaths } }
        //     } else {

        //       // have arrayKey

        //       if (!freshByKey[arrayKey]) {
        //         freshByKey[arrayKey] = true;
        //         let cellMath;
        //         if (dependencyValues.cellChild.length === 1) {
        //           cellMath = dependencyValues.cellChild[0].stateValues.math;
        //         }
        //         return {
        //           setValue: {
        //             cellMaths: {
        //               [arrayKey]: cellMath
        //             }
        //           }
        //         }
        //       } else {
        //         // arrayKey asked for didn't change
        //         // don't need to report noChanges for array state variable
        //         return {};
        //       }
        //     }
        //   },
        //   inverseDefinition: function ({ desiredStateVariableValues, arrayKeys }) {

        //     // console.log('inverse definition of cellMaths of row')
        //     // console.log(desiredStateVariableValues)
        //     // console.log(arrayKeys);

        //     let arrayKey;
        //     if (arrayKeys) {
        //       arrayKey = Number(arrayKeys[0]);
        //     }

        //     if (arrayKey === undefined) {
        //       // working with entire array

        //       let instructions = [];
        //       for (let key in desiredStateVariableValues.cellMaths) {
        //         instructions.push({
        //           setDependency: "cellChildren",
        //           desiredValue: desiredStateVariableValues.cellMaths[key],
        //           childIndex: key,
        //           variableIndex: 0
        //         })
        //       }

        //       return {
        //         success: true,
        //         instructions
        //       }
        //     } else {

        //       // just have one arrayKey
        //       return {
        //         success: true,
        //         instructions: [{
        //           setDependency: "cellChild",
        //           desiredValue: desiredStateVariableValues.cellMaths[arrayKey],
        //           childIndex: 0,
        //           variableIndex: 0
        //         }]
        //       }

        //     }

        //   }
        // }

        // stateVariableDefinitions.cellNumbers = {
        //   isArray: true,
        //   entryPrefixes: ["cellNumber"],
        //   public: true,
        //   componentType: "number",
        //   returnDependencies: function ({ arrayKeys }) {

        //     if (arrayKeys === undefined) {
        //       return {
        //         cellChildren: {
        //           dependencyType: "child",
        //           childLogicName: "atLeastZeroCells",
        //           variableNames: ["number"],
        //         }
        //       }
        //     } else {
        //       let arrayKey = Number(arrayKeys[0]);

        //       return {
        //         cellChild: {
        //           dependencyType: "child",
        //           childLogicName: "atLeastZeroCells",
        //           variableNames: ["number"],
        //           childIndices: [arrayKey]
        //         }
        //       }
        //     }
        //   },
        //   markStale: function ({ freshnessInfo, changes, arrayKeys }) {
        //     // console.log('mark stale for cellNumbers of row')
        //     // console.log(changes);
        //     // console.log(arrayKeys);

        //     let freshByKey = freshnessInfo.cellNumbers.freshByKey;

        //     let arrayKey;
        //     if (arrayKeys) {
        //       arrayKey = Number(arrayKeys[0]);
        //     }

        //     if (arrayKey === undefined) {
        //       if (changes.cellChildren) {
        //         if (changes.cellChildren.componentIdentitiesChanged) {
        //           for (let key in freshByKey) {
        //             delete freshByKey[key];
        //           }
        //         } else {
        //           for (let key in changes.cellChildren.valuesChanged) {
        //             delete freshByKey[key];
        //           }
        //         }
        //       }

        //       if (Object.keys(freshByKey).length === 0) {
        //         // asked for entire array and it is all stale
        //         return { fresh: { cellNumbers: false } }
        //       } else {
        //         // asked for entire array, but it has some fresh elements
        //         // (we don't know here how many elements cellNumbers has,
        //         // so can't determine if completely fresh)
        //         return { partiallyFresh: { cellNumbers: true } }
        //       }
        //     } else {

        //       // have arrayKey
        //       // so asked for just one component

        //       if (changes.cellChild) {
        //         if (changes.cellChild.componentIdentitiesChanged) {
        //           delete freshByKey[arrayKey];
        //         } else {
        //           if (changes.cellChild.valuesChanged[0]) {
        //             delete freshByKey[arrayKey];
        //           }
        //         }
        //       }

        //       return { fresh: { cellNumbers: freshByKey[arrayKey] === true } };
        //     }

        //   },
        //   definition({ dependencyValues, arrayKeys, freshnessInfo, changes }) {

        //     let freshByKey = freshnessInfo.cellNumbers.freshByKey;

        //     // console.log('definition of cellNumbers of row')
        //     // console.log(JSON.parse(JSON.stringify(freshByKey)));
        //     // console.log(JSON.parse(JSON.stringify(dependencyValues)))
        //     // console.log(JSON.parse(JSON.stringify(changes)))
        //     // console.log(arrayKeys);

        //     let arrayKey;
        //     if (arrayKeys) {
        //       arrayKey = Number(arrayKeys[0]);
        //     }

        //     if (arrayKey === undefined) {
        //       if (changes.cellChildren && changes.cellChildren.componentIdentitiesChanged) {
        //         // send array so that now should overwrite entire array
        //         for (let key in dependencyValues.cellChildren) {
        //           freshByKey[key] = true;
        //         }

        //         return {
        //           setValue: { cellNumbers: dependencyValues.cellChildren.map(x => x.stateValues.number) }
        //         }
        //       }

        //       let newcellNumbers = {};
        //       for (let arrayKey in dependencyValues.cellChildren) {
        //         if (!freshByKey[arrayKey]) {
        //           freshByKey[arrayKey] = true;
        //           newcellNumbers[arrayKey] = dependencyValues.cellChildren[arrayKey].stateValues.number;
        //         }
        //       }
        //       return { setValue: { cellNumbers: newcellNumbers } }
        //     } else {

        //       // have arrayKey

        //       if (!freshByKey[arrayKey]) {
        //         freshByKey[arrayKey] = true;
        //         let cellNumber;
        //         if (dependencyValues.cellChild.length === 1) {
        //           cellNumber = dependencyValues.cellChild[0].stateValues.number;
        //         }
        //         return {
        //           setValue: {
        //             cellNumbers: {
        //               [arrayKey]: cellNumber
        //             }
        //           }
        //         }
        //       } else {
        //         // arrayKey asked for didn't change
        //         // don't need to report noChanges for array state variable
        //         return {};
        //       }
        //     }
        //   },
        //   inverseDefinition: function ({ desiredStateVariableValues, arrayKeys }) {

        //     // console.log('inverse definition of cellNumbers of row')
        //     // console.log(desiredStateVariableValues)
        //     // console.log(arrayKeys);

        //     let arrayKey;
        //     if (arrayKeys) {
        //       arrayKey = Number(arrayKeys[0]);
        //     }

        //     if (arrayKey === undefined) {
        //       // working with entire array

        //       let instructions = [];
        //       for (let key in desiredStateVariableValues.cellNumbers) {
        //         instructions.push({
        //           setDependency: "cellChildren",
        //           desiredValue: desiredStateVariableValues.cellNumbers[key],
        //           childIndex: key,
        //           variableIndex: 0
        //         })
        //       }

        //       return {
        //         success: true,
        //         instructions
        //       }
        //     } else {

        //       // just have one arrayKey
        //       return {
        //         success: true,
        //         instructions: [{
        //           setDependency: "cellChild",
        //           desiredValue: desiredStateVariableValues.cellNumbers[arrayKey],
        //           childIndex: 0,
        //           variableIndex: 0
        //         }]
        //       }

        //     }

        //   }
        // }

        // stateVariableDefinitions.cellTexts = {
        //   isArray: true,
        //   entryPrefixes: ["cellText"],
        //   public: true,
        //   componentType: "text",
        //   returnDependencies: function ({ arrayKeys }) {

        //     if (arrayKeys === undefined) {
        //       return {
        //         cellChildren: {
        //           dependencyType: "child",
        //           childLogicName: "atLeastZeroCells",
        //           variableNames: ["text"],
        //         }
        //       }
        //     } else {
        //       let arrayKey = Number(arrayKeys[0]);

        //       return {
        //         cellChild: {
        //           dependencyType: "child",
        //           childLogicName: "atLeastZeroCells",
        //           variableNames: ["text"],
        //           childIndices: [arrayKey]
        //         }
        //       }
        //     }
        //   },
        //   markStale: function ({ freshnessInfo, changes, arrayKeys }) {
        //     // console.log('mark stale for cellTexts of row')
        //     // console.log(changes);
        //     // console.log(arrayKeys);

        //     let freshByKey = freshnessInfo.cellTexts.freshByKey;

        //     let arrayKey;
        //     if (arrayKeys) {
        //       arrayKey = Number(arrayKeys[0]);
        //     }

        //     if (arrayKey === undefined) {
        //       if (changes.cellChildren) {
        //         if (changes.cellChildren.componentIdentitiesChanged) {
        //           for (let key in freshByKey) {
        //             delete freshByKey[key];
        //           }
        //         } else {
        //           for (let key in changes.cellChildren.valuesChanged) {
        //             delete freshByKey[key];
        //           }
        //         }
        //       }

        //       if (Object.keys(freshByKey).length === 0) {
        //         // asked for entire array and it is all stale
        //         return { fresh: { cellTexts: false } }
        //       } else {
        //         // asked for entire array, but it has some fresh elements
        //         // (we don't know here how many elements cellTexts has,
        //         // so can't determine if completely fresh)
        //         return { partiallyFresh: { cellTexts: true } }
        //       }
        //     } else {

        //       // have arrayKey
        //       // so asked for just one component

        //       if (changes.cellChild) {
        //         if (changes.cellChild.componentIdentitiesChanged) {
        //           delete freshByKey[arrayKey];
        //         } else {
        //           if (changes.cellChild.valuesChanged[0]) {
        //             delete freshByKey[arrayKey];
        //           }
        //         }
        //       }

        //       return { fresh: { cellTexts: freshByKey[arrayKey] === true } };
        //     }

        //   },
        //   definition({ dependencyValues, arrayKeys, freshnessInfo, changes }) {

        //     let freshByKey = freshnessInfo.cellTexts.freshByKey;

        //     // console.log('definition of cellTexts of row')
        //     // console.log(JSON.parse(JSON.stringify(freshByKey)));
        //     // console.log(JSON.parse(JSON.stringify(dependencyValues)))
        //     // console.log(JSON.parse(JSON.stringify(changes)))
        //     // console.log(arrayKeys);

        //     let arrayKey;
        //     if (arrayKeys) {
        //       arrayKey = Number(arrayKeys[0]);
        //     }

        //     if (arrayKey === undefined) {
        //       if (changes.cellChildren && changes.cellChildren.componentIdentitiesChanged) {
        //         // send array so that now should overwrite entire array
        //         for (let key in dependencyValues.cellChildren) {
        //           freshByKey[key] = true;
        //         }

        //         return {
        //           setValue: { cellTexts: dependencyValues.cellChildren.map(x => x.stateValues.text) }
        //         }
        //       }

        //       let newcellTexts = {};
        //       for (let arrayKey in dependencyValues.cellChildren) {
        //         if (!freshByKey[arrayKey]) {
        //           freshByKey[arrayKey] = true;
        //           newcellTexts[arrayKey] = dependencyValues.cellChildren[arrayKey].stateValues.text;
        //         }
        //       }
        //       return { setValue: { cellTexts: newcellTexts } }
        //     } else {

        //       // have arrayKey

        //       if (!freshByKey[arrayKey]) {
        //         freshByKey[arrayKey] = true;
        //         let cellText;
        //         if (dependencyValues.cellChild.length === 1) {
        //           cellText = dependencyValues.cellChild[0].stateValues.text;
        //         }
        //         return {
        //           setValue: {
        //             cellTexts: {
        //               [arrayKey]: cellText
        //             }
        //           }
        //         }
        //       } else {
        //         // arrayKey asked for didn't change
        //         // don't need to report noChanges for array state variable
        //         return {};
        //       }
        //     }
        //   },
        //   inverseDefinition: function ({ desiredStateVariableValues, arrayKeys }) {

        //     // console.log('inverse definition of cellTexts of row')
        //     // console.log(desiredStateVariableValues)
        //     // console.log(arrayKeys);

        //     let arrayKey;
        //     if (arrayKeys) {
        //       arrayKey = Number(arrayKeys[0]);
        //     }

        //     if (arrayKey === undefined) {
        //       // working with entire array

        //       let instructions = [];
        //       for (let key in desiredStateVariableValues.cellTexts) {
        //         instructions.push({
        //           setDependency: "cellChildren",
        //           desiredValue: desiredStateVariableValues.cellTexts[key],
        //           childIndex: key,
        //           variableIndex: 0
        //         })
        //       }

        //       return {
        //         success: true,
        //         instructions
        //       }
        //     } else {

        //       // just have one arrayKey
        //       return {
        //         success: true,
        //         instructions: [{
        //           setDependency: "cellChild",
        //           desiredValue: desiredStateVariableValues.cellTexts[arrayKey],
        //           childIndex: 0,
        //           variableIndex: 0
        //         }]
        //       }

        //     }

        //   }
        // }

        return stateVariableDefinitions;
    }
}
