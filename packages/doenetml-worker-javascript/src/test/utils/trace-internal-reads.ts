/**
 * Which tests read private state: the check behind the `internal` tag.
 *
 * Off unless `DOENET_TRACE_INTERNAL` names a directory. Then `createTestCore`
 * hands each test a core wrapped by `traceCore`, and every read of private
 * state through it is written, per test, to a file in that directory:
 *
 * - a `stateValues` name that no component in
 *   `packages/static-assets/src/generated/doenet-schema.json` lists as a
 *   property;
 * - an entry's `activeChildren`, `replacements` or `sharedParameters`;
 * - `core.core.<anything>`, read or written, other than `core.core.diagnostics` and
 *   `core.core.saveImmediately`, which stand for a public diagnostics list
 *   and a save (`componentInfoObjects` is read as `core.core.componentInfoObjects`);
 * - the errors reported after load, taken with `takeErrorsReportedAfterLoad`;
 * - `rustCore.<anything>`: the JavaScript core's name resolver, which
 *   `createTestCore` hands back beside the core.
 *
 * A read made by an action helper of `utils/actions.ts` is not recorded: those
 * read `activeChildren` only to find an input's cell, the driver layer another
 * core supplies.
 *
 * A read made outside a test (a `beforeAll`, or a `describe` body) is recorded
 * with `test: null` and the file, to be assigned to the tests of its
 * `describe` by hand.
 *
 * Run it with `npm run trace:internal -w @doenet/doenetml-worker-javascript`,
 * which runs the suite this way and compares the result with the tags
 * (`scripts/trace-internal-report.ts`).
 *
 * What it cannot see: a test that imports a module of the JavaScript core and
 * calls it directly, or that spies on a core's methods. Those are tagged
 * `internal` by hand.
 */
import fs from "node:fs";
import path from "node:path";
import { threadId } from "node:worker_threads";
import { afterEach, beforeEach, expect } from "vitest";

const TRACE_DIR = process.env.DOENET_TRACE_INTERNAL;

/** Whether this run traces reads of private state. */
export const tracingInternalReads = Boolean(TRACE_DIR);

/** Every property name some component of the schema lists. */
const publicPropertyNames: Set<string> = (() => {
    if (!TRACE_DIR) {
        return new Set();
    }
    const schema = JSON.parse(
        fs.readFileSync(
            path.resolve(
                import.meta.dirname,
                "../../../../static-assets/src/generated/doenet-schema.json",
            ),
            "utf-8",
        ),
    );
    const names = new Set<string>();
    for (const element of schema.elements) {
        for (const property of element.properties ?? []) {
            names.add(property.name);
        }
    }
    return names;
})();

type CurrentTest = {
    id: string;
    file: string;
    name: string;
    line: number | undefined;
    tags: string[];
    fails: boolean;
    reads: Set<string>;
};

let current: CurrentTest | null = null;
/** Reads outside a test, per file, so each is written once. */
const readsOutsideTests = new Set<string>();

function outFile() {
    return path.join(TRACE_DIR!, `${process.pid}-${threadId}.jsonl`);
}

function write(record: Record<string, unknown>) {
    fs.appendFileSync(outFile(), JSON.stringify(record) + "\n");
}

/** Whether the read comes from an action helper (`utils/actions.ts`). */
function readByActionHelper() {
    const stack = new Error().stack ?? "";
    return /[\\/]test[\\/]utils[\\/]actions\.ts/.test(stack);
}

/** Record that the running test (or, outside a test, its file) read `what`. */
export function traceInternalRead(what: string) {
    if (!TRACE_DIR) {
        return;
    }
    if (current) {
        if (current.reads.has(what) || readByActionHelper()) {
            return;
        }
        current.reads.add(what);
        return;
    }
    const file = expect.getState().testPath ?? "(unknown)";
    const key = `${file}\0${what}`;
    if (readsOutsideTests.has(key) || readByActionHelper()) {
        return;
    }
    readsOutsideTests.add(key);
    write({
        file,
        test: null,
        read: what,
        stack: (new Error().stack ?? "")
            .split("\n")
            .filter(
                (line) =>
                    line.includes("/src/test/") &&
                    !line.includes("trace-internal-reads"),
            )
            .slice(0, 6)
            .map((line) => line.trim()),
    });
}

/**
 * Install the per-test bookkeeping. Called from the setup file; does nothing
 * unless `DOENET_TRACE_INTERNAL` is set.
 */
export function installInternalReadTracing() {
    if (!TRACE_DIR) {
        return;
    }
    fs.mkdirSync(TRACE_DIR, { recursive: true });
    beforeEach((context) => {
        const task = context.task;
        current = {
            id: task.id,
            file: task.file.filepath,
            name: task.fullTestName ?? task.fullName ?? task.name,
            line: task.location?.line,
            tags: task.tags ?? [],
            fails: Boolean(task.fails),
            reads: new Set(),
        };
    });
    afterEach(() => {
        if (!current) {
            return;
        }
        write({
            file: current.file,
            test: current.name,
            id: current.id,
            line: current.line,
            tags: current.tags,
            fails: current.fails,
            reads: [...current.reads].sort(),
        });
        current = null;
    });
}

const tracedEntries = new WeakMap<object, object>();

function traceStateValues(stateValues: object) {
    return new Proxy(stateValues, {
        get(target, key, receiver) {
            // `then` is read by `await` on a helper that returns
            // `stateValues`, not by the test.
            if (
                typeof key === "string" &&
                key !== "then" &&
                !publicPropertyNames.has(key)
            ) {
                traceInternalRead(`stateValues.${key}`);
            }
            return Reflect.get(target, key, receiver);
        },
    });
}

function traceEntry(entry: any) {
    if (entry === null || typeof entry !== "object") {
        return entry;
    }
    let traced = tracedEntries.get(entry);
    if (!traced) {
        let stateValues: object | undefined;
        traced = new Proxy(entry, {
            get(target, key, receiver) {
                if (
                    key === "activeChildren" ||
                    key === "replacements" ||
                    key === "sharedParameters"
                ) {
                    traceInternalRead(`entry.${key}`);
                }
                const value = Reflect.get(target, key, receiver);
                if (
                    key === "stateValues" &&
                    value !== null &&
                    typeof value === "object"
                ) {
                    stateValues ??= traceStateValues(value);
                    return stateValues;
                }
                return value;
            },
        });
        tracedEntries.set(entry, traced);
    }
    return traced;
}

function traceStateVariables(stateVariables: Record<string, any>) {
    return new Proxy(stateVariables, {
        get(target, key, receiver) {
            const value = Reflect.get(target, key, receiver);
            if (typeof key === "string" && /^-?\d+$/.test(key)) {
                return traceEntry(value);
            }
            return value;
        },
    });
}

function traceInternals(internals: any) {
    return new Proxy(internals, {
        get(target, key) {
            if (
                typeof key === "string" &&
                key !== "then" &&
                key !== "diagnostics" &&
                key !== "saveImmediately"
            ) {
                traceInternalRead(`core.core.${key}`);
            }
            const value = Reflect.get(target, key, target);
            return typeof value === "function" ? value.bind(target) : value;
        },
        // A test that replaces a part of the internals (a callback, a flag)
        // depends on them as much as one that reads them.
        set(target, key, value) {
            traceInternalRead(`core.core.${String(key)} (written)`);
            return Reflect.set(target, key, value, target);
        },
        defineProperty(target, key, descriptor) {
            traceInternalRead(`core.core.${String(key)} (written)`);
            return Reflect.defineProperty(target, key, descriptor);
        },
        deleteProperty(target, key) {
            traceInternalRead(`core.core.${String(key)} (written)`);
            return Reflect.deleteProperty(target, key);
        },
    });
}

/**
 * The core a test is given when tracing: reads of private state through it
 * are recorded. Methods run on the core itself, so its own reads are not.
 */
export function traceCore<T extends object>(core: T): T {
    if (!TRACE_DIR) {
        return core;
    }
    return new Proxy(core, {
        get(target, key) {
            const value = Reflect.get(target, key, target);
            if (key === "core") {
                return value === null || typeof value !== "object"
                    ? value
                    : traceInternals(value);
            }
            if (key === "returnAllStateVariables") {
                return async (...args: any[]) =>
                    traceStateVariables(
                        await (value as Function).apply(target, args),
                    );
            }
            return typeof value === "function" ? value.bind(target) : value;
        },
    });
}

/**
 * The name resolver a test is given beside the core when tracing: any use of
 * it is recorded, since it is the JavaScript core's own.
 */
export function traceResolver<T extends object>(rustCore: T): T {
    if (!TRACE_DIR) {
        return rustCore;
    }
    return new Proxy(rustCore, {
        get(target, key) {
            if (typeof key === "string" && key !== "then") {
                traceInternalRead(`rustCore.${key}`);
            }
            const value = Reflect.get(target, key, target);
            return typeof value === "function" ? value.bind(target) : value;
        },
    });
}
