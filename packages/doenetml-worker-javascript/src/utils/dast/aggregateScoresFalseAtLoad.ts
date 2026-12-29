/**
 * `aggregateScores="false"` on a container whose `sectionWideCheckWork` is
 * on: the check work aggregates its answers' scores whatever this says, so
 * the attribute does nothing, a warning at it (`doenet-w0272`, #4373).
 * Only literal attributes are read.
 */
import { codedDiagnostic } from "../diagnostics";
import type { DiagnosticRecord } from "@doenet/utils";
import type { UnflattenedAttribute } from "./intermediateTypes";

function literal(attribute: UnflattenedAttribute | undefined): string | null {
    if (attribute === undefined) {
        return null;
    }
    const children: unknown[] = (attribute as any).children ?? [];
    if (!children.every((child) => typeof child === "string")) {
        return null;
    }
    return (children as string[]).join("").trim().toLowerCase();
}

export function aggregateScoresFalseDiagnostics({
    unflattenedAttributes,
}: {
    unflattenedAttributes: Record<string, UnflattenedAttribute>;
}): DiagnosticRecord[] {
    const find = (names: string[]) =>
        Object.entries(unflattenedAttributes).find(([name]) =>
            names.includes(name.toLowerCase()),
        )?.[1];
    const aggregate = find(["aggregatescores"]);
    if (literal(aggregate) !== "false") {
        return [];
    }
    const checkWork = literal(
        find(["sectionwidecheckwork", "documentwidecheckwork"]),
    );
    if (checkWork !== "" && checkWork !== "true") {
        return [];
    }
    return [
        codedDiagnostic({
            type: "warning",
            code: "doenet-w0272",
            position: aggregate!.position,
            sourceDoc: aggregate!.sourceDoc,
        }),
    ];
}
