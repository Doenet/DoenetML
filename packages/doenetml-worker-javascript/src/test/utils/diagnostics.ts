import { expect } from "vitest";
import {
    AccessibilityRecord,
    ErrorRecord,
    InfoRecord,
    WarningRecord,
    isAccessibilityRecord,
    isErrorRecord,
    isInfoRecord,
    isWarningRecord,
} from "@doenet/utils";

type DiagnosticsByType = {
    readonly errors: ErrorRecord[];
    readonly warnings: WarningRecord[];
    readonly infos: InfoRecord[];
    readonly accessibility: AccessibilityRecord[];
};

export function getDiagnosticsByType(core: any): DiagnosticsByType {
    return {
        get errors() {
            return core.core!.diagnostics.filter(isErrorRecord);
        },
        get warnings() {
            return core.core!.diagnostics.filter(isWarningRecord);
        },
        get infos() {
            return core.core!.diagnostics.filter(isInfoRecord);
        },
        get accessibility() {
            return core.core!.diagnostics.filter(isAccessibilityRecord);
        },
    };
}

/**
 * The typed list tags (`<mathList>`, `<pointList>`, …), which the parser
 * rewrites to a `<list>`, each with a deprecation warning (`doenet-w0267`).
 */
export const TYPED_LIST_TAG_PATTERN =
    /<(math|number|text|boolean|point|vector|interval|tuple)List\b/g;

/**
 * The deprecation warning of each typed list tag written in `doenetML`, one
 * `doenet-w0267` per tag: what a test that writes a typed list tag expects
 * beside the diagnostics it is about.
 */
export function typedListTagDeprecations(doenetML: string): string[] {
    return [...doenetML.matchAll(TYPED_LIST_TAG_PATTERN)].map(
        () => "doenet-w0267",
    );
}

/**
 * `records` but the deprecations of the typed list tags written in
 * `doenetML`, which are checked here: one `doenet-w0267` for each typed list
 * tag written, and no other. For a test about other diagnostics, in a
 * document that writes typed list tags.
 */
export function besideTypedListTagDeprecations<T extends { code?: string }>(
    records: T[],
    doenetML: string,
): T[] {
    expect(
        records
            .filter((record) => record.code === "doenet-w0267")
            .map((record) => record.code),
        "the deprecation of each typed list tag",
    ).eqls(typedListTagDeprecations(doenetML));
    return records.filter((record) => record.code !== "doenet-w0267");
}

/**
 * `getDiagnosticsByType`, but its `warnings` checked and returned by
 * `besideTypedListTagDeprecations`: as live as `getDiagnosticsByType`, for a
 * test about other diagnostics, in a document that writes typed list tags.
 */
export function getDiagnosticsBesideTypedListTagDeprecations(
    core: any,
    doenetML: string,
): DiagnosticsByType {
    const all = getDiagnosticsByType(core);
    return {
        get errors() {
            return all.errors;
        },
        get warnings() {
            return besideTypedListTagDeprecations(all.warnings, doenetML);
        },
        get infos() {
            return all.infos;
        },
        get accessibility() {
            return all.accessibility;
        },
    };
}

/**
 * `records` but the deprecations of the typed list tags, each checked to be
 * one: for a test about other diagnostics, where the DoenetML it loaded is
 * not at hand (`besideTypedListTagDeprecations` also checks their number).
 */
export function withoutTypedListTagDeprecations<
    T extends { code?: string; message?: string },
>(records: T[]): T[] {
    for (const record of records) {
        if (record.code === "doenet-w0267") {
            expect(record.message).toMatch(
                /^\[deprecation\] `<(math|number|text|boolean|point|vector|interval|tuple)List>` is deprecated/,
            );
        }
    }
    return records.filter((record) => record.code !== "doenet-w0267");
}
