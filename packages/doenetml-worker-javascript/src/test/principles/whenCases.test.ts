/**
 * ANSWERS-1.10: a `<when>` is a `<boolean>`. Each case of
 * `docs/tags/boolean.md` is run on each core as written, and again with its
 * `<boolean>`s as `<when>`s (`./whenCases.ts`): the second must pass and
 * fail the same checks as the first, with the same messages. So a case a
 * core can't pass yet needs no marker here, and a case added to
 * `boolean.md` is asked of a `<when>` with nothing more to write.
 */
import { isDeepStrictEqual } from "node:util";
import { describe, expect, it } from "vitest";
import { CORES } from "../utils/headless-cores";
import { reportDrift, reportsDrift } from "./markerDrift";
import { principle } from "./principle";
import { runCase } from "./runCase";
import { readCaseFiles } from "./specCases";
import {
    booleansToWhens,
    KNOWN_DIFFERENCES,
    NOT_FOR_A_WHEN,
    whenCase,
    whensToBooleans,
} from "./whenCases";

const cases = readCaseFiles().find(
    ({ file }) => file === "tags/boolean.md",
)!.cases;

describe("the cases of boolean.md, asked of a when", () => {
    it("makes each outermost boolean a when, keeping its name, its settings and what is in it", () => {
        const source = `<boolean name="b" matchBlanks>$a > 1 and <boolean>$c</boolean></boolean> <boolean extend="$b">x</boolean> <boolean copy="$b"/> <booleanInput name="c"/>`;
        expect(booleansToWhens(source, true)).toBe(
            `<boolean><when name="b" matchBlanks>$a > 1 and <boolean>$c</boolean></when></boolean> <boolean extend="$b">x</boolean> <boolean copy="$b"/> <booleanInput name="c"/>`,
        );
        expect(booleansToWhens(source, false)).toBe(
            `<when name="b" matchBlanks>$a > 1 and <boolean>$c</boolean></when> <boolean extend="$b">x</boolean> <boolean copy="$b"/> <booleanInput name="c"/>`,
        );
    });

    it("names only cases boolean.md has", () => {
        const names = cases.map((c) => c.name);
        const named = [
            ...NOT_FOR_A_WHEN,
            ...Object.values(KNOWN_DIFFERENCES).flatMap((d) => Object.keys(d)),
        ];
        expect(named.filter((n) => !names.includes(n))).toEqual([]);
    });
});

// The older Rust core (`DOENET_TEST_CORE=rust`) is not a core these cases
// judge.
describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
    "A when does what a boolean does",
    () => {
        for (const coreName of CORES) {
            describe(`${coreName} core`, () => {
                for (const c of cases) {
                    const asWhen = whenCase(c);
                    if (!asWhen) continue;
                    it(
                        `ANSWERS-1.10: ${c.name}`,
                        { tags: principle("ANSWERS-1.10") },
                        async () => {
                            const ofBoolean = await runCase(c, coreName);
                            const ofWhen = (
                                await runCase(asWhen, coreName)
                            ).map(whensToBooleans);
                            const issue = KNOWN_DIFFERENCES[coreName]?.[c.name];
                            if (issue === undefined) {
                                expect(ofWhen).toEqual(ofBoolean);
                            } else if (isDeepStrictEqual(ofWhen, ofBoolean)) {
                                const problem = `a <when> does what a <boolean> does here now: take it out of KNOWN_DIFFERENCES (${issue})`;
                                // As an out-of-date marker of a case is.
                                if (!reportsDrift(coreName)) {
                                    throw Error(problem);
                                }
                                reportDrift(
                                    coreName,
                                    "unexpected pass",
                                    `as a <when>: ${c.name}`,
                                    problem,
                                );
                            }
                        },
                    );
                }
            });
        }
    },
);
