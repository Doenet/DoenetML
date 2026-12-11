import Group from "./Group";
import { codedDiagnostic } from "../utils/diagnostics";
import {
    declaredModuleAttributeNames,
    moduleAttributesWritten,
} from "../utils/moduleAttributeNames";

export default class Module extends Group {
    static componentType = "module";

    static componentDocs = {
        summary:
            "A reusable group with parameterized attributes; can be copied elsewhere with new parameter values",
    };

    // The attributes a `<module>` has beyond its own are those its
    // `<moduleAttributes>` declare, which only its children say.
    static acceptAnyAttribute = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        delete attributes.styleNumber;

        return attributes;
    }

    static async createSerializedReplacements(args) {
        const result = await super.createSerializedReplacements(args);
        return {
            ...result,
            diagnostics: [
                ...(result.diagnostics ?? []),
                ...(await attributesTheModuleDoesNotHave(args.component)),
            ],
        };
    }
}

/**
 * An attribute written on a `<module>`, plainly or on a `copy` or
 * `copyWithState` of one, that is neither the module's own nor one its
 * `<moduleAttributes>` declares, is the error `doenet-e0004` at the
 * attribute (DIAGNOSTICS-2.8), as on any other tag, and does nothing. (One declared in
 * another case still sets it for now, with `doenet-w0197`, which
 * `<moduleAttributes>` reports.) An `extend` reports its own
 * (`extendIgnoresAttributesAndChildren` in `Copy.js`), as it shows the same
 * module, which is not given them.
 */
async function attributesTheModuleDoesNotHave(component) {
    const written = Object.keys(component.attributes).filter(
        (name) =>
            component.attributes[name]?.type === "unresolved" &&
            !name.includes(":"),
    );
    if (written.length === 0) {
        return [];
    }
    const { writtenFor } = moduleAttributesWritten({
        written,
        declared: declaredModuleAttributeNames(
            await component.state.serializedChildren.value,
        ),
    });
    const setsOne = new Set(writtenFor.values());
    return written
        .filter((name) => !setsOne.has(name))
        .map((attribute) =>
            codedDiagnostic({
                type: "error",
                code: "doenet-e0004",
                args: {
                    attribute,
                    componentType: "module",
                    suggestion: "",
                    hasSuggestion: "false",
                },
                position:
                    component.attributes[attribute].position ??
                    component.position,
                sourceDoc:
                    component.attributes[attribute].sourceDoc ??
                    component.sourceDoc,
            }),
        );
}
