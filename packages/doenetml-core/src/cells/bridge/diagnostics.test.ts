import { describe, expect, it } from "vitest";
import { cellsDiagnosticRecord } from "./diagnostics";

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
});
