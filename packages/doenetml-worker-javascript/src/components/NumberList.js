import AuthoredValueList from "./abstract/AuthoredValueList";
import { plainComplex } from "../utils/math";
import { numberFromString } from "../utils/valueFunctions/number";

export default class NumberList extends AuthoredValueList {
    static componentType = "numberList";
    // Not a tag: the parser rewrites `<numberList>` to a `<list>` (#2678), and
    // this class is what a `<list>` of its type is made when the document
    // loads (`utils/dast/listTypesAtLoad.ts`).
    static excludeFromSchema = true;

    static componentDocs = {
        summary: "A list of numbers",
    };

    static listEntryComponentType = "number";

    static allowInSchemaAsComponent = ["number"];

    static listChildGroups = [
        {
            group: "numbers",
            componentTypes: ["number"],
        },
        {
            group: "maths",
            componentTypes: ["math"],
        },
    ];

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.unordered = {
            createComponentOfType: "boolean",
            createStateVariable: "unorderedPrelim",
            defaultValue: false,
            description:
                "Whether the order of items in this list should be treated as unordered (e.g. for matching).",
        };

        return attributes;
    }

    // A number is read from text as a `<number>` reads it.
    static parseTextPiece(text) {
        return plainComplex(numberFromString(text));
    }
}
