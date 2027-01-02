import fs from "node:fs";
import path from "node:path";
import { describe, expect, it, vi } from "vitest";
import {
    checkErrors,
    checkExpectation,
    docsFiles,
    exampleKey,
    exampleName,
    examplesInFiles,
    examplesOfShard,
    findDocsExamples,
    KNOWN_FAILURES,
    loadDocsExample,
    loadDocsExampleOnCells,
    readAllProperties,
} from "./docsExamples";
import type { ErrorRecord } from "@doenet/utils";
import { headlessFactory, type CoreName } from "../utils/headless-cores";
import { EXPECTATION_KNOWN_FAILURES } from "./knownFailures/expectations";
import { CORE_FAULT } from "../principles/referenceChecks";
import { runCase } from "../principles/runCase";
import { drawnTexts } from "../principles/spreadsheets";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("Finding the docs examples @docsExamples", () => {
    it("finds the code blocks of the four languages, with their line and marker", () => {
        const content = [
            "# Title", // 1
            "",
            "```doenet-example", // 3
            "<p>one</p>",
            "```",
            "```doenet", // 6: highlighting only
            "<p>not loaded</p>",
            "```",
            "<Tabs>", // 9
            "    ```doenet-editor-horiz expect-error", // 10
            "    <graph>",
            "      <point/>",
            "    </graph>",
            "    ```",
            "</Tabs>",
            "````doenet-viewer", // 16: a longer fence holds a shorter one
            "```",
            "````",
            "~~~doenet-editor", // 19
            "<p>tilde</p>",
            "~~~",
        ].join("\n");

        const examples = findDocsExamples(content, "f.mdx");
        expect(
            examples.map(({ line, lang, meta, source }) => ({
                line,
                lang,
                meta,
                source,
            })),
        ).eqls([
            {
                line: 3,
                lang: "doenet-example",
                meta: [],
                source: "<p>one</p>",
            },
            {
                line: 10,
                lang: "doenet-editor-horiz",
                meta: ["expect-error"],
                source: "<graph>\n  <point/>\n</graph>",
            },
            {
                line: 16,
                lang: "doenet-viewer",
                meta: [],
                source: "```",
            },
            {
                line: 19,
                lang: "doenet-editor",
                meta: [],
                source: "<p>tilde</p>",
            },
        ]);
    });

    it("rejects an example whose fence is never closed", () => {
        expect(() =>
            findDocsExamples("```doenet-example\n<p/>\n", "f.mdx"),
        ).toThrow("f.mdx:1");
    });

    it("reads a `yaml expect` fence right after an example as its expectation", () => {
        const content = [
            "```doenet-example", // 1
            '<p name="p">one</p>',
            "```",
            "",
            "```yaml expect", // 5
            "expect:",
            "    shows: one",
            "```",
            "<Tabs>",
            "    ```doenet-editor-horiz", // 10
            "    <p>two</p>",
            "    ```",
            "    ```yaml expect", // 13
            "    expect: { shows: two }",
            "    steps:",
            "        - do: reload",
            "          expect: { shows: two }",
            "    ```",
            "</Tabs>",
            "```doenet-example", // 20: no expectation
            "<p>three</p>",
            "```",
        ].join("\n");
        const examples = findDocsExamples(content, "f.mdx");
        expect(examples.map((e) => e.expectation)).eqls([
            { line: 5, expect: { expect: { shows: "one" } } },
            {
                line: 13,
                expect: {
                    expect: { shows: "two" },
                    steps: [{ do: "reload", expect: { shows: "two" } }],
                },
            },
            undefined,
        ]);
        // The expectation's fence isn't an example.
        expect(examples.map((e) => e.line)).eqls([1, 10, 20]);
    });

    it("rejects an expectation that follows no example, or is not well formed", () => {
        const expectation = (...lines: string[]) => [
            "```yaml expect",
            ...lines,
            "```",
        ];
        const example = ["```doenet-example", "<p>one</p>", "```"];
        const find = (lines: string[]) =>
            findDocsExamples(lines.join("\n"), "f.mdx");

        // at the start, after prose, after a plain `doenet` block, a second
        // one after an example, and one outside its example's JSX element
        expect(() => find(expectation("expect: {}"))).toThrow(
            "f.mdx:1: an expectation (`yaml expect`) that doesn't follow an example",
        );
        expect(() =>
            find([...example, "Some prose.", ...expectation("expect: {}")]),
        ).toThrow("f.mdx:5: an expectation");
        expect(() =>
            find(["```doenet", "<p/>", "```", ...expectation("expect: {}")]),
        ).toThrow("f.mdx:4: an expectation");
        expect(() =>
            find([
                ...example,
                ...expectation("expect: {}"),
                ...expectation("expect: {}"),
            ]),
        ).toThrow("f.mdx:7: an expectation");
        // outside the JSX element that holds its example
        expect(() =>
            find([
                "<Callout>",
                ...example,
                "</Callout>",
                ...expectation("expect: {}"),
            ]),
        ).toThrow(
            "an expectation (`yaml expect`) that doesn't follow an example",
        );

        // what the case format refuses, and what a docs expectation leaves
        // to its example or the runner
        expect(() =>
            find([...example, ...expectation("expect: { shows: [graph] }")]),
        ).toThrow("f.mdx:4: expect: shows is not text (quote it)");
        expect(() =>
            find([...example, ...expectation("expect: { bogus: 1 }")]),
        ).toThrow('expect: unknown key "bogus"');
        expect(() =>
            find([...example, ...expectation("doenetML: <p/>", "expect: {}")]),
        ).toThrow('no "doenetML" in an expectation');
        expect(() =>
            find([...example, ...expectation("name: one", "expect: {}")]),
        ).toThrow('no "name" in an expectation');
        expect(() =>
            find([
                ...example,
                ...expectation(
                    "expect: {}",
                    "expectedFailures:",
                    '    cells: { ref: "#1", reason: "r" }',
                ),
            ]),
        ).toThrow('no "expectedFailures" in an expectation');
        expect(() =>
            find([
                ...example,
                ...expectation("principle: point.coordinates", "expect: {}"),
            ]),
        ).toThrow('no "principle" in an expectation');
        expect(() => find([...example, ...expectation("shows: one")])).toThrow(
            "expect is not a mapping",
        );
        expect(() =>
            find([...example, ...expectation("expect: { shows: one")]),
        ).toThrow("the expectation isn't valid YAML");
        expect(() =>
            find([...example, "```yaml expects", "expect: {}", "```"]),
        ).toThrow("a fence `yaml expects` that isn't an expectation");
        expect(() =>
            find([...example, "```YAML expect", "expect: {}", "```"]),
        ).toThrow("a fence `YAML expect` that isn't an expectation");
        // never closed: the built page would drop it to the end of the file
        expect(() =>
            find([...example, "", "```yaml expect", "expect: {}"]),
        ).toThrow("f.mdx:5: a code fence that is never closed");
    });

    for (const core of ["js", "cells"] as CoreName[]) {
        it.skipIf(core === "cells" && process.env.DOENET_TEST_CORE === "rust")(
            `an expectation runs as a case on the example's source, steps included (${core})`,
            async () => {
                const [example] = findDocsExamples(
                    [
                        "```doenet-example",
                        '<graph><point name="P">(1,2)</point></graph>',
                        "```",
                        "```yaml expect",
                        "expect:",
                        '    shows: "[graph: point]"',
                        "    renders:",
                        "        P: { coords: [1, 2] }",
                        "steps:",
                        "    - do: drag",
                        "      name: P",
                        "      to: [3, 4]",
                        "      expect:",
                        "          references:",
                        "              - { ref: $P.x, value: 3 }",
                        "```",
                    ].join("\n"),
                    "f.mdx",
                );
                const run = (expectation: typeof example.expectation) =>
                    runCase(
                        {
                            doenetML: example.source,
                            ...expectation!.expect,
                        },
                        core,
                    );
                expect(await run(example.expectation)).eqls([]);
                // and it fails where the page would be wrong
                const failures = await run({
                    line: 4,
                    expect: {
                        expect: { renders: { P: { coords: [2, 1] } } },
                    },
                });
                expect(failures.join("\n")).toMatch(/renders P: coords/);
            },
        );
    }

    it("reads a spreadsheet as drawn, formulas computed, though this file mocks HyperFormula", async () => {
        // This file mocks `hyperformula`, as every docs-example runner does:
        // the module it gets computes nothing.
        const mocked = (await import("hyperformula")).HyperFormula as any;
        expect(mocked.buildFromArray([["=1+1"]]).getCellValue).toBe(undefined);
        // The reading computes with HyperFormula itself.
        expect(drawnTexts([["1", "=A1+1", "=1/0", "'=x", null]])).eqls([
            ["1", "2", "#DIV/0!", "=x", ""],
        ]);
        // and so does a `renders` check of a spreadsheet, end to end.
        const [example] = findDocsExamples(
            [
                "```doenet-example",
                '<spreadsheet name="s" minNumRows="1" minNumColumns="3">',
                "  <cell>2</cell><cell>=A1*3</cell><cell>=B1+A1</cell>",
                "</spreadsheet>",
                "```",
                "```yaml expect",
                "expect:",
                "    renders:",
                "        s: { kind: spreadsheet, rows: [['2', '6', '8']] }",
                "```",
            ].join("\n"),
            "f.mdx",
        );
        const run = (expectation: typeof example.expectation) =>
            runCase({ doenetML: example.source, ...expectation!.expect }, "js");
        expect(await run(example.expectation)).eqls([]);
        // and it fails where the page would be wrong
        const failures = await run({
            line: 6,
            expect: {
                expect: {
                    renders: {
                        s: { kind: "spreadsheet", rows: [["2", "6", "9"]] },
                    },
                },
            },
        });
        expect(failures.join("\n")).toMatch(
            /rows\[1\]\[3\] is "8", expected "9"/,
        );
    });

    it("an expectation fails unless it holds, and when listed as a known failure it must fail", async () => {
        const [example] = findDocsExamples(
            [
                "```doenet-example",
                "<p>hi</p>",
                "```",
                "```yaml expect",
                "expect: { shows: hi }",
                "```",
            ].join("\n"),
            "f.mdx",
        );
        const wrong = {
            ...example,
            expectation: { line: 4, expect: { expect: { shows: "bye" } } },
        };
        const listed = {
            ref: "#1",
            reason: "r",
            fails: ["after the load: shows"],
        };
        await checkExpectation("js", example, undefined);
        await expect(checkExpectation("js", wrong, undefined)).rejects.toThrow(
            "the expectation of f.mdx:1 (line 4)",
        );
        await checkExpectation("js", wrong, listed);
        await expect(checkExpectation("js", example, listed)).rejects.toThrow(
            'but it passes: remove "f.mdx#',
        );
    });

    it("a listed expectation must fail as its fails names: an unlisted failure or a stale entry fails the test", async () => {
        const [example] = findDocsExamples(
            [
                "```doenet-example",
                '<p>hi</p><graph><point name="P">(1,2)</point></graph>',
                "```",
                "```yaml expect",
                'expect: { shows: "bye [graph: point]" }',
                "```",
            ].join("\n"),
            "f.mdx",
        );
        const withDrag = {
            ...example,
            expectation: {
                line: 4,
                expect: {
                    expect: { shows: "bye [graph: point]" },
                    steps: [
                        {
                            do: "drag" as const,
                            name: "P",
                            to: [3, 4],
                            expect: {
                                shows: "bye [graph: point]",
                                renders: { P: { coords: [5, 6] } },
                            },
                        },
                    ],
                },
            },
        };
        const listed = {
            ref: "#1",
            reason: "r",
            fails: ["after the load: shows"],
        };
        // fails as named
        await checkExpectation("js", example, listed);
        // a failure fails names doesn't: the drag's checks fail too
        await expect(checkExpectation("js", withDrag, listed)).rejects.toThrow(
            /doesn't name[^]*after step 1 \(drag\): shows[^]*after step 1 \(drag\): renders P: coords/,
        );
        // all named: passes
        await checkExpectation("js", withDrag, {
            ...listed,
            fails: [
                "after the load: shows",
                "after step 1 (drag): shows",
                "after step 1 (drag): renders P: coords",
            ],
        });
        // an entry that matches no failure is stale
        await expect(
            checkExpectation("js", example, {
                ...listed,
                fails: [...listed.fails, "after the load: renders P: movable"],
            }),
        ).rejects.toThrow(
            /names a failure that no longer happens: remove it from fails:\n {4}"after the load: renders P: movable"/,
        );
    });

    it("an example fails with an error unless marked, and when marked without one", async () => {
        const example = (source: string, meta: string[] = []) => ({
            file: "f.mdx",
            line: 1,
            lang: "doenet-example",
            meta,
            source,
        });
        // `<foo />` is not a component: an error
        await expect(loadDocsExample(example("<foo />"))).rejects.toThrow(
            "f.mdx:1 (`doenet-example`) has an error",
        );
        await loadDocsExample(example("<foo />", ["expect-error"]));
        await loadDocsExample(example("<p>hi</p>"));
        await expect(
            loadDocsExample(example("<p>hi</p>", ["expect-error"])),
        ).rejects.toThrow("marked `expect-error` but has no error");
    });

    it("the test files take every example once", () => {
        // What each test file in this folder loads, read from its source:
        // each `examplesOfShard(dir, shard, numShards)` it calls, and the
        // examples outside `reference/` if it filters for them as
        // `others.test.ts` does. So a test file deleted, or a shard number
        // changed, leaves examples out or takes some twice.
        const testFiles = fs
            .readdirSync(import.meta.dirname)
            .filter(
                (file) =>
                    file.endsWith(".test.ts") &&
                    file !== "findDocsExamples.test.ts",
            );
        const inTestFiles = testFiles.flatMap((file) => {
            const source = fs.readFileSync(
                path.join(import.meta.dirname, file),
                "utf8",
            );
            const shards = [
                ...source.matchAll(
                    /examplesOfShard\(\s*"([^"]*)",\s*(\d+),\s*(\d+)\s*,?\s*\)/g,
                ),
            ].flatMap(([, dir, shard, numShards]) =>
                examplesOfShard(dir, Number(shard), Number(numShards)),
            );
            const others = source.includes('!file.startsWith("reference/")')
                ? examplesInFiles(
                      docsFiles().filter(
                          (file) => !file.startsWith("reference/"),
                      ),
                  )
                : [];
            return [...shards, ...others].map(exampleName);
        });
        const all = examplesInFiles(docsFiles()).map(exampleName);

        expect(all.length).toBeGreaterThan(1000);
        expect([...inTestFiles].sort()).eqls([...all].sort());
    });

    it.skipIf(process.env.DOENET_TEST_CORE === "rust")(
        "on the cells core, an example fails with an error unless marked, and when marked without one",
        async () => {
            const example = (source: string, meta: string[] = []) => ({
                file: "f.mdx",
                line: 1,
                lang: "doenet-example",
                meta,
                source,
            });
            await expect(
                loadDocsExampleOnCells(example("<foo />")),
            ).rejects.toThrow("f.mdx:1 (`doenet-example`) has an error");
            await loadDocsExampleOnCells(example("<foo />", ["expect-error"]));
            await loadDocsExampleOnCells(example("<p>hi</p>"));
            await expect(
                loadDocsExampleOnCells(example("<p>hi</p>", ["expect-error"])),
            ).rejects.toThrow("marked `expect-error` but has no error");
        },
    );

    it("an error that is the core's own fault fails an example, marked or not", () => {
        const error = (code: string) =>
            ({ type: "error", code, message: "stopped" }) as ErrorRecord;
        for (const meta of [["expect-error"], []]) {
            const example = {
                file: "f.mdx",
                line: 1,
                lang: "doenet-example",
                meta,
                source: "<foo />",
            };
            for (const atLoad of [true, false]) {
                expect(() =>
                    checkErrors(example, [error("other"), error(CORE_FAULT)], {
                        atLoad,
                    }),
                ).toThrow("makes the core fail");
            }
        }
    });

    for (const core of ["js", "cells"] as CoreName[]) {
        it.skipIf(core === "cells" && process.env.DOENET_TEST_CORE === "rust")(
            `the property sweep reaches hidden and <setup> content, and names a property that throws (${core})`,
            async () => {
                const made = await (
                    await headlessFactory(core)
                ).create({
                    doenetML: `<setup><number name="n">3</number></setup>
<p hide>$n</p>
<section><title>T</title><math>x+1</math></section>`,
                });
                try {
                    const read: Record<string, string[]> = {};
                    const readProperties = made.readProperties.bind(made);
                    made.readProperties = async (componentIdx, names) => {
                        const values = await readProperties(
                            componentIdx,
                            names,
                        );
                        (read[componentIdx] ??= []).push(
                            ...Object.keys(values),
                        );
                        return values;
                    };
                    expect(
                        await readAllProperties(made, "f.mdx:1"),
                    ).toBeGreaterThanOrEqual(7);
                    const types = new Set<string>();
                    const walk = async (componentIdx: number) => {
                        for (const child of await made.getChildren(
                            componentIdx,
                        )) {
                            types.add(child.componentType);
                            // a type the schema lists properties of
                            if (
                                ["number", "p", "math"].includes(
                                    child.componentType,
                                )
                            ) {
                                expect(
                                    read[child.componentIdx],
                                    child.componentType,
                                ).toBeDefined();
                            }
                            await walk(child.componentIdx);
                        }
                    };
                    const root = Number(
                        Object.keys(read).find((idx) =>
                            read[idx].includes("creditAchieved"),
                        ),
                    );
                    await walk(root);
                    expect(types).toContain("setup");
                    expect(types).toContain("number");
                    expect(types).toContain("p");
                    expect(types).toContain("math");
                    // the `<math>`'s `value` was read
                    expect(Object.values(read).flat()).toContain("value");

                    made.readProperties = async (componentIdx, names) => {
                        if (names.includes("value")) {
                            throw Error("boom");
                        }
                        return readProperties(componentIdx, names);
                    };
                    await expect(
                        readAllProperties(made, "f.mdx:1"),
                    ).rejects.toThrow(
                        /reading a property throws: <\w+> .*property value: boom/,
                    );
                } finally {
                    await made.terminate();
                }
            },
        );
    }

    it("an example's key is its file and the hash of its source, not its line", () => {
        const example = (line: number, source: string) => ({
            file: "f.mdx",
            line,
            lang: "doenet-example",
            meta: [],
            source,
        });
        expect(exampleKey(example(1, "<p>one</p>"))).toMatch(
            /^f\.mdx#[0-9a-f]{10}$/,
        );
        expect(exampleKey(example(1, "<p>one</p>"))).toBe(
            exampleKey(example(20, "<p>one</p>")),
        );
        expect(exampleKey(example(1, "<p>one</p>"))).not.toBe(
            exampleKey(example(1, "<p>two</p>")),
        );
    });

    it("every known failure is a docs example", () => {
        const all = new Set(examplesInFiles(docsFiles()).map(exampleKey));
        for (const [core, list] of Object.entries(KNOWN_FAILURES)) {
            for (const key of Object.keys(list)) {
                expect(all.has(key), `${core}: ${key}`).toBe(true);
            }
        }
    });

    it("every known failure of an expectation is a docs example with an expectation", () => {
        const withExpectation = new Set(
            examplesInFiles(docsFiles())
                .filter((e) => e.expectation)
                .map(exampleKey),
        );
        for (const [core, list] of Object.entries(EXPECTATION_KNOWN_FAILURES)) {
            for (const key of Object.keys(list)) {
                expect(
                    withExpectation.has(key),
                    `EXPECTATION_KNOWN_FAILURES.${core} lists "${key}", but no example with an expectation has that key: its example was edited (move the entry to the key in the example's test name) or removed (delete the entry)`,
                ).toBe(true);
            }
        }
    });
});
