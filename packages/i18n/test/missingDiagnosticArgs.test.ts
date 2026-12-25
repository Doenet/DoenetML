import { describe, expect, it } from "vitest";

import {
    CORE_MESSAGE_ONLY_CODES,
    DIAGNOSTIC_CODES,
    missingDiagnosticArgs,
} from "../src/diagnostics";

describe("missingDiagnosticArgs", () => {
    it("names the variables of an entry's text that the args don't supply", () => {
        expect(missingDiagnosticArgs("doenet-e0002")).toEqual([
            "componentType",
            "hasSuggestion",
        ]);
        expect(
            missingDiagnosticArgs("doenet-e0002", { componentType: "Award" }),
        ).toEqual(["hasSuggestion"]);
    });

    it("names a selector's variable, which falls to its default branch without one", () => {
        expect(
            missingDiagnosticArgs("doenet-e0002", {
                componentType: "Award",
                hasSuggestion: "false",
            }),
        ).toEqual([]);
        // The branch the selector takes decides what else is read.
        expect(
            missingDiagnosticArgs("doenet-e0002", {
                componentType: "Award",
                hasSuggestion: "true",
            }),
        ).toEqual(["suggestion"]);
    });

    it("counts a list's count as supplied with the list", () => {
        expect(
            missingDiagnosticArgs("doenet-i0001", {
                attributes: ["slope", "length"],
            }),
        ).toEqual([]);
    });

    it("is empty for a code the catalog doesn't answer", () => {
        expect(missingDiagnosticArgs("cells-bad-math")).toEqual([]);
        expect(missingDiagnosticArgs("toString")).toEqual([]);
    });
});

describe("CORE_MESSAGE_ONLY_CODES", () => {
    it("are each registry codes", () => {
        for (const code of CORE_MESSAGE_ONLY_CODES) {
            expect(
                Object.prototype.hasOwnProperty.call(DIAGNOSTIC_CODES, code),
                code,
            ).toBe(true);
        }
    });
});
