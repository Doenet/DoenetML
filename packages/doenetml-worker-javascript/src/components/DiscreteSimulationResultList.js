import { vectorOperators } from "@doenet/utils";
import {
    returnNumberDisplayAttributes,
    returnNumberDisplayStateVariableDefinitions,
} from "../utils/numberDisplay";
import { roundForDisplay } from "../utils/math";
import BlockComponent from "./abstract/BlockComponent";

export default class DiscreteSimulationResultList extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            onChange: this.onChange.bind(this),
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }
    static componentType = "DiscreteSimulationResultList";
    static rendererType = "spreadsheet";

    static excludeFromSchema = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.width = {
            description: "Display width of the results list.",
            createComponentOfType: "componentSize",
            createStateVariable: "width",
            defaultValue: { size: 100, isAbsolute: false },
            public: true,
            forRenderer: true,
        };
        attributes.minNumRows = {
            description: "Minimum number of rows to display.",
            createComponentOfType: "number",
            createStateVariable: "minNumRows",
            defaultValue: 1,
            public: true,
            forRenderer: true,
        };
        attributes.minNumColumns = {
            description: "Minimum number of columns to display.",
            createComponentOfType: "number",
            createStateVariable: "minNumColumns",
            defaultValue: 1,
            public: true,
            forRenderer: true,
        };
        attributes.height = {
            createComponentOfType: "componentSize",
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
        attributes.allIterates = {
            createComponentOfType: "mathList",
            createStateVariable: "allIterates",
            defaultValue: [],
        };
        attributes.headerRow = {
            createComponentOfType: "textList",
            createStateVariable: "headerRow",
            defaultValue: null,
        };

        Object.assign(attributes, returnNumberDisplayAttributes());

        return attributes;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnNumberDisplayStateVariableDefinitions(),
        );

        stateVariableDefinitions.cells = {
            forRenderer: true,
            shadowVariable: true,
            returnDependencies: () => ({
                allIterates: {
                    dependencyType: "stateVariable",
                    variableName: "allIterates",
                },
                headerRow: {
                    dependencyType: "stateVariable",
                    variableName: "headerRow",
                },
                displayDigits: {
                    dependencyType: "stateVariable",
                    variableName: "displayDigits",
                },
                displayDecimals: {
                    dependencyType: "stateVariable",
                    variableName: "displayDecimals",
                },
                displaySmallAsZero: {
                    dependencyType: "stateVariable",
                    variableName: "displaySmallAsZero",
                },
            }),
            definition({ dependencyValues }) {
                let cells = [];

                let numComponents = 1;
                let haveVector = false;

                if (
                    dependencyValues.allIterates.length > 0 &&
                    Array.isArray(dependencyValues.allIterates[0].tree) &&
                    vectorOperators.includes(
                        dependencyValues.allIterates[0].tree[0],
                    )
                ) {
                    numComponents =
                        dependencyValues.allIterates[0].tree.length - 1;
                    haveVector = true;
                }

                if (dependencyValues.headerRow) {
                    let headerRow = [];
                    let headerLen = Math.min(
                        dependencyValues.headerRow.length,
                        numComponents + 1,
                    );
                    for (let comp = 0; comp < headerLen; comp++) {
                        headerRow.push(dependencyValues.headerRow[comp]);
                    }
                    cells.push(headerRow);
                }

                for (let [
                    ind,
                    iter,
                ] of dependencyValues.allIterates.entries()) {
                    let cell = [ind.toString()];
                    for (let comp = 0; comp < numComponents; comp++) {
                        let val = iter;
                        if (haveVector) {
                            val = val.get_component(comp);
                        }
                        let rounded = roundForDisplay({
                            value: val,
                            dependencyValues,
                        });
                        // catch exceptions until math-expressions can handle
                        // complex numbers
                        try {
                            cell.push(rounded.toString());
                        } catch (e) {
                            cell.push("");
                        }
                    }
                    cells.push(cell);
                }

                return { setValue: { cells } };
            },
        };

        stateVariableDefinitions.numRows = {
            description: "Number of rows in the results list.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                minNumRows: {
                    dependencyType: "stateVariable",
                    variableName: "minNumRows",
                },
                cells: {
                    dependencyType: "stateVariable",
                    variableName: "cells",
                },
            }),
            definition({ dependencyValues }) {
                let numRows = dependencyValues.minNumRows;
                if (!Number.isFinite(numRows)) {
                    numRows = 4;
                }
                numRows = Math.max(numRows, dependencyValues.cells.length);
                return { setValue: { numRows } };
            },
        };

        stateVariableDefinitions.numColumns = {
            description: "Number of columns in the results list.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                minNumColumns: {
                    dependencyType: "stateVariable",
                    variableName: "minNumColumns",
                },
                cells: {
                    dependencyType: "stateVariable",
                    variableName: "cells",
                },
            }),
            definition({ dependencyValues }) {
                let numColumns = dependencyValues.minNumColumns;
                if (!Number.isFinite(numColumns)) {
                    numColumns = 4;
                }
                for (let row of dependencyValues.cells) {
                    if (row) {
                        numColumns = Math.max(numColumns, row.length);
                    }
                }
                return { setValue: { numColumns } };
            },
        };

        stateVariableDefinitions.height = {
            description: "Display height of the results list.",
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
                        height = 50 + dependencyValues.numRows * 20;
                    } else {
                        height = 130; // value if numRows = 4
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
