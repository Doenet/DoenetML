import MathInput from "./MathInput";
import me from "math-expressions";
import { convertValueToMathExpression } from "@doenet/utils";
import { returnNumberDisplayAttributeComponentShadowing } from "../utils/numberDisplay";

/**
 * `<mathInput list>`: a math input whose value is a list of maths (D81 item
 * 3, #2709 item 2). `list` is a literal attribute, so whether an input is one
 * is decided when the document loads (TYPE-1): a `<mathInput list>` is made
 * this class (`utils/dast/listInputsAtLoad.ts`), marked as written as
 * `<mathInput>` (`doenetAttributes.writtenAs`), so messages name
 * `<mathInput>`.
 *
 * The reader types the items separated by commas (`1, 2, 3`), in one field,
 * as in any `<mathInput>`. Its value (REF-1a) is the list of the items
 * (`items`), a `<list type="math">`: `$mi` is that list, `$mi[2]` an item
 * and `$mi.numItems` how many there are. A blank input is a list of none.
 * It binds to a list: `<mathInput list>$l</mathInput>` shows the items of
 * `l`, and what the reader enters is written back to them. Its `value` is
 * the math the items make (`1, 2, 3`), which is what is bound.
 *
 * A plain `<mathInput>` holds one math, and refuses a comma outside brackets
 * as invalid input (`MathInput.acceptsList`).
 */
export default class MathListInput extends MathInput {
    static componentType = "_mathListInput";
    static rendererType = "mathInput";
    // the tag its messages name
    static componentTypeAsWritten = "mathInput";

    // a list entered is its value
    static acceptsList = true;

    // a bare reference is the list of the items (REF-1a), and an index
    // picks one (D27)
    static variableForImplicitProp = "items";
    static variableForIndexAsProp = "items";
    // its value is a list of maths, read so at load
    // (`listReferenceReader` in `listArgumentsAtLoad.ts`, `itemReader` in
    // `reorderedItemsAtLoad.ts`)
    static valueListEntryType = "math";

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.numItems = {
            description: "The number of items entered.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        numItems: itemsOfValue(dependencyValues.value.tree)
                            .length,
                    },
                };
            },
        };

        stateVariableDefinitions.items = {
            description: "The items entered, as a list of maths.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            isArray: true,
            entryPrefixes: ["item"],
            returnArraySizeDependencies: () => ({
                numItems: {
                    dependencyType: "stateVariable",
                    variableName: "numItems",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numItems];
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        value: {
                            dependencyType: "stateVariable",
                            variableName: "value",
                        },
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                const items = itemsOfValue(globalDependencyValues.value.tree);
                const values = {};
                for (const arrayKey of arrayKeys) {
                    values[arrayKey] = me.fromAst(
                        items[Number(arrayKey)] ?? "＿",
                    );
                }
                return { setValue: { items: values } };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
            }) {
                const items = [
                    ...itemsOfValue(globalDependencyValues.value.tree),
                ];
                for (const arrayKey in desiredStateVariableValues.items) {
                    const index = Number(arrayKey);
                    if (!(index < items.length)) {
                        continue;
                    }
                    items[index] = convertValueToMathExpression(
                        desiredStateVariableValues.items[arrayKey],
                    ).tree;
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "value",
                            desiredValue: me.fromAst(valueOfItems(items)),
                        },
                    ],
                };
            },
        };

        return stateVariableDefinitions;
    }
}

/**
 * The items of the value of a list input, `tree`: those of a list (`1, 2`),
 * none for a blank or an empty list, and the value itself otherwise (one
 * item, which may be a tuple).
 */
export function itemsOfValue(tree) {
    if (tree === "＿") {
        return [];
    }
    if (Array.isArray(tree) && tree[0] === "list") {
        return tree.slice(1);
    }
    return [tree];
}

/** The value made of `items`, as `itemsOfValue` reads it. */
function valueOfItems(items) {
    if (items.length === 0) {
        return "＿";
    }
    if (items.length === 1) {
        return items[0];
    }
    return ["list", ...items];
}
