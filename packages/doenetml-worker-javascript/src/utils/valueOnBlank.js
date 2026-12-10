/**
 * `valueOnBlank` (D88 item 7): on `<math>`, `<number>`, `<integer>` and
 * `<text>`, the value the tag has instead of a blank, read as the tag's type.
 * Once it is given, the tag's value is an ordinary value while it would be
 * blank: shown, compared, and not blank to `<isBlank>`. It applies only to
 * a value that is wholly `＿` (D88 item 8): a math or text holding a blank
 * part (`x + ＿`, `x ＿ y`) keeps what it holds. Writes are unchanged
 * (INTERACTION-1.1): a bound input writes through to the tag's sources.
 */

/**
 * The attribute `valueOnBlank`, made a component of `componentType`, the
 * tag's type.
 */
export function valueOnBlankAttribute(componentType, description) {
    return {
        createComponentOfType: componentType,
        createStateVariable: "valueOnBlank",
        defaultValue: null,
        description,
    };
}

/**
 * `definition`, the definition of a tag's `value`, with its value replaced by
 * `valueOnBlank` while `isBlank(value)` and one is given. Only a value the
 * definition sets is replaced, not an essential one, so a tag whose value
 * can be essential holds it in a variable of its own (`valueShadow` of a
 * `<math>`, `valuePreBlank` of a `<text>`, for `<text/>` with no children)
 * and sets `value` from it. The inverse definition is the tag's own, so a
 * write passes through to its sources.
 */
export function withValueOnBlank(definition, isBlank) {
    return {
        ...definition,
        returnDependencies(args) {
            return {
                ...definition.returnDependencies(args),
                __valueOnBlank: {
                    dependencyType: "stateVariable",
                    variableName: "valueOnBlank",
                },
            };
        },
        definition(args) {
            const { __valueOnBlank, ...dependencyValues } =
                args.dependencyValues;
            const result = definition.definition({
                ...args,
                dependencyValues,
            });
            if (
                __valueOnBlank === null ||
                __valueOnBlank === undefined ||
                !result?.setValue ||
                !("value" in result.setValue) ||
                !isBlank(result.setValue.value)
            ) {
                return result;
            }
            return {
                ...result,
                setValue: { ...result.setValue, value: __valueOnBlank },
            };
        },
    };
}

/**
 * `definition`, the definition of the boolean `variableName`
 * (`contentMissing`), made `false` while `valueOnBlank` is given: what holds
 * only missing children has `valueOnBlank` as its value instead, so what is
 * made from it is not missing.
 */
export function falseWhileValueOnBlank(definition, variableName) {
    return {
        ...definition,
        returnDependencies(args) {
            return {
                ...definition.returnDependencies(args),
                __valueOnBlank: {
                    dependencyType: "stateVariable",
                    variableName: "valueOnBlank",
                },
            };
        },
        definition(args) {
            const { __valueOnBlank, ...dependencyValues } =
                args.dependencyValues;
            if (__valueOnBlank !== null && __valueOnBlank !== undefined) {
                return { setValue: { [variableName]: false } };
            }
            return definition.definition({ ...args, dependencyValues });
        },
    };
}
