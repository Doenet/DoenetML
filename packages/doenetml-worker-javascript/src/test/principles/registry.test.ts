import { mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import {
    malformedIdHeadings,
    malformedTagHeadings,
    principleFamilies,
    readDocPrinciples,
    readTagStatements,
} from "./docHeadings";
import { principles, principleTagDefinitions } from "./registry";
import { principle } from "./principle";

// The worker's test files, `src/test/**`, except this directory.
const testDir = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "..",
);

function testFiles(dir: string): string[] {
    const files: string[] = [];
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const full = path.join(dir, entry.name);
        if (entry.isDirectory()) {
            if (full !== path.join(testDir, "principles")) {
                files.push(...testFiles(full));
            }
        } else if (/\.test\.(ts|tsx|js|jsx)$/.test(entry.name)) {
            files.push(full);
        }
    }
    return files;
}

// The editor's tests, which check the EDITOR principles (and tag them with
// the same `principle()`, from `packages/lsp-tools/test/principle.ts`).
const editorTestDirs = ["src", "test"].map((dir) =>
    path.resolve(testDir, "../../../lsp-tools", dir),
);

/**
 * Every `principle(…)` call in a test file whose arguments are all string
 * literals, with its arguments. A call built from variables isn't seen here;
 * `principle()` still checks it when its file runs.
 */
function principleCalls() {
    const calls: { file: string; args: string[] }[] = [];
    for (const file of [testDir, ...editorTestDirs].flatMap(testFiles)) {
        const source = readFileSync(file, "utf8");
        for (const match of source.matchAll(/\bprinciple\(([^()]*)\)/g)) {
            const args = [...match[1].matchAll(/"([^"]*)"|'([^']*)'/g)].map(
                (m) => m[1] ?? m[2],
            );
            if (
                args.length > 0 &&
                match[1].replace(/"[^"]*"|'[^']*'|[\s,]/g, "") === ""
            ) {
                calls.push({ file: path.relative(testDir, file), args });
            }
        }
    }
    return calls;
}

describe("The principle registry", () => {
    const docPrinciples = readDocPrinciples();

    it("finds the principles in the docs, each id once", () => {
        // A guard on the parser: far fewer would mean a heading format it
        // no longer reads.
        expect(docPrinciples.length).toBeGreaterThan(100);
        const ids = docPrinciples.map((p) => p.id);
        expect(ids.filter((id, i) => ids.indexOf(id) !== i)).eqls([]);
        expect(
            Object.values(principles).filter((p) => p.kind === "principle")
                .length,
        ).eq(ids.length);
    });

    it("reads every heading that looks like an id", () => {
        expect(malformedIdHeadings()).eqls([]);
    });

    it("numbers each family's principles of each tier 1, 2, 3, … in one file", () => {
        const families: readonly string[] = principleFamilies;
        const numbers = new Map<string, number[]>();
        const docs = new Map<string, Set<string>>();
        for (const p of docPrinciples) {
            expect(families, `${p.id} (${p.doc}:${p.line})`).toContain(
                p.family,
            );
            const key = `${p.family}-${p.tier}`;
            numbers.set(key, [...(numbers.get(key) ?? []), p.number]);
            docs.set(p.family, (docs.get(p.family) ?? new Set()).add(p.doc));
        }
        for (const [key, list] of numbers) {
            expect(
                [...list].sort((a, b) => a - b),
                `${key}.n`,
            ).eqls(list.map((_, i) => i + 1));
        }
        for (const [family, files] of docs) {
            expect([...files], family).toHaveLength(1);
        }
    });

    it("finds the tag statements in docs/tags, each id once, in the tag's own file", () => {
        const statements = readTagStatements();
        // A guard on the parser: none would mean a heading format it no
        // longer reads.
        expect(statements.length).toBeGreaterThan(10);
        const ids = statements.map((s) => s.id);
        expect(ids.filter((id, i) => ids.indexOf(id) !== i)).eqls([]);
        // A tag statement's id is not a principle's.
        for (const id of ids) {
            expect(principles[id]?.kind, id).eq("tag");
        }
        expect(
            Object.values(principles).filter((p) => p.kind === "tag").length,
        ).eq(ids.length);
        for (const s of statements) {
            expect(s.doc, `${s.id} (${s.doc}:${s.line})`).eq(`${s.tag}.md`);
        }
        expect(malformedTagHeadings()).eqls([]);
    });

    it("reads a tag spec's headings, and only its statements' (a fixture)", () => {
        const dir = mkdtempSync(path.join(os.tmpdir(), "tag-specs-"));
        writeFileSync(
            path.join(dir, "point.md"),
            [
                "# `<point>`",
                "## Coordinates",
                "### point.coordinates: a point's coordinates are one value",
                "```yaml case",
                "### point.fixed: inside a fence, not a heading",
                "```",
                "## Dragging",
                "### point.drag-saved: a dragged point is saved",
                "### Notes",
                "### point.Drag: an uppercase slug",
                "### point.drag_saved: an underscore",
                "### point.drag-: a trailing hyphen",
                "### point.drag: ",
                "### POINT-1.2: an uppercase id",
                // The numbered ids from before are not ids now.
                "### point-2.9: a numbered id",
                // Inline code, not a fence: the heading after it is read.
                '  ```` ```doenet test="point.drag" ````, in a paragraph',
                "### point.drag-2d: after inline code",
                "~~~",
                "### point.label: inside a fence of tildes",
                "~~~",
            ].join("\n"),
        );
        writeFileSync(path.join(dir, "README.md"), "### point.no: no\n");
        expect(readTagStatements(dir).map((s) => [s.id, s.slug])).eqls([
            ["point.coordinates", "coordinates"],
            ["point.drag-saved", "drag-saved"],
            ["point.drag-2d", "drag-2d"],
        ]);
        expect(malformedTagHeadings(dir)).eqls([
            "point.md:10: ### point.Drag: an uppercase slug",
            "point.md:11: ### point.drag_saved: an underscore",
            "point.md:12: ### point.drag-: a trailing hyphen",
            "point.md:13: ### point.drag: ",
            "point.md:14: ### POINT-1.2: an uppercase id",
            "point.md:15: ### point-2.9: a numbered id",
        ]);
    });

    it("registers a tag for every tag principle() gives", () => {
        const registered = new Set(
            principleTagDefinitions().map((tag) => tag.name),
        );
        for (const id of Object.keys(principles)) {
            for (const tag of principle(id as any)) {
                expect(registered.has(tag), tag).eq(true);
            }
        }
        expect(registered.has("tier3")).eq(true);
        expect(registered.has("changed")).eq(true);
    });

    it("principle() gives a tag statement's id and no tier, as it has none", () => {
        const [id] = readTagStatements().map((s) => s.id);
        expect(principle(id as any)).eqls([id]);
        expect(principle(id as any, "INTERACTION-1.4")).eqls([
            id,
            "INTERACTION-1.4",
            "tier1",
        ]);
    });

    it("principle() gives the ids and the lowest tier", () => {
        expect(principle("INTERACTION-1.4")).eqls(["INTERACTION-1.4", "tier1"]);
        expect(principle("DIAGNOSTICS-2.2")).eqls(["DIAGNOSTICS-2.2", "tier2"]);
        expect(principle("DIAGNOSTICS-2.2", "INTERACTION-1.4")).eqls([
            "DIAGNOSTICS-2.2",
            "INTERACTION-1.4",
            "tier1",
        ]);
        expect(principle("ATTRIBUTES-2.2", "ATTRIBUTES-2.2")).eqls([
            "ATTRIBUTES-2.2",
            "tier2",
        ]);
    });

    it("principle() refuses an id the docs don't have", () => {
        expect(() => principle("INTERACTION-1.99")).toThrow(
            /"INTERACTION-1.99" is not a principle/,
        );
        expect(() => principle("nosuchtag.slug")).toThrow(
            /"nosuchtag.slug" is not a principle .* or a tag statement/,
        );
        expect(() => principle("point.nosuchstatement")).toThrow(
            /"point.nosuchstatement" is not a principle .* or a tag statement/,
        );
        // a tag statement's numbered id from before
        expect(() => principle("point-2.9")).toThrow(
            /"point-2.9" is not a principle .* or a tag statement/,
        );
        expect(() => principle("interaction-1.4" as any)).toThrow(
            /not a principle/,
        );
        // the ids before December 2026's renaming
        expect(() => principle("INT-4" as any)).toThrow(/not a principle/);
        expect(() => principle("D88" as any)).toThrow(/not a principle/);
        expect(() => (principle as any)()).toThrow(/at least one principle/);
        expect(() => principle("toString" as any)).toThrow(/not a principle/);
    });

    it("every principle() call in a test file names principles in the docs, and the count per id (report only)", () => {
        const calls = principleCalls();
        const counts = new Map<string, number>(
            Object.keys(principles).map((id) => [id, 0]),
        );
        for (const { file, args } of calls) {
            let tags: string[] = [];
            expect(
                () => (tags = principle(...(args as [any, ...any[]]))),
                `${file}: principle(${args.map((a) => `"${a}"`).join(", ")})`,
            ).not.toThrow();
            for (const tag of tags) {
                if (counts.has(tag)) {
                    counts.set(tag, counts.get(tag)! + 1);
                }
            }
        }

        // Report only, never failing: the ids no test names yet are the
        // coverage gaps to fill next. These count `principle()` calls, not
        // tests: one on a `describe` tags every test in it.
        const lines: string[] = [];
        for (const tier of [1, 2]) {
            const ids = [...counts.keys()].filter((id) => {
                const entry = principles[id];
                return entry.kind === "principle" && entry.tier === tier;
            });
            const named = ids.filter((id) => counts.get(id)! > 0);
            const unnamed = ids.filter((id) => counts.get(id) === 0);
            lines.push(
                `Tier ${tier}: ${named.length} of ${ids.length} principles named by a principle() call`,
            );
            if (named.length > 0) {
                lines.push(
                    "  " +
                        named
                            .map((id) => `${id} ×${counts.get(id)}`)
                            .join(", "),
                );
            }
            if (unnamed.length > 0) {
                lines.push(`  none yet: ${unnamed.join(", ")}`);
            }
        }
        const tagIds = [...counts.keys()].filter(
            (id) => principles[id].kind === "tag",
        );
        lines.push(
            `Tag statements: ${tagIds.filter((id) => counts.get(id)! > 0).length} of ${tagIds.length} named by a principle() call`,
        );
        console.log(
            `principle() calls in ${new Set(calls.map((c) => c.file)).size} test files:\n` +
                lines.join("\n"),
        );
    });
});
