import { normalizeIndex } from "../utils/table";
import { textToAst } from "../utils/math";
import BlockComponent from "./abstract/BlockComponent";
import {
    addChildrenToDynamicChild,
    deleteChildrenFromDynamicChild,
} from "../utils/dynamicChildren";
import { vectorOperators } from "@doenet/utils";
import me from "math-expressions";
import { HyperFormula } from "hyperformula";
import { returnListItemChildStateVariableDefinitions } from "../utils/listItemChild";

export default class Spreadsheet extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            onChange: this.onChange.bind(this),
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
            addChildren: this.addChildren.bind(this),
            deleteChildren: this.deleteChildren.bind(this),
        });
    }
    static componentType = "spreadsheet";

    static componentDocs = {
        summary: "An interactive spreadsheet",
    };

    // A spreadsheet is not a value with entries (D27): its cells are
    // selected through `cells` (`$ss.cells[1][2]`), and an index on the
    // spreadsheet itself (`$ss[1]`) is reported as such (`doenet-w0182`).
    static indexThroughProperty = "cells";
    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.width = {
            description: "Display width of the spreadsheet.",
            createComponentOfType: "componentSize",
            createStateVariable: "width",
            defaultValue: { size: 100, isAbsolute: false },
            public: true,
            forRenderer: true,
        };
        attributes.minNumRows = {
            description: "Minimum number of rows displayed.",
            createComponentOfType: "number",
            createStateVariable: "minNumRows",
            // defaultValue: 1,
            defaultValue: 4,
            public: true,
            forRenderer: true,
        };
        attributes.minNumColumns = {
            description: "Minimum number of columns displayed.",
            createComponentOfType: "number",
            createStateVariable: "minNumColumns",
            // defaultValue: 1,
            defaultValue: 4,
            public: true,
            forRenderer: true,
        };
        attributes.height = {
            createComponentOfType: "componentSize",
            description: "Display height of the spreadsheet.",
        };

        attributes.columnHeaders = {
            description: "Header labels for the columns.",
            createComponentOfType: "boolean",
            createStateVariable: "columnHeaders",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };
        attributes.rowHeaders = {
            description: "Header labels for the rows.",
            createComponentOfType: "boolean",
            createStateVariable: "rowHeaders",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };
        attributes.fixedRowsTop = {
            description: "Number of top rows fixed in place when scrolling.",
            createComponentOfType: "integer",
            createStateVariable: "fixedRowsTop",
            defaultValue: 0,
            clamp: [0, Infinity],
            public: true,
            forRenderer: true,
        };
        attributes.fixedColumnsLeft = {
            description:
                "Number of left columns fixed in place when scrolling.",
            createComponentOfType: "integer",
            createStateVariable: "fixedColumnsLeft",
            defaultValue: 0,
            clamp: [0, Infinity],
            public: true,
            forRenderer: true,
        };
        attributes.hiddenColumns = {
            description: "Indices of columns to hide.",
            createComponentOfType: "numberList",
            createStateVariable: "hiddenColumns",
            defaultValue: [],
            public: true,
            forRenderer: true,
        };
        attributes.hiddenRows = {
            description: "Indices of rows to hide.",
            createComponentOfType: "numberList",
            createStateVariable: "hiddenRows",
            defaultValue: [],
            public: true,
            forRenderer: true,
        };
        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "cells",
                componentTypes: ["cell"],
            },
            {
                group: "rows",
                componentTypes: ["row"],
            },
            {
                group: "columns",
                componentTypes: ["column"],
            },
            {
                group: "cellBlocks",
                componentTypes: ["cellBlock"],
            },
            {
                group: "cols",
                componentTypes: ["col"],
            },
            {
                group: "dataFrames",
                componentTypes: ["dataFrame"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnListItemChildStateVariableDefinitions({
                listItemInlineAlignment: "flex-start",
            }),
        );

        stateVariableDefinitions.cellIdxToRowCol = {
            additionalStateVariablesDefined: ["cellIndicesByRowCol"],
            returnDependencies: () => ({
                cellRelatedChildren: {
                    dependencyType: "child",
                    childGroups: ["cells", "rows", "columns", "cellBlocks"],
                    variableNames: [
                        "rowNum",
                        "colNum",
                        "prescribedCellsWithColNum",
                        "prescribedCellsWithRowNum",
                        "prescribedCellsRowsColumnsBlocks",
                    ],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                let result = determineCellMapping({
                    cellRelatedChildren: dependencyValues.cellRelatedChildren,
                    componentInfoObjects,
                });

                return {
                    setValue: {
                        cellIdxToRowCol: result.cellIdxToRowCol,
                        cellIndicesByRowCol: result.cellIndicesByRowCol,
                    },
                };
            },
        };

        // One entry per column, left to right, through the last column that
        // has a `<col>` or a `<column>` with a width: a `componentSize`, or
        // `null` for a column with no width. Widths come from two places,
        // which spell the attribute identically:
        //  - `<col width="…">` children, as in a `<tabular>`, the nth `<col>`
        //    applying to the nth column. Every `<col>` counts, including an
        //    empty placeholder, because that is how one reaches column 3.
        //  - `<column width="…">` children, at the column they are placed in
        //    (`colNum`, or one past the previous `<column>`, matching
        //    `determineCellMapping`). These win over a `<col>` for the same
        //    column. A `<column>` inside a `<cellBlock>` is not consulted.
        // A width that is not positive counts as no width. Handsontable reads
        // a zero width as "use the default" and draws a negative one at some
        // other size, while stretching still sizes the other columns around
        // the authored value, so either would scroll the table sideways.
        stateVariableDefinitions.columnWidths = {
            forRenderer: true,
            returnDependencies: () => ({
                colChildren: {
                    dependencyType: "child",
                    childGroups: ["cols"],
                    variableNames: ["width"],
                },
                columnChildren: {
                    dependencyType: "child",
                    childGroups: ["columns"],
                    variableNames: ["colNum", "width"],
                },
            }),
            definition({ dependencyValues }) {
                const usable = (width) =>
                    width != null && width.size > 0 ? width : null;
                const columnWidths = dependencyValues.colChildren.map((col) =>
                    usable(col.stateValues.width),
                );
                let nextColIndex = 0;
                for (const column of dependencyValues.columnChildren) {
                    let colIndex = normalizeIndex(column.stateValues.colNum);
                    if (colIndex === undefined) {
                        colIndex = nextColIndex;
                    }
                    nextColIndex = colIndex + 1;
                    const width = usable(column.stateValues.width);
                    if (
                        width != null &&
                        Number.isInteger(colIndex) &&
                        colIndex >= 0
                    ) {
                        while (columnWidths.length < colIndex) {
                            columnWidths.push(null);
                        }
                        columnWidths[colIndex] = width;
                    }
                }
                return { setValue: { columnWidths } };
            },
        };

        stateVariableDefinitions.numRows = {
            description: "The number of rows.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                minNumRows: {
                    dependencyType: "stateVariable",
                    variableName: "minNumRows",
                },
                cellIndicesByRowCol: {
                    dependencyType: "stateVariable",
                    variableName: "cellIndicesByRowCol",
                },
                // rowChildren: {
                //   dependencyType: "child",
                //   childLogicName: "zeroOrMoreRows"
                // }
                dataFrameChild: {
                    dependencyType: "child",
                    childGroups: ["dataFrames"],
                    variableNames: ["numRows"],
                },
            }),
            definition({ dependencyValues }) {
                let numRows = dependencyValues.minNumRows;
                if (!Number.isFinite(numRows)) {
                    numRows = 4;
                }
                numRows = Math.max(
                    numRows,
                    dependencyValues.cellIndicesByRowCol.length,
                );
                if (dependencyValues.dataFrameChild.length > 0) {
                    numRows = Math.max(
                        numRows,
                        dependencyValues.dataFrameChild[0].stateValues.numRows,
                    );
                }
                // numRows = Math.max(numRows, dependencyValues.rowChildren.length)
                return { setValue: { numRows } };
            },
        };

        stateVariableDefinitions.numColumns = {
            description: "The number of columns.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                minNumColumns: {
                    dependencyType: "stateVariable",
                    variableName: "minNumColumns",
                },
                cellIndicesByRowCol: {
                    dependencyType: "stateVariable",
                    variableName: "cellIndicesByRowCol",
                },
                // rowChildren: {
                //   dependencyType: "child",
                //   childLogicName: "zeroOrMoreRows"
                // }
                dataFrameChild: {
                    dependencyType: "child",
                    childGroups: ["dataFrames"],
                    variableNames: ["numColumns"],
                },
                columnWidths: {
                    dependencyType: "stateVariable",
                    variableName: "columnWidths",
                },
            }),
            definition({ dependencyValues }) {
                let numColumns = dependencyValues.minNumColumns;
                if (!Number.isFinite(numColumns)) {
                    numColumns = 4;
                }
                // Every column `columnWidths` reaches exists even if it is
                // still empty, an empty `<col />` placeholder included, as a
                // `<col>` makes a column of a `<tabular>`.
                numColumns = Math.max(
                    numColumns,
                    dependencyValues.columnWidths.length,
                );
                for (let row of dependencyValues.cellIndicesByRowCol) {
                    if (row) {
                        numColumns = Math.max(numColumns, row.length);
                    }
                }

                if (dependencyValues.dataFrameChild.length > 0) {
                    numColumns = Math.max(
                        numColumns,
                        dependencyValues.dataFrameChild[0].stateValues
                            .numColumns,
                    );
                }
                return { setValue: { numColumns } };
            },
        };

        stateVariableDefinitions.height = {
            description: "Display height of the spreadsheet.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "componentSize",
            },
            forRenderer: true,
            returnDependencies: () => ({
                heightAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "height",
                    variableNames: ["componentSize"],
                },
                numRows: {
                    dependencyType: "stateVariable",
                    variableName: "numRows",
                },
            }),
            definition({ dependencyValues }) {
                // a size it can't read is `null`, and is read as if the
                // attribute weren't written (`ComponentSize.js`)
                if (
                    dependencyValues.heightAttr === null ||
                    dependencyValues.heightAttr.stateValues.componentSize ===
                        null
                ) {
                    // TODO: is this what we want for default height?
                    // Do we want to cap default at a maximum?
                    let height;
                    if (
                        Number.isFinite(dependencyValues.numRows) &&
                        dependencyValues.numRows >= 0
                    ) {
                        height = 40 + dependencyValues.numRows * 23;
                    } else {
                        height = 132; // value if numRows = 4
                    }
                    return {
                        setValue: {
                            height: { size: height, isAbsolute: true },
                        },
                    };
                }

                return {
                    setValue: {
                        height: dependencyValues.heightAttr.stateValues
                            .componentSize,
                    },
                };
            },
        };

        stateVariableDefinitions.cells = {
            public: true,
            description: "The raw text contents of all cells.",
            shadowingInstructions: {
                createComponentOfType: "cell",
                returnWrappingComponents(prefix) {
                    if (prefix === "cell") {
                        return [];
                    } else if (prefix === "row") {
                        return [["row"]];
                    } else if (prefix === "column") {
                        return [["column"]];
                    } else {
                        // range or entire array
                        return [["row"], ["cellBlock"]];
                    }
                },
            },
            forRenderer: true,
            isArray: true,
            entryPrefixes: [
                "cell",
                "row",
                "column",
                "range",
                "rows",
                "columns",
            ],
            schemaSubarrays: {
                rows: {
                    numDimensions: 2,
                    description: "The cells grouped by row.",
                },
                columns: {
                    numDimensions: 2,
                    description: "The cells grouped by column.",
                },
            },
            numDimensions: 2,
            defaultValueByArrayKey: () => "",
            hasEssential: true,
            shadowVariable: true,
            stateVariablesDeterminingDependencies: ["cellIndicesByRowCol"],
            // stateVariablesDeterminingDependencies: ["numRows", "numColumns"],
            returnArraySizeDependencies: () => ({
                numRows: {
                    dependencyType: "stateVariable",
                    variableName: "numRows",
                },
                numColumns: {
                    dependencyType: "stateVariable",
                    variableName: "numColumns",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numRows, dependencyValues.numColumns];
            },
            returnEntryDimensions: (prefix) => {
                if (prefix === "cell") {
                    return 0;
                } else if (["range", "rows", "columns"].includes(prefix)) {
                    return 2;
                } else {
                    return 1;
                }
            },
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === "cell") {
                    // accept two formats: cellB1 or cell(1,2)
                    // (accept letters in second format: (A, 2), (1, B), or (A,B))

                    let rowNum, colNum;

                    let letterNumStyle = /^([a-zA-Z]+)([1-9]\d*)$/;
                    let result = varEnding.match(letterNumStyle);
                    if (result) {
                        colNum = result[1];
                        rowNum = result[2];
                    } else {
                        let tupleStyle =
                            /^\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\)$/;
                        result = varEnding.match(tupleStyle);
                        if (result) {
                            rowNum = result[1];
                            colNum = result[2];
                        } else {
                            return []; // invalid
                        }
                    }

                    let rowIndex = normalizeIndex(rowNum);
                    let colIndex = normalizeIndex(colNum);

                    if (!(rowIndex >= 0 && colIndex >= 0)) {
                        // invalid index or index out of range
                        return [];
                    }

                    if (
                        arraySize &&
                        !(rowIndex < arraySize[0] && colIndex < arraySize[1])
                    ) {
                        // invalid index or index out of range
                        // Note: if don't have array size, assume it is OK,
                        // as it corresponds to checking if it is a potential array entry
                        return [];
                    }

                    return [String(rowIndex) + "," + String(colIndex)];
                } else if (arrayEntryPrefix === "row") {
                    // row2 or rowB

                    let rowIndex = normalizeIndex(varEnding);
                    if (!(rowIndex >= 0)) {
                        // invalid index
                        return [];
                    }

                    if (!arraySize) {
                        // if don't have array size, just return first entry,
                        // assuming array size is large enough
                        return [String(rowIndex) + ",0"];
                    }

                    if (!(rowIndex < arraySize[0])) {
                        // index out of range
                        return [];
                    }

                    let arrayKeys = [];
                    let arrayKeyBegin = String(rowIndex) + ",";
                    for (let i = 0; i < arraySize[1]; i++) {
                        arrayKeys.push(arrayKeyBegin + i);
                    }

                    return arrayKeys;
                } else if (arrayEntryPrefix === "column") {
                    // column2 or columnB

                    let colIndex = normalizeIndex(varEnding);
                    if (!(colIndex >= 0)) {
                        // invalid index
                        return [];
                    }

                    if (!arraySize) {
                        // if don't have array size, just return first entry,
                        // assuming array size is large enough
                        return ["0," + String(colIndex)];
                    }

                    if (!(colIndex < arraySize[1])) {
                        // index out of range
                        return [];
                    }

                    let arrayKeys = [];
                    let arrayKeyEnd = "," + String(colIndex);
                    for (let i = 0; i < arraySize[0]; i++) {
                        arrayKeys.push(i + arrayKeyEnd);
                    }

                    return arrayKeys;
                } else if (arrayEntryPrefix === "range") {
                    // range
                    // accept two formats: rangeB1D5 or range((1,2),(5,4))

                    let fromRow, fromCol, toRow, toCol;

                    let letterNumStyle =
                        /^([a-zA-Z]+)([1-9]\d*)([a-zA-Z]+)([1-9]\d*)$/;
                    let result = varEnding.match(letterNumStyle);
                    if (result) {
                        fromCol = normalizeIndex(result[1]);
                        fromRow = normalizeIndex(result[2]);
                        toCol = normalizeIndex(result[3]);
                        toRow = normalizeIndex(result[4]);
                    } else {
                        let tupleStyle =
                            /^\(\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\),\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\)\)$/;
                        result = varEnding.match(tupleStyle);
                        if (result) {
                            fromRow = normalizeIndex(result[1]);
                            fromCol = normalizeIndex(result[2]);
                            toRow = normalizeIndex(result[3]);
                            toCol = normalizeIndex(result[4]);
                        } else {
                            return []; //invalid
                        }
                    }

                    if (!(
                        fromRow >= 0 &&
                        toRow >= 0 &&
                        fromCol >= 0 &&
                        toCol >= 0
                    )) {
                        // invalid range
                        return [];
                    }

                    if (!arraySize) {
                        // if don't have array size, just return an entry
                        // assuming array size is large enough
                        return [String(fromRow) + "," + String(fromCol)];
                    }

                    let row1 = Math.min(
                        Math.min(fromRow, toRow),
                        arraySize[0] - 1,
                    );
                    let row2 = Math.min(
                        Math.max(fromRow, toRow),
                        arraySize[0] - 1,
                    );
                    let col1 = Math.min(
                        Math.min(fromCol, toCol),
                        arraySize[1] - 1,
                    );
                    let col2 = Math.min(
                        Math.max(fromCol, toCol),
                        arraySize[1] - 1,
                    );

                    let arrayKeys = [];

                    for (let rowIndex = row1; rowIndex <= row2; rowIndex++) {
                        let rowKeys = [];
                        let arrayKeyBegin = String(rowIndex) + ",";
                        for (
                            let colIndex = col1;
                            colIndex <= col2;
                            colIndex++
                        ) {
                            rowKeys.push(arrayKeyBegin + colIndex);
                        }
                        arrayKeys.push(rowKeys);
                    }

                    return arrayKeys;
                } else {
                    // rows or columns without a propIndex
                    // just return all cells

                    if (!arraySize) {
                        // if don't have array size, just return an entry
                        // assuming array size is large enough
                        return [String(0) + "," + String(0)];
                    }

                    let arrayKeys = [];

                    for (
                        let rowIndex = 0;
                        rowIndex < arraySize[0];
                        rowIndex++
                    ) {
                        let rowKeys = [];
                        let arrayKeyBegin = String(rowIndex) + ",";
                        for (
                            let colIndex = 0;
                            colIndex < arraySize[1];
                            colIndex++
                        ) {
                            rowKeys.push(arrayKeyBegin + colIndex);
                        }
                        arrayKeys.push(rowKeys);
                    }

                    return arrayKeys;
                }
            },
            arrayVarNameFromArrayKey(arrayKey) {
                return (
                    "cell(" +
                    arrayKey
                        .split(",")
                        .map((x) => Number(x) + 1)
                        .join(",") +
                    ")"
                );
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "cells" || varName === "rows") {
                    if (propIndex.length === 1) {
                        return "row" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        return `cell(${propIndex[0]},${propIndex[1]})`;
                    }
                }
                if (varName === "columns") {
                    if (propIndex.length === 1) {
                        return "column" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        return `cell(${propIndex[1]},${propIndex[0]})`;
                    }
                }
                if (varName.slice(0, 3) === "row") {
                    let rowNum = varName.slice(3);
                    // if propIndex has additional entries, ignore them
                    return `cell(${rowNum},${propIndex[0]})`;
                }
                if (varName.slice(0, 6) === "column") {
                    let columnNum = varName.slice(6);
                    // if propIndex has additional entries, ignore them
                    return `cell(${propIndex[0]},${columnNum})`;
                }
                return null;
            },
            returnArrayDependenciesByKey({ stateValues, arrayKeys }) {
                let dependenciesByKey = {};
                let cnbrc = stateValues.cellIndicesByRowCol;

                for (let arrayKey of arrayKeys) {
                    let [rowInd, colInd] = arrayKey.split(",");
                    if (cnbrc[rowInd] && cnbrc[rowInd][colInd]) {
                        dependenciesByKey[arrayKey] = {
                            cellText: {
                                dependencyType: "stateVariable",
                                componentIdx: cnbrc[rowInd][colInd],
                                variableName: "text",
                                variablesOptional: true,
                            },
                        };
                    }
                }

                let globalDependencies = {
                    dataFrameChild: {
                        dependencyType: "child",
                        childGroups: ["dataFrames"],
                        variableNames: ["dataFrame", "numRows", "numColumns"],
                    },
                };

                return { dependenciesByKey, globalDependencies };
            },
            arrayDefinitionByKey({
                dependencyValuesByKey,
                globalDependencyValues,
                arrayKeys,
            }) {
                let cells = {};
                let essentialCells = {};

                let dataFrame = null;
                let dataFrameNumRows, dataFrameNumColumns;

                if (globalDependencyValues.dataFrameChild.length > 0) {
                    dataFrame = globalDependencyValues.dataFrameChild[0];
                    dataFrameNumRows = dataFrame.stateValues.numRows;
                    dataFrameNumColumns = dataFrame.stateValues.numColumns;
                }

                for (let arrayKey of arrayKeys) {
                    let [rowInd, colInd] = arrayKey.split(",");

                    if (
                        dependencyValuesByKey[arrayKey].cellText !== undefined
                    ) {
                        cells[arrayKey] =
                            dependencyValuesByKey[arrayKey].cellText;
                    } else if (
                        rowInd < dataFrameNumRows &&
                        colInd < dataFrameNumColumns
                    ) {
                        cells[arrayKey] =
                            dataFrame.stateValues.dataFrame.data[rowInd][
                                colInd
                            ];
                    } else {
                        essentialCells[arrayKey] = true;
                    }
                }

                let result = {};

                if (Object.keys(cells).length > 0) {
                    result.setValue = { cells };
                }
                if (Object.keys(essentialCells).length > 0) {
                    result.useEssentialOrDefaultValue = {
                        cells: essentialCells,
                    };
                }

                return result;
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
            }) {
                // console.log(`inverse definition by key of cells`)
                // console.log(desiredStateVariableValues);

                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.cells) {
                    if (dependencyNamesByKey[arrayKey].cellText !== undefined) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey].cellText,
                            desiredValue:
                                desiredStateVariableValues.cells[arrayKey],
                        });
                    } else {
                        let cellText =
                            desiredStateVariableValues.cells[arrayKey];
                        instructions.push({
                            setEssentialValue: "cells",
                            value: {
                                [arrayKey]:
                                    cellText === null ? "" : String(cellText),
                            },
                        });
                    }
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        // Per-cell flags that the grid needs but that no cell component can
        // deliver on its own: `<spreadsheet>` does not render its children, so
        // a `<cell>`'s `fixed` and `inHeader` would otherwise stop at the
        // worker and the grid would draw every cell alike. Laid out like
        // `cells`, one entry per position, `false` wherever no `<cell>` backs
        // the position (an empty cell, or one supplied by a `<dataFrame>`).
        stateVariableDefinitions.cellsFixed = {
            additionalStateVariablesDefined: [
                {
                    variableName: "cellsInHeader",
                    forRenderer: true,
                },
            ],
            forRenderer: true,
            returnDependencies: () => ({
                numRows: {
                    dependencyType: "stateVariable",
                    variableName: "numRows",
                },
                numColumns: {
                    dependencyType: "stateVariable",
                    variableName: "numColumns",
                },
                cellIdxToRowCol: {
                    dependencyType: "stateVariable",
                    variableName: "cellIdxToRowCol",
                },
                cellDescendants: {
                    dependencyType: "descendant",
                    componentTypes: ["cell"],
                    variableNames: ["fixed", "inHeader"],
                    // A `<cell>` accepts any content, including another
                    // spreadsheet. Those cells belong to that spreadsheet's
                    // map, not to this one.
                    recurseToMatchedChildren: false,
                },
            }),
            definition({ dependencyValues }) {
                const { numRows, numColumns, cellIdxToRowCol } =
                    dependencyValues;

                const cellsFixed = [];
                const cellsInHeader = [];
                // Built by loop rather than `new Array(numRows)`: `minNumRows`
                // and `minNumColumns` are `number`s, not integers, and
                // `new Array(2.5)` throws. (A non-integer dimension draws
                // nothing either way — `cells` comes back empty — but it must
                // not take the document down with it.)
                for (let rowInd = 0; rowInd < numRows; rowInd++) {
                    const fixedRow = [];
                    const inHeaderRow = [];
                    for (let colInd = 0; colInd < numColumns; colInd++) {
                        fixedRow.push(false);
                        inHeaderRow.push(false);
                    }
                    cellsFixed.push(fixedRow);
                    cellsInHeader.push(inHeaderRow);
                }

                for (const cell of dependencyValues.cellDescendants) {
                    const rowCol = cellIdxToRowCol[cell.componentIdx];
                    // `null` marks a cell that a later cell displaced from its
                    // position; `undefined`, one this map never placed.
                    if (!rowCol) {
                        continue;
                    }
                    const [rowInd, colInd] = rowCol;
                    // `rowNum` and `colNum` are free-form text, so a cell can
                    // ask for a position that is not a grid position at all:
                    // `rowNum="0"` maps to -1 and `rowNum="1.5"` to 0.5, and
                    // neither names a row that was built above.
                    if (
                        !Number.isInteger(rowInd) ||
                        !Number.isInteger(colInd) ||
                        rowInd < 0 ||
                        colInd < 0 ||
                        rowInd >= numRows ||
                        colInd >= numColumns
                    ) {
                        continue;
                    }
                    cellsFixed[rowInd][colInd] =
                        cell.stateValues.fixed === true;
                    cellsInHeader[rowInd][colInd] =
                        cell.stateValues.inHeader === true;
                }

                return { setValue: { cellsFixed, cellsInHeader } };
            },
        };

        stateVariableDefinitions.evaluatedCells = {
            isArray: true,
            public: true,
            description: "The evaluated values of all cells.",
            shadowingInstructions: {
                createComponentOfType: "cell",
                returnWrappingComponents(prefix) {
                    if (prefix === "evaluatedCell") {
                        return [];
                    } else if (prefix === "evaluatedRow") {
                        return [["row"]];
                    } else if (prefix === "evaluatedColumn") {
                        return [["column"]];
                    } else {
                        // range or entire array
                        return [["row"], ["cellBlock"]];
                    }
                },
            },
            entryPrefixes: [
                "evaluatedCell",
                "evaluatedRow",
                "evaluatedColumn",
                "evaluatedRange",
                "evaluatedRows",
                "evaluatedColumns",
            ],
            schemaSubarrays: {
                evaluatedRows: {
                    numDimensions: 2,
                    description: "The evaluated cell values grouped by row.",
                },
                evaluatedColumns: {
                    numDimensions: 2,
                    description: "The evaluated cell values grouped by column.",
                },
            },
            numDimensions: 2,
            stateVariablesDeterminingDependencies: ["cellIndicesByRowCol"],
            returnArraySizeDependencies: () => ({
                numRows: {
                    dependencyType: "stateVariable",
                    variableName: "numRows",
                },
                numColumns: {
                    dependencyType: "stateVariable",
                    variableName: "numColumns",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numRows, dependencyValues.numColumns];
            },
            returnEntryDimensions: (prefix) => {
                if (prefix === "evaluatedCell") {
                    return 0;
                } else if (
                    [
                        "evaluatedRange",
                        "evaluatedRows",
                        "evaluatedColumns",
                    ].includes(prefix)
                ) {
                    return 2;
                } else {
                    return 1;
                }
            },
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === "evaluatedCell") {
                    // accept two formats: evaluatedCellB1 or evaluatedCell(1,2)
                    // (accept letters in second format: (A, 2), (1, B), or (A,B))

                    let rowNum, colNum;

                    let letterNumStyle = /^([a-zA-Z]+)([1-9]\d*)$/;
                    let result = varEnding.match(letterNumStyle);
                    if (result) {
                        colNum = result[1];
                        rowNum = result[2];
                    } else {
                        let tupleStyle =
                            /^\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\)$/;
                        result = varEnding.match(tupleStyle);
                        if (result) {
                            rowNum = result[1];
                            colNum = result[2];
                        } else {
                            return []; // invalid
                        }
                    }

                    let rowIndex = normalizeIndex(rowNum);
                    let colIndex = normalizeIndex(colNum);

                    if (!(rowIndex >= 0 && colIndex >= 0)) {
                        // invalid index
                        return [];
                    }

                    if (
                        arraySize &&
                        !(rowIndex < arraySize[0] && colIndex < arraySize[1])
                    ) {
                        // index out of range
                        return [];
                    }

                    return [String(rowIndex) + "," + String(colIndex)];
                } else if (arrayEntryPrefix === "evaluatedRow") {
                    // evaluatedRow2 or evaluatedRowB

                    let rowIndex = normalizeIndex(varEnding);
                    if (!(rowIndex >= 0)) {
                        // invalid index
                        return [];
                    }

                    if (!arraySize) {
                        // just give the first cell from the row
                        return [String(rowIndex) + ",0"];
                    }

                    if (!(rowIndex < arraySize[0])) {
                        // index out of range
                        return [];
                    }

                    let arrayKeys = [];
                    let arrayKeyBegin = String(rowIndex) + ",";
                    for (let i = 0; i < arraySize[1]; i++) {
                        arrayKeys.push(arrayKeyBegin + i);
                    }

                    return arrayKeys;
                } else if (arrayEntryPrefix === "evaluatedColumn") {
                    // evaluatedColumn2 or evaluatedColumnB

                    let colIndex = normalizeIndex(varEnding);
                    if (!(colIndex >= 0)) {
                        // invalid index
                        return [];
                    }

                    if (!arraySize) {
                        // just give the first cell of the column
                        return ["0," + String(colIndex)];
                    }

                    if (!(colIndex < arraySize[1])) {
                        // index out of range
                        return [];
                    }

                    let arrayKeys = [];
                    let arrayKeyEnd = "," + String(colIndex);
                    for (let i = 0; i < arraySize[0]; i++) {
                        arrayKeys.push(i + arrayKeyEnd);
                    }

                    return arrayKeys;
                } else if (arrayEntryPrefix === "evaluatedRange") {
                    // range
                    // accept two formats: evaluatedRangeB1D5 or evaluatedRange((1,2),(5,4))

                    let fromRow, fromCol, toRow, toCol;

                    let letterNumStyle =
                        /^([a-zA-Z]+)([1-9]\d*)([a-zA-Z]+)([1-9]\d*)$/;
                    let result = varEnding.match(letterNumStyle);
                    if (result) {
                        fromCol = normalizeIndex(result[1]);
                        fromRow = normalizeIndex(result[2]);
                        toCol = normalizeIndex(result[3]);
                        toRow = normalizeIndex(result[4]);
                    } else {
                        let tupleStyle =
                            /^\(\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\),\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\)\)$/;
                        result = varEnding.match(tupleStyle);
                        if (result) {
                            fromRow = normalizeIndex(result[1]);
                            fromCol = normalizeIndex(result[2]);
                            toRow = normalizeIndex(result[3]);
                            toCol = normalizeIndex(result[4]);
                        } else {
                            return []; //invalid
                        }
                    }

                    if (!(
                        fromRow >= 0 &&
                        toRow >= 0 &&
                        fromCol >= 0 &&
                        toCol >= 0
                    )) {
                        // invalid range
                        return [];
                    }

                    if (!arraySize) {
                        // just pick one of the cells
                        return [String(fromRow) + "," + String(fromCol)];
                    }

                    let row1 = Math.min(
                        Math.min(fromRow, toRow),
                        arraySize[0] - 1,
                    );
                    let row2 = Math.min(
                        Math.max(fromRow, toRow),
                        arraySize[0] - 1,
                    );
                    let col1 = Math.min(
                        Math.min(fromCol, toCol),
                        arraySize[1] - 1,
                    );
                    let col2 = Math.min(
                        Math.max(fromCol, toCol),
                        arraySize[1] - 1,
                    );

                    let arrayKeys = [];

                    for (let rowIndex = row1; rowIndex <= row2; rowIndex++) {
                        let rowKeys = [];
                        let arrayKeyBegin = String(rowIndex) + ",";
                        for (
                            let colIndex = col1;
                            colIndex <= col2;
                            colIndex++
                        ) {
                            rowKeys.push(arrayKeyBegin + colIndex);
                        }
                        arrayKeys.push(rowKeys);
                    }

                    return arrayKeys;
                } else {
                    // evaluatedRows or evaluatedColumns without a propIndex
                    // just return all cells

                    if (!arraySize) {
                        // if don't have array size, just return an entry
                        // assuming array size is large enough
                        return [String(0) + "," + String(0)];
                    }

                    let arrayKeys = [];

                    for (
                        let rowIndex = 0;
                        rowIndex < arraySize[0];
                        rowIndex++
                    ) {
                        let rowKeys = [];
                        let arrayKeyBegin = String(rowIndex) + ",";
                        for (
                            let colIndex = 0;
                            colIndex < arraySize[1];
                            colIndex++
                        ) {
                            rowKeys.push(arrayKeyBegin + colIndex);
                        }
                        arrayKeys.push(rowKeys);
                    }

                    return arrayKeys;
                }
            },
            arrayVarNameFromArrayKey(arrayKey) {
                return (
                    "evaluatedCell(" +
                    arrayKey
                        .split(",")
                        .map((x) => Number(x) + 1)
                        .join(",") +
                    ")"
                );
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (
                    varName === "evaluatedCells" ||
                    varName === "evaluatedRows"
                ) {
                    if (propIndex.length === 1) {
                        return "evaluatedRow" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        return `evaluatedCell(${propIndex[0]},${propIndex[1]})`;
                    }
                }
                if (varName === "evaluatedColumns") {
                    if (propIndex.length === 1) {
                        return "evaluatedColumn" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        return `evaluatedCell(${propIndex[1]},${propIndex[0]})`;
                    }
                }
                if (varName.slice(0, 12) === "evaluatedRow") {
                    let rowNum = varName.slice(12);
                    // if propIndex has additional entries, ignore them
                    return `evaluatedCell(${rowNum},${propIndex[0]})`;
                }
                if (varName.slice(0, 15) === "evaluatedColumn") {
                    let columnNum = varName.slice(15);
                    // if propIndex has additional entries, ignore them
                    return `evaluatedCell(${propIndex[0]},${columnNum})`;
                }
                return null;
            },
            returnArrayDependenciesByKey: () => ({
                globalDependencies: {
                    cells: {
                        dependencyType: "stateVariable",
                        variableName: "cells",
                    },
                },
            }),
            arrayDefinitionByKey({ globalDependencyValues }) {
                // console.log(`array definition of evaluatedCells`)
                // console.log(globalDependencyValues)

                let hf = HyperFormula.buildFromArray(
                    globalDependencyValues.cells,
                    {
                        licenseKey: "gpl-v3",
                    },
                );

                let allEvaluated = hf.getSheetValues(0);

                let evaluatedCells = {};

                for (let ind1 in allEvaluated) {
                    let row = allEvaluated[ind1];
                    for (let ind2 in row) {
                        evaluatedCells[[ind1, ind2]] = row[ind2];
                    }
                }

                return { setValue: { evaluatedCells } };
            },
            // inverseArrayDefinitionByKey({ desiredStateVariableValues }) {
            //   // console.log(`inverse definition by key of evaluatedCells`)
            //   // console.log(desiredStateVariableValues);

            //   let instructions = [];

            //   for (let arrayKey in desiredStateVariableValues.evaluatedCells) {
            //     instructions.push({
            //       setEssentialValue: "evaluatedCells",
            //       value: { [arrayKey]: desiredStateVariableValues.evaluatedCells[arrayKey] }
            //     })

            //   }

            //   return {
            //     success: true,
            //     instructions
            //   }

            // }
        };

        stateVariableDefinitions.pointsInCells = {
            isArray: true,
            numDimensions: 2,
            public: true,
            description: "Cells whose values are interpreted as points.",
            shadowingInstructions: {
                createComponentOfType: "point",
            },
            entryPrefixes: [
                "pointsInCell",
                "pointsInRow",
                "pointsInColumn",
                "pointsInRange",
                "pointsInRows",
                "pointsInColumns",
            ],
            schemaSubarrays: {
                pointsInRows: {
                    numDimensions: 2,
                    description: "Cell-derived points grouped by row.",
                },
                pointsInColumns: {
                    numDimensions: 2,
                    description: "Cell-derived points grouped by column.",
                },
            },
            stateVariablesDeterminingDependencies: ["cellIndicesByRowCol"],
            returnArraySizeDependencies: () => ({
                numRows: {
                    dependencyType: "stateVariable",
                    variableName: "numRows",
                },
                numColumns: {
                    dependencyType: "stateVariable",
                    variableName: "numColumns",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numRows, dependencyValues.numColumns];
            },
            returnEntryDimensions: (prefix) => {
                if (prefix === "pointsInCell") {
                    return 0;
                } else if (
                    [
                        "pointsInRange",
                        "pointsInRows",
                        "pointsInColumns",
                    ].includes(prefix)
                ) {
                    return 2;
                } else {
                    return 1;
                }
            },
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === "pointsInCell") {
                    // accept two formats: pointsInCellB1 or pointsInCell(1,2)
                    // (accept letters in second format: (A, 2), (1, B), or (A,B))

                    let rowNum, colNum;

                    let letterNumStyle = /^([a-zA-Z]+)([1-9]\d*)$/;
                    let result = varEnding.match(letterNumStyle);
                    if (result) {
                        colNum = result[1];
                        rowNum = result[2];
                    } else {
                        let tupleStyle =
                            /^\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\)$/;
                        result = varEnding.match(tupleStyle);
                        if (result) {
                            rowNum = result[1];
                            colNum = result[2];
                        } else {
                            return []; // invalid
                        }
                    }

                    let rowIndex = normalizeIndex(rowNum);
                    let colIndex = normalizeIndex(colNum);

                    if (!(rowIndex >= 0 && colIndex >= 0)) {
                        // invalid index
                        return [];
                    }

                    if (
                        arraySize &&
                        !(rowIndex < arraySize[0] && colIndex < arraySize[1])
                    ) {
                        // index out of range
                        return [];
                    }

                    return [String(rowIndex) + "," + String(colIndex)];
                } else if (arrayEntryPrefix === "pointsInRow") {
                    // pointsInRow2 or pointsInRowB

                    let rowIndex = normalizeIndex(varEnding);
                    if (!(rowIndex >= 0)) {
                        // invalid index
                        return [];
                    }

                    if (!arraySize) {
                        return [String(rowIndex), ",0"];
                    }

                    if (!(rowIndex >= 0 && rowIndex < arraySize[0])) {
                        // index out of range
                        return [];
                    }

                    let arrayKeys = [];
                    let arrayKeyBegin = String(rowIndex) + ",";
                    for (let i = 0; i < arraySize[1]; i++) {
                        arrayKeys.push(arrayKeyBegin + i);
                    }

                    return arrayKeys;
                } else if (arrayEntryPrefix === "pointsInColumn") {
                    // pointsInColumn2 or pointsInColumnB

                    let colIndex = normalizeIndex(varEnding);
                    if (!(colIndex >= 0)) {
                        // invalid index
                        return [];
                    }

                    if (!arraySize) {
                        return ["0," + String(colIndex)];
                    }

                    if (!(colIndex < arraySize[1])) {
                        // index out of range
                        return [];
                    }

                    let arrayKeys = [];
                    let arrayKeyEnd = "," + String(colIndex);
                    for (let i = 0; i < arraySize[0]; i++) {
                        arrayKeys.push(i + arrayKeyEnd);
                    }

                    return arrayKeys;
                } else if (arrayEntryPrefix === "pointsInRange") {
                    // pointsInRange
                    // accept two formats: pointsInRangeB1D5 or pointsInRange((1,2),(5,4))

                    let fromRow, fromCol, toRow, toCol;

                    let letterNumStyle =
                        /^([a-zA-Z]+)([1-9]\d*)([a-zA-Z]+)([1-9]\d*)$/;
                    let result = varEnding.match(letterNumStyle);
                    if (result) {
                        fromCol = normalizeIndex(result[1]);
                        fromRow = normalizeIndex(result[2]);
                        toCol = normalizeIndex(result[3]);
                        toRow = normalizeIndex(result[4]);
                    } else {
                        let tupleStyle =
                            /^\(\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\),\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\)\)$/;
                        result = varEnding.match(tupleStyle);
                        if (result) {
                            fromRow = normalizeIndex(result[1]);
                            fromCol = normalizeIndex(result[2]);
                            toRow = normalizeIndex(result[3]);
                            toCol = normalizeIndex(result[4]);
                        } else {
                            return []; //invalid
                        }
                    }

                    if (!(
                        fromRow >= 0 &&
                        toRow >= 0 &&
                        fromCol >= 0 &&
                        toCol >= 0
                    )) {
                        // invalid range
                        return [];
                    }

                    if (!arraySize) {
                        // just return on value
                        return [String(fromRow) + "," + String(fromCol)];
                    }

                    let row1 = Math.min(
                        Math.min(fromRow, toRow),
                        arraySize[0] - 1,
                    );
                    let row2 = Math.min(
                        Math.max(fromRow, toRow),
                        arraySize[0] - 1,
                    );
                    let col1 = Math.min(
                        Math.min(fromCol, toCol),
                        arraySize[1] - 1,
                    );
                    let col2 = Math.min(
                        Math.max(fromCol, toCol),
                        arraySize[1] - 1,
                    );

                    let arrayKeys = [];

                    for (let rowIndex = row1; rowIndex <= row2; rowIndex++) {
                        let rowKeys = [];
                        let arrayKeyBegin = String(rowIndex) + ",";
                        for (
                            let colIndex = col1;
                            colIndex <= col2;
                            colIndex++
                        ) {
                            rowKeys.push(arrayKeyBegin + colIndex);
                        }
                        arrayKeys.push(rowKeys);
                    }

                    return arrayKeys;
                } else {
                    // pointsInRows or pointsInColumns without a propIndex
                    // just return all cells

                    if (!arraySize) {
                        // if don't have array size, just return an entry
                        // assuming array size is large enough
                        return [String(0) + "," + String(0)];
                    }

                    let arrayKeys = [];

                    for (
                        let rowIndex = 0;
                        rowIndex < arraySize[0];
                        rowIndex++
                    ) {
                        let rowKeys = [];
                        let arrayKeyBegin = String(rowIndex) + ",";
                        for (
                            let colIndex = 0;
                            colIndex < arraySize[1];
                            colIndex++
                        ) {
                            rowKeys.push(arrayKeyBegin + colIndex);
                        }
                        arrayKeys.push(rowKeys);
                    }

                    return arrayKeys;
                }
            },
            arrayVarNameFromArrayKey(arrayKey) {
                return (
                    "pointsInCell(" +
                    arrayKey
                        .split(",")
                        .map((x) => Number(x) + 1)
                        .join(",") +
                    ")"
                );
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "pointsInCells" || varName === "pointsInRows") {
                    if (propIndex.length === 1) {
                        return "pointsInRow" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        return `pointsInCell(${propIndex[0]},${propIndex[1]})`;
                    }
                }
                if (varName === "pointsInColumns") {
                    if (propIndex.length === 1) {
                        return "pointsInColumn" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        return `pointsInCell(${propIndex[1]},${propIndex[0]})`;
                    }
                }
                if (varName.slice(0, 11) === "pointsInRow") {
                    let rowNum = varName.slice(11);
                    // if propIndex has additional entries, ignore them
                    return `pointsInCell(${rowNum},${propIndex[0]})`;
                }
                if (varName.slice(0, 14) === "pointsInColumn") {
                    let columnNum = varName.slice(14);
                    // if propIndex has additional entries, ignore them
                    return `pointsInCell(${propIndex[0]},${columnNum})`;
                }
                return null;
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = arrayKey
                        .split(",")
                        .map((x) => Number(x) + 1)
                        .join(",");
                    dependenciesByKey[arrayKey] = {
                        cellText: {
                            dependencyType: "stateVariable",
                            variableName: `evaluatedCell(${varEnding})`,
                            variablesOptional: true,
                        },
                    };
                }
                return { dependenciesByKey };
            },
            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                // Note: if don't find a point return null
                // so that removeEmptyArrayEntries can be used to remove entries without a point.
                // Unfortunately, that means without removeEmptyArrayEntries,
                // entries without a point return (0,0), because that is what <point></point> now returns.
                // TODO: a better approach?

                let pointsInCells = {};

                for (let arrayKey of arrayKeys) {
                    let cellText = dependencyValuesByKey[arrayKey].cellText;
                    if (!cellText) {
                        pointsInCells[arrayKey] = null;
                        continue;
                    }
                    let cellME;
                    try {
                        cellME = me.fromAst(textToAst.convert(cellText));
                    } catch (e) {
                        pointsInCells[arrayKey] = null;
                        continue;
                    }

                    if (
                        Array.isArray(cellME.tree) &&
                        vectorOperators.includes(cellME.tree[0])
                    ) {
                        pointsInCells[arrayKey] = cellME;
                    } else {
                        pointsInCells[arrayKey] = null;
                    }
                }

                return { setValue: { pointsInCells } };
            },
            // inverseArrayDefinitionByKey({ desiredStateVariableValues, dependencyNamesByKey }) {
            //   // console.log(`inverse definition by key of pointsInCells`)
            //   // console.log(desiredStateVariableValues);

            //   let instructions = [];

            //   for (let arrayKey in desiredStateVariableValues.pointsInCells) {
            //     instructions.push({
            //       setDependency: dependencyNamesByKey[arrayKey].cellText,
            //       desiredValue: desiredStateVariableValues.pointsInCells[arrayKey].toString()
            //     })
            //   }

            //   return {
            //     success: true,
            //     instructions
            //   }

            // }
        };

        return stateVariableDefinitions;
    }

    async onChange({
        changes,
        source,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (changes) {
            let cellChanges = {};
            for (let change of changes) {
                let [row, col, prev, value] = change;
                cellChanges[[row, col]] = value === null ? "" : value;
            }

            return await this.coreFunctions.performUpdate({
                updateInstructions: [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "cells",
                        value: cellChanges,
                    },
                ],
                actionId,
                sourceInformation,
                skipRendererUpdate,
                event: {
                    verb: "interacted",
                    object: {
                        componentIdx: this.componentIdx,
                        componentType: this.componentType,
                    },
                    result: cellChanges,
                },
            });
        }
    }

    // An extend of a spreadsheet is the same spreadsheet: it takes no
    // children of its own (`doenet-e0057`) and its cells are the source's.
    // So children added to, or deleted from, an extend are added to, or
    // deleted from, its source, which may itself be an extend. (The extend's
    // own `<_dynamicChildren>` is never shown.)
    async addChildren(args) {
        if (this.shadows) {
            return await this.coreFunctions.performAction({
                componentIdx: this.shadows.componentIdx,
                actionName: "addChildren",
                args,
            });
        }
        return await addChildrenToDynamicChild(this, args);
    }

    async deleteChildren(args) {
        if (this.shadows) {
            return await this.coreFunctions.performAction({
                componentIdx: this.shadows.componentIdx,
                actionName: "deleteChildren",
                args,
            });
        }
        return await deleteChildrenFromDynamicChild(this, args);
    }

    recordVisibilityChange({ isVisible }) {
        this.coreFunctions.requestRecordEvent({
            verb: "visibilityChanged",
            object: {
                componentIdx: this.componentIdx,
                componentType: this.componentType,
            },
            result: { isVisible },
        });
    }
}

function determineCellMapping({
    cellRelatedChildren,
    rowOffset = 0,
    colOffset = 0,
    cellIdxToRowCol = {},
    cellIndicesByRowCol = [],
    componentInfoObjects,
}) {
    var nextCellRowIndex = rowOffset; //CellBlock and Cells
    var nextCellColIndex = colOffset; //CellBlock and Cells
    var nextCellColIndexIfBothUndefined = colOffset; //CellBlock and Cells
    var nextRowComponentRowIndex = rowOffset;
    var nextColComponentColIndex = colOffset;
    var maxRowIndex = rowOffset;
    var maxColIndex = colOffset;
    for (let child of cellRelatedChildren) {
        if (
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: child.componentType,
                baseComponentType: "cell",
            })
        ) {
            let cell = child;
            let rowIndex = normalizeIndex(cell.stateValues.rowNum);
            let colIndex = normalizeIndex(cell.stateValues.colNum);

            if (rowIndex === undefined) {
                rowIndex = nextCellRowIndex;
                if (colIndex === undefined) {
                    colIndex = nextCellColIndexIfBothUndefined;
                } else {
                    colIndex = colIndex + colOffset;
                }
            } else {
                rowIndex = rowIndex + rowOffset;
                if (colIndex === undefined) {
                    colIndex = nextCellColIndex;
                } else {
                    colIndex = colIndex + colOffset;
                }
            }

            addCellToMapping({
                cell,
                rowIndex,
                colIndex,
                cellIdxToRowCol,
                cellIndicesByRowCol,
            });

            maxRowIndex = Math.max(rowIndex, maxRowIndex);
            maxColIndex = Math.max(colIndex, maxColIndex);
            nextCellRowIndex = rowIndex;
            nextCellColIndex = colIndex;
            nextCellColIndexIfBothUndefined = colIndex + 1;
        } else if (
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: child.componentType,
                baseComponentType: "row",
            })
        ) {
            let row = child;
            let rowIndex = normalizeIndex(row.stateValues.rowNum);
            if (rowIndex === undefined) {
                rowIndex = nextRowComponentRowIndex;
            } else {
                rowIndex = rowIndex + rowOffset;
            }
            let cellChildren = row.stateValues.prescribedCellsWithColNum;
            let nextColIndex = colOffset;
            for (let cell of cellChildren) {
                let colIndex = normalizeIndex(cell.stateValues.colNum);
                if (colIndex === undefined) {
                    colIndex = nextColIndex;
                } else {
                    colIndex = colIndex + colOffset;
                }
                addCellToMapping({
                    cell,
                    rowIndex,
                    colIndex,
                    cellIdxToRowCol,
                    cellIndicesByRowCol,
                });
                nextColIndex = colIndex + 1;
                maxRowIndex = Math.max(rowIndex, maxRowIndex);
                maxColIndex = Math.max(colIndex, maxColIndex);
            }
            nextRowComponentRowIndex = rowIndex + 1;
            nextCellRowIndex = rowIndex + 1;
            nextCellColIndex = colOffset;
            nextCellColIndexIfBothUndefined = nextCellColIndex;
        } else if (
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: child.componentType,
                baseComponentType: "column",
            })
        ) {
            let col = child;
            let colIndex = normalizeIndex(col.stateValues.colNum);
            if (colIndex === undefined) {
                colIndex = nextColComponentColIndex;
            } else {
                colIndex = colIndex + colOffset;
            }
            let cellChildren = col.stateValues.prescribedCellsWithRowNum;
            let nextRowIndex = rowOffset;
            for (let cell of cellChildren) {
                let rowIndex = normalizeIndex(cell.stateValues.rowNum);
                if (rowIndex === undefined) {
                    rowIndex = nextRowIndex;
                } else {
                    rowIndex = rowIndex + rowOffset;
                }
                addCellToMapping({
                    cell,
                    rowIndex,
                    colIndex,
                    cellIdxToRowCol,
                    cellIndicesByRowCol,
                });
                nextRowIndex = rowIndex + 1;
                maxRowIndex = Math.max(rowIndex, maxRowIndex);
                maxColIndex = Math.max(colIndex, maxColIndex);
            }
            nextColComponentColIndex = colIndex + 1;
            nextCellRowIndex = rowOffset;
            nextCellColIndex = colIndex + 1;
            nextCellColIndexIfBothUndefined = nextCellColIndex;
        } else if (
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: child.componentType,
                baseComponentType: "cellBlock",
            })
        ) {
            let cellBlock = child;
            let rowIndex = normalizeIndex(cellBlock.stateValues.rowNum);
            let colIndex = normalizeIndex(cellBlock.stateValues.colNum);

            if (rowIndex === undefined) {
                rowIndex = nextCellRowIndex;
                if (colIndex === undefined) {
                    colIndex = nextCellColIndexIfBothUndefined;
                } else {
                    colIndex = colIndex + colOffset;
                }
            } else {
                rowIndex = rowIndex + rowOffset;
                if (colIndex === undefined) {
                    colIndex = nextCellColIndex;
                } else {
                    colIndex = colIndex + colOffset;
                }
            }

            let results = determineCellMapping({
                cellRelatedChildren:
                    cellBlock.stateValues.prescribedCellsRowsColumnsBlocks,
                rowOffset: rowIndex,
                colOffset: colIndex,
                cellIdxToRowCol,
                cellIndicesByRowCol,
                componentInfoObjects,
            });
            maxRowIndex = Math.max(results.maxRowIndex, maxRowIndex);
            maxColIndex = Math.max(results.maxColIndex, maxColIndex);
            nextCellRowIndex = rowIndex;
            nextCellColIndex = colIndex;
            nextCellColIndexIfBothUndefined = results.maxColIndex + 1;
        }
    }
    return { maxRowIndex, maxColIndex, cellIdxToRowCol, cellIndicesByRowCol };
}

function addCellToMapping({
    cell,
    rowIndex,
    colIndex,
    cellIdxToRowCol,
    cellIndicesByRowCol,
}) {
    cellIdxToRowCol[cell.componentIdx] = [rowIndex, colIndex];
    if (cellIndicesByRowCol[rowIndex] === undefined) {
        cellIndicesByRowCol[rowIndex] = [];
    }
    if (cellIndicesByRowCol[rowIndex][colIndex] !== undefined) {
        console.warn(
            `Cell is overwriting previous cell at rowNum=${
                rowIndex + 1
            }, colNum=${colIndex + 1}`,
        );
        let previousComponentIdx = cellIndicesByRowCol[rowIndex][colIndex];
        cellIdxToRowCol[previousComponentIdx] = null;
    }
    cellIndicesByRowCol[rowIndex][colIndex] = cell.componentIdx;
}
