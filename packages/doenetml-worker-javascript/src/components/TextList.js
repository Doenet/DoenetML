import AuthoredValueList from "./abstract/AuthoredValueList";

export default class TextList extends AuthoredValueList {
    static componentType = "textList";
    // Not a tag: the parser rewrites `<textList>` to a `<list>` (#2678), and
    // this class is what a `<list>` of its type is made when the document
    // loads (`utils/dast/listTypesAtLoad.ts`).
    static excludeFromSchema = true;

    static componentDocs = {
        summary: "A list of texts",
    };

    static listEntryComponentType = "text";

    static allowInSchemaAsComponent = ["text"];

    static listChildGroups = [
        {
            group: "texts",
            componentTypes: ["text"],
        },
    ];

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.unordered = {
            description:
                "Whether the order of items should be treated as unordered.",
            createComponentOfType: "boolean",
            createStateVariable: "unorderedPrelim",
            defaultValue: false,
        };

        return attributes;
    }

    static parseTextPiece(text) {
        return text;
    }
}
