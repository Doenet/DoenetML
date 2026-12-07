import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { readDocPrinciples } from "./docHeadings";
import {
    principles,
    principleTagDefinitions,
    type PrincipleEntry,
} from "./registry";
import { principle } from "./principle";

const registry: Record<string, PrincipleEntry> = principles;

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

/**
 * Every `principle(…)` call in a test file whose arguments are all string
 * literals, with its arguments. A call built from variables isn't seen here;
 * `principle()` still checks it when its file runs.
 */
function principleCalls() {
    const calls: { file: string; args: string[] }[] = [];
    for (const file of testFiles(testDir)) {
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

    it("finds the principles in the docs", () => {
        // A guard on the parser: far fewer would mean a heading format it
        // no longer reads.
        expect(docPrinciples.length).toBeGreaterThan(100);
        const ids = docPrinciples.map((p) => p.id);
        expect(ids.filter((id, i) => ids.indexOf(id) !== i)).eqls([]);
    });

    it("has an entry for every principle in the docs, with its tiers, statement and file", () => {
        for (const docPrinciple of docPrinciples) {
            const where = `${docPrinciple.id} (${docPrinciple.doc}:${docPrinciple.line})`;
            const entry = registry[docPrinciple.id];
            expect(entry, `${where} has no entry in registry.ts`).toBeDefined();
            expect(entry.statement, where).eq(docPrinciple.statement);
            expect(entry.doc, where).eq(docPrinciple.doc);
            expect(entry.family, where).eq(docPrinciple.id.split("-")[0]);

            if (docPrinciple.tiers.length === 0) {
                // The heading names no tier: the entry says why it has one.
                expect(entry.note, `${where} names no tier`).toBeTruthy();
            } else {
                expect(
                    [entry.tier, ...Object.values(entry.parts ?? {})],
                    `${where}: the tier, then the tiers of the parts`,
                ).eqls(docPrinciple.tiers);
            }
        }
    });

    it("has no entry that isn't a principle in the docs", () => {
        const docIds = new Set(docPrinciples.map((p) => p.id));
        expect(Object.keys(registry).filter((id) => !docIds.has(id))).eqls([]);
    });

    it("registers a tag for every tag principle() gives", () => {
        const registered = new Set(
            principleTagDefinitions().map((tag) => tag.name),
        );
        for (const [id, entry] of Object.entries(registry)) {
            for (const tag of principle(id as any)) {
                expect(registered.has(tag), tag).eq(true);
            }
            for (const part of Object.keys(entry.parts ?? {})) {
                for (const tag of principle(id as any, part as any)) {
                    expect(registered.has(tag), tag).eq(true);
                }
            }
        }
    });

    it("principle() gives the ids and the lowest tier", () => {
        expect(principle("INT-4")).eqls(["INT-4", "tier1"]);
        expect(principle("DIAG-2")).eqls(["DIAG-2", "tier2"]);
        expect(principle("VAL-7", "write")).eqls([
            "VAL-7",
            "VAL-7.write",
            "tier2",
        ]);
        expect(principle("VAL-7.write")).eqls([
            "VAL-7",
            "VAL-7.write",
            "tier2",
        ]);
        expect(principle("NAME-7", "reporting")).eqls([
            "NAME-7",
            "NAME-7.reporting",
            "tier3",
        ]);
        expect(principle("DIAG-2", "INT-4")).eqls(["DIAG-2", "INT-4", "tier1"]);
        expect(principle("VAL-7", "write", "DIAG-2")).eqls([
            "VAL-7",
            "VAL-7.write",
            "DIAG-2",
            "tier2",
        ]);
        expect(principle("VAL-7", "write", "INT-4")).eqls([
            "VAL-7",
            "VAL-7.write",
            "INT-4",
            "tier1",
        ]);
        // A principle and its part: the test checks both halves.
        expect(principle("VAL-7", "VAL-7.write")).eqls([
            "VAL-7",
            "VAL-7.write",
            "tier1",
        ]);
    });

    it("principle() refuses an id or part it doesn't know", () => {
        expect(() => principle("INT-99" as any)).toThrow(
            /"INT-99" is not a registered principle/,
        );
        expect(() => principle("int-4" as any)).toThrow(
            /not a registered principle/,
        );
        expect(() => principle("INT-4", "write" as any)).toThrow(
            /INT-4 has no part "write"/,
        );
        expect(() => principle("VAL-7", "read" as any)).toThrow(
            /VAL-7 has no part "read" \(its parts: write\)/,
        );
        expect(() => principle("VAL-7.write", "write" as any)).toThrow(
            /not a registered principle/,
        );
        expect(() => principle("D88" as any)).toThrow(
            /not a registered principle/,
        );
        expect(() => (principle as any)()).toThrow(/at least one principle/);
        expect(() => principle("VAL-7", "constructor" as any)).toThrow(
            /VAL-7 has no part "constructor"/,
        );
        expect(() => principle("VAL-7.toString" as any)).toThrow(
            /VAL-7 has no part "toString"/,
        );
    });

    it("every principle() call in a test file names registered principles, and the count per id (report only)", () => {
        const calls = principleCalls();
        const counts = new Map<string, number>(
            Object.keys(registry).map((id) => [id, 0]),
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
        for (const tier of [1, 2, 3]) {
            const ids = [...counts.keys()].filter(
                (id) => registry[id].tier === tier,
            );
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
        console.log(
            `principle() calls in ${new Set(calls.map((c) => c.file)).size} test files:\n` +
                lines.join("\n"),
        );
    });
});
