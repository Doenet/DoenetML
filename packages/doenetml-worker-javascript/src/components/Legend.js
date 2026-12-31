import GraphicalComponent from "./abstract/GraphicalComponent";

export default class Legend extends GraphicalComponent {
    static componentType = "legend";

    // A legend draws text and a box in the page's colors, not lines or
    // markers in a style's: with no style it is style 0, the page's text, as
    // text is (its swatches are in their objects' styles, INHERITANCE-1.5).
    static drawsInStyleColors = false;

    // Only a `<graph>` reads it: placed where it is taken only as any component
    // (`<section>`), it does nothing, and is an invalid child there
    // (`doenet-w0107`, `placedWhereNoParentUsesIt` in `ChildMatcher.ts`).
    static usedOnlyWhereListed = true;

    static componentDocs = {
        summary: "A legend describing the contents of a graph",
    };
    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        // A legend describes the rest of the graph, so it belongs on top of it.
        // Layer 1 puts every piece of the legend above the whole of layer 0,
        // where graphical components sit unless an author says otherwise.
        // Honoring `layer` with the inherited default of 0 would instead have
        // interleaved the legend with the components it describes, and would
        // have lowered its labels and marker swatches: while the renderer
        // ignored `layer` those took JSXGraph's own element defaults, which
        // draw text and points at layer 9, above the 0-6 band that Doenet's
        // layer 0 occupies.
        attributes.layer.defaultValue = 1;

        attributes.position = {
            description: "Position of the legend on the graph.",
            createComponentOfType: "text",
            createStateVariable: "position",
            defaultValue: "upperRight",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "upperRight",
                    description: "Place the legend in the upper-right corner.",
                },
                {
                    value: "upperLeft",
                    description: "Place the legend in the upper-left corner.",
                },
                {
                    value: "lowerRight",
                    description: "Place the legend in the lower-right corner.",
                },
                {
                    value: "lowerLeft",
                    description: "Place the legend in the lower-left corner.",
                },
            ],
        };

        attributes.boxed = {
            description:
                "Whether to draw an opaque box behind the legend so that graph contents passing behind it stay hidden.",
            createComponentOfType: "boolean",
            createStateVariable: "boxed",
            defaultValue: false,
            public: true,
            forRenderer: true,
        };

        attributes.displayClosedSwatches = {
            description:
                "Whether to render closed/filled swatches in the legend.",
            createComponentOfType: "boolean",
            createStateVariable: "displayClosedSwatches",
            defaultValue: false,
            public: true,
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "labels",
                componentTypes: ["label"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.graphicalElementNames = {
            returnDependencies: () => ({
                graphAncestor: {
                    dependencyType: "ancestor",
                    componentType: "graph",
                    variableNames: ["graphicalDescendants"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.graphAncestor) {
                    return {
                        setValue: {
                            graphicalElementNames:
                                dependencyValues.graphAncestor.stateValues.graphicalDescendants.map(
                                    (x) => x.componentIdx,
                                ),
                        },
                    };
                } else {
                    return { setValue: { graphicalElementNames: null } };
                }
            },
        };

        // Each element carries both the light-mode and the dark-mode color of
        // the object it stands for, and the renderer picks between them. The
        // theme is a document-level concern the renderer holds and the worker
        // has no view of, so a color flattened to one theme here would leave
        // the swatch disagreeing with the object it labels in the other.
        stateVariableDefinitions.legendElements = {
            forRenderer: true,
            stateVariablesDeterminingDependencies: ["graphicalElementNames"],
            returnDependencies: ({ stateValues }) => {
                let dependencies = {
                    labelChildren: {
                        dependencyType: "child",
                        childGroups: ["labels"],
                        variableNames: [
                            "value",
                            "hasLatex",
                            "forObjectComponentIdx",
                            "forObjectListEntry",
                        ],
                    },
                    displayClosedSwatches: {
                        dependencyType: "stateVariable",
                        variableName: "displayClosedSwatches",
                    },
                };

                if (stateValues.graphicalElementNames) {
                    dependencies.numGraphicalElements = {
                        dependencyType: "value",
                        value: stateValues.graphicalElementNames.length,
                    };
                    for (let [
                        ind,
                        cIdx,
                    ] of stateValues.graphicalElementNames.entries()) {
                        dependencies[`graphicalElement${ind}`] = {
                            dependencyType: "multipleStateVariables",
                            componentIdx: cIdx,
                            variableNames: [
                                "selectedStyle",
                                "styleNumber",
                                "filled",
                                "entrySelectedStyle",
                                "numEntries",
                            ],
                            variablesOptional: true,
                        };
                        dependencies[`graphicalElement${ind}AdapterSource`] = {
                            dependencyType: "adapterSource",
                            componentIdx: cIdx,
                        };
                        dependencies[`graphicalElement${ind}ShadowSource`] = {
                            dependencyType: "shadowSource",
                            componentIdx: cIdx,
                        };
                    }
                }

                return dependencies;
            },
            definition({ dependencyValues, componentInfoObjects }) {
                let legendElements = [];

                if (dependencyValues.numGraphicalElements > 0) {
                    let pointStyleNumbersFound = [];
                    let closedPathStyleNumbersFound = [];
                    let otherStyleNumbersFound = [];

                    let graphicalDescendantsLeft = [];
                    for (
                        let ind = 0;
                        ind < dependencyValues.numGraphicalElements;
                        ind++
                    ) {
                        let graphicalElement =
                            dependencyValues[`graphicalElement${ind}`];
                        // a list of points or vectors stands for them all,
                        // with its own style
                        const entryType =
                            componentInfoObjects.allComponentClasses[
                                graphicalElement?.componentType
                            ]?.listEntryComponentType;
                        if (entryType !== undefined) {
                            graphicalElement = {
                                ...graphicalElement,
                                componentType: entryType,
                            };
                        }
                        let adapter =
                            dependencyValues[
                                `graphicalElement${ind}AdapterSource`
                            ];
                        if (adapter) {
                            // if have adapter, use that componentIdx instead,
                            // since that would be the name used in forObjectComponentIdx
                            graphicalElement = { ...graphicalElement };
                            graphicalElement.componentIdx =
                                adapter.componentIdx;
                        }

                        // XXX: this is not a perfect solution to the fact that we cannot tell
                        // if we are from a reference by looking that the name starts with "__".
                        // Really, we should use the shadow source only if we have reference like $P
                        // but not if we extend such <point extend="$P" name="P2" styleNumber="4" />!!!
                        // Adding both an imperfect stopgap
                        let shadowSource =
                            dependencyValues[
                                `graphicalElement${ind}ShadowSource`
                            ];
                        if (shadowSource) {
                            // if have shadow source, use that componentIdx as well,
                            const graphicalElement2 = JSON.parse(
                                JSON.stringify(graphicalElement),
                            );
                            graphicalElement2.componentIdx =
                                shadowSource.componentIdx;
                            graphicalDescendantsLeft.push(graphicalElement2);
                        }

                        graphicalDescendantsLeft.push(graphicalElement);

                        // An entry of a list that a label is for
                        // (`forObject="$pl[2]"`) is an element of its own,
                        // in the entry's style.
                        if (entryType !== undefined) {
                            graphicalDescendantsLeft.push(
                                ...listEntryElementsForLabels({
                                    list: graphicalElement,
                                    listIndices: [
                                        graphicalElement.componentIdx,
                                        shadowSource?.componentIdx,
                                    ],
                                    labelChildren:
                                        dependencyValues.labelChildren,
                                }),
                            );
                        }
                    }

                    let graphicalDescendantComponentIndicesLeft =
                        graphicalDescendantsLeft.map((x) => x.componentIdx);

                    let labelsInOrder = [];
                    let labelsByComponentIdx = {};
                    for (let labelChild of dependencyValues.labelChildren) {
                        let labelInfo = {
                            value: labelChild.stateValues.value,
                            hasLatex: labelChild.stateValues.hasLatex,
                        };
                        if (labelChild.stateValues.forObjectComponentIdx) {
                            labelsByComponentIdx[
                                labelChild.stateValues.forObjectComponentIdx
                            ] = labelInfo;

                            // in this first pass, we only mark the styleNumber as being taken
                            // so that in the second pass, undesignated labels skip this style number
                            // even if they come before this label
                            let ind =
                                graphicalDescendantComponentIndicesLeft.indexOf(
                                    labelChild.stateValues
                                        .forObjectComponentIdx,
                                );
                            if (ind !== -1) {
                                let comp = graphicalDescendantsLeft[ind];
                                if (
                                    componentInfoObjects.isInheritedComponentType(
                                        {
                                            inheritedComponentType:
                                                comp.componentType,
                                            baseComponentType: "point",
                                        },
                                    )
                                ) {
                                    pointStyleNumbersFound.push(
                                        comp.stateValues.styleNumber,
                                    );
                                } else if (
                                    dependencyValues.displayClosedSwatches &&
                                    componentInfoObjects.allComponentClasses[
                                        comp.componentType
                                    ].representsClosedPath
                                ) {
                                    closedPathStyleNumbersFound.push(
                                        comp.stateValues.styleNumber,
                                    );
                                } else if (comp.componentType !== "legend") {
                                    otherStyleNumbersFound.push(
                                        comp.stateValues.styleNumber,
                                    );
                                }
                            }
                        }
                        labelsInOrder.push({
                            labelInfo,
                            forObject:
                                labelChild.stateValues.forObjectComponentIdx,
                        });
                    }

                    // first find any style numbers found by labels with designated targets

                    for (let label of labelsInOrder) {
                        let componentForLabel;
                        if (label.forObject) {
                            let ind =
                                graphicalDescendantComponentIndicesLeft.indexOf(
                                    label.forObject,
                                );
                            if (ind !== -1) {
                                componentForLabel =
                                    graphicalDescendantsLeft[ind];
                                graphicalDescendantsLeft.splice(ind, 1);
                                graphicalDescendantComponentIndicesLeft.splice(
                                    ind,
                                    1,
                                );
                            }
                        } else {
                            for (
                                let ind = 0;
                                ind < graphicalDescendantsLeft.length;
                                ind++
                            ) {
                                let comp = graphicalDescendantsLeft[ind];
                                if (
                                    !(comp.componentIdx in labelsByComponentIdx)
                                ) {
                                    if (
                                        componentInfoObjects.isInheritedComponentType(
                                            {
                                                inheritedComponentType:
                                                    comp.componentType,
                                                baseComponentType: "point",
                                            },
                                        )
                                    ) {
                                        if (
                                            !pointStyleNumbersFound.includes(
                                                comp.stateValues.styleNumber,
                                            )
                                        ) {
                                            componentForLabel = comp;
                                            break;
                                        }
                                    } else if (
                                        dependencyValues.displayClosedSwatches &&
                                        componentInfoObjects
                                            .allComponentClasses[
                                            comp.componentType
                                        ].representsClosedPath
                                    ) {
                                        if (
                                            !closedPathStyleNumbersFound.includes(
                                                comp.stateValues.styleNumber,
                                            )
                                        ) {
                                            componentForLabel = comp;
                                            break;
                                        }
                                    } else if (
                                        comp.componentType !== "legend"
                                    ) {
                                        if (
                                            !otherStyleNumbersFound.includes(
                                                comp.stateValues.styleNumber,
                                            )
                                        ) {
                                            componentForLabel = comp;
                                            break;
                                        }
                                    }
                                }
                            }
                        }

                        if (componentForLabel) {
                            let selectedStyle =
                                componentForLabel.stateValues.selectedStyle;
                            let styleNumber =
                                componentForLabel.stateValues.styleNumber;
                            if (
                                componentInfoObjects.isInheritedComponentType({
                                    inheritedComponentType:
                                        componentForLabel.componentType,
                                    baseComponentType: "point",
                                })
                            ) {
                                pointStyleNumbersFound.push(styleNumber);
                                legendElements.push({
                                    swatchType: "marker",
                                    markerStyle: selectedStyle.markerStyle,
                                    markerColor: selectedStyle.markerColor,
                                    markerColorDarkMode:
                                        selectedStyle.markerColorDarkMode,
                                    markerSize: selectedStyle.markerSize,
                                    lineOpacity: selectedStyle.lineOpacity,
                                    label: label.labelInfo,
                                });
                            } else if (
                                dependencyValues.displayClosedSwatches &&
                                componentInfoObjects.allComponentClasses[
                                    componentForLabel.componentType
                                ].representsClosedPath
                            ) {
                                closedPathStyleNumbersFound.push(styleNumber);
                                legendElements.push({
                                    swatchType: "rectangle",
                                    lineStyle: selectedStyle.lineStyle,
                                    lineColor: selectedStyle.lineColor,
                                    lineColorDarkMode:
                                        selectedStyle.lineColorDarkMode,
                                    lineWidth: selectedStyle.lineWidth,
                                    lineOpacity: selectedStyle.lineOpacity,
                                    fillColor: selectedStyle.fillColor,
                                    fillColorDarkMode:
                                        selectedStyle.fillColorDarkMode,
                                    filled: componentForLabel.stateValues
                                        .filled,
                                    fillOpacity: selectedStyle.fillOpacity,
                                    label: label.labelInfo,
                                });
                            } else {
                                otherStyleNumbersFound.push(styleNumber);
                                legendElements.push({
                                    swatchType: "line",
                                    lineStyle: selectedStyle.lineStyle,
                                    lineColor: selectedStyle.lineColor,
                                    lineColorDarkMode:
                                        selectedStyle.lineColorDarkMode,
                                    lineWidth: selectedStyle.lineWidth,
                                    lineOpacity: selectedStyle.lineOpacity,
                                    label: label.labelInfo,
                                });
                            }
                        }
                    }
                }
                return { setValue: { legendElements } };
            },
        };

        stateVariableDefinitions.graphLimits = {
            forRenderer: true,
            returnDependencies: () => ({
                graphAncestor: {
                    dependencyType: "ancestor",
                    componentType: "graph",
                    variableNames: ["xMin", "xMax", "yMin", "yMax"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.graphAncestor) {
                    return {
                        setValue: {
                            graphLimits:
                                dependencyValues.graphAncestor.stateValues,
                        },
                    };
                } else {
                    return { setValue: { graphLimits: null } };
                }
            },
        };

        return stateVariableDefinitions;
    }
}

/**
 * The legend elements for the entries of the list `list` (a graphical
 * element whose `componentType` is its entries') that it has and that labels among
 * `labelChildren` are for (`forObjectListEntry`), whether they name the list
 * by its index or by one in `listIndices` (the component a reference to the
 * list shadows). Each is keyed by the index the label names it by, in the
 * entry's style (`entrySelectedStyle`) and, for an entry in the list's
 * style, with the list's style number.
 */
function listEntryElementsForLabels({ list, listIndices, labelChildren }) {
    const elements = [];
    const entriesAdded = new Set();
    for (const labelChild of labelChildren) {
        const listEntry = labelChild.stateValues.forObjectListEntry;
        const entryIdx = labelChild.stateValues.forObjectComponentIdx;
        if (
            !listEntry ||
            !listIndices.includes(listEntry.listIdx) ||
            !(listEntry.entryIndex < list.stateValues.numEntries) ||
            entriesAdded.has(entryIdx)
        ) {
            continue;
        }
        entriesAdded.add(entryIdx);
        const entrySelectedStyle =
            list.stateValues.entrySelectedStyle?.[listEntry.entryIndex];
        const inListStyle =
            entrySelectedStyle === undefined ||
            JSON.stringify(entrySelectedStyle) ===
                JSON.stringify(list.stateValues.selectedStyle);
        elements.push({
            componentType: list.componentType,
            componentIdx: entryIdx,
            stateValues: {
                selectedStyle:
                    entrySelectedStyle ?? list.stateValues.selectedStyle,
                styleNumber: inListStyle
                    ? list.stateValues.styleNumber
                    : undefined,
                filled: list.stateValues.filled,
            },
        });
    }
    return elements;
}
