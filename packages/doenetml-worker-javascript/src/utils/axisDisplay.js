/**
 * The `displayXAxis` and `displayYAxis` attributes of a `<graph>`.
 *
 * Each is a boolean, so it takes whatever a boolean does (`$b`, `!$b`,
 * `$n > 2`), and the graph's property of that name is a boolean: whether any
 * of the axis is drawn. Each also takes the words below. A boolean can't hold
 * which half of the axis is drawn, so that is a state variable of its own
 * (`xAxisPortion`, `yAxisPortion`), read from the attribute's one child.
 */
const AXES = [
    { axis: "x", attribute: "displayXAxis", portion: "xAxisPortion" },
    { axis: "y", attribute: "displayYAxis", portion: "yAxisPortion" },
];

/** The words that draw some of an axis, in lower case, and what they draw. */
const PORTION_OF_WORD = {
    full: "full",
    positiveonly: "positiveOnly",
    negativeonly: "negativeOnly",
};

export function returnAxisDisplayAttributes() {
    const attributes = {};
    for (const { axis, attribute } of AXES) {
        attributes[attribute] = {
            description: `Whether to display the ${axis} axis, or which half of it to display.`,
            createComponentOfType: "boolean",
            createStateVariable: `${attribute}Prelim`,
            defaultValue: true,
            // its child is read, not only its value
            keepAttributeComponent: true,
            validValues: [
                { value: "true", description: `Display the ${axis} axis.` },
                { value: "false", description: `Hide the ${axis} axis.` },
                {
                    value: "full",
                    description: `Display the full ${axis} axis. The same as \`true\`.`,
                },
                {
                    value: "none",
                    description: `Hide the ${axis} axis. The same as \`false\`.`,
                },
                {
                    value: "positiveOnly",
                    description: `Display only the positive half of the ${axis} axis.`,
                },
                {
                    value: "negativeOnly",
                    description: `Display only the negative half of the ${axis} axis.`,
                },
            ],
        };
    }
    return attributes;
}

export function returnAxisDisplayStateVariableDefinitions() {
    const definitions = {};

    for (const { axis, attribute, portion } of AXES) {
        const prelim = `${attribute}Prelim`;
        const attrCompIdx = `${attribute}AttrCompIdx`;
        const writtenPortion = `${portion}Written`;

        definitions[attrCompIdx] = {
            returnDependencies: () => ({
                attr: {
                    dependencyType: "attributeComponent",
                    attributeName: attribute,
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    [attrCompIdx]: dependencyValues.attr?.componentIdx ?? null,
                },
            }),
        };

        // The portion a word in the attribute asks for, else `null`.
        definitions[writtenPortion] = {
            stateVariablesDeterminingDependencies: [attrCompIdx],
            returnDependencies: ({ stateValues }) =>
                stateValues[attrCompIdx] === null
                    ? {}
                    : {
                          attrChildren: {
                              dependencyType: "child",
                              parentIdx: stateValues[attrCompIdx],
                              childGroups: ["strings", "comparableTypes"],
                              variableNames: ["value"],
                              variablesOptional: true,
                          },
                      },
            definition({ dependencyValues }) {
                const children = (dependencyValues.attrChildren ?? []).filter(
                    (child) => typeof child !== "string" || child.trim() !== "",
                );
                const child = children.length === 1 ? children[0] : undefined;
                const word =
                    typeof child === "string"
                        ? child
                        : child?.stateValues?.value;
                return {
                    setValue: {
                        [writtenPortion]:
                            (typeof word === "string" &&
                                PORTION_OF_WORD[word.trim().toLowerCase()]) ||
                            null,
                    },
                };
            },
        };

        definitions[attribute] = {
            description: `Whether any of the ${axis} axis is displayed.`,
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                prelim: {
                    dependencyType: "stateVariable",
                    variableName: prelim,
                },
                writtenPortion: {
                    dependencyType: "stateVariable",
                    variableName: writtenPortion,
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    [attribute]:
                        dependencyValues.writtenPortion !== null ||
                        dependencyValues.prelim,
                },
            }),
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                const desired = Boolean(desiredStateVariableValues[attribute]);
                if (desired && dependencyValues.writtenPortion !== null) {
                    // Already displayed: writing `true` over the word would
                    // turn half of an axis into all of it.
                    return { success: true, instructions: [] };
                }
                return {
                    success: true,
                    instructions: [
                        { setDependency: "prelim", desiredValue: desired },
                    ],
                };
            },
        };

        // `full` where the axis isn't displayed, too: only `displayXAxis`
        // says whether it is.
        definitions[portion] = {
            forRenderer: true,
            returnDependencies: () => ({
                writtenPortion: {
                    dependencyType: "stateVariable",
                    variableName: writtenPortion,
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    [portion]: dependencyValues.writtenPortion ?? "full",
                },
            }),
        };
    }

    return definitions;
}
