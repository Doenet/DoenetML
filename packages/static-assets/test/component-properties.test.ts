import { describe, expect, it } from "vitest";
import schema from "../src/generated/doenet-schema.json";
import { propertiesOfTag } from "../src/component-properties";

describe("the table of component properties", () => {
    it("lists each type's properties as the schema does", () => {
        for (const element of schema.elements as any[]) {
            const expected = (element.properties ?? []).map((p: any) => [
                p.name,
                { type: p.type ?? "", isArray: p.isArray === true },
            ]);
            expect([...propertiesOfTag(element.name)!], element.name).toEqual(
                expected,
            );
        }
    });

    it("knows no type the schema does not list", () => {
        expect(propertiesOfTag("notAComponent")).toBeUndefined();
        expect(propertiesOfTag("constructor")).toBeUndefined();
    });
});
