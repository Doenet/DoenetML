import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import {
    isErrorRecord,
    type DiagnosticRecord,
    type HeadlessComponent,
    type HeadlessCore,
} from "@doenet/utils";
import { doenetSchema } from "@doenet/static-assets/schema";
import { isTypedListTag } from "@doenet/parser";
import { createTestCore } from "../utils/test-core";
import { CORES, headlessFactory, type CoreName } from "../utils/headless-cores";
import type { KnownFailure } from "./knownFailures/knownFailure";
import { JS_KNOWN_FAILURES } from "./knownFailures/js";
import { CELLS_KNOWN_FAILURES } from "./knownFailures/cells";
import { EXPECTATION_KNOWN_FAILURES } from "./knownFailures/expectations";
import { ROUND_TRIP_KNOWN_FAILURES } from "./knownFailures/roundTrip";
import { parse as parseYaml } from "yaml";
import {
    DOCS_EXPECTATION_FENCE_INFO,
    docsExpectationProblems,
    type DocsExpectation,
} from "../principles/specCases";
import { CORE_FAULT } from "../principles/referenceChecks";
import { loadSeed, roundTrip, runCase } from "../principles/runCase";
import { type NamedFailure } from "../principles/namedFailures";
import {
    checkMarked,
    reportDrift,
    reportsDrift,
} from "../principles/markerDrift";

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
 *   interface, run through the core API (`createCellsApiHeadlessCoreFactory`,
 *   as the principle cases reach it), its flat DAST, what the renderers would draw, is read
 *   (`getFlatDast`), and then every public property of every component
 *   (`readAllProperties`): the walk goes from the document down
 *   `getChildren`, so it reaches hidden components and a `<setup>`'s content,
 *   which no renderer draws, and reads each property the schema lists for the
 *   component's type. That checks what `returnAllStateVariables` checks of
 *   public properties on the JavaScript core; the JavaScript core's internal
 *   state variables are its own, and aren't checked on the cells core.
 *
 * On either, it fails if that throws or if the document has an error
 * diagnostic, taken after everything is read: an example that shows a red box
 * is as broken to a reader as one that does not load. A property that throws
 * when read fails the example, naming the component and the property.
 *
 * An example that shows an error on purpose says so with the word
 * `expect-error` after the language (` ```doenet-example expect-error`); the
 * docs' renderers read only the language, so the word changes nothing there.
 * Such an example must load and have an error, on each core.
 *
 * An example that a core fails because of a bug in the core, not in the
 * example, is listed in that core's known failures (`knownFailures/js.ts`,
 * `knownFailures/cells.ts`, one JSON file per docs page), with the issue
 * that tracks it and a one-line reason. A listed example must fail: if it passes, its test fails, so the
 * lists can't go stale. An entry is keyed by the example's file and a short
 * hash of its source (`exampleKey`), not by its line, which moves whenever
 * the page above it is edited: editing the example tests it afresh, and
 * editing the rest of the page leaves the list alone.
 *
 * An example may carry an **expectation**: a fence whose info string is
 * `yaml expect`, right after the example (only blank lines between), that
 * says what the page says the example shows. It is a case of the spec files'
 * format (`docs/principles/README.md`, "Cases") without `doenetML` and
 * `name`, which come from the example, and without `principle` and
 * `expectedFailures`; the docs drop it from the built page
 * (`packages/docs-nextra/scripts/drop-doenet-expectations.ts`). Finding the
 * examples fails on an expectation that follows no example, that isn't
 * valid YAML, or that isn't well formed (`docsExpectationProblems`). An
 * example with an expectation has one more test per core, which runs the
 * expectation as a case through `HeadlessCore` on that core, by the case
 * runner's own code (`../principles/runCase.ts`), steps and checks
 * included. A core's known failures of the expectations are listed in
 * `knownFailures/expectations.ts`, by `exampleKey`, with the issue and a
 * reason, and a listed expectation that passes fails its test, as a listed
 * case does.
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
    /** What the page says the example shows: the `yaml expect` fence right
     * after it, and the line of that fence. */
    expectation?: { line: number; expect: DocsExpectation };
};

/** The words of the info string of a docs example's expectation. */
const [EXPECTATION_LANG, EXPECTATION_MARKER] =
    DOCS_EXPECTATION_FENCE_INFO.split(" ");

/**
 * The DoenetML examples among the fenced code blocks of `content`, the text of
 * the `.mdx` file `file`. A fence is three or more backticks or tildes,
 * indented or not (one in a JSX element is indented); it is closed by a
 * fence of the same character at least as long. Each line of the block loses
 * as much of its indentation as the opening fence had, as in CommonMark.
 *
 * A `yaml expect` fence right after an example, with only blank lines
 * between, is that example's expectation. Throws, naming the line, on one
 * that follows no example (or follows one that has one already), that isn't
 * valid YAML, or that isn't well formed (`docsExpectationProblems`), on
 * a fence whose info string looks like an expectation's but isn't
 * (`yaml expects`, `YAML expect`), and on a YAML fence never closed.
 */
export function findDocsExamples(content: string, file: string) {
    const examples: DocsExample[] = [];
    const lines = content.split(/\r?\n/);
    // The example just closed, while nothing but blank lines follows it.
    let last: DocsExample | undefined;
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
            if (!match && text.trim() !== "") last = undefined;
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
            const where = `${file}:${open.line}`;
            if (DOENETML_EXAMPLE_LANGUAGES.includes(open.lang)) {
                last = {
                    file,
                    line: open.line,
                    lang: open.lang,
                    meta: open.meta,
                    source: open.body.join("\n"),
                };
                examples.push(last);
            } else if (
                open.lang === EXPECTATION_LANG &&
                open.meta.length === 1 &&
                open.meta[0] === EXPECTATION_MARKER
            ) {
                if (last === undefined || last.expectation !== undefined) {
                    throw Error(
                        `${where}: an expectation (\`${DOCS_EXPECTATION_FENCE_INFO}\`) that doesn't follow an example: write it right after the example it is about`,
                    );
                }
                let expect: unknown;
                try {
                    expect = parseYaml(open.body.join("\n"));
                } catch (e) {
                    throw Error(
                        `${where}: the expectation isn't valid YAML: ${e}`,
                    );
                }
                const problems = docsExpectationProblems(expect);
                if (problems.length > 0) {
                    throw Error(`${where}: ${problems.join("; ")}`);
                }
                last.expectation = {
                    line: open.line,
                    expect: expect as DocsExpectation,
                };
                last = undefined;
            } else {
                if (
                    /^ya?ml$/i.test(open.lang) &&
                    open.meta.some((word) => /^expect/i.test(word))
                ) {
                    throw Error(
                        `${where}: a fence \`${[open.lang, ...open.meta].join(" ")}\` that isn't an expectation; an expectation's fence is \`${DOCS_EXPECTATION_FENCE_INFO}\``,
                    );
                }
                last = undefined;
            }
            open = undefined;
            continue;
        }

        const leading = text.match(/^\s*/)![0].length;
        open.body.push(text.slice(Math.min(leading, open.indent)));
    }

    // An expectation never closed runs to the end of the file in the built
    // page, which drops it: without this it would be checked by nothing.
    if (
        open !== undefined &&
        (DOENETML_EXAMPLE_LANGUAGES.includes(open.lang) ||
            /^ya?ml$/i.test(open.lang))
    ) {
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
 * example is marked: some, if marked `expect-error`, and none if not; or if
 * one is the core's own fault (`CORE_FAULT`), however it is marked. The
 * group of a failure is the first error's (`errorGroup`). */
export function checkErrors(
    example: DocsExample,
    errors: DiagnosticRecord[],
    { atLoad = false } = {},
) {
    const name = exampleName(example);
    const fault = errors.find((e) => e.code === CORE_FAULT);
    if (fault) {
        throw new DocsExampleFailure(
            errorGroup(fault),
            firstLine(`${fault.code}: ${fault.message ?? ""}`),
            `The docs example at ${name} makes the core fail at line ${fault.position?.start?.line ?? "?"} of the example, which no marker expects: ${fault.message}`,
        );
    }
    if (example.meta.includes(EXPECT_ERROR_MARKER)) {
        // An error may come only once the properties are read.
        if (atLoad) return;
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
 * The schema's property names of each component type: what an author reads as
 * `$c.name`, the public state variables. A type the schema doesn't have (a
 * core's internal one, such as `_ref`) has none.
 */
let schemaProperties: Map<string, string[]> | undefined;
function propertyNamesOf(componentType: string) {
    if (!schemaProperties) {
        schemaProperties = new Map(
            (
                doenetSchema.elements as {
                    name: string;
                    properties?: { name: string }[];
                }[]
            ).map((element) => [
                element.name,
                (element.properties ?? []).map((p) => p.name),
            ]),
        );
    }
    // A typed list (`numberList`, …) is not a tag: the parser rewrites a
    // typed list tag to a `<list>`, whose properties it has.
    return (
        schemaProperties.get(componentType) ??
        (isTypedListTag(componentType) ? schemaProperties.get("list") : []) ??
        []
    );
}

/**
 * Read every public property of every component of the document on `core`,
 * through `HeadlessCore` alone, as the JavaScript run's
 * `returnAllStateVariables` works out every state variable. The walk starts
 * at the document, the component that the flat DAST's root element draws
 * (`HeadlessCore` names no root otherwise), and goes down `getChildren`, so it
 * reaches what no renderer draws: hidden components and the content of a
 * `<setup>`. It doesn't reach a component that is no one's child: an
 * attribute's component, and content a core hasn't created (an unopened
 * `<solution>`, a `<select>`'s options it didn't select). Each component's
 * properties are those the schema lists for its type (`readProperties` leaves
 * out a name the component doesn't have). Throws a `DocsExampleFailure`,
 * naming the component and the property, if reading a property throws.
 */
export async function readAllProperties(core: HeadlessCore, name: string) {
    const flatDast = await core.getFlatDast();
    const rootRef = flatDast.children.find(
        (child) => typeof child === "object",
    );
    const rootElement =
        rootRef === undefined ? undefined : flatDast.elements[rootRef.id];
    if (rootElement?.type !== "element") {
        throw new DocsExampleFailure(
            "no document in the flat DAST",
            "the flat DAST's root has no element",
            `The docs example at ${name}: the flat DAST's root has no element, so the document can't be walked.`,
        );
    }
    const root: HeadlessComponent = {
        componentIdx: rootElement.data.id,
        componentType: rootElement.name,
    };

    const seen = new Set<number>();
    const toVisit = [root];
    while (toVisit.length > 0) {
        const component = toVisit.pop()!;
        if (seen.has(component.componentIdx)) continue;
        seen.add(component.componentIdx);
        const names = propertyNamesOf(component.componentType);
        if (names.length > 0) {
            try {
                await core.readProperties(component.componentIdx, names);
            } catch (e) {
                // Read them one at a time, to name the one that throws.
                let property = "(one of them)";
                let thrown = e;
                for (const one of names) {
                    try {
                        await core.readProperties(component.componentIdx, [
                            one,
                        ]);
                    } catch (e1) {
                        property = one;
                        thrown = e1;
                        break;
                    }
                }
                const where = `<${component.componentType}> (componentIdx ${component.componentIdx}), property ${property}`;
                throw new DocsExampleFailure(
                    "a property throws when read",
                    firstLine(`${where}: ${messageOf(thrown)}`),
                    `The docs example at ${name}: reading a property throws: ${where}: ${messageOf(thrown)}`,
                    { cause: thrown },
                );
            }
        }
        let children: HeadlessComponent[];
        try {
            children = await core.getChildren(component.componentIdx);
        } catch (e) {
            const where = `<${component.componentType}> (componentIdx ${component.componentIdx})`;
            throw new DocsExampleFailure(
                "getChildren throws",
                firstLine(`${where}: ${messageOf(e)}`),
                `The docs example at ${name}: getChildren throws: ${where}: ${messageOf(e)}`,
                { cause: e },
            );
        }
        // Depth first, in document order.
        toVisit.push(...children.reverse());
    }
    return seen.size;
}

/**
 * Load `example` on the cells core, through `HeadlessCore`, read its flat
 * DAST, what the renderers would draw, and then every public property of
 * every component (`readAllProperties`). Throws, naming the example, if any
 * of that throws, and on its errors as `loadDocsExample` does, the errors
 * taken after the properties are read. The group of an unexpected error is
 * the first error's: its code, and its message with the names quoted in it
 * left out, so that the examples failing for one reason share a group. An
 * error that only reading the properties reported is grouped as "a property
 * reports an error".
 */
export async function loadDocsExampleOnCells(example: DocsExample) {
    const name = exampleName(example);
    const made = await headlessFactory("cells");

    let core: HeadlessCore;
    try {
        core = await made.create({
            doenetML: example.source,
            seed: loadSeed(1, 1),
        });
    } catch (e) {
        throw new DocsExampleFailure(
            "does not load",
            firstLine(messageOf(e)),
            `The docs example at ${name} (\`${example.lang}\`) does not load on the cells core: ${messageOf(e)}`,
            { cause: e },
        );
    }

    try {
        const errorsOf = async () => {
            try {
                return (await core.getDiagnostics()).filter(isErrorRecord);
            } catch (e) {
                throw new DocsExampleFailure(
                    "getDiagnostics throws",
                    firstLine(messageOf(e)),
                    `The docs example at ${name} loads on the cells core, but getDiagnostics throws: ${messageOf(e)}`,
                    { cause: e },
                );
            }
        };
        const errorsAtLoad = await errorsOf();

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

        // An error at load is the example's first failure, as it was
        // before the sweep, so it keeps its group.
        checkErrors(example, errorsAtLoad, { atLoad: true });

        await readAllProperties(core, name);

        const errors = await errorsOf();
        try {
            checkErrors(example, errors);
        } catch (e) {
            if (e instanceof DocsExampleFailure && errors.length > 0) {
                throw new DocsExampleFailure(
                    "a property reports an error",
                    e.detail,
                    `${e.message}\n(The error was reported only once every property was read.)`,
                    { cause: e },
                );
            }
            throw e;
        }

        // A save and reload gives the same document (exit criterion 4).
        const savedState = await core.serializeState();
        const before = await core.getFlatDast();
        await core.terminate();
        core = await made.create({
            doenetML: example.source,
            savedState,
            seed: loadSeed(1, 1),
        });
        const differences = await roundTrip(
            core,
            before,
            savedState,
            "after a save and reload",
        );
        if (differences.length > 0) {
            throw new DocsExampleFailure(
                "a save and reload changes it",
                firstLine(differences[0]),
                `The docs example at ${name} is not the same after a save and reload on the cells core:\n${differences.join("\n")}`,
            );
        }
    } finally {
        await core.terminate();
    }
}

/**
 * The save and reload of a docs example the cells core is known to fail
 * (exit criterion 4): loaded, its properties read as its check reads them,
 * whatever it shows or reports, then saved, reloaded and compared
 * (`roundTrip`). The differences, one per line; `undefined` when it doesn't
 * load or draw, so there is nothing to save. Its known failure's verdict is
 * its own test's: this one reports only what a reload changes.
 */
export async function roundTripDocsExampleOnCells(
    example: DocsExample,
): Promise<string[] | undefined> {
    const name = exampleName(example);
    const made = await headlessFactory("cells");
    let core: HeadlessCore;
    try {
        core = await made.create({
            doenetML: example.source,
            seed: loadSeed(1, 1),
        });
    } catch {
        return undefined;
    }
    try {
        try {
            await core.getFlatDast();
        } catch {
            return undefined;
        }
        try {
            await readAllProperties(core, name);
        } catch {
            // What a property reports is the known failure's; the state
            // saved is what reading left, as on the example's own check.
        }
        const savedState = await core.serializeState();
        const before = await core.getFlatDast();
        await core.terminate();
        core = await made.create({
            doenetML: example.source,
            savedState,
            seed: loadSeed(1, 1),
        });
        return await roundTrip(
            core,
            before,
            savedState,
            "after a save and reload",
        );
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
 * Checks `example`'s expectation on `core`: runs it as a case, on the
 * example's source, by the case runner's code (`runCase`). `expected` is the
 * core's known failure of it, from `knownFailures/expectations.ts`: an
 * expectation listed there must fail as its `fails` names
 * (`../principles/namedFailures.ts`), and one not listed must pass. Throws
 * otherwise, except that on the cells core a listed one that passes, or
 * fails other than as named, is reported (`../principles/markerDrift.ts`).
 */
export async function checkExpectation(
    core: CoreName,
    example: DocsExample,
    expected: NamedFailure | undefined = EXPECTATION_KNOWN_FAILURES[core][
        exampleKey(example)
    ],
) {
    const { line, expect: expectation } = example.expectation!;
    const failures = await runCase(
        { doenetML: example.source, ...expectation },
        core,
    );
    if (expected) {
        const where = `"${exampleKey(example)}" in EXPECTATION_KNOWN_FAILURES.${core} (knownFailures/expectations.ts)`;
        checkMarked(
            core,
            failures,
            expected,
            `${exampleKey(example)}: its expectation`,
            where,
            `remove ${where}`,
            `the expectation of ${exampleName(example)} (line ${line}) on the ${CORE_TITLES[core]}: `,
        );
    } else {
        expect(
            failures.join("\n"),
            `the expectation of ${exampleName(example)} (line ${line})`,
        ).toBe("");
    }
}

/** The test of `example`'s expectation on `core` (`checkExpectation`). */
function itExpectation(core: CoreName, example: DocsExample) {
    it(`${exampleName(example)} (#${exampleHash(example)}): its expectation, at line ${example.expectation!.line}`, async () => {
        await checkExpectation(core, example);
    });
}

/**
 * The tests of the examples `examples`: one per example and core, named by
 * its file, line and hash, each core in a `describe` of its own, and one
 * more per example and core for an example's expectation (`itExpectation`).
 * An example in the core's known failures must fail: if it passes, the test
 * fails, on the JavaScript core; on the cells core it is reported as an
 * unexpected pass instead (`../principles/markerDrift.ts`).
 */
/** The test of a cells known failure's save and reload: it reloads the
 * same, unless `ROUND_TRIP_KNOWN_FAILURES` lists it, when it must not. */
function itRoundTrip(example: DocsExample, key: string) {
    it(`${exampleName(example)} (#${exampleHash(example)}): a save and reload`, async () => {
        const differences = await roundTripDocsExampleOnCells(example);
        const listed = ROUND_TRIP_KNOWN_FAILURES[key];
        if (listed) {
            expect(
                differences?.length ?? 0,
                `expected a save and reload to change it (${listed.ref}: ${listed.reason}), but it reloads the same: remove "${key}" from knownFailures/roundTrip.ts`,
            ).toBeGreaterThan(0);
        } else {
            expect(
                (differences ?? []).join("\n"),
                `The docs example at ${exampleName(example)} is not the same after a save and reload on the cells core`,
            ).toBe("");
        }
    });
}

export function describeDocsExamples(title: string, examples: DocsExample[]) {
    describe(`${title} @docsExamples`, () => {
        it("finds examples", () => {
            expect(examples.length).toBeGreaterThan(0);
        });
        for (const core of CORES) {
            // The older Rust core (`DOENET_TEST_CORE=rust`) stands in for the
            // JavaScript core of `createTestCore`; the cells core's tests
            // don't use it, and are left out of that run, as the principle
            // cases are.
            describe.skipIf(
                core !== "js" && process.env.DOENET_TEST_CORE === "rust",
            )(CORE_TITLES[core], () => {
                for (const example of examples) {
                    const key = exampleKey(example);
                    const expected = KNOWN_FAILURES[core][key];
                    if (example.expectation) {
                        itExpectation(core, example);
                    }
                    // A known failure's save and reload, run all the same
                    // and checked apart (exit criterion 4).
                    if (core === "cells" && expected) {
                        itRoundTrip(example, key);
                    }
                    it(`${exampleName(example)} (#${exampleHash(example)})`, async () => {
                        let failure: unknown = undefined;
                        try {
                            await LOADERS[core](example);
                        } catch (e) {
                            failure = e ?? Error(String(e));
                        }
                        report(core, example, failure, expected);
                        if (expected && failure === undefined) {
                            const message = `expected to fail on the ${CORE_TITLES[core]} (${expected.ref}: ${expected.reason}), but it passes: remove "${key}" from knownFailures/${core}.ts`;
                            // On the cells core, reported, not failed
                            // (../principles/markerDrift.ts).
                            if (reportsDrift(core)) {
                                reportDrift(
                                    core,
                                    "unexpected pass",
                                    key,
                                    message,
                                );
                            } else {
                                expect(failure, message).toBeDefined();
                            }
                        } else if (!expected && failure !== undefined) {
                            throw failure;
                        }
                    });
                }
            });
        }
    });
}
