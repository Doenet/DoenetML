import { codedDiagnostic } from "./diagnostics";
import { levelFromSource } from "./decidedByDoenetML";
import { referentVariableName } from "./valueReference";

/**
 * The `displayXAxis` and `displayYAxis` attributes of a `<graph>`.
 *
 * Each is a boolean, so it takes whatever a boolean does (`$b`, `!$b`,
 * `$n > 2`), and the graph's property of that name is a boolean: whether any
 * of the axis is drawn. Each also takes the words below. A boolean can't hold
 * which half of the axis is drawn, so that is a state variable of its own
 * (`xAxisPortion`, `yAxisPortion`), read from the attribute's one child.
 *
 * A reference to a text that is none of the words (`foo`, also `true` and
 * `false`: a text isn't read as a boolean, VALUES-1.4) is read as if the
 * attribute weren't written, so the whole axis is drawn, with a diagnostic at
 * the attribute (DIAGNOSTICS-2.8): a warning, or, when the text can change, an
 * info whatever it is at load (DIAGNOSTICS-2.9). So is a reference to a text
 * that gives nothing, such as a `<choiceInput>` with nothing chosen.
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

/** The words a text may be, as an author writes them. */
const WORDS = [...Object.values(PORTION_OF_WORD), "none"];

const normalized = (word) => word.trim().toLowerCase();

const isWord = (text) =>
    typeof text === "string" &&
    WORDS.some((word) => word.toLowerCase() === normalized(text));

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

/** The text of `child`, one of an attribute's, or `undefined` if not a text. */
function textOf(child) {
    const value = typeof child === "string" ? child : child.stateValues?.value;
    return typeof value === "string" ? value : undefined;
}

/**
 * Whether `child` is a blank math, which stands for any reference that gives
 * nothing. Only the attribute's `givenText`, set at load
 * (`booleanNumberMixAtLoad.ts`), says it was to be a text.
 */
const isBlank = (child) => child?.stateValues?.value?.tree === "\uff3f";

/** What is read of the `<choiceInput>` a reference is to (`alwaysAWord`). */
const CHOICE_INPUT_VARIABLES = [
    "choiceTexts",
    "preselectChoice",
    "selectMultiple",
];

/**
 * Whether the text is one that a reader picks in a `<choiceInput>` whose
 * choices are all words: always one of them, as one is chosen from the start
 * and only one at a time.
 */
const alwaysAWord = ({ choiceTexts, preselectChoice, selectMultiple }) =>
    Array.isArray(choiceTexts) &&
    choiceTexts.every(isWord) &&
    preselectChoice >= 1 &&
    preselectChoice <= choiceTexts.length &&
    !selectMultiple;

export function returnAxisDisplayStateVariableDefinitions() {
    const definitions = {};

    for (const { axis, attribute, portion } of AXES) {
        const prelim = `${attribute}Prelim`;
        const attrCompIdx = `${attribute}AttrCompIdx`;
        const attrChildren = `${attribute}AttrChildren`;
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

        // The attribute's children, or `null` when it isn't written.
        definitions[attrChildren] = {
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
            definition: ({ dependencyValues }) => ({
                setValue: {
                    [attrChildren]:
                        dependencyValues.attrChildren?.filter(
                            (child) =>
                                typeof child !== "string" ||
                                child.trim() !== "",
                        ) ?? null,
                },
            }),
        };

        // The portion a word in the attribute asks for, else `null`. A text
        // that is none of the words asks for the `full` axis, as when the
        // attribute isn't written.
        definitions[writtenPortion] = {
            stateVariablesDeterminingDependencies: [attrCompIdx, attrChildren],
            returnDependencies({ stateValues }) {
                const children = stateValues[attrChildren];
                if (children === null) {
                    return {};
                }
                const dependencies = {
                    attrChildren: {
                        dependencyType: "stateVariable",
                        variableName: attrChildren,
                    },
                    givenText: {
                        dependencyType: "doenetAttribute",
                        componentIdx: stateValues[attrCompIdx],
                        attributeName: "givenText",
                    },
                    // where the attribute is, and whether its value can change
                    attr: {
                        dependencyType: "attributeComponent",
                        attributeName: attribute,
                        withDecidedByDoenetML: true,
                    },
                };
                if (children.length === 1 && typeof children[0] !== "string") {
                    for (const variable of CHOICE_INPUT_VARIABLES) {
                        dependencies[variable] = {
                            dependencyType: "stateVariable",
                            componentIdx: children[0].componentIdx,
                            variableName: referentVariableName(variable),
                            variablesOptional: true,
                        };
                    }
                }
                return dependencies;
            },
            definition({ dependencyValues }) {
                const { attr } = dependencyValues;
                const children = dependencyValues.attrChildren ?? [];
                const givenText = dependencyValues.givenText === true;
                const canChange = attr?.decidedByDoenetML === false;

                const texts = children.map(textOf);
                const word = texts.length === 1 ? texts[0] : undefined;
                // A word written in the attribute is a string among its
                // children, as is one a `<case>` holds; only the second is
                // given by a reference.
                const readsText =
                    children.length > 0 &&
                    children.every(
                        (child, i) =>
                            texts[i] !== undefined &&
                            (givenText || typeof child !== "string"),
                    );
                const unusable =
                    (readsText && !isWord(word)) ||
                    (givenText && isBlank(children[0]));
                const canBeUnusable =
                    unusable ||
                    (readsText && canChange && !alwaysAWord(dependencyValues));

                let portionAsked = null;
                if (unusable) {
                    portionAsked = "full";
                } else if (word !== undefined) {
                    portionAsked = PORTION_OF_WORD[normalized(word)] ?? null;
                }

                const sendDiagnostics = canBeUnusable
                    ? [
                          codedDiagnostic({
                              type: levelFromSource(!canChange),
                              code: "doenet-w0279",
                              args: {
                                  attribute,
                                  canChange: String(canChange),
                                  value: readsText ? texts.join(", ") : "",
                                  words: {
                                      list: WORDS.map((w) => `\`${w}\``),
                                      type: "disjunction",
                                  },
                              },
                              position: attr?.position,
                              sourceDoc: attr?.sourceDoc,
                          }),
                      ]
                    : [];

                return {
                    setValue: { [writtenPortion]: portionAsked },
                    sendDiagnostics,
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
