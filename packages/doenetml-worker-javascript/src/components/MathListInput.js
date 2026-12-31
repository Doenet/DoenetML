import MathInput from "./MathInput";
import me from "math-expressions";
import { convertValueToMathExpression } from "@doenet/utils";
import { returnNumberDisplayAttributeComponentShadowing } from "../utils/numberDisplay";

/**
 * `<mathInput list>`: a math input whose value is a list of maths (LISTS-1.7, #2709 item 2). `list` is a literal attribute, so whether an input is one
 * is decided when the document loads (TYPES-2.1): a `<mathInput list>` is made
 * this class (`utils/dast/listInputsAtLoad.ts`), marked as written as
 * `<mathInput>` (`doenetAttributes.writtenAs`), so messages name
 * `<mathInput>`.
 *
 * The reader types the items separated by commas (`1, 2, 3`), in one field,
 * as in any `<mathInput>`. Its value (REFERENCES-1.3) is the list of the items
 * (`items`), a `<list type="math">`: `$mi` is that list, `$mi[2]` an item
 * and `$mi.numItems` how many there are. A blank input is a list of none.
 * It binds to a list: `<mathInput list>$l</mathInput>` shows the items of
 * `l`, and what the reader enters is written back to the list, as
 * `<updateValue target="$l">` writes it (ACTIONS-1.4): any number of items when the
 * list's entries are its own, the same number otherwise. Its `value` is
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

    // a bare reference is the list of the items (REFERENCES-1.3), and an index
    // picks one (NAMES-1.3)
    static variableForImplicitProp = "items";
    static variableForIndexAsProp = "items";
    // its value is a list of maths, read so at load
    // (`namesList` in `collectionsAtLoad.ts`, `itemReader` in
    // `reorderedItemsAtLoad.ts`)
    static valueListEntryType = "math";

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        // Bound to a list (`<mathInput list>$l</mathInput>`, `bindValueTo`),
        // what is entered is the list written as a whole (INTERACTION-1.7, as
        // `<updateValue target="$l">` would write it): the bound math is one
        // list (`listContent`), written as a whole (`oneListWrite` of the
        // math, `wholeListWrite` of the list). A list whose entries are its
        // own (literal pieces, or none) takes any number of items; one whose
        // whole content is one list passes it to that list (ACTIONS-1.4);
        // one whose entries come from elsewhere takes the same number, written to each
        // entry through where it comes from; a `<sequence>`, `<collect>` or
        // fixed list takes none. A list that refuses makes the input snap
        // back (INTERACTION-1.7). (A list of one item never takes the whole list as
        // its item, a math holding several values, LISTS-1.7.)
        const value = stateVariableDefinitions.value;
        const valueDependencies = value.returnDependencies;
        value.returnDependencies = function (args) {
            const dependencies = valueDependencies.call(this, args);
            for (const name of ["mathChild", "bindValueTo"]) {
                dependencies[name] = {
                    ...dependencies[name],
                    variableNames: [
                        ...dependencies[name].variableNames,
                        "listContent",
                        "oneListWrite",
                    ],
                    variablesOptional: true,
                };
            }
            dependencies.ownContent = {
                dependencyType: "doenetAttribute",
                attributeName: "ownContent",
            };
            return dependencies;
        };
        const valueInverse = value.inverseDefinition;
        value.inverseDefinition = function (args) {
            const { dependencyValues, desiredStateVariableValues } = args;
            const name =
                dependencyValues.mathChild.length > 0
                    ? "mathChild"
                    : dependencyValues.bindValueTo
                      ? "bindValueTo"
                      : undefined;
            const bound =
                name === "mathChild"
                    ? dependencyValues.mathChild[0]
                    : dependencyValues.bindValueTo;
            const listContent = bound?.stateValues.listContent;
            // Bound to a math that is one value (`bindValueTo="$m"` of
            // `<math name="m">1</math>`), several items would make it hold
            // a list, which a math can't (LISTS-1.7): the input snaps back
            // (INTERACTION-1.7), as `<updateValue target="$m">` given several values
            // can't apply (ACTIONS-1.4). Its own content takes any count.
            if (
                !listContent &&
                bound &&
                !dependencyValues.ownContent &&
                itemsOfValue(bound.stateValues.value?.tree ?? "\uff3f")
                    .length <= 1 &&
                itemsOfValue(
                    convertValueToMathExpression(
                        desiredStateVariableValues.value,
                    ).tree,
                ).length > 1
            ) {
                return { success: false };
            }
            if (listContent) {
                const items = itemsOfValue(
                    convertValueToMathExpression(
                        desiredStateVariableValues.value,
                    ).tree,
                );
                if (!("oneListWrite" in bound.stateValues)) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        { setDependency: "valueChanged", desiredValue: true },
                        {
                            setDependency: "immediateValueChanged",
                            desiredValue: true,
                        },
                        {
                            setDependency: name,
                            desiredValue: items.map((tree) => me.fromAst(tree)),
                            // `oneListWrite`
                            variableIndex: 2,
                            ...(name === "mathChild" ? { childIndex: 0 } : {}),
                        },
                    ],
                };
            }
            return valueInverse.call(this, args);
        };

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
                workspace,
            }) {
                // One change can write several items in separate calls (a
                // math bound to `$mi` writes each item it reads), each of
                // which sets the whole value: keep the items written so far
                // in this change, so a later call does not undo them.
                workspace.items ??= {};
                Object.assign(
                    workspace.items,
                    desiredStateVariableValues.items,
                );
                const items = [
                    ...itemsOfValue(globalDependencyValues.value.tree),
                ];
                for (const arrayKey in workspace.items) {
                    const index = Number(arrayKey);
                    if (!(index < items.length)) {
                        continue;
                    }
                    items[index] = convertValueToMathExpression(
                        workspace.items[arrayKey],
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

        // The list written as a whole by a list whose whole content is
        // this input's list (`<mathList>$mi</mathList>` bound by another
        // list input, ACTIONS-1.4): any number of items, as typed here.
        stateVariableDefinitions.wholeListWrite = {
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                    onlyToSetInInverseDefinition: true,
                },
            }),
            definition: () => ({ setValue: { wholeListWrite: true } }),
            inverseDefinition({ desiredStateVariableValues }) {
                const desired = desiredStateVariableValues.wholeListWrite;
                if (!Array.isArray(desired)) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "value",
                            desiredValue: me.fromAst(
                                valueOfItems(
                                    desired.map(
                                        (item) =>
                                            convertValueToMathExpression(item)
                                                .tree,
                                    ),
                                ),
                            ),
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
