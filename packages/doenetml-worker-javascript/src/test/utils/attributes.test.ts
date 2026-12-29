import { describe, expect, it } from "vitest";
import {
    preprocessAttributesObject,
    validateListItemsAgainstValidValues,
} from "../../utils/attributes";
import type { AttributeDefinition } from "../../utils/dast/types";

describe("preprocessAttributesObject @group4", () => {
    it(
        "lower-cases each validValues entry's value when toLowerCase is set, without touching descriptions",
        { tags: ["internal"] },
        () => {
            const attrs: Record<string, AttributeDefinition<unknown>> = {
                mode: {
                    toLowerCase: true,
                    validValues: [
                        { value: "Block", description: "Block Display Mode." },
                        {
                            value: "Inline",
                            description: "Inline With Surrounding Text.",
                        },
                    ],
                },
            };

            const result = preprocessAttributesObject(attrs);

            expect(result.mode.validValues).toEqual([
                { value: "block", description: "Block Display Mode." },
                {
                    value: "inline",
                    description: "Inline With Surrounding Text.",
                },
            ]);
        },
    );

    it(
        "lower-cases defaultValue, valueForTrue, and valueForFalse when toLowerCase is set",
        { tags: ["internal"] },
        () => {
            const attrs: Record<string, AttributeDefinition<unknown>> = {
                flag: {
                    toLowerCase: true,
                    defaultValue: "OFF",
                    valueForTrue: "ON",
                    valueForFalse: "OFF",
                    validValues: [
                        { value: "ON", description: "Turned on." },
                        { value: "OFF", description: "Turned off." },
                    ],
                },
            };

            const result = preprocessAttributesObject(attrs);

            expect(result.flag.defaultValue).toBe("off");
            expect(result.flag.valueForTrue).toBe("on");
            expect(result.flag.valueForFalse).toBe("off");
            expect(result.flag.validValues).toEqual([
                { value: "on", description: "Turned on." },
                { value: "off", description: "Turned off." },
            ]);
        },
    );

    it(
        "lower-cases an array defaultValue item-wise, keeping it an array",
        { tags: ["internal"] },
        () => {
            // A list-valued attribute's default is a list; stringifying it would
            // hand every consumer a comma-joined string instead.
            const attrs: Record<string, AttributeDefinition<unknown>> = {
                stats: {
                    toLowerCase: true,
                    defaultValue: ["Default", "MEAN"],
                    validValues: [
                        { value: "Default", description: "The default set." },
                        { value: "MEAN", description: "The mean." },
                    ],
                },
            };

            const result = preprocessAttributesObject(attrs);

            expect(result.stats.defaultValue).toEqual(["default", "mean"]);
        },
    );

    it(
        "leaves validValues casing intact when toLowerCase is not set",
        { tags: ["internal"] },
        () => {
            const attrs: Record<string, AttributeDefinition<unknown>> = {
                mode: {
                    validValues: [
                        {
                            value: "CamelCase",
                            description: "Original casing.",
                        },
                        {
                            value: "PascalCase",
                            description: "Preserved Casing.",
                        },
                    ],
                },
            };

            const result = preprocessAttributesObject(attrs);

            expect(result.mode.validValues).toEqual([
                { value: "CamelCase", description: "Original casing." },
                { value: "PascalCase", description: "Preserved Casing." },
            ]);
        },
    );

    it(
        "throws when a validValues entry is a bare string (plain-JS bypass of the type contract)",
        { tags: ["internal"] },
        () => {
            const attrs: Record<string, AttributeDefinition<unknown>> = {
                mode: {
                    // Cast — the type system forbids this, but a plain-JS
                    // component declaration could still slip through.
                    validValues: ["block"] as unknown as {
                        value: string;
                        description: string;
                    }[],
                },
            };

            expect(() => preprocessAttributesObject(attrs)).toThrow(
                /Invalid validValues entry for attribute `mode`/,
            );
        },
    );

    it(
        "throws when a suggestedValues entry is a bare string",
        { tags: ["internal"] },
        () => {
            // The non-enforcing list is held to the same shape as the enforcing
            // one, so neither can be the value list nothing checks.
            const attrs: Record<string, AttributeDefinition<unknown>> = {
                lang: {
                    suggestedValues: ["es"] as unknown as {
                        value: string;
                        description: string;
                    }[],
                },
            };

            expect(() => preprocessAttributesObject(attrs)).toThrow(
                /Invalid suggestedValues entry for attribute `lang`/,
            );
        },
    );
});

describe("validateListItemsAgainstValidValues @group4", () => {
    const validValues = [
        { value: "top", description: "Align to the top." },
        { value: "middle", description: "Center." },
        { value: "bottom", description: "Align to the bottom." },
    ];

    it(
        "keeps all items when every item is allowed",
        { tags: ["internal"] },
        () => {
            const result = validateListItemsAgainstValidValues({
                items: ["top", "bottom", "middle"],
                validValues,
                attribute: "vAligns",
            });
            expect(result.value).toEqual(["top", "bottom", "middle"]);
            expect(result.diagnostics).toEqual([]);
        },
    );

    it(
        "drops invalid items and reports them in a single diagnostic",
        { tags: ["internal"] },
        () => {
            const result = validateListItemsAgainstValidValues({
                items: ["top", "sideways", "bottom", "diagonal"],
                validValues,
                attribute: "vAligns",
            });
            expect(result.value).toEqual(["top", "bottom"]);
            expect(result.diagnostics).toHaveLength(1);
            expect(result.diagnostics[0].type).toBe("info");
            expect(result.diagnostics[0].message).toContain("`sideways`");
            expect(result.diagnostics[0].message).toContain("`diagonal`");
            expect(result.diagnostics[0].message).toContain("vAligns");
            // The runtime diagnostic does not enumerate the allowed values (that
            // would show the lower-cased copy when toLowerCase is set); the
            // canonical-cased list lives in the schema-driven editor surfaces.
            expect(result.diagnostics[0].message).not.toContain("`middle`");
        },
    );

    it(
        "uses singular wording for a single invalid item",
        { tags: ["internal"] },
        () => {
            const result = validateListItemsAgainstValidValues({
                items: ["top", "sideways"],
                validValues,
                attribute: "vAligns",
            });
            expect(result.value).toEqual(["top"]);
            expect(result.diagnostics[0].message).toContain("Invalid value `");
            expect(result.diagnostics[0].message).not.toContain(
                "Invalid values",
            );
        },
    );

    it(
        "lower-cases and trims items before matching when toLowerCase is set",
        { tags: ["internal"] },
        () => {
            const result = validateListItemsAgainstValidValues({
                items: ["  TOP ", "Middle"],
                validValues,
                toLowerCase: true,
                attribute: "vAligns",
            });
            expect(result.value).toEqual(["top", "middle"]);
            expect(result.diagnostics).toEqual([]);
        },
    );

    it(
        "does not lower-case when toLowerCase is not set",
        { tags: ["internal"] },
        () => {
            const result = validateListItemsAgainstValidValues({
                items: ["TOP", "top"],
                validValues,
                attribute: "vAligns",
            });
            expect(result.value).toEqual(["top"]);
            expect(result.diagnostics).toHaveLength(1);
            expect(result.diagnostics[0].message).toContain("`TOP`");
        },
    );

    it(
        "trims items even when toLowerCase is not set",
        { tags: ["internal"] },
        () => {
            const result = validateListItemsAgainstValidValues({
                items: ["  top  ", "bottom"],
                validValues,
                attribute: "vAligns",
            });
            expect(result.value).toEqual(["top", "bottom"]);
            expect(result.diagnostics).toEqual([]);
        },
    );

    it(
        "treats non-string items as invalid and echoes the original value",
        { tags: ["internal"] },
        () => {
            const result = validateListItemsAgainstValidValues({
                items: ["top", 5, null],
                validValues,
                attribute: "vAligns",
            });
            expect(result.value).toEqual(["top"]);
            expect(result.diagnostics).toHaveLength(1);
            expect(result.diagnostics[0].message).toContain("`5`");
            expect(result.diagnostics[0].message).toContain("`null`");
        },
    );

    it(
        "returns an empty result with no diagnostics for an empty list",
        { tags: ["internal"] },
        () => {
            const result = validateListItemsAgainstValidValues({
                items: [],
                validValues,
                attribute: "vAligns",
            });
            expect(result.value).toEqual([]);
            expect(result.diagnostics).toEqual([]);
        },
    );
});
