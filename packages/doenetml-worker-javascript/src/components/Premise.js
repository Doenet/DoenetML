import MatchingItem from "./MatchingItem";

/**
 * An item of a `<matching>` problem that the reader matches to one or more
 * `<response>`s. Its correct matches are the response in the same `<match>`
 * (if it was written inside one) together with any responses its `matches`
 * attribute refers to. A premise with no correct match is a distractor: the
 * reader earns its share of the credit by leaving it unmatched.
 */
export default class Premise extends MatchingItem {
    static componentType = "premise";

    static componentDocs = {
        summary:
            "An item of a `<matching>` problem that the reader matches to one or more `<response>`s",
        docsSlug: "matching",
    };

    static createAttributesObject() {
        const attributes = super.createAttributesObject();

        attributes.matches = {
            createReferences: true,
            highlighted: true,
            description:
                'References to the `<response>`s that are correct matches for this premise, such as `matches="$r1 $r2"`.',
        };

        return attributes;
    }

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        // The component indices the `matches` attribute resolved to. The
        // `<matching>` checks that each one is one of its responses.
        stateVariableDefinitions.matchesComponentIndices = {
            returnDependencies: () => ({
                matches: {
                    dependencyType: "attributeRefResolutions",
                    attributeName: "matches",
                },
            }),
            definition({ dependencyValues }) {
                const matchesComponentIndices = [];
                for (const resolution of dependencyValues.matches ?? []) {
                    if (
                        resolution.unresolvedPath === null &&
                        Number.isInteger(resolution.componentIdx) &&
                        resolution.componentIdx >= 0
                    ) {
                        matchesComponentIndices.push(resolution.componentIdx);
                    } else {
                        // Unresolved: keep a placeholder so the matching can
                        // warn about it.
                        matchesComponentIndices.push(-1);
                    }
                }
                return { setValue: { matchesComponentIndices } };
            },
        };

        return stateVariableDefinitions;
    }
}
