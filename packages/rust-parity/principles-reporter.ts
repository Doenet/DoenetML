/*
 * A Vitest reporter that writes, for each test, what a report by principle
 * needs: its tags, whether it is an `it.fails` (a known violation), and how it
 * ended. Vitest's JSON reporter carries the tags but not `fails`, so an
 * `it.fails` whose body fails as expected would read as a pass.
 *
 * Used by `parity:tests` (the Rust core) and `parity:js-tests` (the JavaScript
 * core); the file it writes is named by the `PRINCIPLES_REPORT` environment
 * variable. `generate-report.ts` reads it.
 */
import * as fs from "node:fs";
import * as path from "node:path";
import type { Reporter, TestModule } from "vitest/node";

/** One test, as `principles-*.json` records it. */
export type PrincipleTestRecord = {
    /** The test file, relative to the worker's `src/test`. */
    file: string;
    name: string;
    state: "passed" | "failed" | "skipped" | "pending";
    /** An `it.fails`: its state is "passed" when its body fails. */
    fails: boolean;
    tags: string[];
    /** The first line of the first error's stack, for a failed test. */
    error?: string;
};

export type PrincipleTestReport = {
    startTime: number;
    /** Files that failed to load and report no tests. */
    filesNotLoaded: string[];
    tests: PrincipleTestRecord[];
};

export default class PrinciplesReporter implements Reporter {
    private startTime = Date.now();

    onTestRunStart() {
        this.startTime = Date.now();
    }

    onTestRunEnd(testModules: ReadonlyArray<TestModule>) {
        const out = process.env.PRINCIPLES_REPORT;
        if (!out) {
            console.warn(
                "principles-reporter: PRINCIPLES_REPORT is not set; nothing written",
            );
            return;
        }
        const report: PrincipleTestReport = {
            startTime: this.startTime,
            filesNotLoaded: [],
            tests: [],
        };
        for (const testModule of testModules) {
            const file = path.relative(
                path.join(process.cwd(), "src/test"),
                testModule.moduleId,
            );
            let count = 0;
            for (const test of testModule.children.allTests()) {
                count++;
                const result = test.result();
                const error = result.errors?.[0];
                report.tests.push({
                    file,
                    name: test.fullName,
                    state: result.state,
                    fails: !!test.options.fails,
                    tags: [...(test.tags ?? [])],
                    ...(result.state === "failed" && error
                        ? {
                              error: (error.stack || error.message || "")
                                  .split("\n")[0]
                                  .slice(0, 500),
                          }
                        : {}),
                });
            }
            if (count === 0 && testModule.state() === "failed") {
                report.filesNotLoaded.push(file);
            }
        }
        fs.mkdirSync(path.dirname(path.resolve(out)), { recursive: true });
        fs.writeFileSync(out, JSON.stringify(report));
    }
}
