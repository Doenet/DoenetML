/**
 * An `<award>`'s `credit` written as text that is no number
 * (`credit="abc"`): it gives no credit, so a warning at the attribute
 * (`doenet-w0271`, #3734). A number written as math (`1/6`) is one, and
 * `true` and `false` are a boolean credit, 1 or 0; text holding a
 * comparison (`$x > 2`) or a reference is read as the core reads it.
 */
import me from "math-expressions";
import { codedDiagnostic } from "../diagnostics";
import type { DiagnosticRecord } from "@doenet/utils";
import type { UnflattenedAttribute } from "./intermediateTypes";

export function creditNotANumberDiagnostics({
    unflattenedAttributes,
}: {
    unflattenedAttributes: Record<string, UnflattenedAttribute>;
}): DiagnosticRecord[] {
    const attribute = Object.entries(unflattenedAttributes).find(
        ([name]) => name.toLowerCase() === "credit",
    )?.[1];
    if (attribute === undefined) {
        return [];
    }
    const children: unknown[] = (attribute as any).children ?? [];
    if (!children.every((child) => typeof child === "string")) {
        return [];
    }
    const text = (children as string[]).join("").trim();
    if (
        text === "" ||
        /[<>=≠≤≥]/.test(text) ||
        ["true", "false"].includes(text.toLowerCase())
    ) {
        return [];
    }
    let value: unknown = null;
    try {
        value = me.fromText(text).evaluate_to_constant();
    } catch {
        value = null;
    }
    if (typeof value === "number" && Number.isFinite(value)) {
        return [];
    }
    return [
        codedDiagnostic({
            type: "warning",
            code: "doenet-w0271",
            args: { value: text, componentType: "award" },
            position: attribute.position,
            sourceDoc: attribute.sourceDoc,
        }),
    ];
}
