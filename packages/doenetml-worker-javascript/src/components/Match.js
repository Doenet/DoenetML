import Group from "./Group";
import { codedDiagnostic } from "../utils/diagnostics";

/**
 * A grouping inside a `<matching>`: the `<premise>`s in it are correctly
 * matched to the `<response>` in it. A `<match>` with a response and no
 * premise makes that response a distractor; one with premises and no
 * response makes them distractors.
 *
 * A `<match>` is a composite, like `<group>`: it is replaced by its own
 * premises and response, so the `<matching>` sees (and renders) them as its
 * children. Each replacement is tagged with a `matchGroup` (the match's
 * component index) so the matching knows which premises go with which
 * response. Only the first response is tagged; any others are distractors.
 */
export default class Match extends Group {
    static componentType = "match";

    static componentDocs = {
        summary:
            "Groups `<premise>`s with the `<response>` they correctly match, inside a `<matching>`",
        docsSlug: "matching",
    };

    static allowInSchemaAnywhere = false;
    static inSchemaOnlyInheritAs = [];
    static additionalSchemaChildren = ["premise", "response"];

    static async createSerializedReplacements(args) {
        const result = await super.createSerializedReplacements(args);
        const matchGroup = args.component.componentIdx;
        const diagnostics = [...(result.diagnostics ?? [])];

        let numResponses = 0;
        for (const repl of result.replacements ?? []) {
            if (
                typeof repl !== "object" ||
                (repl.componentType !== "premise" &&
                    repl.componentType !== "response")
            ) {
                continue;
            }
            if (repl.componentType === "response") {
                numResponses++;
                if (numResponses > 1) {
                    continue;
                }
            }
            repl.attributes = {
                ...(repl.attributes ?? {}),
                matchGroup: {
                    type: "primitive",
                    name: "matchGroup",
                    primitive: { type: "number", value: matchGroup },
                },
            };
        }
        if (numResponses > 1) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0231",
                    position: args.component.position,
                    sourceDoc: args.component.sourceDoc,
                }),
            );
        }

        return { ...result, diagnostics };
    }
}
