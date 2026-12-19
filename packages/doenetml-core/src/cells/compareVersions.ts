/**
 * Whether an edit of a published activity is safe for every student
 * (ADR 0017): their saved state then carries over exactly. A host asks
 * before it publishes the new version, as doenet.org's publish dialog and
 * the editor do (#2954).
 */
import { compare_versions_json } from "@doenet/cells-core/pkg/cells_wasm.js";
import { encodeDast } from "@doenet/cells-core/cdast-encode";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import {
    initCellsCore,
    resetCellsCore,
    takeCellsPanicMessage,
} from "../../../doenetml-worker/src/cells/loadCellsCore";
import type { LoadCoreOptions } from "./core";

/** One input failing one condition of the edit check (ADR 0017, step 4). */
export type EditFailure = {
    /** The input's key, in the new version's names (`g.p`). */
    key: string;
    /** Which condition it fails: 1, the input itself is unchanged; 2, what
     * it reads and what reads it are derived as before; 3, a new input
     * reads no old state. */
    condition: 1 | 2 | 3;
    /** Its DAST node in the new version, if it has one. */
    node: number | null;
    /** Its DAST node in the published version, if it had one. */
    oldNode: number | null;
    /** How it fails, as an English phrase ("removed"). */
    reason: string;
};

/** What `compareVersions` finds. */
export type EditReport = {
    /** Whether every student's saved state carries over exactly. */
    safe: boolean;
    /** Each input failing a condition; empty when the edit is safe. */
    failures: EditFailure[];
    /** Why the versions could not be compared: either does not load under
     * this release. The edit is then not safe. */
    error?: string;
};

/**
 * Whether publishing `newSource` over `oldSource` is safe for every
 * student, and if not, which inputs fail which condition. `renames` are the
 * `[oldKey, newKey]` pairs an editor recorded as it renamed elements; a key
 * under a renamed one is renamed with it. The comparison reads the sources
 * alone and evaluates nothing. It instantiates the cells core once per
 * thread, as `loadCore` does, and then runs synchronously.
 */
export async function compareVersions(
    oldSource: string,
    newSource: string,
    renames: [oldKey: string, newKey: string][] = [],
    options: LoadCoreOptions = {},
): Promise<EditReport> {
    await initCellsCore(options.wasm);
    let json: string;
    try {
        json = compare_versions_json(
            dastBytes(oldSource),
            dastBytes(newSource),
            JSON.stringify(renames),
        );
    } catch (e) {
        const panic = takeCellsPanicMessage();
        if (panic !== undefined) {
            // A panic leaves the instance unusable; the next caller gets a
            // fresh one.
            resetCellsCore();
            throw Error(`The cells core panicked comparing versions: ${panic}`);
        }
        return {
            safe: false,
            failures: [],
            error: e instanceof Error ? e.message : String(e),
        };
    }
    return JSON.parse(json) as EditReport;
}

/** `source` parsed and normalized as a load does, in the core's wire
 * format: binary, or JSON for a source with a parser error, whose message
 * the binary format does not carry (ADR 0096). */
function dastBytes(source: string): Uint8Array {
    const dast = normalizeDocumentDast(lezerToDast(source));
    return (
        encodeDast(dast, { refuseParserErrors: true }) ??
        new TextEncoder().encode(JSON.stringify(dast))
    );
}
