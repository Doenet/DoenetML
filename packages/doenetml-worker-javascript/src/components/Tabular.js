import BlockComponent from "./abstract/BlockComponent";
import {
    addChildrenToDynamicChild,
    deleteChildrenFromDynamicChild,
} from "../utils/dynamicChildren";
import { returnListItemChildStateVariableDefinitions } from "../utils/listItemChild";
import {
    returnBorderValidValues,
    returnHalignValidValues,
    returnValignValidValues,
} from "../utils/tabularAttributes";
import { placeColumns } from "../utils/table";
import { codedDiagnostic } from "../utils/diagnostics";

/** The settings a `<column>` gives a column of a `<tabular>`. */
const COLUMN_SETTINGS = ["width", "hAlign", "topBorder", "endBorder"];

export default class Tabular extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
            addChildren: this.addChildren.bind(this),
            deleteChildren: this.deleteChildren.bind(this),
        });
    }
    static componentType = "tabular";
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;

    static componentDocs = {
        summary: "A simple tabular layout of cells",
    };
    static rendererType = "tabular";
    static renderChildren = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.width = {
            description: "Display width of the tabular layout.",
            createComponentOfType: "componentSize",
            createStateVariable: "width",
            defaultValue: { size: 100, isAbsolute: false },
            public: true,
            forRenderer: true,
        };
        attributes.height = {
            description: "Display height of the tabular layout.",
            createComponentOfType: "componentSize",
            createStateVariable: "height",
            defaultValue: null,
            public: true,
            forRenderer: true,
        };
        // attributes.minNumRows = {
        //   createComponentOfType: "number",
        //   createStateVariable: "minNumRows",
        //   defaultValue: 1,
        //   public: true,
        //   forRenderer: true,
        // };
        // attributes.minNumColumns = {
        //   createComponentOfType: "number",
        //   createStateVariable: "minNumColumns",
        //   defaultValue: 1,
        //   public: true,
        //   forRenderer: true,
        // };
        attributes.hAlign = {
            description: "Default horizontal alignment for cells.",
            createComponentOfType: "text",
            createStateVariable: "hAlign",
            defaultValue: "start",
            public: true,
            toLowerCase: true,
            validValues: returnHalignValidValues(),
            forRenderer: true,
        };
        attributes.vAlign = {
            description: "Default vertical alignment for cells.",
            createComponentOfType: "text",
            createStateVariable: "vAlign",
            defaultValue: "middle",
            public: true,
            toLowerCase: true,
            validValues: returnValignValidValues(),
            forRenderer: true,
        };
        attributes.topBorder = {
            description: "Border style for the top edge of the layout.",
            createComponentOfType: "text",
            createStateVariable: "topBorder",
            defaultValue: "none",
            public: true,
            toLowerCase: true,
            validValues: returnBorderValidValues(),
            forRenderer: true,
        };
        attributes.startBorder = {
            description:
                "Border style for the leading edge of the layout: its left edge in a left-to-right document, its right edge in a right-to-left one.",
            createComponentOfType: "text",
            createStateVariable: "startBorder",
            defaultValue: "none",
            public: true,
            toLowerCase: true,
            validValues: returnBorderValidValues(),
            forRenderer: true,
        };
        attributes.bottomBorder = {
            description: "Border style for the bottom edge of the layout.",
            createComponentOfType: "text",
            createStateVariable: "bottomBorder",
            defaultValue: "none",
            public: true,
            toLowerCase: true,
            validValues: returnBorderValidValues(),
            forRenderer: true,
        };
        attributes.endBorder = {
            description:
                "Border style for the trailing edge of the layout: its right edge in a left-to-right document, its left edge in a right-to-left one.",
            createComponentOfType: "text",
            createStateVariable: "endBorder",
            defaultValue: "none",
            public: true,
            toLowerCase: true,
            validValues: returnBorderValidValues(),
            forRenderer: true,
        };
        return attributes;
    }

    static returnChildGroups() {
        return [
            // PreTeXt writes the `<col>` elements ahead of the rows, and so
            // does HTML with its `<colgroup>`, so the column group comes first
            // here as well. A `<column>` can be written anywhere among the
            // rows, though: where it lands depends only on its `colNum` and
            // the `<column>`s before it (`placeColumns`), not on the rows.
            {
                group: "columns",
                componentTypes: ["column"],
            },
            {
                group: "rows",
                componentTypes: ["row"],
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

        // The settings authored on the `<column>` children, indexed by the
        // column each lands at (`placeColumns`: its `colNum`, or one past the
        // previous `<column>`). It runs only through the last column a
        // `<column>` lands at, and a column before that which no `<column>`
        // lands at is `null`. Two `<column>`s that land at
        // the same column are merged setting by setting, the later non-null
        // value winning, and a setting the author left off is `null`.
        // This is what a `<cell>` consults when it falls back to its column,
        // so it deliberately does not depend on the rows — `columnSpecs`,
        // below, is the padded version and would drag the row children into
        // every cell's alignment computation.
        stateVariableDefinitions.columnAttributes = {
            returnDependencies: () => ({
                columnChildren: {
                    dependencyType: "child",
                    childGroups: ["columns"],
                    variableNames: [
                        "colNum",
                        "width",
                        "hAlign",
                        "topBorder",
                        "endBorder",
                    ],
                },
            }),
            definition({ dependencyValues }) {
                const { columnChildren } = dependencyValues;
                const colIndices = placeColumns(columnChildren);
                const columnAttributes = [];
                for (const [i, column] of columnChildren.entries()) {
                    const colIndex = colIndices[i];
                    if (colIndex === null) {
                        continue;
                    }
                    const previous = columnAttributes[colIndex];
                    const merged = {};
                    for (const setting of COLUMN_SETTINGS) {
                        merged[setting] =
                            column.stateValues[setting] ??
                            previous?.[setting] ??
                            null;
                    }
                    columnAttributes[colIndex] = merged;
                }
                // A hole would not survive serialization as one; spell it.
                return {
                    setValue: {
                        columnAttributes: Array.from(
                            columnAttributes,
                            (entry) => entry ?? null,
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.numColumns = {
            description:
                "Number of columns in the tabular layout: the furthest column any column component lands at, or the furthest any single row reaches counting each cell's colSpan, whichever is larger.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            forRenderer: true,
            returnDependencies: () => ({
                rowChildren: {
                    dependencyType: "child",
                    childGroups: ["rows"],
                    variableNames: ["numColumns"],
                },
                columnAttributes: {
                    dependencyType: "stateVariable",
                    variableName: "columnAttributes",
                },
            }),
            definition({ dependencyValues }) {
                let numColumns = dependencyValues.columnAttributes.length;
                for (const row of dependencyValues.rowChildren) {
                    numColumns = Math.max(
                        numColumns,
                        row.stateValues.numColumns ?? 0,
                    );
                }
                return { setValue: { numColumns } };
            },
        };

        // `columnAttributes` padded out to one entry per column of the table.
        // The padding is what lets the renderer emit a `<colgroup>` that lines
        // up with the cells, and it is also what PreTeXt's guide asks for:
        // "once there is one [`<col>`], then there needs to be as many as the
        // number of columns of the table"
        // (https://pretextbook.org/doc/guide/html/topic-tabular.html).
        stateVariableDefinitions.columnSpecs = {
            description:
                "Per-column width, alignment, and border settings, one entry per column.",
            forRenderer: true,
            returnDependencies: () => ({
                columnAttributes: {
                    dependencyType: "stateVariable",
                    variableName: "columnAttributes",
                },
                numColumns: {
                    dependencyType: "stateVariable",
                    variableName: "numColumns",
                },
            }),
            definition({ dependencyValues }) {
                const { columnAttributes, numColumns } = dependencyValues;
                if (columnAttributes.length === 0) {
                    // No `<column>` lands anywhere: stay out of the renderer's way
                    // entirely rather than emitting a row of empty specs.
                    return { setValue: { columnSpecs: [] } };
                }
                const columnSpecs = [];
                for (let i = 0; i < numColumns; i++) {
                    columnSpecs.push(
                        columnAttributes[i] ??
                            Object.fromEntries(
                                COLUMN_SETTINGS.map((setting) => [
                                    setting,
                                    null,
                                ]),
                            ),
                    );
                }
                return { setValue: { columnSpecs } };
            },
        };

        // A `<tabular>` renders its rows, not its `<column>`s: a `<column>`
        // contributes settings, which reach the renderer through
        // `columnSpecs`. A `<tabular>` is built row by row, so the cells of a
        // `<column>` are ignored, with a warning. The warning is a condition
        // diagnostic, so it goes away once the column has no cells, as when
        // they come from a `<conditionalContent>` that stops showing them.
        stateVariableDefinitions.childIndicesToRender = {
            returnDependencies: () => ({
                allChildren: {
                    dependencyType: "child",
                    includeAllChildren: true,
                },
                columnChildren: {
                    dependencyType: "child",
                    childGroups: ["columns"],
                    variableNames: ["prescribedCellsWithRowNum"],
                },
            }),
            definition({ dependencyValues }) {
                const columnIndices = new Set(
                    dependencyValues.columnChildren.map(
                        (column) => column.componentIdx,
                    ),
                );
                const childIndicesToRender = [];
                for (const [
                    ind,
                    child,
                ] of dependencyValues.allChildren.entries()) {
                    if (!columnIndices.has(child?.componentIdx)) {
                        childIndicesToRender.push(ind);
                    }
                }

                const conditionDiagnostics = [];
                for (const column of dependencyValues.columnChildren) {
                    if (
                        column.stateValues.prescribedCellsWithRowNum.length > 0
                    ) {
                        conditionDiagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0266",
                                position: column.position || undefined,
                            }),
                        );
                    }
                }

                return {
                    setValue: { childIndicesToRender },
                    conditionDiagnostics,
                };
            },
            markStale: () => ({ updateRenderedChildren: true }),
        };

        // stateVariableDefinitions.numRows = {
        //   public: true,
        //   componentType: "number",
        //   returnDependencies: () => ({
        //     minNumRows: {
        //       dependencyType: "stateVariable",
        //       variableName: "minNumRows"
        //     },
        //     rowChildren: {
        //       dependencyType: "child",
        //       childLogicName: "zeroOrMoreRows"
        //     }
        //   }),
        //   definition({ dependencyValues }) {
        //     let numRows = dependencyValues.minNumRows;
        //     if (!Number.isFinite(numRows)) {
        //       numRows = 4;
        //     }
        //     numRows = Math.max(numRows, dependencyValues.rowChildren.length)
        //     return { setValue: { numRows } }
        //   }
        // }

        // stateVariableDefinitions.numColumns = {
        //   public: true,
        //   componentType: "number",
        //   returnDependencies: () => ({
        //     minNumColumns: {
        //       dependencyType: "stateVariable",
        //       variableName: "minNumColumns"
        //     },
        //     rowChildren: {
        //       dependencyType: "child",
        //       childLogicName: "zeroOrMoreRows"
        //     }
        //   }),
        //   definition({ dependencyValues }) {
        //     let numColumns = dependencyValues.minNumColumns;
        //     if (!Number.isFinite(numColumns)) {
        //       numColumns = 4;
        //     }
        //     for (let row of dependencyValues.cellIndicesByRowCol) {
        //       if (row) {
        //         numColumns = Math.max(numColumns, row.length);
        //       }
        //     }
        //     return { setValue: { numColumns } }
        //   }
        // }

        // stateVariableDefinitions.height = {
        //   public: true,
        //   componentType: "componentSize",
        //   forRenderer: true,
        //   returnDependencies: () => ({
        //     heightAttr: {
        //       dependencyType: "attributeComponent",
        //       attributeName: "height",
        //       variableName: "componentSize"
        //     },
        //     numRows: {
        //       dependencyType: "stateVariable",
        //       variableName: "numRows"
        //     }
        //   }),
        //   definition({ dependencyValues }) {

        //     if (dependencyValues.heightAttr === null) {
        //       // TODO: is this what we want for default height?
        //       // Do we want to cap default at a maximum?
        //       let height;
        //       if (Number.isFinite(dependencyValues.numRows) && dependencyValues.numRows >= 0) {
        //         height = 50 + dependencyValues.numRows * 20;
        //       } else {
        //         height = 130;  // value if numRows = 4
        //       }
        //       return { setValue: { height: { size: height, isAbsolute: true } } }
        //     }

        //     return { setValue: { height: dependencyValues.heightAttr.stateValues.componentSize } }

        //   }
        // }

        // stateVariableDefinitions.cells = {
        //   public: true,
        //   componentType: "cell",
        //   isArray: true,
        //   entryPrefixes: ["cell", "row", "column", "range"],
        //   numDimensions: 2,
        //   // stateVariablesDeterminingDependencies: ["numRows", "numColumns"],
        //   returnArraySizeDependencies: () => ({
        //     numRows: {
        //       dependencyType: "stateVariable",
        //       variableName: "numRows",
        //     },
        //     numColumns: {
        //       dependencyType: "stateVariable",
        //       variableName: "numColumns",
        //     },
        //   }),
        //   returnArraySize({ dependencyValues }) {
        //     return [dependencyValues.numRows, dependencyValues.numColumns];
        //   },
        //   returnEntryDimensions: prefix => prefix === "range" ? 2 : 1,
        //   containsComponentNamesToCopy: true,
        //   sourceAttributesToIgnoreOnCopy: ["rowNum", "colNum"],
        //   returnWrappingComponents(prefix) {
        //     if (prefix === "cell") {
        //       return [];
        //     } else if (prefix === "row") {
        //       return [["row"]];
        //     } else if (prefix === " col") {
        //       return [["column"]];
        //     } else {
        //       // range or entire array
        //       return [["row"], ["cellBlock"]]
        //     }
        //   },
        //   getArrayKeysFromVarName({ arrayEntryPrefix, varEnding, arraySize }) {
        //     if (arrayEntryPrefix === "cell") {
        //       // accept two formats: cellB1 or cell(1,2)
        //       // (accept letters in second format: (A, 2), (1, B), or (A,B))

        //       let rowNum, colNum;

        //       let letterNumStyle = /^([a-zA-Z]+)([1-9]\d*)$/;
        //       let result = varEnding.match(letterNumStyle);
        //       if (result) {
        //         colNum = result[1];
        //         rowNum = result[2]
        //       } else {
        //         let tupleStyle = /^\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\)$/;
        //         result = varEnding.match(tupleStyle);
        //         if (result) {
        //           rowNum = result[1];
        //           colNum = result[2];
        //         } else {
        //           return []; // invalid
        //         }
        //       }

        //       let rowIndex = normalizeIndex(rowNum);
        //       let colIndex = normalizeIndex(colNum);

        //       if (!(rowIndex >= 0 && rowIndex < arraySize[0] && colIndex >= 0 && colIndex < arraySize[1])) {
        //         // invalid index or index of out range
        //         return [];
        //       }

        //       return [String(rowIndex) + "," + String(colIndex)]

        //     } else if (arrayEntryPrefix === "row") {
        //       // row2 or rowB

        //       let rowIndex = normalizeIndex(varEnding);
        //       if (!(rowIndex >= 0 && rowIndex < arraySize[0])) {
        //         // invalid index or index of out range
        //         return [];
        //       }

        //       let arrayKeys = [];
        //       let arrayKeyBegin = String(rowIndex) + ",";
        //       for (let i = 0; i < arraySize[1]; i++) {
        //         arrayKeys.push(arrayKeyBegin + i);
        //       }

        //       return arrayKeys;

        //     } else if (arrayEntryPrefix === "column") {
        //       // column2 or columnB

        //       let colIndex = normalizeIndex(varEnding);
        //       if (!(colIndex >= 0 && colIndex < arraySize[1])) {
        //         // invalid index or index of out range
        //         return [];
        //       }

        //       let arrayKeys = [];
        //       let arrayKeyEnd = "," + String(colIndex);
        //       for (let i = 0; i < arraySize[1]; i++) {
        //         arrayKeys.push(i + arrayKeyEnd);
        //       }

        //       return arrayKeys;

        //     } else {
        //       // range
        //       // accept two formats: rangeB1D5 or range((1,2),(5,4))

        //       let fromRow, fromCol, toRow, toCol;

        //       let letterNumStyle = /^([a-zA-Z]+)([1-9]\d*)([a-zA-Z]+)([1-9]\d*)$/;
        //       let result = varEnding.match(letterNumStyle);
        //       if (result) {
        //         fromCol = normalizeIndex(result[1]);
        //         fromRow = normalizeIndex(result[2]);
        //         toCol = normalizeIndex(result[3]);
        //         toRow = normalizeIndex(result[4]);
        //       } else {
        //         let tupleStyle = /^\(\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\),\(([a-zA-Z]+|\d+),([a-zA-Z]+|\d+)\)\)$/;
        //         result = varEnding.match(tupleStyle);
        //         if (result) {
        //           fromRow = normalizeIndex(result[1]);
        //           fromCol = normalizeIndex(result[2]);
        //           toRow = normalizeIndex(result[3]);
        //           toCol = normalizeIndex(result[4]);
        //         } else {
        //           return [];  //invalid
        //         }
        //       }

        //       if (!(fromRow >= 0 && toRow >= 0 && fromCol >= 0 && toCol >= 0)) {
        //         // invalid range
        //         return [];
        //       }

        //       let row1 = Math.min(Math.min(fromRow, toRow), arraySize[0] - 1);
        //       let row2 = Math.min(Math.max(fromRow, toRow), arraySize[0] - 1);
        //       let col1 = Math.min(Math.min(fromCol, toCol), arraySize[1] - 1);
        //       let col2 = Math.min(Math.max(fromCol, toCol), arraySize[1] - 1);

        //       let arrayKeys = [];

        //       for (let rowIndex = row1; rowIndex <= row2; rowIndex++) {
        //         let rowKeys = [];
        //         let arrayKeyBegin = String(rowIndex) + ",";
        //         for (let colIndex = col1; colIndex <= col2; colIndex++) {
        //           rowKeys.push(arrayKeyBegin + colIndex);
        //         }
        //         arrayKeys.push(rowKeys);
        //       }

        //       return arrayKeys;

        //     }

        //   },
        //   arrayVarNameFromArrayKey(arrayKey) {
        //     return "cell(" + arrayKey.split(',').map(x => Number(x) + 1).join(',') + ")"
        //   },
        //   returnArrayDependenciesByKey() {
        //     let globalDependencies = {
        //       cellIndicesByRowCol: {
        //         dependencyType: "stateVariable",
        //         variableName: "cellIndicesByRowCol",
        //       }
        //     }
        //     return { globalDependencies }
        //   },
        //   arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {

        //     let cells = {};
        //     let cnbrc = globalDependencyValues.cellIndicesByRowCol;

        //     for (let arrayKey of arrayKeys) {
        //       let [rowInd, colInd] = arrayKey.split(',');
        //       if (cnbrc[rowInd] && cnbrc[rowInd][colInd]) {
        //         cells[arrayKey] = cnbrc[rowInd][colInd];
        //       } else {
        //         cells[arrayKey] = null;
        //       }
        //     }
        //     return { setValue: { cells } }
        //   }
        // }

        return stateVariableDefinitions;
    }

    async addChildren(args) {
        return await addChildrenToDynamicChild(this, args);
    }

    async deleteChildren(args) {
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
