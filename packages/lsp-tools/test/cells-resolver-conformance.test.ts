/**
 * Conformance of the language server's completions with the cells core's
 * resolution, over a shared corpus (#2951): every docs example
 * (`packages/docs-nextra/content`, the fences the docs render with the
 * core). For each reference `$a.b.c` the cells core resolves (no unknown
 * reference diagnostic where it is written), the source is cut after its
 * `$` and after each `.`, as an author types it, and the completions there,
 * through the core API (`apiResolverCore`), must offer the name that comes
 * next.
 *
 * The steps it does not offer today are `KNOWN_MISSES`, each with the reason
 * it is missed. The test compares the misses with that list exactly: a new
 * miss fails it, and so does a listed miss that is now offered, whose entry
 * then goes.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { doenetSchema } from "@doenet/static-assets/schema";
import { loadCore, type DoenetCore } from "../../doenetml-core/src";
import { AutoCompleter, RustResolverAdapter, apiResolverCore } from "../src";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg/cells_wasm_bg.wasm", import.meta.url),
);
const CONTENT = fileURLToPath(
    new URL("../../docs-nextra/content", import.meta.url),
);

const takesIndexSet = new Set(
    doenetSchema.elements
        .filter((el: any) => el.takesIndex)
        .map((el: any) => el.name as string),
);

/** The code block languages the docs render with the core
 * (`DOENETML_EXAMPLE_LANGUAGES` in the docs examples' tests). */
const LANGUAGES = new Set([
    "doenet-example",
    "doenet-editor",
    "doenet-editor-horiz",
    "doenet-viewer",
]);

/** The steps the completions miss today, as `file $reference @step`, each
 * with why. A key appears once for each time it is missed. */
const KNOWN_MISSES: [string, string][] = [
    // A name inside a copy, reached through the copy's name: the
    // completions offer the copy's attributes instead.
    ["concepts/references.mdx $copy2.h @h", "a name inside a copy"],
    ["concepts/references.mdx $copy4.t @t", "a name inside a copy"],
    // A repeat's value bound to a component (of a repeat, a collect or a
    // list of components): its members are not offered.
    [
        "guides/advanced-mathematical-questions.mdx $input.value @value",
        "the members of a repeat's value bound to a component",
    ],
    [
        "reference/collect.mdx $word.value @value",
        "the members of a repeat's value bound to a component",
    ],
    [
        "reference/repeat.mdx $d.P @P",
        "the members of a repeat's value bound to a component",
    ],
    [
        "reference/repeat.mdx $d.L @L",
        "the members of a repeat's value bound to a component",
    ],
    [
        "reference/collect.mdx $c.radius @radius",
        "the property of a collect's components",
    ],
    // A named <case> of a <conditionalContent>: a name in a branch is
    // offered only after the choice's name, but the cells core resolves
    // the case's own name from outside.
    [
        "reference/case.mdx $case1.conditionSatisfied @case1",
        "a named case of a conditionalContent",
    ],
    [
        "reference/case.mdx $case1.conditionSatisfied @conditionSatisfied",
        "a named case of a conditionalContent",
    ],
    [
        "reference/case.mdx $case2.conditionSatisfied @case2",
        "a named case of a conditionalContent",
    ],
    [
        "reference/case.mdx $case2.conditionSatisfied @conditionSatisfied",
        "a named case of a conditionalContent",
    ],
    // Properties the completions do not list: a response reached by its
    // input's name, an array's entries by number, and properties the
    // offered list leaves out.
    [
        "reference/answer.mdx $ans1.currentResponses.input2 @input2",
        "a response reached by its input's name",
    ],
    [
        "reference/answer.mdx $ans1.submittedResponses.input2 @input2",
        "a response reached by its input's name",
    ],
    ["reference/list.mdx $l.unordered @unordered", "a property not listed"],
    ["reference/list.mdx $l.maxNumber @maxNumber", "a property not listed"],
    [
        "reference/mathInput.mdx $roots.numItems @numItems",
        "a property not listed",
    ],
    ...Array.from(
        { length: 3 },
        () =>
            [
                [
                    "reference/odeSystem.mdx $pendulum.numericalSolution1 @numericalSolution1",
                    "an array's entry by number",
                ],
                [
                    "reference/odeSystem.mdx $pendulum.numericalSolution2 @numericalSolution2",
                    "an array's entry by number",
                ],
            ] as [string, string][],
    ).flat(),
    ["reference/ray.mdx $dirVector.x1 @x1", "an array's entry by number"],
    ["reference/ray.mdx $dirVector.x2 @x2", "an array's entry by number"],
    [
        "reference/spreadsheet.mdx $foods.cellA2 @cellA2",
        "a spreadsheet's cell by its address",
    ],
];

/** The DoenetML examples of the docs, as `[file, source]`, the file
 * relative to the docs' content. An example that shows an error is left
 * out. */
function docsExamples(): [string, string][] {
    const out: [string, string][] = [];
    const walk = (dir: string) => {
        for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
            const file = path.join(dir, entry.name);
            if (entry.isDirectory()) {
                walk(file);
                continue;
            }
            if (!/\.mdx?$/.test(entry.name)) continue;
            let open: { indent: number; fence: string; body: string[] } | null =
                null;
            for (const line of fs.readFileSync(file, "utf8").split("\n")) {
                if (!open) {
                    const m = line.match(
                        /^(\s*)(`{3,}|~{3,})\s*([^\s`]*)(.*)$/,
                    );
                    if (m && LANGUAGES.has(m[3]) && !/expect-error/.test(m[4]))
                        open = { indent: m[1].length, fence: m[2], body: [] };
                    continue;
                }
                const close = line.match(/^\s*(`{3,}|~{3,})\s*$/);
                if (
                    close &&
                    close[1][0] === open.fence[0] &&
                    close[1].length >= open.fence.length
                ) {
                    out.push([
                        path.relative(CONTENT, file),
                        open.body.join("\n"),
                    ]);
                    open = null;
                    continue;
                }
                const indent = line.length - line.trimStart().length;
                open.body.push(line.slice(Math.min(open.indent, indent)));
            }
        }
    };
    walk(CONTENT);
    return out;
}

/** A bare reference, as the macro grammar reads one (`SimpleIdent`
 * steps), not followed by an index, a call or another step. */
const REFERENCE = /\$([A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*)(?![\w[(]|\.[A-Za-z_])/g;

let core: DoenetCore;
beforeAll(async () => {
    core = await loadCore({ wasm: fs.readFileSync(WASM) });
});

async function labelsAt(source: string, offset: number): Promise<string[]> {
    const completer = new AutoCompleter(source);
    const resolver = apiResolverCore(core);
    const adapter = new RustResolverAdapter(completer.sourceObj, {
        core: resolver,
        takesIndexComponentTypes: takesIndexSet,
    });
    try {
        await adapter.init();
        completer.setRustResolverAdapter(adapter);
        const items = await completer.getCompletionItems(offset);
        return items.map((i) => i.label);
    } finally {
        resolver.dispose();
    }
}

describe("the language server's completions and the cells core's resolution", () => {
    it("offer each step of every reference the cells core resolves in the docs examples", async () => {
        const examples = docsExamples();
        expect(examples.length).toBeGreaterThan(1000);
        let steps = 0;
        const misses: string[] = [];
        for (const [file, source] of examples) {
            const analysis = core.analyze(source);
            // Where a reference the core does not resolve is written.
            const unresolved = new Set(
                analysis
                    .diagnostics()
                    .filter((d: any) => /unknown reference/i.test(d.message))
                    .map((d: any) => d.position?.start?.offset),
            );
            analysis.dispose();
            for (const m of source.matchAll(REFERENCE)) {
                const start = m.index!;
                if (unresolved.has(start)) continue;
                const end = start + m[0].length;
                const parts = m[1].split(".");
                let cut = start + 1;
                for (const part of parts) {
                    // The source as typed up to here, the reference's
                    // rest not yet written.
                    const typed = source.slice(0, cut) + source.slice(end);
                    steps++;
                    if (!(await labelsAt(typed, cut)).includes(part)) {
                        misses.push(`${file} ${m[0]} @${part}`);
                    }
                    cut += part.length + 1;
                }
            }
        }
        expect(steps).toBeGreaterThan(4000);
        expect(misses.sort()).toEqual(KNOWN_MISSES.map(([key]) => key).sort());
    }, 600_000);
});
