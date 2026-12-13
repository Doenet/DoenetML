import fs from "node:fs";
import path from "node:path";
import { describe, expect, it, vi } from "vitest";
import {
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
import { headlessFactory, type CoreName } from "../utils/headless-cores";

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
});
