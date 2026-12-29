import { splitListItems } from "@doenet/parser/list-separation";
import { listBracketsUnmatchedDiagnostic } from "./commonsugar/lists";
import BlockComponent from "./abstract/BlockComponent";
import me from "math-expressions";
import {
    returnSizeAttributes,
    returnSizeStateVariableDefinitions,
} from "../utils/componentSize";
import {
    returnAxisLabelChildGroup,
    returnAxisLabelStateVariableDefinitions,
} from "../utils/axisLabel";
import {
    returnNumberDisplayAttributeComponentShadowing,
    returnNumberDisplayAttributes,
    returnNumberDisplayStateVariableDefinitions,
} from "../utils/numberDisplay";
import {
    GRAPH_CONTROL_COMPONENT_TYPES,
    GRAPH_CONTROL_DESCENDANT_CONFIGS,
    GRAPH_CONTROL_VARIABLE_NAMES,
} from "../utils/graphControls";
import { returnListItemChildStateVariableDefinitions } from "../utils/listItemChild";
import {
    addChildrenToDynamicChild,
    deleteChildrenFromDynamicChild,
} from "../utils/dynamicChildren";
// PreFigure conversion architecture and extension guide:
// see packages/utils/src/prefigure/README.md
import { returnGraphPrefigureStateVariableDefinitions } from "../utils/prefigure/stateVariable";
import { codedDiagnostic } from "../utils/diagnostics";
import {
    returnChildErrorsLeftOutDefinition,
    returnErrorsLeftOutBelowDefinition,
} from "../utils/childErrorsLeftOut";
import { levelFromSource } from "../utils/decidedByDoenetML";
import { returnShortDescriptionStateVariableDefinition } from "../utils/shortDescription";

/**
 * Evaluates one group of the `grid` attribute (`groupGridAttrChildren`) to
 * the positive spacing it stands for, or null when it does not stand for one,
 * as an empty group (`grid="1,,2"`) does not.
 *
 * A group can hold more than one piece: `grid="2$a 3$b"` puts `2` and `$a` in
 * the same group, and their product is the spacing.
 *
 * `me.fromText` throws on text it cannot parse (`grid="(1"`), so every parse
 * is guarded. An unparseable piece makes its group unusable rather than taking
 * the whole document down with it.
 *
 * A non-string piece is read out of `dependencyValues`, which carries both the
 * attribute's children (`gridAttrCompChildren`, whose order gives each piece
 * its index) and one `childAdapter<index>` per child.
 */
function gridSpacingFromGroup(group, dependencyValues) {
    if (group.length === 0) {
        return null;
    }
    let spacing = 1;

    for (let piece of group) {
        let factor;

        if (typeof piece === "string") {
            try {
                factor = me.fromText(piece).evaluate_to_constant();
            } catch {
                return null;
            }
        } else {
            // A non-string piece was adapted from a number or math component.
            let childInd = dependencyValues.gridAttrCompChildren.indexOf(piece);
            factor = dependencyValues["childAdapter" + childInd];
            if (factor instanceof me.class) {
                factor = factor.evaluate_to_constant();
            }
        }

        spacing *= factor;
    }

    // Rejects zero and negatives, and the `NaN` that an expression without a
    // constant value evaluates to (`NaN > 0` is `false`).
    return spacing > 0 ? spacing : null;
}

/**
 * Splits the `grid` attribute's children into groups by the one rule for
 * lists (Doenet/DoenetML#2492): `grid="1 2"` or `grid="1, 2"`. Only text
 * separates; a non-string child joins the group it is written in. Also
 * returns whether the text's brackets don't balance, so were ignored.
 */
function groupGridAttrChildren(attrChildren) {
    const { entries, unmatchedBrackets } = splitListItems(attrChildren);
    const groups = entries.map((parts) =>
        parts.map((part) =>
            part.start === undefined
                ? attrChildren[part.item]
                : attrChildren[part.item].slice(part.start, part.end),
        ),
    );
    return { groups, unmatchedBrackets };
}

export default class Graph extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            changeAxisLimits: this.changeAxisLimits.bind(this),
            addChildren: this.addChildren.bind(this),
            deleteChildren: this.deleteChildren.bind(this),
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }
    static componentType = "graph";
    // Content, one type with all content (LISTS-2.5; `utils/componentKinds.ts`).
    static isContent = true;

    static componentDocs = {
        summary: "A 2D coordinate-axis graph",
    };
    static renderChildren = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.xMin = {
            createComponentOfType: "number",
            createStateVariable: "xminPrelim",
            defaultValue: -10,
            description: "Minimum value displayed on the x axis.",
        };
        attributes.xMax = {
            createComponentOfType: "number",
            createStateVariable: "xmaxPrelim",
            defaultValue: 10,
            description: "Maximum value displayed on the x axis.",
        };
        attributes.yMin = {
            createComponentOfType: "number",
            createStateVariable: "yminPrelim",
            defaultValue: -10,
            description: "Minimum value displayed on the y axis.",
        };
        attributes.yMax = {
            createComponentOfType: "number",
            createStateVariable: "ymaxPrelim",
            defaultValue: 10,
            description: "Maximum value displayed on the y axis.",
        };
        Object.assign(
            attributes,
            returnSizeAttributes({ componentName: "graph" }),
        );
        attributes.aspectRatio = {
            createComponentOfType: "number",
            description: "Aspect ratio (width / height) for the graph.",
        };

        attributes.displayMode = {
            description: "How to size the graph.",
            createComponentOfType: "text",
            createStateVariable: "displayMode",
            validValues: [
                {
                    value: "block",
                    description: "Display as a block element on its own line.",
                },
                {
                    value: "inline",
                    description: "Render inline with surrounding text.",
                },
            ],
            defaultValue: "block",
            toLowerCase: true,
            forRenderer: true,
            public: true,
        };

        attributes.horizontalAlign = {
            description:
                "Horizontal alignment of the graph within its container.",
            createComponentOfType: "text",
            createStateVariable: "horizontalAlign",
            validValues: [
                {
                    value: "center",
                    description: "Center the graph horizontally.",
                },
                {
                    value: "left",
                    description: "Align the graph to the left edge.",
                },
                {
                    value: "right",
                    description: "Align the graph to the right edge.",
                },
            ],
            defaultValue: "center",
            toLowerCase: true,
            forRenderer: true,
            public: true,
        };

        attributes.identicalAxisScales = {
            description:
                "Whether to force the x and y axis scales to be equal.",
            createPrimitiveOfType: "boolean",
            createStateVariable: "identicalAxisScales",
            defaultValue: false,
            public: true,
        };
        attributes.displayXAxis = {
            description: "Whether to display the x axis.",
            createComponentOfType: "text",
            createStateVariable: "displayXAxis",
            defaultValue: "full",
            public: true,
            toLowerCase: true,
            validValues: [
                { value: "full", description: "Display the full x axis." },
                { value: "none", description: "Hide the x axis." },
                {
                    value: "positiveOnly",
                    description:
                        "Display only the positive half of the x axis.",
                },
                {
                    value: "negativeOnly",
                    description:
                        "Display only the negative half of the x axis.",
                },
            ],
            valueForTrue: "full",
            valueForFalse: "none",
            forRenderer: true,
        };
        attributes.displayYAxis = {
            description: "Whether to display the y axis.",
            createComponentOfType: "text",
            createStateVariable: "displayYAxis",
            defaultValue: "full",
            public: true,
            toLowerCase: true,
            validValues: [
                { value: "full", description: "Display the full y axis." },
                { value: "none", description: "Hide the y axis." },
                {
                    value: "positiveOnly",
                    description:
                        "Display only the positive half of the y axis.",
                },
                {
                    value: "negativeOnly",
                    description:
                        "Display only the negative half of the y axis.",
                },
            ],
            valueForTrue: "full",
            valueForFalse: "none",
            forRenderer: true,
        };
        attributes.addControls = {
            description: "Whether to render interactive zoom/pan controls.",
            createComponentOfType: "text",
            createStateVariable: "addControls",
            defaultValue: "none",
            public: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "all",
                    description: "Render both sliders and input boxes.",
                },
                {
                    value: "slidersOnly",
                    description: "Render only slider controls.",
                },
                {
                    value: "inputsOnly",
                    description: "Render only input-box controls.",
                },
                {
                    value: "none",
                    description: "Render no interactive controls.",
                },
            ],
            valueForTrue: "all",
            valueForFalse: "none",
            forRenderer: true,
        };
        attributes.controlsPosition = {
            description: "Position of the graph controls.",
            createComponentOfType: "text",
            createStateVariable: "controlsPosition",
            defaultValue: "left",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "bottom",
                    description: "Place controls below the graph.",
                },
                {
                    value: "left",
                    description: "Place controls to the left of the graph.",
                },
                {
                    value: "right",
                    description: "Place controls to the right of the graph.",
                },
                {
                    value: "top",
                    description: "Place controls above the graph.",
                },
            ],
        };
        attributes.displayXAxisTicks = {
            description: "Whether to display tick marks on the x axis.",
            createComponentOfType: "boolean",
            createStateVariable: "displayXAxisTicks",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };
        attributes.displayYAxisTicks = {
            description: "Whether to display tick marks on the y axis.",
            createComponentOfType: "boolean",
            createStateVariable: "displayYAxisTicks",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };
        attributes.displayXAxisTickLabels = {
            createComponentOfType: "boolean",
            createStateVariable: "displayXAxisTickLabelsPrelim",
            defaultValue: true,
            description: "Whether to display labels on x-axis ticks.",
        };
        attributes.displayYAxisTickLabels = {
            createComponentOfType: "boolean",
            createStateVariable: "displayYAxisTickLabelsPrelim",
            defaultValue: true,
            description: "Whether to display labels on y-axis ticks.",
        };
        attributes.xLabelPosition = {
            description: "Position of the x-axis label.",
            createComponentOfType: "text",
            createStateVariable: "xLabelPosition",
            defaultValue: "right",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "right",
                    description:
                        "Place the x-axis label at the right end of the axis.",
                },
                {
                    value: "left",
                    description:
                        "Place the x-axis label at the left end of the axis.",
                },
            ],
        };
        attributes.xTickScaleFactor = {
            description: "Scale factor applied to x-axis tick spacing.",
            createComponentOfType: "math",
            createStateVariable: "xTickScaleFactor",
            defaultValue: null,
            public: true,
            forRenderer: true,
        };
        attributes.yLabelPosition = {
            description: "Position of the y-axis label.",
            createComponentOfType: "text",
            createStateVariable: "yLabelPosition",
            defaultValue: "top",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "top",
                    description:
                        "Place the y-axis label at the top of the axis.",
                },
                {
                    value: "bottom",
                    description:
                        "Place the y-axis label at the bottom of the axis.",
                },
            ],
        };
        attributes.yLabelAlignment = {
            description: "Alignment of the y-axis label.",
            createComponentOfType: "text",
            createStateVariable: "yLabelAlignment",
            defaultValue: "left",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "left",
                    description:
                        "Align the y-axis label to the left of the axis.",
                },
                {
                    value: "right",
                    description:
                        "Align the y-axis label to the right of the axis.",
                },
            ],
        };
        attributes.yTickScaleFactor = {
            description: "Scale factor applied to y-axis tick spacing.",
            createComponentOfType: "math",
            createStateVariable: "yTickScaleFactor",
            defaultValue: null,
            public: true,
            forRenderer: true,
        };
        attributes.showNavigation = {
            description: "Whether to show navigation controls (pan/zoom).",
            createComponentOfType: "boolean",
            createStateVariable: "showNavigation",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };
        attributes.fixAxes = {
            createComponentOfType: "boolean",
            createStateVariable: "fixAxesPreliminary",
            defaultValue: false,
            description:
                "Whether the axis limits are locked (preventing zoom/pan).",
        };
        // `suggestedValues`, not `validValues`: the named spacings are only
        // part of what this attribute takes — two positive numbers are equally
        // valid — so the list is offered rather than enforced. (The `grid`
        // state variable below already matches the names case-insensitively.)
        attributes.grid = {
            createComponentOfType: "text",
            // read by component (`gridAttrCompName`), not only as a value
            keepAttributeComponent: true,
            valueForTrue: "medium",
            suggestedValues: [
                { value: "none", description: "Draw no grid lines." },
                {
                    value: "medium",
                    description:
                        "Draw grid lines at the major tick marks. Used when `grid` is given with no value.",
                },
                {
                    value: "dense",
                    description:
                        "Draw grid lines at the major and minor tick marks.",
                },
                // Two examples of the numeric form, which the named spacings
                // would otherwise hide: an author scanning a list of three
                // words has no reason to guess that spacings can be given
                // explicitly.
                {
                    value: "1 1",
                    description:
                        "Draw grid lines every 1 unit in x and every 1 unit in y. Any two positive numbers can be given this way.",
                },
                {
                    value: "2 2",
                    description:
                        "Draw grid lines every 2 units in x and every 2 units in y.",
                },
            ],
            description:
                'Grid line spacing on the graph: none, medium, dense, or two positive numbers giving the x and y spacing, such as grid="1 0.5".',
        };

        Object.assign(attributes, returnNumberDisplayAttributes());

        attributes.showBorder = {
            description: "Whether to render a border around the graph.",
            createComponentOfType: "boolean",
            createStateVariable: "showBorder",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        attributes.hideOffGraphIndicators = {
            description:
                "Whether to suppress indicators for objects outside the visible region.",
            createComponentOfType: "boolean",
            createStateVariable: "hideOffGraphIndicators",
            defaultValue: false,
            public: true,
        };

        attributes.decorative = {
            description:
                "Whether the graph is purely decorative (excluded from a11y tree).",
            createPrimitiveOfType: "boolean",
            createStateVariable: "decorative",
            defaultValue: false,
            public: true,
            forRenderer: true,
        };

        attributes.renderer = {
            description: "Which renderer to use for the graph.",
            createPrimitiveOfType: "string",
            createStateVariable: "renderer",
            validValues: [
                {
                    value: "doenet",
                    description:
                        "Render using the built-in Doenet graph renderer.",
                },
                {
                    value: "prefigure",
                    description:
                        "Render using the PreFigure SVG-based renderer.",
                },
            ],
            defaultValue: "doenet",
            public: true,
            toLowerCase: true,
            forRenderer: true,
        };

        return attributes;
    }

    // A child in error (an unknown tag, a component in error) is left out
    // of what the graph draws and shown below it, and the rest of the graph
    // is drawn, rather than the graph becoming the error itself (DIAGNOSTICS-2.5).
    static leavesOutChildErrors = true;

    static returnChildGroups() {
        return [
            returnAxisLabelChildGroup({ axis: "x" }),
            returnAxisLabelChildGroup({ axis: "y" }),
            {
                group: "shortDescriptions",
                componentTypes: ["shortDescription"],
            },
            {
                group: "descriptions",
                componentTypes: ["description"],
            },
            {
                group: "graphical",
                componentTypes: [
                    "_graphical",
                    "image",
                    "text",
                    "math",
                    "m",
                    "md",
                    "label",
                    "number",
                    "updateValue",
                    "callAction",
                    "triggerSet",
                    "booleanInput",
                    "textInput",
                    "mathInput",
                ],
            },
            {
                group: "graphs",
                componentTypes: ["graph"],
            },
            {
                group: "annotations",
                componentTypes: ["annotations"],
            },
            // a child in error, left out of what it draws, and shown below
            // it (`leavesOutChildErrors`)
            {
                group: "childErrors",
                componentTypes: ["_error"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // Its own children in error, which it renders below its board, and
        // those the points and graphs in it left out, which it shows there
        // too (DIAGNOSTICS-2.5). A graph inside a graph shows neither: the outermost
        // graph does.
        stateVariableDefinitions.childErrorsLeftOut =
            returnChildErrorsLeftOutDefinition();
        stateVariableDefinitions.errorsLeftOutBelow =
            returnErrorsLeftOutBelowDefinition();

        Object.assign(
            stateVariableDefinitions,
            returnListItemChildStateVariableDefinitions({
                listItemInlineAlignment: "flex-start",
            }),
        );

        Object.assign(
            stateVariableDefinitions,
            returnNumberDisplayStateVariableDefinitions(),
        );

        Object.assign(
            stateVariableDefinitions,
            returnShortDescriptionStateVariableDefinition({
                componentType: "graph",
                componentName: "graph",
            }),
        );

        stateVariableDefinitions.descriptionChildInd = {
            forRenderer: true,
            returnDependencies: () => ({
                allChildren: {
                    dependencyType: "child",
                    includeAllChildren: true,
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        descriptionChildInd:
                            dependencyValues.allChildren.findLastIndex(
                                (child) =>
                                    child.componentType === "description",
                            ),
                    },
                };
            },
        };

        stateVariableDefinitions.fixAxes = {
            description: "Whether the visible axes range is locked.",
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                fixAxesPreliminary: {
                    dependencyType: "stateVariable",
                    variableName: "fixAxesPreliminary",
                },
                fixed: {
                    dependencyType: "stateVariable",
                    variableName: "fixed",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        fixAxes:
                            dependencyValues.fixAxesPreliminary ||
                            dependencyValues.fixed,
                    },
                };
            },
        };

        Object.assign(
            stateVariableDefinitions,
            returnAxisLabelStateVariableDefinitions({ axis: "x" }),
            returnAxisLabelStateVariableDefinitions({ axis: "y" }),
        );

        stateVariableDefinitions.graphicalDescendants = {
            forRenderer: true,
            returnDependencies: () => ({
                // a list of points or vectors is one of them, as a whole
                graphicalDescendants: {
                    dependencyType: "descendant",
                    componentTypes: ["_graphical"],
                    matchListsByEntryType: true,
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        graphicalDescendants:
                            dependencyValues.graphicalDescendants,
                    },
                };
            },
        };

        stateVariableDefinitions.graphicalDescendantsForControls = {
            forRenderer: true,
            returnDependencies: () => ({
                addControls: {
                    dependencyType: "stateVariable",
                    variableName: "addControls",
                },
                // each entry of a list of points or vectors has its controls
                controlDescendants: {
                    dependencyType: "descendant",
                    componentTypes: GRAPH_CONTROL_COMPONENT_TYPES,
                    variableNames: GRAPH_CONTROL_VARIABLE_NAMES,
                    variablesOptional: true,
                    presentListsAsEntries: true,
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                if (dependencyValues.addControls === "none") {
                    return {
                        setValue: {
                            graphicalDescendantsForControls: [],
                        },
                    };
                }

                const graphicalDescendantsForControls = [];
                const countersByType = Object.fromEntries(
                    GRAPH_CONTROL_DESCENDANT_CONFIGS.map((config) => [
                        config.controlType,
                        0,
                    ]),
                );

                for (const descendant of dependencyValues.controlDescendants ??
                    []) {
                    const componentType = descendant.componentType;

                    // Config order is semantically significant: first matching
                    // inherited type wins, so specific types must be listed
                    // before broader ancestors in GRAPH_CONTROL_DESCENDANT_CONFIGS.
                    // This fallback-to-ancestor behavior is intentional.
                    for (const config of GRAPH_CONTROL_DESCENDANT_CONFIGS) {
                        if (
                            !componentInfoObjects.isInheritedComponentType({
                                inheritedComponentType: componentType,
                                baseComponentType: config.componentType,
                            })
                        ) {
                            continue;
                        }

                        // Numbering follows matched descendants of a control
                        // family, even when a matched descendant is later
                        // filtered out by payload validation.
                        countersByType[config.controlType] += 1;
                        const componentIdx = descendant.componentIdx;
                        if (!Number.isFinite(componentIdx)) {
                            break;
                        }

                        const payload = config.buildPayload({
                            stateValues: descendant.stateValues ?? {},
                            componentIdx,
                            number: countersByType[config.controlType],
                        });

                        if (payload !== null) {
                            graphicalDescendantsForControls.push(payload);
                        }

                        break;
                    }
                }

                return {
                    setValue: {
                        graphicalDescendantsForControls,
                    },
                };
            },
        };

        Object.assign(
            stateVariableDefinitions,
            returnGraphPrefigureStateVariableDefinitions(),
        );

        stateVariableDefinitions.childIndicesToRender = {
            returnDependencies: () => ({
                graphicalOrGraphChildren: {
                    dependencyType: "child",
                    childGroups: ["graphical", "graphs", "childErrors"],
                },
                allChildren: {
                    dependencyType: "child",
                    includeAllChildren: true,
                },
                descriptionChildInd: {
                    dependencyType: "stateVariable",
                    variableName: "descriptionChildInd",
                },
            }),
            definition({ dependencyValues }) {
                const childIndicesToRender = [];

                const graphicalChildNames =
                    dependencyValues.graphicalOrGraphChildren.map(
                        (x) => x.componentIdx,
                    );

                for (const [
                    ind,
                    child,
                ] of dependencyValues.allChildren.entries()) {
                    if (graphicalChildNames.includes(child.componentIdx)) {
                        childIndicesToRender.push(ind);
                    }
                }
                if (dependencyValues.descriptionChildInd !== -1) {
                    childIndicesToRender.push(
                        dependencyValues.descriptionChildInd,
                    );
                }

                return { setValue: { childIndicesToRender } };
            },
            markStale: () => ({ updateRenderedChildren: true }),
        };

        stateVariableDefinitions.numChildrenAdded = {
            defaultValue: 0,
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: { numChildrenAdded: true },
            }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "numChildrenAdded",
                            value: desiredStateVariableValues.numChildrenAdded,
                        },
                    ],
                };
            },
        };

        Object.assign(
            stateVariableDefinitions,
            returnSizeStateVariableDefinitions({ componentName: "graph" }),
        );

        stateVariableDefinitions.aspectRatioFromAxisScales = {
            returnDependencies: () => ({
                aspectRatioAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "aspectRatio",
                    variableNames: ["value"],
                },
                identicalAxisScales: {
                    dependencyType: "stateVariable",
                    variableName: "identicalAxisScales",
                },
            }),
            definition({ dependencyValues }) {
                let aspectRatioFromAxisScales =
                    dependencyValues.identicalAxisScales &&
                    dependencyValues.aspectRatioAttr === null;
                // || !Number.isFinite(dependencyValues.aspectRatioAttr.stateValues.value)

                return {
                    setValue: { aspectRatioFromAxisScales },
                    checkForActualChange: { aspectRatioFromAxisScales: true },
                };
            },
        };

        stateVariableDefinitions.aspectRatio = {
            description: "The aspect ratio (width / height) of the graph.",
            public: true,
            forRenderer: true,
            defaultValue: 1,
            hasEssential: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            stateVariablesDeterminingDependencies: [
                "aspectRatioFromAxisScales",
            ],
            returnDependencies({ stateValues }) {
                if (stateValues.aspectRatioFromAxisScales) {
                    return {
                        aspectRatioFromAxisScales: {
                            dependencyType: "stateVariable",
                            variableName: "aspectRatioFromAxisScales",
                        },
                        xScale: {
                            dependencyType: "stateVariable",
                            variableName: "xScale",
                        },
                        yScale: {
                            dependencyType: "stateVariable",
                            variableName: "yScale",
                        },
                    };
                } else {
                    return {
                        aspectRatioFromAxisScales: {
                            dependencyType: "stateVariable",
                            variableName: "aspectRatioFromAxisScales",
                        },
                        aspectRatioAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "aspectRatio",
                            variableNames: ["value"],
                        },
                        width: {
                            dependencyType: "stateVariable",
                            variableName: "width",
                        },
                    };
                }
            },
            definition({ dependencyValues }) {
                if (dependencyValues.aspectRatioFromAxisScales) {
                    let aspectRatio =
                        dependencyValues.xScale / dependencyValues.yScale;
                    return {
                        setValue: { aspectRatio },
                    };
                } else if (dependencyValues.aspectRatioAttr !== null) {
                    let aspectRatio =
                        dependencyValues.aspectRatioAttr.stateValues.value;
                    if (!Number.isFinite(aspectRatio)) {
                        aspectRatio = 1;
                    }
                    return {
                        setValue: { aspectRatio },
                    };
                } else {
                    return {
                        useEssentialOrDefaultValue: { aspectRatio: true },
                    };
                }
            },
        };

        stateVariableDefinitions.haveGraphParent = {
            forRenderer: true,
            returnDependencies: () => ({
                graphParent: {
                    dependencyType: "parentIdentity",
                    parentComponentType: "graph",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        haveGraphParent: dependencyValues.graphParent !== null,
                    },
                };
            },
        };

        stateVariableDefinitions.effectiveRenderer = {
            description:
                "The renderer actually used after resolving fallbacks.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                renderer: {
                    dependencyType: "stateVariable",
                    variableName: "renderer",
                },
                graphParentRenderer: {
                    dependencyType: "parentStateVariable",
                    parentComponentType: "graph",
                    variableName: "effectiveRenderer",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        effectiveRenderer:
                            dependencyValues.graphParentRenderer ??
                            dependencyValues.renderer,
                    },
                };
            },
        };

        stateVariableDefinitions.displayXAxisTickLabels = {
            description: "Whether x-axis tick labels are displayed.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                displayXAxisTickLabelsPrelim: {
                    dependencyType: "stateVariable",
                    variableName: "displayXAxisTickLabelsPrelim",
                },
                displayXAxisTicks: {
                    dependencyType: "stateVariable",
                    variableName: "displayXAxisTicks",
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                if (usedDefault.displayXAxisTickLabelsPrelim) {
                    return {
                        setValue: {
                            displayXAxisTickLabels:
                                dependencyValues.displayXAxisTicks,
                        },
                    };
                } else {
                    return {
                        setValue: {
                            displayXAxisTickLabels:
                                dependencyValues.displayXAxisTickLabelsPrelim,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.displayYAxisTickLabels = {
            description: "Whether y-axis tick labels are displayed.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                displayYAxisTickLabelsPrelim: {
                    dependencyType: "stateVariable",
                    variableName: "displayYAxisTickLabelsPrelim",
                },
                displayYAxisTicks: {
                    dependencyType: "stateVariable",
                    variableName: "displayYAxisTicks",
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                if (usedDefault.displayYAxisTickLabelsPrelim) {
                    return {
                        setValue: {
                            displayYAxisTickLabels:
                                dependencyValues.displayYAxisTicks,
                        },
                    };
                } else {
                    return {
                        setValue: {
                            displayYAxisTickLabels:
                                dependencyValues.displayYAxisTickLabelsPrelim,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.xMin = {
            description: "Minimum x value displayed.",
            stateVariablesDeterminingDependencies: [
                "identicalAxisScales",
                "aspectRatioFromAxisScales",
            ],
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            forRenderer: true,
            returnDependencies({ stateValues }) {
                let dependencies = {
                    identicalAxisScales: {
                        dependencyType: "stateVariable",
                        variableName: "identicalAxisScales",
                    },
                    aspectRatioFromAxisScales: {
                        dependencyType: "stateVariable",
                        variableName: "aspectRatioFromAxisScales",
                    },
                    xminPrelim: {
                        dependencyType: "stateVariable",
                        variableName: "xminPrelim",
                    },
                    graphParentXmin: {
                        dependencyType: "parentStateVariable",
                        parentComponentType: "graph",
                        variableName: "xMin",
                    },
                };

                if (
                    stateValues.identicalAxisScales &&
                    !stateValues.aspectRatioFromAxisScales
                ) {
                    dependencies.xmaxPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "xmaxPrelim",
                    };
                    dependencies.yminPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "yminPrelim",
                    };
                    dependencies.ymaxPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "ymaxPrelim",
                    };
                    dependencies.aspectRatio = {
                        dependencyType: "stateVariable",
                        variableName: "aspectRatio",
                    };
                }
                return dependencies;
            },
            definition({ dependencyValues, usedDefault }) {
                if (dependencyValues.graphParentXmin !== null) {
                    return {
                        setValue: { xMin: dependencyValues.graphParentXmin },
                    };
                }
                if (
                    !dependencyValues.identicalAxisScales ||
                    dependencyValues.aspectRatioFromAxisScales
                ) {
                    return { setValue: { xMin: dependencyValues.xminPrelim } };
                }

                let xminSpecified = !usedDefault.xminPrelim;

                // always use xMin if specified
                if (xminSpecified) {
                    return { setValue: { xMin: dependencyValues.xminPrelim } };
                }

                let xmaxSpecified = !usedDefault.xmaxPrelim;
                let yminSpecified = !usedDefault.yminPrelim;
                let ymaxSpecified = !usedDefault.ymaxPrelim;

                let yscaleSpecified = yminSpecified && ymaxSpecified;

                if (yscaleSpecified) {
                    let aspectRatio = dependencyValues.aspectRatio;
                    let yscaleAdjusted =
                        (dependencyValues.ymaxPrelim -
                            dependencyValues.yminPrelim) *
                        aspectRatio;
                    if (xmaxSpecified) {
                        return {
                            setValue: {
                                xMin:
                                    dependencyValues.xmaxPrelim -
                                    yscaleAdjusted,
                            },
                        };
                    } else {
                        return { setValue: { xMin: -yscaleAdjusted / 2 } };
                    }
                } else {
                    if (xmaxSpecified) {
                        // use the default xscale of 20
                        return {
                            setValue: {
                                xMin: dependencyValues.xmaxPrelim - 20,
                            },
                        };
                    } else {
                        // use the default value of xMin
                        return { setValue: { xMin: -10 } };
                    }
                }
            },
            markStale: () => ({ updateDescendantRenderers: true }),
            async inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
                stateValues,
            }) {
                if (dependencyValues.graphParentXmin !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "graphParentXmin",
                                desiredValue: desiredStateVariableValues.xMin,
                            },
                        ],
                    };
                }
                if (await stateValues.fixAxes) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "xminPrelim",
                            desiredValue: desiredStateVariableValues.xMin,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.xMax = {
            description: "Maximum x value displayed.",
            stateVariablesDeterminingDependencies: [
                "identicalAxisScales",
                "aspectRatioFromAxisScales",
            ],
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            forRenderer: true,
            returnDependencies({ stateValues }) {
                let dependencies = {
                    identicalAxisScales: {
                        dependencyType: "stateVariable",
                        variableName: "identicalAxisScales",
                    },
                    aspectRatioFromAxisScales: {
                        dependencyType: "stateVariable",
                        variableName: "aspectRatioFromAxisScales",
                    },
                    xmaxPrelim: {
                        dependencyType: "stateVariable",
                        variableName: "xmaxPrelim",
                    },
                    graphParentXmax: {
                        dependencyType: "parentStateVariable",
                        parentComponentType: "graph",
                        variableName: "xMax",
                    },
                };

                if (
                    stateValues.identicalAxisScales &&
                    !stateValues.aspectRatioFromAxisScales
                ) {
                    dependencies.xminPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "xminPrelim",
                    };
                    dependencies.yminPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "yminPrelim",
                    };
                    dependencies.ymaxPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "ymaxPrelim",
                    };
                    dependencies.aspectRatio = {
                        dependencyType: "stateVariable",
                        variableName: "aspectRatio",
                    };
                }
                return dependencies;
            },
            definition({ dependencyValues, usedDefault }) {
                if (dependencyValues.graphParentXmax !== null) {
                    return {
                        setValue: { xMax: dependencyValues.graphParentXmax },
                    };
                }
                if (
                    !dependencyValues.identicalAxisScales ||
                    dependencyValues.aspectRatioFromAxisScales
                ) {
                    return { setValue: { xMax: dependencyValues.xmaxPrelim } };
                }

                let xminSpecified = !usedDefault.xminPrelim;
                let xmaxSpecified = !usedDefault.xmaxPrelim;
                let yminSpecified = !usedDefault.yminPrelim;
                let ymaxSpecified = !usedDefault.ymaxPrelim;

                let yscaleSpecified = yminSpecified && ymaxSpecified;
                let xscaleSpecified = xminSpecified && xmaxSpecified;

                let xMin = dependencyValues.xminPrelim;

                if (yscaleSpecified) {
                    let aspectRatio = dependencyValues.aspectRatio;
                    let yscaleAdjusted =
                        (dependencyValues.ymaxPrelim -
                            dependencyValues.yminPrelim) *
                        aspectRatio;

                    if (xscaleSpecified) {
                        let xscale = dependencyValues.xmaxPrelim - xMin;
                        let maxScale = Math.max(xscale, yscaleAdjusted);

                        return { setValue: { xMax: xMin + maxScale } };
                    } else {
                        if (xminSpecified) {
                            return {
                                setValue: { xMax: xMin + yscaleAdjusted },
                            };
                        } else if (xmaxSpecified) {
                            return {
                                setValue: { xMax: dependencyValues.xmaxPrelim },
                            };
                        } else {
                            return { setValue: { xMax: yscaleAdjusted / 2 } };
                        }
                    }
                } else {
                    // no yscale specified
                    if (xmaxSpecified) {
                        return {
                            setValue: { xMax: dependencyValues.xmaxPrelim },
                        };
                    } else if (xminSpecified) {
                        // use the default xscale of 20
                        return { setValue: { xMax: xMin + 20 } };
                    } else {
                        // use the default xMax
                        return { setValue: { xMax: 10 } };
                    }
                }
            },
            markStale: () => ({ updateDescendantRenderers: true }),
            async inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
                stateValues,
            }) {
                if (dependencyValues.graphParentXmax !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "graphParentXmax",
                                desiredValue: desiredStateVariableValues.xMax,
                            },
                        ],
                    };
                }
                if (await stateValues.fixAxes) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "xmaxPrelim",
                            desiredValue: desiredStateVariableValues.xMax,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.yMin = {
            description: "Minimum y value displayed.",
            stateVariablesDeterminingDependencies: [
                "identicalAxisScales",
                "aspectRatioFromAxisScales",
            ],
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            forRenderer: true,
            returnDependencies({ stateValues }) {
                let dependencies = {
                    identicalAxisScales: {
                        dependencyType: "stateVariable",
                        variableName: "identicalAxisScales",
                    },
                    aspectRatioFromAxisScales: {
                        dependencyType: "stateVariable",
                        variableName: "aspectRatioFromAxisScales",
                    },
                    yminPrelim: {
                        dependencyType: "stateVariable",
                        variableName: "yminPrelim",
                    },
                    graphParentYmin: {
                        dependencyType: "parentStateVariable",
                        parentComponentType: "graph",
                        variableName: "yMin",
                    },
                };

                if (
                    stateValues.identicalAxisScales &&
                    !stateValues.aspectRatioFromAxisScales
                ) {
                    dependencies.xmaxPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "xmaxPrelim",
                    };
                    dependencies.xminPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "xminPrelim",
                    };
                    dependencies.ymaxPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "ymaxPrelim",
                    };
                    dependencies.aspectRatio = {
                        dependencyType: "stateVariable",
                        variableName: "aspectRatio",
                    };
                }
                return dependencies;
            },
            definition({ dependencyValues, usedDefault }) {
                if (dependencyValues.graphParentYmin !== null) {
                    return {
                        setValue: { yMin: dependencyValues.graphParentYmin },
                    };
                }
                if (
                    !dependencyValues.identicalAxisScales ||
                    dependencyValues.aspectRatioFromAxisScales
                ) {
                    return { setValue: { yMin: dependencyValues.yminPrelim } };
                }

                let yminSpecified = !usedDefault.yminPrelim;

                // always use yMin if specified
                if (yminSpecified) {
                    return { setValue: { yMin: dependencyValues.yminPrelim } };
                }

                let ymaxSpecified = !usedDefault.ymaxPrelim;
                let xminSpecified = !usedDefault.xminPrelim;
                let xmaxSpecified = !usedDefault.xmaxPrelim;

                let xscaleSpecified = xminSpecified && xmaxSpecified;
                let aspectRatio = dependencyValues.aspectRatio;

                if (xscaleSpecified) {
                    let xscaleAdjusted =
                        (dependencyValues.xmaxPrelim -
                            dependencyValues.xminPrelim) /
                        aspectRatio;
                    if (ymaxSpecified) {
                        return {
                            setValue: {
                                yMin:
                                    dependencyValues.ymaxPrelim -
                                    xscaleAdjusted,
                            },
                        };
                    } else {
                        return { setValue: { yMin: -xscaleAdjusted / 2 } };
                    }
                } else {
                    if (ymaxSpecified) {
                        // use the default xscale of 20, adjusted for aspect ratio
                        return {
                            setValue: {
                                yMin:
                                    dependencyValues.ymaxPrelim -
                                    20 / aspectRatio,
                            },
                        };
                    } else {
                        // use the default value of yMin, adjusted for aspect ration
                        return { setValue: { yMin: -10 / aspectRatio } };
                    }
                }
            },
            markStale: () => ({ updateDescendantRenderers: true }),
            async inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
                stateValues,
            }) {
                if (dependencyValues.graphParentYmin !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "graphParentYmin",
                                desiredValue: desiredStateVariableValues.yMin,
                            },
                        ],
                    };
                }
                if (await stateValues.fixAxes) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "yminPrelim",
                            desiredValue: desiredStateVariableValues.yMin,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.yMax = {
            description: "Maximum y value displayed.",
            stateVariablesDeterminingDependencies: [
                "identicalAxisScales",
                "aspectRatioFromAxisScales",
            ],
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            forRenderer: true,
            returnDependencies({ stateValues }) {
                let dependencies = {
                    identicalAxisScales: {
                        dependencyType: "stateVariable",
                        variableName: "identicalAxisScales",
                    },
                    aspectRatioFromAxisScales: {
                        dependencyType: "stateVariable",
                        variableName: "aspectRatioFromAxisScales",
                    },
                    ymaxPrelim: {
                        dependencyType: "stateVariable",
                        variableName: "ymaxPrelim",
                    },
                    graphParentYmax: {
                        dependencyType: "parentStateVariable",
                        parentComponentType: "graph",
                        variableName: "yMax",
                    },
                };

                if (
                    stateValues.identicalAxisScales &&
                    !stateValues.aspectRatioFromAxisScales
                ) {
                    dependencies.xminPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "xminPrelim",
                    };
                    dependencies.yminPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "yminPrelim",
                    };
                    dependencies.xmaxPrelim = {
                        dependencyType: "stateVariable",
                        variableName: "xmaxPrelim",
                    };
                    dependencies.aspectRatio = {
                        dependencyType: "stateVariable",
                        variableName: "aspectRatio",
                    };
                }
                return dependencies;
            },
            definition({ dependencyValues, usedDefault }) {
                if (dependencyValues.graphParentYmax !== null) {
                    return {
                        setValue: { yMax: dependencyValues.graphParentYmax },
                    };
                }
                if (
                    !dependencyValues.identicalAxisScales ||
                    dependencyValues.aspectRatioFromAxisScales
                ) {
                    return { setValue: { yMax: dependencyValues.ymaxPrelim } };
                }

                let xminSpecified = !usedDefault.xminPrelim;
                let xmaxSpecified = !usedDefault.xmaxPrelim;
                let yminSpecified = !usedDefault.yminPrelim;
                let ymaxSpecified = !usedDefault.ymaxPrelim;

                let yscaleSpecified = yminSpecified && ymaxSpecified;
                let xscaleSpecified = xminSpecified && xmaxSpecified;

                let yMin = dependencyValues.yminPrelim;

                let aspectRatio = dependencyValues.aspectRatio;

                if (xscaleSpecified) {
                    let xscaleAdjusted =
                        (dependencyValues.xmaxPrelim -
                            dependencyValues.xminPrelim) /
                        aspectRatio;

                    if (yscaleSpecified) {
                        let yscale = dependencyValues.ymaxPrelim - yMin;
                        let maxScale = Math.max(yscale, xscaleAdjusted);

                        return { setValue: { yMax: yMin + maxScale } };
                    } else {
                        if (yminSpecified) {
                            return {
                                setValue: { yMax: yMin + xscaleAdjusted },
                            };
                        } else if (ymaxSpecified) {
                            return {
                                setValue: { yMax: dependencyValues.ymaxPrelim },
                            };
                        } else {
                            return { setValue: { yMax: xscaleAdjusted / 2 } };
                        }
                    }
                } else {
                    // no xscale specified
                    if (ymaxSpecified) {
                        return {
                            setValue: { yMax: dependencyValues.ymaxPrelim },
                        };
                    } else if (yminSpecified) {
                        // use the default yscale of 20, adjusted for aspect ratio
                        return { setValue: { yMax: yMin + 20 / aspectRatio } };
                    } else {
                        // use the default yMax, adjusted for aspect ratio
                        return { setValue: { yMax: 10 / aspectRatio } };
                    }
                }
            },
            markStale: () => ({ updateDescendantRenderers: true }),
            async inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
                stateValues,
            }) {
                if (dependencyValues.graphParentYmax !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "graphParentYmax",
                                desiredValue: desiredStateVariableValues.yMax,
                            },
                        ],
                    };
                }
                if (await stateValues.fixAxes) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "ymaxPrelim",
                            desiredValue: desiredStateVariableValues.yMax,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.boundingbox = {
            forRenderer: true,
            returnDependencies: () => ({
                xMin: {
                    dependencyType: "stateVariable",
                    variableName: "xMin",
                },
                xMax: {
                    dependencyType: "stateVariable",
                    variableName: "xMax",
                },
                yMin: {
                    dependencyType: "stateVariable",
                    variableName: "yMin",
                },
                yMax: {
                    dependencyType: "stateVariable",
                    variableName: "yMax",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        boundingbox: [
                            dependencyValues.xMin,
                            dependencyValues.yMax,
                            dependencyValues.xMax,
                            dependencyValues.yMin,
                        ],
                    },
                };
            },
        };

        function returnScaleInverseDefinition({
            scaleStateVariable,
            minDependency,
            maxDependency,
        }) {
            return function inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let desiredScale =
                    desiredStateVariableValues[scaleStateVariable];
                let midpoint =
                    dependencyValues[minDependency] / 2 +
                    dependencyValues[maxDependency] / 2;
                let desiredMin = midpoint - desiredScale / 2;
                let desiredMax = midpoint + desiredScale / 2;

                if (
                    !Number.isFinite(desiredScale) ||
                    desiredScale <= 0 ||
                    !Number.isFinite(midpoint) ||
                    !Number.isFinite(desiredMin) ||
                    !Number.isFinite(desiredMax)
                ) {
                    // Reject non-positive scales: they would make min ≥ max,
                    // which breaks consumers that treat the scale as a positive
                    // magnitude (e.g. aspectRatio = xScale / yScale).
                    return { success: false };
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: minDependency,
                            desiredValue: desiredMin,
                        },
                        {
                            setDependency: maxDependency,
                            desiredValue: desiredMax,
                        },
                    ],
                };
            };
        }

        stateVariableDefinitions.xScale = {
            description: "Scale used along the x axis (xMax − xMin).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                xMin: {
                    dependencyType: "stateVariable",
                    variableName: "xMin",
                },
                xMax: {
                    dependencyType: "stateVariable",
                    variableName: "xMax",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        xScale: dependencyValues.xMax - dependencyValues.xMin,
                    },
                };
            },
            inverseDefinition: returnScaleInverseDefinition({
                scaleStateVariable: "xScale",
                minDependency: "xMin",
                maxDependency: "xMax",
            }),
        };

        stateVariableDefinitions.yScale = {
            description: "Scale used along the y axis (yMax − yMin).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                yMin: {
                    dependencyType: "stateVariable",
                    variableName: "yMin",
                },
                yMax: {
                    dependencyType: "stateVariable",
                    variableName: "yMax",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        yScale: dependencyValues.yMax - dependencyValues.yMin,
                    },
                };
            },
            inverseDefinition: returnScaleInverseDefinition({
                scaleStateVariable: "yScale",
                minDependency: "yMin",
                maxDependency: "yMax",
            }),
        };

        stateVariableDefinitions.gridAttrCompName = {
            returnDependencies: () => ({
                gridAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "grid",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.gridAttr) {
                    return {
                        setValue: {
                            gridAttrCompName:
                                dependencyValues.gridAttr.componentIdx,
                        },
                    };
                } else {
                    return { setValue: { gridAttrCompName: null } };
                }
            },
        };

        stateVariableDefinitions.gridAttrCompChildren = {
            stateVariablesDeterminingDependencies: ["gridAttrCompName"],
            returnDependencies: ({ stateValues }) => {
                if (stateValues.gridAttrCompName) {
                    return {
                        gridAttrCompChildren: {
                            dependencyType: "child",
                            parentIdx: stateValues.gridAttrCompName,
                            childGroups: ["textLike"],
                            variableNames: ["value"],
                        },
                    };
                } else {
                    return {};
                }
            },
            definition({ dependencyValues }) {
                if (dependencyValues.gridAttrCompChildren) {
                    return {
                        setValue: {
                            gridAttrCompChildren:
                                dependencyValues.gridAttrCompChildren,
                        },
                    };
                } else {
                    return { setValue: { gridAttrCompChildren: null } };
                }
            },
        };

        // Not a property (TYPES-2.1): its type, a text or a list of
        // numbers, would follow its value, and every property's type is
        // decided from the DoenetML (TYPES-1.1). Public again if someone asks.
        stateVariableDefinitions.grid = {
            forRenderer: true,
            stateVariablesDeterminingDependencies: [
                "gridAttrCompName",
                "gridAttrCompChildren",
            ],
            returnDependencies({ stateValues }) {
                if (stateValues.gridAttrCompChildren) {
                    let dependencies = {
                        gridAttrCompChildren: {
                            dependencyType: "stateVariable",
                            variableName: "gridAttrCompChildren",
                        },
                        // Every child of the attribute, used only to tell
                        // whether a child was dropped. It has to be every
                        // child rather than `gridAttrCompChildren`, because a
                        // child a text attribute cannot accept at all —
                        // `grid="$aPoint"` — is missing from
                        // `gridAttrCompChildren` and from the attribute's
                        // value alike, and the diagnostic below would quote
                        // the empty remnant the dropped child left behind, on
                        // top of the "invalid format" warning that child
                        // already raised.
                        allGridAttrChildren: {
                            dependencyType: "child",
                            parentIdx: stateValues.gridAttrCompName,
                            includeAllChildren: true,
                        },
                        gridAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "grid",
                            variableNames: ["value"],
                        },
                        // whether the grid is decided by the DoenetML: written
                        // as a literal, or a reference to what cannot change
                        gridDecidedByDoenetML: {
                            dependencyType: "decidedByDoenetML",
                            attributeNames: ["grid"],
                        },
                    };

                    for (let [
                        ind,
                        child,
                    ] of stateValues.gridAttrCompChildren.entries()) {
                        dependencies["childAdapter" + ind] = {
                            dependencyType: "adapterSourceStateVariable",
                            componentIdx: child.componentIdx,
                            variableName: "value",
                        };
                    }

                    return dependencies;
                } else {
                    return {};
                }
            },
            definition({ dependencyValues }) {
                if (!dependencyValues.gridAttrCompChildren) {
                    return {
                        setValue: { grid: "none" },
                    };
                }

                const attrChildren = dependencyValues.gridAttrCompChildren;
                const attrValue = dependencyValues.gridAttr.stateValues.value;

                // A value decided by the DoenetML is a mistake to warn
                // about. One that can change, such as a `<mathInput>` the
                // reader has not filled in yet or has filled in badly, is not
                // the author's to fix. So it is an info, there while the
                // value is unusable and gone when it is not (DIAGNOSTICS-2.2, B33).
                const gridDecided = dependencyValues.gridDecidedByDoenetML;

                // A child the attribute could not hold (`grid="$aPoint"`) is
                // dropped from its value, and its format is reported already
                // (`doenet-w0106`), so the remnant is not quoted back too.
                const droppedAChild = dependencyValues.allGridAttrChildren.some(
                    (child) =>
                        typeof child !== "string" &&
                        !attrChildren.some(
                            (kept) => kept?.componentIdx === child.componentIdx,
                        ),
                );

                // Brackets that don't balance are ignored in splitting the
                // value, which `doenet-i0058` explains whether or not the
                // grid is then usable. Only written text has brackets, so
                // they are the author's even beside a reference.
                let bracketsDiagnostics = [];

                const noGrid = () => ({
                    setValue: { grid: "none" },
                    conditionDiagnostics: droppedAChild
                        ? []
                        : [
                              codedDiagnostic({
                                  type: levelFromSource(gridDecided),
                                  code: "doenet-w0119",
                                  args: { grid: attrValue },
                              }),
                          ],
                    // brackets the author wrote, decided by the DoenetML
                    sendDiagnostics: bracketsDiagnostics,
                });

                let grid = attrValue.toLowerCase().trim();
                if (grid === "true") {
                    grid = "medium";
                } else if (grid === "false") {
                    grid = "none";
                }
                if (["medium", "dense", "none"].includes(grid)) {
                    return {
                        setValue: { grid },
                        conditionDiagnostics: [],
                    };
                }

                const { groups: groupedChildren, unmatchedBrackets } =
                    groupGridAttrChildren(attrChildren);
                if (unmatchedBrackets) {
                    bracketsDiagnostics = [
                        listBracketsUnmatchedDiagnostic("graph", false),
                    ];
                }

                if (groupedChildren.length < 2) {
                    // if don't have at least two pieces, it isn't valid
                    return noGrid();
                }

                grid = [];

                for (let group of groupedChildren) {
                    // each of the grouped children must represent a positive number
                    const spacing = gridSpacingFromGroup(
                        group,
                        dependencyValues,
                    );

                    if (spacing === null) {
                        return noGrid();
                    }

                    grid.push(spacing);
                }

                return {
                    setValue: { grid },
                    conditionDiagnostics: [],
                    sendDiagnostics: bracketsDiagnostics,
                };
            },
        };

        return stateVariableDefinitions;
    }

    async changeAxisLimits({
        xMin,
        xMax,
        yMin,
        yMax,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let updateInstructions = [];

        if (xMin !== undefined) {
            updateInstructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "xMin",
                value: xMin,
            });
        }
        if (xMax !== undefined) {
            updateInstructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "xMax",
                value: xMax,
            });
        }
        if (yMin !== undefined) {
            updateInstructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "yMin",
                value: yMin,
            });
        }
        if (yMax !== undefined) {
            updateInstructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "yMax",
                value: yMax,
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
                    xMin,
                    xMax,
                    yMin,
                    yMax,
                },
            },
        });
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
