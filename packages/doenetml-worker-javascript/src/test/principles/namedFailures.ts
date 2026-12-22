/**
 * An expected failure names what fails: a case listed under a core in
 * `expectedFailures` (`./cases.test.ts`), or a docs expectation listed in
 * `EXPECTATION_KNOWN_FAILURES` (`../docsExamples/knownFailures/expectations.ts`),
 * has `fails`, a list of substrings of the failure lines `runCase`
 * (`./runCase.ts`) reports. An entry names a line that contains it and
 * doesn't end there mid-name (`namesLine`): `after the load: shows` names
 * `after the load: shows "…"` but not `after the load: showsOf P: …`;
 * `renders P: style.markerColor` doesn't name `renders P2: …`,
 * `renders P-2: …` or `renders P: style.markerColorDarkMode …`; and
 * `renders g` doesn't name `renders g.P: …`, nor `$P` `$P.x is …`. A listed
 * case must fail exactly as named:
 *
 * - every failure line is named by some `fails` entry, so a check that passed
 *   and now fails, or a new reason for a check to fail, is a failure of the
 *   test (the unmatched lines are printed);
 * - every `fails` entry names some failure line, so an entry for
 *   a failure that was fixed is a failure of the test, which says to remove
 *   it (or the whole expected failure, when nothing fails); an entry found
 *   only mid-name in a line no other entry names is told so instead, and to
 *   write it to the end of the name or path.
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

/** Whether the `fails` entry `entry` names the failure line `line`: the
 * line contains it, at a place where it doesn't end mid-name. An entry
 * ending in a letter, digit or `_` ends mid-name where the line goes on
 * with one of them or `-` (a name may have `-`: `P-2`), or with `.` and one
 * of them, or `[` (a path goes on: `g.P`, `$P.x`, `style.markerColor`,
 * `Ps[2]`). One ending in `]` ends mid-path where the line goes on with
 * `.` and one of them, or `[` (`rows[1].cells`). */
export function namesLine(line: string, entry: string): boolean {
    const endsInWord = /\w$/.test(entry);
    // An entry ending in an index (`rows[1]`) ends mid-path where the path
    // goes on (`rows[1].cells`, `Ps[2][1]`).
    const endsInIndex = /\]$/.test(entry);
    for (
        let at = line.indexOf(entry);
        at !== -1;
        at = line.indexOf(entry, at + 1)
    ) {
        const rest = line.slice(at + entry.length);
        if (
            endsInWord
                ? !/^(?:[\w-]|\.\w|\[)/.test(rest)
                : !endsInIndex || !/^(?:\.\w|\[)/.test(rest)
        ) {
            return true;
        }
    }
    return false;
}

/** How `failures` differ from what `fails` names: the failure lines that
 * no `fails` entry names, and the entries that name no failure line. */
export function compareNamedFailures(
    failures: string[],
    fails: string[],
): { unnamed: string[]; stale: string[] } {
    return {
        unnamed: failures.filter(
            (line) => !fails.some((f) => namesLine(line, f)),
        ),
        stale: fails.filter(
            (f) => !failures.some((line) => namesLine(line, f)),
        ),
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
    // An entry that a line no entry names contains ends mid-name there: the
    // failure still happens, and the entry is cut too short. A line another
    // entry names doesn't count: `renders P: style.markerColor` is fixed, not
    // cut short, while `style.markerColorDarkMode` fails under its own entry.
    const cut = stale.filter((f) => unnamed.some((line) => line.includes(f)));
    const gone = stale.filter((f) => !cut.includes(f));
    if (cut.length > 0) {
        problems.push(
            [
                `${where} has an entry that ends mid-name in a failure line, where a name or path goes on (a letter, digit, _ or - after it, or a . and one of those, or a [; after an index ], a . and a letter, digit or _, or a [): write it to the end of the name or path:`,
                ...cut.map((f) => `    ${JSON.stringify(f)}`),
            ].join("\n"),
        );
    }
    if (gone.length > 0) {
        problems.push(
            [
                `${where} names a failure that no longer happens: remove it from fails:`,
                ...gone.map((f) => `    ${JSON.stringify(f)}`),
            ].join("\n"),
        );
    }
    return problems.length > 0 ? problems.join("\n") : undefined;
}
