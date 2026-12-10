import MatchingItem from "./MatchingItem";

/**
 * An item of a `<matching>` problem that premises are matched to. A response
 * that is the correct match of no premise is a distractor.
 */
export default class Response extends MatchingItem {
    static componentType = "response";

    static componentDocs = {
        summary:
            "An item of a `<matching>` problem that `<premise>`s are matched to; one that matches no premise is a distractor",
        docsSlug: "matching",
    };

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        // The components this response is a copy of, nearest first, so a
        // `matches` reference copied with its `<matching>` (`extend`), which
        // still names the original's responses, finds the copy's own.
        stateVariableDefinitions.shadowSourceIndices = {
            returnDependencies: () => ({
                shadowSource: {
                    dependencyType: "shadowSource",
                    variableNames: ["shadowSourceIndices"],
                },
            }),
            definition({ dependencyValues }) {
                const source = dependencyValues.shadowSource;
                if (!source) {
                    return { setValue: { shadowSourceIndices: [] } };
                }
                return {
                    setValue: {
                        shadowSourceIndices: [
                            source.componentIdx,
                            ...(source.stateValues.shadowSourceIndices ?? []),
                        ],
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }
}
