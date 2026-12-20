/**
 * Reference checks (`references` in a case's `expect`,
 * `docs/principles/README.md`, "Cases"): what a reference such as `$P.x` is,
 * asked of the loaded document. The runner declares each check to the core
 * when it makes it (`references`) and reads it with `showReference`, so the
 * case's source is loaded as written.
 */
import type { HeadlessComponent, HeadlessCore } from "@doenet/utils";

/** A reference check: the reference, and the element it is read from. */
export type ReferenceSite = { ref: string; at?: string };

/** A component a reference made, with the `value` read of it. */
export type MadeComponent = HeadlessComponent & { value?: unknown };

export type ActualDiagnostic = {
    code: string;
    level: string;
    marks: string;
    message: string;
};

/** The diagnostics the document reports, each marked in its source,
 * `doenetML`. Accessibility diagnostics are left out: no case says anything
 * about them. */
export async function diagnosticsInSource(
    core: HeadlessCore,
    doenetML: string,
): Promise<ActualDiagnostic[]> {
    const found: ActualDiagnostic[] = [];
    for (const d of await core.getDiagnostics()) {
        if (
            d.type === "accessibility" ||
            String(d.code ?? "").startsWith("doenet-a")
        ) {
            continue;
        }
        const marks = d.position
            ? doenetML.substring(
                  d.position.start.offset ?? 0,
                  d.position.end.offset ?? 0,
              )
            : "";
        found.push({
            code: d.code ?? "",
            level: d.type,
            marks,
            message: d.message ?? "",
        });
    }
    return found;
}
