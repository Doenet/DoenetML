import { describe, expect, it } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { cellsDiagnosticRecord, cellsDiagnosticRecords } from "./diagnostics";
import { dastNodes } from "./dastNodes";

const position = (start: number, end: number) => ({
    start: { line: 1, column: start + 1, offset: start },
    end: { line: 1, column: end + 1, offset: end },
});

// `<list type="Text">a b</list>`: the element, and its `type` attribute.
const list = {
    type: "element",
    name: "list",
    attributes: {
        type: {
            type: "attribute",
            name: "type",
            children: [],
            position: position(6, 17),
        },
    },
    children: [],
    position: position(0, 29),
};

describe("a cells diagnostic's position", () => {
    it("marks the attribute it names", () => {
        const record = cellsDiagnosticRecord(
            {
                kind: "warning",
                code: "doenet-w0197",
                message: "m",
                node: 0,
                attribute: "type",
            },
            [list],
            undefined,
        );
        expect(record.position).toEqual(position(6, 17));
    });

    it("marks the element without one, or where the attribute has no position", () => {
        const plain = {
            kind: "warning" as const,
            code: "c",
            message: "m",
            node: 0,
        };
        expect(
            cellsDiagnosticRecord(plain, [list], undefined).position,
        ).toEqual(position(0, 29));
        expect(
            cellsDiagnosticRecord(
                { ...plain, attribute: "name" },
                [list],
                undefined,
            ).position,
        ).toEqual(position(0, 29));
    });
});

describe("a cells diagnostic's attribute, written in two cases", () => {
    // `<p name="a" NAME="b">Hello</p>`: `name` and an unknown `NAME`.
    const p = {
        type: "element",
        name: "p",
        attributes: {
            name: {
                type: "attribute",
                name: "name",
                children: [],
                position: position(3, 11),
            },
            NAME: {
                type: "attribute",
                name: "NAME",
                children: [],
                position: position(12, 20),
            },
        },
        children: [],
        position: position(0, 30),
    };
    const at = (attribute: string) =>
        cellsDiagnosticRecord(
            {
                kind: "error",
                code: "cells-unsupported-attribute",
                message: "m",
                node: 0,
                attribute,
            },
            [p],
            undefined,
        ).position;

    it("marks the one written as it names it (#5094)", () => {
        expect(at("NAME")).toEqual(position(12, 20));
        expect(at("name")).toEqual(position(3, 11));
    });

    it("marks one written in another case when none is written as it names it", () => {
        expect(at("Name")).toEqual(position(3, 11));
    });
});

describe("a cells diagnostic's args", () => {
    it("keeps a list as a list, for the viewer to join in its language (CORE-REQUESTS row 94)", () => {
        const record = cellsDiagnosticRecord(
            {
                // as the core sends it (segment.rs): a warning, with the
                // current core's code
                kind: "warning",
                code: "doenet-i0001",
                message: "slope and length are ignored",
                args: { attributes: ["slope", "length"], first: "x" },
            },
            [],
            undefined,
        );
        expect(record.args).toEqual({
            attributes: ["slope", "length"],
            first: "x",
        });
    });

    it("marks each entry that is half an expression where it stands (LISTS-1.6, #4704)", () => {
        const marked = (source: string, texts: string[]) => {
            const dast = normalizeDocumentDast(lezerToDast(source));
            const node = dastNodes(dast).findIndex(
                (n: any) => n?.name === "list",
            );
            return cellsDiagnosticRecords(
                texts.map((text) => ({
                    kind: "warning",
                    code: "cells-missing-operand",
                    message: text,
                    node,
                    args: { text },
                })),
                dast,
                source,
            ).map(({ position }) => [
                source.slice(position!.start.offset, position!.end.offset),
                position!.start,
            ]);
        };
        expect(
            marked("<list>3/4 / 𝑥,\n  / 1/ 5</list>", ["/", "/", "1/"]),
        ).toEqual([
            ["/", { line: 1, column: 11, offset: 10 }],
            ["/", { line: 2, column: 3, offset: 18 }],
            ["1/", { line: 2, column: 5, offset: 20 }],
        ]);
        // One that is all there is marks its tag, as a math's does.
        expect(marked("<list>8/</list>", ["8/"])).toEqual([
            ["<list>8/</list>", { line: 1, column: 1, offset: 0 }],
        ]);
        // One that isn't written as it is read marks the list.
        const coded = "<list>3 &#47; 4</list>";
        expect(marked(coded, ["/"])).toEqual([
            [coded, { line: 1, column: 1, offset: 0 }],
        ]);
    });
});
