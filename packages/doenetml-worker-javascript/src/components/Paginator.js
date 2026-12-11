import BlockComponent from "./abstract/BlockComponent";
import {
    contentTranslator,
    returnContentLocaleDependencies,
    returnLocalizedDefaultStateVariableDefinition,
} from "../utils/contentLocale";

export class Paginator extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            setPage: this.setPage.bind(this),
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }
    static componentType = "paginator";
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;

    static componentDocs = {
        summary: "Defines a paginated section of content",
    };
    static rendererType = "containerBlock";
    static renderChildren = true;
    static canDisplayChildErrors = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.initialPage = {
            createComponentOfType: "integer",
            createStateVariable: "initialPage",
            defaultValue: 1,
            description: "1-based page index shown on first render.",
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

        stateVariableDefinitions.numPages = {
            description: "The total number of pages.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                children: {
                    dependencyType: "child",
                    childGroups: ["anything"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: { numPages: dependencyValues.children.length },
                };
            },
        };

        stateVariableDefinitions.currentPage = {
            description: "The currently displayed page (1-based).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            hasEssential: true,
            returnDependencies: () => ({
                initialPage: {
                    dependencyType: "stateVariable",
                    variableName: "initialPage",
                },
                numPages: {
                    dependencyType: "stateVariable",
                    variableName: "numPages",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    useEssentialOrDefaultValue: {
                        currentPage: {
                            get defaultValue() {
                                let initialPageNumber =
                                    dependencyValues.initialPage;
                                if (!Number.isInteger(initialPageNumber)) {
                                    return 1;
                                } else {
                                    return Math.max(
                                        1,
                                        Math.min(
                                            dependencyValues.numPages,
                                            initialPageNumber,
                                        ),
                                    );
                                }
                            },
                        },
                    },
                };
            },
            async inverseDefinition({
                desiredStateVariableValues,
                stateValues,
                sourceDetails = {},
            }) {
                // allow change only from setPage action
                if (!sourceDetails.fromSetPage) {
                    return { success: false };
                }

                let desiredPageNumber = Number(
                    desiredStateVariableValues.currentPage,
                );
                if (!Number.isInteger(desiredPageNumber)) {
                    return { success: false };
                }

                desiredPageNumber = Math.max(
                    1,
                    Math.min(await stateValues.numPages, desiredPageNumber),
                );

                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "currentPage",
                            value: desiredPageNumber,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.childIndicesToRender = {
            returnDependencies: () => ({
                currentPage: {
                    dependencyType: "stateVariable",
                    variableName: "currentPage",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        childIndicesToRender: [
                            dependencyValues.currentPage - 1,
                        ],
                    },
                };
            },
            markStale: () => ({ updateRenderedChildren: true }),
        };

        return stateVariableDefinitions;
    }

    async setPage({
        number,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!Number.isInteger(number)) {
            return;
        }

        let pageNumber = Math.max(
            1,
            Math.min(await this.stateValues.numPages, number),
        );

        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "currentPage",
                value: pageNumber,
                sourceDetails: { fromSetPage: true },
            },
        ];

        await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            overrideReadOnly: true,
            event: {
                verb: "selected",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    response: pageNumber,
                    responseText: pageNumber.toString(),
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

export class PaginatorControls extends BlockComponent {
    constructor(args) {
        super(args);

        this.externalActions = {};

        //Complex because the stateValues isn't defined until later
        Object.defineProperty(this.externalActions, "setPage", {
            enumerable: true,
            get: async function () {
                let paginatorComponentIdx =
                    await this.stateValues.paginatorComponentIdx;
                if (paginatorComponentIdx) {
                    return {
                        componentIdx: paginatorComponentIdx,
                        actionName: "setPage",
                    };
                } else {
                    return;
                }
            }.bind(this),
        });
    }
    static componentType = "paginatorControls";
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;
    static renderChildren = true;

    static componentDocs = {
        summary:
            "Previous/next page controls referencing a paginator elsewhere in the document",
    };

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        // The three labels land on `…PreLocalize` state variables and are
        // re-taken below, where an unspecified attribute is replaced by the
        // default in the document's language. The English `defaultValue`s here
        // are what authors see in the schema; they are never read.
        attributes.previousLabel = {
            description: 'Label for the "previous page" button.',
            createComponentOfType: "text",
            createStateVariable: "previousLabelPreLocalize",
            defaultValue: "Previous",
        };
        attributes.nextLabel = {
            description: 'Label for the "next page" button.',
            createComponentOfType: "text",
            createStateVariable: "nextLabelPreLocalize",
            defaultValue: "Next",
        };
        attributes.pageLabel = {
            description: "Label format for the current page indicator.",
            createComponentOfType: "text",
            createStateVariable: "pageLabelPreLocalize",
            defaultValue: "Page",
        };
        attributes.paginator = {
            createReferences: true,
            description:
                "Reference to the `<paginator>` these controls operate on.",
        };

        return attributes;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(stateVariableDefinitions, {
            previousLabel: returnLocalizedDefaultStateVariableDefinition({
                name: "previousLabel",
                translatedDefault: (t) => t("paginator-previous"),
                description: 'Label for the "previous page" button.',
            }),
            nextLabel: returnLocalizedDefaultStateVariableDefinition({
                name: "nextLabel",
                translatedDefault: (t) => t("paginator-next"),
                description: 'Label for the "next page" button.',
            }),
            pageLabel: returnLocalizedDefaultStateVariableDefinition({
                name: "pageLabel",
                translatedDefault: (t) => t("paginator-page"),
                description: "Label format for the current page indicator.",
            }),
        });

        stateVariableDefinitions.paginatorComponentIdx = {
            additionalStateVariablesDefined: ["unresolvedPath"],
            returnDependencies: () => ({
                paginator: {
                    dependencyType: "attributeRefResolutions",
                    attributeName: "paginator",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.paginator?.length === 1) {
                    const paginator = dependencyValues.paginator[0];

                    if (paginator.unresolvedPath == null) {
                        return {
                            setValue: {
                                paginatorComponentIdx: paginator.componentIdx,
                                unresolvedPath: paginator.unresolvedPath,
                            },
                        };
                    }
                }
                return {
                    setValue: {
                        paginatorComponentIdx: null,
                        unresolvedPath: null,
                    },
                };
            },
        };

        stateVariableDefinitions.currentPage = {
            forRenderer: true,
            stateVariablesDeterminingDependencies: ["paginatorComponentIdx"],
            returnDependencies({ stateValues }) {
                if (!stateValues.paginatorComponentIdx) {
                    return {};
                } else {
                    return {
                        paginatorPage: {
                            dependencyType: "stateVariable",
                            componentIdx: stateValues.paginatorComponentIdx,
                            variableName: "currentPage",
                            variablesOptional: true,
                        },
                    };
                }
            },
            definition({ dependencyValues }) {
                if (
                    "paginatorPage" in dependencyValues &&
                    Number.isInteger(dependencyValues.paginatorPage)
                ) {
                    return {
                        setValue: {
                            currentPage: dependencyValues.paginatorPage,
                        },
                    };
                } else {
                    return { setValue: { currentPage: 1 } };
                }
            },
        };

        stateVariableDefinitions.numPages = {
            forRenderer: true,
            stateVariablesDeterminingDependencies: ["paginatorComponentIdx"],
            returnDependencies({ stateValues }) {
                if (!stateValues.paginatorComponentIdx) {
                    return {};
                } else {
                    return {
                        paginatorNPages: {
                            dependencyType: "stateVariable",
                            componentIdx: stateValues.paginatorComponentIdx,
                            variableName: "numPages",
                            variablesOptional: true,
                        },
                    };
                }
            },
            definition({ dependencyValues }) {
                if (
                    "paginatorNPages" in dependencyValues &&
                    Number.isInteger(dependencyValues.paginatorNPages)
                ) {
                    return {
                        setValue: {
                            numPages: dependencyValues.paginatorNPages,
                        },
                    };
                } else {
                    return { setValue: { numPages: 1 } };
                }
            },
        };

        // The whole status line between the two buttons — "Page 3 of 5" —
        // rather than the renderer setting the word joining the counts. It
        // belongs here because `pageLabel` does: the label may be the author's
        // own wording, in the document's language, and a renderer composing
        // around it would join it with a word in the reader's instead.
        //
        // The counts are stringified so that page 1000 is not grouped as
        // "1,000": a page number identifies a page rather than counting.
        stateVariableDefinitions.pageStatus = {
            forRenderer: true,
            returnDependencies: () => ({
                pageLabel: {
                    dependencyType: "stateVariable",
                    variableName: "pageLabel",
                },
                currentPage: {
                    dependencyType: "stateVariable",
                    variableName: "currentPage",
                },
                numPages: {
                    dependencyType: "stateVariable",
                    variableName: "numPages",
                },
                ...returnContentLocaleDependencies(),
            }),
            definition({ dependencyValues }) {
                const t = contentTranslator(dependencyValues);
                const args = {
                    pageLabel: dependencyValues.pageLabel,
                    currentPage: String(dependencyValues.currentPage),
                    numPages: String(dependencyValues.numPages),
                };
                return {
                    setValue: {
                        pageStatus: t(
                            "paginator-page-status",
                            args,
                            `${args.pageLabel} ${args.currentPage} of ${args.numPages}`,
                        ),
                    },
                };
            },
        };

        // disabledDirectly for paginatorControls is not affected by the readOnly flag
        // nor the parentDisabled flag
        stateVariableDefinitions.disabledDirectly = {
            description:
                "Whether the controls are disabled directly (rather than via inheritance).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            forRenderer: true,
            hasEssential: true,
            doNotShadowEssential: true,
            defaultValue: false,
            returnDependencies: () => ({
                disabledPreliminary: {
                    dependencyType: "stateVariable",
                    variableName: "disabledPreliminary",
                    variablesOptional: true,
                },
                sourceCompositeDisabled: {
                    dependencyType: "sourceCompositeStateVariable",
                    variableName: "disabled",
                },
                adapterSourceDisabled: {
                    dependencyType: "adapterSourceStateVariable",
                    variableName: "disabled",
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                if (!usedDefault.disabledPreliminary) {
                    return {
                        setValue: {
                            disabledDirectly:
                                dependencyValues.disabledPreliminary,
                        },
                    };
                }

                let disabledDirectly = false;
                let useEssential = true;

                if (
                    dependencyValues.sourceCompositeDisabled !== null &&
                    !usedDefault.sourceCompositeDisabled
                ) {
                    disabledDirectly =
                        disabledDirectly ||
                        dependencyValues.sourceCompositeDisabled;
                    useEssential = false;
                }
                if (
                    dependencyValues.adapterSourceDisabled !== null &&
                    !usedDefault.adapterSourceDisabled
                ) {
                    disabledDirectly =
                        disabledDirectly ||
                        dependencyValues.adapterSourceDisabled;
                    useEssential = false;
                }

                if (useEssential) {
                    return {
                        useEssentialOrDefaultValue: {
                            disabledDirectly: true,
                        },
                    };
                } else {
                    return { setValue: { disabledDirectly } };
                }
            },
        };

        return stateVariableDefinitions;
    }
}
