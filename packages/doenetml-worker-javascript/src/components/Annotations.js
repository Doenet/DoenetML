import BaseComponent from "./abstract/BaseComponent";

export default class Annotations extends BaseComponent {
    static componentType = "annotations";
    // Its children are a set of like things it holds (its annotations), so a
    // `copy` given children adds them after its source's, as a container's
    // does (D78 decision 2, `copyChildrenReplaceContent` in `Copy.js`).
    static holdsItems = true;
    static rendererType = undefined;

    static componentDocs = {
        summary:
            "A container of annotation children for screen reader navigation of a graph",
    };

    static returnChildGroups() {
        return [
            {
                group: "annotations",
                componentTypes: ["annotation"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.annotationSubtrees = {
            returnDependencies: () => ({
                annotationChildren: {
                    dependencyType: "child",
                    childGroups: ["annotations"],
                    variableNames: ["prefigureAnnotationNode"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        annotationSubtrees: dependencyValues.annotationChildren
                            .map(
                                (child) =>
                                    child?.stateValues?.prefigureAnnotationNode,
                            )
                            .filter((x) => x !== null && x !== undefined),
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }
}
