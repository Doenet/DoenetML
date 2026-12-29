/**
 * The generated parts of the renderer protocol
 * (`packages/cells-core/docs/renderer-protocol.md`), checked against the
 * code they are generated from (ADR 0147, Decision 4: the spec is hybrid).
 *
 * Each generated part sits between `<!-- BEGIN GENERATED: name -->` and
 * `<!-- END GENERATED: name -->`. This test fails when one no longer matches
 * what the code makes. To write them again:
 *
 *     npm run renderer-protocol -w @doenet/doenetml-core
 *
 * which runs this test with `RENDERER_PROTOCOL_WRITE=1`.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import * as prettier from "prettier";
import { describe, expect, it } from "vitest";
import { ANCHOR_MOVES, RENDERER_ACTIONS } from "../src/cells/bridge/actions";

const SPEC = fileURLToPath(
    new URL("../../cells-core/docs/renderer-protocol.md", import.meta.url),
);
// The TypeScript the core's Rust API types are generated into (`tsify`),
// from the test build the suite runs on (vitest.config.ts): the same
// declarations as the shipped build's.
const DECLARATIONS = fileURLToPath(
    new URL("../../cells-core/pkg-test/cells_wasm.d.ts", import.meta.url),
);

/** The API types a renderer reads and writes, in the order the spec
 * gives them. */
const TREE_TYPES = [
    "Tree",
    "ComponentIdx",
    "Child",
    "Element",
    "Severity",
    "Position",
    "Point",
    "EditableProperty",
    "TreeChanges",
    "ElementChange",
    "ElementParts",
];
const REQUEST_TYPES = ["PropertyRequest", "RefusedRequest", "RefusalReason"];

/** The declaration of `name` in `source`, with the doc comment before it. */
function declaration(source: string, name: string): string {
    const lines = source.split("\n");
    const start = lines.findIndex((line) =>
        new RegExp(`^export (interface|type) ${name}\\b`).test(line),
    );
    if (start < 0) {
        throw Error(`cells_wasm.d.ts declares no ${name}`);
    }
    let first = start;
    if (lines[start - 1]?.trim() === "*/") {
        while (!lines[first - 1].trim().startsWith("/**")) first--;
        first--;
    }
    let last = start;
    if (lines[start].startsWith("export interface")) {
        while (lines[last] !== "}") last++;
    } else {
        while (!lines[last].trimEnd().endsWith(";")) last++;
    }
    return lines
        .slice(first, last + 1)
        .join("\n")
        .replace(/\\(["'])/g, "$1");
}

function typesBlock(source: string, names: string[]): string {
    return [
        "```ts",
        names.map((name) => declaration(source, name)).join("\n\n"),
        "```",
    ].join("\n");
}

/** The vocabulary's element types: an `…Element` interface with a literal
 * `type`, as ADR 0146 Decision 5 declares them. */
function vocabularyBlock(source: string): string {
    const types = [
        ...source.matchAll(
            /^export interface (\w+Element) \{[^}]*?\btype: "(\w+)";/gms,
        ),
    ].map(([, iface, type]) => ({ iface, type }));
    if (types.length === 0) {
        return [
            "No element type is declared yet: ADR 0146's migration declares",
            "them family by family (its step 2). Until a family moves, its",
            "elements' `type` is a string and their `properties` an untyped",
            "map, as `Element` above says.",
        ].join("\n");
    }
    return [
        "| `type` | Declared as |",
        "| --- | --- |",
        ...types
            .sort((a, b) => a.type.localeCompare(b.type))
            .map(({ iface, type }) => `| \`${type}\` | \`${iface}\` |`),
        "",
        typesBlock(
            source,
            types.map(({ iface }) => iface),
        ),
    ].join("\n");
}

function actionsBlock(): string {
    const rows = Object.entries(RENDERER_ACTIONS)
        .sort(([a], [b]) => a.localeCompare(b))
        .map(([type, actions]) => {
            const cells = Object.keys(actions)
                .sort()
                .map((name) => `\`${name}\``);
            return `| \`${type}\` | ${cells.join(", ")} |`;
        });
    return [
        "| Element `type` | Actions |",
        "| --- | --- |",
        ...rows,
        "",
        "On any element with an anchor (`anchorX`, `anchorY`): " +
            [...ANCHOR_MOVES]
                .sort()
                .map((name) => `\`${name}\``)
                .join(", ") +
            ", each with the anchor's new `x` and `y`. On any element: `recordVisibilityChange`, which changes nothing.",
    ].join("\n");
}

function generatedBlocks(): Record<string, string> {
    const source = readFileSync(DECLARATIONS, "utf8");
    return {
        "tree-types": typesBlock(source, TREE_TYPES),
        "element-types": vocabularyBlock(source),
        "request-types": typesBlock(source, REQUEST_TYPES),
        "renderer-actions": actionsBlock(),
    };
}

/** `spec` with each generated block's body replaced by `blocks`'. */
function withBlocks(spec: string, blocks: Record<string, string>): string {
    let out = spec;
    for (const [name, body] of Object.entries(blocks)) {
        const begin = `<!-- BEGIN GENERATED: ${name} -->`;
        const end = `<!-- END GENERATED: ${name} -->`;
        const from = out.indexOf(begin);
        const to = out.indexOf(end);
        if (from < 0 || to < from) {
            throw Error(`renderer-protocol.md has no generated block ${name}`);
        }
        out =
            out.slice(0, from + begin.length) +
            "\n\n" +
            body +
            "\n\n" +
            out.slice(to);
    }
    return out;
}

describe("the renderer protocol's generated parts", () => {
    it("match the code they are generated from", async () => {
        const spec = readFileSync(SPEC, "utf8");
        // Formatted as the repository formats markdown, so a formatter
        // run over the page leaves it as this test expects it.
        const expected = await prettier.format(
            withBlocks(spec, generatedBlocks()),
            { ...(await prettier.resolveConfig(SPEC)), filepath: SPEC },
        );
        if (process.env.RENDERER_PROTOCOL_WRITE) {
            writeFileSync(SPEC, expected);
            return;
        }
        expect(
            spec,
            "renderer-protocol.md is out of date: run `npm run renderer-protocol -w @doenet/doenetml-core`",
        ).toBe(expected);
    });
});
