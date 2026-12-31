import BaseComponent from "./abstract/BaseComponent";

export default class ConsiderAsResponses extends BaseComponent {
    static componentType = "considerAsResponses";
    // Its children are a set of like things it holds (the responses it holds), so a
    // `copy` given children adds them after its source's, as a container's
    // does (COPIES-1.10, `copyChildrenReplaceContent` in `Copy.js`).
    static holdsItems = true;
    static rendererType = undefined;

    static componentDocs = {
        summary:
            "Marks its children as response components for an enclosing answer",
    };

    static inSchemaOnlyInheritAs = [];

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

        stateVariableDefinitions.childrenWithNValues = {
            returnDependencies: () => ({
                children: {
                    dependencyType: "child",
                    childGroups: ["anything"],
                    // a missing component (VALUES-1.2) is one response
                    variableNames: ["numValues", "valueMissing"],
                    variablesOptional: true,
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: { childrenWithNValues: dependencyValues.children },
            }),
        };

        stateVariableDefinitions.childrenAsResponses = {
            returnDependencies: () => ({
                children: {
                    dependencyType: "child",
                    childGroups: ["anything"],
                    variableNames: [
                        "value",
                        "values",
                        "componentType",
                        // only a value reference (`_ref`) has these; the
                        // answer records it from its referent, as it records
                        // one in an award (`currentResponses` in `Answer.js`)
                        "valueAsResponse",
                        "componentTypeAsResponse",
                        // and what it reads, the response's source (ANSWERS-1.2)
                        "referentInfo",
                        // the reference that made it, which the value
                        // references made for the entries of one list share
                        "responseMadeBy",
                        // a component with several values is one response
                        // holding a list of them (ANSWERS-1.2)
                        "items",
                        "selectMultiple",
                        // a missing component (VALUES-1.2), recorded as missing of
                        // its type (TYPES-2.2)
                        "valueMissing",
                        // a subset of the reals, recorded as its subset
                        "subsetValue",
                    ],
                    variablesOptional: true,
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: { childrenAsResponses: dependencyValues.children },
            }),
        };

        return stateVariableDefinitions;
    }
}
