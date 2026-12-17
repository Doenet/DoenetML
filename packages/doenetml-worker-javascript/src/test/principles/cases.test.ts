/**
 * The cases of the spec files, the principle files (`docs/principles/*.md`)
 * and the tag specs (`docs/tags/*.md`): fenced `yaml case` blocks under the
 * statement they check, read by `./specCases.ts`. They run on every core
 * through the core-neutral `HeadlessCore` interface (`@doenet/utils`): the
 * JavaScript core (`createJavascriptHeadlessCoreFactory`) and the cells core
 * (`createCellsHeadlessCoreFactory`, `packages/doenetml-worker/src/cells/
 * headless.ts`), and the cells core through the core API (`cellsApi`,
 * judged by the cells core's lists: `../utils/headless-cores.ts`). One test
 * per case and core, tagged with the case's
 * principles.
 *
 * The format, and what `shows` is, are in `docs/principles/README.md`
 * ("Cases"); the tag specs' use of it is in `docs/tags/README.md`.
 *
 * - A case passes when every check after the load and after each step holds.
 * - A case listed under its core in `expectedFailures` (`js`, `cells`), or
 *   for the core API in `CELLS_API_GAPS` (`./cellsApiFixes.ts`), must
 *   fail as its `fails` names (`./namedFailures.ts`): if it passes, fails
 *   in a way `fails` doesn't name, or no longer fails in a way it names,
 *   the test fails, so the lists stay true.
 *
 * How a case is run on a core, its steps and its checks, is in
 * `./runCase.ts`, which the docs-example runner shares
 * (`../docsExamples/docsExamples.ts`). A case states only public behavior,
 * so its tests are not `internal`.
 *
 * A `shows` may name a value the case doesn't fix, such as a random draw, as
 * `«a»`: it stands for any text, the same text wherever `«a»` appears in the
 * case's checks for one variant.
 *
 * `PRINCIPLE_CASES_REPORT=<path>` appends each case's result on each core,
 * with its failure lines, to that file: what an expected failure's `fails`
 * is written from.
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import { RUN_CORES, judgedAs, type RunCore } from "../utils/headless-cores";
import { principle } from "./principle";
import type { PrincipleId } from "./registry";
import { namedFailuresProblem } from "./namedFailures";
import { runCase } from "./runCase";
import { readCaseFiles, type Case } from "./specCases";
import { CELLS_API_FIXES, CELLS_API_GAPS, fixKey } from "./cellsApiFixes";

// The cases, and the files they come from: `./specCases.ts`.
const caseFiles = readCaseFiles();

/** The failure `coreName` is expected to have on case `c`, if any: the
 * core API's own gap (`CELLS_API_GAPS`) for `cellsApi`, else the listed
 * failure of the core it is judged as. A fix of the API's
 * (`CELLS_API_FIXES`) expects none. */
function expectedFailure(coreName: RunCore, caseFile: string, c: Case) {
    if (coreName === "cellsApi") {
        const key = fixKey(caseFile, c.name);
        if (CELLS_API_FIXES[key]) return undefined;
        if (CELLS_API_GAPS[key]) return CELLS_API_GAPS[key];
    }
    return c.expectedFailures?.[judgedAs(coreName)];
}

/** Each case's result, appended to `PRINCIPLE_CASES_REPORT` when it is set:
 * the core, the result and the case's file and name, then its failure
 * lines, which are what an expected failure's `fails` names. */
function report(
    coreName: RunCore,
    caseFile: string,
    c: Case,
    failures: string[],
) {
    const reportFile = process.env.PRINCIPLE_CASES_REPORT;
    if (!reportFile) return;
    const expected = expectedFailure(coreName, caseFile, c);
    const result =
        failures.length === 0
            ? expected
                ? "UNEXPECTED PASS"
                : "pass"
            : expected
              ? `expected fail (${expected.ref})`
              : "FAIL";
    fs.appendFileSync(
        reportFile,
        [
            `[${coreName}] ${result}: ${caseFile}: ${c.name}`,
            ...failures.map((f) => `    ${f}`),
        ]
            .map((line) => `${line}\n`)
            .join(""),
    );
}

describe("CELLS_API_FIXES and CELLS_API_GAPS", () => {
    it("name only cases that exist", () => {
        const keys = new Set(
            caseFiles.flatMap(({ file, cases }) =>
                cases.map((c) => fixKey(file, c.name)),
            ),
        );
        expect(
            [
                ...Object.keys(CELLS_API_FIXES),
                ...Object.keys(CELLS_API_GAPS),
            ].filter((key) => !keys.has(key)),
        ).toEqual([]);
    });
});

// The older Rust core (`DOENET_TEST_CORE=rust`) is not a core these cases
// judge.
describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
    "Principle cases",
    () => {
        for (const coreName of RUN_CORES) {
            describe(`${coreName} core`, () => {
                for (const { file, cases } of caseFiles) {
                    describe(file, () => {
                        for (const c of cases) {
                            const ids = c.principle as [
                                PrincipleId,
                                ...PrincipleId[],
                            ];
                            const fix =
                                coreName === "cellsApi"
                                    ? CELLS_API_FIXES[fixKey(file, c.name)]
                                    : undefined;
                            // A fix of the API's passes where the cells
                            // core's marker says it fails; a gap of the
                            // API's fails where the cells core passes.
                            const expected = expectedFailure(coreName, file, c);
                            const expectedUnder =
                                coreName === "cellsApi" &&
                                CELLS_API_GAPS[fixKey(file, c.name)]
                                    ? "CELLS_API_GAPS"
                                    : `expectedFailures.${judgedAs(coreName)}`;
                            it(
                                `${ids.join(", ")}: ${c.name}`,
                                { tags: principle(...ids) },
                                async () => {
                                    if (fix) {
                                        const marker =
                                            c.expectedFailures?.cells?.ref;
                                        if (marker !== fix.ref) {
                                            throw Error(
                                                `CELLS_API_FIXES (cellsApiFixes.ts) lists it for ${fix.ref}, but the cells core's marker is ${marker ?? "gone"}: remove or correct the entry`,
                                            );
                                        }
                                    }
                                    const failures = await runCase(c, coreName);
                                    report(coreName, file, c, failures);
                                    if (expected) {
                                        const problem = namedFailuresProblem(
                                            failures,
                                            expected,
                                            expectedUnder,
                                        );
                                        // Thrown whole: an assertion's
                                        // message would be cut short.
                                        if (problem) throw Error(problem);
                                    } else {
                                        expect(failures.join("\n")).toBe("");
                                    }
                                },
                            );
                        }
                    });
                }
            });
        }
    },
);
