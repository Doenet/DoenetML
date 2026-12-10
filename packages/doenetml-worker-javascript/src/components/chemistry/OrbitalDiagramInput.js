import BlockComponent from "../abstract/BlockComponent";
import {
    returnLabelAttributes,
    returnLabelStateVariableDefinitions,
    returnRenderOnlyLabelChildDefinitions,
} from "../../utils/label";

export default class OrbitalDiagramInput extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            addRow: this.addRow.bind(this),
            removeRow: this.removeRow.bind(this),
            addBox: this.addBox.bind(this),
            removeBox: this.removeBox.bind(this),
            addUpArrow: this.addUpArrow.bind(this),
            addDownArrow: this.addDownArrow.bind(this),
            removeArrow: this.removeArrow.bind(this),
            updateRowText: this.updateRowText.bind(this),
            selectRow: this.selectRow.bind(this),
            selectBox: this.selectBox.bind(this),
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }

    static componentType = "orbitalDiagramInput";
    // renders its `<label>` child (INHERITANCE-1.9, #1279)
    static renderChildren = true;
    // An input, which stands for what it holds: a `<orbitalDiagram>`, an object, so it
    // is of that object's type (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isValue = true;

    static componentDocs = {
        summary:
            "An interactive widget where students fill in an orbital diagram by adding boxes, rows, and up/down arrows (block-level; does not inherit from Input)",
    };

    static variableForImplicitProp = "value";

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        // labeled as every input is (INHERITANCE-1.9, #1279)
        Object.assign(attributes, returnLabelAttributes());
        attributes.prefill = {
            createComponentOfType: "orbitalDiagram",
            createStateVariable: "prefill",
            defaultValue: [],
            description:
                "An orbital diagram used to prefill the input before the student begins.",
        };
        attributes.prefillLabel = {
            createComponentOfType: "textList",
            createStateVariable: "prefillLabel",
            defaultValue: [],
            description: "Text labels to prefill for each orbital row.",
        };
        return attributes;
    }

    static returnChildGroups() {
        return [
            ...super.returnChildGroups(),
            {
                group: "labels",
                componentTypes: ["label"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // A `<label>` child labels it, as it does every input (INHERITANCE-1.9,
        // #1279).
        Object.assign(
            stateVariableDefinitions,
            returnLabelStateVariableDefinitions(),
            returnRenderOnlyLabelChildDefinitions(),
        );

        stateVariableDefinitions.value = {
            description: "The current orbital diagram entered by the student.",
            defaultValue: [{ orbitalText: "", boxes: [] }],
            hasEssential: true,
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "orbitalDiagram",
            },
            returnDependencies: () => ({
                prefill: {
                    dependencyType: "stateVariable",
                    variableName: "prefill",
                },
                prefillLabel: {
                    dependencyType: "stateVariable",
                    variableName: "prefillLabel",
                },
            }),
            definition: function ({ dependencyValues }) {
                function processedPrefill() {
                    if (dependencyValues.prefill?.length > 0) {
                        let value = JSON.parse(
                            JSON.stringify(dependencyValues.prefill),
                        );
                        for (let [rowInd, row] of value.entries()) {
                            if (dependencyValues.prefillLabel[rowInd]) {
                                row.orbitalText =
                                    dependencyValues.prefillLabel[rowInd];
                            }
                        }

                        return value;
                    } else {
                        return [{ orbitalText: "", boxes: [] }];
                    }
                }

                return {
                    useEssentialOrDefaultValue: {
                        value: {
                            get defaultValue() {
                                return processedPrefill();
                            },
                        },
                    },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "value",
                            value: desiredStateVariableValues.value,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.rows = {
            description:
                "The orbital diagram rows in display order (reversed from the underlying value).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "orbitalDiagram",
            },
            forRenderer: true,
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
            }),
            definition({ dependencyValues }) {
                let rows = [...dependencyValues.value].reverse();

                return { setValue: { rows } };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "value",
                            desiredValue: [
                                ...desiredStateVariableValues.rows,
                            ].reverse(),
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.numRows = {
            description: "The number of orbital rows in the diagram.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                rows: {
                    dependencyType: "stateVariable",
                    variableName: "rows",
                },
            }),
            definition: function ({ dependencyValues }) {
                return { setValue: { numRows: dependencyValues.rows.length } };
            },
        };

        stateVariableDefinitions.selectedRowIndex = {
            description:
                "Index of the currently selected orbital row (1-based; 0 if none selected).",
            defaultValue: 0,
            hasEssential: true,
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({}),
            definition: function () {
                return {
                    useEssentialOrDefaultValue: { selectedRowIndex: true },
                };
            },
            async inverseDefinition({
                desiredStateVariableValues,
                stateValues,
            }) {
                let numRows = await stateValues.numRows;

                let desiredRowIndex =
                    desiredStateVariableValues.selectedRowIndex;
                if (Number.isFinite(desiredRowIndex)) {
                    desiredRowIndex = Math.min(
                        numRows,
                        Math.max(0, Math.round(desiredRowIndex)),
                    );
                } else {
                    desiredRowIndex = 0;
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "selectedRowIndex",
                            value: desiredRowIndex,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.selectedBoxIndex = {
            description:
                "Index of the currently selected box within the selected row (1-based; 0 if none selected).",
            defaultValue: 0,
            hasEssential: true,
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({}),
            definition: function () {
                return {
                    useEssentialOrDefaultValue: { selectedBoxIndex: true },
                };
            },
            async inverseDefinition({ desiredStateVariableValues }) {
                let desiredBoxIndex =
                    desiredStateVariableValues.selectedBoxIndex;
                if (Number.isFinite(desiredBoxIndex)) {
                    desiredBoxIndex = Math.max(0, Math.round(desiredBoxIndex));
                } else {
                    desiredBoxIndex = 0;
                }

                // TODO: do we want to keep selectedBoxIndex to only valid values for row
                // The below was an attempt, but it doesn't keep it consistent
                // if one changes the row number afterward

                // let rows = await stateValues.rows;
                // let numRows = await stateValues.numRows;

                // let selectedRowIndex0 = await stateValues.selectedRowIndex - 1;

                // let activeRowIndex0 = numRows - selectedRowIndex0 - 1;

                // let desiredBoxIndex = desiredStateVariableValues.selectedBoxIndex;

                // let nBoxesInRow = rows[activeRowIndex0]?.boxes.length;
                // if (nBoxesInRow === undefined) {
                //   desiredBoxIndex = 0;
                // } else {
                //   if (Number.isFinite(desiredBoxIndex)) {
                //     desiredBoxIndex = Math.min(nBoxesInRow, Math.max(0, Math.round(desiredBoxIndex)));
                //   } else {
                //     desiredBoxIndex = 0;
                //   }
                // }

                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "selectedBoxIndex",
                            value: desiredBoxIndex,
                        },
                    ],
                };
            },
        };

        return stateVariableDefinitions;
    }

    async addRow({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let oldRows = await this.stateValues.rows;
        let newRows = JSON.parse(JSON.stringify(oldRows));
        if (oldRows.length < 20) {
            //maximum number of rows
            newRows = [{ orbitalText: "", boxes: [] }, ...oldRows];
        }

        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "rows",
                value: newRows,
            },
        ];

        //If a row was selected deselect it
        let selectedRowIndex0 = (await this.stateValues.selectedRowIndex) - 1;
        if (selectedRowIndex0 !== -1) {
            updateInstructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "selectedRowIndex",
                value: 0,
            });
        }

        //If a box was selected deselect it
        let selectedBoxIndex0 = (await this.stateValues.selectedBoxIndex) - 1;
        if (selectedBoxIndex0 !== -1) {
            updateInstructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "selectedBoxIndex",
                value: 0,
            });
        }

        return await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    rows: newRows,
                },
            },
        });
    }

    async removeRow({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let oldRows = await this.stateValues.rows;
        let selectedRowIndex0 = (await this.stateValues.selectedRowIndex) - 1;
        let newRows = JSON.parse(JSON.stringify(oldRows));
        if (oldRows.length > 1) {
            //Don't delete the last one
            let removeRowIndex0 = oldRows.length - 1 - selectedRowIndex0;
            if (selectedRowIndex0 === -1) {
                removeRowIndex0 = 0;
            }
            newRows.splice(removeRowIndex0, 1);
        }

        return await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "rows",
                    value: newRows,
                },
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "selectedRowIndex",
                    value: 0,
                },
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "selectedBoxIndex",
                    value: 0,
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
                result: {
                    rows: newRows,
                },
            },
        });
    }

    async addBox({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let oldRows = await this.stateValues.rows;
        let newRows = JSON.parse(JSON.stringify(oldRows));
        let selectedRowIndex0 = (await this.stateValues.selectedRowIndex) - 1;

        let activeRowIndex0 = oldRows.length - selectedRowIndex0 - 1;
        if (selectedRowIndex0 === -1) {
            activeRowIndex0 = 0;
        }

        if (newRows[activeRowIndex0].boxes.length < 17) {
            //maximum boxes in one row
            newRows[activeRowIndex0].boxes.push("");
        }

        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "rows",
                value: newRows,
            },
        ];

        if (selectedRowIndex0 !== -1) {
            // //Add selection to added box if another box was selected
            //   let newIndex = newRows[activeRowIndex].boxes.length -1;
            //Remove box selection on adding box
            let newIndex = 0;
            updateInstructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "selectedBoxIndex",
                value: newIndex,
            });
        }

        return await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    rows: newRows,
                },
            },
        });
    }

    async removeBox({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let oldRows = await this.stateValues.rows;
        let newRows = JSON.parse(JSON.stringify(oldRows));
        let selectedRowIndex0 = (await this.stateValues.selectedRowIndex) - 1;

        let activeRowIndex0 = oldRows.length - selectedRowIndex0 - 1;
        if (selectedRowIndex0 === -1) {
            activeRowIndex0 = 0;
        }
        let selectedBoxIndex0 = (await this.stateValues.selectedBoxIndex) - 1;
        let activeBoxIndex0 = selectedBoxIndex0;
        if (selectedBoxIndex0 === -1) {
            activeBoxIndex0 = newRows[activeRowIndex0].boxes.length - 1;
        }

        newRows[activeRowIndex0].boxes.splice(activeBoxIndex0, 1);

        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "rows",
                value: newRows,
            },
        ];

        //If selected box is removed remove selection too
        if (selectedBoxIndex0 !== -1) {
            updateInstructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "selectedBoxIndex",
                value: 0,
            });
        }

        return await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    rows: newRows,
                },
            },
        });
    }

    async addUpArrow({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let oldRows = await this.stateValues.rows;
        let newRows = JSON.parse(JSON.stringify(oldRows));
        let selectedRowIndex0 = (await this.stateValues.selectedRowIndex) - 1;

        let activeRowIndex0 = oldRows.length - selectedRowIndex0 - 1;
        if (selectedRowIndex0 === -1) {
            activeRowIndex0 = 0;
        }
        let selectedBoxIndex0 = (await this.stateValues.selectedBoxIndex) - 1;
        let activeBoxIndex0 = selectedBoxIndex0;
        if (selectedBoxIndex0 === -1) {
            activeBoxIndex0 = newRows[activeRowIndex0].boxes.length - 1;
        }

        if (
            newRows[activeRowIndex0].boxes.length > 0 && //Has to have a box to put an arrow in it
            newRows[activeRowIndex0].boxes[activeBoxIndex0].length < 3 //Limit number of arrows
        ) {
            newRows[activeRowIndex0].boxes[activeBoxIndex0] =
                newRows[activeRowIndex0].boxes[activeBoxIndex0] + "U";
        }
        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "rows",
                value: newRows,
            },
        ];

        return await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    rows: newRows,
                },
            },
        });
    }

    async addDownArrow({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let oldRows = await this.stateValues.rows;
        let newRows = JSON.parse(JSON.stringify(oldRows));
        let selectedRowIndex0 = (await this.stateValues.selectedRowIndex) - 1;

        let activeRowIndex0 = oldRows.length - selectedRowIndex0 - 1;
        if (selectedRowIndex0 === -1) {
            activeRowIndex0 = 0;
        }
        let selectedBoxIndex0 = (await this.stateValues.selectedBoxIndex) - 1;
        let activeBoxIndex0 = selectedBoxIndex0;
        if (selectedBoxIndex0 === -1) {
            activeBoxIndex0 = newRows[activeRowIndex0].boxes.length - 1;
        }

        if (
            newRows[activeRowIndex0].boxes.length > 0 && //Has to have a box to put an arrow in it
            newRows[activeRowIndex0].boxes[activeBoxIndex0].length < 3 //Limit number of arrows
        ) {
            newRows[activeRowIndex0].boxes[activeBoxIndex0] =
                newRows[activeRowIndex0].boxes[activeBoxIndex0] + "D";
        }
        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "rows",
                value: newRows,
            },
        ];

        return await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    rows: newRows,
                },
            },
        });
    }

    async removeArrow({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let oldRows = await this.stateValues.rows;
        let newRows = JSON.parse(JSON.stringify(oldRows));
        let selectedRowIndex0 = (await this.stateValues.selectedRowIndex) - 1;

        let activeRowIndex0 = oldRows.length - selectedRowIndex0 - 1;
        if (selectedRowIndex0 === -1) {
            activeRowIndex0 = 0;
        }
        let selectedBoxIndex0 = (await this.stateValues.selectedBoxIndex) - 1;
        let activeBoxIndex0 = selectedBoxIndex0;
        if (selectedBoxIndex0 === -1) {
            activeBoxIndex0 = newRows[activeRowIndex0].boxes.length - 1;
        }

        if (
            newRows[activeRowIndex0].boxes.length > 0 && //Has to have a box to remove an arrow from it
            newRows[activeRowIndex0].boxes[activeBoxIndex0].length > 0 //Has to have an arrow to remove
        ) {
            newRows[activeRowIndex0].boxes[activeBoxIndex0] = newRows[
                activeRowIndex0
            ].boxes[activeBoxIndex0].slice(0, -1);
        }
        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "rows",
                value: newRows,
            },
        ];

        return await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    rows: newRows,
                },
            },
        });
    }

    async updateRowText({
        newValue,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let oldRows = await this.stateValues.rows;
        let newRows = JSON.parse(JSON.stringify(oldRows));
        let selectedRowIndex0 = (await this.stateValues.selectedRowIndex) - 1;

        let activeRowIndex0 = oldRows.length - selectedRowIndex0 - 1;
        if (selectedRowIndex0 === -1) {
            activeRowIndex0 = 0;
        }

        newRows[activeRowIndex0].orbitalText = newValue;

        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "rows",
                value: newRows,
            },
        ];

        return await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    rows: newRows,
                },
            },
        });
    }

    async selectRow({
        index,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        return await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "selectedRowIndex",
                    value: index,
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
                result: {
                    selectedRowIndex: index,
                },
            },
        });
    }

    async selectBox({
        index,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        return await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "selectedBoxIndex",
                    value: index,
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
                result: {
                    selectedBoxIndex: index,
                },
            },
        });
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
