/**
 * The tool that compares the cores on many documents (`./compareCores.ts`):
 * its own tests, and, where `compareCoresRun.mjs` starts it, its run, which
 * ordinary test runs skip.
 */
import fs from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import {
    compareDocument,
    textDifferences,
    valuesGraded,
    type CompareOptions,
    type ComparedDocument,
} from "./compareCores";
import { casesFromMarkdown } from "./specCases";

const acting: CompareOptions = {
    rounds: 2,
    maxSteps: 20,
    seed: 1,
    reload: true,
};
const compare = async (doenetML: string, options = acting) =>
    (await compareDocument({ name: "d", doenetML }, options)).differences;

// Started by `compareCoresRun.mjs`, with what to run.
const run: {
    files: string[];
    output: string;
    from: number;
    part: [number, number];
    options: CompareOptions;
    variants?: number;
} | null = JSON.parse(process.env.COMPARE_CORES ?? "null");

describe.skipIf(run !== null)("comparing the cores", () => {
    it("finds the pieces of a text that differ, whitespace aside", () => {
        expect(textDifferences("a b  c", "a bc")).toEqual([]);
        expect(textDifferences("a b c d e", "a x c d f")).toEqual([
            ["b", "x"],
            ["e", "f"],
        ]);
        expect(textDifferences("a", "a b")).toEqual([["", "b"]]);
    });

    it("reads the values a document grades against", () => {
        expect(
            valuesGraded(
                `<answer>x+1</answer><answer><award>2</award></answer><when>$a = 3 and $b = y</when>`,
            ),
        ).toEqual(["x+1", "2", "3", "y"]);
    });

    it("finds nothing in a document the cores agree on, acting in all of it", async () => {
        const { differences, steps } = await compareDocument(
            {
                name: "d",
                doenetML: `<p><answer>x+1</answer></p><number name="n">3</number><updateValue target="$n" newValue="$n+1"/><graph><point name="P">(1,2)</point></graph><p>$P.x</p><hint><p>h</p></hint>`,
            },
            acting,
        );
        expect(differences).toEqual([]);
        expect(steps).toBe(10);
    });

    it("leaves chance out of a document that draws at random", async () => {
        expect(await compare(`<p><selectFromSequence to="1000"/></p>`)).toEqual(
            [],
        );
    });

    it("finds a difference in text and in a diagnostic, once each", async () => {
        // ANSWERS-1.3's `$a` of several responses: an error on one core.
        const found = await compare(
            `<answer name="a"><mathInput/><textInput/><award><when>true</when></award></answer><p>$a</p>`,
        );
        expect(found.map((d) => d.kind)).toEqual(
            expect.arrayContaining(["text", "diagnostic"]),
        );
        expect(new Set(found.map((d) => d.kind + d.group)).size).toBe(
            found.length,
        );
    });
});

/** The documents in `file`: a JSON list, a spec's cases, or one document. */
function documentsIn(file: string): ComparedDocument[] {
    const text = fs.readFileSync(file, "utf8");
    const name = path.basename(file);
    if (file.endsWith(".json")) return JSON.parse(text);
    if (file.endsWith(".md")) return casesFromMarkdown(text, name);
    return [{ name, doenetML: text }];
}

describe.runIf(run !== null)("the run", () => {
    it("compares the documents", { timeout: 0 }, async () => {
        const { files, output, from, part, options, variants } = run!;
        const write = (line: unknown) =>
            fs.appendFileSync(output, JSON.stringify(line) + "\n");
        const documents = files
            .flatMap(documentsIn)
            .filter((_, i) => i % part[1] === part[0] - 1);
        write({ total: documents.length });
        for (const [i, doc] of documents.entries()) {
            if (i < from) continue;
            const { name, doenetML } = doc;
            write({ i, name, doenetML, doing: "js: after the load" });
            const result = await compareDocument(
                variants === undefined
                    ? doc
                    : {
                          ...doc,
                          variants: Array.from(
                              { length: variants },
                              (_, k) => k + 1,
                          ),
                      },
                options,
                (doing) => write({ i, doing }),
            ).catch((e) => ({
                steps: 0,
                differences: [
                    {
                        kind: "the tool throws",
                        group: String(e).slice(0, 80),
                        line: String(e?.stack ?? e).slice(0, 400),
                    },
                ],
            }));
            write({ i, ...result });
            // A core that panicked may leave the ones after it broken.
            if (
                result.differences.some((d) =>
                    /unreachable|RuntimeError|panic/i.test(d.line),
                )
            ) {
                return;
            }
        }
        write({ end: true });
    });
});
