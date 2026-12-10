import BlockComponent from "../abstract/BlockComponent";

export default class OrbitalDiagram extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }

    static componentType = "orbitalDiagram";

    /**
     * Its value is its one `<orbitalDiagram>` child, or else its first math
     * list (the math `<list>` its sugar wraps its text in, or a
     * `<tupleList>`), so of one written on its copy and the source's, the
     * last written wins (REFERENCES-1.7, `addChildrenFromComposite`, #2486).
     */
    static childGroupsReadOnce = ["orbitalDiagrams", "mathLists"];

    static componentDocs = {
        summary:
            "Renders an orbital diagram showing electrons in atomic orbitals as up/down arrows in boxes",
    };

    static variableForImplicitProp = "value";
    static implicitPropReturnsSameType = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.labels = {
            createComponentOfType: "textList",
            createStateVariable: "labels",
            defaultValue: [],
            description: "Text labels for each orbital row.",
        };
        return attributes;
    }

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["string", "math", "number"];

    static returnSugarInstructions() {
        let sugarInstructions = [
            {
                replacementFunction: function ({
                    matchedChildren,
                    nComponents,
                    stateIdInfo,
                }) {
                    if (
                        matchedChildren.length === 1 &&
                        typeof matchedChildren[0] !== "string"
                    ) {
                        return { success: false };
                    }

                    // a math `<list>` (D46 part 1 item 11), as the load
                    // makes one (`listTypesAtLoad.ts`), which has run
                    return {
                        success: true,
                        newChildren: [
                            {
                                type: "serialized",
                                componentType: "mathList",
                                componentIdx: nComponents++,
                                stateId: stateIdInfo
                                    ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                                    : undefined,
                                children: matchedChildren,
                                attributes: {},
                                doenetAttributes: { writtenAs: "list" },
                                state: {},
                            },
                        ],
                        nComponents,
                    };
                },
            },
        ];

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "mathLists",
                componentTypes: ["mathList"],
            },
            {
                group: "orbitalDiagrams",
                componentTypes: ["orbitalDiagram"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.value = {
            description:
                "The orbital diagram value as a list of rows, each with a label and boxes containing up/down arrows.",
            defaultValue: [{ orbitalText: "", boxes: [] }],
            public: true,
            shadowingInstructions: {
                createComponentOfType: this.componentType,
            },
            forRenderer: true,
            returnDependencies: () => ({
                orbitalDiagramChildren: {
                    dependencyType: "child",
                    childGroups: ["orbitalDiagrams"],
                    variableNames: ["value"],
                },
                mathListChildren: {
                    dependencyType: "child",
                    childGroups: ["mathLists"],
                    variableNames: ["maths"],
                },
                labels: {
                    dependencyType: "stateVariable",
                    variableName: "labels",
                },
            }),
            definition: function ({ dependencyValues }) {
                function processedValues() {
                    function boxFromEntry(entry) {
                        if (entry === "u" || entry === "U") {
                            return "U";
                        } else if (entry === "d" || entry === "D") {
                            return "D";
                        } else if (entry === "e" || entry === "E") {
                            return "";
                        } else if (Array.isArray(entry) && entry[0] === "*") {
                            let str = "";
                            for (let fac of entry.slice(1)) {
                                if (fac === "u" || fac === "U") {
                                    str += "U";
                                } else if (fac === "d" || fac === "D") {
                                    str += "D";
                                } else {
                                    // if any factor is not a u or d, create empty box
                                    return "";
                                }
                            }
                            return str;
                        } else {
                            // create empty box
                            return "";
                        }
                    }

                    if (dependencyValues.orbitalDiagramChildren.length === 1) {
                        return dependencyValues.orbitalDiagramChildren[0]
                            .stateValues.value;
                    }

                    let rows = [];
                    if (
                        dependencyValues.mathListChildren[0]?.stateValues.maths
                            .length > 0
                    ) {
                        let valuesList =
                            dependencyValues.mathListChildren[0].stateValues
                                .maths;
                        for (let [rowInd, row] of valuesList.entries()) {
                            let orbitalText = "";
                            if (dependencyValues.labels[rowInd]) {
                                orbitalText = dependencyValues.labels[rowInd];
                            }
                            let boxes = [];
                            if (
                                Array.isArray(row.tree) &&
                                row.tree[0] === "tuple"
                            ) {
                                for (let entry of row.tree.slice(1)) {
                                    boxes.push(boxFromEntry(entry));
                                }
                            } else {
                                boxes.push(boxFromEntry(row.tree));
                            }
                            rows.push({ orbitalText, boxes });
                        }

                        return rows;
                    } else {
                        return [{ orbitalText: "", boxes: [] }];
                    }
                }

                return {
                    setValue: {
                        value: processedValues(),
                    },
                };
            },
        };

        return stateVariableDefinitions;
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
