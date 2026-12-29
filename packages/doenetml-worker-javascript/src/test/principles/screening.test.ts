/**
 * The screening records, `docs/tags/screening/*.md`, checked against the
 * test files they cover and the spec files (`./screening.ts`; the format is
 * in `docs/tags/README.md`, "The screening records"). No core is loaded:
 * the tests are read from their source, the cases from the spec files.
 */
import fs from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { tagsDocsDir } from "./docHeadings";
import { principles } from "./registry";
import {
    checkScreeningCoverage,
    checkScreeningRecord,
    NOT_SCREENED,
    readFormatFeatures,
    readUnscreened,
    testsInSource,
    type ScreeningContext,
    type ScreeningCoverageInput,
} from "./screening";
import { readCaseFiles } from "./specCases";

const screeningDir = path.join(tagsDocsDir, "screening");
/** The allowlist of test files not yet screened. */
const unscreenedFile = path.join(screeningDir, "not-yet-screened.txt");
/** `src/test/`, from which the allowlist names test files. */
const testDir = path.resolve(import.meta.dirname, "..");

/** Every `*.test.ts` and `*.test.tsx` under `dir`. */
function testFilesUnder(dir: string): string[] {
    return fs
        .readdirSync(dir, { withFileTypes: true })
        .flatMap((entry) => {
            const file = path.join(dir, entry.name);
            if (entry.isDirectory()) return testFilesUnder(file);
            return /\.test\.tsx?$/.test(entry.name) ? [file] : [];
        })
        .sort();
}

/** The names of the cases that check each id, from every spec file. */
function caseNames(): Map<string, Set<string>> {
    const names = new Map<string, Set<string>>();
    for (const { cases } of readCaseFiles()) {
        for (const c of cases) {
            for (const id of c.principle) {
                if (!names.has(id)) names.set(id, new Set());
                names.get(id)!.add(c.name);
            }
        }
    }
    return names;
}

const repoContext: ScreeningContext = {
    readTestFile: (file) =>
        fs.existsSync(file) ? fs.readFileSync(file, "utf8") : undefined,
    ids: Object.fromEntries(
        Object.entries(principles).map(([id, entry]) => [
            id,
            { kind: entry.kind },
        ]),
    ),
    caseNames: caseNames(),
    features: readFormatFeatures(
        fs.readFileSync(path.join(tagsDocsDir, "README.md"), "utf8"),
    ),
};

describe("The screening records", () => {
    const records = fs
        .readdirSync(screeningDir)
        .filter((f) => f.endsWith(".md"))
        .sort();

    it("finds the records and the README's format features", () => {
        expect(records).toContain("point.md");
        expect(repoContext.features.length).toBeGreaterThan(3);
    });

    const unscreenedText = fs.readFileSync(unscreenedFile, "utf8");
    const unscreenedCount = readUnscreened(unscreenedText).length;
    it(`every test is listed in one record, but the ${unscreenedCount} files not yet screened`, () => {
        expect(
            checkScreeningCoverage({
                testDir,
                testFiles: testFilesUnder(testDir),
                notScreened: NOT_SCREENED,
                unscreened: {
                    name: path.basename(unscreenedFile),
                    text: unscreenedText,
                },
                records: records.map((r) => ({
                    path: path.join(screeningDir, r),
                    markdown: fs.readFileSync(
                        path.join(screeningDir, r),
                        "utf8",
                    ),
                })),
                readTestFile: repoContext.readTestFile,
            }),
        ).eqls([]);
    });

    for (const record of records) {
        it(`${record} lists every test it covers, as it is`, () => {
            const file = path.join(screeningDir, record);
            expect(
                checkScreeningRecord(
                    fs.readFileSync(file, "utf8"),
                    file,
                    repoContext,
                ),
            ).eqls([]);
        });
    }
});

describe("The screening check (fixtures)", () => {
    const testFile = "/repo/tests/thing.test.ts";
    const recordFile = "/repo/docs/tags/screening/thing.md";
    const source = [
        'import { it } from "vitest";', // 1
        'import { principle } from "./principle";', // 2
        'it("plain", { tags: principle("thing.drag") }, async () => {});', // 3
        "it(", // 4
        '    "tagged two ways",', // 5
        '    { tags: [...principle("ALPHA-1.1"), "internal"] },', // 6
        "    async () => {},", // 7
        ");", // 8
        'it("untagged", async () => {});', // 9
        'it("again", async () => {});', // 10
    ].join("\n");
    const context: ScreeningContext = {
        readTestFile: (file) => (file === testFile ? source : undefined),
        ids: {
            "thing.drag": { kind: "tag" },
            "ALPHA-1.1": { kind: "principle" },
        },
        caseNames: new Map([
            ["thing.drag", new Set(["a drag"])],
            ["ALPHA-1.1", new Set(["alpha holds"])],
        ]),
        features: ["theme"],
    };

    const header = [
        "# Screening",
        "",
        "**Covers:**",
        "",
        "- [`thing.test.ts`](../../../tests/thing.test.ts)",
        "",
        "## [`thing.test.ts`](../../../tests/thing.test.ts)",
        "",
        "| Line | Test | Sorted as | Where | Why | Tagged with |",
        "| ---- | ---- | --------- | ----- | --- | ----------- |",
    ];
    const good = {
        3: "| 3 | plain | tag spec case | `thing.drag: a drag` | why | thing.drag |",
        4: "| 4 | tagged two ways | principle case | `ALPHA-1.1: alpha holds` | why | ALPHA-1.1, internal |",
        9: "| 9 | untagged | open: needs a format feature | `theme` | why |  |",
        10: "| 10 | again | duplicate | `9: untagged` | why |  |",
    };
    /** The problems of the record with the rows given (the good ones by
     * default), with `header` replaced if given. */
    function problems(
        rows: Partial<Record<keyof typeof good, string | null>> = {},
        head: string[] = header,
        extra: string[] = [],
    ) {
        const lines = (Object.keys(good) as unknown as (keyof typeof good)[])
            .map((k) => (k in rows ? rows[k] : good[k]))
            .filter((r): r is string => r !== null);
        return checkScreeningRecord(
            [...head, ...lines, ...extra].join("\n"),
            recordFile,
            context,
        );
    }

    it("reads a test file's tests, lines, names and tags", () => {
        expect(testsInSource(source, testFile)).eqls({
            tests: [
                { line: 3, name: "plain", tags: ["thing.drag"] },
                {
                    line: 4,
                    name: "tagged two ways",
                    tags: ["ALPHA-1.1", "internal"],
                },
                { line: 9, name: "untagged", tags: [] },
                { line: 10, name: "again", tags: [] },
            ],
            unnamed: [],
        });
    });

    it("passes a record that holds", () => {
        expect(problems()).eqls([]);
    });

    it("fails a row whose line doesn't start a test with that name", () => {
        expect(
            problems({
                3: "| 5 | plain | tag spec case | `thing.drag: a drag` | why | thing.drag |",
            }).join("\n"),
        ).toMatch(/no test starts on thing.test.ts:5/);
        expect(
            problems({
                3: "| 3 | plane | tag spec case | `thing.drag: a drag` | why | thing.drag |",
            }).join("\n"),
        ).toMatch(/the test on thing.test.ts:3 is "plain"/);
    });

    it("lists a test whose name has a space at an end without it", () => {
        const spaced = {
            ...context,
            readTestFile: (file: string) =>
                context.readTestFile(file)?.replace('"plain"', '"plain "'),
        };
        expect(
            checkScreeningRecord(
                [...header, ...Object.values(good)].join("\n"),
                recordFile,
                spaced,
            ),
        ).eqls([]);
    });

    it("fails a row whose tags aren't the test's", () => {
        expect(
            problems({
                4: "| 4 | tagged two ways | principle case | `ALPHA-1.1: alpha holds` | why | ALPHA-1.1 |",
            }).join("\n"),
        ).toMatch(/"Tagged with" is "ALPHA-1.1", but the test is tagged/);
        expect(
            problems({
                9: "| 9 | untagged | open: needs a format feature | `theme` | why | thing.drag |",
            }).join("\n"),
        ).toMatch(/"Tagged with" is "thing.drag"/);
    });

    it("fails when a test of a covered file isn't listed, or a file has no section", () => {
        expect(problems({ 10: null })).eqls([
            'thing.test.ts:10: the test "again" isn\'t listed in thing.md',
        ]);
        expect(
            problems(
                {},
                header.filter((l) => !l.startsWith("- ")),
            ).join("\n"),
        ).toMatch(/"\*\*Covers:\*\*" lists no file/);
        expect(
            problems(
                {},
                header.filter((l) => !l.startsWith("## ")),
            ).join("\n"),
        ).toMatch(/thing.test.ts is covered, so it needs one section/);
    });

    it("fails a test whose name a record can't list", () => {
        const withIndex = `${source}\nconst names = ["a"];\nit(names[0], async () => {});`;
        expect(
            checkScreeningRecord(
                [...header, ...Object.values(good)].join("\n"),
                recordFile,
                { ...context, readTestFile: () => withIndex },
            ),
        ).eqls([
            "thing.test.ts:12: a test whose name isn't a string, a template, a variable, a variable's property or a conditional of them, which a record can't list",
        ]);
    });

    it("lists a test whose name is a variable by the variable's name, as written", () => {
        const withVariable = `${source}\nfor (const name of ["a", "b"]) it(name, async () => {});`;
        expect(testsInSource(withVariable, testFile).tests.at(-1)).eqls({
            line: 11,
            name: "name",
            tags: [],
        });
        const row =
            "| 11 | name | open: needs a format feature | `theme` | why |  |";
        const withRow = (r: string) =>
            [...header, ...Object.values(good), r].join("\n");
        const ctx = { ...context, readTestFile: () => withVariable };
        expect(checkScreeningRecord(withRow(row), recordFile, ctx)).eqls([]);
        expect(
            checkScreeningRecord(
                withRow(row.replace("| name |", "| a |")),
                recordFile,
                ctx,
            ).join("\n"),
        ).toMatch(/line 11/);
    });

    it("lists a test whose name is a conditional of names as written, and refuses one with a branch that isn't a name", () => {
        const withConditional = [
            source,
            'for (const gap of [undefined, "g"]) {', // 11
            '    const title = "t";', // 12
            "    it(", // 13
            "        gap ? `${title} [gap: ${gap}]` : title,", // 14
            "        async () => {},", // 15
            "    );", // 16
            "}", // 17
        ].join("\n");
        expect(testsInSource(withConditional, testFile)).toMatchObject({
            unnamed: [],
        });
        expect(testsInSource(withConditional, testFile).tests.at(-1)).eqls({
            line: 13,
            name: "gap ? `${title} [gap: ${gap}]` : title",
            tags: [],
        });
        const row =
            "| 13 | gap ? `${title} [gap: ${gap}]` : title | open: needs a format feature | `theme` | why |  |";
        expect(
            checkScreeningRecord(
                [...header, ...Object.values(good), row].join("\n"),
                recordFile,
                { ...context, readTestFile: () => withConditional },
            ),
        ).eqls([]);
        const withIndex = `${source}\nconst names = ["a"];\nit(flag ? names[0] : "b", async () => {});`;
        expect(testsInSource(withIndex, testFile).unnamed).eqls([12]);
    });

    it("lists a test named by a variable's property as written, but not by an index, a call or ?.", () => {
        const withProperty = `${source}\nfor (const row of rows) it(row.name, async () => {});\nfor (const row of rows) it(row.case_.title, async () => {});`;
        expect(testsInSource(withProperty, testFile).tests.slice(-2)).eqls([
            { line: 11, name: "row.name", tags: [] },
            { line: 12, name: "row.case_.title", tags: [] },
        ]);
        const row =
            "| 11 | row.name | open: unstated, checkable now |  | why |  |\n| 12 | row.case_.title | open: unstated, checkable now |  | why |  |";
        expect(
            checkScreeningRecord(
                [...header, ...Object.values(good), row].join("\n"),
                recordFile,
                { ...context, readTestFile: () => withProperty },
            ),
        ).eqls([]);
        const notNames = `${source}\nit(rows[0].name, async () => {});\nit(row.name(), async () => {});\nit(row?.name, async () => {});`;
        expect(testsInSource(notNames, testFile).unnamed).eqls([11, 12, 13]);
    });

    it("lists a test whose name is written with a type by the name inside it", () => {
        const withType = `${source}\nfor (const what of names) it(what as string, async () => {});`;
        expect(testsInSource(withType, testFile).tests.at(-1)).eqls({
            line: 11,
            name: "what",
            tags: [],
        });
    });

    describe("a test named by a template or by it.each, and tags written as an expression", () => {
        const more = [
            source,
            'const DIAG = { tags: principle("ALPHA-1.1") };', // 11
            "for (const t of [1, 2]) {", // 12
            "    it(", // 13
            '        `made ${t === 1 ? `"${t}"` : t || "none"}`,', // 14
            '        { tags: ["internal"] },', // 15
            "        async () => {},", // 16
            "    );", // 17
            "}", // 18
            "it.each([", // 19
            '    ["a", 1],', // 20
            '    ["b", 2],', // 21
            '])("%s is $1", { tags: principle("thing.drag") }, async () => {});', // 22
            'it("through a const", { ...DIAG, tags: DIAG.tags }, async () => {});', // 23
            "for (const t of [1]) {", // 24
            '    it("by the loop", { tags: t ? [] : ["internal"] }, async () => {});', // 25
            "}", // 26
            "it.skip.each([1])(`each ${1}`, async () => {});", // 27
            'it.skipIf(false)("when not skipped", async () => {});', // 28
            'test.for([1])("for %s", async () => {});', // 29
            'const OPTS = { tags: ["internal"] };', // 30
            "function f(OPTS) {", // 31
            '    it("options named like a const", OPTS, async () => {});', // 32
            "}", // 33
            'it("the template again", 1000, async () => {});', // 34
            'const E = { tags: ["internal"] };', // 35
            "enum E {", // 36
            "    A,", // 37
            "}", // 38
            'it("options named like an enum", E, async () => {});', // 39
        ].join("\n");
        const rows = {
            13: '| 13 | made ${t === 1 ? `"${t}"` : t \\|\\| "none"} | open: unstated, checkable now |  | why | internal |',
            19: "| 19 | %s is $1 | tag spec case | `thing.drag: a drag` | why | thing.drag |",
            23: "| 23 | through a const | principle case | `ALPHA-1.1: alpha holds` | why | ALPHA-1.1 |",
            25: '| 25 | by the loop | open: unstated, checkable now |  | why | t ? [] : ["internal"] |',
            27: "| 27 | each ${1} | open: unstated, checkable now |  | why |  |",
            28: "| 28 | when not skipped | open: unstated, checkable now |  | why |  |",
            29: "| 29 | for %s | open: unstated, checkable now |  | why |  |",
            32: "| 32 | options named like a const | open: unstated, checkable now |  | why | OPTS |",
            34: '| 34 | the template again | duplicate | `` 13: made ${t === 1 ? `"${t}"` : t \\|\\| "none"} `` | why |  |',
            39: "| 39 | options named like an enum | open: unstated, checkable now |  | why | E |",
        };
        function check(
            changed: Partial<Record<keyof typeof rows, string | null>> = {},
        ) {
            const lines = (
                Object.keys(rows) as unknown as (keyof typeof rows)[]
            )
                .map((k) => (k in changed ? changed[k] : rows[k]))
                .filter((r): r is string => r !== null);
            return checkScreeningRecord(
                [...header, ...Object.values(good), ...lines].join("\n"),
                recordFile,
                { ...context, readTestFile: () => more },
            );
        }

        it("reads them, keyed by the line each starts on", () => {
            expect(testsInSource(more, testFile).tests.slice(4)).eqls([
                {
                    line: 13,
                    name: 'made ${t === 1 ? `"${t}"` : t || "none"}',
                    tags: ["internal"],
                },
                { line: 19, name: "%s is $1", tags: ["thing.drag"] },
                { line: 23, name: "through a const", tags: ["ALPHA-1.1"] },
                {
                    line: 25,
                    name: "by the loop",
                    tags: { asWritten: 't ? [] : ["internal"]' },
                },
                { line: 27, name: "each ${1}", tags: [] },
                { line: 28, name: "when not skipped", tags: [] },
                { line: 29, name: "for %s", tags: [] },
                {
                    line: 32,
                    name: "options named like a const",
                    tags: { asWritten: "OPTS" },
                },
                { line: 34, name: "the template again", tags: [] },
                {
                    line: 39,
                    name: "options named like an enum",
                    tags: { asWritten: "E" },
                },
            ]);
            expect(testsInSource(more, testFile).unnamed).eqls([]);
        });

        it("passes them listed as written", () => {
            expect(check()).eqls([]);
        });

        it("fails a template listed with another name", () => {
            expect(
                check({
                    13: "| 13 | made ${t} | open: unstated, checkable now |  | why | internal |",
                }),
            ).eqls([
                'thing.md:15 (line 13, "made ${t}"): the test on thing.test.ts:13 is "made ${t === 1 ? `"${t}"` : t || "none"}"',
            ]);
            expect(
                check({
                    13: "| 13 | made 1 | open: unstated, checkable now |  | why | internal |",
                }).join("\n"),
            ).toMatch(/the test on thing.test.ts:13 is/);
        });

        it("fails a template or an it.each test left unlisted", () => {
            expect(check({ 13: null })).eqls([
                'thing.test.ts:13: the test "made ${t === 1 ? `"${t}"` : t || "none"}" isn\'t listed in thing.md',
            ]);
            expect(check({ 19: null })).eqls([
                'thing.test.ts:19: the test "%s is $1" isn\'t listed in thing.md',
            ]);
            expect(check({ 27: null })).eqls([
                'thing.test.ts:27: the test "each ${1}" isn\'t listed in thing.md',
            ]);
            expect(check({ 28: null, 29: null })).eqls([
                'thing.test.ts:28: the test "when not skipped" isn\'t listed in thing.md',
                'thing.test.ts:29: the test "for %s" isn\'t listed in thing.md',
            ]);
        });

        it("compares an it.each test's tags, and tags read through a const", () => {
            expect(
                check({
                    19: "| 19 | %s is $1 | tag spec case | `thing.drag: a drag` | why | ALPHA-1.1 |",
                }).join("\n"),
            ).toMatch(
                /"Tagged with" is "ALPHA-1.1", but the test is tagged "thing.drag"/,
            );
            expect(
                check({
                    23: "| 23 | through a const | principle case | `ALPHA-1.1: alpha holds` | why | DIAG.tags |",
                }).join("\n"),
            ).toMatch(
                /"Tagged with" is "DIAG.tags", but the test is tagged "ALPHA-1.1"/,
            );
        });

        it("names a template test in a code span of two backticks", () => {
            expect(
                check({
                    34: "| 34 | the template again | duplicate | `13: made ${t}` | why |  |",
                }),
            ).eqls([
                'thing.md:23 (line 34, "the template again"): no test "made ${t}" starts on line 13',
            ]);
        });

        it("doesn't read a name the file binds again through its const", () => {
            expect(
                check({
                    32: "| 32 | options named like a const | open: unstated, checkable now |  | why | internal |",
                }),
            ).eqls([
                'thing.md:22 (line 32, "options named like a const"): "Tagged with" is "internal", but the test\'s tags can\'t be read, so it is the expression as written: "OPTS"',
            ]);
        });

        it("compares tags it can't read as the expression written", () => {
            expect(
                check({
                    25: "| 25 | by the loop | open: unstated, checkable now |  | why | internal |",
                }),
            ).eqls([
                'thing.md:18 (line 25, "by the loop"): "Tagged with" is "internal", but the test\'s tags can\'t be read, so it is the expression as written: "t ? [] : ["internal"]"',
            ]);
        });
    });

    it("fails a category that isn't one, or one that doesn't name what it needs", () => {
        expect(
            problems({
                9: "| 9 | untagged | open | | why |  |",
            }).join("\n"),
        ).toMatch(/"open" isn't a category/);
        expect(
            problems({
                3: "| 3 | plain | tag spec case |  | why | thing.drag |",
            }).join("\n"),
        ).toMatch(/names no case of a tag statement/);
        expect(
            problems({
                4: "| 4 | tagged two ways | principle case | `thing.drag: a drag` | why | ALPHA-1.1, internal |",
            }).join("\n"),
        ).toMatch(/names no case of a principle/);
        expect(
            problems({
                4: "| 4 | tagged two ways | principle, no case yet | `thing.drag` | why | ALPHA-1.1, internal |",
            }).join("\n"),
        ).toMatch(/names no principle/);
        expect(
            problems({
                3: "| 3 | plain | tag statement, no case yet | `thing.drag` | why | thing.drag |",
            }),
        ).eqls([]);
        expect(
            problems({
                3: "| 3 | plain | tag statement, no case yet | `ALPHA-1.1` | why | thing.drag |",
            }).join("\n"),
        ).toMatch(/names no tag statement/);
        expect(
            problems({
                3: "| 3 | plain | tag statement, no case yet | `thing.drop` | why | thing.drag |",
            }).join("\n"),
        ).toMatch(/thing.drop isn't a principle or a tag statement/);
        expect(
            problems({ 10: "| 10 | again | duplicate | | why |  |" }).join(
                "\n",
            ),
        ).toMatch(/names no test it duplicates/);
        expect(
            problems({
                9: "| 9 | untagged | open: needs a format feature | `speed` | why |  |",
            }).join("\n"),
        ).toMatch(/names no format feature of the README's list/);
        expect(
            problems({
                9: "| 9 | untagged | open: another spec | | why |  |",
            }).join("\n"),
        ).toMatch(/names no other spec/);
        expect(
            problems({
                9: "| 9 | untagged | open: pending a decision | `#12` | why |  |",
            }).join("\n"),
        ).toMatch(/names no issue/);
        expect(
            problems({
                9: "| 9 | untagged | open: pending a decision | #12 | why |  |",
            }),
        ).eqls([]);
    });

    it("fails a name that doesn't exist: an id, a case, a test", () => {
        expect(
            problems({
                3: "| 3 | plain | tag spec case | `thing.drag: a drag`, `thing.dropped: a drag` | why | thing.drag |",
            }).join("\n"),
        ).toMatch(/thing.dropped isn't a principle or a tag statement/);
        expect(
            problems({
                4: "| 4 | tagged two ways | principle, no case yet | `ALPHA-1.9` | why | ALPHA-1.1, internal |",
            }).join("\n"),
        ).toMatch(/ALPHA-1.9 isn't a principle or a tag statement/);
        expect(
            problems({
                3: "| 3 | plain | tag spec case | `thing.drag: a drop` | why | thing.drag |",
            }).join("\n"),
        ).toMatch(/no case "a drop" checks thing.drag/);
        expect(
            problems({
                10: "| 10 | again | duplicate | `9: plain` | why |  |",
            }).join("\n"),
        ).toMatch(/no test "plain" starts on line 9/);
        expect(
            problems({
                10: "| 10 | again | duplicate | `10: again` | why |  |",
            }).join("\n"),
        ).toMatch(/names itself/);
    });

    it("fails a row listed twice, or outside a section", () => {
        expect(problems({}, header, [good[9]]).join("\n")).toMatch(
            /line 9 is listed twice/,
        );
        expect(
            problems(
                {},
                header.filter((l) => !l.startsWith("## ")),
            ).join("\n"),
        ).toMatch(/a row outside a section/);
    });
});

describe("The coverage check (fixtures)", () => {
    const testDir = "/repo/src/test";
    const recordDir = "/repo/docs/tags/screening";
    const sources: Record<string, string> = {
        "tagSpecific/a.test.ts": [
            'import { it } from "vitest";', // 1
            'it("one", async () => {});', // 2
            'it("two", async () => {});', // 3
        ].join("\n"),
        "tagSpecific/b.test.ts": 'it("bee", async () => {});',
        "copying/c.test.ts": 'it("sea", async () => {});',
        "tools/d.test.ts": 'it("dee", async () => {});',
        "e.test.ts": 'it("e", async () => {});',
    };
    const link = (file: string) =>
        `[\`${path.basename(file)}\`](../../../src/test/${file})`;
    /** A record covering `file`, with a row for each of `rows`. */
    function record(file: string, rows: [number, string][]) {
        return [
            "# Screening",
            "",
            "**Covers:**",
            "",
            `- ${link(file)}`,
            "",
            `## ${link(file)}`,
            "",
            "| Line | Test | Sorted as | Where | Why | Tagged with |",
            "| ---- | ---- | --------- | ----- | --- | ----------- |",
            ...rows.map(
                ([line, name]) =>
                    `| ${line} | ${name} | JavaScript internals |  | why |  |`,
            ),
        ].join("\n");
    }
    const aRecord = {
        path: `${recordDir}/a.md`,
        markdown: record("tagSpecific/a.test.ts", [
            [2, "one"],
            [3, "two"],
        ]),
    };
    const base: ScreeningCoverageInput = {
        testDir,
        testFiles: Object.keys(sources).map((f) => `${testDir}/${f}`),
        notScreened: [
            { path: "tools/", why: "a tool" },
            { path: "e.test.ts", why: "a file" },
        ],
        unscreened: {
            name: "list.txt",
            text: "# a comment\n\ntagSpecific/b.test.ts\ncopying/c.test.ts\n",
        },
        records: [aRecord],
        readTestFile: (file) => sources[path.relative(testDir, file)],
    };
    const check = (changes: Partial<ScreeningCoverageInput> = {}) =>
        checkScreeningCoverage({ ...base, ...changes });
    const list = (text: string) => ({ name: "list.txt", text });

    it("reads the allowlist, skipping blank lines and comments", () => {
        expect(readUnscreened(base.unscreened.text)).eqls([
            { file: "tagSpecific/b.test.ts", line: 3 },
            { file: "copying/c.test.ts", line: 4 },
        ]);
    });

    it("passes when every covered file has a record or is on the list", () => {
        expect(check()).eqls([]);
    });

    it("fails a covered file with no record that isn't on the list", () => {
        expect(check({ unscreened: list("tagSpecific/b.test.ts") })).eqls([
            "copying/c.test.ts has no screening record and isn't on list.txt",
        ]);
    });

    it("leaves out a file or folder NOT_SCREENED names, and fails a name of nothing", () => {
        expect(check({ notScreened: [{ path: "e.test.ts", why: "" }] })).eqls([
            "tools/d.test.ts has no screening record and isn't on list.txt",
        ]);
        expect(
            check({
                notScreened: [
                    ...base.notScreened,
                    { path: "gone/", why: "" },
                    { path: "gone.test.ts", why: "" },
                ],
            }),
        ).eqls([
            "NOT_SCREENED names gone/, which is no test file or folder of test files",
            "NOT_SCREENED names gone.test.ts, which is no test file or folder of test files",
        ]);
    });

    it("fails a test of a recorded file that no record lists", () => {
        expect(
            check({
                records: [
                    {
                        ...aRecord,
                        markdown: record("tagSpecific/a.test.ts", [[2, "one"]]),
                    },
                ],
            }),
        ).eqls([
            'tagSpecific/a.test.ts:3: the test "two" is listed in no record',
        ]);
    });

    it("fails a test listed in two records", () => {
        expect(
            check({
                records: [
                    aRecord,
                    {
                        path: `${recordDir}/a-more.md`,
                        markdown: record("tagSpecific/a.test.ts", [[3, "two"]]),
                    },
                ],
            }),
        ).eqls([
            'tagSpecific/a.test.ts:3: the test "two" is listed in 2 records (a.md, a-more.md), not one',
        ]);
    });

    it("fails a file on the list that has a record", () => {
        expect(
            check({
                unscreened: list(
                    "tagSpecific/a.test.ts\ntagSpecific/b.test.ts\ncopying/c.test.ts",
                ),
            }),
        ).eqls([
            "list.txt:1: tagSpecific/a.test.ts has a record (a.md), so it leaves the list",
        ]);
    });

    it("fails a line of the list that is no test file, needs no record, or is there twice", () => {
        expect(
            check({
                unscreened: list(
                    "tagSpecific/b.test.ts\ncopying/c.test.ts\ntagSpecific/gone.test.ts\ntools/d.test.ts\ncopying/c.test.ts",
                ),
            }),
        ).eqls([
            "list.txt:3: tagSpecific/gone.test.ts is no test file",
            "list.txt:4: tools/d.test.ts needs no record (NOT_SCREENED), so it isn't listed",
            "list.txt:5: copying/c.test.ts is listed twice (line 2 too)",
        ]);
    });

    it("fails a record of a file that needs none", () => {
        expect(
            check({
                records: [
                    aRecord,
                    {
                        path: `${recordDir}/d.md`,
                        markdown: record("tools/d.test.ts", [[1, "dee"]]),
                    },
                ],
            }),
        ).eqls([
            "d.md: covers tools/d.test.ts, which needs no record (NOT_SCREENED)",
        ]);
    });

    it("reads a .tsx file's JSX as JSX, not as code", () => {
        const source = [
            'it("renders", () => {', // 1
            '    const x = <p>it("inside the JSX", f)</p>;', // 2
            "});", // 3
            'it("after the JSX", () => {});', // 4
        ].join("\n");
        expect(
            testsInSource(source, "x.test.tsx").tests.map((t) => t.name),
        ).eqls(["renders", "after the JSX"]);
    });
});
