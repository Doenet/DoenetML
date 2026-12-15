/**
 * A `<styleDefinition>` that names style 0 (or a number below it) is an error
 * at its `styleNumber` attribute, decided when the document loads (`doenet-e0107`).
 * Style 0 is the page's text, which an author can't redefine: no palette or
 * style definition reaches it (INHERITANCE-1.5, #2695). A `styleNumber`
 * written with a reference (`styleNumber="$n"`) decides nothing at load; the
 * section's merge ignores such a definition when it does name style 0.
 */
import { codedDiagnostic } from "../diagnostics";
import type { DiagnosticRecord } from "@doenet/utils";
import type { UnflattenedAttribute } from "./intermediateTypes";

export function styleDefinitionStyleZeroDiagnostics({
    unflattenedAttributes,
    componentType,
}: {
    unflattenedAttributes: Record<string, UnflattenedAttribute>;
    componentType: string;
}): DiagnosticRecord[] {
    if (
        componentType !== "styleDefinition" ||
        !Object.prototype.hasOwnProperty.call(
            unflattenedAttributes,
            "styleNumber",
        )
    ) {
        return [];
    }
    const attribute = unflattenedAttributes.styleNumber;
    if (!attribute.children.every((child) => typeof child === "string")) {
        return [];
    }
    const text = attribute.children.join("").trim();
    const value = Number(text);
    if (text === "" || !Number.isFinite(value) || Math.round(value) > 0) {
        return [];
    }
    return [
        codedDiagnostic({
            type: "error",
            code: "doenet-e0107",
            args: { styleNumber: text },
            position: attribute.position,
            sourceDoc: attribute.sourceDoc,
        }),
    ];
}
