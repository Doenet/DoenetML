/**
 * The cases of `docs/tags/boolean.md`, each asked of a `<when>`
 * (ANSWERS-1.10: a `<when>` is a `<boolean>`).
 *
 * A `<when>` draws nothing, so each `<boolean …>…</boolean>` of a case becomes
 * `<boolean><when …>…</when></boolean>`: the `<when>` has the name, the
 * settings and the content, and the `<boolean>` around it shows its value.
 * The case's checks are the same, with each diagnostic expected at the
 * `<when>`.
 */
import type { CoreName } from "../utils/headless-cores";
import type { Case } from "./specCases";

/** The cases a `<when>` need not pass, by the exception of ANSWERS-1.10
 * they are about: a `<when>` takes no change. */
export const NOT_FOR_A_WHEN: string[] = [
    "a boolean written as a word or as nothing takes a change, and a reload keeps it",
    "a boolean that is a reference, or one boolean, passes the change on",
    "a text written to a boolean is taken as true or false in any case, and any other is refused",
    "a text written to a boolean takes the words of the document's language",
    "an updateValue writes a boolean's text with either word, in the page's language or as DoenetML has it",
];

/** The cases in which a core's `<when>` doesn't do yet what its `<boolean>`
 * does, each with its issue. */
export const KNOWN_DIFFERENCES: Partial<
    Record<CoreName, Record<string, string>>
> = {
    js: {
        "simplifyOnCompare or expandOnCompare without symbolicEquality changes nothing, with a warning at each, and with it has none":
            "#6031",
    },
    cells: {
        "two booleans with nothing between them are a type mix, false with an error at each":
            "#6031",
        "plain text that isn't an expression is its characters as written, with = and with !=":
            "#6031",
        "a quoted text compared with a text keeps its quotes, with an info that says so":
            "#6031",
        "texts written side by side are one text, joined as written": "#6031",
        "two empty lists are equal, a list of one equals its entry, and a list is a set in a membership":
            "#6031",
        "values written with commas on a side of a comparison of maths are an error that says to write a list":
            "#6031",
    },
};

const BOOLEAN_TAG =
    /<\/boolean>|<boolean(?![A-Za-z])((?:"[^"]*"|'[^']*'|[^>"'])*)>/g;

/** `source` with its `<boolean>`s as `<when>`s: each in a `<boolean>` that
 * shows it, if `shown`. One inside another is part of that one's content, and
 * stays a `<boolean>`, as does one made with `extend`, `copy` or
 * `copyWithState`, or with no content. */
export function booleansToWhens(source: string, shown: boolean): string {
    const changed: boolean[] = [];
    return source.replace(BOOLEAN_TAG, (tag, attributes?: string) => {
        if (attributes === undefined) {
            if (!changed.pop()) return tag;
            return shown ? "</when></boolean>" : "</when>";
        }
        if (attributes.endsWith("/")) return tag;
        const change =
            !changed.includes(true) &&
            !/\b(extend|copy|copyWithState)=/.test(attributes);
        changed.push(change);
        if (!change) return tag;
        return shown ? `<boolean><when${attributes}>` : `<when${attributes}>`;
    });
}

/** `line` with each `<when>` it quotes written as the `<boolean>` it was made
 * from, so that what fails of a case reads the same either way. */
export function whensToBooleans(line: string): string {
    return line.replace(/<(\/?)when(?![A-Za-z])/g, "<$1boolean");
}

/** The checks with each marked text as `doenetML` now has it. */
function inChecks<T>(value: T, doenetML: string, key?: string): T {
    if (key === "marks" && typeof value === "string") {
        const mark = booleansToWhens(value, false);
        return (doenetML.includes(mark) ? mark : value) as T;
    }
    if (Array.isArray(value)) {
        return value.map((v) => inChecks(v, doenetML, key)) as T;
    }
    if (value !== null && typeof value === "object") {
        return Object.fromEntries(
            Object.entries(value).map(([k, v]) => [
                k,
                inChecks(v, doenetML, k),
            ]),
        ) as T;
    }
    return value;
}

/** The case with each `<boolean>` a `<when>`, or `undefined` if it has none
 * to change, or is about what a `<when>` doesn't do. */
export function whenCase(c: Case): Case | undefined {
    if (NOT_FOR_A_WHEN.includes(c.name)) return undefined;
    const doenetML = booleansToWhens(c.doenetML, true);
    if (doenetML === c.doenetML) return undefined;
    const changed: Case = {
        ...c,
        doenetML,
        expect: inChecks(c.expect, doenetML),
    };
    delete changed.expectedFailures;
    if (c.steps) changed.steps = inChecks(c.steps, doenetML);
    return changed;
}
