import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import {
    isErrorRecord,
    type DiagnosticRecord,
    type HeadlessCore,
} from "@doenet/utils";
import { createTestCore } from "../utils/test-core";
import { headlessFactory, type CoreName } from "../utils/headless-cores";
import type { KnownFailure } from "./knownFailures/knownFailure";
import { JS_KNOWN_FAILURES } from "./knownFailures/js";
import { CELLS_KNOWN_FAILURES } from "./knownFailures/cells";

/**
 * Every DoenetML example in the docs loads, on the JavaScript core and on the
 * cells core (Doenet/DoenetML#2530, #3250).
 *
 * The docs render the code blocks of four languages through the core
 * (`packages/docs-nextra/scripts/wrap-doenet-*.ts`, wired up in
 * `next.config.mjs`): `doenet-example` (code and output),
 * `doenet-editor` and `doenet-editor-horiz` (an editor with its output) and
 * `doenet-viewer` (the output alone). A plain `doenet` block is syntax
 * highlighting only and is not loaded.
 *
 * Each example is one test per core, each core in a `describe` of its own,
 * named by its file, the line of its code fence and the hash of its source.
 *
 * - On the JavaScript core, the example is loaded with `createTestCore`, and
 *   all its state variables are worked out (`returnAllStateVariables`).
 * - On the cells core, it is loaded through the core-neutral `HeadlessCore`
 *   interface (`createCellsHeadlessCoreFactory`, as the principle cases reach
 *   it), and its flat DAST, what the renderers would draw, is read
 *   (`getFlatDast`).
 *
 * On either, it fails if that throws or if the document has an error
 * diagnostic: an example that shows a red box is as broken to a reader as one
 * that does not load.
 *
 * An example that shows an error on purpose says so with the word
 * `expect-error` after the language (` ```doenet-example expect-error`); the
 * docs' renderers read only the language, so the word changes nothing there.
 * Such an example must load and have an error, on each core.
 *
 * An example that a core fails because of a bug in the core, not in the
 * example, is listed in that core's known failures (`knownFailures/js.ts`,
 * `knownFailures/cells.ts`), with the issue that tracks it and a one-line
 * reason. A listed example must fail: if it passes, its test fails, so the
 * lists can't go stale. An entry is keyed by the example's file and a short
 * hash of its source (`exampleKey`), not by its line, which moves whenever
 * the page above it is edited: editing the example tests it afresh, and
 * editing the rest of the page leaves the list alone.
 *
 * `DOCS_EXAMPLES_REPORT=<path>` appends each example's result on each core to
 * that file, a line of JSON each, with the group of its failure;
 * `scripts/update-docs-examples-known-failures.ts` turns it into the lists.
 */
/** The code block languages the docs render with the core. */
export const DOENETML_EXAMPLE_LANGUAGES = [
    "doenet-example",
    "doenet-editor",
    "doenet-editor-horiz",
    "doenet-viewer",
];

/** The word after the language of an example that shows an error. */
export const EXPECT_ERROR_MARKER = "expect-error";

export const DOCS_CONTENT_DIR = path.resolve(
    import.meta.dirname,
    "../../../../docs-nextra/content",
);

export type DocsExample = {
    /** The `.mdx` file, relative to the docs' `content` directory. */
    file: string;
    /** The 1-based line of the opening code fence. */
    line: number;
    lang: string;
    /** The words after the language on the code fence. */
    meta: string[];
    source: string;
};

/**
 * The DoenetML examples among the fenced code blocks of `content`, the text of
 * the `.mdx` file `file`. A fence is three or more backticks or tildes,
 * indented or not (one in a JSX element is indented); it is closed by a
 * fence of the same character at least as long. Each line of the block loses
 * as much of its indentation as the opening fence had, as in CommonMark.
 */
export function findDocsExamples(content: string, file: string) {
    const examples: DocsExample[] = [];
    const lines = content.split(/\r?\n/);
    let open:
        | {
              fence: string;
              indent: number;
              line: number;
              lang: string;
              meta: string[];
              body: string[];
          }
        | undefined;

    for (const [ind, text] of lines.entries()) {
        if (open === undefined) {
            const match = text.match(/^(\s*)(`{3,}|~{3,})\s*([^\s`]*)(.*)$/);
            if (match) {
                open = {
                    fence: match[2],
                    indent: match[1].length,
                    line: ind + 1,
                    lang: match[3],
                    meta: match[4].trim().split(/\s+/).filter(Boolean),
                    body: [],
                };
            }
            continue;
        }

        const close = text.match(/^\s*(`{3,}|~{3,})\s*$/);
        if (
            close &&
            close[1][0] === open.fence[0] &&
            close[1].length >= open.fence.length
        ) {
            if (DOENETML_EXAMPLE_LANGUAGES.includes(open.lang)) {
                examples.push({
                    file,
                    line: open.line,
                    lang: open.lang,
                    meta: open.meta,
                    source: open.body.join("\n"),
                });
            }
            open = undefined;
            continue;
        }

        const leading = text.match(/^\s*/)![0].length;
        open.body.push(text.slice(Math.min(leading, open.indent)));
    }

    if (open !== undefined && DOENETML_EXAMPLE_LANGUAGES.includes(open.lang)) {
        throw Error(`${file}:${open.line}: a code fence that is never closed`);
    }

    return examples;
}

/** The `.mdx` files under `dir`, relative to the docs' `content`, sorted. */
export function docsFiles(dir = "") {
    const files: string[] = [];
    function walk(relative: string) {
        const entries = fs
            .readdirSync(path.join(DOCS_CONTENT_DIR, relative), {
                withFileTypes: true,
            })
            .sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
        for (const entry of entries) {
            const name = path.posix.join(relative, entry.name);
            if (entry.isDirectory()) {
                walk(name);
            } else if (entry.name.endsWith(".mdx")) {
                files.push(name);
            }
        }
    }
    walk(dir);
    return files;
}

/** The DoenetML examples in the `.mdx` files `files`. */
export function examplesInFiles(files: string[]) {
    return files.flatMap((file) =>
        findDocsExamples(
            fs.readFileSync(path.join(DOCS_CONTENT_DIR, file), "utf8"),
            file,
        ),
    );
}

/**
 * The examples of shard `shard` (1-based) of `numShards` of the files under
 * `dir`: the files in order, cut where the count of examples reaches each
 * `1/numShards` of the whole, so that the shards take about as long.
 */
export function examplesOfShard(dir: string, shard: number, numShards: number) {
    const byFile = docsFiles(dir).map((file) => examplesInFiles([file]));
    const total = byFile.reduce((a, c) => a + c.length, 0);
    const examples: DocsExample[] = [];
    let before = 0;
    for (const fileExamples of byFile) {
        // the shard of a file is that of its first example
        const fileShard =
            Math.min(Math.floor((before * numShards) / total), numShards - 1) +
            1;
        if (fileShard === shard) {
            examples.push(...fileExamples);
        }
        before += fileExamples.length;
    }
    return examples;
}

/** The name an example is known by: its file and the line of its fence. */
export function exampleName(example: DocsExample) {
    return `${example.file}:${example.line}`;
}

/**
 * A short hash of the example's source: with its file, the key of its entry
 * in a core's list of known failures (`exampleKey`). Editing an example
 * changes it, so the example is tested afresh; editing anything else on the
 * page, which moves the example's line, does not.
 */
export function exampleHash(example: DocsExample) {
    return createHash("sha256")
        .update(example.source)
        .digest("hex")
        .slice(0, HASH_LENGTH);
}

const HASH_LENGTH = 10;

/** The key of an example in a list of known failures: `file#hash`. */
export function exampleKey(example: DocsExample) {
    return `${example.file}#${exampleHash(example)}`;
}

/**
 * Why an example failed on a core: `group`, the kind of its first failure
 * (what `knownFailures/*.ts` sorts its entries by), `detail`, that failure in
 * one line, and the message.
 */
export class DocsExampleFailure extends Error {
    constructor(
        readonly group: string,
        readonly detail: string,
        message: string,
        options?: { cause?: unknown },
    ) {
        super(message, options);
    }
}

/** The first line of `text`. */
function firstLine(text: string) {
    return text.split("\n")[0].trim();
}

/** The text of a thrown value. */
function messageOf(e: unknown) {
    return e instanceof Error ? e.message : String(e);
}

/** Throws if the errors `errors` the document reported are not as the
 * example is marked: some, if marked `expect-error`, and none if not. The
 * group of a failure is the first error's (`errorGroup`). */
function checkErrors(example: DocsExample, errors: DiagnosticRecord[]) {
    const name = exampleName(example);
    if (example.meta.includes(EXPECT_ERROR_MARKER)) {
        if (errors.length === 0) {
            throw new DocsExampleFailure(
                "no error where one is expected",
                "marked expect-error, but has no error",
                `The docs example at ${name} is marked \`${EXPECT_ERROR_MARKER}\` but has no error.`,
            );
        }
    } else if (errors.length > 0) {
        throw new DocsExampleFailure(
            errorGroup(errors[0]),
            firstLine(
                `${errors[0].code ?? "(no code)"}: ${errors[0].message ?? ""}`,
            ),
            `The docs example at ${name} (\`${example.lang}\`) has ${errors.length === 1 ? "an error" : `${errors.length} errors`}. If it shows an error on purpose, mark it \`${EXPECT_ERROR_MARKER}\` after the language.\n` +
                errors
                    .map(
                        (e) =>
                            `- ${e.code ?? "(no code)"} at line ${e.position?.start?.line ?? "?"} of the example: ${e.message}`,
                    )
                    .join("\n"),
        );
    }
}

/**
 * Load `example` on the JavaScript core and work out all its state
 * variables. Throws, naming the example, if that throws (marked
 * `expect-error` or not), if the document has an error and the example is
 * not marked `expect-error`, or if it has none and is.
 */
export async function loadDocsExample(example: DocsExample) {
    const name = exampleName(example);

    let errors: DiagnosticRecord[];
    try {
        const { core } = await createTestCore({ doenetML: example.source });
        await core.returnAllStateVariables(false, true);
        errors = core.core!.diagnostics.filter(isErrorRecord);
    } catch (e) {
        // An example that shows an error must still load (DIAGNOSTICS-2.5).
        throw new DocsExampleFailure(
            "does not load",
            firstLine(messageOf(e)),
            `The docs example at ${name} (\`${example.lang}\`) does not load: ${messageOf(e)}`,
            { cause: e },
        );
    }

    checkErrors(example, errors);
}

/**
 * Load `example` on the cells core, through `HeadlessCore`, and read its flat
 * DAST, what the renderers would draw. Throws, naming the example, if either
 * throws, and on its errors as `loadDocsExample` does. The group of an
 * unexpected error is the first error's: its code, and its message with the
 * names quoted in it left out, so that the examples failing for one reason
 * share a group.
 */
export async function loadDocsExampleOnCells(example: DocsExample) {
    const name = exampleName(example);
    const made = await headlessFactory("cells");

    let core: HeadlessCore;
    try {
        core = await made.create({ doenetML: example.source });
    } catch (e) {
        throw new DocsExampleFailure(
            "does not load",
            firstLine(messageOf(e)),
            `The docs example at ${name} (\`${example.lang}\`) does not load on the cells core: ${messageOf(e)}`,
            { cause: e },
        );
    }

    try {
        let errors: DiagnosticRecord[];
        try {
            errors = (await core.getDiagnostics()).filter(isErrorRecord);
        } catch (e) {
            throw new DocsExampleFailure(
                "getDiagnostics throws",
                firstLine(messageOf(e)),
                `The docs example at ${name} loads on the cells core, but getDiagnostics throws: ${messageOf(e)}`,
                { cause: e },
            );
        }

        try {
            await core.getFlatDast();
        } catch (e) {
            throw new DocsExampleFailure(
                "getFlatDast throws",
                firstLine(messageOf(e)),
                `The docs example at ${name} loads on the cells core, but getFlatDast throws: ${messageOf(e)}`,
                { cause: e },
            );
        }

        checkErrors(example, errors);
    } finally {
        await core.terminate();
    }
}

/** The group of an unexpected error: its code and its message, with what
 * it quotes (names, values) replaced by `…`. */
function errorGroup(error: DiagnosticRecord) {
    const message = (error.message ?? "")
        .replace(/<[^<>\s]+\s*\/?>/g, "<…>")
        .replace(/"[^"]*"/g, '"…"')
        .replace(/'[^']*'/g, "'…'")
        .replace(/`[^`]*`/g, "`…`")
        .replace(/\$[\w.[\]]+/g, "$…")
        .replace(/\d+(\.\d+)?/g, "N");
    return `error ${error.code ?? "(no code)"}: ${message}`;
}

/** What each core checks of an example. */
const LOADERS: Record<CoreName, (example: DocsExample) => Promise<void>> = {
    js: loadDocsExample,
    cells: loadDocsExampleOnCells,
};

/** The known failures of each core, by `exampleKey`. */
export const KNOWN_FAILURES: Record<CoreName, Record<string, KnownFailure>> = {
    js: JS_KNOWN_FAILURES,
    cells: CELLS_KNOWN_FAILURES,
};

const CORE_TITLES: Record<CoreName, string> = {
    js: "JavaScript core",
    cells: "cells core",
};

/**
 * Each example's result on `core`, appended to `DOCS_EXAMPLES_REPORT` as a
 * line of JSON when it is set; `scripts/update-docs-examples-known-failures.ts`
 * reads it.
 */
function report(
    core: CoreName,
    example: DocsExample,
    failure: unknown,
    expected: KnownFailure | undefined,
) {
    const file = process.env.DOCS_EXAMPLES_REPORT;
    if (!file) return;
    const result =
        failure === undefined
            ? expected
                ? "unexpected pass"
                : "pass"
            : expected
              ? "expected fail"
              : "fail";
    fs.appendFileSync(
        file,
        JSON.stringify({
            core,
            key: exampleKey(example),
            name: exampleName(example),
            result,
            group:
                failure === undefined
                    ? undefined
                    : failure instanceof DocsExampleFailure
                      ? failure.group
                      : "throws",
            detail:
                failure === undefined
                    ? undefined
                    : failure instanceof DocsExampleFailure
                      ? failure.detail
                      : firstLine(messageOf(failure)),
            message: failure === undefined ? undefined : messageOf(failure),
        }) + "\n",
    );
}

/**
 * The tests of the examples `examples`: one per example and core, named by
 * its file, line and hash, each core in a `describe` of its own. An example
 * in the core's known failures must fail: if it passes, the test fails.
 */
export function describeDocsExamples(title: string, examples: DocsExample[]) {
    describe(`${title} @docsExamples`, () => {
        it("finds examples", () => {
            expect(examples.length).toBeGreaterThan(0);
        });
        for (const core of ["js", "cells"] as CoreName[]) {
            // The older Rust core (`DOENET_TEST_CORE=rust`) stands in for the
            // JavaScript core of `createTestCore`; the cells core's tests
            // don't use it, and are left out of that run, as the principle
            // cases are.
            describe.skipIf(
                core === "cells" && process.env.DOENET_TEST_CORE === "rust",
            )(CORE_TITLES[core], () => {
                for (const example of examples) {
                    const key = exampleKey(example);
                    const expected = KNOWN_FAILURES[core][key];
                    it(`${exampleName(example)} (#${exampleHash(example)})`, async () => {
                        let failure: unknown = undefined;
                        try {
                            await LOADERS[core](example);
                        } catch (e) {
                            failure = e ?? Error(String(e));
                        }
                        report(core, example, failure, expected);
                        if (expected) {
                            expect(
                                failure,
                                `expected to fail on the ${CORE_TITLES[core]} (${expected.ref}: ${expected.reason}), but it passes: remove "${key}" from knownFailures/${core}.ts`,
                            ).toBeDefined();
                        } else if (failure !== undefined) {
                            throw failure;
                        }
                    });
                }
            });
        }
    });
}
