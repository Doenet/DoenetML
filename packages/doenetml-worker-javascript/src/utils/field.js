/**
 * Shared pieces of `<slopeField>` and `<vectorField>`.
 *
 * The two components differ only in how many outputs their function must have
 * and in what a mark looks like; the lattice they sample it on, and the way
 * they accept the function, are identical.
 */

import { styleValueIsWritten } from "@doenet/utils";
import { codedDiagnostic } from "./diagnostics";
import { levelFromSource } from "./decidedByDoenetML";

// The default `markLength` of a `<slopeField>`: in `@doenet/utils`, beside the
// field's lattice, since the PreFigure conversion there reads it too.
export { SLOPE_FIELD_DEFAULT_MARK_LENGTH } from "@doenet/utils";

/**
 * The child group both field components take their function from.
 *
 * The function is written inside the component either as a bare expression,
 * which `fieldFunctionSugar` (`@doenet/parser`) wraps in a `<function>` before
 * the worker sees it, or as a `<function>` child spelled out. Both arrive here.
 *
 * A fresh object each call, since the groups a component returns become its own.
 */
export function returnFieldFunctionChildGroup() {
    return {
        group: "functions",
        componentTypes: ["function"],
    };
}

/**
 * The `variables` attribute both field components take.
 *
 * The attribute is declared here so that it is in the schema and the
 * documentation, but nothing in the worker reads it: `fieldFunctionSugar`
 * (`@doenet/parser`) moves it onto the `<function>` it wraps a bare expression
 * in, before the worker sees either. It is the same `_variableNameList` a
 * `<function>` takes, and it is moved rather than read, so the names may be
 * references — `variables="$v1 $v2"` naming two `<mathInput>`s renames the
 * field's inputs as the student types.
 *
 * It survives on the field only when there is an explicit `<function>` child,
 * which names its own inputs and so leaves nothing for it to say.
 */
export function returnFieldVariablesAttribute() {
    return {
        variables: {
            createComponentOfType: "_variableNameList",
            description:
                'Names of the variables a bare expression is read as a function of. Defaults to "x y". Ignored when the function is given as a <function> child, which names its own variables.',
        },
    };
}

/**
 * The lattice attributes both field components take.
 *
 * `dx`, `dy`, `xOffset` and `yOffset` deliberately match `<pegboard>`, which
 * describes the same lattice.
 *
 * @param {string} markNoun plural noun for the marks ("marks", "arrows"), used
 *   in the attribute descriptions.
 * @param {number} markLengthDefault default `markLength`, in pixels.
 * @param {string} markLengthDescription description of `markLength`, which
 *   means something slightly different for each component.
 */
export function returnFieldLatticeAttributes({
    markNoun,
    markLengthDefault,
    markLengthDescription,
}) {
    return {
        dx: {
            createComponentOfType: "number",
            createStateVariable: "dx",
            defaultValue: 1,
            public: true,
            forRenderer: true,
            description: `Horizontal spacing between ${markNoun}.`,
        },
        dy: {
            createComponentOfType: "number",
            createStateVariable: "dy",
            defaultValue: 1,
            public: true,
            forRenderer: true,
            description: `Vertical spacing between ${markNoun}.`,
        },
        xOffset: {
            createComponentOfType: "number",
            createStateVariable: "xOffset",
            defaultValue: 0,
            public: true,
            forRenderer: true,
            description: "Horizontal offset of the lattice origin.",
        },
        yOffset: {
            createComponentOfType: "number",
            createStateVariable: "yOffset",
            defaultValue: 0,
            public: true,
            forRenderer: true,
            description: "Vertical offset of the lattice origin.",
        },
        markLength: {
            createComponentOfType: "number",
            createStateVariable: "markLength",
            defaultValue: markLengthDefault,
            public: true,
            forRenderer: true,
            description: markLengthDescription,
        },
        maxMarks: {
            createComponentOfType: "number",
            createStateVariable: "maxMarks",
            defaultValue: 2500,
            public: true,
            forRenderer: true,
            description: `Upper bound on how many ${markNoun} are drawn. Zooming out past this coarsens the lattice rather than drawing an unbounded number of ${markNoun}.`,
        },
    };
}

/**
 * What a warning of the PreFigure conversion about a setting of a field's marks
 * is told by: where each of `attributeNames` is written, by name
 * (`attributePositions`), and whether its `lineOpacity` is an author's, an
 * attribute's or a `<styleDefinition>`'s (`lineOpacityWritten`). They aren't
 * sent to renderers, and only a graph drawn with PreFigure asks for them.
 */
export function returnFieldAttributePositionsStateVariableDefinition(
    attributeNames,
) {
    return {
        attributePositions: {
            additionalStateVariablesDefined: ["lineOpacityWritten"],
            returnDependencies: () => ({
                styleNumber: {
                    dependencyType: "stateVariable",
                    variableName: "styleNumber",
                },
                ancestorWithStyle: {
                    dependencyType: "ancestor",
                    variableNames: [
                        "styleDefinitions",
                        "activeStylePaletteName",
                        "readerStyleOverrides",
                    ],
                },
                ...Object.fromEntries(
                    attributeNames.map((attributeName) => [
                        `attribute_${attributeName}`,
                        { dependencyType: "attributeComponent", attributeName },
                    ]),
                ),
            }),
            definition({ dependencyValues }) {
                const attributePositions = {};
                for (const name of attributeNames) {
                    const attribute = dependencyValues[`attribute_${name}`];
                    if (attribute?.position) {
                        attributePositions[name] = attribute.position;
                    }
                }
                return {
                    setValue: {
                        attributePositions,
                        lineOpacityWritten:
                            Boolean(dependencyValues.attribute_lineOpacity) ||
                            styleValueIsWritten({
                                key: "lineOpacity",
                                styleNumber: dependencyValues.styleNumber,
                                ancestorWithStyle:
                                    dependencyValues.ancestorWithStyle,
                            }),
                    },
                };
            },
        },
    };
}

/**
 * The state variables both field components derive from their `<function>`
 * child.
 *
 * The renderer redraws the field on every pan and zoom without going back to
 * the worker, so what it needs is not a closure but `fDefinitions`, which it
 * rehydrates with `createFunctionFromDefinition`. The worker therefore never
 * asks the function for `numericalfs`, which it would only have to build and
 * throw away. How many inputs those definitions describe is the author's
 * choice — two for a bare expression, which the sugar wraps in a `<function>`
 * naming both variables, one for a `<function>` of a single variable — and the
 * renderer reads `numInputs` from the definition to call each correctly.
 *
 * The number of outputs, by contrast, is what a mark is drawn from and so is
 * not negotiable. A function with the wrong number is almost always meant for
 * the sibling component, which the warning says.
 *
 * @param {number} numOutputs how many outputs the function must have — 1 for a
 *   slope field, 2 for a vector field. Anything else is not a usable field, and
 *   `haveFunction` is false so that nothing is drawn.
 */
export function returnFieldFunctionStateVariableDefinitions({ numOutputs }) {
    // The two field components are each other's alternative: whichever one this
    // is, a function with the other's number of outputs belongs to the other.
    const isSlopeField = numOutputs === 1;
    const componentType = isSlopeField ? "slopeField" : "vectorField";
    const alternativeComponentType = isSlopeField
        ? "vectorField"
        : "slopeField";
    const alternativeNumOutputs = isSlopeField ? 2 : 1;

    return {
        haveFunction: {
            forRenderer: true,
            additionalStateVariablesDefined: [
                { variableName: "fDefinitions", forRenderer: true },
            ],
            returnDependencies: () => ({
                functionChildren: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["numOutputs", "fDefinitions"],
                },
                // whether the function is written in the DoenetML, so one
                // with the wrong number of outputs is a warning, or comes
                // from values that can change, so it is an info (DIAGNOSTICS-2.2);
                // a label is not the function
                functionDecidedByDoenetML: {
                    dependencyType: "decidedByDoenetML",
                    childGroups: ["functions"],
                },
            }),
            definition({ dependencyValues }) {
                // A second <function> child is not a second field; the first
                // one is the field's function.
                const functionChild =
                    dependencyValues.functionChildren[0] ?? null;

                if (
                    functionChild === null ||
                    functionChild.stateValues.numOutputs !== numOutputs
                ) {
                    const conditionDiagnostics = [];

                    // A field with no function at all is visibly unfinished —
                    // it is what the editor's completions leave behind, and a
                    // warning would fire while the author was still typing. A
                    // field whose function is present but has the wrong number
                    // of outputs looks finished and silently draws nothing, so
                    // that one is worth saying out loud.
                    if (functionChild !== null) {
                        const found = functionChild.stateValues.numOutputs;
                        conditionDiagnostics.push(
                            codedDiagnostic({
                                type: levelFromSource(
                                    dependencyValues.functionDecidedByDoenetML,
                                ),
                                code: "doenet-w0122",
                                args: {
                                    component: componentType,
                                    expected: numOutputs,
                                    found,
                                    // Naming the sibling component only helps
                                    // if the function would actually suit it.
                                    alternative:
                                        found === alternativeNumOutputs
                                            ? alternativeComponentType
                                            : "none",
                                },
                                position: functionChild.position || undefined,
                            }),
                        );
                    }

                    return {
                        setValue: {
                            haveFunction: false,
                            // An empty definition rehydrates to the NaN
                            // function, so a field with no usable function
                            // draws nothing rather than throwing.
                            fDefinitions: Array.from(
                                { length: numOutputs },
                                () => ({}),
                            ),
                        },
                        // reported while the function has the wrong number
                        // of outputs (B33)
                        conditionDiagnostics,
                    };
                }

                return {
                    setValue: {
                        haveFunction: true,
                        fDefinitions: functionChild.stateValues.fDefinitions,
                    },
                };
            },
        },
    };
}
