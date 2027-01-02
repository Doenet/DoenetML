/**
 * Marker drift: how a cells marker can go out of date without anything
 * regressing, because main or the tip moved under it. On the cells core, a
 * marked case (an `expectedFailures.cells` of a spec case,
 * `./principles/cases.test.ts`) or a docs example on a cells known-failure
 * list (`../docsExamples/knownFailures/`) whose marker is out of date is
 * reported here instead of failing its test:
 *
 * - an unexpected pass: it is marked, and passes;
 * - a drift: it is marked, and fails, but not as its `fails` names (a
 *   failure line no entry names, or an entry that names no failure line).
 *
 * One kind of marker is a guard still: one whose `fails` names only infos
 * that aren't there (`namesOnlyMissingInfos`), as many cases have for an
 * info their document should have at load. A failure line that no entry of it
 * names, and that isn't about an info itself, fails the test, as it does for
 * an unmarked case.
 *
 * An unmarked case that fails still fails its test, and a marker whose form
 * is wrong (no `fails`, an empty entry) still fails it too. The JavaScript
 * core keeps every marker exact. The integrator's hourly pass clears what
 * is reported (`docs/principles/README.md`, "Expected failures").
 *
 * Each report is a line appended to the file `MARKER_DRIFT_FILE` names,
 * which the global setup (`./markerDriftSetup.ts`) makes for the run and
 * summarizes at its end, in the job summary on CI.
 */
import fs from "node:fs";
import type { CoreName } from "../utils/headless-cores";
import {
    compareNamedFailures,
    failsProblem,
    namedFailuresProblem,
    type NamedFailure,
} from "./namedFailures";
import { CORE_FAULT } from "./referenceChecks";

/** Whether a marker of `core` that is out of date is reported rather than
 * failing its test: the cells core's. */
export function reportsDrift(core: CoreName): boolean {
    return core === "cells";
}

/** The kinds of report: a marked case that passes, and one that fails other
 * than as its marker names. */
export type DriftKind = "unexpected pass" | "drift";

/** Reports that `what` (a case or a docs example, with its file) is marked
 * on `core` and is out of date, as `kind`, with `detail`, the message its
 * test would have failed with. */
export function reportDrift(
    core: CoreName,
    kind: DriftKind,
    what: string,
    detail: string,
) {
    const line = JSON.stringify({ core, kind, what, detail });
    console.warn(`[marker ${kind}] ${core}: ${what}\n${detail}`);
    const file = process.env.MARKER_DRIFT_FILE;
    if (file) fs.appendFileSync(file, line + "\n");
}

/** What a failure line or a `fails` entry starts with: when, if it says. */
const MOMENT = String.raw`^(?:after [^:"]*: )?`;

/** Whether every entry of `fails` names an info that isn't there
 * (`no info at "$l[$i]"`, or the same after some step), and nothing else. */
export function namesOnlyMissingInfos(fails: string[]): boolean {
    const missing = new RegExp(`${MOMENT}no info at "`);
    return fails.every((entry) => missing.test(entry));
}

/** The failure lines that no entry of `fails` names and that aren't about an
 * info: neither one that is missing nor one that is unexpected. */
function unnamedPastInfos(failures: string[], fails: string[]): string[] {
    const aboutInfo = new RegExp(`${MOMENT}(?:no|unexpected) info `);
    return compareNamedFailures(failures, fails).unnamed.filter(
        (line) => !aboutInfo.test(line),
    );
}

/**
 * Checks a marked case's or expectation's `failures` against its marker
 * `expected` (`namedFailuresProblem`), on `core`: on a core that reports
 * drift (`reportsDrift`), an out-of-date marker is reported, and the
 * marker's form alone is checked, except that a marker that names only
 * missing infos throws for a failure that isn't about an info; on any other
 * core, it throws. The core's own fault (`CORE_FAULT`) throws whatever the
 * marker names. `what` names the case in the report; `where`, `remove` and `prefix` are as the
 * thrown message words them.
 */
export function checkMarked(
    core: CoreName,
    failures: string[],
    expected: NamedFailure,
    what: string,
    where: string,
    remove?: string,
    prefix = "",
) {
    const form = failsProblem(expected.fails);
    if (form) throw Error(`${prefix}${where}: ${form}`);
    const fault = failures.find((line) =>
        line.includes(`unexpected error ${CORE_FAULT} at `),
    );
    if (fault) {
        throw Error(
            `${prefix}${where} can't name the core's own fault: fix it:\n    ${fault}`,
        );
    }
    const problem = namedFailuresProblem(failures, expected, where, remove);
    if (!problem) return;
    if (reportsDrift(core)) {
        const others = namesOnlyMissingInfos(expected.fails)
            ? unnamedPastInfos(failures, expected.fails)
            : [];
        if (others.length > 0) {
            throw Error(
                [
                    `${prefix}${where} names only infos that aren't there, and the case fails in another way (a check that regressed): fix it, or, if it is a gap of its own, add it to fails with its issue:`,
                    ...others.map((line) => `    ${line}`),
                ].join("\n"),
            );
        }
        reportDrift(
            core,
            failures.length === 0 ? "unexpected pass" : "drift",
            what,
            problem,
        );
        return;
    }
    // Thrown whole: an assertion's message would be cut short.
    throw Error(`${prefix}${problem}`);
}
