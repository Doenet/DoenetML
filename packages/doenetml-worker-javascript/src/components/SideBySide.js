import {
    childRendersSomething,
    listItemChildVisibilityDependency,
    returnPassThroughListItemChildStateVariableDefinitions,
} from "../utils/listItemChild";
import BlockComponent from "./abstract/BlockComponent";
import me from "math-expressions";
import { codedDiagnostic } from "../utils/diagnostics";
const { max } = me.math;

/**
 * The `width` attribute component, or `null` when it isn't written or gives
 * a size it can't read (`width="$w %"` with `w` negative), which is read as
 * if it weren't written (`ComponentSize.js`): the widths of an `<sbsGroup>`
 * it is in, or the widths shared out. A width written to the component still
 * goes to the `width` written (its inverses don't use this), which makes it
 * one it can read again, as before.
 */
function readableWidthAttr(widthAttr) {
    return widthAttr !== null && widthAttr.stateValues.componentSize !== null
        ? widthAttr
        : null;
}

export class SideBySide extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }
    static componentType = "sideBySide";
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;

    static componentDocs = {
        summary: "Renders children in a side-by-side horizontal layout",
    };
    static renderChildren = true;
    static canDisplayChildErrors = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.width = {
            createComponentOfType: "componentSize",
            description: "Total rendered width of the side-by-side container.",
        };
        attributes.widths = {
            createComponentOfType: "_componentSizeList",
            description: "List of widths for each panel.",
        };

        attributes.margins = {
            createComponentOfType: "_componentSizeList",
            description:
                "Two margin widths applied to every panel: the first on the panel's leading side and the second on its trailing side, following the writing direction.",
        };

        attributes.vAlign = {
            createComponentOfType: "text",
            toLowerCase: true,
            validValues: [
                { value: "top", description: "Align panels to the top." },
                {
                    value: "middle",
                    description: "Vertically center panels.",
                },
                {
                    value: "bottom",
                    description: "Align panels to the bottom.",
                },
            ],
            description: "Default vertical alignment for all panels.",
        };
        attributes.vAligns = {
            createComponentOfType: "textList",
            toLowerCase: true,
            validValues: [
                { value: "top", description: "Align the panel to the top." },
                {
                    value: "middle",
                    description: "Vertically center the panel.",
                },
                {
                    value: "bottom",
                    description: "Align the panel to the bottom.",
                },
            ],
            description: "Per-panel vertical alignment values.",
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "blocks",
                componentTypes: ["_block"],
            },
            {
                group: "errors",
                componentTypes: ["_error"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // listItemInlineAlignment and childrenToRenderInlineForListItem share the same
        // parent-list membership check, so they are computed together.
        stateVariableDefinitions.listItemInlineAlignment = {
            forRenderer: true,
            additionalStateVariablesDefined: [
                { variableName: "childrenToRenderInlineForListItem" },
            ],
            returnDependencies: () => ({
                parentChildrenToRenderInlineForListItem: {
                    dependencyType: "parentStateVariable",
                    variableName: "childrenToRenderInlineForListItem",
                },
                blockChildren: {
                    dependencyType: "child",
                    childGroups: ["blocks"],
                    ...listItemChildVisibilityDependency(),
                },
            }),
            definition({
                dependencyValues,
                componentIdx,
                componentInfoObjects,
            }) {
                const shouldRenderInline =
                    dependencyValues.parentChildrenToRenderInlineForListItem
                        ?.map((c) => c.componentIdx)
                        .includes(componentIdx);

                if (!shouldRenderInline) {
                    return {
                        setValue: {
                            listItemInlineAlignment: "none",
                            childrenToRenderInlineForListItem: [],
                        },
                    };
                }

                // Use baseline alignment when the leading panel is a plain
                // paragraph so the list-item number aligns with its text; use
                // flex-start for block-level content (graphs, choiceInputs, etc.)
                // so the number aligns with the top of the content instead.
                //
                // The panel it is read off has to be one that is *on the screen*
                // (`childRendersSomething()`, the same test the other links of
                // this chain apply). A hidden panel keeps its slot in the row's
                // widths but the renderer draws no box for it, so a `baseline`
                // read off a `<p hide>` lines the number up with the next
                // panel's baseline — the bottom of a `<graph>` — rather than the
                // top of the content the reader sees.
                //
                // Only the alignment comes from one panel; the forward still goes
                // to every panel, hidden or not, since that is what suppresses
                // each panel's top margin and they all sit at the top of the row.
                // A hidden panel has no margin to suppress, so leaving it in that
                // list is invisible either way.
                const leadingPanel = dependencyValues.blockChildren?.find(
                    (child) =>
                        childRendersSomething(child, componentInfoObjects),
                );
                return {
                    setValue: {
                        listItemInlineAlignment:
                            leadingPanel?.componentType === "p"
                                ? "baseline"
                                : "flex-start",
                        childrenToRenderInlineForListItem:
                            dependencyValues.blockChildren,
                    },
                };
            },
        };

        stateVariableDefinitions.numPanels = {
            forRenderer: true,
            returnDependencies: () => ({
                blockChildren: {
                    dependencyType: "child",
                    childGroups: ["blocks"],
                    skipComponentIndices: true,
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        numPanels: dependencyValues.blockChildren.length,
                    },
                    checkForActualChange: { numPanels: true },
                };
            },
        };

        // have separate state variable for essential widths so that
        // if have a parent sbsgroup, can determine which widths have been changed
        // and so should override the parent sbsGroup width
        stateVariableDefinitions.essentialWidths = {
            isArray: true,
            entryPrefixes: ["essentialWidth"],
            defaultValueByArrayKey: () => null,
            hasEssential: true,
            returnArraySizeDependencies: () => ({
                numPanels: {
                    dependencyType: "stateVariable",
                    variableName: "numPanels",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numPanels];
            },
            returnArrayDependenciesByKey: () => ({}),
            arrayDefinitionByKey({ arrayKeys }) {
                let essentialWidths = {};
                for (let arrayKey of arrayKeys) {
                    essentialWidths[arrayKey] = true;
                }

                return { useEssentialOrDefaultValue: { essentialWidths } };
            },
            inverseArrayDefinitionByKey({ desiredStateVariableValues }) {
                let value = {};
                for (let arrayKey in desiredStateVariableValues.essentialWidths) {
                    value[arrayKey] =
                        desiredStateVariableValues.essentialWidths[arrayKey];
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "essentialWidths",
                            value,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.allWidthsSpecified = {
            additionalStateVariablesDefined: ["widthsAbsolute"],
            returnDependencies() {
                return {
                    numPanels: {
                        dependencyType: "stateVariable",
                        variableName: "numPanels",
                    },
                    widthAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "width",
                        variableNames: ["componentSize"],
                    },
                    widthsAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "widths",
                        variableNames: ["numComponents", "componentSizes"],
                    },
                    parentWidths: {
                        dependencyType: "parentStateVariable",
                        parentComponentType: "sbsGroup",
                        variableName: `specifiedWidths`,
                    },
                    parentWidthsAbsolute: {
                        dependencyType: "parentStateVariable",
                        parentComponentType: "sbsGroup",
                        variableName: `widthsAbsolute`,
                    },
                    essentialWidth: {
                        dependencyType: "stateVariable",
                        variableName: `essentialWidths`,
                    },
                };
            },
            definition({ dependencyValues }) {
                let allWidthsSpecified = [];
                let widthsAbsolute = null;
                let foundAbsolute = false;
                let diagnostics = [];

                let nWidthsSpecifiedFromAttrs;
                let usingSingleWidth = false;

                const widthAttr = readableWidthAttr(dependencyValues.widthAttr);
                if (dependencyValues.widthsAttr !== null) {
                    nWidthsSpecifiedFromAttrs =
                        dependencyValues.widthsAttr.stateValues.numComponents;
                } else if (widthAttr !== null) {
                    nWidthsSpecifiedFromAttrs = dependencyValues.numPanels;
                    usingSingleWidth = true;
                } else {
                    nWidthsSpecifiedFromAttrs = 0;
                }

                for (let ind = 0; ind < dependencyValues.numPanels; ind++) {
                    let thisAbsolute = null;

                    if (ind < nWidthsSpecifiedFromAttrs) {
                        if (usingSingleWidth) {
                            if (
                                dependencyValues.widthAttr.stateValues
                                    .componentSize
                            ) {
                                allWidthsSpecified[ind] =
                                    dependencyValues.widthAttr.stateValues.componentSize.size;
                                thisAbsolute = Boolean(
                                    dependencyValues.widthAttr.stateValues
                                        .componentSize.isAbsolute,
                                );
                            } else {
                                allWidthsSpecified[ind] = null;
                            }
                        } else {
                            if (
                                dependencyValues.widthsAttr.stateValues
                                    .componentSizes[ind]
                            ) {
                                allWidthsSpecified[ind] =
                                    dependencyValues.widthsAttr.stateValues.componentSizes[
                                        ind
                                    ].size;
                                thisAbsolute = Boolean(
                                    dependencyValues.widthsAttr.stateValues
                                        .componentSizes[ind].isAbsolute,
                                );
                            } else {
                                allWidthsSpecified[ind] = null;
                            }
                        }
                    } else {
                        if (dependencyValues.parentWidths) {
                            if (dependencyValues.essentialWidth[ind] === null) {
                                allWidthsSpecified[ind] =
                                    dependencyValues.parentWidths[ind];
                            } else {
                                allWidthsSpecified[ind] =
                                    dependencyValues.essentialWidth[ind];
                            }
                            thisAbsolute =
                                dependencyValues.parentWidthsAbsolute;
                        } else {
                            allWidthsSpecified[ind] =
                                dependencyValues.essentialWidth[ind];
                        }
                    }

                    if (thisAbsolute) {
                        foundAbsolute = true;
                    }
                }

                if (foundAbsolute) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0018",
                            args: { component: "sideBySide" },
                        }),
                    );
                }
                widthsAbsolute = false;

                // treat any non-numeric widths as being unspecified
                allWidthsSpecified = allWidthsSpecified.map((x) =>
                    Number.isFinite(x) ? x : null,
                );

                return {
                    setValue: { allWidthsSpecified, widthsAbsolute },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.essentialMargins = {
            isArray: true,
            entryPrefixes: ["essentialMargin"],
            hasEssential: true,
            defaultValueByArrayKey: () => null,
            returnArraySizeDependencies: () => ({}),
            returnArraySize() {
                return [2];
            },
            returnArrayDependenciesByKey: () => ({}),
            arrayDefinitionByKey({ arrayKeys }) {
                let essentialMargins = {};
                for (let arrayKey of arrayKeys) {
                    essentialMargins[arrayKey] = true;
                }

                return { useEssentialOrDefaultValue: { essentialMargins } };
            },
            inverseArrayDefinitionByKey({ desiredStateVariableValues }) {
                let value = {};
                for (let arrayKey in desiredStateVariableValues.essentialMargins) {
                    value[arrayKey] =
                        desiredStateVariableValues.essentialMargins[arrayKey];
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "essentialMargins",
                            value,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.allMarginsSpecified = {
            additionalStateVariablesDefined: ["marginsAbsolute"],
            returnDependencies() {
                return {
                    numPanels: {
                        dependencyType: "stateVariable",
                        variableName: "numPanels",
                    },
                    marginsAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "margins",
                        variableNames: ["numComponents", "componentSizes"],
                    },
                    parentMargins: {
                        dependencyType: "parentStateVariable",
                        parentComponentType: "sbsGroup",
                        variableName: `specifiedMargins`,
                    },
                    parentMarginsAbsolute: {
                        dependencyType: "parentStateVariable",
                        parentComponentType: "sbsGroup",
                        variableName: `marginsAbsolute`,
                    },
                    essentialMargins: {
                        dependencyType: "stateVariable",
                        variableName: `essentialMargins`,
                    },
                };
            },
            definition({ dependencyValues }) {
                let allMarginsSpecified = [];
                let marginsAbsolute = null;
                let secondMarginAbsolute = null;
                let diagnostics = [];

                if (dependencyValues.marginsAttr === null) {
                    if (dependencyValues.parentMargins) {
                        marginsAbsolute =
                            dependencyValues.parentMarginsAbsolute;
                        for (let ind = 0; ind < 2; ind++) {
                            if (
                                dependencyValues.essentialMargins[ind] === null
                            ) {
                                allMarginsSpecified[ind] =
                                    dependencyValues.parentMargins[ind];
                            } else {
                                allMarginsSpecified[ind] =
                                    dependencyValues.essentialMargins[ind];
                            }
                        }
                    } else {
                        for (let ind = 0; ind < 2; ind++) {
                            allMarginsSpecified[ind] =
                                dependencyValues.essentialMargins[ind];
                        }
                    }
                } else if (
                    dependencyValues.marginsAttr.stateValues.numComponents === 0
                ) {
                    for (let ind = 0; ind < 2; ind++) {
                        allMarginsSpecified[ind] =
                            dependencyValues.essentialMargins[ind];
                    }
                } else if (
                    dependencyValues.marginsAttr.stateValues.numComponents === 1
                ) {
                    let margin = null;
                    if (
                        dependencyValues.marginsAttr.stateValues
                            .componentSizes[0]
                    ) {
                        margin =
                            dependencyValues.marginsAttr.stateValues
                                .componentSizes[0].size;
                        if (!Number.isFinite(margin)) {
                            margin = null;
                        }
                        marginsAbsolute = Boolean(
                            dependencyValues.marginsAttr.stateValues
                                .componentSizes[0].isAbsolute,
                        );
                    }
                    allMarginsSpecified = [margin, margin];
                } else {
                    if (
                        dependencyValues.marginsAttr.stateValues
                            .componentSizes[0]
                    ) {
                        // two (or more) components of marginsAttr
                        marginsAbsolute = Boolean(
                            dependencyValues.marginsAttr.stateValues
                                .componentSizes[0].isAbsolute,
                        );
                    } else {
                        marginsAbsolute = false;
                    }
                    if (
                        dependencyValues.marginsAttr.stateValues
                            .componentSizes[1]
                    ) {
                        secondMarginAbsolute = Boolean(
                            dependencyValues.marginsAttr.stateValues
                                .componentSizes[1].isAbsolute,
                        );
                    } else {
                        secondMarginAbsolute = false;
                    }

                    allMarginsSpecified =
                        dependencyValues.marginsAttr.stateValues.componentSizes
                            .slice(0, 2)
                            .map((x) =>
                                x && Number.isFinite(x.size) ? x.size : null,
                            );
                }

                if (secondMarginAbsolute || marginsAbsolute) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0019",
                            args: { component: "sideBySide" },
                        }),
                    );
                }

                marginsAbsolute = false;

                return {
                    setValue: { allMarginsSpecified, marginsAbsolute },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.absoluteMeasurements = {
            description:
                "Whether children's widths are interpreted in absolute units.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            forRenderer: true,
            returnDependencies: () => ({
                widthsAbsolute: {
                    dependencyType: "stateVariable",
                    variableName: "widthsAbsolute",
                },
                marginsAbsolute: {
                    dependencyType: "stateVariable",
                    variableName: "marginsAbsolute",
                },
            }),
            definition({ dependencyValues }) {
                // Note: this currently doesn't do anything,
                // as we set widthsAbsolute and marginsAbsolute to false.

                // TODO: if we don't plan on implementing absolute sizes,
                // we could delete this state variable

                return { setValue: { absoluteMeasurements: false } };
            },
        };

        stateVariableDefinitions.allWidths = {
            description: "All children's widths combined.",
            additionalStateVariablesDefined: [
                "allMargins",
                {
                    variableName: "gapWidth",
                    public: true,
                    description:
                        "The gap width between panels as a percentage of the total container width.",
                    shadowingInstructions: {
                        createComponentOfType: "number",
                    },
                    forRenderer: true,
                },
            ],
            returnDependencies: () => ({
                numPanels: {
                    dependencyType: "stateVariable",
                    variableName: "numPanels",
                },
                allWidthsSpecified: {
                    dependencyType: "stateVariable",
                    variableName: "allWidthsSpecified",
                },
                allMarginsSpecified: {
                    dependencyType: "stateVariable",
                    variableName: "allMarginsSpecified",
                },
                absoluteMeasurements: {
                    dependencyType: "stateVariable",
                    variableName: "absoluteMeasurements",
                },
            }),
            definition({ dependencyValues }) {
                let diagnostics = [];

                let gapWidth = 0;
                let allWidths = [...dependencyValues.allWidthsSpecified];
                let allMargins = [...dependencyValues.allMarginsSpecified];

                let totalWidthSpecified = 0;
                let nWidthsUndefined = 0;

                for (let ind = 0; ind < dependencyValues.numPanels; ind++) {
                    let width = allWidths[ind];
                    if (width === null) {
                        nWidthsUndefined++;
                    } else {
                        totalWidthSpecified += width;
                    }
                }

                let totalMarginSpecified = 0;
                let nMarginsUndefined = 0;

                for (let ind = 0; ind < 2; ind++) {
                    let margin = allMargins[ind];
                    if (margin === null) {
                        nMarginsUndefined++;
                    } else {
                        totalMarginSpecified += margin;
                    }
                }
                totalMarginSpecified *= dependencyValues.numPanels;

                if (!dependencyValues.absoluteMeasurements) {
                    if (totalWidthSpecified + totalMarginSpecified >= 100) {
                        // we are already over 100%
                        // anything null becomes width 0
                        // everything else is normalized to add up to 100

                        let normalization =
                            100 / (totalWidthSpecified + totalMarginSpecified);
                        for (
                            let ind = 0;
                            ind < dependencyValues.numPanels;
                            ind++
                        ) {
                            if (allWidths[ind] === null) {
                                allWidths[ind] = 0;
                            } else {
                                allWidths[ind] *= normalization;
                            }
                        }
                        for (let ind = 0; ind < 2; ind++) {
                            let margin = allMargins[ind];
                            if (margin === null) {
                                allMargins[ind] = 0;
                            } else {
                                allMargins[ind] *= normalization;
                            }
                        }
                    } else {
                        // since we are under 100%, we try the following to get to 100%
                        // 1. if there are any null widths,
                        //    define them to be the same value that makes the total 100%
                        //    and make any null margins be zero
                        // 2. else, if there are any null margins,
                        //    define them to be the same value that makes the total 100%
                        // 3. else if there two or panels, set gapWidth to make the total 100%
                        // 4. else if there is one panel, expand the trailing margin
                        // 5. do nothing (child groups aren't matched)

                        if (nWidthsUndefined > 0) {
                            let newWidth =
                                (100 -
                                    (totalWidthSpecified +
                                        totalMarginSpecified)) /
                                nWidthsUndefined;
                            for (
                                let ind = 0;
                                ind < dependencyValues.numPanels;
                                ind++
                            ) {
                                if (allWidths[ind] === null) {
                                    allWidths[ind] = newWidth;
                                }
                            }

                            for (let ind = 0; ind < 2; ind++) {
                                let margin = allMargins[ind];
                                if (margin === null) {
                                    allMargins[ind] = 0;
                                }
                            }
                        } else if (nMarginsUndefined > 0) {
                            let newMargin =
                                (100 -
                                    (totalWidthSpecified +
                                        totalMarginSpecified)) /
                                (nMarginsUndefined *
                                    dependencyValues.numPanels);
                            for (let ind = 0; ind < 2; ind++) {
                                if (allMargins[ind] === null) {
                                    allMargins[ind] = newMargin;
                                }
                            }
                        } else if (dependencyValues.numPanels > 1) {
                            gapWidth =
                                (100 -
                                    (totalWidthSpecified +
                                        totalMarginSpecified)) /
                                (dependencyValues.numPanels - 1);
                        } else if (dependencyValues.numPanels === 1) {
                            allMargins[1] =
                                100 - (allMargins[0] + allWidths[0]);
                        } else {
                            diagnostics.push(
                                codedDiagnostic({
                                    type: "warning",
                                    code: "doenet-w0020",
                                    args: { component: "sideBySide" },
                                }),
                            );
                        }
                    }
                } else {
                    // we won't reach here, as we've set all measurements to relative
                }

                return {
                    setValue: { allWidths, allMargins, gapWidth },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.widths = {
            description: "The list of child widths.",
            public: true,
            isArray: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            entryPrefixes: ["width"],
            forRenderer: true,
            returnArraySizeDependencies: () => ({
                numPanels: {
                    dependencyType: "stateVariable",
                    variableName: "numPanels",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numPanels];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                // Note: only the allWidths dependency is used to calculate widths
                // The other dependencies are used in the inverse direction
                // to facilitate single keys being changed at a time
                let globalDependencies = {
                    allWidths: {
                        dependencyType: "stateVariable",
                        variableName: `allWidths`,
                    },
                    widthsAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "widths",
                        variableNames: [`numComponents`],
                    },
                    widthAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "width",
                        variableNames: ["componentSize"],
                    },
                    absoluteMeasurements: {
                        dependencyType: "stateVariable",
                        variableName: "absoluteMeasurements",
                    },
                };

                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        widthsAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "widths",
                            variableNames: [`componentSize${varEnding}`],
                        },
                        essentialWidth: {
                            dependencyType: "stateVariable",
                            variableName: `essentialWidth${varEnding}`,
                        },
                    };
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                let widths = {};
                for (let arrayKey of arrayKeys) {
                    widths[arrayKey] =
                        globalDependencyValues.allWidths[arrayKey];
                }

                return { setValue: { widths } };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
                dependencyValuesByKey,
                globalDependencyValues,
                arraySize,
            }) {
                let nWidthsSpecifiedFromAttrs;
                let usingSingleWidth = false;

                if (globalDependencyValues.widthsAttr !== null) {
                    nWidthsSpecifiedFromAttrs =
                        globalDependencyValues.widthsAttr.stateValues
                            .numComponents;
                } else if (globalDependencyValues.widthAttr !== null) {
                    nWidthsSpecifiedFromAttrs = arraySize[0];
                    usingSingleWidth = true;
                } else {
                    nWidthsSpecifiedFromAttrs = 0;
                }

                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.widths) {
                    let arrayIndex = Number(arrayKey);

                    if (arrayIndex < nWidthsSpecifiedFromAttrs) {
                        if (usingSingleWidth) {
                            // last one wins
                            instructions.push({
                                setDependency: "widthAttr",
                                desiredValue: {
                                    size: desiredStateVariableValues.widths[
                                        arrayKey
                                    ],
                                    isAbsolute:
                                        globalDependencyValues.absoluteMeasurements,
                                },
                                variableIndex: 0,
                            });
                        } else {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey].widthsAttr,
                                desiredValue: {
                                    size: desiredStateVariableValues.widths[
                                        arrayKey
                                    ],
                                    isAbsolute:
                                        globalDependencyValues.absoluteMeasurements,
                                },
                                variableIndex: 0,
                            });
                        }
                    } else {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey].essentialWidth,
                            desiredValue:
                                desiredStateVariableValues.widths[arrayKey],
                        });
                    }
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.margins = {
            description: "Margins between adjacent children.",
            public: true,
            isArray: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            entryPrefixes: ["margin"],
            forRenderer: true,
            returnArraySizeDependencies: () => ({}),
            returnArraySize() {
                return [2];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                // Note: only the allMargins dependency is used to calculate widths
                // The other dependencies are used in the inverse direction
                // to facilitate single keys being changed at a time
                let globalDependencies = {
                    allMargins: {
                        dependencyType: "stateVariable",
                        variableName: `allMargins`,
                    },
                    marginsAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "margins",
                        variableNames: [
                            "componentSize1",
                            "componentSize2",
                            "numComponents",
                        ],
                    },
                    absoluteMeasurements: {
                        dependencyType: "stateVariable",
                        variableName: "absoluteMeasurements",
                    },
                };

                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        essentialMargin: {
                            dependencyType: "stateVariable",
                            variableName: `essentialMargin${varEnding}`,
                        },
                    };
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                let margins = {};
                for (let arrayKey of arrayKeys) {
                    margins[arrayKey] =
                        globalDependencyValues.allMargins[arrayKey];
                }

                return { setValue: { margins } };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                dependencyNamesByKey,
            }) {
                let instructions = [];

                if (globalDependencyValues.marginsAttr === null) {
                    for (let arrayKey in desiredStateVariableValues.margins) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey].essentialMargin,
                            desiredValue:
                                desiredStateVariableValues.margins[arrayKey],
                        });
                    }
                } else if (!(
                    globalDependencyValues.marginsAttr.stateValues
                        .componentSize1 &&
                    Number.isFinite(
                        globalDependencyValues.marginsAttr.stateValues
                            .componentSize1.size,
                    )
                )) {
                    if ("0" in desiredStateVariableValues.margins) {
                        instructions.push({
                            setDependency: "marginsAttr",
                            desiredValue: {
                                size: desiredStateVariableValues.margins[0],
                                isAbsolute:
                                    globalDependencyValues.absoluteMeasurements,
                            },
                            variableIndex: 0,
                        });
                    } else {
                        // if didn't specify the first margin, then set the first margin
                        // to be equal to the second
                        // (since if we didn't overwrite the non-numeric first margin,
                        // the margins would still be null)
                        instructions.push({
                            setDependency: "marginsAttr",
                            desiredValue: {
                                size: desiredStateVariableValues.margins[1],
                                isAbsolute:
                                    globalDependencyValues.absoluteMeasurements,
                            },
                            variableIndex: 0,
                        });
                    }

                    if ("1" in desiredStateVariableValues.margins) {
                        if (
                            globalDependencyValues.marginsAttr.stateValues
                                .numComponents > 1
                        ) {
                            instructions.push({
                                setDependency: "marginsAttr",
                                desiredValue: {
                                    size: desiredStateVariableValues.margins[1],
                                    isAbsolute:
                                        globalDependencyValues.absoluteMeasurements,
                                },
                                variableIndex: 1,
                            });
                        }
                        // if didn't have a second margin specified,
                        // then we are forced to be symmetric
                    }
                } else {
                    let symmetricMargins =
                        globalDependencyValues.marginsAttr.stateValues
                            .numComponents === 1;

                    for (let arrayKey in desiredStateVariableValues.margins) {
                        if (symmetricMargins) {
                            // last one wins
                            instructions.push({
                                setDependency: "marginsAttr",
                                desiredValue: {
                                    size: desiredStateVariableValues.margins[
                                        arrayKey
                                    ],
                                    isAbsolute:
                                        globalDependencyValues.absoluteMeasurements,
                                },
                                variableIndex: 0,
                            });
                        } else {
                            let varEnding = Number(arrayKey) + 1;
                            instructions.push({
                                setDependency: "marginsAttr",
                                desiredValue: {
                                    size: desiredStateVariableValues.margins[
                                        arrayKey
                                    ],
                                    isAbsolute:
                                        globalDependencyValues.absoluteMeasurements,
                                },
                                variableIndex: arrayKey,
                            });
                        }
                    }
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.essentialValigns = {
            isArray: true,
            entryPrefixes: ["essentialValign"],
            defaultValueByArrayKey: () => null,
            hasEssential: true,
            returnArraySizeDependencies: () => ({
                numPanels: {
                    dependencyType: "stateVariable",
                    variableName: "numPanels",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numPanels];
            },
            returnArrayDependenciesByKey: () => ({}),
            arrayDefinitionByKey({ arrayKeys }) {
                let essentialValigns = {};
                for (let arrayKey of arrayKeys) {
                    essentialValigns[arrayKey] = true;
                }

                return { useEssentialOrDefaultValue: { essentialValigns } };
            },
            inverseArrayDefinitionByKey({ desiredStateVariableValues }) {
                let value = {};
                for (let arrayKey in desiredStateVariableValues.essentialValigns) {
                    value[arrayKey] =
                        desiredStateVariableValues.essentialValigns[arrayKey];
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "essentialValigns",
                            value,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.vAligns = {
            description: "Vertical alignment of each child.",
            public: true,
            isArray: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            entryPrefixes: ["vAlign"],
            forRenderer: true,
            returnArraySizeDependencies: () => ({
                numPanels: {
                    dependencyType: "stateVariable",
                    variableName: "numPanels",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numPanels];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let globalDependencies = {
                    valignAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "vAlign",
                        variableNames: ["value"],
                    },
                    valignsAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "vAligns",
                        variableNames: ["numComponents"],
                    },
                };
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        valignsAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "vAligns",
                            variableNames: [`text${varEnding}`],
                        },
                        parentValign: {
                            dependencyType: "parentStateVariable",
                            parentComponentType: "sbsGroup",
                            variableName: `vAlign${varEnding}`,
                        },
                        essentialValign: {
                            dependencyType: "stateVariable",
                            variableName: `essentialValign${varEnding}`,
                        },
                    };
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
                arraySize,
            }) {
                let vAligns = {};

                let nValignsSpecifiedFromAttrs;
                let usingSingleValign = false;

                if (globalDependencyValues.valignsAttr !== null) {
                    nValignsSpecifiedFromAttrs =
                        globalDependencyValues.valignsAttr.stateValues
                            .numComponents;
                } else if (globalDependencyValues.valignAttr !== null) {
                    nValignsSpecifiedFromAttrs = arraySize[0];
                    usingSingleValign = true;
                } else {
                    nValignsSpecifiedFromAttrs = 0;
                }

                for (let arrayKey of arrayKeys) {
                    let arrayIndex = Number(arrayKey);

                    if (arrayIndex < nValignsSpecifiedFromAttrs) {
                        if (usingSingleValign) {
                            vAligns[arrayKey] =
                                globalDependencyValues.valignAttr.stateValues.value.toLowerCase();
                        } else {
                            let varEnding = arrayIndex + 1;
                            vAligns[arrayKey] =
                                dependencyValuesByKey[
                                    arrayKey
                                ].valignsAttr.stateValues[
                                    `text${varEnding}`
                                ].toLowerCase();
                        }
                        if (
                            !["top", "middle", "bottom"].includes(
                                vAligns[arrayKey],
                            )
                        ) {
                            vAligns[arrayKey] = "top";
                        }
                    } else {
                        if (dependencyValuesByKey[arrayKey].parentValign) {
                            if (
                                dependencyValuesByKey[arrayKey]
                                    .essentialValign === null
                            ) {
                                vAligns[arrayKey] =
                                    dependencyValuesByKey[
                                        arrayKey
                                    ].parentValign;
                            } else {
                                vAligns[arrayKey] =
                                    dependencyValuesByKey[
                                        arrayKey
                                    ].essentialValign;
                            }
                        } else {
                            if (
                                dependencyValuesByKey[arrayKey]
                                    .essentialValign === null
                            ) {
                                vAligns[arrayKey] = "top";
                            } else {
                                vAligns[arrayKey] =
                                    dependencyValuesByKey[
                                        arrayKey
                                    ].essentialValign;
                            }
                        }
                    }
                }

                return { setValue: { vAligns } };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
                globalDependencyValues,
                arraySize,
            }) {
                let nValignsSpecifiedFromAttrs;
                let usingSingleValign = false;

                if (globalDependencyValues.valignsAttr !== null) {
                    nValignsSpecifiedFromAttrs =
                        globalDependencyValues.valignsAttr.stateValues
                            .numComponents;
                } else if (globalDependencyValues.valignAttr !== null) {
                    nValignsSpecifiedFromAttrs = arraySize[0];
                    usingSingleValign = true;
                } else {
                    nValignsSpecifiedFromAttrs = 0;
                }

                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.vAligns) {
                    let desiredValue =
                        desiredStateVariableValues.vAligns[
                            arrayKey
                        ].toLowerCase();
                    if (!["top", "middle", "bottom"].includes(desiredValue)) {
                        continue;
                    }

                    let arrayIndex = Number(arrayKey);

                    if (arrayIndex < nValignsSpecifiedFromAttrs) {
                        if (usingSingleValign) {
                            // last one wins
                            instructions.push({
                                setDependency: "valignAttr",
                                desiredValue,
                                variableIndex: 0,
                            });
                        } else {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey].valignsAttr,
                                desiredValue,
                                variableIndex: 0,
                            });
                        }
                    } else {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey].essentialValign,
                            desiredValue,
                        });
                    }
                }

                return {
                    success: true,
                    instructions,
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

export class SbsGroup extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }
    static componentType = "sbsGroup";
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;
    static rendererType = "containerBlock";
    static renderChildren = true;
    static canDisplayChildErrors = true;

    static componentDocs = {
        summary:
            "A group of `<sideBySide>` components that share alignment and spacing",
    };

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.width = {
            createComponentOfType: "componentSize",
            description: "Total rendered width of the side-by-side container.",
        };
        attributes.widths = {
            createComponentOfType: "_componentSizeList",
            description: "List of widths for each panel.",
        };

        attributes.margins = {
            createComponentOfType: "_componentSizeList",
            description:
                "Two margin widths applied to every panel: the first on the panel's leading side and the second on its trailing side, following the writing direction.",
        };

        attributes.vAlign = {
            createComponentOfType: "text",
            toLowerCase: true,
            validValues: [
                { value: "top", description: "Align panels to the top." },
                {
                    value: "middle",
                    description: "Vertically center panels.",
                },
                {
                    value: "bottom",
                    description: "Align panels to the bottom.",
                },
            ],
            description: "Default vertical alignment for all panels.",
        };
        attributes.vAligns = {
            createComponentOfType: "textList",
            toLowerCase: true,
            validValues: [
                { value: "top", description: "Align the panel to the top." },
                {
                    value: "middle",
                    description: "Vertically center the panel.",
                },
                {
                    value: "bottom",
                    description: "Align the panel to the bottom.",
                },
            ],
            description: "Per-panel vertical alignment values.",
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "sideBySides",
                componentTypes: ["sideBySide"],
            },
            {
                group: "errors",
                componentTypes: ["_error"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnPassThroughListItemChildStateVariableDefinitions(),
        );

        stateVariableDefinitions.maxNPanelsPerRow = {
            // forRenderer: true,
            returnDependencies: () => ({
                sideBySideChildren: {
                    dependencyType: "child",
                    childGroups: ["sideBySides"],
                    variableNames: ["numPanels"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        maxNPanelsPerRow:
                            dependencyValues.sideBySideChildren.length === 0
                                ? 0
                                : max(
                                      dependencyValues.sideBySideChildren.map(
                                          (x) => x.stateValues.numPanels,
                                      ),
                                  ),
                    },
                    checkForActualChange: { maxNPanelsPerRow: true },
                };
            },
        };

        stateVariableDefinitions.specifiedWidths = {
            additionalStateVariablesDefined: [
                {
                    variableName: "widthsAbsoluteArray",
                    isArray: true,
                },
            ],
            isArray: true,
            entryPrefixes: ["specifiedWidth"],
            hasEssential: true,
            defaultValueByArrayKey: () => null,
            returnArraySizeDependencies: () => ({
                maxNPanelsPerRow: {
                    dependencyType: "stateVariable",
                    variableName: "maxNPanelsPerRow",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.maxNPanelsPerRow];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let globalDependencies = {
                    widthAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "width",
                        variableNames: ["componentSize"],
                    },
                    widthsAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "widths",
                        variableNames: ["numComponents"],
                    },
                };
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        widthsAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "widths",
                            variableNames: [`componentSize${varEnding}`],
                        },
                    };
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
                arraySize,
            }) {
                let specifiedWidths = {};
                let essentialSpecifiedWidths = {};
                let widthsAbsoluteArray = {};

                let nWidthsSpecifiedFromAttrs;
                let usingSingleWidth = false;

                if (globalDependencyValues.widthsAttr !== null) {
                    nWidthsSpecifiedFromAttrs =
                        globalDependencyValues.widthsAttr.stateValues
                            .numComponents;
                } else if (
                    readableWidthAttr(globalDependencyValues.widthAttr) !== null
                ) {
                    nWidthsSpecifiedFromAttrs = arraySize[0];
                    usingSingleWidth = true;
                } else {
                    nWidthsSpecifiedFromAttrs = 0;
                }

                for (let arrayKey of arrayKeys) {
                    let arrayIndex = Number(arrayKey);

                    if (arrayIndex < nWidthsSpecifiedFromAttrs) {
                        if (usingSingleWidth) {
                            if (
                                globalDependencyValues.widthAttr.stateValues
                                    .componentSize
                            ) {
                                specifiedWidths[arrayKey] =
                                    globalDependencyValues.widthAttr.stateValues.componentSize.size;
                                widthsAbsoluteArray[arrayKey] =
                                    globalDependencyValues.widthAttr.stateValues.componentSize.isAbsolute;
                            }
                        } else {
                            let varEnding = arrayIndex + 1;
                            let widthComponentSize =
                                dependencyValuesByKey[arrayKey].widthsAttr
                                    .stateValues[`componentSize${varEnding}`];

                            if (widthComponentSize) {
                                specifiedWidths[arrayKey] =
                                    widthComponentSize.size;
                                widthsAbsoluteArray[arrayKey] =
                                    widthComponentSize.isAbsolute;
                            }
                        }
                    } else {
                        essentialSpecifiedWidths[arrayKey] = true;
                        widthsAbsoluteArray[arrayKey] = null;
                    }
                }

                let result = {
                    setValue: { widthsAbsoluteArray, specifiedWidths },
                };

                if (Object.keys(essentialSpecifiedWidths).length > 0) {
                    result.useEssentialOrDefaultValue = {
                        specifiedWidths: essentialSpecifiedWidths,
                    };
                }

                return result;
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
                globalDependencyValues,
                stateValues,
                arraySize,
            }) {
                let nWidthsSpecified;
                let usingSingleWidth = false;

                if (globalDependencyValues.widthsAttr !== null) {
                    nWidthsSpecified =
                        globalDependencyValues.widthsAttr.stateValues
                            .numComponents;
                } else if (globalDependencyValues.widthAttr !== null) {
                    nWidthsSpecified = arraySize[0];
                    usingSingleWidth = true;
                } else {
                    nWidthsSpecified = 0;
                }

                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.specifiedWidths) {
                    let arrayIndex = Number(arrayKey);

                    if (arrayIndex < nWidthsSpecified) {
                        if (usingSingleWidth) {
                            // last one wins
                            instructions.push({
                                setDependency: "widthAttr",
                                desiredValue: {
                                    size: desiredStateVariableValues
                                        .specifiedWidths[arrayKey],
                                    isAbsolute: stateValues.widthsAbsolute,
                                },
                                variableIndex: 0,
                            });
                        } else {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey].widthsAttr,
                                desiredValue: {
                                    size: desiredStateVariableValues
                                        .specifiedWidths[arrayKey],
                                    isAbsolute: stateValues.widthsAbsolute,
                                },
                                variableIndex: 0,
                            });
                        }
                    } else {
                        instructions.push({
                            setEssentialValue: "specifiedWidths",
                            value: {
                                [arrayKey]:
                                    desiredStateVariableValues.specifiedWidths[
                                        arrayKey
                                    ],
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

        stateVariableDefinitions.widthsAbsolute = {
            returnDependencies: () => ({
                widthsAbsoluteArray: {
                    dependencyType: "stateVariable",
                    variableName: "widthsAbsoluteArray",
                },
            }),
            definition({ dependencyValues }) {
                let widthsAbsolute = null;
                let foundAbsolute = false;
                let diagnostics = [];

                for (let ind in dependencyValues.widthsAbsoluteArray) {
                    let thisAbsolute =
                        dependencyValues.widthsAbsoluteArray[ind];
                    if (thisAbsolute !== null) {
                        thisAbsolute = Boolean(thisAbsolute);
                        if (thisAbsolute) {
                            foundAbsolute = true;
                        }
                    }
                }

                if (foundAbsolute) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0018",
                            args: { component: "sbsGroup" },
                        }),
                    );
                }
                widthsAbsolute = false;

                return {
                    setValue: { widthsAbsolute },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.specifiedMargins = {
            additionalStateVariablesDefined: [
                {
                    variableName: "marginsAbsoluteArray",
                    isArray: true,
                    entryPrefixes: ["marginAbsolute"],
                },
            ],
            isArray: true,
            entryPrefixes: ["specifiedMargin"],
            hasEssential: true,
            defaultValueByArrayKey: () => null,
            returnArraySizeDependencies: () => ({}),
            returnArraySize() {
                return [2];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let globalDependencies = {
                    marginsAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "margins",
                        variableNames: [
                            "componentSize1",
                            "componentSize2",
                            "numComponents",
                        ],
                    },
                };

                return { globalDependencies };
            },
            arrayDefinitionByKey({
                dependencyValuesByKey,
                globalDependencyValues,
                arrayKeys,
            }) {
                let specifiedMargins = {};
                let essentialSpecifiedMargins = {};
                let marginsAbsoluteArray = {};

                if (
                    globalDependencyValues.marginsAttr === null ||
                    globalDependencyValues.marginsAttr.stateValues
                        .numComponents === 0
                ) {
                    for (let arrayKey of arrayKeys) {
                        essentialSpecifiedMargins[arrayKey] = true;
                        marginsAbsoluteArray[arrayKey] = null;
                    }
                } else if (
                    globalDependencyValues.marginsAttr.stateValues
                        .numComponents === 1
                ) {
                    let margin = null,
                        absolute = null;
                    if (
                        globalDependencyValues.marginsAttr.stateValues
                            .componentSize1
                    ) {
                        margin =
                            globalDependencyValues.marginsAttr.stateValues
                                .componentSize1.size;
                        if (!Number.isFinite(margin)) {
                            margin = null;
                        }
                        absolute = Boolean(
                            globalDependencyValues.marginsAttr.stateValues
                                .componentSize1.isAbsolute,
                        );
                    }
                    for (let arrayKey of arrayKeys) {
                        specifiedMargins[arrayKey] = margin;
                        marginsAbsoluteArray[arrayKey] = absolute;
                    }
                } else {
                    // two (or more) components of marginsAttr
                    for (let arrayKey of arrayKeys) {
                        if (
                            globalDependencyValues.marginsAttr.stateValues[
                                `componentSize${Number(arrayKey) + 1}`
                            ]
                        ) {
                            let margin =
                                globalDependencyValues.marginsAttr.stateValues[
                                    `componentSize${Number(arrayKey) + 1}`
                                ].size;
                            if (!Number.isFinite(margin)) {
                                margin = null;
                            }
                            let absolute = Boolean(
                                globalDependencyValues.marginsAttr.stateValues[
                                    `componentSize${Number(arrayKey) + 1}`
                                ].isAbsolute,
                            );

                            specifiedMargins[arrayKey] = margin;
                            marginsAbsoluteArray[arrayKey] = absolute;
                        }
                    }
                }

                let result = {
                    setValue: { marginsAbsoluteArray, specifiedMargins },
                };

                if (Object.keys(essentialSpecifiedMargins).length > 0) {
                    result.useEssentialOrDefaultValue = {
                        specifiedMargins: essentialSpecifiedMargins,
                    };
                }

                return result;
            },
            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
                globalDependencyValues,
                stateValues,
            }) {
                let instructions = [];

                if (globalDependencyValues.marginsAttr === null) {
                    instructions.push({
                        setEssentialValue: "specifiedMargins",
                        value: desiredStateVariableValues.specifiedMargins,
                    });
                } else if (!(
                    globalDependencyValues.marginsAttr.stateValues
                        .componentSize1 &&
                    Number.isFinite(
                        globalDependencyValues.marginsAttr.stateValues
                            .componentSize1.size,
                    )
                )) {
                    if ("0" in desiredStateVariableValues.specifiedMargins) {
                        instructions.push({
                            setDependency: "marginsAttr",
                            desiredValue: {
                                size: desiredStateVariableValues
                                    .specifiedMargins[0],
                                isAbsolute: await stateValues.marginsAbsolute,
                            },
                            variableIndex: 0,
                        });
                    } else {
                        // if didn't specify the first margin, then set the first margin
                        // to be equal to the second
                        // (since if we didn't overwrite the non-numeric first margin,
                        // the margins would still be null)
                        instructions.push({
                            setDependency: "marginsAttr",
                            desiredValue: {
                                size: desiredStateVariableValues
                                    .specifiedMargins[1],
                                isAbsolute: await stateValues.marginsAbsolute,
                            },
                            variableIndex: 0,
                        });
                    }

                    if ("1" in desiredStateVariableValues.specifiedMargins) {
                        if (
                            globalDependencyValues.marginsAttr.stateValues
                                .numComponents > 1
                        ) {
                            instructions.push({
                                setDependency: "marginsAttr",
                                desiredValue: {
                                    size: desiredStateVariableValues
                                        .specifiedMargins[1],
                                    isAbsolute:
                                        await stateValues.marginsAbsolute,
                                },
                                variableIndex: 1,
                            });
                        }
                        // if didn't have a second margin specified,
                        // then we are forced to be symmetric
                    }
                } else {
                    let symmetricMargins =
                        globalDependencyValues.marginsAttr.stateValues
                            .numComponents === 1;

                    for (let arrayKey in desiredStateVariableValues.specifiedMargins) {
                        if (symmetricMargins) {
                            // last one wins
                            instructions.push({
                                setDependency: "marginsAttr",
                                desiredValue: {
                                    size: desiredStateVariableValues
                                        .specifiedMargins[arrayKey],
                                    isAbsolute:
                                        await stateValues.marginsAbsolute,
                                },
                                variableIndex: 0,
                            });
                        } else {
                            instructions.push({
                                setDependency: "marginsAttr",
                                desiredValue: {
                                    size: desiredStateVariableValues
                                        .specifiedMargins[arrayKey],
                                    isAbsolute:
                                        await stateValues.marginsAbsolute,
                                },
                                variableIndex: arrayKey,
                            });
                        }
                    }
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.marginsAbsolute = {
            returnDependencies: () => ({
                marginsAbsoluteArray: {
                    dependencyType: "stateVariable",
                    variableName: "marginsAbsoluteArray",
                },
            }),
            definition({ dependencyValues }) {
                let marginsAbsolute = null;
                let foundAbsolute = false;
                let diagnostics = [];

                for (let ind in dependencyValues.marginsAbsoluteArray) {
                    let thisAbsolute =
                        dependencyValues.marginsAbsoluteArray[ind];
                    if (thisAbsolute !== null) {
                        thisAbsolute = Boolean(thisAbsolute);

                        if (thisAbsolute) {
                            foundAbsolute = true;
                        }
                    }
                }

                if (foundAbsolute) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0019",
                            args: { component: "sbsGroup" },
                        }),
                    );
                }
                marginsAbsolute = false;

                return {
                    setValue: { marginsAbsolute },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.absoluteMeasurements = {
            public: true,
            description:
                "Whether children's widths are interpreted in absolute units.",
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            // forRenderer: true,
            returnDependencies: () => ({
                widthsAbsolute: {
                    dependencyType: "stateVariable",
                    variableName: "widthsAbsolute",
                },
                marginsAbsolute: {
                    dependencyType: "stateVariable",
                    variableName: "marginsAbsolute",
                },
            }),
            definition({ dependencyValues }) {
                // Note: this currently doesn't do anything,
                // as we set widthsAbsolute and marginsAbsolute to false.

                // TODO: if we don't plan on implementing absolute sizes,
                // we could delete this state variable

                return { setValue: { absoluteMeasurements: false } };
            },
        };

        stateVariableDefinitions.allWidths = {
            additionalStateVariablesDefined: [
                "allMargins",
                {
                    variableName: "gapWidth",
                    public: true,
                    description:
                        "The gap width between panels as a percentage of the total container width.",
                    shadowingInstructions: {
                        createComponentOfType: "number",
                    },
                    // forRenderer: true
                },
            ],
            returnDependencies: () => ({
                maxNPanelsPerRow: {
                    dependencyType: "stateVariable",
                    variableName: "maxNPanelsPerRow",
                },
                specifiedWidths: {
                    dependencyType: "stateVariable",
                    variableName: "specifiedWidths",
                },
                specifiedMargins: {
                    dependencyType: "stateVariable",
                    variableName: "specifiedMargins",
                },
                absoluteMeasurements: {
                    dependencyType: "stateVariable",
                    variableName: "absoluteMeasurements",
                },
            }),
            definition({ dependencyValues }) {
                let diagnostics = [];

                let gapWidth = 0;
                let allWidths = [...dependencyValues.specifiedWidths];
                let allMargins = [...dependencyValues.specifiedMargins];

                let totalWidthSpecified = 0;
                let nWidthsUndefined = 0;

                for (
                    let ind = 0;
                    ind < dependencyValues.maxNPanelsPerRow;
                    ind++
                ) {
                    let width = allWidths[ind];
                    if (width === null) {
                        nWidthsUndefined++;
                    } else {
                        totalWidthSpecified += width;
                    }
                }

                let totalMarginSpecified = 0;
                let nMarginsUndefined = 0;

                for (let ind = 0; ind < 2; ind++) {
                    let margin = allMargins[ind];
                    if (margin === null) {
                        nMarginsUndefined++;
                    } else {
                        totalMarginSpecified += margin;
                    }
                }
                totalMarginSpecified *= dependencyValues.maxNPanelsPerRow;

                if (!dependencyValues.absoluteMeasurements) {
                    if (totalWidthSpecified + totalMarginSpecified >= 100) {
                        // we are already over 100%
                        // anything null becomes width 0
                        // everything else is normalized to add up to 100

                        let normalization =
                            100 / (totalWidthSpecified + totalMarginSpecified);
                        for (
                            let ind = 0;
                            ind < dependencyValues.maxNPanelsPerRow;
                            ind++
                        ) {
                            if (allWidths[ind] === null) {
                                allWidths[ind] = 0;
                            } else {
                                allWidths[ind] *= normalization;
                            }
                        }
                        for (let ind = 0; ind < 2; ind++) {
                            let margin = allMargins[ind];
                            if (margin === null) {
                                allMargins[ind] = 0;
                            } else {
                                allMargins[ind] *= normalization;
                            }
                        }
                    } else {
                        // since we are under 100%, we try the following to get to 100%
                        // 1. if there are any null widths,
                        //    define them to be the same value that makes the total 100%
                        //    and make any null margins be zero
                        // 2. else, if there are any null margins,
                        //    define them to be the same value that makes the total 100%
                        // 3. else if there two or panels, set gapWidth to make the total 100%
                        // 4. else if there is one panel, expand the trailing margin
                        // 5. do nothing (child groups aren't matched)

                        if (nWidthsUndefined > 0) {
                            let newWidth =
                                (100 -
                                    (totalWidthSpecified +
                                        totalMarginSpecified)) /
                                nWidthsUndefined;
                            for (
                                let ind = 0;
                                ind < dependencyValues.maxNPanelsPerRow;
                                ind++
                            ) {
                                if (allWidths[ind] === null) {
                                    allWidths[ind] = newWidth;
                                }
                            }

                            for (let ind = 0; ind < 2; ind++) {
                                let margin = allMargins[ind];
                                if (margin === null) {
                                    allMargins[ind] = 0;
                                }
                            }
                        } else if (nMarginsUndefined > 0) {
                            let newMargin =
                                (100 -
                                    (totalWidthSpecified +
                                        totalMarginSpecified)) /
                                (nMarginsUndefined *
                                    dependencyValues.maxNPanelsPerRow);
                            for (let ind = 0; ind < 2; ind++) {
                                if (allMargins[ind] === null) {
                                    allMargins[ind] = newMargin;
                                }
                            }
                        } else if (dependencyValues.maxNPanelsPerRow > 1) {
                            gapWidth =
                                (100 -
                                    (totalWidthSpecified +
                                        totalMarginSpecified)) /
                                (dependencyValues.maxNPanelsPerRow - 1);
                        } else if (dependencyValues.maxNPanelsPerRow === 1) {
                            allMargins[1] =
                                100 - (allMargins[0] + allWidths[0]);
                        } else {
                            diagnostics.push(
                                codedDiagnostic({
                                    type: "warning",
                                    code: "doenet-w0020",
                                    args: { component: "sbsGroup" },
                                }),
                            );
                        }
                    }
                } else {
                    // we won't reach here, as we've set all measurements to relative
                }

                return {
                    setValue: { allWidths, allMargins, gapWidth },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.widths = {
            public: true,
            description: "The list of child widths.",
            isArray: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            entryPrefixes: ["width"],
            // forRenderer: true,
            returnArraySizeDependencies: () => ({
                maxNPanelsPerRow: {
                    dependencyType: "stateVariable",
                    variableName: "maxNPanelsPerRow",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.maxNPanelsPerRow];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let globalDependencies = {
                    allWidths: {
                        dependencyType: "stateVariable",
                        variableName: `allWidths`,
                    },
                };

                // Note: the specifiedWidth dependency is used only in the inverse direction
                // to facilitate single keys being changed at a time
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        specifiedWidth: {
                            dependencyType: "stateVariable",
                            variableName: `specifiedWidth${varEnding}`,
                        },
                    };
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                let widths = {};
                for (let arrayKey of arrayKeys) {
                    widths[arrayKey] =
                        globalDependencyValues.allWidths[arrayKey];
                }

                return { setValue: { widths } };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
            }) {
                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.widths) {
                    instructions.push({
                        setDependency:
                            dependencyNamesByKey[arrayKey].specifiedWidth,
                        desiredValue:
                            desiredStateVariableValues.widths[arrayKey],
                        variableIndex: 0,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.margins = {
            public: true,
            description: "Margins between adjacent children.",
            isArray: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            entryPrefixes: ["margin"],
            // forRenderer: true,
            returnArraySizeDependencies: () => ({}),
            returnArraySize() {
                return [2];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let globalDependencies = {
                    allMargins: {
                        dependencyType: "stateVariable",
                        variableName: `allMargins`,
                    },
                };

                // Note: the specifiedMargin dependency is used only in the inverse direction
                // to facilitate single keys being changed at a time
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        specifiedMargin: {
                            dependencyType: "stateVariable",
                            variableName: `specifiedMargin${varEnding}`,
                        },
                    };
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                let margins = {};
                for (let arrayKey of arrayKeys) {
                    margins[arrayKey] =
                        globalDependencyValues.allMargins[arrayKey];
                }

                return { setValue: { margins } };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
            }) {
                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.margins) {
                    instructions.push({
                        setDependency:
                            dependencyNamesByKey[arrayKey].specifiedMargin,
                        desiredValue:
                            desiredStateVariableValues.margins[arrayKey],
                        variableIndex: 0,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.vAligns = {
            public: true,
            description: "Vertical alignment of each child.",
            isArray: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            entryPrefixes: ["vAlign"],
            // forRenderer: true,
            hasEssential: true,
            defaultValueByArrayKey: () => "top",
            returnArraySizeDependencies: () => ({
                maxNPanelsPerRow: {
                    dependencyType: "stateVariable",
                    variableName: "maxNPanelsPerRow",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.maxNPanelsPerRow];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let globalDependencies = {
                    valignAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "vAlign",
                        variableNames: ["value"],
                    },
                    valignsAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "vAligns",
                        variableNames: ["numComponents"],
                    },
                };
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        valignsAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "vAligns",
                            variableNames: [`text${varEnding}`],
                        },
                    };
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
                arraySize,
            }) {
                let vAligns = {};
                let essentialValigns = {};

                let nValignsSpecified;
                let usingSingleValign = false;

                if (globalDependencyValues.valignsAttr !== null) {
                    nValignsSpecified =
                        globalDependencyValues.valignsAttr.stateValues
                            .numComponents;
                } else if (globalDependencyValues.valignAttr !== null) {
                    nValignsSpecified = arraySize[0];
                    usingSingleValign = true;
                } else {
                    nValignsSpecified = 0;
                }

                for (let arrayKey of arrayKeys) {
                    let arrayIndex = Number(arrayKey);

                    if (arrayIndex < nValignsSpecified) {
                        if (usingSingleValign) {
                            vAligns[arrayKey] =
                                globalDependencyValues.valignAttr.stateValues.value.toLowerCase();
                        } else {
                            let varEnding = arrayIndex + 1;
                            vAligns[arrayKey] =
                                dependencyValuesByKey[
                                    arrayKey
                                ].valignsAttr.stateValues[
                                    `text${varEnding}`
                                ].toLowerCase();
                        }
                        if (
                            !["top", "middle", "bottom"].includes(
                                vAligns[arrayKey],
                            )
                        ) {
                            vAligns[arrayKey] = "top";
                        }
                    } else {
                        essentialValigns[arrayKey] = true;
                    }
                }

                let result = {};

                if (Object.keys(vAligns).length > 0) {
                    result.setValue = { vAligns };
                }
                if (Object.keys(essentialValigns).length > 0) {
                    result.useEssentialOrDefaultValue = {
                        vAligns: essentialValigns,
                    };
                }

                return result;
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
                globalDependencyValues,
                arraySize,
            }) {
                let nValignsSpecified;
                let usingSingleValign = false;

                if (globalDependencyValues.valignsAttr !== null) {
                    nValignsSpecified =
                        globalDependencyValues.valignsAttr.stateValues
                            .numComponents;
                } else if (globalDependencyValues.valignAttr !== null) {
                    nValignsSpecified = arraySize[0];
                    usingSingleValign = true;
                } else {
                    nValignsSpecified = 0;
                }

                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.vAligns) {
                    let desiredValue =
                        desiredStateVariableValues.vAligns[
                            arrayKey
                        ].toLowerCase();
                    if (!["top", "middle", "bottom"].includes(desiredValue)) {
                        continue;
                    }

                    let arrayIndex = Number(arrayKey);

                    if (arrayIndex < nValignsSpecified) {
                        if (usingSingleValign) {
                            // last one wins
                            instructions.push({
                                setDependency: "valignAttr",
                                desiredValue,
                                variableIndex: 0,
                            });
                        } else {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey].valignsAttr,
                                desiredValue,
                                variableIndex: 0,
                            });
                        }
                    } else {
                        instructions.push({
                            setEssentialValue: "vAligns",
                            value: { [arrayKey]: desiredValue },
                        });
                    }
                }

                return {
                    success: true,
                    instructions,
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

export class Stack extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }
    static componentType = "stack";
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;
    static rendererType = "containerBlock";
    static renderChildren = true;
    static canDisplayChildErrors = true;

    static componentDocs = {
        summary:
            "A vertical container element for organizing content within a `<sideBySide>`",
    };

    static includeBlankStringChildren = true;

    static returnChildGroups() {
        return [
            {
                group: "anything",
                componentTypes: ["_base"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnPassThroughListItemChildStateVariableDefinitions(),
        );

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
