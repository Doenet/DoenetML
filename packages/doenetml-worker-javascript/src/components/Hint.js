import BlockComponent from "./abstract/BlockComponent";
import {
    contentTranslator,
    returnContentLocaleDependencies,
} from "../utils/contentLocale";

export default class Hint extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            revealHint: this.revealHint.bind(this),
            closeHint: this.closeHint.bind(this),
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }
    static componentType = "hint";
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;

    static componentDocs = {
        summary: "Hint shown on demand to help with an exercise",
    };
    static renderChildren = true;
    static canDisplayChildErrors = true;

    static includeBlankStringChildren = true;

    static returnChildGroups() {
        return [
            {
                group: "titles",
                componentTypes: ["title"],
            },
            {
                group: "anything",
                componentTypes: ["_base"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.showHints = {
            forRenderer: true,
            returnDependencies: () => ({
                hide: {
                    dependencyType: "stateVariable",
                    variableName: "hide",
                },
                showHintsFlag: {
                    dependencyType: "flag",
                    flagName: "showHints",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        showHints:
                            dependencyValues.showHintsFlag &&
                            !dependencyValues.hide,
                    },
                };
            },
        };

        stateVariableDefinitions.open = {
            description: "Whether the hint is currently open (revealed).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            forRenderer: true,
            defaultValue: false,
            hasEssential: true,
            doNotShadowEssential: true,
            returnDependencies: () => ({}),
            definition() {
                return {
                    useEssentialOrDefaultValue: {
                        open: true,
                    },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "open",
                            value: desiredStateVariableValues.open,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.titleChildName = {
            forRenderer: true,
            returnDependencies: () => ({
                titleChild: {
                    dependencyType: "child",
                    childGroups: ["titles"],
                },
            }),
            definition({ dependencyValues }) {
                let titleChildName = null;
                if (dependencyValues.titleChild.length > 0) {
                    titleChildName =
                        dependencyValues.titleChild[
                            dependencyValues.titleChild.length - 1
                        ].componentIdx;
                }
                return {
                    setValue: { titleChildName },
                };
            },
        };

        stateVariableDefinitions.childIndicesToRender = {
            returnDependencies: () => ({
                titleChildren: {
                    dependencyType: "child",
                    childGroups: ["titles"],
                },
                allChildren: {
                    dependencyType: "child",
                    childGroups: ["anything", "titles"],
                },
                titleChildName: {
                    dependencyType: "stateVariable",
                    variableName: "titleChildName",
                },
            }),
            definition({ dependencyValues }) {
                let childIndicesToRender = [];

                let allTitleChildNames = dependencyValues.titleChildren.map(
                    (x) => x.componentIdx,
                );

                for (let [
                    ind,
                    child,
                ] of dependencyValues.allChildren.entries()) {
                    if (
                        typeof child !== "object" ||
                        !allTitleChildNames.includes(child.componentIdx) ||
                        child.componentIdx === dependencyValues.titleChildName
                    ) {
                        childIndicesToRender.push(ind);
                    }
                }

                return { setValue: { childIndicesToRender } };
            },
            markStale: () => ({ updateRenderedChildren: true }),
        };

        stateVariableDefinitions.title = {
            description: "The hint's title text.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            forRenderer: true,
            returnDependencies: () => ({
                titleChild: {
                    dependencyType: "child",
                    childGroups: ["titles"],
                    variableNames: ["text"],
                },
                ...returnContentLocaleDependencies(),
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.titleChild.length === 0) {
                    // Only the default is translated: an authored `<title>` is
                    // the author's own words, in every language.
                    const t = contentTranslator(dependencyValues);
                    return {
                        setValue: {
                            title: t("hint-title", undefined, "Hint"),
                        },
                    };
                } else {
                    return {
                        setValue: {
                            title: dependencyValues.titleChild[
                                dependencyValues.titleChild.length - 1
                            ].stateValues.text,
                        },
                    };
                }
            },
        };

        return stateVariableDefinitions;
    }

    async revealHint({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        return await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "open",
                    value: true,
                },
            ],
            overrideReadOnly: true,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "viewed",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
            },
        });
    }

    async closeHint({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        return await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "open",
                    value: false,
                },
            ],
            overrideReadOnly: true,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "closed",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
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
