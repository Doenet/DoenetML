/**
 * Compare a traced run (`utils/trace-internal-reads.ts`) with the `internal`
 * tags: which tests read private state but are not tagged `internal`, and
 * which are tagged `internal` but read nothing private.
 *
 *     npm run trace:internal -w @doenet/doenetml-worker-javascript
 *
 * runs the suite with `DOENET_TRACE_INTERNAL=out/trace-internal` and then this
 * script, which writes `out/trace-internal/report.json` and prints a summary.
 * Pass `--list` to print every test to change.
 *
 * To check a few files, from this package:
 *
 *     rm -rf out/trace-internal
 *     DOENET_TRACE_INTERNAL=out/trace-internal npx vitest run <files> --includeTaskLocation
 *     npx vite-node scripts/trace-internal-report.ts --list
 *
 * Empty the directory first: the run appends to it, and this script reads
 * every `.jsonl` file in it. It reads `DOENET_TRACE_INTERNAL` too, relative
 * to this package, for a directory other than `out/trace-internal`.
 *
 * The trace takes the public property names from the generated
 * `doenet-schema.json`. After adding a public state variable, run
 * `npm run build:schema -w packages/static-assets` first, or a test that reads
 * it is reported as reading private state.
 *
 * Not every difference is a tag to change. Tagged `internal` without a traced
 * read is right for a test the trace cannot see: one that imports a module of
 * the JavaScript core and calls it directly, spies on a core's methods, runs
 * only on the JavaScript core (`describe.skipIf(DOENET_TEST_CORE === "rust")`),
 * or whose `beforeAll` reads private state for it (listed apart, as reads
 * outside a test).
 */
import fs from "node:fs";
import path from "node:path";

const dir = path.resolve(
    import.meta.dirname,
    "..",
    process.env.DOENET_TRACE_INTERNAL ?? "out/trace-internal",
);
const root = path.resolve(import.meta.dirname, "..");

type TestRecord = {
    file: string;
    test: string;
    id: string;
    line?: number;
    tags: string[];
    fails: boolean;
    reads: string[];
};
type OutsideRecord = {
    file: string;
    test: null;
    read: string;
    stack: string[];
};

const tests = new Map<string, TestRecord>();
const outside: OutsideRecord[] = [];
for (const name of fs.readdirSync(dir)) {
    if (!name.endsWith(".jsonl")) {
        continue;
    }
    for (const line of fs
        .readFileSync(path.join(dir, name), "utf-8")
        .split("\n")) {
        if (!line) {
            continue;
        }
        const record = JSON.parse(line);
        if (record.test === null) {
            outside.push(record);
            continue;
        }
        // A retried or repeated test is written once per run: keep the union.
        const previous = tests.get(record.id);
        if (previous) {
            previous.reads = [...new Set([...previous.reads, ...record.reads])];
        } else {
            tests.set(record.id, record);
        }
    }
}

const relative = (file: string) => path.relative(root, file);
const brief = (t: TestRecord) => ({
    file: relative(t.file),
    line: t.line,
    test: t.test,
    reads: t.reads,
});

const all = [...tests.values()].sort(
    (a, b) => a.file.localeCompare(b.file) || (a.line ?? 0) - (b.line ?? 0),
);
const reading = all.filter((t) => t.reads.length > 0);
const tagged = all.filter((t) => t.tags.includes("internal"));
const toAdd = reading.filter((t) => !t.tags.includes("internal"));
const toRemove = tagged.filter((t) => t.reads.length === 0);

const readCounts: Record<string, number> = {};
for (const t of reading) {
    for (const read of t.reads) {
        const kind = read.startsWith("stateValues.")
            ? "stateValues.<not in the schema>"
            : read;
        readCounts[kind] = (readCounts[kind] ?? 0) + 1;
    }
}

const report = {
    testsRun: all.length,
    readingPrivateState: reading.length,
    taggedInternal: tagged.length,
    toAdd: toAdd.map(brief),
    toRemove: toRemove.map(brief),
    readsOutsideTests: outside.map((r) => ({ ...r, file: relative(r.file) })),
    testsPerRead: Object.fromEntries(
        Object.entries(readCounts).sort((a, b) => b[1] - a[1]),
    ),
};
fs.writeFileSync(
    path.join(dir, "report.json"),
    JSON.stringify(report, null, 2) + "\n",
);

const byFile = (list: TestRecord[]) => {
    const counts: Record<string, number> = {};
    for (const t of list) {
        counts[relative(t.file)] = (counts[relative(t.file)] ?? 0) + 1;
    }
    return counts;
};

console.log(`Tests run: ${all.length}`);
console.log(`Read private state: ${reading.length}`);
console.log(`Tagged internal: ${tagged.length}`);
console.log(
    `Read private state, not tagged internal: ${toAdd.length}, in ${Object.keys(byFile(toAdd)).length} files`,
);
console.log(
    `Tagged internal, no private read traced: ${toRemove.length}, in ${Object.keys(byFile(toRemove)).length} files`,
);
console.log(
    `Files with a read outside a test (a beforeAll or describe body): ${new Set(outside.map((r) => r.file)).size}`,
);
if (process.argv.includes("--list")) {
    for (const [title, list] of [
        ["Not tagged internal, reads private state", toAdd],
        ["Tagged internal, no private read traced", toRemove],
    ] as const) {
        console.log(`\n${title}:`);
        for (const t of list) {
            console.log(
                `  ${relative(t.file)}:${t.line ?? "?"}  ${t.test}${t.reads.length ? `  [${t.reads.join(", ")}]` : ""}`,
            );
        }
    }
}
console.log(`\nWritten: ${relative(path.join(dir, "report.json"))}`);
