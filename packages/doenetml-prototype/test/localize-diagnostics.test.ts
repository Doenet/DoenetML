/**
 * `localizeDiagnostics` (`src/state/instance.ts`): what both the host's
 * diagnostics callback and the page's `returnDiagnostics1` get, each
 * message in the chrome's language (#3997).
 */
import type { DiagnosticRecord } from "@doenet/utils";
import { describe, expect, it } from "vitest";
import {
    localizeDiagnostics,
    type DoenetInstance,
} from "../src/state/instance";

const records = [
    { type: "error", message: "Invalid", code: "x" },
    { type: "warning", message: "Kept" },
] as unknown as DiagnosticRecord[];

describe("localizeDiagnostics", () => {
    it("formats each message, keeping a record the formatter leaves as it was", () => {
        const instance = {
            formatDiagnostic: (d: DiagnosticRecord) =>
                d.message === "Invalid" ? "No válido" : d.message,
        } as unknown as DoenetInstance;
        const out = localizeDiagnostics(instance, records);
        expect(out[0]).toEqual({ ...records[0], message: "No válido" });
        expect(out[1]).toBe(records[1]);
    });

    it("gives the records as they came with no formatter", () => {
        expect(localizeDiagnostics({} as DoenetInstance, records)).toBe(
            records,
        );
    });
});
