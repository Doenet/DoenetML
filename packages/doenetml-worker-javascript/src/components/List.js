import MathList from "./MathList";
import { COUNT_PROPERTIES_NOT_ON_LIST, LIST_TYPES } from "../utils/listTypes";

/**
 * `<list>`: the one tag for a list (D46 part 1). Its entry type is decided
 * when the document loads (`utils/dast/listTypesAtLoad.ts`): from a literal
 * `type`, else from the components in it, else math for text alone. The
 * component is then made the typed list of that type (`<mathList>`,
 * `<pointList>`, …), marked as written as `<list>`
 * (`doenetAttributes.writtenAs`), so every behavior is that list's, and
 * messages name `<list>`.
 *
 * This class is what the schema shows for `<list>`: every attribute any
 * typed list takes, with `type`, and only `numItems` among the count
 * properties. A `<list>` of components with no typed list (`<atom>`s,
 * `<p>`s) is not made one, and stays this class, built on a math list
 * (D46 part 2's objects and content are not lists of values yet).
 */
export default class List extends MathList {
    static componentType = "list";

    static componentDocs = {
        summary:
            "A list of maths, numbers, texts, booleans, points, vectors or intervals, of the type its `type` says or its items have",
    };

    static allowInSchemaAsComponent = Object.keys(LIST_TYPES);

    // the children a list of any type takes (a `<pointList>`'s constraints
    // too)
    static additionalSchemaChildren = [
        "string",
        "number",
        "text",
        "boolean",
        "point",
        "vector",
        "interval",
        "_constraint",
    ];

    static createAttributesObject() {
        const attributes = super.createAttributesObject();

        attributes.type = {
            createPrimitiveOfType: "string",
            // a tag name, matched exactly (D63.4); one in another case is
            // given the tag's spelling, with a warning, for now
            valueNamesComponentType: true,
            highlighted: true,
            description:
                "The type of the list's entries. Omit it and the entries are of the type of the components in the list, with text beside them read as that type; text alone is read as math.",
            validValues: [
                {
                    value: "math",
                    description: "A list of maths (the default for text).",
                },
                { value: "number", description: "A list of numbers." },
                { value: "text", description: "A list of texts." },
                { value: "boolean", description: "A list of booleans." },
                { value: "point", description: "A list of points." },
                { value: "vector", description: "A list of vectors." },
                { value: "interval", description: "A list of intervals." },
            ],
        };

        return attributes;
    }

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        // only `numItems` counts the entries of a `<list>`
        for (const name of COUNT_PROPERTIES_NOT_ON_LIST) {
            delete stateVariableDefinitions[name];
        }

        return stateVariableDefinitions;
    }
}
