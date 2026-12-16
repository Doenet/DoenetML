/**
 * An expected failure names what fails: a case listed under a core in
 * `expectedFailures` (`./cases.test.ts`), or a docs expectation listed in
 * `EXPECTATION_KNOWN_FAILURES` (`../docsExamples/knownFailures/expectations.ts`),
 * has `fails`, a list of substrings of the failure lines `runCase`
 * (`./runCase.ts`) reports. A listed case must fail exactly as named:
 *
 * - every failure line contains some `fails` entry, so a check that passed
 *   and now fails, or a new reason for a check to fail, is a failure of the
 *   test (the unmatched lines are printed);
 * - every `fails` entry is contained in some failure line, so an entry for
 *   a failure that was fixed is a failure of the test, which says to remove
 *   it (or the whole expected failure, when nothing fails).
 */

/** A core's known failure of a case: the issue that tracks it, one line on
 * how it fails, and what fails, as substrings of its failure lines. */
export type NamedFailure = { ref: string; reason: string; fails: string[] };

/** What is wrong with the form of `fails`, as a sentence; none when it is
 * a non-empty list of non-empty strings. */
export function failsProblem(fails: unknown): string | undefined {
    if (fails === undefined) {
        return "no fails: list what fails, as substrings of the failure lines";
    }
    if (
        !Array.isArray(fails) ||
        fails.length === 0 ||
        !fails.every((f) => typeof f === "string" && f !== "")
    ) {
        return "fails is not a non-empty list of non-empty strings";
    }
    return undefined;
}

/** How `failures` differ from what `fails` names: the failure lines that
 * contain no `fails` entry, and the entries no failure line contains. */
export function compareNamedFailures(
    failures: string[],
    fails: string[],
): { unnamed: string[]; stale: string[] } {
    return {
        unnamed: failures.filter(
            (line) => !fails.some((f) => line.includes(f)),
        ),
        stale: fails.filter((f) => !failures.some((line) => line.includes(f))),
    };
}

/**
 * What is wrong with a listed case's failures, as a message; none when it
 * fails exactly as `expected.fails` names. `where` is where the entry is
 * (`expectedFailures.cells`, `"reference/point.mdx#…" in
 * EXPECTATION_KNOWN_FAILURES.cells`), and `remove` is what to remove when
 * nothing fails.
 */
export function namedFailuresProblem(
    failures: string[],
    expected: NamedFailure,
    where: string,
    remove: string = `remove it from ${where}`,
): string | undefined {
    const form = failsProblem(expected.fails);
    if (form) return `${where}: ${form}`;
    if (failures.length === 0) {
        return `expected to fail (${expected.ref}: ${expected.reason}), but it passes: ${remove}`;
    }
    const { unnamed, stale } = compareNamedFailures(failures, expected.fails);
    const problems: string[] = [];
    if (unnamed.length > 0) {
        problems.push(
            [
                `it fails in a way ${where} doesn't name (a check that regressed, or a new reason to fail): fix it, or, if it belongs to the same gap, add it to fails:`,
                ...unnamed.map((line) => `    ${line}`),
            ].join("\n"),
        );
    }
    if (stale.length > 0) {
        problems.push(
            [
                `${where} names a failure that no longer happens: remove it from fails:`,
                ...stale.map((f) => `    ${JSON.stringify(f)}`),
            ].join("\n"),
        );
    }
    return problems.length > 0 ? problems.join("\n") : undefined;
}
