// What a component that leaves out a child in error (`leavesOutChildErrors`:
// a `<graph>`, a `<point>`) knows of the errors it left out, so that the
// outermost `<graph>` can show them below its board (DIAGNOSTICS-2.5). A point draws
// on the board, where an error box can't go, and a graph inside a graph has
// no "below" of its own.

const ERROR_VARIABLES = [
    "message",
    "code",
    "args",
    "rangeMessage",
    "rangeArgs",
];

function messageOf(error) {
    const message = {};
    for (const name of ERROR_VARIABLES) {
        message[name] = error.stateValues[name] ?? null;
    }
    return message;
}

/**
 * `childErrorsLeftOut`: the errors of this component's own children in the
 * child group `childErrors`, as `{message, code, args, rangeMessage,
 * rangeArgs}`.
 */
export function returnChildErrorsLeftOutDefinition() {
    return {
        returnDependencies: () => ({
            childErrors: {
                dependencyType: "child",
                childGroups: ["childErrors"],
                variableNames: ERROR_VARIABLES,
            },
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    childErrorsLeftOut:
                        dependencyValues.childErrors.map(messageOf),
                },
            };
        },
    };
}

/**
 * `errorsLeftOutBelow`: the errors that points and graphs inside a graph
 * left out, which the graph shows below its board, after its own children
 * in error. A graph's own children in error are not among them: it renders
 * those as children.
 */
export function returnErrorsLeftOutBelowDefinition() {
    return {
        forRenderer: true,
        returnDependencies: () => ({
            leavingOut: {
                dependencyType: "descendant",
                componentTypes: ["point", "graph"],
                variableNames: ["childErrorsLeftOut"],
                variablesOptional: true,
                recurseToMatchedChildren: true,
            },
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    errorsLeftOutBelow: dependencyValues.leavingOut.flatMap(
                        (c) => c.stateValues.childErrorsLeftOut ?? [],
                    ),
                },
            };
        },
    };
}
