/**
 * The cases of the spec files, the principle files (`docs/principles/*.md`)
 * and the tag specs (`docs/tags/*.md`): fenced `yaml case` blocks under the
 * statement they check, read by `./specCases.ts`. They run on both cores
 * through the core-neutral `HeadlessCore` interface (`@doenet/utils`): the
 * JavaScript core (`createJavascriptHeadlessCoreFactory`) and the cells
 * core, run through the core API (`createCellsApiHeadlessCoreFactory`,
 * `packages/doenetml-worker/src/cells/headless.ts`; `../utils/headless-cores.ts`).
 * One test per case and core, tagged with the case's principles.
 *
 * The format, and what `shows` is, are in `docs/principles/README.md`
 * ("Cases"); the tag specs' use of it is in `docs/tags/README.md`.
 *
 * - A case passes when every check after the load and after each step holds.
 * - A case listed under its core in `expectedFailures` (`js`, `cells`) must
 *   fail as its `fails` names (`./namedFailures.ts`). On the JavaScript
 *   core, if it passes, fails in a way `fails` doesn't name, or no longer
 *   fails in a way it names, the test fails, so the lists stay true. On the
 *   cells core, whose markers main's merges move, that is reported, as an
 *   unexpected pass or a drift, and summarized at the end of the run
 *   (`./markerDrift.ts`); the integrator's pass clears it. An unmarked case
 *   that fails fails on both cores, as does a `fails` of the wrong form.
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
import { CORES, type CoreName } from "../utils/headless-cores";
import { principle } from "./principle";
import type { PrincipleId } from "./registry";
import { checkMarked } from "./markerDrift";
import { runCase } from "./runCase";
import { readCaseFiles, type Case } from "./specCases";

// The cases, and the files they come from: `./specCases.ts`.
const caseFiles = readCaseFiles();

/** Each case's result, appended to `PRINCIPLE_CASES_REPORT` when it is set:
 * the core, the result and the case's file and name, then its failure
 * lines, which are what an expected failure's `fails` names. */
function report(
    coreName: CoreName,
    caseFile: string,
    c: Case,
    failures: string[],
) {
    const reportFile = process.env.PRINCIPLE_CASES_REPORT;
    if (!reportFile) return;
    const expected = c.expectedFailures?.[coreName];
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

// The older Rust core (`DOENET_TEST_CORE=rust`) is not a core these cases
// judge.
describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
    "Principle cases",
    () => {
        for (const coreName of CORES) {
            describe(`${coreName} core`, () => {
                for (const { file, cases } of caseFiles) {
                    describe(file, () => {
                        for (const c of cases) {
                            const ids = c.principle as [
                                PrincipleId,
                                ...PrincipleId[],
                            ];
                            const expected = c.expectedFailures?.[coreName];
                            it(
                                `${ids.join(", ")}: ${c.name}`,
                                { tags: principle(...ids) },
                                async () => {
                                    const failures = await runCase(c, coreName);
                                    report(coreName, file, c, failures);
                                    if (expected) {
                                        checkMarked(
                                            coreName,
                                            failures,
                                            expected,
                                            `${file}: ${c.name}`,
                                            `expectedFailures.${coreName}`,
                                        );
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
