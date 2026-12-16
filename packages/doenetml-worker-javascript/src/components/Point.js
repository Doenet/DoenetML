import GraphicalComponent from "./abstract/GraphicalComponent";
import { contentNamesNothingDefinition } from "../utils/missing";
import me from "math-expressions";
import { breakEmbeddedStringByCommas } from "./commonsugar/breakstrings";
import {
    convertValueToMathExpression,
    deepClone,
    returnGraphicalStyleDescriptionDefinitions,
    returnTextStyleDescriptionDefinitions,
    vectorOperators,
} from "@doenet/utils";
import {
    buildNumberDisplayParameters,
    returnNumberDisplayAttributeComponentShadowing,
    returnNumberDisplayAttributes,
    returnNumberDisplayStateVariableDefinitions,
} from "../utils/numberDisplay";
import {
    roundForDisplay,
    markUnspecifiedComponents,
    isUnspecifiedComponentValue,
    evaluateToNumber,
    coordinatesValueOf,
    editKeepsDimension,
    numCoordinatesOf,
} from "../utils/math";
import {
    returnConstraintDefinitions,
    returnStickyGroupDefinitions,
} from "../utils/constraints";
import { returnGraphControlOrderAttribute } from "../utils/graphical";
import {
    COORDINATE_ATTRIBUTES,
    contentAttributes,
    contentDiagnosticsFromValue,
    contentGivesACoordinate,
    contentHoldsMoreThanErrors,
    contentUnusedDiagnostic,
    isNotCoordinates,
    nonTupleContentDimensions,
    unusedContentAttribute,
} from "../utils/coordinateContent";
import { levelFromSource } from "../utils/decidedByDoenetML";
import { returnChildErrorsLeftOutDefinition } from "../utils/childErrorsLeftOut";

export default class Point extends GraphicalComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            movePoint: this.movePoint.bind(this),
            switchPoint: this.switchPoint.bind(this),
            pointClicked: this.pointClicked.bind(this),
            pointFocused: this.pointFocused.bind(this),
        });
    }
    static componentType = "point";
    // Drawn as text outside a graph, in its container's text color
    // (INHERITANCE-1.5).
    static drawnAsTextOutsideGraph = true;

    // Missing while what it holds is only references that name nothing, or
    // a blank entry of a list (`contentNamesNothing`, VALUES-2.3, #2544).
    static missingWhenContentNamesNothing = true;
    static styleOverrideCategories = ["marker"];

    static componentDocs = {
        summary:
            "A point with coordinates that can be displayed and dragged on a graph",
    };
    static canBeInList = true;

    // Note: for other components with public point state variables,
    // the recommended course of action is not to have
    // a public state variable with component type point, which would use coordsShadow
    // Instead have a public array state variable of maths for each component
    // and use wrapping components to create points from those
    static primaryStateVariableForDefinition = "coordsShadow";

    // The attributes that define the value an unlinked copy of a reference
    // to this component computes rather than holds (`BaseComponent.serialize`)
    static attributesDefiningPrimaryValue = ["xs"];
    static stateVariableToBeShadowed = "coords";
    static variableForIndexAsProp = "xs";

    // The attributes that give what its content gives, before it (VALUES-2.6):
    // on a copy, children written replace them with the source's
    // content (`addChildrenFromComposite`, COPIES-1.10), unless they are
    // written on the copy too.
    static attributesGivingContent = ["x", "y", "z", "xs", "coords"];

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["number", "math", "string"];

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.draggable = {
            description: "Whether the point can be dragged on a graph.",
            createComponentOfType: "boolean",
            createStateVariable: "draggable",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        attributes.x = {
            createComponentOfType: "math",
            description: "The first coordinate (x) of the point.",
        };
        attributes.y = {
            createComponentOfType: "math",
            description: "The second coordinate (y) of the point.",
        };
        attributes.z = {
            createComponentOfType: "math",
            description: "The third coordinate (z) of the point.",
        };
        attributes.xs = {
            createComponentOfType: "mathList",
            description: "The point's coordinates as a list.",
        };
        attributes.coords = {
            createComponentOfType: "coords",
            description: "The point's coordinates as a single math expression.",
        };
        // Set by sugar, not by authors: content that `coords` or `xs`
        // overrides entirely, made but not read (VALUES-2.6, `doenet-w0202`).
        attributes._unusedContent = {
            createComponentOfType: "coords",
            excludeFromSchema: true,
        };
        // Set by sugar, not by authors: whether the number of coordinates
        // of the content is decided only by its value
        // (`<point x="3">$ml[$i]</point>`), so whether `x`, `y` and `z`
        // override it entirely is decided as it changes (VALUES-2.6,
        // `doenet-w0202`; `contentAttributes`)
        attributes._contentSizeFromValue = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "contentSizeFromValue",
            defaultValue: false,
            excludeFromSchema: true,
        };

        Object.assign(attributes, returnNumberDisplayAttributes());

        attributes.labelPosition = {
            description: "Position of the point's label.",
            createComponentOfType: "text",
            createStateVariable: "labelPosition",
            defaultValue: "upperRight",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "upperRight",
                    description:
                        "Place the label above and to the right of the point.",
                },
                {
                    value: "upperLeft",
                    description:
                        "Place the label above and to the left of the point.",
                },
                {
                    value: "lowerRight",
                    description:
                        "Place the label below and to the right of the point.",
                },
                {
                    value: "lowerLeft",
                    description:
                        "Place the label below and to the left of the point.",
                },
                {
                    value: "top",
                    description: "Place the label directly above the point.",
                },
                {
                    value: "bottom",
                    description: "Place the label directly below the point.",
                },
                {
                    value: "left",
                    description:
                        "Place the label directly to the left of the point.",
                },
                {
                    value: "right",
                    description:
                        "Place the label directly to the right of the point.",
                },
            ],
        };

        attributes.showCoordsWhenDragging = {
            description: "Whether to show coordinate labels while dragging.",
            createComponentOfType: "boolean",
            createStateVariable: "showCoordsWhenDragging",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        attributes.addControls = {
            description: "Whether to render interactive control handles.",
            createComponentOfType: "text",
            createStateVariable: "addControls",
            defaultValue: "both",
            public: true,
            toLowerCase: true,
            valueForTrue: "both",
            valueForFalse: "none",
            // Note: validValues are declared in camelCase for autocomplete/validation purposes,
            // but toLowerCase: true ensures stored values are always lowercase at runtime.
            // The preprocessAttributesObject() utility lowercases all defined validValues values,
            // so both the source declaration (camelCase) and stored value (lowercase) coexist.
            // Code comparisons should use lowercase "xonly", "yonly", etc.
            validValues: [
                {
                    value: "none",
                    description: "Show no control handles.",
                },
                {
                    value: "both",
                    description:
                        "Show control handles for moving the point in both x and y.",
                },
                {
                    value: "xOnly",
                    description:
                        "Show a control handle that constrains motion to the x direction.",
                },
                {
                    value: "yOnly",
                    description:
                        "Show a control handle that constrains motion to the y direction.",
                },
            ],
        };

        attributes.hideOffGraphIndicator = {
            createComponentOfType: "boolean",
            description:
                "Whether to suppress the indicator drawn at the edge when the point is off-screen.",
        };

        attributes.controlOrder = returnGraphControlOrderAttribute();

        return attributes;
    }

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        let breakIntoXsOrCoords = function ({
            matchedChildren,
            componentInfoObjects,
            nComponents,
            stateIdInfo,
            writtenAttributeNames = [],
        }) {
            let componentIsSpecifiedType =
                componentInfoObjects.componentIsSpecifiedType;

            // The value takes `x`/`y`/`z` first, then `coords` or a
            // written `xs`, then the content (VALUES-2.6). Content the
            // attributes override entirely is unused, with a warning.
            const wholeValueAttribute = ["coords", "xs"].find((name) =>
                writtenAttributeNames.includes(name),
            );
            const coordinatesWritten = COORDINATE_ATTRIBUTES.map((name) =>
                writtenAttributeNames.includes(name),
            );
            const diagnostics = [];

            // Find potential component children, i.e., consecutive children that aren't constraints or labels
            let componentChildren = [],
                nonComponentChildrenBegin = [],
                nonComponentChildrenEnd = [];

            for (let child of matchedChildren) {
                if (
                    componentIsSpecifiedType(child, "_constraint") ||
                    componentIsSpecifiedType(child, "label")
                ) {
                    if (componentChildren.length > 0) {
                        nonComponentChildrenEnd.push(child);
                    } else {
                        nonComponentChildrenBegin.push(child);
                    }
                } else if (nonComponentChildrenEnd.length > 0) {
                    nonComponentChildrenEnd.push(child);
                } else {
                    componentChildren.push(child);
                }
            }

            // A child in error before or after the content (an unknown tag
            // written beside the coordinates) is left out of the value, and
            // kept as a child the point leaves out (`leavesOutChildErrors`).
            // One between pieces of the content is part of the value.
            const errorChildren = [];
            const isErrorOrBlank = (child) =>
                typeof child === "string"
                    ? child.trim() === ""
                    : componentIsSpecifiedType(child, "_error");
            while (
                componentChildren.length > 0 &&
                isErrorOrBlank(componentChildren[0])
            ) {
                const child = componentChildren.shift();
                if (typeof child !== "string") {
                    errorChildren.push(child);
                }
            }
            while (
                componentChildren.length > 0 &&
                isErrorOrBlank(componentChildren[componentChildren.length - 1])
            ) {
                const child = componentChildren.pop();
                if (typeof child !== "string") {
                    errorChildren.unshift(child);
                }
            }
            nonComponentChildrenEnd.push(...errorChildren);

            if (componentChildren.length === 0) {
                return { success: false };
            }

            if (
                wholeValueAttribute &&
                contentHoldsMoreThanErrors(componentChildren)
            ) {
                diagnostics.push(
                    contentUnusedDiagnostic({
                        componentType: "point",
                        reason: wholeValueAttribute,
                    }),
                );
            }

            if (componentChildren.length === 1) {
                let child = componentChildren[0];

                if (
                    componentIsSpecifiedType(child, "point") ||
                    componentIsSpecifiedType(child, "vector")
                ) {
                    // if have an isolated point or vector, don't use sugar
                    // and that child will picked up by the point or vector
                    // child group, which `coords` and `xs` override
                    return { success: false, diagnostics };
                }
            }

            if (wholeValueAttribute) {
                // `coords` or `xs` gives every coordinate: the content is
                // made, so its references report what they do, but isn't
                // read. (Tuple content would otherwise be written into `xs`
                // over the author's.)
                const result = unusedContentAttribute({
                    children: componentChildren,
                    nComponents,
                    stateIdInfo,
                });
                return {
                    success: true,
                    newAttributes: { _unusedContent: result.attribute },
                    newChildren: [
                        ...nonComponentChildrenBegin,
                        ...nonComponentChildrenEnd,
                    ],
                    nComponents: result.nComponents,
                    diagnostics,
                };
            }

            let nCompChildren = componentChildren.length;

            // check if componentChildren represent a single expression inside parens
            let firstChar, lastChar;
            if (typeof componentChildren[0] === "string") {
                componentChildren[0] = componentChildren[0].trimStart();
                firstChar = componentChildren[0][0];
            }
            if (typeof componentChildren[nCompChildren - 1] === "string") {
                componentChildren[nCompChildren - 1] =
                    componentChildren[nCompChildren - 1].trimEnd();
                let lastChild = componentChildren[nCompChildren - 1];
                lastChar = lastChild[lastChild.length - 1];
            }

            if (firstChar === "(" && lastChar === ")") {
                // start and end with parens, check if can split by commas after removing these parens
                let modifiedChildren = [...componentChildren];
                modifiedChildren[0] = modifiedChildren[0].substring(1);

                let lastChild = modifiedChildren[modifiedChildren.length - 1];
                modifiedChildren[modifiedChildren.length - 1] =
                    lastChild.substring(0, lastChild.length - 1);

                let breakResult = breakEmbeddedStringByCommas({
                    childrenList: modifiedChildren,
                });

                if (breakResult.success) {
                    if (
                        !contentGivesACoordinate(
                            coordinatesWritten,
                            breakResult.pieces.length,
                        )
                    ) {
                        // `<point x="3" y="4">(5,6)</point>`
                        diagnostics.push(
                            contentUnusedDiagnostic({
                                componentType: "point",
                                reason: "coordinates",
                                written: coordinatesWritten,
                            }),
                        );
                    }
                    // wrap maths around each piece, wrap whole thing in mathList
                    // and use for xs attribute
                    const newAttributes = {
                        xs: {
                            type: "component",
                            name: "xs",
                            component: {
                                type: "serialized",
                                componentType: "mathList",
                                componentIdx: nComponents++,
                                stateId: stateIdInfo
                                    ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                                    : undefined,
                                children: breakResult.pieces.map((x, i) => ({
                                    type: "serialized",
                                    componentType: "math",
                                    componentIdx: nComponents++,
                                    stateId: stateIdInfo
                                        ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                                        : undefined,
                                    children: x,
                                    attributes: {},
                                    // its content is written between the
                                    // brackets and commas
                                    // (`listIsWrittenInBrackets`)
                                    doenetAttributes: {
                                        writtenInBrackets: true,
                                    },
                                    state: {},
                                })),
                                skipSugar: true,
                                attributes: {},
                                state: {},
                                // a list of coordinates (`coordinateChildren`
                                // in `AuthoredValueList`)
                                doenetAttributes: { coordinateChildren: true },
                            },
                        },
                    };

                    return {
                        success: true,
                        newAttributes,
                        newChildren: [
                            ...nonComponentChildrenBegin,
                            ...nonComponentChildrenEnd,
                        ],
                        nComponents,
                        diagnostics,
                    };
                }
            }

            // if didn't succeed in breaking it into xs, then use the component children as a coords
            const contentDimensions =
                nonTupleContentDimensions(componentChildren);
            if (
                contentDimensions !== undefined &&
                !contentGivesACoordinate(coordinatesWritten, contentDimensions)
            ) {
                // `<point x="3">5</point>`
                diagnostics.push(
                    contentUnusedDiagnostic({
                        componentType: "point",
                        reason: "coordinates",
                        written: coordinatesWritten,
                    }),
                );
            }
            return {
                success: true,
                newAttributes: {
                    coords: {
                        type: "component",
                        name: "coords",
                        component: {
                            type: "serialized",
                            componentType: "coords",
                            componentIdx: nComponents++,
                            stateId: stateIdInfo
                                ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                                : undefined,
                            children: componentChildren,
                            state: {},
                            attributes: {},
                            doenetAttributes: {},
                        },
                    },
                    ...contentAttributes({
                        contentDimensions,
                        coordinatesWritten,
                    }),
                },
                newChildren: [
                    ...nonComponentChildrenBegin,
                    ...nonComponentChildrenEnd,
                ],
                nComponents,
                diagnostics,
            };
        };

        // the children but a label and a constraint are the math of the
        // coordinates, which a `copy` given children reads (`Copy.js`,
        // `isNotTakenByCopy`)
        breakIntoXsOrCoords.wrapsContentAs = "math";

        sugarInstructions.push({
            replacementFunction: breakIntoXsOrCoords,
        });

        return sugarInstructions;
    }

    // A child in error (an unknown tag, a constraint in error) is left out,
    // and reported where it is written: the point keeps its value, with no
    // such constraint, rather than becoming the error itself (DIAGNOSTICS-2.5).
    static leavesOutChildErrors = true;

    static returnChildGroups() {
        let childGroups = super.returnChildGroups();

        childGroups.push(
            ...[
                {
                    group: "pointsAndVectors",
                    componentTypes: ["point", "vector"],
                },
                {
                    group: "constraints",
                    componentTypes: ["_constraint"],
                },
                // a child in error, left out (`leavesOutChildErrors`)
                {
                    group: "childErrors",
                    componentTypes: ["_error"],
                },
            ],
        );

        return childGroups;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // the errors it left out, shown below the graph it is drawn in
        stateVariableDefinitions.childErrorsLeftOut =
            returnChildErrorsLeftOutDefinition();

        // Whether it holds only references that name nothing, as its
        // children or its `coords` (`center="$nothing"`), which makes a shape
        // it gives a point to missing (`BaseComponent.missingWhenPointsMissing`,
        // VALUES-2.3), and makes the point itself missing
        // (`BaseComponent.missingWhenContentNamesNothing`, #2544). Only
        // where they give a coordinate `x`, `y` and `z` don't: the point is
        // missing only when a coordinate it uses is (VALUES-2.6, #2596). An `xs`,
        // written or made from tuple content, holds a blank in an entry, so
        // never names nothing as a whole, and comes before a point or vector
        // child (VALUES-2.6).
        stateVariableDefinitions.contentNamesNothing =
            contentNamesNothingDefinition("coords", {
                coordinateAttributes: COORDINATE_ATTRIBUTES,
                listAttributes: ["xs"],
            });

        Object.assign(
            stateVariableDefinitions,
            returnNumberDisplayStateVariableDefinitions(),
        );

        Object.assign(
            stateVariableDefinitions,
            returnConstraintDefinitions("unconstrainedXs", "unconstrainedX"),
        );

        Object.assign(stateVariableDefinitions, returnStickyGroupDefinitions());

        let styleDescriptionDefinitions =
            returnTextStyleDescriptionDefinitions();
        Object.assign(stateVariableDefinitions, styleDescriptionDefinitions);

        Object.assign(
            stateVariableDefinitions,
            returnGraphicalStyleDescriptionDefinitions({
                kind: "marker",
                noun: "point",
            }),
        );

        stateVariableDefinitions.inUnorderedList = {
            returnDependencies: () => ({
                sourceCompositeUnordered: {
                    dependencyType: "sourceCompositeStateVariable",
                    variableName: "unordered",
                    skipCopies: true,
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                if (
                    dependencyValues.sourceCompositeUnordered !== null &&
                    !usedDefault.sourceCompositeUnordered
                ) {
                    return {
                        setValue: {
                            inUnorderedList: Boolean(
                                dependencyValues.sourceCompositeUnordered,
                            ),
                        },
                    };
                } else {
                    return {
                        setValue: {
                            inUnorderedList: false,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.hideOffGraphIndicator = {
            description:
                "Whether to suppress the off-graph indicator when out of view.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                hideOffGraphIndicatorAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "hideOffGraphIndicator",
                    variableNames: ["value"],
                },
                graphAncestor: {
                    dependencyType: "ancestor",
                    componentType: "graph",
                    variableNames: ["hideOffGraphIndicators"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.hideOffGraphIndicatorAttr) {
                    return {
                        setValue: {
                            hideOffGraphIndicator:
                                dependencyValues.hideOffGraphIndicatorAttr
                                    .stateValues.value,
                        },
                    };
                } else if (dependencyValues.graphAncestor) {
                    return {
                        setValue: {
                            hideOffGraphIndicator:
                                dependencyValues.graphAncestor.stateValues
                                    .hideOffGraphIndicators,
                        },
                    };
                } else {
                    return {
                        setValue: { hideOffGraphIndicator: false },
                    };
                }
            },
        };

        // coordsShadow will be null unless point was created
        // via an adapter or copy prop or from serialized state with coords value
        // In case of adapter or copy prop,
        // given the primaryStateVariableForDefinition static variable,
        // the definition of coordsShadow will be changed to be the value
        // that shadows the component adapted or copied
        stateVariableDefinitions.coordsShadow = {
            defaultValue: null,
            isLocation: true,
            hasEssential: true,
            essentialVarName: "coords",
            set: convertValueToMathExpression,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    coordsShadow: true,
                },
            }),
            inverseDefinition: async function ({
                desiredStateVariableValues,
                stateValues,
                workspace,
            }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "coordsShadow",
                            value: desiredStateVariableValues.coordsShadow,
                        },
                    ],
                };
            },
        };

        // whether `coords`, as written, isn't coordinates (an array, set or
        // interval, `notCoordinatesKind`), so its coordinate is blank and
        // the point reports `doenet-i0053`: a vector whose `head` or `tail`
        // this point is gives no `doenet-w0008` for its count, one cause
        // giving one diagnostic (DIAGNOSTICS-2.4, #2778)
        stateVariableDefinitions.coordsAreNotCoordinates = {
            returnDependencies: () => ({
                coords: {
                    dependencyType: "attributeComponent",
                    attributeName: "coords",
                    variableNames: ["value"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        coordsAreNotCoordinates:
                            dependencyValues.coords !== null &&
                            isNotCoordinates(
                                dependencyValues.coords.stateValues.value
                                    .expand()
                                    .simplify(),
                            ),
                    },
                };
            },
        };

        stateVariableDefinitions.numDimensions = {
            description: "Number of dimensions of the point.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                coordsShadow: {
                    dependencyType: "stateVariable",
                    variableName: "coordsShadow",
                },
                coords: {
                    dependencyType: "attributeComponent",
                    attributeName: "coords",
                    variableNames: ["value"],
                },
                x: {
                    dependencyType: "attributeComponent",
                    attributeName: "x",
                },
                y: {
                    dependencyType: "attributeComponent",
                    attributeName: "y",
                },
                z: {
                    dependencyType: "attributeComponent",
                    attributeName: "z",
                },
                xs: {
                    dependencyType: "attributeComponent",
                    attributeName: "xs",
                    variableNames: ["numComponents"],
                },
                pointOrVectorChild: {
                    dependencyType: "child",
                    childGroups: ["pointsAndVectors"],
                    variableNames: ["numDimensions"],
                },
                // what the content gives is judged as its value is (VALUES-2.6, `contentDiagnosticsFromValue`): an info when
                // it can change, a warning when the DoenetML decides it
                // (DIAGNOSTICS-2.2)
                contentSizeFromValue: {
                    dependencyType: "stateVariable",
                    variableName: "contentSizeFromValue",
                },
                contentNamesNothing: {
                    dependencyType: "stateVariable",
                    variableName: "contentNamesNothing",
                },
                decidedByDoenetML: {
                    dependencyType: "decidedByDoenetML",
                    attributeNames: ["coords"],
                },
                // a copy, linked or not (`copy="$P"`), shows its source's
                // content, which the source reports
                shadowSource: {
                    dependencyType: "shadowSource",
                },
                unlinkedCopySource: {
                    dependencyType: "unlinkedCopySource",
                },
                // an entry written in a list (`endpoints="[3,4] (1,2)"`)
                entryOfList: {
                    dependencyType: "doenetAttribute",
                    attributeName: "entryOfList",
                },
                // an attribute of another component (`<ray endpoint="[3,4]">`)
                isAttributeChildFor: {
                    dependencyType: "doenetAttribute",
                    attributeName: "isAttributeChildFor",
                },
            }),
            definition: function ({ dependencyValues }) {
                // console.log(`numDimensions definition`)
                // console.log(dependencyValues)

                let basedOnCoords = false;
                let coords;
                let numDimensions;

                // if have a component child, they will overwrite any other component values
                // so is a minimum for numDimensions
                // Exception if only x is specified, least numDimensions at zero
                // so that only specifying x still gives a 2D point
                // (If want 1D point, specify via other means, such as coords or xs)
                if (dependencyValues.z !== null) {
                    numDimensions = 3;
                } else if (dependencyValues.y !== null) {
                    numDimensions = 2;
                } else {
                    numDimensions = 0;
                }

                if (dependencyValues.coords !== null) {
                    basedOnCoords = true;
                    coords = dependencyValues.coords.stateValues.value;
                } else if (dependencyValues.coordsShadow) {
                    basedOnCoords = true;
                    coords = dependencyValues.coordsShadow.tuples_to_vectors();
                }

                if (basedOnCoords) {
                    let coordsTree = coords.expand().simplify().tree;
                    if (
                        Array.isArray(coordsTree) &&
                        vectorOperators.includes(coordsTree[0])
                    ) {
                        numDimensions = Math.max(
                            coordsTree.length - 1,
                            numDimensions,
                        );
                    } else {
                        numDimensions = Math.max(1, numDimensions);
                    }

                    // if based on coords, should check for actual change
                    // as frequently the dimension doesn't change
                    return {
                        setValue: { numDimensions },
                        checkForActualChange: { numDimensions: true },
                        conditionDiagnostics:
                            dependencyValues.coords !== null
                                ? contentDiagnosticsFromValue({
                                      componentType: "point",
                                      value: coords.expand().simplify(),
                                      written: [
                                          dependencyValues.x !== null,
                                          dependencyValues.y !== null,
                                          dependencyValues.z !== null,
                                      ],
                                      sizeFromValue:
                                          dependencyValues.contentSizeFromValue,
                                      isCopy:
                                          dependencyValues.shadowSource !==
                                              null ||
                                          dependencyValues.unlinkedCopySource !=
                                              null,
                                      namesNothing:
                                          dependencyValues.contentNamesNothing,
                                      entryOfList: Boolean(
                                          dependencyValues.entryOfList,
                                      ),
                                      attribute:
                                          dependencyValues.isAttributeChildFor ??
                                          undefined,
                                      level: levelFromSource(
                                          dependencyValues.decidedByDoenetML,
                                      ),
                                  })
                                : [],
                    };
                } else {
                    if (dependencyValues.xs !== null) {
                        return {
                            setValue: {
                                numDimensions: Math.max(
                                    dependencyValues.xs.stateValues
                                        .numComponents,
                                    numDimensions,
                                ),
                            },
                        };
                    }
                    if (dependencyValues.pointOrVectorChild.length > 0) {
                        return {
                            setValue: {
                                numDimensions: Math.max(
                                    dependencyValues.pointOrVectorChild[0]
                                        .stateValues.numDimensions,
                                    numDimensions,
                                ),
                            },
                        };
                    }

                    if (numDimensions === 0) {
                        // if nothing specified, make it a 2D point
                        numDimensions = 2;
                    }

                    return {
                        setValue: { numDimensions },
                        checkForActualChange: { numDimensions: true },
                    };
                }
            },
        };

        stateVariableDefinitions.numDimensionsForConstraints = {
            isAlias: true,
            targetVariableName: "numDimensions",
            description:
                "Number of dimensions exposed to constraint computations (alias for numDimensions).",
        };

        stateVariableDefinitions.unconstrainedXs = {
            isArray: true,
            isLocation: true,
            entryPrefixes: ["unconstrainedX"],
            defaultValueByArrayKey: () => me.fromAst(0),
            hasEssential: true,
            // Restored saved state arrives as a bare tree, not a math
            // expression: persistence strips the class on the way out, to keep
            // the saved state small, and nothing on the way back in puts it
            // back. `set` is the declared place to coerce a value that came
            // from outside, and without it a reloaded point holds a raw number
            // here. `xs` converts before publishing a value, so the raw number
            // is invisible until the constraint machinery reads this variable
            // directly and calls a math-expression method on it (#1939).
            set: convertValueToMathExpression,
            returnArraySizeDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numDimensions];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let globalDependencies = {
                    coordsShadow: {
                        dependencyType: "stateVariable",
                        variableName: "coordsShadow",
                    },
                    coords: {
                        dependencyType: "attributeComponent",
                        attributeName: "coords",
                        variableNames: ["value"],
                    },
                };

                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        xs: {
                            dependencyType: "attributeComponent",
                            attributeName: "xs",
                            variableNames: ["math" + varEnding],
                        },
                        pointOrVectorChild: {
                            dependencyType: "child",
                            childGroups: ["pointsAndVectors"],
                            variableNames: ["x" + varEnding],
                        },
                    };
                    if (arrayKey === "0") {
                        dependenciesByKey[arrayKey].component = {
                            dependencyType: "attributeComponent",
                            attributeName: "x",
                            variableNames: ["value"],
                        };
                    } else if (arrayKey === "1") {
                        dependenciesByKey[arrayKey].component = {
                            dependencyType: "attributeComponent",
                            attributeName: "y",
                            variableNames: ["value"],
                        };
                    } else if (arrayKey === "2") {
                        dependenciesByKey[arrayKey].component = {
                            dependencyType: "attributeComponent",
                            attributeName: "z",
                            variableNames: ["value"],
                        };
                    }
                }

                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
            }) {
                // console.log(`unconstrained xs definition by key for ${componentIdx}`)
                // console.log(deepClone(globalDependencyValues))
                // console.log(deepClone(dependencyValuesByKey))
                // console.log(deepClone(arrayKeys));

                let newXs = {};
                let essentialXs = {};

                let basedOnCoords = false;
                let coords;

                if (globalDependencyValues.coords !== null) {
                    basedOnCoords = true;
                    coords = globalDependencyValues.coords.stateValues.value;
                } else if (globalDependencyValues.coordsShadow) {
                    basedOnCoords = true;
                    coords =
                        globalDependencyValues.coordsShadow.tuples_to_vectors();
                }

                if (basedOnCoords) {
                    coords = coords.expand().simplify();
                    let coordsTree = coords.tree;
                    if (
                        Array.isArray(coordsTree) &&
                        vectorOperators.includes(coordsTree[0])
                    ) {
                        for (let arrayKey of arrayKeys) {
                            let ind = Number(arrayKey);
                            if (ind >= 0 || ind < coordsTree.length - 1) {
                                if (coordsTree[ind + 1] === undefined) {
                                    newXs[arrayKey] = me.fromAst("\uff3f");
                                } else {
                                    newXs[arrayKey] = coords.get_component(ind);
                                }
                            }
                        }
                    } else if (arrayKeys.includes("0")) {
                        // an array, set or interval (`[5, 6]`, `{5, 6}`) isn't coordinates: the one it
                        // gives is blank, with `doenet-i0053` (#2737)
                        newXs[0] =
                            globalDependencyValues.coords !== null &&
                            isNotCoordinates(coords)
                                ? me.fromAst("\uff3f")
                                : coords;
                    }
                } else {
                    for (let arrayKey of arrayKeys) {
                        let varEnding = Number(arrayKey) + 1;
                        let xs = dependencyValuesByKey[arrayKey].xs;
                        if (xs !== null) {
                            let val = xs.stateValues["math" + varEnding];
                            if (val !== undefined) {
                                newXs[arrayKey] = val.simplify();
                            }
                        } else {
                            let pointOrVectorChild =
                                dependencyValuesByKey[arrayKey]
                                    .pointOrVectorChild;
                            if (pointOrVectorChild.length > 0) {
                                newXs[arrayKey] =
                                    pointOrVectorChild[0].stateValues[
                                        "x" + varEnding
                                    ];
                            }
                        }
                    }
                }

                // if have a component, that supersedes other values
                for (let arrayKey of arrayKeys) {
                    let component = dependencyValuesByKey[arrayKey].component;
                    if (component) {
                        newXs[arrayKey] =
                            component.stateValues.value.simplify();
                    } else if (newXs[arrayKey] === undefined) {
                        essentialXs[arrayKey] = true;
                    }
                }

                // console.log("newXs");
                // console.log(newXs);
                // console.log("essentialXs");
                // console.log(essentialXs);
                let result = {};
                if (Object.keys(newXs).length > 0) {
                    result.setValue = { unconstrainedXs: newXs };
                }
                if (Object.keys(essentialXs).length > 0) {
                    result.useEssentialOrDefaultValue = {
                        unconstrainedXs: essentialXs,
                    };
                }
                return result;
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
            }) {
                // console.log(`invertUnconstrainedXs, ${componentIdx}`);
                // console.log(desiredStateVariableValues)
                // console.log(globalDependencyValues);
                // console.log(dependencyValuesByKey);

                let instructions = [];
                let basedOnCoords = false;
                let coordsDependency;
                let coordsTree;
                let setCoords = false;
                // how many coordinates `coords` gives, which a write gives it
                // back: the coordinates past them are the point's own, as the
                // definition reads them (`<point z="7">$Q</point>` of a `Q`
                // with one coordinate), so a drag never asks `Q` for another
                // dimension (INTERACTION-1.6)
                let numSourceCoords;
                // `coords` that isn't coordinates (an array, `[5,6]`) gives
                // a blank coordinate, which takes no write (INTERACTION-1.1, #2778)
                let coordsBlank = false;

                if (globalDependencyValues.coords !== null) {
                    basedOnCoords = true;
                    coordsDependency = "coords";
                    const coordsValue =
                        globalDependencyValues.coords.stateValues.value
                            .expand()
                            .simplify();
                    numSourceCoords = numCoordinatesOf(coordsValue);
                    coordsBlank = isNotCoordinates(coordsValue);
                } else if (globalDependencyValues.coordsShadow !== null) {
                    basedOnCoords = true;
                    coordsDependency = "coordsShadow";
                    numSourceCoords = numCoordinatesOf(
                        globalDependencyValues.coordsShadow
                            .tuples_to_vectors()
                            .expand()
                            .simplify(),
                    );
                }
                if (basedOnCoords) {
                    coordsTree = Array(numSourceCoords + 1);
                }

                for (let arrayKey of Object.keys(
                    desiredStateVariableValues.unconstrainedXs,
                ).reverse()) {
                    let desiredValue = convertValueToMathExpression(
                        desiredStateVariableValues.unconstrainedXs[arrayKey],
                    );

                    let component = dependencyValuesByKey[arrayKey].component;
                    if (component !== null) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey].component,
                            desiredValue,
                            childIndex: 0,
                            variableIndex: 0,
                        });
                    } else if (
                        basedOnCoords &&
                        Number(arrayKey) < numSourceCoords
                    ) {
                        if (coordsBlank) {
                            continue;
                        }
                        coordsTree[Number(arrayKey) + 1] = desiredValue.tree;
                        setCoords = true;
                    } else if (basedOnCoords) {
                        instructions.push({
                            setEssentialValue: "unconstrainedXs",
                            value: { [arrayKey]: desiredValue },
                        });
                    } else {
                        let varEnding = Number(arrayKey) + 1;
                        let xs = dependencyValuesByKey[arrayKey].xs;
                        let pointOrVectorChild =
                            dependencyValuesByKey[arrayKey].pointOrVectorChild;
                        if (
                            xs !== null &&
                            xs.stateValues["math" + varEnding] !== undefined
                        ) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey].xs,
                                desiredValue,
                                childIndex: 0,
                                variableIndex: 0,
                            });
                        } else if (
                            xs === null &&
                            pointOrVectorChild.length > 0 &&
                            pointOrVectorChild[0].stateValues[
                                "x" + varEnding
                            ] !== undefined
                        ) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey]
                                        .pointOrVectorChild,
                                desiredValue,
                                childIndex: 0,
                                variableIndex: 0,
                            });
                        } else {
                            // as the definition does, a coordinate `y` or `z`
                            // adds past those of `xs` or the child
                            // (`<point z="7" xs="1"/>`) holds its own
                            instructions.push({
                                setEssentialValue: "unconstrainedXs",
                                value: { [arrayKey]: desiredValue },
                            });
                        }
                    }
                }

                if (setCoords) {
                    let desiredCoords;
                    if (numSourceCoords === 1) {
                        desiredCoords = me.fromAst(coordsTree[1]);
                    } else {
                        coordsTree[0] = "vector";
                        desiredCoords = me.fromAst(
                            markUnspecifiedComponents(coordsTree),
                        );
                    }
                    let instruction = {
                        setDependency: coordsDependency,
                        desiredValue: desiredCoords,
                    };
                    if (coordsDependency === "coords") {
                        instruction.childIndex = 0;
                        instruction.variableIndex = 0;
                    }

                    instructions.push(instruction);
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.xs = {
            description: "The point's coordinates as a list.",
            public: true,
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            isArray: true,
            entryPrefixes: ["x"],
            returnArraySizeDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numDimensions];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;

                    let keyDeps = {};
                    keyDeps.unconstrainedX = {
                        dependencyType: "stateVariable",
                        variableName: `unconstrainedX${varEnding}`,
                    };
                    keyDeps.constraintResult = {
                        dependencyType: "stateVariable",
                        variableName: `constraintResult${varEnding}`,
                    };
                    dependenciesByKey[arrayKey] = keyDeps;
                }
                return { dependenciesByKey };
            },
            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                // console.log("array definition of xs");
                // console.log(deepClone(dependencyValuesByKey));
                // console.log(deepClone(arrayKeys));

                let xs = {};

                for (let arrayKey of arrayKeys) {
                    xs[arrayKey] = convertValueToMathExpression(
                        dependencyValuesByKey[arrayKey].constraintResult,
                    );
                }

                if (arrayKeys.length > 0) {
                    return { setValue: { xs } };
                } else {
                    return {};
                }
            },
            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                initialChange,
                stateValues,
                workspace,
            }) {
                // console.log('invert xs')
                // console.log(desiredStateVariableValues);
                // console.log(dependencyValuesByKey);
                // console.log(dependencyNamesByKey);

                // if not draggable, then disallow initial change
                if (initialChange && !(await stateValues.draggable)) {
                    return { success: false };
                }

                let instructions = [];

                let desiredXs;

                if (await stateValues.inStickyGroup) {
                    // We have to accumulate changed components in workspace
                    // if in sticky group as the constrain function only works on whole vector of xs
                    Object.assign(workspace, desiredStateVariableValues.xs);

                    desiredXs = [...(await stateValues.xs)];

                    for (let arrayKey in workspace) {
                        desiredXs[arrayKey] = workspace[arrayKey];
                    }

                    let stickyObjectIndex = await stateValues.stickyObjectIndex;

                    let stickyPointConstraintFunction =
                        await stateValues.stickyPointConstraintFunction;

                    desiredXs = stickyPointConstraintFunction(
                        desiredXs,
                        stickyObjectIndex,
                    );
                } else {
                    desiredXs = desiredStateVariableValues.xs;
                }

                for (let arrayKey of Object.keys(
                    desiredStateVariableValues.xs,
                ).reverse()) {
                    if (!dependencyValuesByKey[arrayKey]) {
                        continue;
                    }
                    instructions.push({
                        setDependency:
                            dependencyNamesByKey[arrayKey].constraintResult,
                        desiredValue: desiredXs[arrayKey],
                        childIndex: 0,
                        variableIndex: 0,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.x = {
            isAlias: true,
            targetVariableName: "x1",
            description: "The first coordinate (x) of the point.",
        };

        stateVariableDefinitions.y = {
            isAlias: true,
            targetVariableName: "x2",
            description: "The second coordinate (y) of the point.",
        };

        stateVariableDefinitions.z = {
            isAlias: true,
            targetVariableName: "x3",
            description: "The third coordinate (z) of the point.",
        };

        stateVariableDefinitions.coords = {
            description: "The point's coordinates as a math expression.",
            public: true,
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "coords",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                xs: {
                    dependencyType: "stateVariable",
                    variableName: "xs",
                },
            }),
            definition: function ({ dependencyValues }) {
                // console.log(`definition of coords`)
                // console.log(deepClone(dependencyValues));
                let coordsAst = [];
                for (let v of dependencyValues.xs) {
                    if (v) {
                        coordsAst.push(v.tree);
                    } else {
                        coordsAst.push("\uff3f");
                    }
                }
                if (coordsAst.length > 1) {
                    coordsAst = ["vector", ...coordsAst];
                } else if (coordsAst.length === 1) {
                    coordsAst = coordsAst[0];
                } else {
                    coordsAst = "\uff3f";
                }

                return { setValue: { coords: me.fromAst(coordsAst) } };
            },

            inverseDefinition: async function ({
                desiredStateVariableValues,
                stateValues,
                initialChange,
            }) {
                // console.log("invertCoords");
                // console.log(desiredStateVariableValues)
                // console.log(stateValues);

                // if not draggable, then disallow initial change
                if (initialChange && !(await stateValues.draggable)) {
                    return { success: false };
                }

                // Vector arithmetic (`$P+(1,1)`, `2(3,4)`) is written as the
                // coordinates it evaluates to, as the forward direction
                // counts them (#2775)
                const desiredCoords = coordinatesValueOf(
                    desiredStateVariableValues.coords,
                );

                // An edit can't change the point's dimension (INTERACTION-1.6):
                // more or fewer coordinates snap back, rather than
                // keeping the first ones. The forward direction still does
                // (`<point coords="$m"/>` follows `m`).
                if (
                    !editKeepsDimension(
                        desiredCoords,
                        await stateValues.numDimensions,
                    )
                ) {
                    return { success: false };
                }

                let instructions = [];

                let desiredXValues = {};

                let coordsTree = desiredCoords.tree;

                if (!(
                    Array.isArray(coordsTree) &&
                    vectorOperators.includes(coordsTree[0])
                )) {
                    desiredXValues[0] = desiredCoords;
                } else {
                    for (let i = 0; i < coordsTree.length - 1; i++) {
                        let desiredValue = desiredCoords.get_component(i);
                        if (!isUnspecifiedComponentValue(desiredValue)) {
                            desiredXValues[i] = desiredValue;
                        }
                    }
                }

                instructions.push({
                    setDependency: "xs",
                    desiredValue: desiredXValues,
                });

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.latex = {
            description: "The point rendered as a LaTeX string.",
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "latex",
            },
            returnDependencies: () => ({
                coords: {
                    dependencyType: "stateVariable",
                    variableName: "coords",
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
                padZeros: {
                    dependencyType: "stateVariable",
                    variableName: "padZeros",
                },
                avoidScientificNotation: {
                    dependencyType: "stateVariable",
                    variableName: "avoidScientificNotation",
                },
            }),
            definition: function ({ dependencyValues }) {
                let params = buildNumberDisplayParameters({
                    padZeros: dependencyValues.padZeros,
                    displayDigits: dependencyValues.displayDigits,
                    displayDecimals: dependencyValues.displayDecimals,
                    avoidScientificNotation:
                        dependencyValues.avoidScientificNotation,
                });
                let latex = roundForDisplay({
                    value: dependencyValues.coords,
                    dependencyValues,
                }).toLatex(params);

                return { setValue: { latex } };
            },
        };

        // currently value is used by answer to get variable for response
        stateVariableDefinitions.value = {
            isAlias: true,
            targetVariableName: "coords",
            description: "The point's coordinates as a single math expression.",
        };

        // What its renderer needs to know of `draggable`, `fixLocation` and
        // `fixed`, computed here so that no renderer combines them: whether
        // a reader can drag it (`movable`), and whether it takes a click, a
        // focus or a switch at all (`interactive`).
        stateVariableDefinitions.movable = {
            forRenderer: true,
            returnDependencies: () => ({
                draggable: {
                    dependencyType: "stateVariable",
                    variableName: "draggable",
                },
                fixLocation: {
                    dependencyType: "stateVariable",
                    variableName: "fixLocation",
                },
                fixed: {
                    dependencyType: "stateVariable",
                    variableName: "fixed",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    movable: Boolean(
                        dependencyValues.draggable &&
                        !dependencyValues.fixLocation &&
                        !dependencyValues.fixed,
                    ),
                },
            }),
        };

        stateVariableDefinitions.interactive = {
            forRenderer: true,
            returnDependencies: () => ({
                fixed: {
                    dependencyType: "stateVariable",
                    variableName: "fixed",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: { interactive: !dependencyValues.fixed },
            }),
        };

        stateVariableDefinitions.numericalXs = {
            isArray: true,
            entryPrefixes: ["numericalX"],
            forRenderer: true,
            returnArraySizeDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numDimensions];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        [`x`]: {
                            dependencyType: "stateVariable",
                            variableName: `x${varEnding}`,
                        },
                    };
                }
                return { dependenciesByKey };
            },
            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                // console.log(`definition of numericalXs`)
                // console.log(deepClone(dependencyValuesByKey))
                // console.log(deepClone(arrayKeys))

                let numericalXs = {};

                for (let arrayKey of arrayKeys) {
                    let x = dependencyValuesByKey[arrayKey].x;
                    if (x) {
                        // A coordinate with no numeric value, or a complex
                        // one, has to reach the renderer as `NaN`.
                        numericalXs[arrayKey] = evaluateToNumber(
                            dependencyValuesByKey[arrayKey].x,
                        );
                    } else {
                        numericalXs[arrayKey] = NaN;
                    }
                }

                return { setValue: { numericalXs } };
            },

            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
                initialChange,
                stateValues,
            }) {
                // if not draggable, then disallow initial change
                if (initialChange && !(await stateValues.draggable)) {
                    return { success: false };
                }

                let instructions = [];
                for (let arrayKey in desiredStateVariableValues.numericalXs) {
                    if (!dependencyNamesByKey[arrayKey]) {
                        continue;
                    }
                    instructions.push({
                        setDependency: dependencyNamesByKey[arrayKey].xs,
                        desiredValue:
                            desiredStateVariableValues.numericalXs[arrayKey],
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.nearestPoint = {
            returnDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
                numericalXs: {
                    dependencyType: "stateVariable",
                    variableName: "numericalXs",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    nearestPoint: function () {
                        // for point, nearest point is just the point itself
                        // only implement for numerical values
                        let result = {};

                        for (
                            let ind = 1;
                            ind <= dependencyValues.numDimensions;
                            ind++
                        ) {
                            let x = dependencyValues.numericalXs[ind - 1];
                            if (!Number.isFinite(x)) {
                                return {};
                            }
                            result["x" + ind] = x;
                        }
                        return result;
                    },
                },
            }),
        };

        return stateVariableDefinitions;
    }

    static adapters = [
        {
            stateVariable: "coords",
            stateVariablesToShadow: [
                ...Object.keys(returnNumberDisplayStateVariableDefinitions()),
                "inUnorderedList",
            ],
        },
    ];

    async movePoint({
        x,
        y,
        z,
        transient,
        skippable,
        actionId,
        sourceDetails,
        sourceInformation = {},
        skipRendererUpdate = false,
        pointRole = "point",
    }) {
        if (pointRole !== "point") {
            console.warn(`Invalid pointRole: ${pointRole}`);
            return;
        }

        let components = {};
        if (x !== undefined) {
            components[0] = me.fromAst(x);
        }
        if (y !== undefined) {
            components[1] = me.fromAst(y);
        }
        if (z !== undefined) {
            components[2] = me.fromAst(z);
        }
        if (transient) {
            return await this.coreFunctions.performUpdate({
                updateInstructions: [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "xs",
                        value: components,
                        sourceDetails,
                    },
                ],
                transient,
                skippable,
                actionId,
                sourceInformation,
                skipRendererUpdate,
            });
        } else {
            return await this.coreFunctions.performUpdate({
                updateInstructions: [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "xs",
                        value: components,
                        sourceDetails,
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
                        x,
                        y,
                        z,
                    },
                },
            });
        }
    }

    switchPoint() {}

    async pointClicked({
        actionId,
        gestureId,
        componentIdx,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!(await this.stateValues.fixed)) {
            await this.coreFunctions.triggerChainedActions({
                triggeringAction: "click",
                componentIdx, // use componentIdx rather than this.componentIdx to get original componentIdx if adapted
                actionId,
                gestureId,
                sourceInformation,
                skipRendererUpdate,
            });
        }
    }

    async pointFocused({
        actionId,
        gestureId,
        componentIdx,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!(await this.stateValues.fixed)) {
            await this.coreFunctions.triggerChainedActions({
                triggeringAction: "focus",
                componentIdx, // use componentIdx rather than this.componentIdx to get original componentIdx if adapted
                actionId,
                gestureId,
                sourceInformation,
                skipRendererUpdate,
            });
        }
    }
}
