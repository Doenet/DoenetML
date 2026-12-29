import GraphicalComponent from "./abstract/GraphicalComponent";
import { contentNamesNothingDefinition } from "../utils/missing";
import me from "math-expressions";
import {
    breakEmbeddedStringByCommas,
    returnBreakStringsSugarFunction,
} from "./commonsugar/breakstrings";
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
    convertValueToMathExpression,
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
    allFinite,
    returnGraphControlOrderAttribute,
} from "../utils/graphical";
import {
    contentHoldsMoreThanErrors,
    contentGivesACoordinate,
    contentUnusedDiagnostic,
    nonTupleContentDimensions,
    unusedContentAttribute,
    COORDINATE_ATTRIBUTES,
    contentAttributes,
    contentDiagnosticsFromValue,
    isNotCoordinates,
    copyOfMismatch,
} from "../utils/coordinateContent";
import { returnLineFamilyLabelPositionAttribute } from "../utils/graphicalLabels";
import { codedDiagnostic } from "../utils/diagnostics";
import { levelFromSource } from "../utils/decidedByDoenetML";
import {
    listEntrySourceDependencies,
    listEntrySourceValue,
} from "../utils/listEntrySource";
import { arrayKeysInFirstWriteOrder } from "../utils/firstWriteOrder";

export default class Vector extends GraphicalComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            moveVector: this.moveVector.bind(this),
            moveVectorSinglePoint: this.moveVectorSinglePoint.bind(this),
            vectorClicked: this.vectorClicked.bind(this),
            vectorFocused: this.vectorFocused.bind(this),
        });
    }
    static componentType = "vector";
    // Drawn as text outside a graph, in its container's text color
    // (INHERITANCE-1.5).
    static drawnAsTextOutsideGraph = true;

    // Missing while what it holds is only references that name nothing, or
    // a blank entry of a list (`contentNamesNothing`, VALUES-2.3, #2544).
    static missingWhenContentNamesNothing = true;
    static styleOverrideCategories = ["line"];

    static componentDocs = {
        summary: "A geometric vector with tail and head",
    };
    static canBeInList = true;

    static primaryStateVariableForDefinition = "displacementShadow";

    // The attributes that define the value an unlinked copy of a reference
    // to this component computes rather than holds (`BaseComponent.serialize`)
    static attributesDefiningPrimaryValue = ["xs"];
    static variableForIndexAsProp = "displacement";

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.draggable = {
            description: "Whether the vector can be dragged on a graph.",
            createComponentOfType: "boolean",
            createStateVariable: "draggable",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };
        attributes.headDraggable = {
            createComponentOfType: "boolean",
            description: "Whether the vector's head can be dragged.",
        };
        attributes.tailDraggable = {
            createComponentOfType: "boolean",
            description: "Whether the vector's tail can be dragged.",
        };

        attributes.x = {
            createComponentOfType: "math",
            description:
                "The first component (x) of the vector's displacement.",
        };
        attributes.y = {
            createComponentOfType: "math",
            description:
                "The second component (y) of the vector's displacement.",
        };
        attributes.z = {
            createComponentOfType: "math",
            description:
                "The third component (z) of the vector's displacement.",
        };
        attributes.xs = {
            createComponentOfType: "mathList",
            description: "The vector's displacement components as a list.",
        };
        attributes.displacement = {
            createComponentOfType: "coords",
            description: "The vector's displacement (head minus tail).",
        };
        // Set by sugar, not by authors: content that `displacement` or
        // `xs` overrides entirely, made but not read (VALUES-2.6,
        // `doenet-w0202`).
        attributes._unusedContent = {
            createComponentOfType: "coords",
            excludeFromSchema: true,
        };
        // Set by sugar, not by authors: the attribute the content was put in
        // (`displacement` or `xs`), so a message names the content as
        // written (DIAGNOSTICS-2.3), and whether its number of coordinates is decided
        // only by its value (`<vector x="3">$ml[$i]</vector>`), so whether
        // `x`, `y` and `z` override it entirely is decided as it changes
        // (VALUES-2.6, `doenet-w0202`)
        attributes._contentIn = {
            createPrimitiveOfType: "string",
            createStateVariable: "contentIn",
            defaultValue: null,
            excludeFromSchema: true,
        };
        attributes._contentSizeFromValue = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "contentSizeFromValue",
            defaultValue: false,
            excludeFromSchema: true,
        };
        attributes.head = {
            createComponentOfType: "point",
            description: "The head (tip) point of the vector.",
        };
        attributes.tail = {
            createComponentOfType: "point",
            description: "The tail (base) point of the vector.",
        };

        attributes.addControls = {
            description: "Whether to render interactive control handles.",
            createComponentOfType: "text",
            createStateVariable: "addControls",
            defaultValue: "displacement",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "displacement",
                    description:
                        "Show a control handle for translating the whole vector.",
                },
                {
                    value: "headAndTail",
                    description:
                        "Show control handles for both the head and the tail.",
                },
                {
                    value: "headOnly",
                    description: "Show a control handle only at the head.",
                },
                {
                    value: "tailOnly",
                    description: "Show a control handle only at the tail.",
                },
                {
                    value: "none",
                    description: "Show no control handles.",
                },
            ],
            valueForTrue: "displacement",
            valueForFalse: "none",
        };

        attributes.labelPosition = returnLineFamilyLabelPositionAttribute();

        Object.assign(attributes, returnNumberDisplayAttributes());

        attributes.displayWithAngleBrackets = {
            description:
                "Whether to display the vector with angle brackets (e.g. ⟨1,2⟩).",
            createComponentOfType: "boolean",
            createStateVariable: "displayWithAngleBrackets",
            defaultValue: false,
            public: true,
        };

        attributes.showCoordsWhenDragging = {
            description: "Whether to show coordinate labels while dragging.",
            createComponentOfType: "boolean",
            createStateVariable: "showCoordsWhenDragging",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        attributes.controlOrder = returnGraphControlOrderAttribute();

        return attributes;
    }

    // The attributes that give what its content gives, before it (VALUES-2.6):
    // on a copy, children written replace them with the source's
    // content (`addChildrenFromComposite`, COPIES-1.10), unless they are
    // written on the copy too.
    static attributesGivingContent = ["x", "y", "z", "xs", "displacement"];

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["number", "math", "string"];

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

            // The displacement takes `x`/`y`/`z` first, then
            // `displacement` or a written `xs`, then the content, coordinate
            // by coordinate, as a point's coordinates do (VALUES-2.6). A
            // written `displacement` or `xs` gives the vector's whole value,
            // so the content is unused, with a warning, whatever form it
            // takes, as is content that `x`, `y` and `z` override entirely.
            const wholeValueAttribute = ["displacement", "xs"].find((name) =>
                writtenAttributeNames.includes(name),
            );
            const coordinatesWritten = COORDINATE_ATTRIBUTES.map((name) =>
                writtenAttributeNames.includes(name),
            );
            const diagnostics = [];

            // Find potential component children, i.e., consecutive children that aren't labels

            let componentChildren = [],
                nonComponentChildrenBegin = [],
                nonComponentChildrenEnd = [];

            for (let child of matchedChildren) {
                if (componentIsSpecifiedType(child, "label")) {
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

            if (componentChildren.length === 0) {
                return { success: false };
            }

            if (
                wholeValueAttribute &&
                contentHoldsMoreThanErrors(componentChildren)
            ) {
                diagnostics.push(
                    contentUnusedDiagnostic({
                        componentType: "vector",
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
                    // child group, which `displacement` and `xs` override
                    // (`sourceOfDisplacement`)
                    return { success: false, diagnostics };
                }
            }

            if (wholeValueAttribute) {
                // the content is made, so its references report what they
                // do, but isn't read. (Tuple content would otherwise be
                // written into `xs` over the author's.)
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
                        // `<vector x="3" y="4">(5,6)</vector>`
                        diagnostics.push(
                            contentUnusedDiagnostic({
                                componentType: "vector",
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
                                children: breakResult.pieces.map((x) => ({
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
                                state: {},
                                attributes: {},
                                // a list of coordinates (`coordinateChildren`
                                // in `AuthoredValueList`)
                                doenetAttributes: { coordinateChildren: true },
                            },
                        },
                        ...contentAttributes({
                            attributeName: "xs",
                            contentDimensions: breakResult.pieces.length,
                            coordinatesWritten,
                        }),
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

            // if didn't succeed in breaking it into xs, then use the component children as a displacement
            const contentDimensions =
                nonTupleContentDimensions(componentChildren);
            if (
                contentDimensions !== undefined &&
                !contentGivesACoordinate(coordinatesWritten, contentDimensions)
            ) {
                // `<vector x="3">5</vector>`
                diagnostics.push(
                    contentUnusedDiagnostic({
                        componentType: "vector",
                        reason: "coordinates",
                        written: coordinatesWritten,
                    }),
                );
            }
            return {
                success: true,
                newAttributes: {
                    displacement: {
                        type: "component",
                        name: "displacement",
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
                        attributeName: "displacement",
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

    static returnChildGroups() {
        let childGroups = super.returnChildGroups();

        childGroups.push(
            ...[
                {
                    group: "pointsAndVectors",
                    componentTypes: ["point", "vector"],
                },
            ],
        );

        return childGroups;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // Whether it holds only references that name nothing, as its
        // children or its `displacement` (`center="$nothing"`), which makes a shape
        // it gives a point to missing (`BaseComponent.missingWhenPointsMissing`,
        // VALUES-2.3), and makes the vector itself missing
        // (`BaseComponent.missingWhenContentNamesNothing`, #2544). Only
        // where it gives a coordinate `x`, `y` and `z` don't, as for a point
        // (VALUES-2.6).
        stateVariableDefinitions.contentNamesNothing =
            contentNamesNothingDefinition("displacement", {
                coordinateAttributes: COORDINATE_ATTRIBUTES,
                listAttributes: ["xs"],
            });

        // Whether a `head` or `tail` it uses is missing (#2596 item 3):
        // `<vector tail="$pl[$i]" head="(5,5)"/>` past the end of `pl`. A
        // `head` overridden by a `tail` and a displacement (`doenet-w0007`)
        // isn't used. It reads the points' own missingness, which reads
        // only what they hold, never what their references read, so a
        // vector whose `head` is a property of another (`head="$(v1.tail)"`)
        // makes no cycle.
        stateVariableDefinitions.endpointMissing = {
            returnDependencies: () => ({
                basedOnHead: {
                    dependencyType: "stateVariable",
                    variableName: "basedOnHead",
                },
                basedOnTail: {
                    dependencyType: "stateVariable",
                    variableName: "basedOnTail",
                },
                headAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "head",
                    variableNames: ["valueMissing"],
                    variablesOptional: true,
                },
                tailAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "tail",
                    variableNames: ["valueMissing"],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        endpointMissing:
                            (dependencyValues.basedOnHead &&
                                Boolean(
                                    dependencyValues.headAttr?.stateValues
                                        .valueMissing,
                                )) ||
                            (dependencyValues.basedOnTail &&
                                Boolean(
                                    dependencyValues.tailAttr?.stateValues
                                        .valueMissing,
                                )),
                    },
                };
            },
        };
        // So it is missing while one is (`valueMissing`, from
        // `BaseComponent.missingWhenContentNamesNothing`).
        const valueMissingDefinition = stateVariableDefinitions.valueMissing;
        stateVariableDefinitions.valueMissing = {
            ...valueMissingDefinition,
            returnDependencies: (args) => ({
                ...valueMissingDefinition.returnDependencies(args),
                endpointMissing: {
                    dependencyType: "stateVariable",
                    variableName: "endpointMissing",
                },
            }),
            definition(args) {
                const result = valueMissingDefinition.definition(args);
                if (args.dependencyValues.endpointMissing) {
                    result.setValue.valueMissing = true;
                }
                return result;
            },
        };

        Object.assign(
            stateVariableDefinitions,
            returnNumberDisplayStateVariableDefinitions(),
        );

        let styleDescriptionDefinitions =
            returnTextStyleDescriptionDefinitions();
        Object.assign(stateVariableDefinitions, styleDescriptionDefinitions);

        Object.assign(
            stateVariableDefinitions,
            returnGraphicalStyleDescriptionDefinitions({
                kind: "stroke",
                noun: "vector",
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

        stateVariableDefinitions.tailDraggable = {
            description:
                "Whether the vector's tail can be dragged independently.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            hasEssential: true,
            forRenderer: true,
            returnDependencies() {
                return {
                    tailDraggableAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "tailDraggable",
                        variableNames: ["value"],
                    },
                    draggable: {
                        dependencyType: "stateVariable",
                        variableName: "draggable",
                    },
                    ...listEntrySourceDependencies(
                        this.svComponent,
                        "tailDraggable",
                    ),
                };
            },
            definition({ dependencyValues }) {
                const fromListEntry = listEntrySourceValue(dependencyValues);
                if (dependencyValues.tailDraggableAttr) {
                    return {
                        setValue: {
                            tailDraggable:
                                dependencyValues.tailDraggableAttr.stateValues
                                    .value,
                        },
                    };
                } else if (typeof fromListEntry === "boolean") {
                    return { setValue: { tailDraggable: fromListEntry } };
                } else {
                    return {
                        useEssentialOrDefaultValue: {
                            tailDraggable: {
                                defaultValue: dependencyValues.draggable,
                            },
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.headDraggable = {
            description:
                "Whether the vector's head can be dragged independently.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            hasEssential: true,
            forRenderer: true,
            returnDependencies() {
                return {
                    headDraggableAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "headDraggable",
                        variableNames: ["value"],
                    },
                    draggable: {
                        dependencyType: "stateVariable",
                        variableName: "draggable",
                    },
                    ...listEntrySourceDependencies(
                        this.svComponent,
                        "headDraggable",
                    ),
                };
            },
            definition({ dependencyValues }) {
                const fromListEntry = listEntrySourceValue(dependencyValues);
                if (dependencyValues.headDraggableAttr) {
                    return {
                        setValue: {
                            headDraggable:
                                dependencyValues.headDraggableAttr.stateValues
                                    .value,
                        },
                    };
                } else if (typeof fromListEntry === "boolean") {
                    return { setValue: { headDraggable: fromListEntry } };
                } else {
                    return {
                        useEssentialOrDefaultValue: {
                            headDraggable: {
                                defaultValue: dependencyValues.draggable,
                            },
                        },
                    };
                }
            },
        };

        // displacementShadow will be null unless vector was created
        // via an adapter or copy prop or from serialized state with displacement value
        // In case of adapter or copy prop,
        // given the primaryStateVariableForDefinition static variable,
        // the definition of displacementShadow will be changed to be the value
        // that shadows the component adapted or copy
        stateVariableDefinitions.displacementShadow = {
            defaultValue: null,
            isLocation: true,
            hasEssential: true,
            essentialVarName: "displacement",
            set: convertValueToMathExpression,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    displacementShadow: true,
                },
            }),
            inverseDefinition: async function ({
                desiredStateVariableValues,
                stateValues,
            }) {
                // a value held, not shadowed, keeps its dimension (INTERACTION-1.6)
                const current = await stateValues.displacementShadow;
                const desired = coordinatesValueOf(
                    convertValueToMathExpression(
                        desiredStateVariableValues.displacementShadow,
                    ),
                );
                if (
                    current !== null &&
                    numCoordinatesOf(current) !== numCoordinatesOf(desired)
                ) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "displacementShadow",
                            value: desired,
                        },
                    ],
                };
            },
        };

        // headShadow will be null unless vector was created
        // from serialized state with head value
        stateVariableDefinitions.headShadow = {
            defaultValue: null,
            isLocation: true,
            hasEssential: true,
            essentialVarName: "head",
            set: convertValueToMathExpression,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    headShadow: true,
                },
            }),
            inverseDefinition: function ({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "headShadow",
                            value: convertValueToMathExpression(
                                desiredStateVariableValues.headShadow,
                            ),
                        },
                    ],
                };
            },
        };

        // tailShadow will be null unless vector was created
        // from serialized state with tail value
        stateVariableDefinitions.tailShadow = {
            defaultValue: null,
            isLocation: true,
            hasEssential: true,
            essentialVarName: "tail",
            set: convertValueToMathExpression,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    tailShadow: true,
                },
            }),
            inverseDefinition: function ({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "tailShadow",
                            value: convertValueToMathExpression(
                                desiredStateVariableValues.tailShadow,
                            ),
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.sourceOfDisplacement = {
            returnDependencies: () => ({
                xAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "x",
                },
                yAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "y",
                },
                zAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "z",
                },
                xsAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "xs",
                },
                displacementAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "displacement",
                },
                pointOrVectorChild: {
                    dependencyType: "child",
                    childGroups: ["pointsAndVectors"],
                },
            }),
            definition({ dependencyValues }) {
                // A written `displacement` or `xs` comes before the
                // content, as a point's `coords` and `xs` do (VALUES-2.6): the
                // content is unused then, with a warning at load (the
                // sugar's `doenet-w0202`). `x`, `y` and `z` come before any
                // of them, coordinate by coordinate (`displacement`); they
                // are the source only when there is no other.
                let sourceOfDisplacement = null;
                if (dependencyValues.displacementAttr !== null) {
                    sourceOfDisplacement = "displacementAttr";
                } else if (dependencyValues.xsAttr !== null) {
                    sourceOfDisplacement = "xsAttr";
                } else if (dependencyValues.pointOrVectorChild.length > 0) {
                    sourceOfDisplacement = "pointOrVectorChild";
                } else if (
                    dependencyValues.xAttr !== null ||
                    dependencyValues.yAttr !== null ||
                    dependencyValues.zAttr !== null
                ) {
                    sourceOfDisplacement = "componentAttrs";
                }

                return {
                    setValue: { sourceOfDisplacement },
                };
            },
        };

        // if a copy shadow, the basedOnX definitions will be overwritten
        // so we don't have to consider that case here

        stateVariableDefinitions.basedOnHead = {
            returnDependencies: () => ({
                headAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "head",
                },
                headShadow: {
                    dependencyType: "stateVariable",
                    variableName: "headShadow",
                },
                tailAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "tail",
                },
                sourceOfDisplacement: {
                    dependencyType: "stateVariable",
                    variableName: "sourceOfDisplacement",
                },
            }),
            definition: function ({ dependencyValues }) {
                if (
                    dependencyValues.tailAttr !== null &&
                    dependencyValues.sourceOfDisplacement !== null
                ) {
                    let diagnostics = [];
                    if (dependencyValues.headAttr !== null) {
                        // if overprescribed by specifying head, tail, and displacement
                        // we ignore head
                        diagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0007",
                                position:
                                    dependencyValues.headAttr.position ??
                                    undefined,
                            }),
                        );
                    }
                    return {
                        setValue: { basedOnHead: false },
                        checkForActualChange: { basedOnHead: true },
                        sendDiagnostics: diagnostics,
                    };
                }

                if (dependencyValues.headAttr !== null) {
                    return {
                        setValue: { basedOnHead: true },
                        checkForActualChange: { basedOnHead: true },
                    };
                }

                return {
                    setValue: {
                        basedOnHead: dependencyValues.headShadow !== null,
                    },
                    checkForActualChange: { basedOnHead: true },
                };
            },
        };

        stateVariableDefinitions.basedOnTail = {
            returnDependencies: () => ({
                tailAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "tail",
                },
                tailShadow: {
                    dependencyType: "stateVariable",
                    variableName: "tailShadow",
                },
            }),
            definition: function ({ dependencyValues }) {
                if (dependencyValues.tailAttr !== null) {
                    return {
                        setValue: { basedOnTail: true },
                        checkForActualChange: { basedOnTail: true },
                    };
                }

                return {
                    setValue: {
                        basedOnTail: dependencyValues.tailShadow !== null,
                    },
                    checkForActualChange: { basedOnTail: true },
                };
            },
        };

        stateVariableDefinitions.basedOnDisplacement = {
            returnDependencies: () => ({
                sourceOfDisplacement: {
                    dependencyType: "stateVariable",
                    variableName: "sourceOfDisplacement",
                },
                displacementShadow: {
                    dependencyType: "stateVariable",
                    variableName: "displacementShadow",
                },
            }),
            definition: function ({ dependencyValues }) {
                if (dependencyValues.sourceOfDisplacement !== null) {
                    return {
                        setValue: { basedOnDisplacement: true },
                        checkForActualChange: { basedOnDisplacement: true },
                    };
                }
                return {
                    setValue: {
                        basedOnDisplacement:
                            dependencyValues.displacementShadow !== null,
                    },
                    checkForActualChange: { basedOnDisplacement: true },
                };
            },
        };

        stateVariableDefinitions.numDimDisplacement = {
            stateVariablesDeterminingDependencies: [
                "basedOnDisplacement",
                "basedOnHead",
                "basedOnTail",
            ],
            returnDependencies({ stateValues }) {
                let dependencies = {
                    basedOnHead: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnHead",
                    },
                    basedOnTail: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnTail",
                    },
                    basedOnDisplacement: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnDisplacement",
                    },
                    sourceOfDisplacement: {
                        dependencyType: "stateVariable",
                        variableName: "sourceOfDisplacement",
                    },
                    displacementShadow: {
                        dependencyType: "stateVariable",
                        variableName: "displacementShadow",
                    },
                    displacementAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "displacement",
                        variableNames: ["value"],
                    },
                    pointOrVectorChild: {
                        dependencyType: "child",
                        childGroups: ["pointsAndVectors"],
                        variableNames: ["numDimensions"],
                    },
                    xAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "x",
                    },
                    yAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "y",
                    },
                    zAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "z",
                    },
                    xsAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "xs",
                        variableNames: ["numComponents"],
                    },
                    // what the content gives is judged as its value is (VALUES-2.6, `contentDiagnosticsFromValue`): an info
                    // when it can change, a warning when the DoenetML
                    // decides it (DIAGNOSTICS-2.2)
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
                        attributeNames: ["displacement"],
                    },
                    // a copy, linked or not (`copy="$v"`), shows its
                    // source's content, which the source reports
                    shadowSource: {
                        dependencyType: "shadowSource",
                    },
                    unlinkedCopySource: {
                        dependencyType: "unlinkedCopySource",
                    },
                    // an entry written in a list (`<vectorList>`)
                    entryOfList: {
                        dependencyType: "doenetAttribute",
                        attributeName: "entryOfList",
                    },
                    // an attribute of another component (`<ray endpoint="[3,4]">`)
                    isAttributeChildFor: {
                        dependencyType: "doenetAttribute",
                        attributeName: "isAttributeChildFor",
                    },
                };

                if (!stateValues.basedOnDisplacement) {
                    if (stateValues.basedOnHead) {
                        dependencies.numDimHead = {
                            dependencyType: "stateVariable",
                            variableName: "numDimHead",
                        };
                    }
                    if (stateValues.basedOnTail) {
                        dependencies.numDimTail = {
                            dependencyType: "stateVariable",
                            variableName: "numDimTail",
                        };
                    }
                }
                return dependencies;
            },
            definition: function ({ dependencyValues }) {
                let numDimDisplacement;
                let conditionDiagnostics = [];

                if (dependencyValues.basedOnDisplacement) {
                    switch (dependencyValues.sourceOfDisplacement) {
                        case "pointOrVectorChild":
                            numDimDisplacement =
                                dependencyValues.pointOrVectorChild[0]
                                    .stateValues.numDimensions;
                            break;
                        case "displacementAttr":
                            let displacementValue =
                                dependencyValues.displacementAttr.stateValues.value
                                    .expand()
                                    .simplify();
                            conditionDiagnostics = contentDiagnosticsFromValue({
                                componentType: "vector",
                                value: displacementValue,
                                written: [
                                    dependencyValues.xAttr !== null,
                                    dependencyValues.yAttr !== null,
                                    dependencyValues.zAttr !== null,
                                ],
                                sizeFromValue:
                                    dependencyValues.contentSizeFromValue,
                                isCopy:
                                    dependencyValues.shadowSource !== null ||
                                    dependencyValues.unlinkedCopySource != null,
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
                            });
                            let displacementTree1 = displacementValue.tree;
                            if (
                                Array.isArray(displacementTree1) &&
                                vectorOperators.includes(displacementTree1[0])
                            ) {
                                numDimDisplacement =
                                    displacementTree1.length - 1;
                            } else {
                                numDimDisplacement = 1;
                            }
                            break;
                        case "xsAttr":
                            numDimDisplacement =
                                dependencyValues.xsAttr.stateValues
                                    .numComponents;
                            break;
                        case "componentAttrs":
                            // `x`, `y` or `z` alone give at least two
                            // coordinates, the others 0, as for a point:
                            // `<vector x="3"/>` is `(3, 0)` (VALUES-2.6, #2778)
                            numDimDisplacement =
                                dependencyValues.zAttr !== null ? 3 : 2;
                            break;
                        default:
                            // since based on displacement and no source of displacement
                            // we must have a displacement shadow
                            let displacementTree2 =
                                dependencyValues.displacementShadow
                                    .tuples_to_vectors()
                                    .expand()
                                    .simplify().tree;
                            if (
                                Array.isArray(displacementTree2) &&
                                vectorOperators.includes(displacementTree2[0])
                            ) {
                                numDimDisplacement =
                                    displacementTree2.length - 1;
                            } else {
                                numDimDisplacement = 1;
                            }
                    }
                    if (
                        dependencyValues.sourceOfDisplacement !==
                        "componentAttrs"
                    ) {
                        // `x`, `y` and `z` come first, coordinate by
                        // coordinate (VALUES-2.6), so `z` makes it 3D, and
                        // `y` 2D, as for a point
                        if (dependencyValues.zAttr !== null) {
                            numDimDisplacement = Math.max(
                                numDimDisplacement,
                                3,
                            );
                        } else if (dependencyValues.yAttr !== null) {
                            numDimDisplacement = Math.max(
                                numDimDisplacement,
                                2,
                            );
                        }
                    }
                } else {
                    if (dependencyValues.basedOnHead) {
                        if (dependencyValues.basedOnTail) {
                            if (
                                dependencyValues.numDimHead ===
                                dependencyValues.numDimTail
                            ) {
                                numDimDisplacement =
                                    dependencyValues.numDimHead;
                            } else {
                                numDimDisplacement = NaN;
                            }
                        } else {
                            numDimDisplacement = dependencyValues.numDimHead;
                        }
                    } else if (dependencyValues.basedOnTail) {
                        numDimDisplacement = dependencyValues.numDimTail;
                    } else {
                        numDimDisplacement = 2;
                    }
                }

                return {
                    setValue: { numDimDisplacement },
                    checkForActualChange: { numDimDisplacement: true },
                    conditionDiagnostics,
                };
            },
        };

        stateVariableDefinitions.numDimHead = {
            stateVariablesDeterminingDependencies: [
                "basedOnDisplacement",
                "basedOnHead",
                "basedOnTail",
            ],
            returnDependencies({ stateValues }) {
                let dependencies = {
                    basedOnHead: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnHead",
                    },
                    basedOnTail: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnTail",
                    },
                    basedOnDisplacement: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnDisplacement",
                    },
                    headShadow: {
                        dependencyType: "stateVariable",
                        variableName: "headShadow",
                    },
                    headAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "head",
                        variableNames: ["numDimensions"],
                    },
                };

                if (!stateValues.basedOnHead) {
                    if (stateValues.basedOnTail) {
                        dependencies.numDimTail = {
                            dependencyType: "stateVariable",
                            variableName: "numDimTail",
                        };
                    }
                    if (stateValues.basedOnDisplacement) {
                        dependencies.numDimDisplacement = {
                            dependencyType: "stateVariable",
                            variableName: "numDimDisplacement",
                        };
                    }
                }
                return dependencies;
            },
            definition: function ({ dependencyValues }) {
                let numDimHead;

                if (dependencyValues.basedOnHead) {
                    if (dependencyValues.headAttr !== null) {
                        numDimHead =
                            dependencyValues.headAttr.stateValues.numDimensions;
                    } else if (dependencyValues.headShadow) {
                        let headTree = dependencyValues.headShadow.tree;
                        if (
                            Array.isArray(headTree) &&
                            vectorOperators.includes(headTree[0])
                        ) {
                            numDimHead = headTree.length - 1;
                        } else {
                            numDimHead = 2;
                        }
                    }
                } else {
                    if (dependencyValues.basedOnDisplacement) {
                        if (dependencyValues.basedOnTail) {
                            if (
                                dependencyValues.numDimDisplacement ===
                                dependencyValues.numDimTail
                            ) {
                                numDimHead =
                                    dependencyValues.numDimDisplacement;
                            } else {
                                numDimHead = NaN;
                            }
                        } else {
                            numDimHead = dependencyValues.numDimDisplacement;
                        }
                    } else if (dependencyValues.basedOnTail) {
                        numDimHead = dependencyValues.numDimTail;
                    } else {
                        numDimHead = 2;
                    }
                }

                return {
                    setValue: { numDimHead },
                    checkForActualChange: { numDimHead: true },
                };
            },
        };

        stateVariableDefinitions.numDimTail = {
            stateVariablesDeterminingDependencies: [
                "basedOnDisplacement",
                "basedOnHead",
                "basedOnTail",
            ],
            returnDependencies({ stateValues }) {
                let dependencies = {
                    basedOnHead: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnHead",
                    },
                    basedOnTail: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnTail",
                    },
                    basedOnDisplacement: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnDisplacement",
                    },
                    tailShadow: {
                        dependencyType: "stateVariable",
                        variableName: "tailShadow",
                    },
                    tailAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "tail",
                        variableNames: ["numDimensions"],
                    },
                };

                if (!stateValues.basedOnTail) {
                    if (stateValues.basedOnHead) {
                        dependencies.numDimHead = {
                            dependencyType: "stateVariable",
                            variableName: "numDimHead",
                        };
                    }
                    if (stateValues.basedOnDisplacement) {
                        dependencies.numDimDisplacement = {
                            dependencyType: "stateVariable",
                            variableName: "numDimDisplacement",
                        };
                    }
                }
                return dependencies;
            },
            definition: function ({ dependencyValues }) {
                let numDimTail;

                if (dependencyValues.basedOnTail) {
                    if (dependencyValues.tailAttr !== null) {
                        numDimTail =
                            dependencyValues.tailAttr.stateValues.numDimensions;
                    } else if (dependencyValues.tailShadow) {
                        let tailTree = dependencyValues.tailShadow.tree;
                        if (
                            Array.isArray(tailTree) &&
                            vectorOperators.includes(tailTree[0])
                        ) {
                            numDimTail = tailTree.length - 1;
                        } else {
                            numDimTail = 2;
                        }
                    }
                } else {
                    if (dependencyValues.basedOnDisplacement) {
                        if (dependencyValues.basedOnHead) {
                            if (
                                dependencyValues.numDimDisplacement ===
                                dependencyValues.numDimHead
                            ) {
                                numDimTail =
                                    dependencyValues.numDimDisplacement;
                            } else {
                                numDimTail = NaN;
                            }
                        } else {
                            numDimTail = dependencyValues.numDimDisplacement;
                        }
                    } else if (dependencyValues.basedOnHead) {
                        numDimTail = dependencyValues.numDimHead;
                    } else {
                        numDimTail = 2;
                    }
                }

                return {
                    setValue: { numDimTail },
                    checkForActualChange: { numDimTail: true },
                };
            },
        };

        // whether `displacement` (or the content, which the sugar puts
        // there), as written, isn't coordinates (an array, set or interval,
        // `notCoordinatesKind`), so its coordinate is blank and the vector
        // reports `doenet-i0053`: no `doenet-w0008` (this vector's) or
        // `doenet-w0006` (a ray whose `direction` it is) for the count it
        // gives, one cause giving one diagnostic (DIAGNOSTICS-2.4, #2778)
        stateVariableDefinitions.coordsAreNotCoordinates = {
            returnDependencies: () => ({
                displacementAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "displacement",
                    variableNames: ["value"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        coordsAreNotCoordinates:
                            dependencyValues.displacementAttr !== null &&
                            isNotCoordinates(
                                dependencyValues.displacementAttr.stateValues.value
                                    .expand()
                                    .simplify(),
                            ),
                    },
                };
            },
        };

        stateVariableDefinitions.numDimensions = {
            description: "Number of dimensions of the vector.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                basedOnHead: {
                    dependencyType: "stateVariable",
                    variableName: "basedOnHead",
                },
                basedOnTail: {
                    dependencyType: "stateVariable",
                    variableName: "basedOnTail",
                },
                basedOnDisplacement: {
                    dependencyType: "stateVariable",
                    variableName: "basedOnDisplacement",
                },
                numDimDisplacement: {
                    dependencyType: "stateVariable",
                    variableName: "numDimDisplacement",
                },
                numDimHead: {
                    dependencyType: "stateVariable",
                    variableName: "numDimHead",
                },
                numDimTail: {
                    dependencyType: "stateVariable",
                    variableName: "numDimTail",
                },
                // whether the displacement, head and tail are written in the
                // DoenetML, so dimensions that don't match are a warning, or
                // come from values that can change, so they are an info
                // (DIAGNOSTICS-2.2); a label is none of them
                decidedByDoenetML: {
                    dependencyType: "decidedByDoenetML",
                    attributeNames: [
                        "displacement",
                        "xs",
                        "x",
                        "y",
                        "z",
                        "head",
                        "tail",
                    ],
                    childGroups: ["pointsAndVectors"],
                },
                // a missing vector, made from a head or tail that is
                // missing, has no dimensions to disagree (#2596): the
                // point's are those of its blank
                valueMissing: {
                    dependencyType: "stateVariable",
                    variableName: "valueMissing",
                },
                // what gives the displacement, as written, which the
                // message names
                sourceOfDisplacement: {
                    dependencyType: "stateVariable",
                    variableName: "sourceOfDisplacement",
                },
                contentIn: {
                    dependencyType: "stateVariable",
                    variableName: "contentIn",
                },
                xAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "x",
                },
                yAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "y",
                },
                zAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "z",
                },
                // a `head`, `tail` or `displacement` that isn't coordinates
                // (an array, `[1,2]`) already reports `doenet-i0053`, which
                // explains the count it gives: one cause, one diagnostic
                // (DIAGNOSTICS-2.4, #2778)
                headAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "head",
                    variableNames: ["coordsAreNotCoordinates"],
                },
                tailAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "tail",
                    variableNames: ["coordsAreNotCoordinates"],
                },
                coordsAreNotCoordinates: {
                    dependencyType: "stateVariable",
                    variableName: "coordsAreNotCoordinates",
                },
                // a copy, linked or not (`copy="$v"`), of a vector whose
                // pieces disagree: the source reports it (DIAGNOSTICS-2.4,
                // `copyOfMismatch`)
                shadowSource: {
                    dependencyType: "shadowSource",
                    variableNames: ["numDimensions"],
                },
                unlinkedCopySource: {
                    dependencyType: "unlinkedCopySource",
                    variableNames: ["numDimensions"],
                },
            }),
            definition: function ({ dependencyValues }) {
                // console.log(`numDimensions definition`)
                // console.log(dependencyValues)

                // no `doenet-w0008` when what disagrees is explained by its
                // own diagnostic, or this vector is a copy of one that
                // reports it
                const mismatchReported =
                    !copyOfMismatch(dependencyValues) &&
                    !dependencyValues.headAttr?.stateValues
                        .coordsAreNotCoordinates &&
                    !dependencyValues.tailAttr?.stateValues
                        .coordsAreNotCoordinates &&
                    !(
                        dependencyValues.sourceOfDisplacement ===
                            "displacementAttr" &&
                        dependencyValues.coordsAreNotCoordinates
                    );

                // `doenet-w0008`: two of what gives the vector its value
                // have different numbers of coordinates. It names each as
                // written (DIAGNOSTICS-2.3), and says what to write: with `x` alone
                // beside a `head` of two, `y` (#2737)
                const mismatch = (first, firstCount, second, secondCount) => {
                    // `x`; `x` and `z`; `x`, `y` and `z`
                    const listOf = (names) =>
                        names.length > 1
                            ? `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`
                            : names.join("");
                    let firstName = first;
                    // how many attributes `firstName` names, for the verb
                    let firstNames = 1;
                    let add = "none";
                    // unless `none`, the coordinate attributes to remove:
                    // they give at least 2 coordinates, so a `head` or
                    // `tail` of one can't be met by writing another (`x`
                    // beside a `head` of 1)
                    let remove = "none";
                    if (first === "displacement") {
                        const written = COORDINATE_ATTRIBUTES.filter(
                            (name) => dependencyValues[`${name}Attr`] !== null,
                        );
                        switch (dependencyValues.sourceOfDisplacement) {
                            case "componentAttrs":
                                firstName = listOf(
                                    written.map((name) => `\`${name}\``),
                                );
                                firstNames = written.length;
                                if (
                                    firstCount < secondCount &&
                                    secondCount <= 3
                                ) {
                                    // the coordinates past those `x`,
                                    // `y` and `z` give: with `y` alone, `z`
                                    // (its `x` is already 0)
                                    add = listOf(
                                        COORDINATE_ATTRIBUTES.slice(
                                            firstCount,
                                            secondCount,
                                        )
                                            .filter(
                                                (name) =>
                                                    !written.includes(name),
                                            )
                                            .map((name) => `\`${name}\``),
                                    );
                                } else if (secondCount < 2) {
                                    remove = firstName;
                                }
                                break;
                            case "displacementAttr":
                                firstName =
                                    dependencyValues.contentIn ===
                                    "displacement"
                                        ? "content"
                                        : "`displacement`";
                                break;
                            case "xsAttr":
                                firstName =
                                    dependencyValues.contentIn === "xs"
                                        ? "content"
                                        : "`xs`";
                                break;
                            case "pointOrVectorChild":
                                firstName = "content";
                                break;
                        }
                    } else {
                        firstName = `\`${first}\``;
                    }
                    return codedDiagnostic({
                        type: levelFromSource(
                            dependencyValues.decidedByDoenetML,
                        ),
                        code: "doenet-w0008",
                        args: {
                            first: firstName,
                            firstNames,
                            firstCount,
                            second,
                            secondCount,
                            add,
                            remove,
                        },
                    });
                };

                if (dependencyValues.valueMissing) {
                    return {
                        setValue: { numDimensions: NaN },
                        checkForActualChange: { numDimensions: true },
                    };
                }

                let numDimensions;
                if (dependencyValues.basedOnDisplacement) {
                    if (dependencyValues.basedOnTail) {
                        // ignore head if have both displacement and tail
                        if (
                            dependencyValues.numDimDisplacement !==
                            dependencyValues.numDimTail
                        ) {
                            let warning = mismatch(
                                "displacement",
                                dependencyValues.numDimDisplacement,
                                "tail",
                                dependencyValues.numDimTail,
                            );
                            return {
                                setValue: { numDimensions: NaN },
                                conditionDiagnostics: mismatchReported
                                    ? [warning]
                                    : [],
                            };
                        }
                    } else if (dependencyValues.basedOnHead) {
                        if (
                            dependencyValues.numDimDisplacement !==
                            dependencyValues.numDimHead
                        ) {
                            let warning = mismatch(
                                "displacement",
                                dependencyValues.numDimDisplacement,
                                "head",
                                dependencyValues.numDimHead,
                            );
                            return {
                                setValue: { numDimensions: NaN },
                                conditionDiagnostics: mismatchReported
                                    ? [warning]
                                    : [],
                            };
                        }
                    }
                    numDimensions = dependencyValues.numDimDisplacement;
                } else if (dependencyValues.basedOnTail) {
                    if (dependencyValues.basedOnHead) {
                        if (
                            dependencyValues.numDimTail !==
                            dependencyValues.numDimHead
                        ) {
                            let warning = mismatch(
                                "tail",
                                dependencyValues.numDimTail,
                                "head",
                                dependencyValues.numDimHead,
                            );
                            return {
                                setValue: { numDimensions: NaN },
                                conditionDiagnostics: mismatchReported
                                    ? [warning]
                                    : [],
                            };
                        }
                    }
                    numDimensions = dependencyValues.numDimTail;
                } else if (dependencyValues.basedOnHead) {
                    numDimensions = dependencyValues.numDimHead;
                } else {
                    numDimensions = 2;
                }

                return {
                    setValue: { numDimensions },
                    checkForActualChange: { numDimensions: true },
                };
            },
        };

        // allowed possibilities for specified properties
        // nothing (tail set to zero, displacement/xs set to (1,0s), head set to tail+displacement/xs)
        // head (tail set to zero, displacement/xs set to head-tail)
        // tail (displacement/xs set to (1,0s), head set to tail+displacement/xs)
        // displacement/xs (tail set to zero, head set to tail+displacement)
        // head and tail (displacement/xs set to head-tail)
        // head and displacement/xs (tail set to head-displacement)
        // tail and displacement/xs (head set to tail+displacement)
        // If head, tail, and displacement/xs supplied, ignore head

        stateVariableDefinitions.displacement = {
            public: true,
            description: "The displacement (head − tail) of the vector.",
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                attributesToShadow: ["displayWithAngleBrackets"],
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === "x") {
                        return [];
                    } else {
                        // entire array
                        // wrap by both <vector> and <xs>
                        return [
                            [
                                "vector",
                                {
                                    componentType: "mathList",
                                    isAttributeNamed: "xs",
                                },
                            ],
                        ];
                    }
                },
            },
            isArray: true,
            indexAliases: [["x", "y", "z"]],
            entryPrefixes: ["x"],
            hasEssential: true,
            essentialVarName: "displacement2", // since "displacement" used for displacementShadow
            set: convertValueToMathExpression,
            stateVariablesDeterminingDependencies: [
                "basedOnDisplacement",
                "basedOnHead",
                "sourceOfDisplacement",
            ],
            returnArraySizeDependencies: () => ({
                numDimDisplacement: {
                    dependencyType: "stateVariable",
                    variableName: "numDimDisplacement",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numDimDisplacement];
            },
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                let globalDependencies = {
                    basedOnHead: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnHead",
                    },
                    basedOnTail: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnTail",
                    },
                    basedOnDisplacement: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnDisplacement",
                    },
                    displacementShadow: {
                        dependencyType: "stateVariable",
                        variableName: "displacementShadow",
                    },
                    displacementAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "displacement",
                        variableNames: ["value"],
                    },
                    sourceOfDisplacement: {
                        dependencyType: "stateVariable",
                        variableName: "sourceOfDisplacement",
                    },
                };

                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        xsAttr: {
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
                        dependenciesByKey[arrayKey].componentAttr = {
                            dependencyType: "attributeComponent",
                            attributeName: "x",
                            variableNames: ["value"],
                        };
                    } else if (arrayKey === "1") {
                        dependenciesByKey[arrayKey].componentAttr = {
                            dependencyType: "attributeComponent",
                            attributeName: "y",
                            variableNames: ["value"],
                        };
                    } else if (arrayKey === "2") {
                        dependenciesByKey[arrayKey].componentAttr = {
                            dependencyType: "attributeComponent",
                            attributeName: "z",
                            variableNames: ["value"],
                        };
                    }

                    if (
                        !stateValues.basedOnDisplacement &&
                        stateValues.basedOnHead
                    ) {
                        // if not based on displacement and based on head,
                        // will always use head and tail values
                        // even if not based on tail,
                        // as tail will be made essential (with default of zero)
                        dependenciesByKey[arrayKey].tailX = {
                            dependencyType: "stateVariable",
                            variableName: "tailX" + varEnding,
                        };
                        dependenciesByKey[arrayKey].headX = {
                            dependencyType: "stateVariable",
                            variableName: "headX" + varEnding,
                        };
                    }
                }

                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey: function ({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
            }) {
                // console.log('array definition of vector displacement', componentIdx)
                // console.log(globalDependencyValues, dependencyValuesByKey, arrayKeys)

                let displacement = {};
                let essentialDisplacement = {};

                let prescribedDisplacement;
                if (globalDependencyValues.basedOnDisplacement) {
                    if (
                        globalDependencyValues.sourceOfDisplacement ===
                        "displacementAttr"
                    ) {
                        prescribedDisplacement =
                            globalDependencyValues.displacementAttr.stateValues
                                .value;
                    } else if (
                        globalDependencyValues.sourceOfDisplacement === null
                    ) {
                        prescribedDisplacement =
                            globalDependencyValues.displacementShadow.tuples_to_vectors();
                    }
                }

                if (prescribedDisplacement) {
                    prescribedDisplacement = prescribedDisplacement
                        .expand()
                        .simplify();
                    let displacementTree = prescribedDisplacement.tree;
                    if (
                        Array.isArray(displacementTree) &&
                        vectorOperators.includes(displacementTree[0])
                    ) {
                        for (let arrayKey of arrayKeys) {
                            let ind = Number(arrayKey);
                            if (ind >= 0 || ind < displacementTree.length - 1) {
                                if (displacementTree[ind + 1] === undefined) {
                                    displacement[arrayKey] =
                                        me.fromAst("\uff3f");
                                } else {
                                    displacement[arrayKey] =
                                        prescribedDisplacement.get_component(
                                            ind,
                                        );
                                }
                            }
                        }
                    } else if (arrayKeys.includes("0")) {
                        // an array, set or interval (`[5, 6]`, `{5, 6}`) isn't coordinates: the one it
                        // gives is blank, with `doenet-i0053` (#2737)
                        displacement[0] =
                            globalDependencyValues.sourceOfDisplacement ===
                                "displacementAttr" &&
                            isNotCoordinates(prescribedDisplacement)
                                ? me.fromAst("\uff3f")
                                : prescribedDisplacement;
                    }
                } else {
                    for (let arrayKey of arrayKeys) {
                        let varEnding = Number(arrayKey) + 1;

                        if (globalDependencyValues.basedOnDisplacement) {
                            switch (
                                globalDependencyValues.sourceOfDisplacement
                            ) {
                                case "pointOrVectorChild":
                                    displacement[arrayKey] =
                                        dependencyValuesByKey[
                                            arrayKey
                                        ].pointOrVectorChild[0].stateValues[
                                            "x" + varEnding
                                        ];
                                    break;
                                case "xsAttr":
                                    // undefined past its entries, for a
                                    // coordinate `y` or `z` adds
                                    displacement[arrayKey] =
                                        dependencyValuesByKey[
                                            arrayKey
                                        ].xsAttr.stateValues[
                                            "math" + varEnding
                                        ]?.simplify();
                                    break;
                                case "componentAttrs":
                                    let componentAttr =
                                        dependencyValuesByKey[arrayKey]
                                            .componentAttr;
                                    if (componentAttr === null) {
                                        // based on component attributes, but don't have
                                        // this particular one specified
                                        essentialDisplacement[arrayKey] = {
                                            defaultValue: me.fromAst(0),
                                        };
                                    } else {
                                        displacement[arrayKey] =
                                            componentAttr.stateValues.value.simplify();
                                    }
                                    break;
                            }
                        } else if (globalDependencyValues.basedOnHead) {
                            // basedOnDisplacement is false and based on head
                            // calculate displacement from head and tail;
                            // a blank coordinate of either (`head="[3,4]"`,
                            // an array, #2778) gives a blank, not `＿ - 0`
                            const { headX, tailX } =
                                dependencyValuesByKey[arrayKey];
                            displacement[arrayKey] =
                                headX.tree === "\uff3f" ||
                                tailX.tree === "\uff3f"
                                    ? me.fromAst("\uff3f")
                                    : headX.subtract(tailX).simplify();
                        } else {
                            // not based on displacement or head, use essential value
                            essentialDisplacement[arrayKey] = {
                                defaultValue: me.fromAst(
                                    arrayKey === "0" ? 1 : 0,
                                ),
                            };
                        }
                    }
                }

                if (
                    globalDependencyValues.basedOnDisplacement &&
                    globalDependencyValues.sourceOfDisplacement !==
                        "componentAttrs"
                ) {
                    // `x`, `y` and `z` come before `displacement`, `xs` and
                    // the content, coordinate by coordinate (VALUES-2.6)
                    for (let arrayKey of arrayKeys) {
                        let componentAttr =
                            dependencyValuesByKey[arrayKey].componentAttr;
                        if (componentAttr) {
                            displacement[arrayKey] =
                                componentAttr.stateValues.value.simplify();
                            delete essentialDisplacement[arrayKey];
                        } else if (displacement[arrayKey] === undefined) {
                            // a coordinate `z` or `y` adds past those of the
                            // source
                            delete displacement[arrayKey];
                            essentialDisplacement[arrayKey] = {
                                defaultValue: me.fromAst(0),
                            };
                        }
                    }
                }

                let result = {};

                if (Object.keys(displacement).length > 0) {
                    result.setValue = { displacement };
                }
                if (Object.keys(essentialDisplacement).length > 0) {
                    result.useEssentialOrDefaultValue = {
                        displacement: essentialDisplacement,
                    };
                }

                return result;
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                arraySize,
            }) {
                // console.log(`inverse array definition of displacement`)
                // console.log(JSON.parse(JSON.stringify(desiredStateVariableValues)))
                // console.log(JSON.parse(JSON.stringify(globalDependencyValues)))
                // console.log(JSON.parse(JSON.stringify(dependencyValuesByKey)))

                let instructions = [];

                // A coordinate no instruction set is left as it is: a write
                // through a copy of this vector of only some coordinates
                // (`<vector x="3">$v</vector>`, whose `x` takes the first)
                // marks the others unspecified (`markUnspecifiedComponents`)
                let desiredGiven = {};
                for (let arrayKey in desiredStateVariableValues.displacement) {
                    let desiredValue =
                        desiredStateVariableValues.displacement[arrayKey];
                    if (!isUnspecifiedComponentValue(desiredValue)) {
                        desiredGiven[arrayKey] = desiredValue;
                    }
                }

                // `x`, `y` and `z` come first, coordinate by coordinate
                // (VALUES-2.6), so a coordinate one gives is written to it,
                // and the others to the source
                let desiredDisplacement = desiredGiven;
                if (
                    globalDependencyValues.basedOnDisplacement &&
                    globalDependencyValues.sourceOfDisplacement !==
                        "componentAttrs"
                ) {
                    desiredDisplacement = {};
                    // the first coordinate lands last, and wins when two
                    // reach one value (INTERACTION-2.4)
                    for (let arrayKey of arrayKeysInFirstWriteOrder(
                        desiredGiven,
                    )) {
                        let desiredValue = desiredGiven[arrayKey];
                        if (dependencyValuesByKey[arrayKey]?.componentAttr) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey]
                                        .componentAttr,
                                desiredValue,
                                variableIndex: 0,
                            });
                        } else {
                            desiredDisplacement[arrayKey] = desiredValue;
                        }
                    }
                    if (Object.keys(desiredDisplacement).length === 0) {
                        return { success: true, instructions };
                    }
                }

                if (globalDependencyValues.basedOnDisplacement) {
                    if (
                        globalDependencyValues.sourceOfDisplacement ===
                        "displacementAttr"
                    ) {
                        // The source is written only the coordinates it
                        // gives: those past them, which a written `z` or `y`
                        // adds (`<vector z="7">$Q</vector>` of a 2D `Q`),
                        // are the vector's own, as the definition reads
                        // them, so a drag never asks `Q` for another
                        // dimension (INTERACTION-1.6), as for a point
                        // (`Point.unconstrainedXs`)
                        const sourceValue =
                            globalDependencyValues.displacementAttr.stateValues.value
                                .expand()
                                .simplify();
                        // a source that isn't coordinates (an array,
                        // `<vector>$arr</vector>` of `[5,6]`) gives a blank
                        // coordinate, which takes no write (INTERACTION-1.1, #2778)
                        const numSourceCoords = numCoordinatesOf(sourceValue);
                        if (isNotCoordinates(sourceValue)) {
                            for (let arrayKey in desiredDisplacement) {
                                if (Number(arrayKey) < numSourceCoords) {
                                    delete desiredDisplacement[arrayKey];
                                }
                            }
                            if (Object.keys(desiredDisplacement).length === 0) {
                                return instructions.length > 0
                                    ? { success: true, instructions }
                                    : { success: false };
                            }
                        }
                        for (let arrayKey in desiredDisplacement) {
                            if (Number(arrayKey) >= numSourceCoords) {
                                instructions.push({
                                    setEssentialValue: "displacement",
                                    value: {
                                        [arrayKey]:
                                            convertValueToMathExpression(
                                                desiredDisplacement[arrayKey],
                                            ),
                                    },
                                });
                            }
                        }
                        if (numSourceCoords > 1) {
                            let desiredVector = ["vector"];
                            for (let arrayKey in desiredDisplacement) {
                                if (Number(arrayKey) < numSourceCoords) {
                                    desiredVector[Number(arrayKey) + 1] =
                                        desiredDisplacement[arrayKey].tree;
                                }
                            }
                            desiredVector.length = numSourceCoords + 1;
                            instructions.push({
                                setDependency: "displacementAttr",
                                desiredValue: me.fromAst(
                                    markUnspecifiedComponents(desiredVector),
                                ),
                                variableIndex: 0,
                            });
                        } else if ("0" in desiredDisplacement) {
                            instructions.push({
                                setDependency: "displacementAttr",
                                desiredValue: desiredDisplacement[0],
                                variableIndex: 0,
                            });
                        }
                        return {
                            success: true,
                            instructions,
                        };
                    } else if (
                        globalDependencyValues.sourceOfDisplacement === null
                    ) {
                        // a math adapted to this vector that isn't
                        // coordinates (`$m` of `[3,4]` in a
                        // `<vectorList>`) is blank in the list, and takes
                        // no write (INTERACTION-1.1, #2778)
                        const shadow =
                            globalDependencyValues.displacementShadow;
                        if (
                            shadow &&
                            isNotCoordinates(
                                convertValueToMathExpression(shadow)
                                    .expand()
                                    .simplify(),
                            )
                        ) {
                            return { success: false };
                        }
                        if (arraySize[0] > 1) {
                            let desiredVector = ["vector"];
                            for (let arrayKey in desiredDisplacement) {
                                desiredVector[Number(arrayKey) + 1] =
                                    desiredDisplacement[arrayKey].tree;
                            }
                            desiredVector.length = arraySize[0] + 1;
                            instructions.push({
                                setDependency: "displacementShadow",
                                desiredValue: me.fromAst(
                                    markUnspecifiedComponents(desiredVector),
                                ),
                            });
                        } else if (
                            arraySize[0] === 1 &&
                            "0" in desiredDisplacement
                        ) {
                            instructions.push({
                                setDependency: "displacementShadow",
                                desiredValue: desiredDisplacement[0],
                            });
                        }
                        return {
                            success: true,
                            instructions,
                        };
                    }
                }

                // the first coordinate lands last, and wins when two reach
                // one value (`<vector>($x, $x+1)</vector>`, INTERACTION-2.4),
                // as a point's do
                for (let arrayKey of arrayKeysInFirstWriteOrder(
                    desiredDisplacement,
                )) {
                    let varEnding = Number(arrayKey) + 1;
                    let pastSource =
                        (globalDependencyValues.sourceOfDisplacement ===
                            "xsAttr" &&
                            dependencyValuesByKey[arrayKey].xsAttr?.stateValues[
                                "math" + varEnding
                            ] === undefined) ||
                        (globalDependencyValues.sourceOfDisplacement ===
                            "pointOrVectorChild" &&
                            dependencyValuesByKey[arrayKey]
                                .pointOrVectorChild[0]?.stateValues[
                                "x" + varEnding
                            ] === undefined);
                    if (
                        globalDependencyValues.basedOnDisplacement &&
                        pastSource
                    ) {
                        // a coordinate `y` or `z` adds past those of `xs` or
                        // the child (`<vector z="5" xs="1 2"/>`) holds its own
                        instructions.push({
                            setEssentialValue: "displacement",
                            value: {
                                [arrayKey]: convertValueToMathExpression(
                                    desiredDisplacement[arrayKey],
                                ),
                            },
                        });
                    } else if (globalDependencyValues.basedOnDisplacement) {
                        switch (globalDependencyValues.sourceOfDisplacement) {
                            case "pointOrVectorChild":
                                instructions.push({
                                    setDependency:
                                        dependencyNamesByKey[arrayKey]
                                            .pointOrVectorChild,
                                    desiredValue: desiredDisplacement[arrayKey],
                                    childIndex: 0,
                                    variableIndex: 0,
                                });
                                break;
                            case "xsAttr":
                                instructions.push({
                                    setDependency:
                                        dependencyNamesByKey[arrayKey].xsAttr,
                                    desiredValue: desiredDisplacement[arrayKey],
                                    variableIndex: 0,
                                });
                                break;
                            case "componentAttrs":
                                let componentAttr =
                                    dependencyValuesByKey[arrayKey]
                                        .componentAttr;
                                if (componentAttr === null) {
                                    // based on component attributes, but don't have
                                    // this particular one specified
                                    instructions.push({
                                        setEssentialValue: "displacement",
                                        value: {
                                            [arrayKey]:
                                                convertValueToMathExpression(
                                                    desiredStateVariableValues
                                                        .displacement[arrayKey],
                                                ),
                                        },
                                    });
                                } else {
                                    instructions.push({
                                        setDependency:
                                            dependencyNamesByKey[arrayKey]
                                                .componentAttr,
                                        desiredValue:
                                            desiredStateVariableValues
                                                .displacement[arrayKey],
                                        variableIndex: 0,
                                    });
                                }
                                break;
                        }
                    } else if (globalDependencyValues.basedOnHead) {
                        // basedOnDisplacement is false and based on head
                        // set head to be sum of tail and desired displacement
                        instructions.push({
                            setDependency: dependencyNamesByKey[arrayKey].headX,
                            desiredValue: dependencyValuesByKey[arrayKey].tailX
                                .add(desiredDisplacement[arrayKey])
                                .simplify(),
                        });
                    } else {
                        // not based on displacement or head
                        // set essential value

                        instructions.push({
                            setEssentialValue: "displacement",
                            value: {
                                [arrayKey]: convertValueToMathExpression(
                                    desiredDisplacement[arrayKey],
                                ),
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

        stateVariableDefinitions.x = {
            isAlias: true,
            targetVariableName: "x1",
            description:
                "The first component (x) of the vector's displacement.",
        };

        stateVariableDefinitions.y = {
            isAlias: true,
            targetVariableName: "x2",
            description:
                "The second component (y) of the vector's displacement.",
        };

        stateVariableDefinitions.z = {
            isAlias: true,
            targetVariableName: "x3",
            description:
                "The third component (z) of the vector's displacement.",
        };

        // The displacement's entries as a list, as the `xs` attribute gives
        // them and `$v.x`, `$v.y`, `$v.z` read them one at a time: a public
        // attribute is read back by a property of the same name
        // (PROPERTIES-2.1). Like a point's `xs`, a list of maths, not a vector. Its
        // entries have an internal prefix (no numbered names for authors:
        // entries are `$v.xs[1]`), since `x` names the displacement's
        // (`$v.x1`), and a write goes back to the displacement.
        stateVariableDefinitions.xs = {
            public: true,
            description:
                "The vector's displacement components as a list, as the `xs` attribute gives them.",
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            isArray: true,
            entryPrefixes: ["__xsEntry"],
            returnArraySizeDependencies: () => ({
                numDimDisplacement: {
                    dependencyType: "stateVariable",
                    variableName: "numDimDisplacement",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numDimDisplacement];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                const dependenciesByKey = {};
                for (const arrayKey of arrayKeys) {
                    dependenciesByKey[arrayKey] = {
                        displacementEntry: {
                            dependencyType: "stateVariable",
                            variableName: "x" + (Number(arrayKey) + 1),
                        },
                    };
                }
                return { dependenciesByKey };
            },
            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                const xs = {};
                for (const arrayKey of arrayKeys) {
                    xs[arrayKey] =
                        dependencyValuesByKey[arrayKey].displacementEntry;
                }
                return { setValue: { xs } };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
            }) {
                const instructions = [];
                for (const arrayKey in desiredStateVariableValues.xs) {
                    if (!dependencyValuesByKey[arrayKey]) {
                        continue;
                    }
                    instructions.push({
                        setDependency:
                            dependencyNamesByKey[arrayKey].displacementEntry,
                        desiredValue: desiredStateVariableValues.xs[arrayKey],
                    });
                }
                return { success: true, instructions };
            },
        };

        stateVariableDefinitions.head = {
            public: true,
            description: "Coordinates of the vector's head.",
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === "headX") {
                        return [];
                    } else {
                        // entire array
                        // wrap by both <point> and <xs>
                        return [
                            [
                                "point",
                                {
                                    componentType: "mathList",
                                    isAttributeNamed: "xs",
                                },
                            ],
                        ];
                    }
                },
            },
            isArray: true,
            indexAliases: [["x", "y", "z"]],
            entryPrefixes: ["headX"],
            set: convertValueToMathExpression,
            stateVariablesDeterminingDependencies: ["basedOnHead"],
            returnArraySizeDependencies: () => ({
                numDimHead: {
                    dependencyType: "stateVariable",
                    variableName: "numDimHead",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numDimHead];
            },
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                let globalDependencies = {
                    basedOnDisplacement: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnDisplacement",
                    },
                    basedOnTail: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnTail",
                    },
                    basedOnHead: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnHead",
                    },
                    headShadow: {
                        dependencyType: "stateVariable",
                        variableName: "headShadow",
                    },
                };

                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        headAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "head",
                            variableNames: ["x" + varEnding],
                        },
                    };

                    if (!stateValues.basedOnHead) {
                        // if not based on head, will always use tail and displacement value
                        // as, even if not based on tail or displacment,
                        // they will be made essential
                        dependenciesByKey[arrayKey].tailX = {
                            dependencyType: "stateVariable",
                            variableName: "tailX" + varEnding,
                        };
                        dependenciesByKey[arrayKey].x = {
                            dependencyType: "stateVariable",
                            variableName: "x" + varEnding,
                        };
                    }
                }

                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey: function ({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
            }) {
                // console.log('array definition of vector head')
                // console.log(globalDependencyValues, dependencyValuesByKey, arrayKeys)

                let head = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;

                    if (globalDependencyValues.basedOnHead) {
                        if (dependencyValuesByKey[arrayKey].headAttr !== null) {
                            head[arrayKey] =
                                dependencyValuesByKey[
                                    arrayKey
                                ].headAttr.stateValues["x" + varEnding];
                        } else if (globalDependencyValues.headShadow !== null) {
                            head[arrayKey] =
                                globalDependencyValues.headShadow.get_component(
                                    Number(arrayKey),
                                );
                        }
                    } else {
                        // basedOnHead is false

                        // displacement and tail: add to create head
                        // it doesn't matter if based on tail or displacement
                        // as will use their essential values

                        head[arrayKey] = dependencyValuesByKey[arrayKey].tailX
                            .add(dependencyValuesByKey[arrayKey].x)
                            .simplify();
                    }
                }

                return { setValue: { head } };
            },

            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                arraySize,
            }) {
                // console.log(`inverse array definition of head`, desiredStateVariableValues,
                //   globalDependencyValues, dependencyValuesByKey
                // )

                let instructions = [];

                let updateHeadShadow = false;

                // the first coordinate (of the first point) lands last, and wins
                // when two reach one value (INTERACTION-2.4)
                for (let arrayKey of arrayKeysInFirstWriteOrder(
                    desiredStateVariableValues.head,
                )) {
                    if (globalDependencyValues.basedOnHead) {
                        if (
                            dependencyValuesByKey[arrayKey].headAttr &&
                            dependencyValuesByKey[arrayKey].headAttr !== null
                        ) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey].headAttr,
                                desiredValue:
                                    desiredStateVariableValues.head[arrayKey],
                                variableIndex: 0,
                            });
                        } else if (globalDependencyValues.headShadow !== null) {
                            updateHeadShadow = true;
                        }
                    } else {
                        // not based on head

                        // based on displacement and tail (or their essential values):
                        // set displacement to be desired head - tail

                        instructions.push({
                            setDependency: dependencyNamesByKey[arrayKey].x,
                            desiredValue: desiredStateVariableValues.head[
                                arrayKey
                            ]
                                .subtract(dependencyValuesByKey[arrayKey].tailX)
                                .simplify(),
                        });
                    }
                }

                if (updateHeadShadow) {
                    if (arraySize[0] > 1) {
                        let desiredHead = ["vector"];
                        for (let arrayKey in desiredStateVariableValues.head) {
                            desiredHead[Number(arrayKey) + 1] =
                                desiredStateVariableValues.head[arrayKey].tree;
                        }
                        desiredHead.length = arraySize[0] + 1;
                        instructions.push({
                            setDependency: "headShadow",
                            desiredValue: me.fromAst(
                                markUnspecifiedComponents(desiredHead),
                            ),
                        });
                    } else if (
                        arraySize[0] === 1 &&
                        "0" in desiredStateVariableValues.head
                    ) {
                        instructions.push({
                            setDependency: "headShadow",
                            desiredValue: desiredStateVariableValues.head[0],
                        });
                    }
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.tail = {
            public: true,
            description: "Coordinates of the vector's tail.",
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === "tailX") {
                        return [];
                    } else {
                        // entire array
                        // wrap by both <point> and <xs>
                        return [
                            [
                                "point",
                                {
                                    componentType: "mathList",
                                    isAttributeNamed: "xs",
                                },
                            ],
                        ];
                    }
                },
            },
            isArray: true,
            indexAliases: [["x", "y", "z"]],
            entryPrefixes: ["tailX"],
            hasEssential: true,
            defaultValueByArrayKey: () => me.fromAst(0),
            essentialVarName: "tail2", // since tailShadow uses "tail"
            set: convertValueToMathExpression,
            stateVariablesDeterminingDependencies: [
                "basedOnTail",
                "basedOnHead",
                "basedOnDisplacement",
            ],
            returnArraySizeDependencies: () => ({
                numDimTail: {
                    dependencyType: "stateVariable",
                    variableName: "numDimTail",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numDimTail];
            },
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                let globalDependencies = {
                    basedOnDisplacement: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnDisplacement",
                    },
                    basedOnHead: {
                        dependencyType: "stateVariable",
                        variableName: "basedOnHead",
                    },
                    tailShadow: {
                        dependencyType: "stateVariable",
                        variableName: "tailShadow",
                    },
                };

                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;

                    dependenciesByKey[arrayKey] = {
                        tailAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "tail",
                            variableNames: ["x" + varEnding],
                        },
                    };

                    if (!stateValues.basedOnTail) {
                        if (
                            stateValues.basedOnHead &&
                            stateValues.basedOnDisplacement
                        ) {
                            dependenciesByKey[arrayKey].headX = {
                                dependencyType: "stateVariable",
                                variableName: "headX" + varEnding,
                            };
                            dependenciesByKey[arrayKey].x = {
                                dependencyType: "stateVariable",
                                variableName: "x" + varEnding,
                            };
                        }
                    }
                }

                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey: function ({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
            }) {
                // console.log('array definition of vector tail');
                // console.log(JSON.parse(JSON.stringify(globalDependencyValues)))
                // console.log(JSON.parse(JSON.stringify(dependencyValuesByKey)))
                // console.log(JSON.parse(JSON.stringify(arrayKeys)))

                let tail = {};
                let essentialTail = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;

                    if (dependencyValuesByKey[arrayKey].tailAttr !== null) {
                        tail[arrayKey] =
                            dependencyValuesByKey[
                                arrayKey
                            ].tailAttr.stateValues["x" + varEnding];
                    } else if (globalDependencyValues.tailShadow !== null) {
                        tail[arrayKey] =
                            globalDependencyValues.tailShadow.get_component(
                                Number(arrayKey),
                            );
                    } else {
                        // if made it to here, basedOnTail is false

                        if (
                            globalDependencyValues.basedOnHead &&
                            globalDependencyValues.basedOnDisplacement
                        ) {
                            // based on head and displacement,
                            // subtract displacement from head to get tail
                            tail[arrayKey] = dependencyValuesByKey[
                                arrayKey
                            ].headX
                                .subtract(dependencyValuesByKey[arrayKey].x)
                                .simplify();
                        } else {
                            // tail defaults to zero
                            // (but it will use the resulting essential value after that
                            // so any changes will be saved)

                            essentialTail[arrayKey] = true;
                        }
                    }
                }

                let result = {};

                if (Object.keys(tail).length > 0) {
                    result.setValue = { tail };
                }
                if (Object.keys(essentialTail).length > 0) {
                    result.useEssentialOrDefaultValue = { tail: essentialTail };
                }

                return result;
            },

            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                arraySize,
            }) {
                // console.log(`inverse array definition of tail`, desiredStateVariableValues,
                //   globalDependencyValues, dependencyValuesByKey
                // )

                let instructions = [];

                let updateTailShadow = false;

                // the first coordinate (of the first point) lands last, and wins
                // when two reach one value (INTERACTION-2.4)
                for (let arrayKey of arrayKeysInFirstWriteOrder(
                    desiredStateVariableValues.tail,
                )) {
                    if (
                        dependencyValuesByKey[arrayKey].tailAttr &&
                        dependencyValuesByKey[arrayKey].tailAttr !== null
                    ) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey].tailAttr,
                            desiredValue:
                                desiredStateVariableValues.tail[arrayKey],
                            variableIndex: 0,
                        });
                    } else if (globalDependencyValues.tailShadow !== null) {
                        updateTailShadow = true;
                    } else {
                        // not based on tail

                        if (
                            globalDependencyValues.basedOnHead &&
                            globalDependencyValues.basedOnDisplacement
                        ) {
                            // set displacement to be difference between head and desired tail

                            instructions.push({
                                setDependency: dependencyNamesByKey[arrayKey].x,
                                desiredValue: dependencyValuesByKey[
                                    arrayKey
                                ].headX
                                    .subtract(
                                        desiredStateVariableValues.tail[
                                            arrayKey
                                        ],
                                    )
                                    .simplify(),
                            });
                        } else {
                            // if not based on both head and displacement,
                            // then tail should have become
                            // an essential state variable
                            // set the value of the variable directly

                            instructions.push({
                                setEssentialValue: "tail",
                                value: {
                                    [arrayKey]: convertValueToMathExpression(
                                        desiredStateVariableValues.tail[
                                            arrayKey
                                        ],
                                    ),
                                },
                            });
                        }
                    }
                }

                if (updateTailShadow) {
                    if (arraySize[0] > 1) {
                        let desiredTail = ["vector"];
                        for (let arrayKey in desiredStateVariableValues.tail) {
                            desiredTail[Number(arrayKey) + 1] =
                                desiredStateVariableValues.tail[arrayKey].tree;
                        }
                        desiredTail.length = arraySize[0] + 1;
                        instructions.push({
                            setDependency: "tailShadow",
                            desiredValue: me.fromAst(
                                markUnspecifiedComponents(desiredTail),
                            ),
                        });
                    } else if (
                        arraySize[0] === 1 &&
                        "0" in desiredStateVariableValues.tail
                    ) {
                        instructions.push({
                            setDependency: "tailShadow",
                            desiredValue: desiredStateVariableValues.tail[0],
                        });
                    }
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.magnitude = {
            description: "The magnitude (length) of the vector.",
            public: true,
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
                displacement: {
                    dependencyType: "stateVariable",
                    variableName: "displacement",
                },
            }),
            definition({ dependencyValues }) {
                let magnitude2 = 0;
                let all_numeric = true;
                for (let dim = 0; dim < dependencyValues.numDimensions; dim++) {
                    let disp =
                        dependencyValues.displacement[
                            dim
                        ].evaluate_to_constant();
                    if (!Number.isFinite(disp)) {
                        all_numeric = false;
                        break;
                    }
                    magnitude2 += disp * disp;
                }

                if (all_numeric) {
                    return {
                        setValue: {
                            magnitude: me.fromAst(Math.sqrt(magnitude2)),
                        },
                    };
                }

                magnitude2 = ["+"];
                for (let dim = 0; dim < dependencyValues.numDimensions; dim++) {
                    magnitude2.push([
                        "^",
                        dependencyValues.displacement[dim],
                        2,
                    ]);
                }

                return {
                    setValue: {
                        magnitude: me.fromAst(["apply", "sqrt", magnitude2]),
                    },
                };
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let dir = [];
                let dir_length2 = 0;
                let all_numeric = true;
                for (let dim = 0; dim < dependencyValues.numDimensions; dim++) {
                    let disp =
                        dependencyValues.displacement[
                            dim
                        ].evaluate_to_constant();
                    if (!Number.isFinite(disp)) {
                        all_numeric = false;
                        break;
                    }
                    dir.push(disp);
                    dir_length2 += disp * disp;
                }

                if (!all_numeric) {
                    return { success: false };
                }

                // make dir be unit length
                let dir_length = Math.sqrt(dir_length2);
                dir = dir.map((x) => x / dir_length);

                let desiredMagnitude =
                    desiredStateVariableValues.magnitude.evaluate_to_constant();

                if (
                    !Number.isFinite(desiredMagnitude) ||
                    desiredMagnitude < 0
                ) {
                    return { success: false };
                }

                let desiredDisplacement = [];

                for (let dim = 0; dim < dependencyValues.numDimensions; dim++) {
                    desiredDisplacement.push(
                        me.fromAst(dir[dim] * desiredMagnitude),
                    );
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "displacement",
                            desiredValue: desiredDisplacement,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.numericalEndpoints = {
            forRenderer: true,
            returnDependencies: () => ({
                head: {
                    dependencyType: "stateVariable",
                    variableName: "head",
                },
                tail: {
                    dependencyType: "stateVariable",
                    variableName: "tail",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            definition: function ({ dependencyValues }) {
                // `evaluate_to_constant()` used to report a coordinate with no
                // numeric value — a symbolic head or tail — as `null`, and this
                // array goes straight to the renderer, where `Number(null)` is
                // `0`: an undefined endpoint was drawn at the origin rather
                // than not drawn at all. Map it to `NaN`, as `Point.js`'s
                // `numericalXs` and `LineSegment.js`'s own `numericalEndpoints`
                // already do — which also folds the `Complex` arm.
                let numericalHead, numericalTail;
                if (dependencyValues.numDimensions === 1) {
                    numericalHead = evaluateToNumber(dependencyValues.head[0]);
                    numericalTail = evaluateToNumber(dependencyValues.tail[0]);
                } else {
                    numericalHead = [];
                    numericalTail = [];

                    for (let i = 0; i < dependencyValues.numDimensions; i++) {
                        numericalHead.push(
                            evaluateToNumber(dependencyValues.head[i]),
                        );
                        numericalTail.push(
                            evaluateToNumber(dependencyValues.tail[i]),
                        );
                    }
                }

                return {
                    setValue: {
                        numericalEndpoints: [numericalTail, numericalHead],
                    },
                };
            },
        };

        stateVariableDefinitions.displacementCoords = {
            isLocation: true,
            returnDependencies: () => ({
                displacement: {
                    dependencyType: "stateVariable",
                    variableName: "displacement",
                },
                // written an edit of another dimension, for its source to
                // judge (below)
                displacementShadow: {
                    dependencyType: "stateVariable",
                    variableName: "displacementShadow",
                },
                displayWithAngleBrackets: {
                    dependencyType: "stateVariable",
                    variableName: "displayWithAngleBrackets",
                },
            }),
            definition({ dependencyValues }) {
                let coordsAst = [];
                for (let v of dependencyValues.displacement) {
                    if (v) {
                        coordsAst.push(v.tree);
                    } else {
                        coordsAst.push("\uff3f");
                    }
                }
                if (coordsAst.length > 1) {
                    let operator = dependencyValues.displayWithAngleBrackets
                        ? "altvector"
                        : "vector";
                    coordsAst = [operator, ...coordsAst];
                } else if (coordsAst.length === 1) {
                    coordsAst = coordsAst[0];
                } else {
                    coordsAst = "\uff3f";
                }

                return {
                    setValue: { displacementCoords: me.fromAst(coordsAst) },
                };
            },
            async inverseDefinition({
                desiredStateVariableValues,
                stateValues,
            }) {
                // Vector arithmetic (`$V+(1,1)`, `2(3,4)`) is written as the
                // coordinates it evaluates to, as the forward direction
                // counts them (#2775)
                desiredStateVariableValues = {
                    ...desiredStateVariableValues,
                    displacementCoords: coordinatesValueOf(
                        desiredStateVariableValues.displacementCoords,
                    ),
                };
                // An edit can't change the vector's dimension (INTERACTION-1.6):
                // more or fewer coordinates snap back, rather than
                // keeping the first ones.
                if (
                    !editKeepsDimension(
                        desiredStateVariableValues.displacementCoords,
                        await stateValues.numDimensions,
                    )
                ) {
                    // A vector whose displacement is a value it shadows (an
                    // entry of a `<vectorList>`, `$vl[1]`) is written the
                    // value as given, which the value's source judges: an
                    // entry of a vector list shows the list's dimension, but
                    // its source keeps its own (LISTS-2.2), as a 2D
                    // `<vector>` beside a 3D one does.
                    if (
                        (await stateValues.displacementShadow) !== null &&
                        (await stateValues.basedOnDisplacement) &&
                        (await stateValues.sourceOfDisplacement) === null
                    ) {
                        return {
                            success: true,
                            instructions: [
                                {
                                    setDependency: "displacementShadow",
                                    desiredValue:
                                        desiredStateVariableValues.displacementCoords,
                                },
                            ],
                        };
                    }
                    return { success: false };
                }

                let coordsAst =
                    desiredStateVariableValues.displacementCoords.tree;
                let newDisplacement;

                if (
                    Array.isArray(coordsAst) &&
                    vectorOperators.includes(coordsAst[0])
                ) {
                    newDisplacement = coordsAst
                        .slice(1)
                        .map((x) => me.fromAst(x));
                } else {
                    newDisplacement = [
                        desiredStateVariableValues.displacementCoords,
                    ];
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "displacement",
                            desiredValue: newDisplacement,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.latex = {
            description: "The vector rendered as a LaTeX string.",
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "latex",
            },
            returnDependencies: () => ({
                displacementCoords: {
                    dependencyType: "stateVariable",
                    variableName: "displacementCoords",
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
                    value: dependencyValues.displacementCoords,
                    dependencyValues,
                }).toLatex(params);

                return { setValue: { latex } };
            },
        };

        // currently value is used by answer to get variable for response
        stateVariableDefinitions.value = {
            isAlias: true,
            targetVariableName: "displacementCoords",
            description:
                "The vector's displacement as a single math expression.",
        };

        stateVariableDefinitions.nearestPoint = {
            returnDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
                numericalEndpoints: {
                    dependencyType: "stateVariable",
                    variableName: "numericalEndpoints",
                },
            }),
            definition({ dependencyValues }) {
                let A1 = dependencyValues.numericalEndpoints[0]?.[0];
                let A2 = dependencyValues.numericalEndpoints[0]?.[1];
                let B1 = dependencyValues.numericalEndpoints[1]?.[0];
                let B2 = dependencyValues.numericalEndpoints[1]?.[1];

                let haveConstants =
                    Number.isFinite(A1) &&
                    Number.isFinite(A2) &&
                    Number.isFinite(B1) &&
                    Number.isFinite(B2);

                // only implement for
                // - 2D
                // - constant endpoints and
                // - non-degenerate parameters
                let skip =
                    dependencyValues.numDimensions !== 2 ||
                    !haveConstants ||
                    (B1 === A1 && B2 === A2);

                return {
                    setValue: {
                        nearestPoint: function ({ variables, scales }) {
                            if (skip) {
                                return {};
                            }

                            let xscale = scales[0];
                            let yscale = scales[1];

                            let BA1 = (B1 - A1) / xscale;
                            let BA2 = (B2 - A2) / yscale;
                            let denom = BA1 * BA1 + BA2 * BA2;

                            let t =
                                (((variables.x1 - A1) / xscale) * BA1 +
                                    ((variables.x2 - A2) / yscale) * BA2) /
                                denom;

                            let result = {};

                            if (t <= 0) {
                                result = { x1: A1, x2: A2 };
                            } else if (t >= 1) {
                                result = { x1: B1, x2: B2 };
                            } else {
                                result = {
                                    x1: A1 + t * BA1 * xscale,
                                    x2: A2 + t * BA2 * yscale,
                                };
                            }

                            if (variables.x3 !== undefined) {
                                result.x3 = 0;
                            }

                            return result;
                        },
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }

    static adapters = [
        {
            stateVariable: "displacementCoords",
            componentType: "_directionComponent",
            stateVariablesToShadow: Object.keys(
                returnNumberDisplayStateVariableDefinitions(),
            ),
        },
        {
            stateVariable: "displacementCoords",
            componentType: "coords",
            stateVariablesToShadow: [
                ...Object.keys(returnNumberDisplayStateVariableDefinitions()),
                "inUnorderedList",
            ],
        },
        {
            stateVariable: "displacementCoords",
            componentType: "point",
            stateVariablesToShadow: [
                ...Object.keys(returnNumberDisplayStateVariableDefinitions()),
                "inUnorderedList",
            ],
        },
    ];

    async moveVectorSinglePoint({
        x,
        y,
        pointRole,
        transient,
        skippable,
        actionId,
        sourceDetails,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!Number.isFinite(x) || !Number.isFinite(y)) {
            console.warn(
                `Invalid vector point coordinates: x=${x}, y=${y}, role=${pointRole}`,
            );
            return;
        }

        if (pointRole === "head") {
            return await this.moveVector({
                headcoords: [x, y],
                transient,
                skippable,
                actionId,
                sourceDetails,
                sourceInformation,
                skipRendererUpdate,
            });
        } else if (pointRole === "tail") {
            return await this.moveVector({
                tailcoords: [x, y],
                transient,
                skippable,
                actionId,
                sourceDetails,
                sourceInformation,
                skipRendererUpdate,
            });
        } else if (pointRole === "displacement") {
            return await this.moveVector({
                displacement: [x, y],
                transient,
                skippable,
                actionId,
                sourceDetails,
                sourceInformation,
                skipRendererUpdate,
            });
        } else {
            console.warn(`Invalid pointRole for vector: ${pointRole}`);
            return;
        }
    }

    /**
     * The tail and head as arrays of numbers, which `numericalEndpoints`
     * gives as single numbers for a vector of one dimension (for the
     * renderer), so that a drag reads them coordinate by coordinate.
     */
    async numericalEndpointsAsArrays() {
        return (await this.stateValues.numericalEndpoints).map((endpoint) =>
            Array.isArray(endpoint) ? endpoint : [endpoint],
        );
    }

    async moveVector({
        tailcoords,
        headcoords,
        displacement,
        transient,
        skippable,
        sourceDetails,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!transient) {
            skippable = false;
        }
        // A drag in a graph gives two coordinates. A vector of one dimension
        // moves along its one axis, so it takes only the first, rather than
        // reading a second it doesn't have (`NaN`). One of three dimensions
        // takes the two given, and keeps its third (#2179).
        const numDimensions = await this.stateValues.numDimensions;
        const ownCoordinates = (coords) =>
            Array.isArray(coords) &&
            Number.isInteger(numDimensions) &&
            numDimensions > 0 &&
            coords.length > numDimensions
                ? coords.slice(0, numDimensions)
                : coords;
        tailcoords = ownCoordinates(tailcoords);
        headcoords = ownCoordinates(headcoords);
        displacement = ownCoordinates(displacement);
        if (
            displacement !== undefined &&
            tailcoords === undefined &&
            headcoords === undefined
        ) {
            if (!(await this.stateValues.headDraggable)) {
                return;
            }

            const updateInstructions = [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "displacement",
                    value: displacement.map((x) => me.fromAst(x)),
                    sourceDetails,
                },
            ];

            if (transient) {
                await this.coreFunctions.performUpdate({
                    updateInstructions,
                    transient,
                    skippable,
                    actionId,
                    sourceInformation,
                    skipRendererUpdate: true,
                });
            } else {
                await this.coreFunctions.performUpdate({
                    updateInstructions,
                    actionId,
                    sourceInformation,
                    skipRendererUpdate: true,
                    event: {
                        verb: "interacted",
                        object: {
                            componentIdx: this.componentIdx,
                            componentType: this.componentType,
                        },
                        result: {
                            displacement,
                        },
                    },
                });
            }

            return await this.coreFunctions.updateRenderers({
                actionId,
                sourceInformation,
                skipRendererUpdate,
            });
        }

        if (tailcoords !== undefined) {
            if (headcoords !== undefined) {
                // dragged entire vector
                if (!(await this.stateValues.draggable)) {
                    return;
                }
                // one with an end that isn't a number doesn't move
                // (`allFinite`)
                if (!allFinite(await this.stateValues.numericalEndpoints)) {
                    return;
                }
            } else {
                // dragged just tail
                if (!(await this.stateValues.tailDraggable)) {
                    return;
                }
            }
        } else {
            // dragged just head
            if (!(await this.stateValues.headDraggable)) {
                return;
            }
        }

        // the tail's writes and the head's, apart
        const tailInstructions = [];
        const headInstructions = [];

        if (tailcoords !== undefined) {
            // if based on both head and displacement
            // then set displacement as head - tail
            if (
                (await this.stateValues.basedOnHead) &&
                (await this.stateValues.basedOnDisplacement)
            ) {
                let displacement;
                if (headcoords === undefined) {
                    // use current value of head
                    // if head isn't supposed to change
                    let numericalEndpoints =
                        await this.numericalEndpointsAsArrays();
                    displacement = tailcoords.map(
                        (x, i) => numericalEndpoints[1][i] - x,
                    );
                } else {
                    displacement = tailcoords.map((x, i) => headcoords[i] - x);
                }

                tailInstructions.push({
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "displacement",
                    value: displacement.map((x) => me.fromAst(x)),
                    sourceDetails,
                });
            } else {
                // set tail directly
                tailInstructions.push({
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "tail",
                    value: tailcoords.map((x) => me.fromAst(x)),
                    sourceDetails,
                });
            }

            if (headcoords === undefined) {
                // if set tail but not head, the idea is that head shouldn't move
                // however, head would move if not based on head
                // so give instructions to change displacement to keep head fixed
                if (!(await this.stateValues.basedOnHead)) {
                    let numericalEndpoints =
                        await this.numericalEndpointsAsArrays();
                    let displacement = tailcoords.map(
                        (x, i) => numericalEndpoints[1][i] - x,
                    );
                    tailInstructions.push({
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "displacement",
                        value: displacement.map((x) => me.fromAst(x)),
                        sourceDetails,
                    });
                }
            }
        }

        if (headcoords !== undefined) {
            // for head, we'll set it directly if based on head
            if (await this.stateValues.basedOnHead) {
                headInstructions.push({
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "head",
                    value: headcoords.map((x) => me.fromAst(x)),
                    sourceDetails,
                });
            } else {
                // if not based on head
                // then update displacement instead of head

                // Only the coordinates the drag gives: a drag in a graph of
                // a vector in three dimensions gives two, and the rest of
                // the displacement keeps what it is, symbolic or not (#2179).
                if (tailcoords == undefined) {
                    tailcoords = (await this.numericalEndpointsAsArrays())[0];
                }
                let displacement = headcoords.map((x, i) => x - tailcoords[i]);
                headInstructions.push({
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "displacement",
                    value: displacement.map((x) => me.fromAst(x)),
                    sourceDetails,
                });
            }

            if (tailcoords === undefined) {
                // if set head but not tail, the idea is that tail shouldn't move
                // however, tail would move if based on displacement and head
                // so give instructions to change displacement to keep tail fixed
                if (
                    (await this.stateValues.basedOnHead) &&
                    (await this.stateValues.basedOnDisplacement)
                ) {
                    let numericalEndpoints =
                        await this.numericalEndpointsAsArrays();
                    let displacement = headcoords.map(
                        (x, i) => x - numericalEndpoints[0][i],
                    );
                    headInstructions.push({
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "displacement",
                        value: displacement.map((x) => me.fromAst(x)),
                        sourceDetails,
                    });
                }
            }
        }

        // A whole vector dragged writes both ends, by its tail and its head
        // or its displacement. The tail is its first point, so its writes
        // go last and win when the two reach one value (INTERACTION-2.4), as
        // a line segment's first endpoint's do.
        const updateInstructions = [...headInstructions, ...tailInstructions];

        // Note: we set skipRendererUpdate to true
        // so that we can make further adjustments before the renderers are updated
        if (transient) {
            await this.coreFunctions.performUpdate({
                updateInstructions,
                transient,
                skippable,
                actionId,
                sourceInformation,
                skipRendererUpdate: true,
            });
        } else {
            await this.coreFunctions.performUpdate({
                updateInstructions,
                actionId,
                sourceInformation,
                skipRendererUpdate: true,
                event: {
                    verb: "interacted",
                    object: {
                        componentIdx: this.componentIdx,
                        componentType: this.componentType,
                    },
                    result: {
                        head: headcoords,
                        tail: tailcoords,
                    },
                },
            });
        }

        // we attempt to keep the vector displacement fixed
        // even if one of the points defining it is constrained

        // if dragged the whole vector that is based on tail and head,
        // address case where only one point is constrained
        // to make vector just translate in this case
        if (
            tailcoords !== undefined &&
            headcoords !== undefined &&
            (await this.stateValues.basedOnTail) &&
            (await this.stateValues.basedOnHead)
        ) {
            let numericalPoints = [tailcoords, headcoords];
            let resultingNumericalPoints =
                await this.numericalEndpointsAsArrays();

            let pointsChanged = [];
            let numPointsChanged = 0;

            for (let [ind, pt] of numericalPoints.entries()) {
                if (
                    !pt.every((v, i) => v === resultingNumericalPoints[ind][i])
                ) {
                    pointsChanged.push(ind);
                    numPointsChanged++;
                }
            }

            if (numPointsChanged === 1) {
                // one point was altered from the requested location.

                let changedInd = pointsChanged[0];

                let orig1 = numericalPoints[changedInd];
                let changed1 = resultingNumericalPoints[changedInd];
                let changevec1 = orig1.map((v, i) => v - changed1[i]);

                let newNumericalPoints = [];

                for (let i = 0; i < 2; i++) {
                    if (i === changedInd) {
                        newNumericalPoints.push(resultingNumericalPoints[i]);
                    } else {
                        newNumericalPoints.push(
                            numericalPoints[i].map((v, j) => v - changevec1[j]),
                        );
                    }
                }

                // the tail's write last, so that it wins
                let newInstructions = [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "head",
                        value: newNumericalPoints[1].map((x) => me.fromAst(x)),
                    },
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "tail",
                        value: newNumericalPoints[0].map((x) => me.fromAst(x)),
                    },
                ];

                return await this.coreFunctions.performUpdate({
                    updateInstructions: newInstructions,
                    transient,
                    skippable,
                    actionId,
                    sourceInformation,
                    skipRendererUpdate,
                    // a follow-up whose writes disagree can't make the move rigid,
                    // so the object keeps what the drag's writes gave (#2781 decision 5)
                    cancelIfWritesDisagree: true,
                });
            }
        }

        // if no modifications were made, still need to update renderers
        // as original update was performed with skipping renderer update
        return await this.coreFunctions.updateRenderers({
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    async vectorClicked({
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

    async vectorFocused({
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
