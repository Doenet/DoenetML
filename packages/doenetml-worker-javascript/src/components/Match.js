import BaseComponent from "./abstract/BaseComponent";

/**
 * A grouping inside a `<matching>`: the `<premise>`s in it are correctly
 * matched to the `<response>` in it. A `<match>` with a response and no
 * premise makes that response a distractor; one with premises and no
 * response makes them distractors.
 *
 * A `<match>` never reaches the renderer: the `<matching>` unwraps it when
 * the document loads, tagging its premises and response with a shared
 * `matchGroup`. This class exists so the type parses and appears in the
 * schema.
 */
export default class Match extends BaseComponent {
    static componentType = "match";

    static componentDocs = {
        summary:
            "Groups `<premise>`s with the `<response>` they correctly match, inside a `<matching>`",
        docsSlug: "matching",
    };
    static rendererType = undefined;

    static inSchemaOnlyInheritAs = [];

    static returnChildGroups() {
        return [
            {
                group: "premises",
                componentTypes: ["premise"],
            },
            {
                group: "responses",
                componentTypes: ["response"],
            },
        ];
    }
}
