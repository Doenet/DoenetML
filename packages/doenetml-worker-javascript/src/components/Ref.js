import InlineComponent from "./abstract/InlineComponent";

export default class Ref extends InlineComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            navigateToTarget: this.navigateToTarget.bind(this),
        });
    }
    static componentType = "ref";
    // Content, one type with all content (COLL-4, D46; `utils/componentKinds.ts`).
    static isContent = true;

    static componentDocs = {
        summary: "A link to a component reference or to a URL",
    };
    static renderChildren = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.to = {
            createReferences: true,
            // Since we allow more than just references in `to`,
            // we specify `allowStrings` to suppress a warning for non-references.
            allowStrings: true,
            description:
                "The target that the reference points to (component reference or URL string).",
        };

        attributes.textType = {
            description: "Type of text to use for the reference label.",
            createComponentOfType: "text",
            createStateVariable: "textType",
            defaultValue: "type-global",
            public: true,
        };
        attributes.createButton = {
            createComponentOfType: "boolean",
            createStateVariable: "createButton",
            defaultValue: false,
            forRenderer: true,
            description:
                "Whether to render this reference as a clickable button.",
        };
        return attributes;
    }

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

        // `targetListEntryIndex`: for one entry of a list component
        // (`$pl[2]`), which has no component, `targetComponentIdx` is the
        // list and this is the entry's index (from 0).
        stateVariableDefinitions.targetComponentIdx = {
            additionalStateVariablesDefined: [
                "referenceFound",
                "targetListEntryIndex",
            ],
            returnDependencies: () => ({
                toAttr: {
                    dependencyType: "attributeRefResolutions",
                    attributeName: "to",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.toAttr?.length === 1) {
                    const toAttr = dependencyValues.toAttr[0];

                    if (toAttr.unresolvedPath === null) {
                        return {
                            setValue: {
                                targetComponentIdx: toAttr.componentIdx,
                                referenceFound: true,
                                targetListEntryIndex: null,
                            },
                        };
                    }
                    if (toAttr.listEntry) {
                        return {
                            setValue: {
                                targetComponentIdx: toAttr.listEntry.listIdx,
                                referenceFound: true,
                                targetListEntryIndex:
                                    toAttr.listEntry.entryIndex,
                            },
                        };
                    }
                }

                return {
                    setValue: {
                        targetComponentIdx: null,
                        referenceFound: Boolean(
                            dependencyValues.toAttr?.length > 0,
                        ),
                        targetListEntryIndex: null,
                    },
                };
            },
        };

        stateVariableDefinitions.targetRendererId = {
            additionalStateVariablesDefined: [
                "targetInactive",
                "targetComponent",
            ],
            stateVariablesDeterminingDependencies: ["targetComponentIdx"],
            forRenderer: true,
            returnDependencies({ stateValues }) {
                if (stateValues.targetComponentIdx != null) {
                    return {
                        targetComponent: {
                            dependencyType: "stateVariable",
                            componentIdx: stateValues.targetComponentIdx,
                            variableName: "isInactiveCompositeReplacement",
                            returnAsComponentObject: true,
                        },
                        targetRendererId: {
                            dependencyType: "rendererId",
                            componentIdx: stateValues.targetComponentIdx,
                        },
                        targetListEntryIndex: {
                            dependencyType: "stateVariable",
                            variableName: "targetListEntryIndex",
                        },
                    };
                } else {
                    return {};
                }
            },
            definition: function ({ dependencyValues }) {
                // An entry of a list is drawn with the list's id followed by
                // the entry's index
                // (`RendererInstructionBuilder.initializeListEntryInstruction`).
                const targetRendererId =
                    dependencyValues.targetListEntryIndex != null
                        ? `${dependencyValues.targetRendererId}:${
                              dependencyValues.targetListEntryIndex + 1
                          }`
                        : dependencyValues.targetRendererId;
                if (dependencyValues.targetComponent) {
                    const targetComponent = dependencyValues.targetComponent;
                    if (
                        targetComponent.stateValues
                            .isInactiveCompositeReplacement
                    ) {
                        return {
                            setValue: {
                                targetComponent,
                                targetInactive: true,
                                targetRendererId: null,
                            },
                        };
                    } else {
                        return {
                            setValue: {
                                targetComponent,
                                targetInactive: false,
                                targetRendererId,
                            },
                        };
                    }
                } else {
                    return {
                        setValue: {
                            targetComponent: null,
                            targetInactive: false,
                            targetRendererId: null,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.url = {
            description: "The resolved URL of the referenced component.",
            forRenderer: true,
            additionalStateVariablesDefined: [
                {
                    variableName: "activityId",
                    forRenderer: true,
                },
                {
                    variableName: "activityUrlPostfix",
                    forRenderer: true,
                },
            ],
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                stringsFromAttribute: {
                    dependencyType: "stringsFromReferenceAttribute",
                    attributeName: "to",
                },
                referenceFound: {
                    dependencyType: "stateVariable",
                    variableName: "referenceFound",
                },
                targetRendererId: {
                    dependencyType: "stateVariable",
                    variableName: "targetRendererId",
                },
            }),
            definition: function ({ dependencyValues }) {
                let url = "#";
                let activityId = "";
                let activityUrlPostfix = "";

                if (dependencyValues.targetRendererId) {
                    url = "#" + dependencyValues.targetRendererId;
                    return {
                        setValue: { url, activityId, activityUrlPostfix },
                    };
                } else if (
                    dependencyValues.referenceFound ||
                    dependencyValues.stringsFromAttribute?.length !== 1
                ) {
                    return {
                        setValue: { url, activityId, activityUrlPostfix },
                    };
                }

                url = dependencyValues.stringsFromAttribute[0] || "#";

                const result = url.match(/^doenet:([a-zA-Z0-9]+)((\?|#|$).*)/i);

                if (result) {
                    activityId = result[1];
                    activityUrlPostfix = result[2];
                }

                return {
                    setValue: { url, activityId, activityUrlPostfix },
                };
            },
        };

        stateVariableDefinitions.linkText = {
            description: "The display text used for the link.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            forRenderer: true,
            stateVariablesDeterminingDependencies: [
                "targetRendererId",
                "targetComponentIdx",
            ],
            returnDependencies({ stateValues }) {
                let dependencies = {
                    allChildren: {
                        dependencyType: "child",
                        childGroups: ["anything"],
                        variableNames: ["text"],
                        variablesOptional: true,
                    },
                    url: {
                        dependencyType: "stateVariable",
                        variableName: "url",
                    },
                    targetRendererId: {
                        dependencyType: "stateVariable",
                        variableName: "targetRendererId",
                    },
                };

                if (stateValues.targetRendererId) {
                    dependencies.equationTag = {
                        dependencyType: "stateVariable",
                        componentIdx: stateValues.targetComponentIdx,
                        variableName: "equationTag",
                        variablesOptional: true,
                    };
                    dependencies.title = {
                        dependencyType: "stateVariable",
                        componentIdx: stateValues.targetComponentIdx,
                        variableName: "title",
                        variablesOptional: true,
                    };
                    // A figure, or a table without a title, has no title to
                    // show: name it ("Figure 3") instead.
                    dependencies.figureName = {
                        dependencyType: "stateVariable",
                        componentIdx: stateValues.targetComponentIdx,
                        variableName: "figureName",
                        variablesOptional: true,
                    };
                    dependencies.tableName = {
                        dependencyType: "stateVariable",
                        componentIdx: stateValues.targetComponentIdx,
                        variableName: "tableName",
                        variablesOptional: true,
                    };
                }

                return dependencies;
            },
            definition: function ({ dependencyValues }) {
                let linkText = "";
                if (dependencyValues.allChildren.length === 0) {
                    if (dependencyValues.targetRendererId) {
                        // An optional dependency on a state variable the target
                        // doesn't have comes back undefined, not null.
                        if (dependencyValues.title != null) {
                            linkText = dependencyValues.title;
                        } else if (dependencyValues.equationTag != null) {
                            linkText = "(" + dependencyValues.equationTag + ")";
                        } else if (dependencyValues.figureName) {
                            linkText = dependencyValues.figureName;
                        } else if (dependencyValues.tableName) {
                            linkText = dependencyValues.tableName;
                        }
                    } else if (dependencyValues.url !== null) {
                        linkText = dependencyValues.url;
                        if (linkText === "#") {
                            linkText = "";
                        }
                    }
                } else {
                    for (let child of dependencyValues.allChildren) {
                        if (typeof child !== "object") {
                            linkText += child.toString();
                        } else if (typeof child.stateValues.text === "string") {
                            linkText += child.stateValues.text;
                        }
                    }
                }

                if (!linkText) {
                    linkText = "???";
                }
                return { setValue: { linkText } };
            },
        };

        stateVariableDefinitions.text = {
            isAlias: true,
            targetVariableName: "linkText",
            description: "The text used as the link label.",
        };

        return stateVariableDefinitions;
    }

    async navigateToTarget({ actionId }) {
        if (await this.stateValues.disabled) {
            return;
        }

        let url = await this.stateValues.url;
        let activityId = await this.stateValues.activityId;
        let activityUrlPostfix = await this.stateValues.activityUrlPostfix;
        let targetRendererId = await this.stateValues.targetRendererId;

        let effectiveIdx = this.componentOrAdaptedIdx;

        this.coreFunctions.navigateToTarget({
            url,
            activityId,
            activityUrlPostfix,
            targetRendererId,
            actionId,
            componentIdx: this.componentIdx,
            effectiveIdx,
        });
    }
}
